//! Release signatures (Ed25519). The build on GitHub signs DeskBudai-windows.zip with a key only its owner has, and the app
//! checks the download against the public half, `release_key.pub`, which is built in. While that file is empty (no key has
//! been made yet), the app can only compare the download with the checksum GitHub gives for it, and says so in its log.

use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};

const PUBLIC: &str = include_str!("../release_key.pub");
const SECRET_FILE: &str = "deskbot_release_key.txt";
/// The build reads the private half from here (a GitHub secret).
pub const SECRET_ENV: &str = "DESKBOT_RELEASE_KEY";

fn public() -> Option<&'static str> {
    PUBLIC.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))
}

/// Whether a release has to be signed to be installed.
pub fn needed() -> bool {
    public().is_some()
}

/// Whether the built-in release key is there and is a real one.
pub fn ready() -> bool {
    public().and_then(|p| B64.decode(p).ok()).and_then(|k| <[u8; 32]>::try_from(k).ok()).is_some_and(|k| VerifyingKey::from_bytes(&k).is_ok())
}

fn check_with(public: &str, bytes: &[u8], sig: &str) -> Result<()> {
    let key: [u8; 32] = B64.decode(public)?.try_into().map_err(|_| anyhow!("the built-in release key is damaged"))?;
    let sig = Signature::from_slice(&B64.decode(sig.trim()).context("the signature can't be read")?).context("the signature can't be read")?;
    VerifyingKey::from_bytes(&key)?.verify_strict(bytes, &sig).map_err(|_| anyhow!("the download isn't signed with DeskBudai's release key, so it wasn't installed"))
}

/// The version is signed along with the file, so an old release can't be passed off as a new one.
fn signed_bytes(tag: &str, file: &[u8]) -> Vec<u8> {
    use sha2::Digest;
    format!("deskbudai release {tag} {}", sha2::Sha256::digest(file).iter().map(|b| format!("{b:02x}")).collect::<String>()).into_bytes()
}

pub fn check(tag: &str, file: &Path, sig: &str) -> Result<()> {
    check_with(public().context("no release key")?, &signed_bytes(tag, &std::fs::read(file)?), sig)
}

/// `deskbot-bridge release-key`: make the key pair, once. The private half goes in a file to copy into GitHub and delete.
pub fn make_key() -> ! {
    let run = || -> Result<()> {
        // (an empty one is what an editor leaves when it's asked for a file that isn't there)
        if std::fs::metadata(SECRET_FILE).is_ok_and(|m| m.len() > 0) || needed() {
            bail!("there's a release key already. A new one would stop the apps out there from updating");
        }
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|e| anyhow!("no random numbers: {e}"))?;
        let key = SigningKey::from_bytes(&seed);
        std::fs::write(SECRET_FILE, B64.encode(seed))?;
        std::fs::write("release_key.pub", format!("# DeskBudai's release key (the public half: safe to share)\n{}\n", B64.encode(key.verifying_key().to_bytes())))?;
        println!("Made release_key.pub (commit it) and {SECRET_FILE} (private).");
        println!("On GitHub: Settings, Secrets and variables, Actions, New repository secret. Name it {SECRET_ENV} and paste what's in {SECRET_FILE}.");
        println!("Keep a copy somewhere safe, such as a password manager, then delete {SECRET_FILE}.");
        Ok(())
    };
    end(run())
}

/// `deskbot-bridge sign <file>`: write <file>.sig, for the release build. The version is this program's own.
pub fn sign_file(file: Option<String>) -> ! {
    let run = || -> Result<()> {
        let file = file.context("which file?")?;
        let seed: [u8; 32] = B64.decode(std::env::var(SECRET_ENV).with_context(|| format!("{SECRET_ENV} isn't set"))?.trim()).ok().and_then(|b| b.try_into().ok()).with_context(|| format!("{SECRET_ENV} isn't a key"))?;
        let key = SigningKey::from_bytes(&seed);
        let bytes = signed_bytes(&format!("v{}", env!("CARGO_PKG_VERSION")), &std::fs::read(&file)?);
        let sig = B64.encode(key.sign(&bytes).to_bytes());
        check_with(public().context("release_key.pub is empty")?, &bytes, &sig).context("the secret and release_key.pub don't match")?;
        std::fs::write(format!("{file}.sig"), sig)?;
        println!("signed {file}");
        Ok(())
    };
    end(run())
}

fn end(r: Result<()>) -> ! {
    if let Err(e) = &r {
        eprintln!("{e:#}");
    }
    std::process::exit(if r.is_ok() { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_real_release_passes() {
        let key = SigningKey::from_bytes(&[7; 32]);
        let public = B64.encode(key.verifying_key().to_bytes());
        let sig = B64.encode(key.sign(&signed_bytes("v1.2.3", b"zip")).to_bytes());
        assert!(check_with(&public, &signed_bytes("v1.2.3", b"zip"), &sig).is_ok());
        assert!(check_with(&public, &signed_bytes("v1.2.3", b"zap"), &sig).is_err(), "changed");
        assert!(check_with(&public, &signed_bytes("v1.2.4", b"zip"), &sig).is_err(), "an old one as a new one");
        let other = B64.encode(SigningKey::from_bytes(&[8; 32]).verifying_key().to_bytes());
        assert!(check_with(&other, &signed_bytes("v1.2.3", b"zip"), &sig).is_err(), "someone else's key");
        assert!(check_with(&public, &signed_bytes("v1.2.3", b"zip"), "").is_err());
    }
}
