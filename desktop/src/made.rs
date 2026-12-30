//! What bots may do: a question with buttons of its own on the card (Allow Once, Always Allow, Not Now and the like), and
//! what a bot has made: a picture or a new document, with buttons under it. Both come from the bridge.

use std::sync::Mutex;

use crate::json::Json;
use crate::pics::Pic;

/// The card that's up with buttons of its own: its number, its heading, and each button's words and key.
#[derive(Clone, Default)]
pub struct Card {
    pub id: u32,
    pub head: String,
    pub choices: Vec<(String, String)>,
}
pub static CARD: Mutex<Option<Card>> = Mutex::new(None);

#[derive(Clone, PartialEq, Default, Debug)]
pub struct Made {
    pub id: u32,
    pub picture: Option<Pic>,
    /// what Another One asks
    pub again: Option<String>,
}
pub static NEW: Mutex<Vec<Made>> = Mutex::new(Vec::new());

/// A message from the bridge. True when it was only for here; the card goes on to be read as any other.
pub fn read(v: &Json) -> bool {
    match v.str("t") {
        Some("made") => {
            let picture = v.str("jpeg").and_then(decode).and_then(|b| Pic::new(&b).ok());
            let again = v.str("again").map(String::from);
            NEW.lock().unwrap().push(Made { id: v.num("id").unwrap_or(0.0) as u32, picture, again });
            true
        }
        Some("permit") => {
            if v.bool("on") == Some(true) {
                let choices: Vec<(String, String)> = v.arr("choices").iter().filter_map(|c| match c {
                    Json::Arr(p) => Some((p.first()?.as_str()?.to_string(), p.get(1)?.as_str()?.to_string())),
                    _ => None,
                }).take(4).collect();
                let card = Card { id: v.num("id").unwrap_or(0.0) as u32, head: v.str("head").unwrap_or("").into(), choices };
                *CARD.lock().unwrap() = Some(card).filter(|c| !c.choices.is_empty());
            }
            false
        }
        _ => false,
    }
}

fn decode(t: &str) -> Option<Vec<u8>> {
    let (mut out, mut bits, mut n) = (Vec::with_capacity(t.len() * 3 / 4), 0u32, 0);
    for c in t.bytes().take_while(|c| *c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        (bits, n) = (bits << 6 | u32::from(v), n + 6);
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_comes_back() {
        assert_eq!(super::decode("aGVsbG8gdGhlcmU="), Some(b"hello there".to_vec()));
        assert_eq!(super::decode("a b"), None);
    }
}
