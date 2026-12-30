//! Sound files in and out, and making any sound into one of the little sounds: sounds.rs has what they're used for.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::app::hub;

/// The longest little sound (but for timers and alarms): anything longer would hold up listening.
pub const MAX_MS: usize = 2500;

/// Where the listening and follow-up sounds were kept before 0.10.0: made from a sound file ("file") or from words.
pub fn path(kind: &str) -> PathBuf {
    let cfg_path = hub().config_path();
    cfg_path.with_file_name(match kind {
        "speech" => "deskbot_cue_speech.wav",
        "followup" => "deskbot_cue_followup.wav",
        _ => "deskbot_cue_file.wav",
    })
}

/// Where the sound is, without the silence at both ends. `v` is 16 kHz.
pub fn ends(v: &[i16]) -> std::ops::Range<usize> {
    let quiet = 300i32;
    let first = v.iter().position(|s| (*s as i32).abs() > quiet).unwrap_or(v.len());
    let last = v.iter().rposition(|s| (*s as i32).abs() > quiet).map(|i| i + 1).unwrap_or(first);
    // keep 10 ms either side so the start and end aren't clipped
    if last > first { first.saturating_sub(160)..(last + 160).min(v.len()) } else { 0..0 }
}

/// A part of a sound as one to keep: it comes and goes softly enough not to click, and with `even` it's as loud as the others.
pub fn part(v: &[i16], even: bool) -> Vec<i16> {
    let peak = v.iter().map(|s| (*s as i32).abs()).max().unwrap_or(0);
    let gain = if even && peak > 0 { (20_000.0 / peak as f32).min(8.0) } else { 1.0 };
    let n = v.len();
    v.iter().enumerate().map(|(i, s)| {
        // 2 ms in, 40 ms out
        let edge = (i as f32 / 32.0).min((n - i) as f32 / 640.0).min(1.0);
        (*s as f32 * gain * edge).clamp(-32_000.0, 32_000.0) as i16
    }).collect()
}

/// Mono 16-bit WAV bytes.
pub fn wav(pcm: &[i16], rate: u32) -> Vec<u8> {
    let data = pcm.len() * 2;
    let mut b = Vec::with_capacity(44 + data);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&((36 + data) as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data as u32).to_le_bytes());
    for s in pcm {
        b.extend_from_slice(&s.to_le_bytes());
    }
    b
}

/// Decode a sound file (WAV, MP3, M4A/AAC, OGG Vorbis or FLAC) to mono samples and its rate: the first `secs` of it.
pub fn decode(bytes: Vec<u8>, name: &str, secs: usize) -> Result<(u32, Vec<i16>)> {
    use symphonia::core::{
        audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint,
    };
    let mut hint = Hint::new();
    if let Some(ext) = std::path::Path::new(name).extension().and_then(|e| e.to_str()) {
        hint.with_extension(&ext.to_lowercase());
    }
    let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .context("that isn't a sound file I can read (use WAV, MP3, M4A, OGG or FLAC)")?;
    let mut format = probed.format;
    let track = format.default_track().context("the file has no sound in it")?;
    let track_id = track.id;
    let rate = track.codec_params.sample_rate.context("the file doesn't say its sample rate")?;
    let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).context("can't decode that kind of sound")?;
    let mut out: Vec<i16> = Vec::new();
    let enough = rate as usize * secs;
    while out.len() < enough {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        let Ok(decoded) = decoder.decode(&packet) else { continue };
        let spec = *decoded.spec();
        let ch = spec.channels.count().max(1);
        let mut buf = SampleBuffer::<i16>::new(decoded.capacity() as u64, spec);
        buf.copy_interleaved_ref(decoded);
        // mix to mono
        for frame in buf.samples().chunks(ch) {
            let sum: i32 = frame.iter().map(|s| *s as i32).sum();
            out.push((sum / ch as i32) as i16);
        }
    }
    if out.is_empty() {
        bail!("the file has no sound in it");
    }
    Ok((rate, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_part() {
        let mut v = vec![0i16; 16_000];
        for (i, s) in v[4000..12_000].iter_mut().enumerate() {
            *s = if i % 40 < 20 { 5000 } else { -5000 };
        }
        assert_eq!(ends(&v), 3840..12_160);
        assert!(ends(&[0; 100]).is_empty());
        let (loud, same) = (part(&v[4000..12_000], true), part(&v[4000..12_000], false));
        assert_eq!((loud[4000].abs(), same[4000].abs()), (20_000, 5000));
        assert!(loud[0] == 0 && loud[7999].abs() < 100);
        let (rate, back) = crate::read_wav(&wav(&same, 22_050)).unwrap();
        assert_eq!((rate, back), (22_050, same));
        assert!(decode(b"not a sound".to_vec(), "x.mp3", 5).is_err());
        assert_eq!(decode(wav(&v, 16_000), "x.wav", 5).unwrap().1.len(), 16_000);
    }
}
