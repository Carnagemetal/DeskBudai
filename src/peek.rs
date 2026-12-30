//! A coding job has something to say: the bots' own nudge for it. Their eyes glance down at a banner, "Needs You" until it's
//! tapped or seen to on the PC, or "Job Done" for ten seconds. It only says so: Allow, Deny and Go are on the PC.
//!
//! A bot in the job's own task group says it in its pill instead (`marks.rs`), and only has the sound.
//!
//! Only for bots that may show private things. Older firmware and the Companion have the ordinary message there has always been.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Value, json};

use crate::app::hub;

/// How long "Job Done" is up on a bot (ui.rs there), and a moment more: then what still waits is back.
const DONE: Duration = Duration::from_secs(11);
const NAME: usize = 60;

struct Need {
    n: u32,
    job: String,
    group: String,
    name: String,
}
#[derive(Default)]
struct Peeks {
    /// the bots that can show it
    can: HashSet<String>,
    /// what still needs somebody, the newest last
    needs: Vec<Need>,
    last: u32,
}
impl Peeks {
    fn number(&mut self) -> u32 {
        // (not one that a bot has had before the bridge was started again)
        self.last = if self.last == 0 { (chrono::Utc::now().timestamp() % 1_000_000_000) as u32 } else { self.last } + 1;
        self.last
    }
    /// A job's turn is over, or it asks something. What the bots are told.
    fn say(&mut self, job: &str, group: &str, name: &str, done: bool) -> Value {
        self.needs.retain(|p| p.job != job);
        let n = self.number();
        if !done {
            self.needs.push(Need { n, job: job.into(), group: group.into(), name: name.into() });
        }
        json!({"t": "peek", "n": n, "kind": if done { "done" } else { "needs" }, "name": name})
    }
    /// What's still to be seen to, but for those that show it in another way (`other`: by their group). With nothing, the
    /// banner goes.
    fn now(&self, other: impl Fn(&str) -> bool) -> Value {
        self.needs.iter().rfind(|p| !other(&p.group)).map_or(json!({"t": "peek"}), |p| json!({"t": "peek", "n": p.n, "kind": "needs", "name": p.name}))
    }
    /// Drop those that have been seen to. Were there any?
    fn keep(&mut self, f: impl Fn(u32, &str) -> bool) -> bool {
        let up = self.needs.len();
        self.needs.retain(|p| f(p.n, &p.job));
        up != self.needs.len()
    }
}
static PEEKS: Mutex<Option<Peeks>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Peeks) -> T) -> T {
    f(PEEKS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default())
}
/// The bots here that may have it: those that can show it, and the others.
fn bots() -> (Vec<String>, Vec<String>) {
    let l: Vec<String> = crate::bots::all().into_iter().filter(|b| b.private && hub().here(&b.id)).map(|b| b.id).collect();
    with(|p| l.into_iter().partition(|id| p.can.contains(id)))
}
fn show(on: &[String], v: &Value) {
    for id in on {
        hub().send_to(id, v.clone());
    }
}
fn now_for(id: &str) -> Value {
    // (the groups first: that looks things up elsewhere, so never from under the lock)
    let groups: HashSet<String> = with(|p| p.needs.iter().map(|n| n.group.clone()).collect());
    let mine: HashSet<String> = groups.into_iter().filter(|g| crate::marks::has_words(id, g)).collect();
    with(|p| p.now(|g| mine.contains(g)))
}
/// Each has what's still to be seen to.
fn show_now() {
    for id in bots().0 {
        let v = now_for(&id);
        hub().send_to(&id, v);
    }
}
/// The first line of what the job was asked.
fn short(text: &str) -> String {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("A coding job");
    if line.chars().count() <= NAME { line.into() } else { line.chars().take(NAME - 1).collect::<String>().trim_end().to_string() + "\u{2026}" }
}

/// A bot has connected.
pub fn arrived(id: &str, can: bool) {
    with(|p| if can { p.can.insert(id.into()) } else { p.can.remove(id) });
    let now = now_for(id);
    if can && now["n"].is_number() && crate::bots::live(id).is_some_and(|b| b.private) {
        hub().send_to(id, now);
    }
}
/// A job's turn has ended. `words` is the ordinary message, with the face that goes with it; `task` is what the job was asked.
/// A meeting or a focus session keeps it for later, as it does every message.
pub fn job(id: &str, group: &str, task: &str, done: bool, (words, mood, bad): (&str, &str, bool)) {
    let (peeks, others) = bots();
    if peeks.is_empty() || crate::meeting::holding() {
        return crate::extras::tell(words, mood, bad);
    }
    // (those in the job's group have it in their pill)
    let (pills, banners): (Vec<String>, Vec<String>) = peeks.into_iter().partition(|b| crate::marks::has_words(b, group));
    let v = with(|p| p.say(id, group, &short(task), done));
    show(&banners, &v);
    let mut sound = [banners, pills].concat();
    sound.retain(|b| crate::marks::chimes(b, group));
    beep(&sound, if bad { "error" } else { "done" });
    // (named, so that the Companion has it once, and the ones with the banner don't have it at all)
    let mut rest = others;
    let desk = crate::bots::DESK.to_string();
    if hub().lead_desk().is_none_or(|d| crate::marks::chimes(&d, group)) {
        rest.push(desk);
    } else {
        crate::extras::tell_quietly_on(&[desk], words, mood);
    }
    if !rest.is_empty() {
        crate::extras::tell_on(&rest, words, mood, bad);
    }
    if done {
        tokio::spawn(async {
            tokio::time::sleep(DONE).await;
            show_now();
        });
    }
}
/// (With nobody named it would go to all of them.)
fn beep(on: &[String], kind: &str) {
    if !on.is_empty() {
        crate::extras::to(on, json!({"t": "beep", "kind": kind, "via": ""}));
    }
}
/// It waits for Allow or Deny. The Companion has a card for that, and so do bots that may be asked: this is for the others.
pub fn asks(id: &str, group: &str, task: &str) {
    let mut peeks = bots().0;
    peeks.retain(|b| !crate::bots::live(b).is_some_and(|b| crate::bots::can_permit(&b)));
    let v = with(|p| p.say(id, group, &short(task), false));
    let (pills, banners): (Vec<String>, Vec<String>) = peeks.into_iter().partition(|b| crate::marks::has_words(b, group));
    show(&banners, &v);
    let mut sound = [banners, pills].concat();
    sound.retain(|b| crate::marks::chimes(b, group));
    beep(&sound, "done");
}
/// The jobs have changed: those that no longer wait for anybody are done with.
pub fn look(waits: impl Fn(&str) -> bool) {
    if with(|p| p.keep(|_, job| waits(job))) {
        show_now();
    }
}
/// The banner was tapped on a bot: it goes from all of them.
pub fn tapped(bot: &str, n: u64) {
    if crate::bots::live(bot).is_some_and(|b| b.private) && with(|p| p.keep(|x, _| x as u64 != n)) {
        show_now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all(_: &str) -> bool {
        false
    }
    #[test]
    fn the_newest_is_up_and_the_one_before_comes_back() {
        let mut p = Peeks::default();
        assert_eq!(p.now(all), json!({"t": "peek"}), "nothing");
        let a = p.say("ja", "ta", "Add a search box", false);
        assert_eq!((a["kind"].as_str(), a["name"].as_str()), (Some("needs"), Some("Add a search box")));
        assert!(a["n"].as_i64().is_some_and(|n| n > 0 && n < i32::MAX as i64));
        let b = p.say("jb", "tb", "Dark mode", false);
        assert_eq!(p.now(all), b);
        assert_eq!(p.now(|g| g == "tb"), a, "a bot in that group has it in its pill, and the other one as a banner");
        let c = p.say("jc", "tb", "Icons", true);
        assert_eq!((c["kind"].as_str(), p.now(all)), (Some("done"), b.clone()), "one that's done doesn't wait");
        assert!(p.keep(|_, j| j != "ja") && p.now(all) == b, "the one behind it was answered: the same stays up");
        assert!(p.keep(|n, _| n as u64 != b["n"].as_u64().unwrap()) && p.now(all) == json!({"t": "peek"}));
        assert!(!p.keep(|_, _| false), "there were none");
    }
    #[test]
    fn a_job_that_ends_takes_its_question_away() {
        let mut p = Peeks::default();
        p.say("ja", "ta", "Icons", false);
        p.say("ja", "ta", "Icons", true);
        assert!(p.needs.is_empty());
    }
    #[test]
    fn a_name_is_one_short_line() {
        assert_eq!(short("\n  Add a search box \nwith an icon"), "Add a search box");
        assert_eq!(short(""), "A coding job");
        assert!(short(&"word ".repeat(40)).chars().count() <= NAME);
    }
}
