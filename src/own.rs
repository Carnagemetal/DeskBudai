//! What one bot or one Companion has of its own, next to what they all share: a wake word, how that sounds, a voice, and the
//! group and room it's shown under. Kept with the bot (bots.rs) or the Companion (companions.rs).

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Config, bots, companions, voices};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Own {
    /// what wakes this one ("": the shared wake word)
    pub phrase: String,
    /// the same spelt as it's said, for a name that's heard as something else
    pub like: String,
    /// its voice, a file name from the list ("": the shared one)
    pub voice: String,
    /// a name you give a set of them
    pub group: String,
    /// where it is (a Companion's; a bot has its room)
    pub place: String,
}

/// 1 to 4 words, letters only.
pub fn phrase_ok(w: &str) -> Result<()> {
    let words = w.split_whitespace().count();
    if !(3..=32).contains(&w.chars().count()) || words == 0 || words > 4 || !w.chars().all(|c| c.is_alphabetic() || c == ' ' || c == '\'' || c == '-') {
        bail!("use 1 to 4 words, letters only, like \"Hey Desk bot\"");
    }
    Ok(())
}

/// What everyone's own wake words are now, with whose each is.
fn taken(cfg: &Config) -> Vec<(String, String)> {
    let mut l: Vec<(String, String)> = bots::all().into_iter().map(|b| (b.id, b.own.phrase)).collect();
    l.extend(companions::list(cfg).into_iter().map(|c| (c.id, c.own.phrase)));
    l.retain(|x| !x.1.is_empty());
    l
}

impl Own {
    /// A change from the app, for `id`. Nothing changes if any of it won't do.
    pub fn set(&mut self, id: &str, v: &Value, cfg: &Config) -> Result<()> {
        self.set_among(id, v, cfg, if v["phrase"].is_string() { taken(cfg) } else { vec![] })
    }
    fn set_among(&mut self, id: &str, v: &Value, cfg: &Config, taken: Vec<(String, String)>) -> Result<()> {
        let mut new = self.clone();
        if v["phrase"].is_string() {
            let w = bots::clean(&v["phrase"], 40);
            if w.eq_ignore_ascii_case(&cfg.voice.wake_phrase) {
                new.phrase.clear();
            } else {
                if !w.is_empty() {
                    phrase_ok(&w)?;
                }
                if taken.iter().any(|(i, p)| i != id && p.eq_ignore_ascii_case(&w)) {
                    bail!("something else answers to \u{201c}{w}\u{201d} already");
                }
                new.phrase = w;
            }
        }
        if v["like"].is_string() {
            let w = bots::clean(&v["like"], 40);
            if !w.is_empty() {
                phrase_ok(&w)?;
            }
            new.like = w;
        }
        if let Some(f) = v["voice"].as_str() {
            if !f.is_empty() && !voices::installed().iter().any(|x| x["file"] == f) {
                bail!("that voice isn't installed");
            }
            new.voice = f.into();
        }
        if v["group"].is_string() {
            new.group = bots::clean(&v["group"], 24);
        }
        if v["place"].is_string() {
            new.place = bots::clean(&v["place"], 24);
        }
        *self = new;
        Ok(())
    }
    /// It wakes or speaks in a way of its own.
    pub fn speaks(&self) -> bool {
        !self.phrase.is_empty() || !self.voice.is_empty()
    }
    /// The settings with its own wake word and voice in them.
    pub fn apply(&self, c: &mut Config) {
        if !self.phrase.is_empty() {
            c.voice.wake_phrase = self.phrase.clone();
        }
        // (one that has been deleted since: the shared voice)
        if let Some(tts) = Some(&self.voice).filter(|v| !v.is_empty()).and_then(|v| voices::swapped(&c.voice.tts, v)) {
            c.voice.tts = tts;
            c.voice.own_voice = true;
        }
    }
    /// The words that wake it, and for each whether it's the only one they're for.
    pub fn phrases(&self, cfg: &Config) -> Vec<(String, bool)> {
        let own = !self.phrase.is_empty();
        let mut l = vec![(cfg.voice.wake_phrase.clone(), own)];
        if !self.like.is_empty() {
            l.push((self.like.clone(), own));
        }
        l
    }
}

/// This one's, a bot's or a Companion's.
pub fn of(id: &str, cfg: &Config) -> Own {
    if companions::is(id) { companions::own(id, cfg) } else { bots::get(id).map(|b| b.own).unwrap_or_default() }
}
/// Its wake word was changed: its screen shows the new one.
pub fn told(id: &str) {
    crate::sounds::tell_one(id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cfg() -> Config {
        serde_json::from_value(json!({"token": "x", "pages": [], "voice": {"wake_phrase": "Hey Desk bot"}})).unwrap()
    }
    fn set(o: &mut Own, v: Value, taken: &[(&str, &str)]) -> Result<()> {
        o.set_among("main", &v, &cfg(), taken.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect())
    }

    #[test]
    fn its_own_words() {
        let (mut o, mut c) = (Own::default(), cfg());
        assert_eq!(o.phrases(&c), [("Hey Desk bot".to_string(), false)], "shared: several may answer");
        set(&mut o, json!({"phrase": " Hey  Pebble ", "like": "Hey Pebbel"}), &[]).unwrap();
        o.apply(&mut c);
        assert_eq!(o.phrases(&c), [("Hey Pebble".to_string(), true), ("Hey Pebbel".to_string(), true)], "only this one's");
        // the shared one again, however it's typed
        set(&mut o, json!({"phrase": "hey desk bot"}), &[]).unwrap();
        assert!(o.phrase.is_empty() && !o.speaks());
        assert_eq!(o.phrases(&cfg())[1], ("Hey Pebbel".to_string(), false));
    }
    #[test]
    fn what_wont_do() {
        let mut o = Own { group: "Home".into(), ..Own::default() };
        let was = o.clone();
        assert!(set(&mut o, json!({"phrase": "Hey Sprout", "group": "Work"}), &[("desk", "hey sprout")]).is_err(), "somebody else's");
        assert!(set(&mut o, json!({"group": "Work", "phrase": "Hey R2D2"}), &[]).is_err());
        assert!(set(&mut o, json!({"like": "one two three four five"}), &[]).is_err());
        assert_eq!(o, was, "all or nothing");
        // its own again is fine
        set(&mut o, json!({"phrase": "Hey Pip", "place": "Study\u{7}"}), &[("main", "Hey Pip")]).unwrap();
        assert_eq!((o.phrase.as_str(), o.place.as_str()), ("Hey Pip", "Study"));
    }
}
