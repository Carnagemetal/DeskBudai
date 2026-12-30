//! The Steam games installed on this PC, so they can be opened and closed by name like other apps.
//! Read from Steam's own files: the libraries it lists, and each game's manifest in them.

use std::path::{Path, PathBuf};

use crate::apps::AppInfo;

/// The value of each `"key"  "value"` line in one of Steam's files.
fn values<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    text.lines().filter_map(move |l| {
        let mut q = l.trim().strip_prefix('"')?.splitn(2, '"');
        if !q.next()?.eq_ignore_ascii_case(key) {
            return None;
        }
        let v = q.next()?.trim().strip_prefix('"')?.strip_suffix('"')?;
        Some(v.replace("\\\\", "\\").replace("\\\"", "\""))
    })
}

/// Things Steam installs that aren't games.
fn a_tool(id: u32, name: &str) -> bool {
    id == 228980 || ["Steamworks ", "Steam Linux Runtime", "Proton "].iter().any(|p| name.starts_with(p))
}

/// One game, from its manifest; `library` is the folder that holds `steamapps`.
fn game(manifest: &str, library: &Path) -> Option<AppInfo> {
    let id: u32 = values(manifest, "appid").next()?.parse().ok()?;
    let name = values(manifest, "name").next()?.trim().to_string();
    let folder = values(manifest, "installdir").next()?;
    // (a folder name only: it's used to say which windows are the game's)
    if name.is_empty() || folder.is_empty() || folder.contains(['/', '\\']) || folder == "." || folder == ".." || a_tool(id, &name) {
        return None;
    }
    let dir = library.join("steamapps").join("common").join(folder);
    Some(AppInfo { name, target: format!("steam://rungameid/{id}"), exe: String::new(), dir: dir.to_string_lossy().into_owned() })
}

/// Every installed game, in every library of the Steam in this folder.
pub fn games_in(steam: &Path) -> Vec<AppInfo> {
    let libraries = std::fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")).unwrap_or_default();
    let mut dirs = vec![steam.to_path_buf()];
    for p in values(&libraries, "path").map(PathBuf::from) {
        if !dirs.contains(&p) {
            dirs.push(p);
        }
    }
    let mut out: Vec<AppInfo> = vec![];
    for library in dirs {
        let Ok(files) = std::fs::read_dir(library.join("steamapps")) else { continue };
        for f in files.flatten() {
            let n = f.file_name().to_string_lossy().to_lowercase();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            if let Some(g) = std::fs::read_to_string(f.path()).ok().and_then(|t| game(&t, &library)) {
                if !out.iter().any(|x| x.target == g.target) {
                    out.push(g);
                }
            }
        }
    }
    out
}

/// Where Steam is.
#[cfg(windows)]
fn folder() -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    let o = std::process::Command::new("reg").args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"]).creation_flags(0x0800_0000).output().ok()?;
    let text = String::from_utf8_lossy(&o.stdout);
    let at = text.lines().find_map(|l| l.split_once("REG_SZ").map(|x| x.1.trim().replace('/', "\\")));
    at.map(PathBuf::from).or_else(|| Some(PathBuf::from(r"C:\Program Files (x86)\Steam")))
}
#[cfg(not(windows))]
fn folder() -> Option<PathBuf> {
    // for testing elsewhere: DESKBOT_TEST_STEAM names a folder laid out as Steam's
    std::env::var_os("DESKBOT_TEST_STEAM").map(PathBuf::from)
}

pub fn games() -> Vec<AppInfo> {
    folder().map(|f| games_in(&f)).unwrap_or_default()
}

/// Add the games to the Start menu's list; a game's own Start menu shortcut gives way to it.
pub fn add(apps: &mut Vec<AppInfo>, games: Vec<AppInfo>) {
    if games.is_empty() {
        return;
    }
    apps.retain(|a| !games.iter().any(|g| g.name.eq_ignore_ascii_case(&a.name)));
    apps.extend(games);
    apps.sort_by_key(|a| a.name.to_lowercase());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn libraries_and_games() {
        let root = std::env::temp_dir().join(format!("deskbot-steam-{}", std::process::id()));
        let (main, other) = (root.join("Steam"), root.join("Games"));
        for d in [&main, &other] {
            std::fs::create_dir_all(d.join("steamapps")).unwrap();
        }
        let path = other.to_string_lossy().replace('\\', "\\\\");
        std::fs::write(main.join("steamapps/libraryfolders.vdf"), format!("\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{path}\"\n\t}}\n}}\n")).unwrap();
        let acf = |id: u32, name: &str, dir: &str| format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"{id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"installdir\"\t\t\"{dir}\"\n}}\n");
        std::fs::write(main.join("steamapps/appmanifest_620.acf"), acf(620, "Portal 2", "Portal 2")).unwrap();
        std::fs::write(main.join("steamapps/appmanifest_228980.acf"), acf(228980, "Steamworks Common Redistributables", "Steamworks Shared")).unwrap();
        std::fs::write(other.join("steamapps/appmanifest_7.acf"), acf(7, "Far Away", "FarAway")).unwrap();
        std::fs::write(other.join("steamapps/appmanifest_8.acf"), acf(8, "Sneaky", "..")).unwrap();
        let mut apps = vec![AppInfo { name: "Portal 2".into(), target: "shell:AppsFolder\\x".into(), exe: String::new(), dir: String::new() }];
        add(&mut apps, games_in(&main));
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(apps.iter().map(|a| (a.name.as_str(), a.target.as_str())).collect::<Vec<_>>(), [("Far Away", "steam://rungameid/7"), ("Portal 2", "steam://rungameid/620")]);
        assert!(apps[0].dir.ends_with("FarAway") && apps[0].dir.contains("Games"));
    }
}
