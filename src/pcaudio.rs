//! Playing the bot's speech on the PC's own speakers or headphones (any output device Windows has).
//!
//! The audio streams live on one thread of their own (they can't move between threads). Each
//! answer opens the chosen device, plays the 16 kHz mono speech converted to the device's rate and
//! channels, and closes it again, so nothing holds the device between answers.

use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Bumped by stop(): a playing answer whose number is older stops at once.
static GEN: AtomicU64 = AtomicU64::new(0);
/// The same for what goes with something shown on the Companions: stopping that leaves what's being said alone.
static SHOW: AtomicU64 = AtomicU64::new(0);

struct Job {
    pcm: Vec<i16>,
    /// samples a second
    from: u32,
    device: String,
    volume: f32,
    turn: u64,
    /// which of the two stops it
    by: &'static AtomicU64,
}

fn worker() -> &'static Mutex<mpsc::Sender<Job>> {
    static TX: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("pc-audio".into())
            .spawn(move || {
                for job in rx {
                    if job.turn != job.by.load(Ordering::Relaxed) {
                        continue; // stopped before it started
                    }
                    if let Err(e) = play_now(job) {
                        tracing::warn!("PC speakers: {e:#}");
                    }
                }
            })
            .expect("audio thread");
        Mutex::new(tx)
    })
}

/// The PC's output devices by name (the default one first).
pub fn devices() -> Vec<String> {
    let host = cpal::default_host();
    let default = host.default_output_device().and_then(|d| d.name().ok());
    let mut out: Vec<String> = host
        .output_devices()
        .map(|it| it.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default();
    out.sort();
    out.dedup();
    if let Some(d) = default {
        out.retain(|n| *n != d);
        out.insert(0, d);
    }
    out
}

/// Play 16 kHz mono speech on `device` ("" = Windows' default output). Returns at once; answers
/// queue up behind each other.
pub fn play(pcm: Vec<i16>, device: &str, volume: f32) {
    let job = Job { pcm, from: 16_000, device: device.to_string(), volume: volume.clamp(0.0, 2.0), turn: GEN.load(Ordering::Relaxed), by: &GEN };
    let _ = worker().lock().map(|tx| tx.send(job));
}

/// Play it now, over anything else that's playing: how many samples a second, and the samples.
pub fn play_over((from, pcm): &(u32, Vec<i16>), device: &str, volume: f32) {
    over(pcm.clone(), *from, device, volume, (GEN.load(Ordering::Relaxed), &GEN));
}
/// The same (16 kHz) for something that's shown on the Companions, unless that has been stopped since `show_turn`.
pub fn play_show(turn: u64, pcm: Vec<i16>, device: &str, volume: f32) {
    over(pcm, 16_000, device, volume, (turn, &SHOW));
}
pub fn show_turn() -> u64 {
    SHOW.load(Ordering::Relaxed)
}
pub fn stop_show() {
    SHOW.fetch_add(1, Ordering::Relaxed);
}
fn over(pcm: Vec<i16>, from: u32, device: &str, volume: f32, (turn, by): (u64, &'static AtomicU64)) {
    if pcm.is_empty() {
        return;
    }
    let job = Job { pcm, from, device: device.to_string(), volume: volume.clamp(0.0, 2.0), turn, by };
    let _ = std::thread::Builder::new().name("party".into()).spawn(move || {
        if let Err(e) = play_now(job) {
            tracing::warn!("PC speakers: {e:#}");
        }
    });
}

/// Stop what is playing and anything queued (the user tapped the bot to cut it short).
pub fn stop() {
    GEN.fetch_add(1, Ordering::Relaxed);
}

/// `from` Hz mono -> `rate` Hz with `channels` channels (straight-line steps between samples).
pub fn convert(pcm: &[i16], from: u32, rate: u32, channels: usize, volume: f32) -> Vec<f32> {
    if pcm.is_empty() || rate == 0 || channels == 0 {
        return Vec::new();
    }
    let n = (pcm.len() as u64 * rate as u64 / from.max(1) as u64) as usize;
    let step = from as f64 / rate as f64;
    let mut out = Vec::with_capacity(n * channels);
    for i in 0..n {
        let x = i as f64 * step;
        let j = x as usize;
        let f = (x - j as f64) as f32;
        let a = pcm[j.min(pcm.len() - 1)] as f32;
        let b = pcm[(j + 1).min(pcm.len() - 1)] as f32;
        let v = ((a + (b - a) * f) / 32768.0 * volume).clamp(-1.0, 1.0);
        out.extend(std::iter::repeat_n(v, channels));
    }
    out
}

fn pick(device: &str) -> Result<cpal::Device> {
    let host = cpal::default_host();
    if !device.is_empty() {
        if let Some(d) = host.output_devices()?.find(|d| d.name().is_ok_and(|n| n == device)) {
            return Ok(d);
        }
        tracing::warn!("PC speakers: \"{device}\" isn't connected, using the default output");
    }
    host.default_output_device().ok_or_else(|| anyhow!("this PC has no audio output"))
}

fn play_now(job: Job) -> Result<()> {
    let dev = pick(&job.device)?;
    let cfg = dev.default_output_config()?;
    let rate = cfg.sample_rate().0;
    let ch = cfg.channels() as usize;
    let samples = Arc::new(convert(&job.pcm, job.from, rate, ch, job.volume));
    let total = samples.len();
    let pos = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let err = |e| tracing::warn!("PC speakers: {e}");
    let (turn, by) = (job.turn, job.by);
    // fill one buffer of the device's format from the samples (silence once they run out or are stopped)
    macro_rules! stream {
        ($t:ty, $conv:expr) => {{
            let (s, p) = (samples.clone(), pos.clone());
            dev.build_output_stream(
                &cfg.config(),
                move |buf: &mut [$t], _: &cpal::OutputCallbackInfo| {
                    let stopped = by.load(Ordering::Relaxed) != turn;
                    let at = p.load(Ordering::Relaxed);
                    for (k, o) in buf.iter_mut().enumerate() {
                        let v = if stopped { 0.0 } else { s.get(at + k).copied().unwrap_or(0.0) };
                        *o = $conv(v);
                    }
                    p.store(if stopped { s.len() } else { at + buf.len() }, Ordering::Relaxed);
                },
                err,
                None,
            )?
        }};
    }
    let stream = match cfg.sample_format() {
        cpal::SampleFormat::F32 => stream!(f32, |v: f32| v),
        cpal::SampleFormat::I16 => stream!(i16, |v: f32| (v * 32767.0) as i16),
        cpal::SampleFormat::U16 => stream!(u16, |v: f32| ((v + 1.0) * 32767.5) as u16),
        cpal::SampleFormat::I32 => stream!(i32, |v: f32| (v as f64 * 2_147_483_647.0) as i32),
        f => return Err(anyhow!("the device's sample format {f:?} isn't supported")),
    };
    stream.play()?;
    // wait for the end (plus a moment for the device's own buffer), or a stop
    let limit = std::time::Instant::now() + Duration::from_secs_f64(total as f64 / (rate as f64 * ch as f64) + 5.0);
    while pos.load(Ordering::Relaxed) < total && by.load(Ordering::Relaxed) == turn && std::time::Instant::now() < limit {
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(150));
    drop(stream);
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn convert() {
        // 16 kHz mono to 48 kHz stereo: three times as long, both channels the same
        let pcm = vec![0i16, 16384, -16384, 0];
        let out = super::convert(&pcm, 16_000, 48_000, 2, 1.0);
        assert_eq!(out.len(), 4 * 3 * 2);
        assert_eq!(out[0], out[1]);
        assert!((out[6] - 0.5).abs() < 1e-3); // the second input sample lands on output frame 3
        assert!(out.iter().all(|v| v.abs() <= 1.0));
        assert!(super::convert(&[], 16_000, 48_000, 2, 1.0).is_empty());
    }
}
