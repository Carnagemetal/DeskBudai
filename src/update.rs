//! Updates from GitHub.
//!
//! Two ways, depending on how DeskBudai was installed:
//! - the download (no source here): the newest GitHub release's DeskBudai-windows.zip is fetched,
//!   the app, espflash and the ready-made firmware are replaced, and the app restarts. The bot then
//!   takes the new firmware over Wi-Fi (Update the bot).
//! - from source (a git clone): `git pull`, then the same rebuild as Update All under Advanced Tools.
//!
//! A private repository is reached through the GitHub CLI's sign-in (`gh`), a public one directly.

use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::{io::AsyncWriteExt, process::Command};

use crate::app::hub;

pub const ASSET: &str = "DeskBudai-windows.zip";

/// "v0.3.0" or "0.3.0" -> (0, 3, 0)
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let mut p = v.split(|c: char| c == '.' || c == '-' || c == '+').map(|x| x.parse::<u64>().ok());
    Some((p.next()??, p.next()??, p.next().flatten().unwrap_or(0)))
}

fn repo() -> String {
    let r = hub().cfg().app.update_repo.clone();
    if r.is_empty() { "Carnagemetal/DeskBudai".into() } else { r }
}

fn github_api() -> String {
    std::env::var("DESKBOT_GITHUB_API").ok().filter(|v| crate::install::on_this_pc(v)).unwrap_or_else(|| "https://api.github.com".into())
}

#[cfg(windows)]
fn hide(cmd: &mut Command) {
    cmd.creation_flags(0x0800_0000);
}
#[cfg(not(windows))]
fn hide(_: &mut Command) {}

/// The newest releases (newest first), through the API directly, else through `gh` (for a private
/// repository). Each one's notes are its CHANGELOG.md entry, put there by the release build.
async fn releases() -> Result<Vec<Value>> {
    let url = format!("{}/repos/{}/releases?per_page=30", github_api(), repo());
    let r = crate::httpcap::client()
        .get(&url)
        .header("User-Agent", "deskbudai")
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(20))
        .send()
        .await;
    if let Ok(r) = r {
        if r.status().is_success() {
            return r.json::<Vec<Value>>().await.context("GitHub's answer isn't readable").map(published);
        }
        if r.status().as_u16() != 404 && r.status().as_u16() != 401 && r.status().as_u16() != 403 {
            bail!("GitHub answered {}", r.status());
        }
    }
    // private, or GitHub unreachable directly: ask through the GitHub CLI's sign-in
    let gh = which::which("gh").map_err(|_| anyhow!("can't see releases of {} (a private repository needs the GitHub CLI signed in: gh auth login)", repo()))?;
    let mut cmd = Command::new(gh);
    cmd.args(["api", &format!("repos/{}/releases?per_page=30", repo())]).stdin(std::process::Stdio::null()).kill_on_drop(true);
    hide(&mut cmd);
    let o = tokio::time::timeout(Duration::from_secs(30), cmd.output()).await.map_err(|_| anyhow!("GitHub took too long"))??;
    let text = String::from_utf8_lossy(&o.stdout);
    if !o.status.success() {
        if text.contains("Not Found") || String::from_utf8_lossy(&o.stderr).contains("404") {
            bail!("{} has no releases yet", repo());
        }
        bail!("gh: {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("failed"));
    }
    serde_json::from_str::<Vec<Value>>(&text).context("GitHub's answer isn't readable").map(published)
}

/// Finished releases with the download on them, newest version first.
fn published(mut v: Vec<Value>) -> Vec<Value> {
    v.retain(|r| r["draft"] != json!(true) && r["prerelease"] != json!(true) && r["assets"].as_array().is_some_and(|a| a.iter().any(|x| x["name"] == ASSET)));
    v.sort_by_key(|r| std::cmp::Reverse(parse_version(r["tag_name"].as_str().unwrap_or(""))));
    v
}

async fn latest_release() -> Result<Value> {
    releases().await?.into_iter().next().ok_or_else(|| anyhow!("{} has no releases with {ASSET} yet", repo()))
}

/// The bridge folder is a git clone (building from source).
fn git_dir() -> Option<PathBuf> {
    let d = crate::app::bridge_dir();
    d.join(".git").exists().then_some(d)
}

/// What the Update card shows: the version here, the newest one, and whether to update.
pub async fn check() -> Result<Value> {
    let current = env!("CARGO_PKG_VERSION");
    if let Some(dir) = git_dir() {
        // from source: new commits on GitHub
        let mut f = Command::new("git");
        f.args(["fetch", "--quiet"]).current_dir(&dir).stdin(std::process::Stdio::null()).kill_on_drop(true);
        hide(&mut f);
        let fetched = tokio::time::timeout(Duration::from_secs(60), f.output()).await.ok().and_then(|r| r.ok()).is_some_and(|o| o.status.success());
        if !fetched {
            bail!("couldn't reach GitHub with git (is the PC online, and gh signed in?)");
        }
        let mut c = Command::new("git");
        c.args(["rev-list", "--count", "HEAD..@{u}"]).current_dir(&dir).stdin(std::process::Stdio::null());
        hide(&mut c);
        let o = c.output().await?;
        let behind: u64 = String::from_utf8_lossy(&o.stdout).trim().parse().unwrap_or(0);
        // what's new: the CHANGELOG on GitHub, from the version here on; else the commit titles
        let mut c = Command::new("git");
        c.args(["show", "@{u}:CHANGELOG.md"]).current_dir(&dir).stdin(std::process::Stdio::null());
        hide(&mut c);
        let remote = String::from_utf8_lossy(&c.output().await?.stdout).to_string();
        let latest = crate::changelog::parse(&remote).into_iter().filter_map(|e| parse_version(&e.version).map(|v| (v, e.version))).max().map(|x| x.1);
        let mut notes = crate::changelog::between(&remote, current, None, "all");
        if notes.is_empty() {
            let mut l = Command::new("git");
            l.args(["log", "--format=- %s", "-n", "20", "HEAD..@{u}"]).current_dir(&dir).stdin(std::process::Stdio::null());
            hide(&mut l);
            notes = String::from_utf8_lossy(&l.output().await?.stdout).trim().to_string();
        }
        // new commits, but no newer than what's here already: nothing to install
        let newer = behind > 0 && latest.as_deref().and_then(parse_version).is_none_or(|l| Some(l) > parse_version(current));
        return Ok(json!({"mode": "source", "current": current, "latest": latest, "newer": newer, "behind": behind, "notes": notes, "repo": repo()}));
    }
    let all = releases().await?;
    let here = parse_version(current);
    let newer: Vec<&Value> = all.iter().filter(|r| parse_version(r["tag_name"].as_str().unwrap_or("")) > here).collect();
    let latest = all.first().and_then(|r| r["tag_name"].as_str()).unwrap_or("").trim_start_matches('v').to_string();
    // every version between this one and the newest, newest first
    let notes = newer
        .iter()
        .map(|r| {
            let v = r["tag_name"].as_str().unwrap_or("").trim_start_matches('v');
            let date = r["published_at"].as_str().unwrap_or("").get(..10).unwrap_or("");
            format!("{v}{}\n{}", if date.is_empty() { String::new() } else { format!(" ({date})") }, r["body"].as_str().unwrap_or("").trim().replace("### ", ""))
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    Ok(json!({
        "mode": "download", "current": current, "latest": latest, "newer": !newer.is_empty(),
        "notes": notes, "url": all.first().map(|r| r["html_url"].clone()), "repo": repo(),
    }))
}

/// Is the downloaded zip the one that was released? Its checksum has to match GitHub's, and once there's a release key it has
/// to be signed with it. Nothing is unpacked before this.
async fn genuine(rel: &Value, tag: &str, zip: &Path, tmp: &Path) -> Result<()> {
    use sha2::Digest;
    let asset = |name: &str| rel["assets"].as_array().and_then(|a| a.iter().find(|x| x["name"] == name));
    let bytes = std::fs::read(zip)?;
    if let Some(want) = asset(ASSET).and_then(|a| a["digest"].as_str()).and_then(|d| d.strip_prefix("sha256:")) {
        let have: String = sha2::Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        if !have.eq_ignore_ascii_case(want) {
            bail!("the download doesn't match GitHub's checksum, so it wasn't installed. Try again");
        }
    } else if !crate::sign::needed() {
        bail!("GitHub gave no checksum for the download, so it can't be checked and wasn't installed");
    }
    if !crate::sign::needed() {
        hub().log("the download matches GitHub's checksum (releases aren't signed yet)");
        return Ok(());
    }
    let name = format!("{ASSET}.sig");
    let a = asset(&name).ok_or_else(|| anyhow!("release {tag} isn't signed, so it wasn't installed"))?;
    let sig = tmp.join(&name);
    let direct = match a["browser_download_url"].as_str() {
        Some(u) => download(u, &sig).await.is_ok(),
        None => false,
    };
    if !direct {
        let gh = which::which("gh").map_err(|_| anyhow!("can't download the update's signature"))?;
        crate::app::run_logged(&gh.to_string_lossy(), &["release", "download", tag, "-R", &repo(), "-p", &name, "-D", &tmp.to_string_lossy(), "--clobber"], tmp).await?;
    }
    crate::sign::check(tag, zip, &std::fs::read_to_string(&sig)?)?;
    hub().log("the download is signed with DeskBudai's release key");
    Ok(())
}

/// Whether an update is a download here, not a build from source.
pub fn downloads() -> bool {
    git_dir().is_none()
}

/// Install the update. From source: git pull, then rebuild and restart. The download: replace the
/// app, espflash and the firmware with the new release's, then restart.
pub async fn install() -> Result<String> {
    if let Some(dir) = git_dir() {
        let pull = crate::app::run_logged("git", &["pull", "--ff-only"], &dir);
        tokio::time::timeout(Duration::from_secs(300), pull).await.map_err(|_| anyhow!("git pull took too long"))?.context("git pull (if you changed files here, commit them first)")?;
        mark_pending();
        hub().log("now rebuilding the bridge with the new code (then the bot gets its new firmware)...");
        // not built: the bot mustn't get the new firmware without the new app
        return crate::app::build_bridge_job().await.inspect_err(|_| unmark_pending()).context("the new version is downloaded, but it couldn't be built. Update All under Settings and Updates, Maintenance tries again");
    }
    let rel = latest_release().await?;
    let tag = rel["tag_name"].as_str().unwrap_or("").to_string();
    // an old release is still genuine, but it's never put in place of a newer version
    if parse_version(&tag) <= parse_version(env!("CARGO_PKG_VERSION")) {
        bail!("{tag} isn't newer than the version here, so there's nothing to install");
    }
    let coming = crate::desk::Coming::new(tag.trim_start_matches('v'), 30.0);
    crate::progress::build(tag.trim_start_matches('v'), 30.0, "Downloading the app");
    crate::downloads::called(format!("DeskBudai {}", tag.trim_start_matches('v')));
    let tmp = std::env::temp_dir().join("deskbudai-update");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp)?;
    let zip = tmp.join(ASSET);
    // a public release downloads directly; a private one through gh
    let url = rel["assets"].as_array().and_then(|a| a.iter().find(|x| x["name"] == ASSET)).and_then(|x| x["browser_download_url"].as_str()).map(String::from);
    let direct = match &url {
        Some(u) => download(u, &zip).await.is_ok(),
        None => bail!("release {tag} has no {ASSET}"),
    };
    if !direct {
        let gh = which::which("gh").map_err(|_| anyhow!("can't download the update (a private repository needs the GitHub CLI signed in)"))?;
        hub().log(format!("downloading {ASSET} {tag} with gh..."));
        crate::app::run_logged(&gh.to_string_lossy(), &["release", "download", &tag, "-R", &repo(), "-p", ASSET, "-D", &tmp.to_string_lossy(), "--clobber"], &tmp).await?;
    }
    crate::downloads::line("Checking");
    crate::progress::app("Checking it", 0.82);
    genuine(&rel, &tag, &zip, &tmp).await?;
    crate::downloads::line("Unpacking");
    crate::progress::app("Unpacking it", 0.88);
    let out = tmp.join("new");
    crate::install::unzip_to(&zip, &out)?;
    let new_exe = find_exe(&out).ok_or_else(|| anyhow!("the update has no DeskBudai.exe in it"))?;
    let new_root = new_exe.parent().unwrap_or(&out).to_path_buf();
    // swap in the new files: Windows lets a running program be renamed, not replaced
    let me = std::env::current_exe()?;
    let here = me.parent().unwrap_or(Path::new(".")).to_path_buf();
    // the new firmware is copied first, beside the old: if that fails, nothing has changed
    let fw = new_root.join("firmware");
    let mut coming_fw = vec![];
    if fw.exists() {
        std::fs::create_dir_all(here.join("firmware"))?;
        for e in std::fs::read_dir(&fw)?.flatten() {
            let to = here.join("firmware").join(e.file_name());
            let mut part = to.clone().into_os_string();
            part.push(".new");
            std::fs::copy(e.path(), &part).context("copying the new firmware")?;
            coming_fw.push((PathBuf::from(part), to));
        }
    }
    let old = crate::files::spare(&me);
    std::fs::rename(&me, &old).context("moving the running app aside")?;
    if let Err(e) = std::fs::copy(&new_exe, &me) {
        let _ = std::fs::rename(&old, &me);
        return Err(e).context("copying the new app");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&me, std::fs::Permissions::from_mode(0o755));
    }
    for name in ["espflash.exe", "README.md", "deskbot_config.example.json"] {
        let f = new_root.join(name);
        if f.exists() {
            let _ = std::fs::copy(&f, here.join(name));
        }
    }
    for (part, to) in coming_fw {
        std::fs::rename(part, to).context("putting the new firmware in place")?;
    }
    let _ = std::fs::remove_dir_all(&tmp);
    mark_pending();
    coming.done();
    crate::progress::restart(tag.trim_start_matches('v'), "Starting the new version");
    hub().log(format!("installed DeskBudai {}: restarting", tag.trim_start_matches('v')));
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(800)).await;
        crate::app::leave(crate::keeper::RESTART);
    });
    Ok(format!("DeskBudai {} installed: restarting, then the bot gets its new firmware by itself", tag.trim_start_matches('v')))
}

fn pending_path() -> PathBuf {
    hub().config_path().with_file_name("deskbot_update_pending")
}

/// An update was installed: after the restart, the bot gets the new firmware too.
pub(crate) fn mark_pending() {
    let _ = std::fs::write(pending_path(), env!("CARGO_PKG_VERSION"));
}

/// The build failed: nothing to carry on with.
pub(crate) fn unmark_pending() {
    let _ = std::fs::remove_file(pending_path());
}

/// After an update: once the bot is connected, give it the new firmware if it is behind, so the
/// app and the bot end up on the same new version. Waits up to 30 minutes for the bot.
pub async fn finish_pending() {
    if !pending_path().exists() {
        return;
    }
    crate::desk::updated_from(std::fs::read_to_string(pending_path()).unwrap_or_default().trim());
    let _ = std::fs::remove_file(pending_path());
    tracing::info!("update installed: the bot gets its new firmware when it connects");
    const HERE: &str = env!("CARGO_PKG_VERSION");
    crate::progress::restart(HERE, "Waiting for the bot to connect");
    for i in 0..(30 * 60 / 5) {
        tokio::time::sleep(Duration::from_secs(5)).await;
        if i == 12 && crate::app::bot_version().is_none() {
            crate::progress::installed("The bot gets its new firmware when it connects.");
        }
        let Some(bot) = crate::app::bot_version() else { continue };
        let Some(target) = crate::app::fw_target() else {
            crate::progress::installed("There's no new firmware here for the bot.");
            return;
        };
        if parse_version(&target) <= parse_version(&bot) {
            tracing::info!("the bot is already on firmware {bot}");
            crate::progress::installed("");
            return;
        }
        hub().log(format!("updating the bot from firmware {bot} to {target}..."));
        match crate::app::start_job("fw") {
            Ok(_) => return,
            // something else is running: try again shortly
            Err(_) => continue,
        }
    }
    crate::progress::installed("");
}

fn find_exe(dir: &Path) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_exe(&p) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(if cfg!(windows) { "DeskBudai.exe" } else { "DeskBudai" })) {
            return Some(p);
        }
    }
    None
}

async fn download(url: &str, dest: &Path) -> Result<()> {
    hub().log(format!("downloading {ASSET}..."));
    let mut r = crate::httpcap::client().get(url).header("User-Agent", "deskbudai").timeout(Duration::from_secs(600)).send().await?;
    if !r.status().is_success() {
        bail!("download answered {}", r.status());
    }
    let total = r.content_length().unwrap_or(0);
    let mut f = tokio::fs::File::create(dest).await?;
    let mut done = 0u64;
    while let Some(c) = r.chunk().await? {
        f.write_all(&c).await?;
        done += c.len() as u64;
        crate::downloads::got(done, total);
        if total > 0 {
            crate::progress::app("Downloading the app", 0.8 * done as f32 / total as f32);
        }
    }
    f.flush().await?;
    if total > 0 && done != total {
        bail!("the download stopped part way");
    }
    Ok(())
}

/// Check once a while after start-up, then daily, and tell the app when there is something new.
pub async fn watch() {
    tokio::time::sleep(Duration::from_secs(30)).await;
    loop {
        if hub().cfg().app.check_updates {
            match check().await {
                Ok(v) => {
                    if v["newer"] == json!(true) {
                        tracing::info!("update available: {}", v["latest"].as_str().map(|l| format!("DeskBudai {l}")).unwrap_or_else(|| format!("{} new changes", v["behind"])));
                    }
                    *hub().update.lock().unwrap() = Some(v.clone());
                    hub().event(json!({"k": "update", "info": v}));
                }
                Err(e) => tracing::info!("update check: {e:#}"),
            }
        }
        tokio::time::sleep(Duration::from_secs(24 * 3600)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert_eq!(parse_version("v0.3.0"), Some((0, 3, 0)));
        assert_eq!(parse_version("1.2"), Some((1, 2, 0)));
        assert!(parse_version("v0.10.0") > parse_version("0.9.9"));
        assert_eq!(parse_version("latest"), None);
    }
}
