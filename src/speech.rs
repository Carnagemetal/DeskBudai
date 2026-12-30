//! Speech: hearing (speech to text, the wake word), speaking (Piper and Windows voices, other languages) and sound cues on the PC.

use super::*;

// ----------------------------------------------------------------- voice ---

/// A 16-bit mono WAV file around raw little-endian PCM.
pub(crate) fn wav(pcm: &[u8], rate: u32) -> Vec<u8> {
    let mut w = Vec::with_capacity(pcm.len() + 44);
    let data = pcm.len() as u32;
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&data.to_le_bytes());
    w.extend_from_slice(pcm);
    w
}

/// The samples in 16-bit little-endian sound, as the microphones send it.
pub(crate) fn samples(pcm: &[u8]) -> impl Iterator<Item = i16> + '_ {
    pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]))
}

/// How loud a stretch of it is (the root of the mean square).
pub(crate) fn rms(pcm: &[u8]) -> f32 {
    (samples(pcm).map(|s| (s as f32).powi(2)).sum::<f32>() / (pcm.len() / 2).max(1) as f32).sqrt()
}

/// Save the recording, turn it into text and return the text.
/// Whisper does better on speech that is loud and not surrounded by long silence:
/// trim quiet edges (keeping 0.3 s either side) and raise the level so the loudest part is near full scale.
pub(crate) fn clean_for_stt(pcm: &[u8], rate: u32) -> Vec<u8> {
    let s: Vec<i16> = samples(pcm).collect();
    if s.is_empty() {
        return Vec::new();
    }
    let win = (rate / 50).max(1) as usize; // 20 ms windows
    let rms: Vec<f32> = s
        .chunks(win)
        .map(|c| (c.iter().map(|&x| (x as f32) * (x as f32)).sum::<f32>() / c.len() as f32).sqrt())
        .collect();
    let mut sorted = rms.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let floor = sorted[sorted.len() / 5].max(30.0); // background level
    // a window counts as speech only if the next one is loud too, so a single click at the start is ignored
    let hot = |i: usize| rms.get(i).is_some_and(|&r| r > floor * 4.0);
    let loud: Vec<usize> = (0..rms.len()).filter(|&i| hot(i) && (hot(i + 1) || (i > 0 && hot(i - 1)))).collect();
    let (first, last) = match (loud.first(), loud.last()) {
        (Some(&f), Some(&l)) => (f, l),
        _ => return pcm.to_vec(),
    };
    let pad = 15; // 0.3 s in 20 ms windows
    let start = first.saturating_sub(pad) * win;
    let end = ((last + 1 + pad) * win).min(s.len());
    let part = &s[start..end];
    // level from the loud end of the speech, ignoring the loudest 0.5% (a click or a knock)
    let mut mags: Vec<i32> = part.iter().map(|&x| (x as i32).abs()).collect();
    let k = (mags.len() * 995 / 1000).min(mags.len() - 1);
    let peak = (*mags.select_nth_unstable(k).1).max(1) as f32;
    let gain = (24_000.0 / peak).clamp(1.0, 12.0);
    part.iter().flat_map(|&x| ((x as f32 * gain).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes()).collect()
}

pub(crate) async fn transcribe(cfg: &VoiceCfg, pcm: Vec<u8>, rate: u32) -> Result<String> {
    let secs = pcm.len() as f32 / (rate as f32 * 2.0);
    let file = wav(&pcm, rate);
    // only if asked for ("keep_recording": true): the latest question as last_voice.wav, so the
    // microphone can be checked by ear
    if cfg.keep_recording {
        let keep = std::env::current_dir().unwrap_or_default().join("last_voice.wav");
        tokio::fs::write(&keep, &file).await.with_context(|| format!("saving {}", keep.display()))?;
        info!("voice: {secs:.1} s of audio saved to {}", keep.display());
    }
    if cfg.stt.is_empty() {
        bail!("Recorded {secs:.1} s, but there's no speech-to-text program yet: run the setup wizard on Settings and updates.");
    }
    hear(cfg, &pcm, rate).await
}

/// The words in a recording, which isn't kept.
pub(crate) async fn hear(cfg: &VoiceCfg, pcm: &[u8], rate: u32) -> Result<String> {
    if crate::parakeet::chosen(cfg) {
        match crate::parakeet::transcribe(&clean_for_stt(pcm, rate), rate).await {
            Ok(t) => return Ok(t),
            Err(e) => warn!("questions: {e:#}; whisper does this one"),
        }
    }
    // whisper with its model already loaded, when it can be had; else the program from scratch
    let slot = if wakesrv::shared(cfg) { wakesrv::WAKE } else { wakesrv::MAIN };
    if wakesrv::server_for(&cfg.stt).is_some() {
        if let Ok(t) = wakesrv::transcribe(slot, &cfg.stt, wav(&clean_for_stt(pcm, rate), rate), "").await {
            return Ok(t.lines().map(str::trim).filter(|l| !l.is_empty() && *l != "[BLANK_AUDIO]").collect::<Vec<_>>().join(" "));
        }
    }
    let extra = wakesrv::skip_silence(&cfg.stt);
    run_stt(&cfg.stt, &extra.iter().map(String::as_str).collect::<Vec<_>>(), pcm, rate).await
}

/// Run a speech-to-text command on some 16-bit mono PCM and return the words.
pub(crate) async fn run_stt(cmd: &[String], extra: &[&str], pcm: &[u8], rate: u32) -> Result<String> {
    // its own name each time: a late delete must not take the next recording
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("deskbot_voice_{}_{n}.wav", std::process::id()));
    let _gone = crate::files::Passing(tmp.clone()); // a recording is never left behind, even when this fails
    tokio::fs::write(&tmp, &wav(&clean_for_stt(pcm, rate), rate)).await?;
    let mut argv: Vec<String> = cmd.iter().map(|a| a.replace("{wav}", &tmp.to_string_lossy())).collect();
    argv.extend(extra.iter().map(|a| a.to_string()));
    let (prog, args) = argv.split_first().context("empty stt command")?;
    let mut c = Command::new(prog);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000 | 0x4000); // no window, and other programs go first
    let run = c.args(args).kill_on_drop(true).output();
    let out = time::timeout(Duration::from_secs(60), run).await.context("speech to text took over 60 s")?.with_context(|| format!("cannot run {prog}"))?;
    if !out.status.success() {
        bail!("speech to text failed: {}", String::from_utf8_lossy(&out.stderr).chars().take(160).collect::<String>());
    }
    // whisper prints one line per segment; drop timestamps and blank lines just in case
    let text = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| match l.find("]  ") {
            Some(i) if l.starts_with('[') => &l[i + 3..],
            _ => l,
        })
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "[BLANK_AUDIO]")
        .collect::<Vec<_>>()
        .join(" ");
    Ok(text)
}

// ---------------------------------------------------------------- speech ---

/// Make text suitable for reading out: drop markdown symbols, code blocks and links' addresses.
pub(crate) fn speakable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let l = line.trim().trim_start_matches(['#', '>', '-', '*', '+']).trim();
        if l.is_empty() {
            continue;
        }
        for ch in l.chars() {
            match ch {
                '*' | '_' | '`' | '#' | '|' | '~' => {}
                '\u{2014}' | '\u{2013}' => out.push_str(", "),
                c => out.push(c),
            }
        }
        if !out.ends_with(['.', '!', '?', ':', ';', ',']) {
            out.push('.');
        }
        out.push(' ');
    }
    // markdown links: keep the words, drop the address
    let mut clean = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(i) = rest.find("](") {
        let (a, b) = rest.split_at(i);
        clean.push_str(&a.replace('[', ""));
        rest = match b.find(')') {
            Some(j) => &b[j + 1..],
            None => "",
        };
    }
    clean.push_str(&rest.replace('[', ""));
    // a web address isn't for reading out
    let clean = clean.split(' ').map(|w| {
        let bare = w.trim_start_matches('(');
        if bare.starts_with("https://") || bare.starts_with("http://") || bare.starts_with("www.") {
            let end = w.trim_end_matches(['.', ',', '!', '?', ')', ':', ';']);
            format!("the link{}", &w[end.len()..])
        } else {
            w.to_string()
        }
    }).collect::<Vec<_>>().join(" ");
    clean.chars().take(1500).collect::<String>().trim().to_string()
}

/// Read a PCM WAV file: (sample rate, mono 16-bit samples).
pub(crate) fn read_wav(b: &[u8]) -> Result<(u32, Vec<i16>)> {
    if b.len() < 12 || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        bail!("speech output is not a WAV file");
    }
    let (mut rate, mut chans, mut bits) = (0u32, 0u16, 0u16);
    let mut i = 12;
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let len = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
        let body = &b[i + 8..(i + 8 + len).min(b.len())];
        if id == b"fmt " && body.len() >= 16 {
            chans = u16::from_le_bytes([body[2], body[3]]);
            rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            bits = u16::from_le_bytes([body[14], body[15]]);
        } else if id == b"data" {
            if bits != 16 || chans == 0 || rate == 0 {
                bail!("speech WAV must be 16-bit PCM ({bits}-bit, {chans} channels)");
            }
            let frames = body.chunks_exact(2 * chans as usize);
            let mono = frames
                .map(|f| {
                    let sum: i32 = samples(f).map(i32::from).sum();
                    (sum / chans as i32) as i16
                })
                .collect();
            return Ok((rate, mono));
        }
        i += 8 + len + (len & 1);
    }
    bail!("speech WAV has no audio")
}

/// Change the sample rate. Going down, a low-pass filter first removes what the new rate can't hold.
pub(crate) fn resample(x: &[i16], from: u32, to: u32) -> Vec<i16> {
    if from == to || x.is_empty() {
        return x.to_vec();
    }
    let src: Vec<f32> = if to < from {
        // windowed-sinc low-pass at 45% of the new rate
        let fc = 0.45 * to as f32 / from as f32;
        const N: i32 = 31;
        let taps: Vec<f32> = (0..N)
            .map(|k| {
                let m = (k - N / 2) as f32;
                let sinc = if m == 0.0 { 2.0 * fc } else { (2.0 * std::f32::consts::PI * fc * m).sin() / (std::f32::consts::PI * m) };
                let w = 0.54 - 0.46 * (2.0 * std::f32::consts::PI * k as f32 / (N - 1) as f32).cos();
                sinc * w
            })
            .collect();
        let sum: f32 = taps.iter().sum();
        (0..x.len() as i32)
            .map(|i| {
                let mut acc = 0.0;
                for (k, t) in taps.iter().enumerate() {
                    let j = (i + k as i32 - N / 2).clamp(0, x.len() as i32 - 1);
                    acc += x[j as usize] as f32 * t;
                }
                acc / sum
            })
            .collect()
    } else {
        x.iter().map(|&v| v as f32).collect()
    };
    let n = (src.len() as u64 * to as u64 / from as u64) as usize;
    let step = from as f64 / to as f64;
    (0..n)
        .map(|i| {
            let p = i as f64 * step;
            let j = p as usize;
            let f = (p - j as f64) as f32;
            let a = src[j.min(src.len() - 1)];
            let b = src[(j + 1).min(src.len() - 1)];
            (a + (b - a) * f).round().clamp(-32768.0, 32767.0) as i16
        })
        .collect()
}

/// Newer Piper voice files list some phonemes as two characters (such as "aɪ"), which the Piper
/// program from 2023 refuses to load. It never looks those entries up anyway (it works one character
/// at a time), so make a copy of the voice's .json without them and point Piper at that with --config.
/// Returns the extra arguments to add, if any.
pub(crate) fn piper_config_fix(argv: &[String]) -> Option<[String; 2]> {
    if argv.iter().any(|a| a == "--config" || a == "-c") {
        return None;
    }
    let model = argv.iter().position(|a| a == "--model" || a == "-m").and_then(|i| argv.get(i + 1))?;
    let json_path = format!("{model}.json");
    let raw = std::fs::read_to_string(&json_path).ok()?;
    let mut v: Value = serde_json::from_str(&raw).ok()?;
    let single = |k: &str| k.chars().count() == 1;
    let mut changed = false;
    for key in ["phoneme_id_map", "phoneme_map", "phoneme_silence"] {
        if let Some(m) = v.get_mut(key).and_then(Value::as_object_mut) {
            let before = m.len();
            m.retain(|k, _| single(k));
            changed |= m.len() != before;
        }
    }
    if let Some(m) = v.get_mut("phoneme_map").and_then(Value::as_object_mut) {
        for to in m.values_mut() {
            if let Some(a) = to.as_array_mut() {
                let before = a.len();
                a.retain(|x| x.as_str().is_some_and(single));
                changed |= a.len() != before;
            }
        }
    }
    if !changed {
        return None;
    }
    let stem = std::path::Path::new(model).file_name()?.to_string_lossy().to_string();
    let fixed = std::env::temp_dir().join(format!("deskbot_{stem}.json"));
    std::fs::write(&fixed, serde_json::to_string(&v).ok()?).ok()?;
    Some(["--config".into(), fixed.to_string_lossy().to_string()])
}

/// Turn text into 16 kHz mono speech with the configured program.
pub(crate) async fn synthesize(cfg: &VoiceCfg, text: &str) -> Result<Vec<i16>> {
    synthesize_with(cfg, text, None).await
}

/// Speech in a given voice model (None: the usual voice).
pub(crate) async fn synthesize_with(cfg: &VoiceCfg, text: &str, model: Option<&str>) -> Result<Vec<i16>> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("deskbot_say_{}_{n}.wav", std::process::id()));
    let _gone = crate::files::Passing(tmp.clone());
    let mut argv: Vec<String> = cfg.tts.iter().map(|a| a.replace("{wav}", &tmp.to_string_lossy())).collect();
    if let (Some(m), Some(i)) = (model, voices::model_arg(&argv)) {
        argv[i] = m.to_string();
    }
    if let Some(extra) = piper_config_fix(&argv) {
        argv.extend(extra);
    }
    // Piper's pace (unless the command sets its own)
    let is_piper = argv.first().is_some_and(|p| std::path::Path::new(p).file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case("piper")));
    if is_piper && !argv.iter().any(|a| a == "--length_scale" || a == "--length-scale") {
        argv.push("--length_scale".into());
        argv.push(format!("{:.2}", cfg.pace.clamp(0.5, 1.6)));
    }
    let (prog, args) = argv.split_first().context("empty tts command")?;
    let mut c = Command::new(prog);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000 | 0x4000); // no window, and other programs go first
    let mut child = c
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("cannot run {prog}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        use tokio::io::AsyncWriteExt;
        stdin.write_all(text.as_bytes()).await?;
        stdin.write_all(b"\n").await?;
    }
    let out = time::timeout(Duration::from_secs(60), child.wait_with_output()).await.context("speech took over 60 s")??;
    if !out.status.success() {
        bail!("speech failed: {}", String::from_utf8_lossy(&out.stderr).chars().take(160).collect::<String>());
    }
    let wav = tokio::fs::read(&tmp).await.context("speech program wrote no WAV file")?;
    let (rate, mono) = read_wav(&wav)?;
    Ok(resample(&mono, rate, 16_000))
}

/// A language tag at the start of `after` (the text after a '<'): "fr>" or "ja r=\"konnichiwa\">".
/// Returns the code, the reading for the screen (if given) and how long the tag is.
pub(crate) fn open_tag(after: &str) -> Option<(String, Option<String>, usize)> {
    let code: String = after.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    if !(2..=3).contains(&code.len()) {
        return None;
    }
    let rest = &after[code.len()..];
    if rest.starts_with('>') {
        let n = code.len() + 1;
        return Some((code, None, n));
    }
    let r = rest.strip_prefix(" r=\"")?;
    let end = r.find('"')?;
    if !r[end + 1..].starts_with('>') || r[..end].contains(['<', '>']) {
        return None;
    }
    Some((code.clone(), Some(r[..end].to_string()), code.len() + 4 + end + 2))
}

/// Split an answer into parts by language: text outside tags is in the bot's own language (None),
/// "<fr>bonjour</fr>" is French. Tags it doesn't know are kept as text.
pub(crate) type Part = (Option<String>, String, Option<String>);
pub(crate) fn lang_parts(text: &str) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    let flush = |out: &mut Vec<Part>, lang: Option<String>, t: &str, reading: Option<String>| {
        let t = t.trim();
        if t.is_empty() {
            return;
        }
        match out.last_mut() {
            // neighbouring parts in the same voice go together (not ones with a reading)
            Some((pl, pt, None)) if *pl == lang && reading.is_none() => {
                pt.push(' ');
                pt.push_str(t);
            }
            _ => out.push((lang, t.to_string(), reading)),
        }
    };
    while let Some(i) = rest.find('<') {
        let after = &rest[i + 1..];
        let tag = open_tag(after).and_then(|(code, r, n)| {
            let close = format!("</{code}>");
            after[n..].find(&close).map(|j| (code, r, n, j, close.len()))
        });
        match tag {
            Some((code, r, n, j, cl)) => {
                plain.push_str(&rest[..i]);
                flush(&mut out, None, &plain, None);
                plain.clear();
                flush(&mut out, Some(code.to_lowercase()), &after[n..n + j], r);
                rest = &after[n + j + cl..];
            }
            None => {
                // not a language tag: plain text
                plain.push_str(&rest[..=i]);
                rest = after;
            }
        }
    }
    plain.push_str(rest);
    flush(&mut out, None, &plain, None);
    out
}

/// Text for the bot's own voice: letters from scripts it can't read (Japanese, Chinese, Korean,
/// Thai, Arabic...) are left out, so it doesn't say "Japanese letter" for each one; a romanised
/// reading in brackets after them is kept. Empty brackets left behind are dropped too.
pub(crate) fn readable(text: &str) -> String {
    let ok = |c: char| (c as u32) < 0x0250 || (0x0370..0x0530).contains(&(c as u32)) || (0x1E00..0x2000).contains(&(c as u32)) || !c.is_alphabetic();
    let kept: String = text.chars().filter(|&c| ok(c) && !('\u{3000}'..='\u{303F}').contains(&c) && !('\u{FF00}'..='\u{FFEF}').contains(&c)).collect();
    kept.replace("()", "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The answer as shown on the bot: language tags taken out, the words kept in their own script, and a
/// tag's reading (r="...") added after them in brackets: "こんにちは (konnichiwa)".
pub(crate) fn without_lang_tags(text: &str) -> String {
    if !text.contains('<') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        if let Some((code, reading, n)) = open_tag(after) {
            let close = format!("</{code}>");
            match (reading, after[n..].find(&close)) {
                (Some(r), Some(j)) => {
                    out.push_str(&after[n..n + j]);
                    if !r.trim().is_empty() {
                        out.push_str(" (");
                        out.push_str(r.trim());
                        out.push(')');
                    }
                    rest = &after[n + j + close.len()..];
                }
                _ => rest = &after[n..],
            }
        } else if let Some(code) = after.strip_prefix('/').map(|a| a.chars().take_while(|c| c.is_ascii_alphabetic()).collect::<String>())
            && (2..=3).contains(&code.len())
            && after[1 + code.len()..].starts_with('>')
        {
            rest = &after[2 + code.len()..];
        } else {
            out.push('<');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// What the AI is asked for spoken answers about other languages.
pub(crate) fn lang_hint(cfg: &Config) -> String {
    if cfg.voice.tts.is_empty() {
        return String::new();
    }
    let mut langs = if cfg.voice.languages { voices::other_languages(&cfg.voice.tts) } else { Vec::new() };
    if cfg.voice.languages {
        langs.extend(winvoice::languages());
    }
    // Windows lists the bot's own language too: that one is never tagged, or the sentence is made in pieces
    let own = voices::own_language(&cfg.voice.tts);
    langs.retain(|l| *l != own);
    langs.sort();
    langs.dedup();
    let latin = " For any other language whose script isn't Latin, also give its words in Latin letters (like romaji for Japanese or pinyin for Chinese) in brackets after them, since the English voice can't read other scripts.";
    if langs.is_empty() {
        return format!(" (Answers are read aloud by an English voice.{latin})");
    }
    format!(
        " (When the answer includes words or sentences in one of these languages: {0}, wrap each such phrase in a tag with its two-letter code so a native voice says it, like <{1}>...</{1}>. Inside the tag use the language's own script. If that script isn't Latin, add its reading in Latin letters as r, like <ja r=\"konnichiwa\">こんにちは</ja>.{latin})",
        langs.join(", "),
        langs[0]
    )
}

/// Speech for one part of an answer: the bot's voice for its own language, a Piper voice for the
/// part's language if there is one, or else Windows' voice for it (from a language pack).
pub(crate) async fn speak_part(cfg: &VoiceCfg, lang: Option<&str>, words: &str, reading: Option<&str>) -> Result<Vec<i16>> {
    let own = |w: &str| readable(w);
    let Some(l) = lang else { return synthesize_with(cfg, &own(words), None).await };
    let piper = voices::for_language(l, &cfg.lang_voices);
    // Japanese, Chinese and Korean need more than Piper's usual pronunciation rules, so Windows'
    // voice is used first for them when there is one
    let cjk = ["ja", "zh", "ko"].contains(&l);
    if (piper.is_none() || cjk) && winvoice::has(l) {
        match winvoice::speak(l, words, 1.0 / cfg.pace.max(0.5)).await.and_then(|b| read_wav(&b)) {
            Ok((rate, pcm)) => return Ok(resample(&pcm, rate, 16_000)),
            Err(e) => warn!("Windows voice for {l}: {e:#}"),
        }
    }
    match piper {
        Some(m) => synthesize_with(cfg, words, Some(&m)).await,
        // no voice for this language: the bot's own voice says the reading, or what it can read
        None => synthesize_with(cfg, &own(reading.unwrap_or(words)), None).await,
    }
}

/// The text without one language's tags, so what they held is read with the words around it.
fn without_tags_of(text: &str, lang: &str) -> String {
    text.replace(&format!("<{lang}>"), "").replace(&format!("</{lang}>"), "")
}

/// Make the speech for some text: 16 kHz samples.
async fn synthesize_text(cfg: &Config, text: &str) -> Result<Vec<i16>> {
    let text = speakable(text);
    if text.is_empty() {
        return Ok(vec![]);
    }
    // words in other languages, in a voice for that language when there is one
    let text = without_tags_of(&text, &voices::own_language(&cfg.voice.tts));
    let parts = if cfg.voice.languages { lang_parts(&text) } else { vec![(None, without_lang_tags(&text), None)] };
    let mut pcm = Vec::new();
    for (lang, words, reading) in &parts {
        let words = words.trim();
        if readable(words).is_empty() && lang.is_none() {
            continue;
        }
        let p = speak_part(&cfg.voice, lang.as_deref(), words, reading.as_deref()).await?;
        if !pcm.is_empty() {
            pcm.extend(std::iter::repeat_n(0i16, 1600)); // a 0.1 s breath between voices
        }
        pcm.extend(p);
    }
    Ok(pcm)
}

/// The screens that are in the middle of an answer, by the way to them: one for each question being answered or being read out.
static TALKING: std::sync::Mutex<Vec<(u64, mpsc::UnboundedSender<Message>)>> = std::sync::Mutex::new(Vec::new());
pub(crate) struct Talking(u64);
impl Talking {
    pub(crate) fn on(out: &mpsc::UnboundedSender<Message>) -> Talking {
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        TALKING.lock().unwrap_or_else(|e| e.into_inner()).push((n, out.clone()));
        Talking(n)
    }
}
impl Drop for Talking {
    fn drop(&mut self) {
        TALKING.lock().unwrap_or_else(|e| e.into_inner()).retain(|t| t.0 != self.0);
    }
}
pub(crate) fn talking(out: &mpsc::UnboundedSender<Message>) -> bool {
    TALKING.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|t| t.1.same_channel(out))
}

/// Speak `text` on the deskbot.
pub(crate) async fn speak(cfg: Arc<Config>, out: mpsc::UnboundedSender<Message>, text: String) {
    let (tx, rx) = mpsc::unbounded_channel();
    let _ = tx.send(text);
    drop(tx);
    speak_live(cfg, out, rx).await;
}

/// "Read me my last answer", "tell me out loud": a typed question that wants its answer read out.
pub(crate) fn wants_reading(t: &str) -> bool {
    let t = t.to_lowercase();
    let w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !["please", "can", "could", "would", "you", "and", "then", "hey"].contains(w)).collect();
    // (a name may come first: "Sprout, read me ...")
    let read = |i: usize| w.get(i) == Some(&"read") && (w.get(i + 1) == Some(&"me") || w[i + 1..].windows(2).any(|p| p == ["to", "me"]));
    read(0) || read(1) || w.contains(&"aloud") || w.windows(2).any(|p| p == ["out", "loud"])
}

/// Speak text as it arrives, a sentence or so at a time: the next piece is made while the one before
/// is being heard. Sent in 100 ms frames, at most 0.6 s ahead of real time so the board's small buffer
/// never overflows.
pub(crate) async fn speak_live(cfg: Arc<Config>, out: mpsc::UnboundedSender<Message>, mut rx: mpsc::UnboundedReceiver<String>) {
    let _talking = Talking::on(&out);
    // (nothing is said out loud in a meeting: the words still show)
    if cfg.voice.tts.is_empty() || crate::meeting::on() {
        return;
    }
    let route = cfg.voice.route("speech");
    // (turned down in quiet hours; the bot turns its own speaker down)
    let volume = crate::app::hub().whose(&out).map_or(cfg.voice.pc_volume, |id| crate::quiet::volume(&id, cfg.voice.pc_volume));
    let (made_tx, mut made_rx) = mpsc::channel::<Vec<i16>>(2);
    let make = async {
        let mut told = false;
        while let Some(mut text) = rx.recv().await {
            // whatever else has come in the meantime goes with it
            while let Ok(more) = rx.try_recv() {
                text.push(' ');
                text.push_str(&more);
            }
            if speakable(&text).is_empty() {
                continue;
            }
            if !told {
                told = true;
                // on the PC's speakers too (or instead): the bot still gets the speech so its face talks
                // along, but plays it silently
                let _ = out.send(Message::text(json!({"t": "say", "on": true, "rate": 16000, "quiet": route == "pc"}).to_string()));
            }
            let t = Instant::now();
            // the voice and its pace as they are now: they may have been changed in the app during the answer
            let mut now = (*cfg).clone();
            let set = crate::app::hub().cfg();
            now.voice.pace = set.voice.pace;
            if !cfg.voice.own_voice {
                now.voice.tts = set.voice.tts.clone();
            }
            match synthesize_text(&now, &text).await {
                Ok(pcm) if !pcm.is_empty() => {
                    info!("speech: {:.1} s of audio made in {:.1} s", pcm.len() as f32 / 16_000.0, t.elapsed().as_secs_f32());
                    if made_tx.send(pcm).await.is_err() {
                        break;
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    warn!("speech: {e:#}");
                    break;
                }
            }
        }
        drop(made_tx);
        told
    };
    let play = async {
        // when what's been sent so far will have been heard
        let mut heard_by = Instant::now();
        while let Some(pcm) = made_rx.recv().await {
            if route != "bot" {
                pcaudio::play(pcm.clone(), &cfg.voice.pc_device, volume);
            }
            if !paced(&out, &pcm, &mut heard_by).await {
                return;
            }
        }
    };
    let (told, ()) = tokio::join!(make, play);
    if told {
        let _ = out.send(Message::text(json!({"t": "say", "on": false}).to_string()));
    }
}

/// Send sound no faster than it's heard, a little ahead. False: nobody is there any more.
async fn paced(out: &mpsc::UnboundedSender<Message>, pcm: &[i16], heard_by: &mut Instant) -> bool {
    *heard_by = (*heard_by).max(Instant::now());
    for frame in pcm.chunks(1600) {
        let ahead = heard_by.saturating_duration_since(Instant::now());
        if ahead > Duration::from_millis(600) {
            time::sleep(ahead - Duration::from_millis(600)).await;
        }
        let bytes: Vec<u8> = frame.iter().flat_map(|v| v.to_le_bytes()).collect();
        if out.send(app::bin_msg(1, bytes)).is_err() {
            return false;
        }
        *heard_by += Duration::from_micros(frame.len() as u64 * 1_000_000 / 16_000);
    }
    true
}
/// Play a recording on a device, as speech is.
pub(crate) async fn play_pcm(out: &mpsc::UnboundedSender<Message>, pcm: &[i16]) {
    let _ = out.send(Message::text(json!({"t": "say", "on": true, "rate": 16000, "quiet": false}).to_string()));
    let mut heard_by = Instant::now();
    if paced(out, pcm, &mut heard_by).await {
        time::sleep(heard_by.saturating_duration_since(Instant::now())).await;
        let _ = out.send(Message::text(json!({"t": "say", "on": false}).to_string()));
    }
}

/// How much of `text` (what's been written so far) can be read out now: up to the end of the last
/// finished sentence. `first` lets a shorter piece through, to start talking sooner.
pub(crate) fn sentence_end(text: &str, first: bool) -> Option<usize> {
    let least = if first { 12 } else { 40 };
    let mut best = None;
    let mut depth = 0i32; // inside a language's tags: <ja>...</ja>
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if c == '<' {
            if text[i..].starts_with("</") {
                depth -= 1;
            } else if text[i + 1..].starts_with(|c: char| c.is_ascii_alphabetic()) {
                depth += 1;
            }
        }
        let next = it.peek().map(|&(_, c)| c);
        let end = i + c.len_utf8();
        let stop = match c {
            '\n' => true,
            '\u{3002}' | '\u{ff01}' | '\u{ff1f}' => true,
            '!' | '?' => next.is_some_and(char::is_whitespace),
            '.' | ':' => {
                // not "Mr.", "e.g." or "3."
                let word = text[..i].rsplit(char::is_whitespace).next().unwrap_or("");
                next.is_some_and(char::is_whitespace) && word.chars().filter(|c| c.is_alphabetic()).count() > 2 && !matches!(word, "Mrs" | "etc" | "approx") || word.ends_with(')') && next.is_some_and(char::is_whitespace)
            }
            _ => false,
        };
        if stop && depth <= 0 && text[..end].trim().chars().count() >= least {
            best = Some(end);
            if first {
                break;
            }
        }
    }
    best
}

// ------------------------------------------------------------- wake word ---

/// Words that can come before the wake word's name ("hey", "ok"...).
pub(crate) const GREET: [&str; 10] = ["hey", "hi", "hay", "ok", "okay", "a", "oh", "there", "yo", "hello"];

/// Close enough to be the same word as whisper hears it: one letter off in words of 4 or more
/// letters, two in words of 7 or more.
pub(crate) fn similar(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let n = b.chars().count();
    let d = edit_distance(a, b);
    (n >= 4 && d <= 1) || (n >= 7 && d <= 2)
}

pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + (ca != *cb) as usize).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// If `text` starts with the wake word `phrase` (or something whisper writes for it), return what
/// was said after it. Only the first few words are searched, so the phrase mid-sentence doesn't
/// count. Greetings before the name are optional: "Desk bot" works as well as "Hey Desk bot".
pub(crate) fn find_wake(text: &str, phrase: &str) -> Option<String> {
    find_wake_as(text, phrase, true)
}
/// The same; `near`: also when it was only nearly heard right.
pub(crate) fn find_wake_as(text: &str, phrase: &str, near: bool) -> Option<String> {
    let similar = |a: &str, b: &str| if near { similar(a, b) } else { a == b };
    // words (letters, digits, apostrophes) with where each starts in `text`
    let mut words: Vec<(String, usize)> = Vec::new();
    for (i, c) in text.char_indices() {
        if c.is_alphanumeric() || c == '\'' {
            match words.last_mut() {
                Some((w, start)) if *start + w.len() == i && !w.is_empty() && text[*start..i].chars().all(|c| c.is_alphanumeric() || c == '\'') => {
                    w.push(c.to_ascii_lowercase());
                    // keep the byte length in step with the original text for non-ASCII letters
                    for _ in 1..c.len_utf8() {
                        w.push('_');
                    }
                }
                _ => {
                    let mut w = String::new();
                    w.push(c.to_ascii_lowercase());
                    for _ in 1..c.len_utf8() {
                        w.push('_');
                    }
                    words.push((w, i));
                }
            }
        }
    }
    let w = |i: usize| words.get(i).map(|(w, _)| w.as_str());
    // the phrase's name: its words after any greeting ("Hey Jarvis" -> jarvis)
    let pw: Vec<String> = phrase
        .split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|x| !x.is_empty())
        .map(|x| x.to_lowercase())
        .collect();
    let mut name: Vec<String> = pw.iter().skip_while(|x| GREET.contains(&x.as_str())).cloned().collect();
    if name.is_empty() {
        name = pw.clone();
    }
    if name.is_empty() {
        return None;
    }
    let joined = name.concat();
    // how whisper tends to write "desk bot"
    let deskbot = near && joined == "deskbot";
    const ONE: [&str; 6] = ["deskbot", "deskbots", "desktop", "deskbart", "deskbought", "deskpot"];
    const SECOND: [&str; 9] = ["bot", "bots", "but", "pot", "bought", "bird", "box", "board", "butt"];
    for i in 0..words.len().min(4) {
        let wi = w(i).unwrap_or("");
        let end = if similar(wi, &joined) || (deskbot && ONE.contains(&wi)) {
            // the name, or its words run together
            Some(i + 1)
        } else if name.len() > 1
            && (0..name.len()).all(|k| w(i + k).is_some_and(|x| similar(x, &name[k]) || (deskbot && k == 1 && SECOND.contains(&x))))
        {
            Some(i + name.len())
        } else {
            None
        };
        if let Some(end) = end {
            // whatever comes before it must be a greeting ("hey", "hi", "ok", "hey there"), not a sentence
            let before_ok = (0..i).all(|k| GREET.contains(&w(k).unwrap_or("")) || pw.iter().any(|p| Some(p.as_str()) == w(k)));
            if before_ok {
                let rest = match words.get(end) {
                    Some((_, start)) => &text[*start..],
                    None => "",
                };
                let rest = rest.trim();
                // capital first letter, as whisper wrote the rest
                let mut out = String::new();
                let mut cs = rest.chars();
                if let Some(c) = cs.next() {
                    out.extend(c.to_uppercase());
                    out.push_str(cs.as_str());
                }
                return Some(out);
            }
        }
    }
    None
}

/// Notes of the bot's sound cues (frequency Hz, length ms; 0 Hz = a gap), as in its firmware, so
/// the PC can play the same sounds.
fn cue_notes(c: u64) -> &'static [(u32, u32)] {
    match c {
        // (a follow-up has the sound for listening, until it has one of its own)
        1 | 8 => &[(1175, 110)],
        2 => &[(990, 60), (0, 20), (740, 90)],
        3 => &[(440, 120), (0, 30), (330, 180)],
        4 | 201 => &[(660, 70), (0, 20), (880, 70), (0, 20), (1320, 120)],
        5 => &[(990, 45)],
        6 => &[(1320, 90), (0, 20), (880, 90), (0, 20), (660, 160)],
        7 | 200 => &[(1319, 120), (0, 60), (1319, 120), (0, 60), (1319, 120), (0, 260), (1319, 120), (0, 60), (1319, 120), (0, 60), (1760, 300)],
        _ => &[],
    }
}

/// A cue as 16 kHz samples: sine notes with 4 ms fades.
fn cue_pcm(notes: &[(u32, u32)]) -> Vec<i16> {
    let mut out = Vec::new();
    let mut phase = 0f32;
    for &(f, ms) in notes {
        let len = ms * 16;
        for n in 0..len {
            if f == 0 {
                out.push(0);
                continue;
            }
            let k = (n as f32 / 64.0).min((len - n) as f32 / 64.0).min(1.0);
            phase = (phase + f as f32 / 16_000.0).fract();
            out.push(((phase * std::f32::consts::TAU).sin() * 7000.0 * k) as i16);
        }
    }
    out
}

/// What cue `c` sounds like when nothing else is chosen for it, 16 kHz.
pub(crate) fn usual_cue(c: u64) -> Vec<i16> {
    usual_at(c, 100)
}
/// The same, at the speed of a message's animation (percent).
fn usual_at(c: u64, pace: u8) -> Vec<i16> {
    if let 11 | 12 | 202 = c {
        // knocking on the glass. The speakers take about a tenth of a second to start: the taps should land with the eyes
        let mut v = vec![0; crate::knock::samples(c == 12, 100)];
        crate::knock::sound(c == 12, 100, &mut v);
        return v;
    }
    if let Some(style) = [10, 13, 14].iter().position(|u| *u == c).map(|i| i as u8 + 1) {
        // an update: the fanfare that goes with its animation
        let mut v = vec![0; crate::fanfare::samples(style, 100)];
        crate::fanfare::sound(style, 100, &mut v);
        return v;
    }
    if (160..160 + crate::fanfare::POST as u64).contains(&c) {
        // something sent, or coming in
        let n = (c - 160) as u8;
        let mut v = vec![0; crate::fanfare::post_samples(n, pace, 0)];
        crate::fanfare::post(n, pace, 0, &mut v);
        return v;
    }
    if (15..15 + crate::fanfare::COMING as u64).contains(&c) {
        // an update coming in: what goes with the picture on the bot
        let n = (c - 15) as u8;
        let mut v = vec![0; crate::fanfare::coming_samples(n)];
        crate::fanfare::coming(n, &mut v);
        return v;
    }
    cue_pcm(cue_notes(c))
}

/// Device `me` played sound cue `c`, and it's heard on the PC: play the same sound here.
pub(crate) fn cue_on_pc(cfg: &Config, me: &str, c: u64, pace: u8) {
    if cfg.voice.route(if c == 1 || c == 8 { "listen" } else { "alerts" }) == "bot" {
        return;
    }
    let (rate, pcm) = crate::sounds::on_pc(me, c).unwrap_or_else(|| (16_000, usual_at(c, pace)));
    if !pcm.is_empty() {
        pcaudio::play(resample(&pcm, rate, 16_000), &cfg.voice.pc_device, crate::quiet::volume(me, cfg.voice.pc_volume));
    }
}

#[cfg(test)]
mod live_tests {
    use super::sentence_end;
    #[test]
    fn asked_to_read_it_out() {
        for t in ["Read me my last answer", "please read me that", "Sprout, read me the news", "Read that to me", "What's a fern? Tell me out loud", "say it aloud"] {
            assert!(super::wants_reading(t), "{t}");
        }
        for t in ["What should I read?", "Have you read Emma", "read", "", "Tell me about reading", "I read a book on ferns"] {
            assert!(!super::wants_reading(t), "{t}");
        }
    }
    #[test]
    fn sentences() {
        assert_eq!(super::without_tags_of("A <en>quick</en> <fr>bonjour</fr>.", "en"), "A quick <fr>bonjour</fr>.");
        let t = "The capital is Paris. It has 2.1 million people, e.g. more than Lyon";
        assert_eq!(sentence_end(t, true).map(|n| &t[..n]), Some("The capital is Paris."));
        assert_eq!(sentence_end("The capital is Paris", true), None, "not finished");
        assert_eq!(sentence_end("Mr. Smith went to e.g. ", true), None);
        assert_eq!(sentence_end("Yes. ", true), None, "too short on its own");
        // later pieces are longer, up to the last finished sentence
        let t = "One short one. Then another that is a good bit longer. And a third";
        assert_eq!(sentence_end(t, false).map(|n| &t[..n]), Some("One short one. Then another that is a good bit longer."));
        // never inside a language's tags
        assert_eq!(sentence_end("In Japanese that is <ja>\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}\u{3002} ", true), None);
    }
}
