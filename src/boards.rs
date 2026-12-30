//! The boards there's firmware for. Each has a description of its pins and chips in deskbot-fw/src/boards/, and a firmware
//! of its own, built with the feature named here. A bot is only ever sent the one for its board.

use serde_json::{Value, json};

#[derive(Debug, PartialEq)]
pub struct Kind {
    /// what its firmware calls itself (`NAME` in its description)
    pub id: &'static str,
    /// what people call it
    pub name: &'static str,
    /// the feature its firmware is built with
    pub feature: &'static str,
    /// its ready-made firmware in the download: this, then -full.bin or -app.bin
    pub file: &'static str,
}
/// The first is the usual one: the one that firmware from before it said is on.
pub static BOARDS: [Kind; 2] = [
    Kind { id: "waveshare-s3-amoled-2.16", name: "Waveshare AMOLED 2.16", feature: "waveshare-amoled-216", file: "deskbudai-fw" },
    Kind { id: "devkitc-s3-n16r8", name: "ESP32-S3 DevKitC-1 N16R8, No Screen", feature: "devkitc-s3", file: "deskbudai-fw-devkitc-s3" },
];

pub fn usual() -> &'static Kind {
    &BOARDS[0]
}
pub fn get(id: &str) -> Option<&'static Kind> {
    BOARDS.iter().find(|b| b.id == id)
}
/// The board a bot says it is, in its settings or over USB: None if there's no firmware for it here, or it hasn't said
/// anything yet. One that gives its version and no board has firmware from before it said, so it's on the usual one.
pub fn of(says: &Value) -> Option<&'static Kind> {
    match &says["board"] {
        Value::Null => says["version"].is_string().then(usual),
        b => get(b.as_str()?),
    }
}
/// What to call the board it says it is, for a person.
pub fn called(says: &Value) -> String {
    match (of(says), says["board"].as_str()) {
        (Some(k), _) => k.name.into(),
        (None, Some(b)) => b.chars().filter(|c| c.is_ascii_graphic()).take(40).collect(),
        _ => "a board that can't say what it is".into(),
    }
}
/// The board to flash over USB. `says`: what the bot on the cable answered, if it did. `chosen`: the one picked for it, and
/// `sure` what it said when you were asked, if you said it's really the chosen one. With none chosen, it's what it says it is,
/// and `known` if it can't say. An error is what it says it is, when that isn't the chosen one.
pub fn on_cable(says: Option<&Value>, chosen: Option<&'static Kind>, sure: Option<&str>, known: &'static Kind) -> Result<&'static Kind, String> {
    match (says, chosen) {
        (None, c) => Ok(c.unwrap_or(known)),
        (Some(s), None) => of(s).ok_or_else(|| called(s)),
        (Some(s), Some(c)) if of(s) == Some(c) || sure == Some(called(s).as_str()) => Ok(c),
        (Some(s), _) => Err(called(s)),
    }
}
/// Is this firmware for this board? The name it gives itself is in it.
pub fn is_in(image: &[u8], board: &Kind) -> bool {
    image.windows(board.id.len()).any(|w| w == board.id.as_bytes())
}
/// For the app's list.
pub fn list() -> Value {
    BOARDS.iter().map(|b| json!({"id": b.id, "name": b.name})).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn as_the_firmware_says() {
        let of_board = [include_str!("../deskbot-fw/src/boards/waveshare_amoled_216.rs"), include_str!("../deskbot-fw/src/boards/devkitc_s3.rs")];
        let (features, release) = (include_str!("../deskbot-fw/Cargo.toml"), include_str!("../.github/workflows/release.yml"));
        for (b, text) in BOARDS.iter().zip(of_board) {
            assert!(text.contains(&format!("pub const NAME: &str = \"{}\";", b.id)), "{}", b.id);
            assert!(features.contains(&format!("\n{} = []", b.feature)), "{}", b.feature);
            assert!(release.contains(&format!("{} {}\n", b.feature, b.file)), "{} isn't in the download", b.file);
        }
        assert!(features.contains(&format!("default = [\"{}\"]", usual().feature)));
    }
    #[test]
    fn whose_firmware() {
        assert_eq!(of(&json!({"version": "0.9.27"})), Some(usual()), "from before it said");
        assert_eq!(of(&json!({"board": "devkitc-s3-n16r8"})).map(|b| b.feature), Some("devkitc-s3"));
        assert!(of(&json!({"board": "another"})).is_none() && of(&json!({"board": 7})).is_none());
        assert!(of(&Value::Null).is_none() && of(&json!({"wifi": "ok"})).is_none(), "nothing said yet isn't the usual one");
    }
    #[test]
    fn over_usb() {
        let (w, d) = (&BOARDS[0], &BOARDS[1]);
        let (old, says_w, says_d) = (json!({"version": "0.9.20"}), json!({"version": "1", "board": w.id}), json!({"version": "1", "board": d.id}));
        assert_eq!(on_cable(None, Some(d), None, w), Ok(d), "a blank one is what you chose");
        assert_eq!(on_cable(None, None, None, d), Ok(d), "or what it was last time");
        assert_eq!(on_cable(Some(&says_d), None, None, w), Ok(d));
        assert_eq!(on_cable(Some(&says_d), Some(d), None, w), Ok(d));
        assert_eq!(on_cable(Some(&says_w), Some(d), None, w), Err(w.name.into()), "never quietly another");
        assert_eq!(on_cable(Some(&old), Some(d), None, w), Err(w.name.into()), "nor on one that's from before it said");
        assert_eq!(on_cable(Some(&says_w), Some(d), Some(w.name), w), Ok(d), "unless you're sure");
        assert_eq!(on_cable(Some(&json!({"version": "1", "board": "x"})), Some(d), Some(w.name), w), Err("x".into()), "of that one");
        assert!(on_cable(Some(&Value::Null), None, None, w).is_err());
    }
    #[test]
    fn whose_image() {
        let image = [&[0xE9, 0][..], BOARDS[1].id.as_bytes(), &[7]].concat();
        assert!(is_in(&image, &BOARDS[1]) && !is_in(&image, &BOARDS[0]) && !is_in(&[], &BOARDS[0]));
    }
}
