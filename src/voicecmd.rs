//! Voice commands: things you say to the bot that it does on the PC straight away ("set a 10 minute
//! timer", "volume down", "next song", "open Spotify", "press Focus"), instead of asking the AI.
//! Anything that isn't a command goes to the AI as before.

/// What was asked for.
#[derive(Debug, PartialEq, Clone)]
pub enum Cmd {
    /// a countdown in seconds, with a name
    Timer(u64, String),
    StopTimer,
    VolumeStep(i32),
    VolumeSet(i32),
    Mute,
    MicMute,
    Pause,
    Play,
    Next,
    Prev,
    Lock,
    ScreensOff,
    NewChat,
    /// Studio mode on, off, or the other way
    Studio(Option<bool>),
    NextAi,
    /// switch to a named AI platform ("claude", "chatgpt", "grok")
    UseAi(&'static str),
    /// a picture from ComfyUI: of what, and "square", "wide", "tall" or "" (the usual one)
    Picture(String, &'static str),
    /// open an app by (part of) its name
    Open(String),
    /// close an app that's open
    Close(String),
    /// a Steam game, by name
    PlayGame(String),
    /// press one of your buttons by its label
    Press(String),
    /// switch a Home Assistant device on (true) or off by its name
    Switch(bool, String),
    SpotifyLike,
    SpotifyShuffle,
    NowPlaying,
    /// start (true) or stop a focus session
    Focus(bool),
    /// a focus session with this many minutes of work
    FocusFor(u32),
    /// "pause", "resume", "skip" or "left"
    FocusDo(&'static str),
    /// meeting mode on (true) or off
    Meeting(bool),
    /// quiet hours now, for so many minutes (None: until morning), and an end to them
    Quiet(Option<u32>),
    QuietStop,
    /// a question about the day: "summary", "next", "weather" or "reminders"
    Day(&'static str),
    /// remind me: of what, and when (unix time; None: sometime today)
    Remind(String, Option<i64>),
    /// tick this reminder off
    Done(String),
    Celebrate,
    /// how the server is
    Server,
    /// an OBS command, and the scene it's about
    Obs(&'static str, String),
}

/// A time as it's said, and nothing else: "in 20 minutes", "at 5 30 pm", "tomorrow at 9", "on friday".
pub(crate) fn when(w: &[String], now: chrono::DateTime<chrono::Local>) -> Option<i64> {
    use chrono::Datelike;
    let w: Vec<&str> = w.iter().map(String::as_str).filter(|x| !["at", "on", "the", "this", "around", "about"].contains(x)).collect();
    if w.first() == Some(&"in") {
        let words: Vec<String> = w.iter().map(|x| x.to_string()).chain(["timer".to_string()]).collect();
        let ok = w[1..].iter().all(|x| number(x).is_some() || ["and", "a", "an", "of"].contains(x) || ["hour", "minute", "min", "second"].contains(&x.trim_end_matches('s')));
        return match timer(&words) {
            Some(Cmd::Timer(s, _)) if ok => Some(now.timestamp() + s as i64),
            _ => None,
        };
    }
    let (mut day, mut time, mut half, mut usual) = (None, None, None, None);
    let mut i = 0;
    while i < w.len() {
        const DAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
        match w[i] {
            "today" => day = Some(0),
            "tomorrow" => day = Some(1),
            "tonight" => (day, half, usual) = (Some(0), Some(true), Some(19)),
            "morning" => (half, usual) = (Some(false), Some(9)),
            "afternoon" => (half, usual) = (Some(true), Some(14)),
            "evening" => (half, usual) = (Some(true), Some(18)),
            "am" | "a.m" => half = Some(false),
            "pm" | "p.m" => half = Some(true),
            "noon" | "midday" => (time, half) = (Some((12, 0)), Some(true)),
            "oclock" | "o" | "clock" => {}
            "half" if w.get(i + 1) == Some(&"past") => {
                time = Some((number(w.get(i + 2)?)? as u32, 30));
                i += 2;
            }
            d if DAYS.contains(&d) => {
                let to = DAYS.iter().position(|x| *x == d)? as i64;
                let ahead = (to - now.weekday().num_days_from_monday() as i64).rem_euclid(7);
                day = Some(if ahead == 0 { 7 } else { ahead });
            }
            t if time.is_none() => {
                let t = match (t.strip_suffix("am").or(t.strip_suffix("a.m")), t.strip_suffix("pm").or(t.strip_suffix("p.m"))) {
                    (Some(t), _) => {
                        half = Some(false);
                        t
                    }
                    (_, Some(t)) => {
                        half = Some(true);
                        t
                    }
                    _ => t,
                };
                // "5", "5.30", and "5:30", which arrives as two words
                let (h, m) = match t.split_once('.') {
                    Some((h, m)) => (h.parse().ok()?, m.parse().ok()?),
                    None => (number(t)? as u32, 0),
                };
                let mins = w.get(i + 1).map(|x| x.trim_end_matches(|c: char| c.is_alphabetic() || c == '.')).filter(|x| x.len() == 2 && m == 0);
                match mins.and_then(|x| x.parse::<u32>().ok()) {
                    Some(x) if x < 60 => {
                        half = if w[i + 1].contains('p') { Some(true) } else if w[i + 1].contains('a') { Some(false) } else { half };
                        time = Some((h, x));
                        i += 1;
                    }
                    _ => time = Some((h, m)),
                }
            }
            _ => return None,
        }
        i += 1;
    }
    match (time, usual) {
        (Some((h, m)), _) if h < 24 && m < 60 => crate::day::next_time(day, h, m, half.filter(|_| h <= 12), now),
        (None, Some(h)) => crate::day::next_time(day, h, 0, half, now),
        (None, None) if day.is_some_and(|d| d > 0) => crate::day::next_time(day, 9, 0, Some(false), now),
        _ => None,
    }
}

/// "remind me to call mum at 5", "remind me tomorrow at 9 to post the parcel"
fn reminder(w: &[String], now: chrono::DateTime<chrono::Local>) -> Option<Cmd> {
    if w.len() < 4 || w[0] != "remind" || w[1] != "me" {
        return None;
    }
    let to = w.iter().position(|x| ["to", "about", "that"].contains(&x.as_str()))?;
    let (pre, post) = (&w[2..to], &w[to + 1..]);
    let (what, at) = if pre.is_empty() {
        // the time is what's left at the end, when that reads as one
        match (1..post.len()).find_map(|i| when(&post[i..], now).map(|t| (i, t))) {
            Some((i, t)) => (&post[..i], Some(t)),
            None => (post, None),
        }
    } else {
        (post, Some(when(pre, now)?))
    };
    let what = what.join(" ");
    let first = what.chars().next()?;
    Some(Cmd::Remind(first.to_uppercase().collect::<String>() + &what[first.len_utf8()..], at))
}

pub(crate) fn number(w: &str) -> Option<f64> {
    if let Ok(n) = w.parse::<f64>() {
        return Some(n);
    }
    const ONES: [&str; 20] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
        "seventeen", "eighteen", "nineteen",
    ];
    const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    if let Some(i) = ONES.iter().position(|x| *x == w) {
        return Some(i as f64);
    }
    if let Some(i) = TENS.iter().position(|x| !x.is_empty() && *x == w) {
        return Some(i as f64 * 10.0);
    }
    if let Some((t, o)) = w.split_once('-') {
        return Some(number(t)? + number(o)?);
    }
    match w {
        "a" | "an" => Some(1.0),
        "half" => Some(0.5),
        "quarter" => Some(0.25),
        "hundred" => Some(100.0),
        _ => None,
    }
}

/// "studio mode" with only the words for switching it around it: "turn studio mode on", "leave studio mode".
fn studio(s: &str) -> Option<Cmd> {
    let (before, after) = s.split_once("studio mode")?;
    let rest = format!("{} {}", before.trim(), after.trim());
    match rest.trim() {
        "" | "toggle" | "switch" => Some(Cmd::Studio(None)),
        "on" | "turn on" | "switch on" | "put on" | "start" | "enable" | "activate" | "enter" | "go into" | "go to" => Some(Cmd::Studio(Some(true))),
        "off" | "turn off" | "switch off" | "stop" | "end" | "disable" | "deactivate" | "exit" | "leave" | "come out of" | "get out of" => Some(Cmd::Studio(Some(false))),
        _ => None,
    }
}

/// Words in lower case, without punctuation or polite openings.
pub(crate) fn words(text: &str) -> Vec<String> {
    let t: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '\'' || c == '.' { c } else { ' ' })
        .collect();
    let mut w: Vec<String> = t.split_whitespace().map(|x| x.trim_end_matches('.').replace('\'', "")).filter(|x| !x.is_empty()).collect();
    // "twenty five" -> "twenty-five"
    let mut i = 0;
    while i + 1 < w.len() {
        let tens = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"].contains(&w[i].as_str());
        if tens && number(&w[i + 1]).is_some_and(|n| (1.0..10.0).contains(&n)) {
            let joined = format!("{}-{}", w[i], w[i + 1]);
            w.splice(i..i + 2, [joined]);
        }
        i += 1;
    }
    let skip = ["please", "can", "could", "would", "you", "will", "hey", "ok", "okay", "desk", "deskbot", "bot", "budai", "deskbudai", "just", "now", "for", "me"];
    let asking: [&[&str]; 5] = [&["i", "want", "you", "to"], &["i", "want", "to"], &["id", "like", "you", "to"], &["id", "like", "to"], &["go", "ahead", "and"]];
    loop {
        if w.first().is_some_and(|x| skip.contains(&x.as_str())) {
            w.remove(0);
        } else if let Some(a) = asking.iter().find(|a| w.len() > a.len() && w.iter().zip(a.iter()).all(|(x, y)| x == y)) {
            w.drain(..a.len());
        } else {
            break;
        }
    }
    loop {
        let n = w.len();
        if w.last().is_some_and(|x| ["please", "thanks", "now"].contains(&x.as_str())) {
            w.pop();
        } else if n > 2 && matches!((w[n - 2].as_str(), w[n - 1].as_str()), ("thank", "you") | ("for", "me")) {
            w.truncate(n - 2);
        } else {
            break;
        }
    }
    w
}

fn timer(w: &[String]) -> Option<Cmd> {
    let has = |x: &str| w.iter().any(|y| y == x);
    if !has("timer") && !has("countdown") && !(has("remind") || has("wake")) {
        return None;
    }
    if (has("stop") || has("cancel") || has("end") || has("clear")) && !w.iter().any(|x| number(x).is_some_and(|n| n > 0.0)) {
        return Some(Cmd::StopTimer);
    }
    // add up "1 hour 30 minutes", "half an hour", "90 seconds", "a minute and a half"
    let mut secs = 0.0;
    let mut last: Option<f64> = None;
    for (i, x) in w.iter().enumerate() {
        let unit = match x.as_str() {
            "hour" | "hours" | "hr" | "hrs" => Some(3600.0),
            "minute" | "minutes" | "min" | "mins" => Some(60.0),
            "second" | "seconds" | "sec" | "secs" => Some(1.0),
            _ => None,
        };
        if let Some(u) = unit {
            let n = last.take().unwrap_or(1.0);
            secs += n * u;
            // "... and a half"
            if w.get(i + 1).map(String::as_str) == Some("and") && w.get(i + 3).map(String::as_str) == Some("half") {
                secs += u / 2.0;
            }
        } else if let Some(n) = number(x) {
            // "half an hour": half * an(1)
            last = Some(match last {
                Some(p) if p < 1.0 && n == 1.0 => p,
                _ => n,
            });
        } else if !["a", "an", "and", "of"].contains(&x.as_str()) {
            // a word in between drops a number that wasn't followed by its unit
            if last.is_some() && !["minute", "timer"].contains(&x.as_str()) {
                last = None;
            }
        }
    }
    let secs = secs.round() as u64;
    if secs == 0 {
        return None;
    }
    // "... called tea" / "... for the pasta"
    let label = w
        .iter()
        .position(|x| x == "called" || x == "named" || x == "labelled" || x == "labeled")
        .map(|i| w[i + 1..].join(" "))
        .unwrap_or_default();
    let mut label: String = label.chars().take(24).collect();
    if let Some(c) = label.get(..1) {
        label = c.to_uppercase() + &label[1..];
    }
    Some(Cmd::Timer(secs.min(24 * 3600), label))
}

/// "Give me my morning briefing". It was called the daily briefing, so that's kept.
fn is_briefing(s: &str) -> bool {
    let ask = ["give me ", "read me ", "tell me ", "read out ", "read ", "play ", "start ", "whats ", "what is ", "hear "].iter().find_map(|p| s.strip_prefix(p)).unwrap_or(s);
    let its = ["my ", "the ", "todays "].iter().find_map(|p| ask.strip_prefix(p)).unwrap_or(ask);
    matches!(its.trim_end_matches(" please"), "morning briefing" | "daily briefing" | "briefing")
}

/// The command in what was said, or None to ask the AI.
pub fn parse(text: &str) -> Option<Cmd> {
    let w = words(text);
    if let Some(c) = reminder(&w, chrono::Local::now()) {
        return Some(c);
    }
    if w.is_empty() || w.len() > 14 {
        return None;
    }
    let s = w.join(" ");
    // "tick off the parcel", "mark the parcel as done"
    let what = ["tick off ", "cross off ", "check off ", "mark ", "ive done ", "ive finished "].iter().find_map(|v| s.strip_prefix(v).map(|r| (*v, r)));
    if let Some((verb, r)) = what {
        let end = [" as done", " as finished", " as complete", " as completed", " done", " off", " complete"].iter().find_map(|e| r.strip_suffix(e));
        if verb != "mark " || end.is_some() {
            let r = end.unwrap_or(r);
            let r = ["the ", "my ", "reminder to "].iter().fold(r, |r, p| r.strip_prefix(p).unwrap_or(r)).trim();
            if r.len() > 2 {
                return Some(Cmd::Done(r.to_string()));
            }
        }
    }
    match s.as_str() {
        "celebrate" | "lets celebrate" | "time to celebrate" | "throw some confetti" | "throw confetti" | "confetti" | "party time" => return Some(Cmd::Celebrate),
        "focus" | "start focus" | "start focus session" | "start a focus session" | "start a focus timer" | "focus session" | "focus mode" | "start focus mode" | "lets focus" => return Some(Cmd::Focus(true)),
        "stop focus" | "stop focus session" | "stop the focus session" | "end focus session" | "end the focus session" | "stop focusing" | "stop focus mode" => return Some(Cmd::Focus(false)),
        "pause focus" | "pause the focus session" | "pause focus session" => return Some(Cmd::FocusDo("pause")),
        "resume focus" | "resume the focus session" | "carry on focusing" => return Some(Cmd::FocusDo("resume")),
        "skip the break" | "skip break" | "skip focus" | "skip this round" => return Some(Cmd::FocusDo("skip")),
        "how long left on focus" | "how long left in focus" | "how long left of focus" | "how long left on the focus session" => return Some(Cmd::FocusDo("left")),
        "meeting mode" | "meeting mode on" | "turn meeting mode on" | "turn on meeting mode" | "start meeting mode" | "im in a meeting" | "i am in a meeting" => return Some(Cmd::Meeting(true)),
        "meeting mode off" | "turn meeting mode off" | "turn off meeting mode" | "stop meeting mode" | "end meeting mode" | "im out of the meeting" | "the meeting is over" => return Some(Cmd::Meeting(false)),
        "quiet until morning" | "be quiet until morning" | "quiet until the morning" | "be quiet until the morning" | "quiet hours" | "quiet hours on" | "start quiet hours" | "turn on quiet hours" | "turn quiet hours on" => return Some(Cmd::Quiet(None)),
        "quiet hours off" | "stop quiet hours" | "end quiet hours" | "turn off quiet hours" | "turn quiet hours off" | "stop being quiet" | "you can stop being quiet" => return Some(Cmd::QuietStop),
        "good morning" | "whats my day like" | "whats my day look like" | "what does my day look like" | "hows my day looking" | "whats on today" | "whats happening today" | "whats on my calendar" | "whats on my calendar today" | "whats in my calendar" | "whats in my calendar today" | "my day" => return Some(Cmd::Day("summary")),
        "whats next" | "next meeting" | "whats my next meeting" | "whens my next meeting" | "when is my next meeting" | "what is my next meeting" => return Some(Cmd::Day("next")),
        "whats the weather" | "hows the weather" | "whats the weather like" | "whats the weather like today" | "whats the weather today" | "will it rain" | "will it rain today" => return Some(Cmd::Day("weather")),
        "my reminders" | "what are my reminders" | "read my reminders" | "list my reminders" => return Some(Cmd::Day("reminders")),
        "server status" | "hows my server" | "hows the server" | "is my server ok" | "is my server okay" | "is the server ok" | "is the server okay" | "hows my nas" | "hows the nas" => return Some(Cmd::Server),
        "start recording" | "start the recording" => return Some(Cmd::Obs("record_on", String::new())),
        "stop recording" | "stop the recording" | "end recording" | "end the recording" => return Some(Cmd::Obs("record_off", String::new())),
        "pause recording" | "pause the recording" | "resume recording" | "resume the recording" => return Some(Cmd::Obs("pause", String::new())),
        "save replay" | "save the replay" | "save a replay" | "clip that" => return Some(Cmd::Obs("replay", String::new())),
        _ => {}
    }
    if let Some(c) = studio(&s) {
        return Some(c);
    }
    if let Some(n) = ["focus for ", "start focus for "].iter().find_map(|p| s.strip_prefix(p)).and_then(|r| r.strip_suffix(" minutes")) {
        // (the timer's reading of numbers, so that "forty five" works)
        let words: Vec<String> = format!("timer for {n} minutes").split(' ').map(String::from).collect();
        if let Some(Cmd::Timer(secs, _)) = timer(&words) {
            return Some(Cmd::FocusFor((secs / 60) as u32));
        }
    }
    if is_briefing(&s) {
        return Some(Cmd::Day("summary"));
    }
    if let Some(long) = ["quiet for ", "be quiet for ", "stay quiet for ", "quiet hours for "].iter().find_map(|p| s.strip_prefix(p)) {
        let words: Vec<String> = format!("timer for {long}").split(' ').map(String::from).collect();
        if let Some(Cmd::Timer(secs, _)) = timer(&words) {
            return Some(Cmd::Quiet(Some((secs / 60).max(1) as u32)));
        }
    }
    let has = |x: &str| w.iter().any(|y| y == x);
    let starts = |x: &str| s == x || s.starts_with(&format!("{x} "));
    for verb in ["switch to scene", "switch scene to", "change scene to", "change to scene", "go to scene", "show scene"] {
        if starts(verb) && s.len() > verb.len() {
            return Some(Cmd::Obs("scene", s[verb.len()..].trim().to_string()));
        }
    }
    // questions are for the AI, unless they're the few we answer
    if matches!(s.as_str(), "whats playing" | "what is playing" | "what song is this" | "whats this song" | "what is this song" | "who is this" | "who sings this") {
        return Some(Cmd::NowPlaying);
    }
    if ["what", "why", "how", "who", "when", "where", "which", "is", "are", "do", "does", "should", "tell", "explain"].contains(&w[0].as_str()) {
        return None;
    }
    if let Some(c) = timer(&w) {
        return Some(c);
    }
    // volume
    if has("volume") || has("louder") || has("quieter") || has("softer") {
        if let Some(i) = w.iter().position(|x| x == "to") {
            if let Some(n) = w.get(i + 1).and_then(|x| number(x.trim_end_matches('%'))) {
                return Some(Cmd::VolumeSet((n as i32).clamp(0, 100)));
            }
        }
        let up = has("up") || has("louder") || has("raise") || has("increase");
        let down = has("down") || has("quieter") || has("softer") || has("lower") || has("decrease");
        let lots = has("lot") || has("much") || has("way");
        if up != down {
            let step = if lots { 20 } else { 10 };
            return Some(Cmd::VolumeStep(if up { step } else { -step }));
        }
        if has("mute") || has("off") {
            return Some(Cmd::Mute);
        }
        return None;
    }
    if s == "louder" || s == "turn it up" {
        return Some(Cmd::VolumeStep(10));
    }
    if s == "quieter" || s == "turn it down" {
        return Some(Cmd::VolumeStep(-10));
    }
    if has("mic") || has("microphone") {
        if has("mute") || has("off") || has("unmute") || has("on") {
            return Some(Cmd::MicMute);
        }
        return None;
    }
    if matches!(s.as_str(), "mute" | "unmute" | "mute it" | "unmute it" | "mute the sound" | "unmute the sound" | "mute sound" | "unmute sound") {
        return Some(Cmd::Mute);
    }
    // media
    let music = |rest: &str| rest.is_empty() || ["the music", "music", "spotify", "the song", "it", "playback", "the video"].contains(&rest);
    for (verb, cmd) in [("pause", Cmd::Pause), ("stop", Cmd::Pause), ("resume", Cmd::Play), ("unpause", Cmd::Play), ("play", Cmd::Play)] {
        if starts(verb) && music(s[verb.len()..].trim()) {
            return Some(cmd);
        }
    }
    if matches!(s.as_str(), "next" | "skip" | "skip it" | "skip this" | "skip this song" | "skip song" | "next song" | "next track" | "play the next song" | "skip track") {
        return Some(Cmd::Next);
    }
    if matches!(s.as_str(), "previous" | "previous song" | "previous track" | "last song" | "go back a song" | "back a song" | "play the last song" | "play that again") {
        return Some(Cmd::Prev);
    }
    if (starts("like") || starts("love") || starts("save")) && (has("song") || has("track") || s == "like this" || s == "like it") {
        return Some(Cmd::SpotifyLike);
    }
    if has("shuffle") && w.len() <= 4 {
        return Some(Cmd::SpotifyShuffle);
    }
    // the PC
    if (starts("lock")) && w.len() <= 4 && (w.len() == 1 || has("pc") || has("computer") || has("screen") || has("laptop") || has("it")) {
        return Some(Cmd::Lock);
    }
    if (has("screen") || has("screens") || has("monitor") || has("monitors") || has("display") || has("displays")) && has("off") && w.len() <= 6 {
        return Some(Cmd::ScreensOff);
    }
    // Home Assistant: "turn on the desk lamp", "switch the fan off"
    for (verb, on) in [("turn on", true), ("switch on", true), ("turn off", false), ("switch off", false)] {
        if starts(verb) {
            let rest = s[verb.len()..].trim().trim_start_matches("the ").trim_start_matches("my ").trim();
            if !rest.is_empty() && rest.split(' ').count() <= 5 {
                return Some(Cmd::Switch(on, rest.to_string()));
            }
        }
    }
    for (tail, on) in [(" on", true), (" off", false)] {
        if (starts("turn") || starts("switch")) && s.ends_with(tail) {
            let rest = s.split_once(' ').map(|x| x.1).unwrap_or("").trim_end_matches(tail).trim().trim_start_matches("the ").trim_start_matches("my ").trim();
            if !rest.is_empty() && rest.split(' ').count() <= 5 {
                return Some(Cmd::Switch(on, rest.to_string()));
            }
        }
    }
    // the AI
    if matches!(s.as_str(), "new chat" | "start a new chat" | "start over" | "new conversation" | "start a new conversation" | "forget that" | "clear the chat") {
        return Some(Cmd::NewChat);
    }
    if starts("switch to") || starts("use") || starts("change to") {
        let rest = w.iter().skip(if starts("use") { 1 } else { 2 }).cloned().collect::<Vec<_>>().join(" ");
        let rest = rest.trim_start_matches("the ");
        let name = rest.trim_end_matches(" instead");
        if let Some(a) = ai_called(name).filter(|a| *a != crate::ollama::ID) {
            return Some(Cmd::UseAi(a));
        }
        if ["next ai", "another ai", "the next ai", "a different ai", "other ai"].contains(&name) {
            return Some(Cmd::NextAi);
        }
    }
    if matches!(s.as_str(), "switch ai" | "next ai" | "change ai" | "switch the ai" | "change the ai") {
        return Some(Cmd::NextAi);
    }
    if let Some((what, shape)) = picture_asked(&s) {
        return Some(Cmd::Picture(what, shape));
    }
    // close an app: a name only, never "it" or "this window"
    for verb in ["close down", "close", "quit", "exit"] {
        if starts(verb) {
            let rest = s[verb.len()..].trim().trim_start_matches("the ").trim_end_matches(" app").trim_end_matches(" game").trim();
            let vague = ["it", "this", "that", "them", "window", "this window", "that window", "the window", "everything", "all"].contains(&rest);
            return (rest.len() >= 3 && !vague && rest.split(' ').count() <= 5).then(|| Cmd::Close(rest.to_string()));
        }
    }
    // "play Portal 2": only if a game is called that
    if starts("play") {
        let rest = s["play".len()..].trim();
        if rest.len() >= 3 && rest.split(' ').count() <= 6 {
            return Some(Cmd::PlayGame(rest.to_string()));
        }
    }
    // open an app, press a button
    for verb in ["open up", "fire up", "start up", "boot up", "load up", "open", "launch", "start", "run", "show me", "switch to", "go to", "bring up"] {
        if starts(verb) {
            let rest = s[verb.len()..].trim().trim_start_matches("the ").trim_end_matches(" app").trim();
            if !rest.is_empty() && rest.split(' ').count() <= 5 {
                return Some(Cmd::Open(rest.to_string()));
            }
        }
    }
    for verb in ["press", "tap", "push", "click", "hit"] {
        if starts(verb) {
            let rest = s[verb.len()..].trim().trim_start_matches("the ").trim_end_matches(" button").trim();
            if !rest.is_empty() {
                return Some(Cmd::Press(rest.to_string()));
            }
        }
    }
    None
}

/// "make me a wide picture of a lighthouse", "draw me a robot": what of, and the shape if one was said.
fn picture_asked(s: &str) -> Option<(String, &'static str)> {
    let mut rest = s.trim_start_matches("can you ").trim_start_matches("could you ").trim_start_matches("please ");
    let drawing = rest.starts_with("draw ");
    rest = ["make ", "draw ", "create ", "generate ", "paint "].iter().find_map(|v| rest.strip_prefix(v))?;
    let me = rest.strip_prefix("me ");
    rest = me.unwrap_or(rest);
    let article = ["a ", "an "].iter().find_map(|a| rest.strip_prefix(a));
    rest = article.unwrap_or(rest);
    let mut shape = "";
    for k in ["square", "wide", "tall"] {
        if let Some(r) = rest.strip_prefix(k).and_then(|r| r.strip_prefix(' ')) {
            (shape, rest) = (k, r);
        }
    }
    let noun = ["picture", "image", "drawing", "painting"].iter().find_map(|n| rest.strip_prefix(n));
    let what = match noun {
        Some(r) => [" of ", " showing ", " with "].iter().find_map(|w| r.strip_prefix(w))?,
        // "draw me a robot" needs no noun
        None if drawing && (me.is_some() || article.is_some()) => rest,
        None => return None,
    };
    let what = what.trim().trim_end_matches(" please").trim();
    (what.len() >= 3 && !["this", "that", "it"].contains(&what)).then(|| (what.to_string(), shape))
}

/// A name as it's compared: in lower case, without marks.
fn clean(t: &str) -> String {
    // "Notepad++" is said "notepad plus plus"
    // and "Portal 2" as "portal two", "Diablo IV" as "diablo four", "The Sims" as "sims"
    let digit = |w: &str| match w {
        "one" => "1",
        "two" | "ii" => "2",
        "three" | "iii" => "3",
        "four" | "iv" => "4",
        "five" => "5",
        "six" | "vi" => "6",
        "seven" | "vii" => "7",
        "eight" | "viii" => "8",
        "nine" | "ix" => "9",
        "ten" => "10",
        w => w,
    }
    .to_string();
    let t = t.to_lowercase().replace('+', " plus ").chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>();
    let mut w: Vec<String> = t.split_whitespace().map(digit).collect();
    if w.len() > 1 && w[0] == "the" {
        w.remove(0);
    }
    w.join(" ")
}
/// Everything said is a whole word of the name, or it's all of the name ("rocketleague").
pub fn whole_words(said: &str, name: &str) -> bool {
    let (a, b) = (clean(said), clean(name));
    a.split(' ').all(|w| b.split(' ').any(|n| n == w)) || a.replace(' ', "") == b.replace(' ', "")
}

/// How well a name matches what was said: 0 for not at all.
pub fn name_match(said: &str, name: &str) -> u32 {
    let (a, b) = (clean(said), clean(name));
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let squash = |t: &str| t.replace(' ', "");
    if a == b || squash(&a) == squash(&b) {
        100
    } else if b.starts_with(&a) || squash(&b).starts_with(&squash(&a)) {
        80
    } else if b.split(' ').any(|w| w == a) {
        60
    } else if a.len() >= 4 && b.contains(&a) {
        40
    } else {
        0
    }
}

/// The AI that goes by this name, however it was heard.
pub fn ai_called(name: &str) -> Option<&'static str> {
    match name {
        "claude" | "clawed" | "claud" => Some("claude"),
        "chatgpt" | "chat gpt" | "gpt" | "openai" | "open ai" | "codex" => Some("chatgpt"),
        "gemini" | "google gemini" | "jemini" | "gemeni" => Some("gemini"),
        "grok" | "groc" | "grock" => Some("grok"),
        "ollama" | "olama" | "o llama" | "local ai" => Some(crate::ollama::ID),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn said_politely() {
        let open = |t: &str| parse(t) == Some(Cmd::Open("spotify".into()));
        for t in ["Could you open up Spotify for me?", "I want you to fire up Spotify, thank you", "Go ahead and open Spotify please"] {
            assert!(open(t), "{t}");
        }
        assert_eq!(parse("can you close Spotify for me please"), Some(Cmd::Close("spotify".into())));
    }
    #[test]
    fn timers() {
        assert_eq!(parse("Set a 10 minute timer"), Some(Cmd::Timer(600, String::new())));
        assert_eq!(parse("Hey Desk bot, set a timer for twenty five minutes."), Some(Cmd::Timer(1500, String::new())));
        assert_eq!(parse("timer for half an hour"), Some(Cmd::Timer(1800, String::new())));
        assert_eq!(parse("start a timer for 1 hour 30 minutes"), Some(Cmd::Timer(5400, String::new())));
        assert_eq!(parse("set a timer for a minute and a half"), Some(Cmd::Timer(90, String::new())));
        assert_eq!(parse("set a 4 minute timer called tea"), Some(Cmd::Timer(240, "Tea".into())));
        assert_eq!(parse("90 second timer"), Some(Cmd::Timer(90, String::new())));
        assert_eq!(parse("stop the timer"), Some(Cmd::StopTimer));
        assert_eq!(parse("cancel timer please"), Some(Cmd::StopTimer));
    }
    #[test]
    fn media_and_pc() {
        assert_eq!(parse("Volume up"), Some(Cmd::VolumeStep(10)));
        assert_eq!(parse("turn the volume down a lot"), Some(Cmd::VolumeStep(-20)));
        assert_eq!(parse("set the volume to 30 percent"), Some(Cmd::VolumeSet(30)));
        assert_eq!(parse("set volume to forty"), Some(Cmd::VolumeSet(40)));
        assert_eq!(parse("pause the music"), Some(Cmd::Pause));
        assert_eq!(parse("Play."), Some(Cmd::Play));
        assert_eq!(parse("skip this song"), Some(Cmd::Next));
        assert_eq!(parse("previous track"), Some(Cmd::Prev));
        assert_eq!(parse("like this song"), Some(Cmd::SpotifyLike));
        assert_eq!(parse("what's playing?"), Some(Cmd::NowPlaying));
        assert_eq!(parse("mute my microphone"), Some(Cmd::MicMute));
        assert_eq!(parse("mute"), Some(Cmd::Mute));
        assert_eq!(parse("lock the computer"), Some(Cmd::Lock));
        assert_eq!(parse("turn the screens off"), Some(Cmd::ScreensOff));
        assert_eq!(parse("switch to ChatGPT"), Some(Cmd::UseAi("chatgpt")));
        assert_eq!(parse("use Grok instead"), Some(Cmd::UseAi("grok")));
        assert_eq!(parse("start a new chat"), Some(Cmd::NewChat));
        assert_eq!(parse("Turn off studio mode."), Some(Cmd::Studio(Some(false))));
        assert_eq!(parse("Can you switch studio mode off, please?"), Some(Cmd::Studio(Some(false))));
        assert_eq!(parse("Leave studio mode"), Some(Cmd::Studio(Some(false))));
        assert_eq!(parse("Turn studio mode on"), Some(Cmd::Studio(Some(true))));
        assert_eq!(parse("Go into studio mode."), Some(Cmd::Studio(Some(true))));
        assert_eq!(parse("Studio mode"), Some(Cmd::Studio(None)));
        assert_eq!(parse("What does studio mode do?"), None);
        assert_eq!(parse("open Spotify"), Some(Cmd::Open("spotify".into())));
        assert_eq!(parse("Close the Spotify app."), Some(Cmd::Close("spotify".into())));
        assert_eq!(parse("quit Portal 2"), Some(Cmd::Close("portal 2".into())));
        assert_eq!((parse("close it"), parse("close this window")), (None, None));
        assert_eq!(parse("play Portal 2"), Some(Cmd::PlayGame("portal 2".into())));
        assert_eq!(parse("play the music"), Some(Cmd::Play));
        assert_eq!(name_match("portal two", "Portal 2"), 100);
        assert!(whole_words("portal two", "Portal 2") && whole_words("rocket", "Rocket League") && !whole_words("rock", "Rocket League"));
        assert_eq!(name_match("witcher three", "The Witcher 3: Wild Hunt"), 80);
        assert_eq!(parse("could you launch the calculator app"), Some(Cmd::Open("calculator".into())));
        assert_eq!(parse("press focus"), Some(Cmd::Press("focus".into())));
        assert_eq!(parse("turn on the desk lamp"), Some(Cmd::Switch(true, "desk lamp".into())));
        assert_eq!(parse("switch the fan off"), Some(Cmd::Switch(false, "fan".into())));
        assert_eq!(parse("turn the screens off"), Some(Cmd::ScreensOff));
    }
    #[test]
    fn reminders_and_the_day() {
        use chrono::TimeZone;
        // a Tuesday afternoon
        let now = chrono::Local.with_ymd_and_hms(2026, 12, 22, 14, 0, 0).unwrap();
        let get = |t: &str| match reminder(&words(t), now) {
            Some(Cmd::Remind(what, at)) => format!("{what} | {}", at.map_or("-".into(), |t| chrono::Local.timestamp_opt(t, 0).unwrap().format("%a %H:%M").to_string())),
            _ => "none".into(),
        };
        assert_eq!(get("Remind me to call mum at 5:30."), "Call mum | Tue 17:30");
        assert_eq!(get("Hey DeskBudai, remind me to call mum at 5pm"), "Call mum | Tue 17:00");
        assert_eq!(get("remind me to call mum at 5.30 p.m."), "Call mum | Tue 17:30");
        assert_eq!(get("remind me in 20 minutes to check the oven"), "Check the oven | Tue 14:20");
        assert_eq!(get("remind me to check the oven in an hour and a half"), "Check the oven | Tue 15:30");
        assert_eq!(get("Remind me tomorrow at 9 to post the parcel"), "Post the parcel | Wed 09:00");
        assert_eq!(get("remind me to take the bins out tonight"), "Take the bins out | Tue 19:00");
        assert_eq!(get("remind me about the dentist on Friday at half past 10"), "The dentist | Fri 10:30");
        assert_eq!(get("remind me to buy 2 tickets"), "Buy 2 tickets | -");
        assert_eq!(get("remind me to talk to Sam on Tuesday"), "Talk to sam | Tue 09:00");
        assert_eq!(get("remind me in 10 minutes"), "none");
        assert_eq!(parse("remind me in 10 minutes"), Some(Cmd::Timer(600, String::new())));
        assert_eq!(parse("Start a focus session"), Some(Cmd::Focus(true)));
        assert_eq!(parse("Focus for forty five minutes."), Some(Cmd::FocusFor(45)));
        assert_eq!(parse("Skip the break"), Some(Cmd::FocusDo("skip")));
        assert_eq!(parse("I'm in a meeting"), Some(Cmd::Meeting(true)));
        assert_eq!(parse("Meeting mode off, please"), Some(Cmd::Meeting(false)));
        assert_eq!(parse("Quiet for an hour."), Some(Cmd::Quiet(Some(60))));
        assert_eq!(parse("Be quiet for thirty minutes"), Some(Cmd::Quiet(Some(30))));
        assert_eq!((parse("Quiet until morning"), parse("Stop quiet hours")), (Some(Cmd::Quiet(None)), Some(Cmd::QuietStop)));
        assert_eq!(parse("quiet for a change"), None);
        assert_eq!(parse("Let's celebrate!"), Some(Cmd::Celebrate));
        assert_eq!(parse("Tick off the parcel."), Some(Cmd::Done("parcel".into())));
        assert_eq!(parse("Mark call mum as done"), Some(Cmd::Done("call mum".into())));
        assert_eq!(parse("mark my essay out of ten"), None);
        assert_eq!(parse("Good morning!"), Some(Cmd::Day("summary")));
        for t in ["Morning briefing", "Daily briefing.", "Give me my morning briefing", "What's my daily briefing?", "Read me the briefing, please", "Play today's briefing"] {
            assert_eq!(parse(t), Some(Cmd::Day("summary")), "{t}");
        }
        for t in ["write a morning briefing about sales", "open my morning briefing document", "briefing notes"] {
            assert_ne!(parse(t), Some(Cmd::Day("summary")), "{t}");
        }
        assert_eq!(parse("What's my next meeting?"), Some(Cmd::Day("next")));
        assert_eq!(parse("start recording"), Some(Cmd::Obs("record_on", String::new())));
        assert_eq!(parse("switch to scene webcam"), Some(Cmd::Obs("scene", "webcam".into())));
        assert_eq!(parse("start streaming"), Some(Cmd::Open("streaming".into())), "never from a voice alone");
        assert_eq!(parse("How's my server?"), Some(Cmd::Server));
    }
    #[test]
    fn questions_go_to_the_ai() {
        assert_eq!(parse("what is the capital of France"), None);
        assert_eq!(parse("how do I play chess"), None);
        assert_eq!(parse("play a game with me where you pretend to be a pirate and tell me a story"), None);
        assert_eq!(parse("tell me a joke"), None);
        assert_eq!(parse("write a poem about the timer on my oven"), None);
        assert_eq!(parse("start thinking about dinner ideas for a family of six please"), None);
    }
    #[test]
    fn names() {
        assert_eq!(name_match("spotify", "Spotify"), 100);
        assert_eq!(name_match("calc", "Calculator"), 80);
        assert_eq!(name_match("code", "Visual Studio Code"), 60);
        assert_eq!(name_match("note", "OneNote"), 40);
        assert_eq!(name_match("paint", "Spotify"), 0);
        assert!(name_match("notepad", "Notepad++") >= 80);
        assert_eq!(name_match("notepad plus plus", "Notepad++"), 100);
    }
}
