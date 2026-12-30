//! Tells you when a render or export has finished, whatever program made it: it watches the folders you export to for a
//! media file that grows and then stops. Only file names, sizes and times are looked at.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;
use tracing::info;

use crate::app::hub;

const KINDS: [&str; 18] = ["mp4", "mov", "mxf", "mkv", "avi", "webm", "m4v", "mpg", "wav", "mp3", "flac", "aif", "aiff", "ogg", "m4a", "gif", "braw", "ts"];

struct Seen {
    size: u64,
    /// when it last grew, and when that started
    grew: Option<(Instant, Instant)>,
}

#[derive(Default)]
struct Watch {
    seen: HashMap<PathBuf, Seen>,
    /// folders whose files have been noted once: what was there already isn't news
    known: Vec<PathBuf>,
}

fn media(p: &Path) -> bool {
    p.extension().is_some_and(|e| KINDS.contains(&e.to_string_lossy().to_lowercase().as_str()))
}

/// Nobody is writing to it any more.
fn free(p: &Path) -> bool {
    let mut o = std::fs::OpenOptions::new();
    o.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(1); // others may read: it fails while a program has it open to write
    }
    o.open(p).is_ok()
}

fn size_text(b: u64) -> String {
    if b >= 1 << 30 { format!("{:.1} GB", b as f64 / (1u64 << 30) as f64) } else { format!("{} MB", (b >> 20).max(1)) }
}

impl Watch {
    /// Look once. Returns the files that have just finished, with their sizes.
    fn look(&mut self, folders: &[PathBuf], now: Instant, quiet: Duration) -> Vec<(PathBuf, u64)> {
        let mut done = vec![];
        self.known.retain(|k| folders.contains(k));
        self.seen.retain(|p, _| p.parent().is_some_and(|d| folders.iter().any(|f| f == d)));
        for d in folders {
            let Ok(list) = std::fs::read_dir(d) else { continue };
            let first = !self.known.contains(d);
            for e in list.flatten() {
                let p = e.path();
                // the folder listing can lag behind while a file is written, so ask about the file itself
                let Ok(m) = std::fs::metadata(&p) else { continue };
                if !m.is_file() || !media(&p) {
                    continue;
                }
                match self.seen.get_mut(&p) {
                    None => {
                        self.seen.insert(p, Seen { size: m.len(), grew: (!first).then_some((now, now)) });
                    }
                    Some(s) if s.size != m.len() => {
                        s.size = m.len();
                        s.grew = Some((now, s.grew.map_or(now, |g| g.1)));
                    }
                    Some(s) => {
                        if s.grew.is_some_and(|(last, _)| now.duration_since(last) >= quiet) && s.size > 0 && free(&p) {
                            // copied in or saved in a moment isn't a render worth a fuss
                            if s.grew.take().is_some_and(|(last, began)| last.duration_since(began) >= Duration::from_secs(5)) {
                                done.push((p, m.len()));
                            }
                        }
                    }
                }
            }
            if first {
                self.known.push(d.clone());
            }
        }
        done
    }
}

pub fn state() -> serde_json::Value {
    let c = hub().cfg();
    json!({"folders": c.render.folders.iter().map(|f| json!({"path": f, "ok": Path::new(f).is_dir()})).collect::<Vec<_>>()})
}

pub async fn watch() {
    let mut w = Watch::default();
    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let folders: Vec<PathBuf> = hub().cfg().render.folders.iter().map(PathBuf::from).collect();
        if folders.is_empty() {
            continue;
        }
        let Ok((back, done)) = tokio::task::spawn_blocking(move || {
            let d = w.look(&folders, Instant::now(), Duration::from_secs(12));
            (w, d)
        })
        .await
        else {
            return;
        };
        w = back;
        for (p, size) in done {
            info!("render: a file has finished ({})", size_text(size));
            let heard = crate::party::first("renders").await;
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            crate::news::tell(&crate::bots::dest("task", &[]), crate::news::News::new("done", "RENDER FINISHED", format!("{name}\n{}", size_text(size))));
            crate::extras::tell_task(&format!("Render finished\n{name} ({})", size_text(size)), "laugh", heard);
        }
    }
}

/// Let the person choose a folder in Windows' own window. None if they cancelled.
#[cfg(windows)]
pub fn pick_folder(_title: &'static str) -> anyhow::Result<Option<String>> {
    use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
    use windows::Win32::UI::Shell::{FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH};
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    // SAFETY: the usual COM calls, on a thread of its own; the path is copied before it's freed
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL)?;
        d.SetOptions(d.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
        d.SetTitle(&windows::core::HSTRING::from(_title))?;
        // over the app's window, not behind it
        if d.Show(Some(GetForegroundWindow())).is_err() {
            return Ok(None);
        }
        let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let s = p.to_string()?;
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(Some(s))
    })
    .join()
    .map_err(|_| anyhow::anyhow!("the folder window didn't open"))?
}
#[cfg(not(windows))]
pub fn pick_folder(_title: &'static str) -> anyhow::Result<Option<String>> {
    Ok(std::env::var("DESKBOT_TEST_FOLDER").ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_render_is_noticed() {
        let d = std::env::temp_dir().join(format!("deskbudai-render-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("old.mp4"), b"old").unwrap();
        let (mut w, t, q) = (Watch::default(), Instant::now(), Duration::from_secs(12));
        let f = [d.clone()];
        let at = |s| t + Duration::from_secs(s);
        assert!(w.look(&f, at(0), q).is_empty());
        std::fs::write(d.join("new.mp4"), b"1").unwrap();
        std::fs::write(d.join("copied.mov"), b"all at once").unwrap();
        std::fs::write(d.join("notes.txt"), b"1").unwrap();
        assert!(w.look(&f, at(5), q).is_empty());
        std::fs::write(d.join("new.mp4"), b"12").unwrap();
        assert!(w.look(&f, at(10), q).is_empty());
        std::fs::write(d.join("new.mp4"), b"123").unwrap();
        assert!(w.look(&f, at(15), q).is_empty());
        assert!(w.look(&f, at(20), q).is_empty(), "it may only be thinking");
        let done = w.look(&f, at(28), q);
        assert_eq!(done.iter().map(|x| x.0.file_name().unwrap().to_str().unwrap()).collect::<Vec<_>>(), ["new.mp4"]);
        assert!(w.look(&f, at(60), q).is_empty(), "told once");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
