//! The progress bar for an install: building the app, starting it again and updating the bot, as one bar with the time
//! that's left. A build doesn't say how far it has got, so that's a guess from how long the last one took (kept in a small
//! file beside the settings); what's sent to the bot over Wi-Fi is counted.

use super::*;
use app::hub;
use std::sync::Mutex;

/// Where it is in a whole install.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Step {
    Build,
    Restart,
    Bot,
}
/// How long starting again usually takes, until the bot is back too (s).
const RESTART: f32 = 15.0;
/// How much of the bot's part is building its firmware.
const BUILDING: f32 = 0.6;

struct Run {
    step: Step,
    /// all of it (true), or only the bot's part
    whole: bool,
    to: String,
    line: String,
    /// how long the app's and the bot's part usually take (s)
    usual: (f32, f32),
    /// since when, and since when it's been at this piece of the bot's part
    begun: Instant,
    piece: Instant,
    /// the bot's part goes from here to here in this piece, and how much of it is done if that's known
    span: (f32, f32),
    counted: Option<f32>,
}
struct Now {
    run: Option<Run>,
    /// what the app was last told
    said: Value,
    ticking: bool,
}
static NOW: Mutex<Now> = Mutex::new(Now { run: None, said: Value::Null, ticking: false });

/// How much of something is likely done (0 to 0.98), this long into it when it usually takes `usual` seconds. Past the
/// usual time it slows down, and never says it's finished.
pub(crate) fn likely(secs: f32, usual: f32) -> f32 {
    let x = secs / usual.max(1.0);
    if x < 1.0 { x * 0.9 } else { 0.9 + 0.08 * (1.0 - 1.0 / (2.0 * x - 1.0)) }
}

/// The percentage of the whole, and about how many seconds are left, with this much (0 to 1) of the step done.
fn overall(step: Step, done: f32, whole: bool, (app, bot): (f32, f32)) -> (u8, u32) {
    let (before, this, all) = match step {
        _ if !whole => (0.0, bot, bot),
        Step::Build => (0.0, app, app + RESTART + bot),
        Step::Restart => (app, RESTART, app + RESTART + bot),
        Step::Bot => (app + RESTART, bot, app + RESTART + bot),
    };
    let at = before + this * done.clamp(0.0, 1.0);
    ((at / all.max(1.0) * 100.0).min(99.0) as u8, (all - at).max(0.0) as u32)
}

impl Run {
    fn json(&self) -> Value {
        let el = self.begun.elapsed().as_secs_f32();
        let done = match self.step {
            Step::Build => self.counted.unwrap_or_else(|| likely(el, self.usual.0)),
            Step::Restart => likely(el, RESTART),
            Step::Bot => {
                let (a, b) = self.span;
                a + (b - a) * self.counted.unwrap_or_else(|| likely(self.piece.elapsed().as_secs_f32(), self.usual.1 * (b - a)))
            }
        };
        let (pct, left) = overall(self.step, done, self.whole, self.usual);
        json!({"pct": pct, "left": left, "line": self.line, "to": self.to, "step": self.whole.then_some(self.step as u8)})
    }
}

fn tell(now: &mut Now, v: Value) {
    now.said = v.clone();
    hub().event(json!({"k": "progress", "p": v}));
}

/// For an app window that has just been opened.
pub(crate) fn state() -> Value {
    NOW.lock().unwrap().said.clone()
}

fn file(name: &str) -> PathBuf {
    hub().config_path().with_file_name(name)
}
const APP_SECS: &str = "deskbot_build_secs";
const BOT_SECS: &str = "deskbot_bot_secs";
fn usual(name: &str, else_: f32) -> f32 {
    std::fs::read_to_string(file(name)).ok().and_then(|t| t.trim().parse().ok()).filter(|s: &f32| (1.0..3600.0).contains(s)).unwrap_or(else_)
}
/// How long building the app usually takes (s).
pub(crate) fn app_secs() -> f32 {
    usual(APP_SECS, 240.0)
}
/// Building the app took this long.
pub(crate) fn app_took(secs: u64) {
    let _ = std::fs::write(file(APP_SECS), secs.to_string());
}

fn start(step: Step, whole: bool, to: &str, line: &str, app: f32) {
    let mut now = NOW.lock().unwrap();
    let run = Run {
        step,
        whole,
        to: to.into(),
        line: line.into(),
        usual: (app, usual(BOT_SECS, 120.0)),
        begun: Instant::now(),
        piece: Instant::now(),
        span: (0.0, 1.0),
        counted: None,
    };
    let v = run.json();
    now.run = Some(run);
    tell(&mut now, v);
    if !std::mem::replace(&mut now.ticking, true) {
        tokio::spawn(async {
            loop {
                time::sleep(Duration::from_secs(1)).await;
                let mut now = NOW.lock().unwrap();
                let Some(v) = now.run.as_ref().map(Run::json) else {
                    now.ticking = false;
                    return;
                };
                tell(&mut now, v);
            }
        });
    }
}

/// The app is being built, or downloaded: version `to`, which usually takes `secs`.
pub(crate) fn build(to: &str, secs: f32, line: &str) {
    start(Step::Build, true, to, line, secs);
}
/// A downloaded app: what is being done, and how much of it all (0 to 1).
pub(crate) fn app(line: &str, done: f32) {
    if let Some(r) = NOW.lock().unwrap().run.as_mut().filter(|r| r.step == Step::Build) {
        (r.line, r.counted) = (line.into(), Some(done));
    }
}
/// It's starting again: before that, and once it has.
pub(crate) fn restart(to: &str, line: &str) {
    start(Step::Restart, true, to, line, app_secs());
}
/// The bot's firmware is being updated: as the last part of an install if that's what it was at.
pub(crate) fn bot() {
    let whole = NOW.lock().unwrap().run.as_ref().is_some_and(|r| r.whole);
    let to = if whole { env!("CARGO_PKG_VERSION").into() } else { app::fw_target().unwrap_or_default() };
    start(Step::Bot, whole, &to, "Looking for the bot", app_secs());
}

/// What the bot's part is doing now.
fn piece(line: &str, from: f32, to: f32, counted: Option<f32>) {
    let mut now = NOW.lock().unwrap();
    let Some(r) = now.run.as_mut().filter(|r| r.step == Step::Bot) else { return };
    if r.span != (from, to) {
        (r.span, r.piece) = ((from, to), Instant::now());
    }
    (r.line, r.counted) = (line.into(), counted);
}
pub(crate) fn building() {
    piece("Building the bot's firmware", 0.0, BUILDING, None);
}
pub(crate) fn flashing() {
    piece("Putting it on the bot over USB", BUILDING, 1.0, None);
}
/// Over Wi-Fi: this much of it (%) has been sent.
pub(crate) fn sending(pct: u64) {
    piece("Sending it to the bot over Wi-Fi", BUILDING, 0.95, Some(pct as f32 / 100.0));
}
pub(crate) fn waiting() {
    piece("Waiting for the bot to restart", 0.95, 1.0, None);
}

/// A job that updated the bot has ended.
pub(crate) fn ended(ok: bool) {
    let mut now = NOW.lock().unwrap();
    let Some(r) = now.run.take() else { return };
    if ok && r.step == Step::Bot {
        let _ = std::fs::write(file(BOT_SECS), r.begun.elapsed().as_secs().to_string());
    }
    drop(now);
    if ok && r.whole { installed("") } else { tell(&mut NOW.lock().unwrap(), Value::Null) }
}
/// The whole install is done, with anything else there is to say. It's shown for half a minute.
pub(crate) fn installed(note: &str) {
    crate::history::note(concat!("DeskBudai ", env!("CARGO_PKG_VERSION"), " installed"), true);
    let v = json!({"done": true, "to": env!("CARGO_PKG_VERSION"), "line": note});
    let mut now = NOW.lock().unwrap();
    now.run = None;
    tell(&mut now, v);
    tokio::spawn(async {
        time::sleep(Duration::from_secs(30)).await;
        let mut now = NOW.lock().unwrap();
        if now.run.is_none() {
            tell(&mut now, Value::Null);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_goes_up() {
        let at: Vec<f32> = (0..2000).map(|s| likely(s as f32, 240.0)).collect();
        assert!(at[0] == 0.0 && (at[120] - 0.45).abs() < 0.01 && at.is_sorted() && at[1999] < 0.99);
        // through the three steps, however long each really takes
        let mut last = (0, u32::MAX);
        for step in [Step::Build, Step::Restart, Step::Bot] {
            for i in 0..=100 {
                let now = overall(step, i as f32 / 100.0, true, (240.0, 120.0));
                assert!(now.0 >= last.0 && now.1 <= last.1, "{step:?} {i}: {now:?} after {last:?}");
                last = now;
            }
        }
        assert_eq!(last, (99, 0));
        assert_eq!(overall(Step::Build, 0.0, true, (240.0, 120.0)), (0, 375));
        assert_eq!(overall(Step::Bot, 0.5, false, (240.0, 120.0)), (50, 60));
    }
}
