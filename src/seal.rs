//! The files with secrets in them (the API keys, the Wi-Fi password). On Windows they are encrypted with Windows' own
//! protection (DPAPI), so only the same user on the same PC can read them. Elsewhere they are plain JSON.
//!
//! An encrypted file starts with `MAGIC`. One without it is from an older version: it's read as plain JSON, and
//! encrypted the next time it's saved.

use std::path::Path;

use anyhow::Result;
use serde::{Serialize, de::DeserializeOwned};

const MAGIC: &[u8] = b"DPAPI1\n";

/// What's in a file, as `files::load`: one that can't be decrypted (another PC or Windows user) is put aside, not lost.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    crate::files::load_with(path, |t| match t.strip_prefix(MAGIC) {
        Some(sealed) => unseal(sealed),
        None => Ok(t),
    })
}

/// The start of a sealed word inside a settings file that is otherwise plain (the link token in deskbot_config.json).
const WORD: &str = "dpapi:";

/// Seal one word for a settings file. On Windows only this user on this PC can read it; elsewhere it stays as it is.
pub fn word(plain: &str) -> Result<String> {
    use base64::Engine;
    if !cfg!(windows) || plain.is_empty() {
        return Ok(plain.into());
    }
    let sealed = seal(plain.as_bytes().to_vec())?;
    let w = format!("{WORD}{}", base64::engine::general_purpose::STANDARD.encode(sealed.strip_prefix(MAGIC).unwrap_or(&sealed)));
    // the plain one is about to be written over: only once it's certain that this one opens
    anyhow::ensure!(open_word(&w) == plain, "Windows encrypted it, but couldn't open it again");
    Ok(w)
}

/// What a sealed word says. One that isn't sealed is from an older version, or typed by hand, and is taken as it is. One
/// that can't be opened (from another PC or user) is "": nothing is let in with an empty token.
pub fn open_word(t: &str) -> String {
    use base64::Engine;
    let Some(b) = t.strip_prefix(WORD) else { return t.into() };
    let sealed = base64::engine::general_purpose::STANDARD.decode(b).unwrap_or_default();
    match unseal(&sealed).map(String::from_utf8) {
        Ok(Ok(s)) => s,
        _ => {
            tracing::warn!("the saved link token can't be opened: it may be from another PC or Windows user");
            String::new()
        }
    }
}

/// A sealed word that can't be opened here. (A missing or plain one isn't locked.)
pub fn word_is_locked(v: &serde_json::Value) -> bool {
    v.as_str().is_some_and(|t| t.starts_with(WORD) && open_word(t).is_empty())
}

pub fn word_is_sealed(t: &str) -> bool {
    t.is_empty() || t.starts_with(WORD)
}

/// For serde: a word that may be sealed, and a list of them.
pub fn de_word<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(open_word(&<String as serde::Deserialize>::deserialize(d)?))
}
pub fn de_words<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let l = <Vec<String> as serde::Deserialize>::deserialize(d)?;
    Ok(l.iter().map(|t| open_word(t)).filter(|t| !t.is_empty()).collect())
}

/// Whether the file on disk is encrypted (it starts with the seal marker). False for a plain or missing file.
pub fn is_sealed(path: &Path) -> bool {
    std::fs::read(path).map(|b| b.starts_with(MAGIC)).unwrap_or(false)
}

/// Encrypt a file an older version left plain, without waiting for it to be saved again. A missing or damaged one is
/// left alone (`load` puts a damaged one aside). Does nothing off Windows.
pub fn seal_old(path: &Path) -> Result<()> {
    if !cfg!(windows) || is_sealed(path) {
        return Ok(());
    }
    let plain = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    match serde_json::from_slice::<serde_json::Value>(&plain) {
        Ok(v) => write(path, &v),
        Err(_) => Ok(()),
    }
}

/// Write the whole file, encrypted, or leave the old one as it was. Never falls back to plain text on Windows.
pub fn write<T: Serialize>(path: &Path, v: &T) -> Result<()> {
    let bytes = seal(serde_json::to_string_pretty(v)?.into_bytes())?;
    Ok(crate::files::write_bytes(path, &bytes)?)
}

#[cfg(windows)]
fn seal(plain: Vec<u8>) -> Result<Vec<u8>> {
    let mut out = MAGIC.to_vec();
    out.extend(dpapi::run(&plain, true).map_err(|e| anyhow::anyhow!("Windows couldn't encrypt it ({e})"))?);
    Ok(out)
}
#[cfg(not(windows))]
fn seal(plain: Vec<u8>) -> Result<Vec<u8>> {
    Ok(plain)
}

#[cfg(windows)]
fn unseal(sealed: &[u8]) -> Result<Vec<u8>> {
    dpapi::run(sealed, false).map_err(|e| anyhow::anyhow!("Windows can't decrypt it, so it may be from another PC or user ({e})"))
}
#[cfg(not(windows))]
fn unseal(_: &[u8]) -> Result<Vec<u8>> {
    anyhow::bail!("it was encrypted by Windows, and can only be read there")
}

#[cfg(windows)]
mod dpapi {
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    /// CRYPT_INTEGER_BLOB
    #[repr(C)]
    struct Blob {
        len: u32,
        data: *mut u8,
    }

    #[link(name = "crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(input: *const Blob, about: *const u16, entropy: *const Blob, reserved: *const c_void, prompt: *const c_void, flags: u32, out: *mut Blob) -> i32;
        fn CryptUnprotectData(input: *const Blob, about: *mut *mut u16, entropy: *const Blob, reserved: *const c_void, prompt: *const c_void, flags: u32, out: *mut Blob) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LocalFree(mem: *mut c_void) -> *mut c_void;
    }
    /// Fail rather than show a window. (Without CRYPTPROTECT_LOCAL_MACHINE, it's for this Windows user only.)
    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    /// Encrypt (`protect`) or decrypt.
    pub fn run(bytes: &[u8], protect: bool) -> std::io::Result<Vec<u8>> {
        let len = u32::try_from(bytes.len()).map_err(std::io::Error::other)?;
        let input = Blob { len, data: bytes.as_ptr().cast_mut() };
        let mut out = Blob { len: 0, data: null_mut() };
        // SAFETY: `input` points at `bytes`, which Windows only reads; the optional pointers are null, as documented.
        // On success `out` is a LocalAlloc'd block of `out.len` bytes: copied, then freed once.
        unsafe {
            let ok = if protect {
                CryptProtectData(&input, null(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
            } else {
                CryptUnprotectData(&input, null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
            };
            if ok == 0 || out.data.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let v = std::slice::from_raw_parts(out.data, out.len as usize).to_vec();
            LocalFree(out.data.cast());
            Ok(v)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    type Keys = BTreeMap<String, String>;

    fn folder(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("deskbot-seal-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn round_trip() {
        let d = folder("round");
        let p = d.join("deskbot_keys.json");
        assert!(load::<Keys>(&p).unwrap().is_empty()); // no file yet
        let keys = Keys::from([("openai".into(), "made-up-kéy".into())]);
        write(&p, &keys).unwrap();
        assert_eq!(load::<Keys>(&p).unwrap(), keys);
        let raw = std::fs::read(&p).unwrap();
        assert_eq!(raw.starts_with(MAGIC), cfg!(windows));
        assert_eq!(raw.windows(7).any(|w| w == b"made-up"), !cfg!(windows));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn words() {
        let w = word("made-up-token").unwrap();
        assert_eq!(w.starts_with(WORD), cfg!(windows));
        assert_eq!(open_word(&w), "made-up-token");
        assert_eq!(open_word("typed-by-hand"), "typed-by-hand");
        // one that can't be opened never lets anything in
        assert_eq!(open_word("dpapi:bm90IGl0"), "");
        assert_eq!(open_word("dpapi:"), "");
        let locked = |t: &str| word_is_locked(&serde_json::json!(t));
        assert!(locked("dpapi:bm90IGl0") && !locked("") && !locked("change-me") && !word_is_locked(&serde_json::Value::Null) && !locked(&w));
    }

    #[test]
    fn older_plain_file_is_read() {
        let d = folder("old");
        let p = d.join("deskbot_keys.json");
        std::fs::write(&p, r#"{"openai": "made-up-key"}"#).unwrap();
        let keys = load::<Keys>(&p).unwrap();
        assert_eq!(keys["openai"], "made-up-key");
        write(&p, &keys).unwrap(); // saved again: still readable
        assert_eq!(load::<Keys>(&p).unwrap(), keys);
        // one from an older version is sealed at start-up, and still reads the same
        std::fs::write(&p, r#"{"openai": "made-up-key"}"#).unwrap();
        seal_old(&p).unwrap();
        assert_eq!(is_sealed(&p), cfg!(windows));
        assert_eq!(load::<Keys>(&p).unwrap(), keys);
        // the Wi-Fi file is read as "one, or none"
        std::fs::write(&p, r#"{"ssid":"Home","password":"x","ip":[192,168,1,2],"port":8765,"token":"t"}"#).unwrap();
        assert_eq!(load::<Option<crate::provision::NetRec>>(&p).unwrap().unwrap().ssid, "Home");
        assert!(!d.join("deskbot_keys.unread.json").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn one_that_wont_decrypt_is_kept() {
        let d = folder("other");
        let p = d.join("deskbot_keys.json");
        let bad = [MAGIC, b"from another PC"].concat();
        std::fs::write(&p, &bad).unwrap();
        assert!(load::<Keys>(&p).unwrap().is_empty());
        assert!(!p.exists());
        assert_eq!(std::fs::read(d.join("deskbot_keys.unread.json")).unwrap(), bad);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
