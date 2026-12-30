//! Reading and writing the bridge's own files, so that none is ever written over because it couldn't be read.

use std::io::{ErrorKind, Write};
use std::path::Path;

use anyhow::{Result, anyhow, bail};
use serde::{Serialize, de::DeserializeOwned};
use tracing::warn;

/// What's in a file, or nothing if there's no such file. One that makes no sense is put aside as "unread". An error if
/// there is one that can't be read or put aside: it must never be written over.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    load_with(path, Ok)
}

/// The same, for a file that isn't plain text: `open` turns what's on the disk into JSON. One it can't open is put aside too.
pub fn load_with<T: DeserializeOwned + Default>(path: &Path, open: impl FnOnce(Vec<u8>) -> Result<Vec<u8>>) -> Result<T> {
    let t = match std::fs::read(path) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(T::default()),
        Err(e) => bail!("it can't be read just now ({e})"),
    };
    let t = match open(t) {
        Ok(t) => t,
        Err(e) => {
            aside(path)?;
            warn!("{}: {e}; it's kept beside it as \"unread\"", name(path));
            return Ok(T::default());
        }
    };
    match serde_json::from_slice(&t) {
        Ok(v) => Ok(v),
        Err(e) => {
            let line = e.line(); // (not the error itself: it can quote what's in the file)
            aside(path)?;
            warn!("{}: can't make sense of line {line}; it's kept beside it as \"unread\"", name(path));
            Ok(T::default())
        }
    }
}

/// Move a damaged file out of the way. One put aside earlier is kept too.
pub fn aside(path: &Path) -> Result<()> {
    let to = (1..).map(|n| path.with_extension(if n == 1 { "unread.json".to_string() } else { format!("unread{n}.json") })).find(|p| !p.exists()).unwrap_or_default();
    std::fs::rename(path, to).map_err(|e| anyhow!("it can't be read, or put aside ({e})"))
}

fn name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Write a whole file, or leave the old one as it was. It's on the disk before it takes the old one's place, so a power
/// cut can't leave an empty one.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    write_bytes(path, text.as_bytes())
}

/// The same, for a file that isn't text.
pub fn write_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

/// A file in the temp folder that is only needed for a moment (a recording, a screenshot). It's deleted when this goes,
/// whatever happened in between. A program that was just stopped can hold on to it a little longer, so it's tried again.
pub struct Passing(pub std::path::PathBuf);
impl Drop for Passing {
    fn drop(&mut self) {
        let left = |p: &Path| std::fs::remove_file(p).is_err_and(|e| e.kind() != ErrorKind::NotFound);
        if left(&self.0) {
            let p = self.0.clone();
            std::thread::spawn(move || {
                for _ in 0..20 {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    if !left(&p) {
                        return;
                    }
                }
                warn!("a passing file couldn't be deleted: {}", name(&p));
            });
        }
    }
}

/// A name to move a running program aside to: `x.old.exe`, or `x.old2.exe` and so on while earlier ones are still
/// running (Claude keeps `mcp` open) and so can't be removed.
pub fn spare(exe: &Path) -> std::path::PathBuf {
    let name = |n: u32| exe.with_extension(format!("old{}.exe", if n == 1 { String::new() } else { n.to_string() }));
    let mut free = None;
    for n in 1..=9 {
        let p = name(n);
        if (std::fs::remove_file(&p).is_ok() || !p.exists()) && free.is_none() {
            free = Some(p);
        }
    }
    free.unwrap_or_else(|| name(1))
}

/// At start-up: delete recordings and pictures left in the temp folder by a bridge that was stopped in the middle.
pub fn sweep(dir: &Path) {
    let Ok(all) = std::fs::read_dir(dir) else { return };
    for f in all.flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        let ours = n.ends_with(".wav") && ["deskbot_voice_", "deskbot_say_", "deskbot_win_"].iter().any(|s| n.starts_with(s)) || n.ends_with(".png") && n.starts_with("deskbudai_screen_") || n.starts_with("deskbudai_pic_");
        if ours && f.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// Something kept in memory and in a file. While the file can't be read, changes stay in memory; they join what's in the
/// file as soon as it can be.
#[derive(Default)]
pub struct Kept<T> {
    v: T,
    read: bool,
    told: bool,
}

/// Look at it or change it, and save what's changed. `join`: add what was made in the meantime to what was in the file.
pub fn kept<T: Default + Serialize + DeserializeOwned, R>(slot: &mut Option<Kept<T>>, path: &Path, join: impl FnOnce(&mut T, T), f: impl FnOnce(&mut T) -> R) -> R {
    let k = slot.get_or_insert_with(Kept::default);
    let text = |v: &T| serde_json::to_string_pretty(v).ok();
    let mut was = text(&k.v);
    if !k.read {
        match load(path) {
            Ok(v) => {
                was = text(&v);
                let mine = std::mem::replace(&mut k.v, v);
                join(&mut k.v, mine);
                k.read = true;
            }
            Err(e) if !k.told => {
                warn!("{}: {e}; trying again", name(path));
                k.told = true;
            }
            Err(_) => {}
        }
    }
    let out = f(&mut k.v);
    if k.read && let Some(now) = text(&k.v).filter(|n| Some(n) != was.as_ref()) && let Err(e) = write(path, &now) {
        warn!("{}: can't save: {e}", name(path));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passing_files_go() {
        let d = std::env::temp_dir().join(format!("deskbot-passing-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("deskbot_voice_1_0.wav");
        std::fs::write(&p, "x").unwrap();
        drop(Passing(p.clone()));
        assert!(!p.exists());
        // left from before: ours go, others stay
        let other = d.join("holiday.wav");
        std::fs::write(&p, "x").unwrap();
        std::fs::write(&other, "x").unwrap();
        sweep(&d);
        assert!(!p.exists() && other.exists());
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn nothing_is_written_over() {
        let d = std::env::temp_dir().join(format!("deskbot-files-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("deskbot_day.json");
        let join = |a: &mut Vec<u32>, b: Vec<u32>| a.extend(b);
        let add = |slot: &mut Option<Kept<Vec<u32>>>, n: u32| kept(slot, &p, join, |l| { l.push(n); l.clone() });
        // damaged: kept beside it
        std::fs::write(&p, "[1,").unwrap();
        let mut slot = None;
        assert_eq!(add(&mut slot, 2), [2]);
        assert_eq!(std::fs::read_to_string(d.join("deskbot_day.unread.json")).unwrap(), "[1,");
        assert_eq!(load::<Vec<u32>>(&p).unwrap(), [2]);
        // there, but it can't be read (a folder stands in for a locked file): left alone, then joined
        std::fs::remove_file(&p).unwrap();
        std::fs::create_dir(&p).unwrap();
        let mut slot = None;
        assert_eq!(add(&mut slot, 3), [3]);
        assert!(p.is_dir());
        std::fs::remove_dir(&p).unwrap();
        std::fs::write(&p, "[1]").unwrap();
        assert_eq!(add(&mut slot, 4), [1, 3, 4]);
        assert_eq!(load::<Vec<u32>>(&p).unwrap(), [1, 3, 4]);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
