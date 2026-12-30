//! The sounds that go with the confetti: applause, a chime and a cheering crowd (in src/sounds; made by tools/make-sounds.py, not recorded).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use crate::resample;

pub const SOUNDS: [&str; 4] = ["applause", "chime", "cheer", "none"];

/// A sound as mono samples, and how many there are a second.
pub type Clip = Arc<(u32, Vec<i16>)>;

/// The sound at its own quality, for the PC. Empty for "none".
pub fn clip(kind: &str) -> Clip {
    static MADE: LazyLock<Mutex<HashMap<String, Clip>>> = LazyLock::new(Default::default);
    MADE.lock().unwrap().entry(kind.to_string()).or_insert_with(|| {
        let file: &[u8] = match kind {
            "applause" => include_bytes!("sounds/applause.mp3"),
            "chime" => include_bytes!("sounds/success_chime.mp3"),
            "cheer" => include_bytes!("sounds/crowd_cheer.mp3"),
            _ => return Arc::new((16_000, vec![])),
        };
        match crate::cue::decode(file.to_vec(), "sound.mp3", 10) {
            Ok((rate, v)) => Arc::new((rate, level(&v, rate))),
            Err(e) => {
                tracing::warn!("party sound {kind}: {e:#}");
                Arc::new((16_000, vec![]))
            }
        }
    }).clone()
}

/// The same for the bot: 16 kHz, 16-bit little-endian.
fn for_bot(kind: &str) -> Vec<u8> {
    let c = clip(kind);
    resample(&c.1, c.0, 16_000).iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// All of them, for the bot to keep: each a frame of its own type, 8, that starts with which one it is.
pub fn device_messages() -> Vec<tokio_tungstenite::tungstenite::Message> {
    SOUNDS.iter().enumerate().filter(|(_, k)| **k != "none").map(|(i, k)| crate::app::bin_msg(8, [vec![i as u8], for_bot(k)].concat())).collect()
}

/// Starts as soon as there's something to hear, so that it lands on the pop, and all of them are about as loud.
fn level(v: &[i16], rate: u32) -> Vec<i16> {
    let part = rate as usize / 50; // 20 ms
    let loud: Vec<f32> = v.chunks(part).map(|c| (c.iter().map(|s| (*s as f32).powi(2)).sum::<f32>() / c.len() as f32).sqrt()).collect();
    let most = loud.windows(5).map(|w| w.iter().sum::<f32>() / 5.0).fold(1.0, f32::max);
    let heard = |l: &f32| *l > most * 0.1;
    let from = loud.iter().position(heard).unwrap_or(0).saturating_sub(1) * part;
    let to = ((loud.iter().rposition(|l| *l > most * 0.012).unwrap_or(loud.len()) + 2) * part).min(v.len());
    let v = &v[from..to.max(from)];
    let (gain, n) = (6200.0 / most, v.len());
    let (fade_in, fade_out) = (rate as f32 * 0.002, rate as f32 * 0.12);
    v.iter().enumerate().map(|(i, s)| {
        let k = (i as f32 / fade_in).min((n - i) as f32 / fade_out).min(1.0);
        // peaks are rounded off rather than cut
        let x = *s as f32 * gain / 26_000.0;
        ((if x.abs() < 0.6 { x } else { x.signum() * (0.6 + 0.4 * ((x.abs() - 0.6) / 0.4).tanh()) }) * k * 26_000.0) as i16
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_lands_on_the_pop() {
        for k in SOUNDS {
            let c = clip(k);
            let (rate, v) = (c.0 as usize, &c.1);
            let bot = for_bot(k);
            if let Ok(d) = std::env::var("CHEER") {
                std::fs::write(format!("{d}/{k}-bot.wav"), crate::cue::wav(&resample(v, c.0, 16_000), 16_000)).unwrap();
                std::fs::write(format!("{d}/{k}-{rate}.s16"), v.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>()).unwrap();
            }
            if k == "none" {
                assert!(v.is_empty() && bot.is_empty());
                continue;
            }
            // over before the confetti is
            let ms = v.len() * 1000 / rate;
            assert!((1000..4100).contains(&ms), "{k}: {ms} ms");
            assert!((bot.len() / 32).abs_diff(ms) < 20, "{k}: the bot has {} ms of {ms}", bot.len() / 32);
            let top = |v: &[i16]| v.iter().map(|s| (*s as i32).abs()).max().unwrap();
            assert!(top(&v[..rate / 10]) > 900, "{k} is late");
            assert!(top(v) > 9_000 && top(v) <= 26_000, "{k}: {}", top(v));
            assert!(top(&v[v.len() - rate / 200..]) < 500, "{k} clicks at the end");
        }
    }
}
