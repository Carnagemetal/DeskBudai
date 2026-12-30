//! What bots may do (the page "What Bots May Do"): each thing is Ask First, Always or Never. A bot asks in the chat box and on
//! its screen when it needs a yes; if you've said Never it says so, and asks only whether to do it just this once.
//!
//! Also new documents: a bot writes a Word or text file on your Desktop (or in Documents\DeskBudai), and never over an old one.
//! And the list of what was made (pictures and documents), for the buttons under them: the Companion only ever names one by
//! its number, never by a path.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::info;

use crate::app::hub;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Bot,
    Pc,
    Web,
    Apps,
    Pictures,
    Documents,
}
impl What {
    pub fn key(self) -> &'static str {
        match self {
            What::Bot => "bot",
            What::Pc => "pc",
            What::Web => "web",
            What::Apps => "apps",
            What::Pictures => "pictures",
            What::Documents => "documents",
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct MayCfg {
    #[serde(default = "d_always")]
    pub bot: String,
    #[serde(default = "d_always")]
    pub pc: String,
    #[serde(default = "d_always")]
    pub web: String,
    #[serde(default = "d_ask")]
    pub apps: String,
    #[serde(default = "d_ask")]
    pub pictures: String,
    #[serde(default = "d_ask")]
    pub documents: String,
}
fn d_always() -> String {
    "always".into()
}
fn d_ask() -> String {
    "ask".into()
}
impl Default for MayCfg {
    fn default() -> Self {
        Self { bot: d_always(), pc: d_always(), web: d_always(), apps: d_ask(), pictures: d_ask(), documents: d_ask() }
    }
}
impl MayCfg {
    pub fn of(&self, w: What) -> &str {
        match w {
            What::Bot => &self.bot,
            What::Pc => &self.pc,
            What::Web => &self.web,
            What::Apps => &self.apps,
            What::Pictures => &self.pictures,
            What::Documents => &self.documents,
        }
    }
}
pub const KEYS: [&str; 6] = ["bot", "pc", "web", "apps", "pictures", "documents"];

/// What came of asking.
#[derive(Debug, PartialEq)]
pub enum Gate {
    Yes,
    /// you said not now, or changed nothing
    No,
    /// nobody answered in time
    Quiet,
}
impl Gate {
    pub fn said(&self, undone: &str) -> String {
        match self {
            Gate::Quiet => format!("No answer in 30 seconds, so I didn't {undone}."),
            _ => format!("OK, I haven't {}.", past(undone)),
        }
    }
}
fn past(v: &str) -> String {
    for (now, was) in [("make ", "made "), ("save ", "saved "), ("do ", "done "), ("open ", "opened "), ("close ", "closed "), ("change ", "changed ")] {
        if let Some(rest) = v.strip_prefix(now) {
            return format!("{was}{rest}");
        }
    }
    format!("done {v}")
}

/// Who's asking, for the card: the Companion's or bot's name.
pub fn who() -> String {
    let cfg = crate::bots::cfg_here();
    let id = crate::bots::asker().unwrap_or_else(|| crate::bots::DESK.into());
    let n = if crate::companions::is(&id) { crate::companions::name(&id, &cfg) } else { crate::bots::name_of(&id, &cfg) };
    if n.trim().is_empty() { "Your bot".into() } else { n }
}

/// May it? `doing` finishes "<name> Wants to ...", `text` is what's on the card.
pub async fn gate(w: What, doing: &str, text: &str) -> Gate {
    let cfg = crate::bots::cfg_here();
    let name = who();
    let set = cfg.may.of(w).to_string();
    match set.as_str() {
        "always" => Gate::Yes,
        "never" => match crate::permit::ask_choice(&name, "Turned Off by You", &format!("{name} wants to {doing}. You've set this to Never.\n{text}"), &[("Just This Once", "once"), ("Change the Setting", "change"), ("Leave It", "no")]).await.as_deref() {
            Some("once") => Gate::Yes,
            Some("change") => {
                open_page();
                Gate::No
            }
            Some(_) => Gate::No,
            None => Gate::Quiet,
        },
        _ => match crate::permit::ask_choice(&name, &format!("{name} Wants to {doing}"), text, &[("Allow Once", "once"), ("Always Allow", "always"), ("Not Now", "no")]).await.as_deref() {
            Some("once") => Gate::Yes,
            Some("always") => {
                if let Err(e) = set_one(w.key(), "always") {
                    tracing::warn!("couldn't save Always for {}: {e:#}", w.key());
                }
                Gate::Yes
            }
            Some(_) => Gate::No,
            None => Gate::Quiet,
        },
    }
}
fn set_one(key: &str, v: &str) -> Result<()> {
    hub().save(&json!({"may": {key: v}}))
}
/// The app page at What Bots May Do.
fn open_page() {
    crate::app::open_at(hub().app_port, "#may");
}

// ---- what has been made ----

#[derive(Clone)]
pub struct Made {
    pub path: PathBuf,
}
static MADE: Mutex<Vec<(u32, Made)>> = Mutex::new(Vec::new());

fn keep(m: Made) -> u32 {
    let mut l = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let id = l.last().map_or(1, |x| x.0 + 1);
    l.push((id, m));
    if l.len() > 100 {
        l.remove(0);
    }
    id
}
pub fn get(id: u32) -> Option<Made> {
    MADE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|x| x.0 == id).map(|x| x.1.clone())
}

/// Tell the Companions: a picture to show, or a document, with buttons under it.
pub fn show(kind: &str, path: &Path, jpeg: Option<&[u8]>, prompt: Option<(String, String)>) -> u32 {
    let id = keep(Made { path: path.to_path_buf() });
    let mut v = json!({"t": "made", "id": id, "kind": kind, "name": path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())});
    if let Some(j) = jpeg {
        v["jpeg"] = base64::engine::general_purpose::STANDARD.encode(j).into();
    }
    // (for a picture: what Another One asks for)
    if let Some((what, shape)) = prompt {
        v["again"] = format!("Make me a {shape} picture of {what}").replace("a  ", "a ").into();
    }
    hub().send_desk(v);
    id
}

/// A button under something made: "open", "folder" or "copy". (Another One is a question, and goes as one.)
pub fn act(id: u32, what: &str) -> Result<()> {
    crate::bots::check_pc()?;
    let m = get(id).context("that one is too old: it's still in its folder")?;
    if !m.path.is_file() {
        bail!("it isn't there any more");
    }
    match what {
        "open" => open::that(&m.path)?,
        "folder" => {
            #[cfg(windows)]
            std::process::Command::new("explorer").arg(format!("/select,{}", m.path.display())).spawn()?;
            #[cfg(not(windows))]
            open::that(m.path.parent().context("no folder")?)?;
        }
        "copy" => {
            // the file, to paste into a message or a folder
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // (the path goes beside the command, never inside it: a name can't become part of what is run)
                std::process::Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", "Set-Clipboard -LiteralPath $env:DESKBUDAI_COPY"]).env("DESKBUDAI_COPY", &m.path).creation_flags(0x0800_0000).spawn()?;
            }
        }
        _ => bail!("not a button"),
    }
    Ok(())
}

// ---- folders ----

/// One of Windows' own folders: "Desktop", "Documents" or "Pictures".
pub fn folder(which: &str) -> Result<PathBuf> {
    #[cfg(windows)]
    let p = {
        let key = match which {
            "Documents" => "Personal",
            "Pictures" => "My Pictures",
            w => w,
        };
        winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders").ok().and_then(|k| k.get_value::<String, _>(key).ok()).map(PathBuf::from)
    };
    #[cfg(not(windows))]
    let p = std::env::var("HOME").ok().map(|h| PathBuf::from(h).join(which));
    let p = p.with_context(|| format!("couldn't find your {which} folder"))?;
    #[cfg(not(windows))]
    let _ = std::fs::create_dir_all(&p);
    if !p.is_dir() {
        bail!("couldn't find your {which} folder");
    }
    Ok(p)
}

/// `name` in `dir`, or "name (2)" and so on if it's taken.
pub fn free_name(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() {
        return p;
    }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    (2..10_000).map(|n| dir.join(format!("{stem} ({n}).{ext}"))).find(|p| !p.exists()).unwrap_or(p)
}

// ---- new documents ----

/// The longest a new one may be.
const MOST: usize = 60_000;

/// A name an AI gave, made safe: a bare file name ending .docx, .txt or .md.
pub fn safe_name(t: &str) -> String {
    let t = t.rsplit(['/', '\\']).next().unwrap_or(t);
    // (curly quotes become a plain one: PowerShell reads them as quotes)
    let mut n: String = t.chars().filter(|c| !c.is_control() && !"<>:\"|?*`$".contains(*c)).map(|c| if ('\u{2018}'..='\u{201f}').contains(&c) { '\'' } else { c }).take(80).collect();
    n = n.trim().trim_matches('.').trim().to_string();
    let (stem, ext) = match n.rsplit_once('.') {
        Some((s, e)) if ["docx", "txt", "md"].contains(&e.to_ascii_lowercase().as_str()) => (s.to_string(), e.to_ascii_lowercase()),
        _ => (n.clone(), "docx".into()),
    };
    let stem = stem.trim().trim_end_matches('.');
    let up = stem.to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&up.as_str()) || up.len() == 4 && (up.starts_with("COM") || up.starts_with("LPT"));
    let stem = if stem.is_empty() || reserved { "New Document" } else { stem };
    format!("{stem}.{ext}")
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
/// A plain Word document: a paragraph for each line, "# " lines as bold headings.
pub fn docx(text: &str) -> Result<Vec<u8>> {
    let body: String = text
        .lines()
        .map(|l| {
            let (l, bold) = match l.trim_start_matches('#') {
                r if r.len() < l.len() && r.starts_with(' ') => (r.trim(), "<w:rPr><w:b/><w:sz w:val=\"28\"/></w:rPr>"),
                _ => (l, ""),
            };
            let l: String = l.chars().filter(|c| *c == '\t' || !c.is_control()).collect();
            format!("<w:p><w:r>{bold}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", esc(&l))
        })
        .collect();
    let parts = [
        ("[Content_Types].xml", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#.to_string()),
        ("_rels/.rels", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.to_string()),
        ("word/document.xml", format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}<w:sectPr/></w:body></w:document>"#)),
    ];
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (n, t) in parts {
        w.start_file(n, zip::write::SimpleFileOptions::default())?;
        w.write_all(t.as_bytes())?;
    }
    Ok(w.finish()?.into_inner())
}

/// Save a new document an AI wrote, after the yes. `wanted` may start "documents/" for Documents\DeskBudai rather than the
/// Desktop. What there is to say about it.
pub async fn new_document(wanted: &str, text: &str) -> Result<String> {
    crate::bots::check_pc()?;
    if text.len() > MOST {
        bail!("that's too long to save as one document");
    }
    let lower = wanted.trim().to_ascii_lowercase();
    let docs = lower.starts_with("documents/") || lower.starts_with("documents\\");
    let name = safe_name(wanted);
    let (dir, place) = if docs { (folder("Documents")?.join("DeskBudai"), "Documents\\DeskBudai") } else { (folder("Desktop")?, "your Desktop") };
    let taken = dir.join(&name).exists();
    let path = free_name(&dir, &name);
    let shown = path.file_name().map_or(name.clone(), |n| n.to_string_lossy().into_owned());
    let inside: String = text.trim().chars().take(400).collect();
    let more = if text.trim().chars().count() > 400 { "…" } else { "" };
    let card = format!("{shown} {}\nInside: {inside}{more}", if docs { "in Documents\\DeskBudai." } else { "on your Desktop." });
    let g = if taken && crate::bots::cfg_here().may.documents != "never" {
        // (there's one by that name: the question is about the new name)
        match crate::permit::ask_choice(&who(), "Save Under a New Name?", &format!("There's already a {name}, so it won't be written over.\n{card}"), &[("Save", "once"), ("Cancel", "no")]).await.as_deref() {
            Some("once") => Gate::Yes,
            Some(_) => Gate::No,
            None => Gate::Quiet,
        }
    } else {
        gate(What::Documents, "Save a New Document", &card).await
    };
    if g != Gate::Yes {
        return Ok(g.said("save it"));
    }
    let bytes = if path.extension().is_some_and(|e| e == "docx") { docx(text)? } else { text.replace('\n', if cfg!(windows) { "\r\n" } else { "\n" }).into_bytes() };
    std::fs::create_dir_all(&dir)?;
    // (never over one that has appeared since)
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(|e| anyhow!("couldn't save it: {e}"))?;
    f.write_all(&bytes)?;
    info!("may: saved a new document");
    show("document", &path, None, None);
    Ok(format!("Saved {shown} to {place}."))
}

pub fn state(cfg: &crate::Config) -> Value {
    serde_json::to_value(&cfg.may).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_made_safe() {
        assert_eq!(safe_name("a\u{2019};echo X-$(1+1);\u{2018}.docx"), "a';echo X-(1+1);'.docx");
        assert_eq!(safe_name("`$x.txt"), "x.txt");
        assert_eq!(safe_name("Hi I am a Bot.docx"), "Hi I am a Bot.docx");
        assert_eq!(safe_name("..\\..\\Windows\\evil.exe"), "evil.exe.docx");
        assert_eq!(safe_name("documents/list.TXT"), "list.txt");
        assert_eq!(safe_name("a:b|c?"), "abc.docx");
        assert_eq!(safe_name("con.txt"), "New Document.txt");
        assert_eq!(safe_name("   "), "New Document.docx");
    }
    #[test]
    fn a_word_document_has_the_words() {
        let b = docx("# Title\nHi <there> & you").unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).unwrap();
        let mut t = String::new();
        std::io::Read::read_to_string(&mut z.by_name("word/document.xml").unwrap(), &mut t).unwrap();
        assert!(t.contains("Title") && t.contains("Hi &lt;there&gt; &amp; you") && !t.contains("# Title"));
    }
}

/// With its first letter large.
pub fn cap(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
