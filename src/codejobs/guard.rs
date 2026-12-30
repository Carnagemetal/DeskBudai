//! What a job may touch. Every step it takes is looked at here twice: when Claude Code's check (our `jobhook`) asks, and again
//! when Claude Code asks for permission. Nothing here trusts what the AI says: a path is followed to where it really leads.

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

/// The tools a job has: files only.
pub const LOOK: [&str; 3] = ["Read", "Glob", "Grep"];
pub const CHANGE: [&str; 2] = ["Edit", "Write"];
/// Turned off again by name, though they aren't among those it's given.
pub const NEVER: [&str; 12] = ["Bash", "PowerShell", "BashOutput", "KillShell", "Monitor", "WebFetch", "WebSearch", "Agent", "Task", "NotebookEdit", "Skill", "mcp__*"];

/// Files and folders with passwords or keys in them, and Git's own: never read, never changed, wherever they are.
const SECRET: [&str; 45] = [
    ".env", ".env.*", "*.env", ".envrc", "secrets.*", "secret.*", "credentials", "credentials.*", "deskbot_*.json*", "*.pem", "*.key", "*.pfx", "*.p12", "*.jks", "*.keystore", "*.kdbx", "*.ppk", "*.ovpn", "id_rsa*",
    "id_dsa*", "id_ecdsa*", "id_ed25519*", ".npmrc", ".pypirc", ".netrc", "_netrc", ".git-credentials", ".htpasswd", ".pgpass", "*.tfvars", "*.tfstate", "service-account*.json", ".git", ".ssh", ".aws", ".gnupg", ".azure", ".kube", "*.tfstate.*", ".dev.vars", "local.settings.json", "auth.json", "kubeconfig", ".dockercfg", ".docker",
];
/// Files that something runs by itself later (a build, an installer, an editor, a server), so a change to one is always asked about.
const RUNS: [&str; 114] = [
    "build.rs", "cargo.toml", "cargo.lock", "rust-toolchain*", "package.json", "package-lock.json", "npm-shrinkwrap.json", "yarn.lock", "pnpm-lock.yaml", "pnpm-workspace.yaml", ".yarnrc*", ".pnpmfile.cjs", "bun.lock*", "bunfig.toml",
    "deno.json*", "makefile*", "gnumakefile", "*.mk", "cmakelists.txt", "*.cmake", "justfile", "taskfile.y*ml", "rakefile", "gemfile*", "*.gemspec", "dockerfile*", "*.dockerfile", "containerfile", "docker-compose*", "compose.y*ml", "jenkinsfile",
    ".gitlab-ci.yml", "azure-pipelines.yml", ".travis.yml", "appveyor.yml", ".pre-commit-config.yaml", ".gitmodules", ".gitattributes", ".gitconfig", "pyproject.toml", "setup.py", "setup.cfg", "conftest.py", "tox.ini", "noxfile.py",
    "requirements*.txt", "pipfile*", "poetry.lock", "uv.lock", "sitecustomize.py", "usercustomize.py", "*.pth", "composer.json", "composer.lock", "go.mod", "go.sum", "pom.xml", "*.gradle", "*.gradle.kts", "gradlew", "gradle-wrapper.*", "mvnw",
    "*.csproj", "*.vbproj", "*.fsproj", "*.vcxproj", "*.sln", "*.slnx", "*.props", "*.targets", "nuget.config", "*.config.js", "*.config.mjs", "*.config.cjs", "*.config.ts", "*.config.mts", "gulpfile.*", "gruntfile.*", ".*rc.js",
    ".*rc.cjs", ".mcp.json", "claude.md", "claude.local.md", "agents.md", "*.code-workspace", "platformio.ini", "partitions*.csv", "mise.toml", ".mise.toml", "flake.nix", "shell.nix", "default.nix", "nodemon.json", ".*rc.mjs", "webpack.*.js", "lefthook.y*ml", ".lefthook.y*ml",
    "procfile", "vagrantfile", "build.zig", "build.zig.zon", "meson.build", "build", "build.bazel", "workspace", "workspace.bazel", "module.bazel", "*.bzl", "package.swift", "mix.exs", "go.work", "*.sublime-project", "gemini.md", ".aider*",
];
const RUNS_ENDS: [&str; 41] = [
    "bat", "cmd", "ps1", "psm1", "psd1", "vbs", "vbe", "wsf", "wsh", "hta", "reg", "lnk", "url", "scf", "inf", "msi", "msix", "exe", "com", "scr", "dll", "sys", "cpl", "jar", "sh", "bash", "zsh", "fish", "ksh", "command", "desktop", "service",
    "app", "appimage", "so", "dylib", "node", "pyz", "ahk", "au3", "applescript",
];
/// Everything in these is the same.
const RUNS_IN: [&str; 16] = [".github", ".gitlab", ".circleci", ".husky", ".githooks", ".vscode", ".idea", ".vs", ".cargo", ".claude", ".cursor", ".devcontainer", "node_modules", ".codex", ".zed", ".gemini"];

/// The biggest file a job may write, and the biggest there may be a copy kept of.
pub const MOST_NEW: usize = 400 * 1024;
pub const MOST_OLD: u64 = 5 * 1024 * 1024;

/// `*` is anything; big and small letters are the same.
pub fn like(pattern: &str, name: &str) -> bool {
    fn at(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|i| at(&p[1..], &n[i..])),
            Some(c) => n.first() == Some(c) && at(&p[1..], &n[1..]),
        }
    }
    let l = |s: &str| s.to_lowercase().chars().collect::<Vec<_>>();
    at(&l(pattern), &l(name))
}
/// The names that are left alone as well, as they were typed: file or folder names only, with `*` in them if wanted.
pub fn clean_hide(l: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = vec![];
    for n in l.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) {
        if n.chars().count() > 80 || n.matches('*').count() > 3 || n.contains("..") || !n.chars().any(char::is_alphanumeric) || !n.chars().all(|c| c.is_alphanumeric() || " ._-*".contains(c)) {
            bail!("\u{201c}{}\u{201d} isn\u{2019}t the name of a file or folder", n.chars().take(80).collect::<String>());
        }
        if !out.iter().any(|o| o == n) {
            out.push(n.into());
        }
    }
    if out.len() > 20 {
        bail!("up to 20 names can be left alone");
    }
    Ok(out)
}
fn parts(rel: &Path) -> Vec<String> {
    rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect()
}
fn secret(rel: &Path, hide: &[String]) -> bool {
    parts(rel).iter().any(|n| SECRET.iter().any(|p| like(p, n)) || hide.iter().any(|p| like(p, n)))
}
fn runs(rel: &Path) -> bool {
    let l = parts(rel);
    let Some((name, dirs)) = l.split_last() else { return true };
    let end = name.rsplit_once('.').map(|e| e.1.to_lowercase());
    RUNS.iter().any(|p| like(p, name)) || end.is_some_and(|e| RUNS_ENDS.contains(&e.as_str())) || dirs.iter().any(|d| RUNS_IN.iter().any(|p| like(p, d)))
}

/// Where a folder really is, if a job may have it: one of your own, not a whole drive, Windows, or anywhere that keys and
/// settings are kept. `ours`: where DeskBudai is and keeps its files.
pub fn root(f: &str, ours: &[PathBuf]) -> Result<PathBuf> {
    let p = Path::new(f);
    if !p.is_absolute() || f.len() > 400 || f.chars().any(char::is_control) {
        bail!("choose a folder on this PC");
    }
    let p = p.canonicalize().map_err(|_| anyhow!("the project\u{2019}s folder isn\u{2019}t there"))?;
    if !p.is_dir() {
        bail!("that isn\u{2019}t a folder");
    }
    if p.parent().is_none() {
        bail!("that\u{2019}s a whole drive: choose a folder in it");
    }
    if p.to_string_lossy().starts_with(r"\\") && !on_a_drive(&p) {
        bail!("that folder is on another PC: choose one on this PC");
    }
    let near = |d: &Path| d.canonicalize().is_ok_and(|d| p.starts_with(&d) || d.starts_with(&p));
    if ours.iter().any(|d| near(d)) {
        bail!("DeskBudai\u{2019}s own files are in there: choose another folder, or a separate copy of the code");
    }
    let mut kept: Vec<PathBuf> = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData", "APPDATA", "LOCALAPPDATA", "CLAUDE_CONFIG_DIR", "CODEX_HOME"].iter().filter_map(std::env::var_os).filter(|v| !v.is_empty()).map(PathBuf::from).collect();
    if cfg!(unix) {
        kept.extend(["/etc", "/usr", "/bin", "/sbin", "/lib", "/boot", "/dev", "/proc", "/sys", "/var", "/run"].map(PathBuf::from));
    }
    if let Some(h) = std::env::home_dir().and_then(|h| h.canonicalize().ok()) {
        if h.starts_with(&p) {
            bail!("that has everything of yours in it: choose the project\u{2019}s own folder");
        }
        // (.claude, .ssh and the like)
        if p.strip_prefix(&h).ok().and_then(|r| parts(r).first().cloned()).is_some_and(|n| n.starts_with('.') || n.eq_ignore_ascii_case("AppData")) {
            bail!("programs keep their settings in there: choose the project\u{2019}s own folder");
        }
    }
    if kept.iter().any(|d| near(d)) {
        bail!("programs keep their files in there: choose the project\u{2019}s own folder");
    }
    Ok(p)
}
fn on_a_drive(p: &Path) -> bool {
    use std::path::Prefix;
    matches!(p.components().next(), Some(Component::Prefix(x)) if matches!(x.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
}
/// A folder as other programs like it: without the \\?\ that Windows puts in front of a real path.
pub fn plain(p: &Path) -> PathBuf {
    match p.to_string_lossy().strip_prefix(r"\\?\") {
        Some(s) if on_a_drive(p) => PathBuf::from(s),
        _ => p.into(),
    }
}

/// A new file or folder's name, which has to mean the same to Windows as it does here.
fn good_name(n: &str) -> bool {
    let first = n.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&first.as_str()) || (first.starts_with("COM") || first.starts_with("LPT")) && first.chars().count() == 4 && first.ends_with(|c: char| c.is_numeric());
    !n.is_empty() && !device && !n.ends_with(['.', ' ']) && !n.chars().any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
}
/// Where a path really leads, whether or not there's anything there yet. An error if that's outside the project.
fn real(root: &Path, p: &str) -> Result<PathBuf> {
    if p.trim().is_empty() || p.len() > 1000 || p.chars().any(char::is_control) {
        bail!("that isn\u{2019}t a path");
    }
    let given = Path::new(p);
    if given.components().any(|c| c == Component::ParentDir) {
        bail!("a path with .. in it isn\u{2019}t used");
    }
    // (on Windows: another PC, another drive's "current" folder, and a hidden stream behind a file's name)
    if cfg!(windows) {
        let rest: String = given.components().filter(|c| !matches!(c, Component::Prefix(_))).map(|c| c.as_os_str().to_string_lossy().into_owned() + "/").collect();
        if rest.contains(':') || given.is_absolute() && !on_a_drive(given) || !given.is_absolute() && (given.has_root() || matches!(given.components().next(), Some(Component::Prefix(_)))) {
            bail!("that\u{2019}s outside the project\u{2019}s folder");
        }
    }
    let mut at = if given.is_absolute() { given.to_path_buf() } else { root.join(given) };
    let mut new = vec![];
    // up to the first part that's there. A link that leads nowhere is there: it can't be followed, so it's refused below
    loop {
        match std::fs::symlink_metadata(&at) {
            Ok(_) => break,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                new.push(at.file_name().context("that isn\u{2019}t a path")?.to_string_lossy().into_owned());
                at = at.parent().context("that isn\u{2019}t a path")?.to_path_buf();
            }
            Err(e) => bail!("it can\u{2019}t be looked at ({e})"),
        }
    }
    let mut r = at.canonicalize().map_err(|_| anyhow!("that link leads nowhere"))?;
    if !new.is_empty() && !r.is_dir() {
        bail!("part of that path is a file");
    }
    if !r.starts_with(root) {
        bail!("that\u{2019}s outside the project\u{2019}s folder");
    }
    for n in new.iter().rev() {
        if !good_name(n) {
            bail!("a file can\u{2019}t be called that");
        }
        r.push(n);
    }
    Ok(r)
}

/// A step that may be taken.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub path: PathBuf,
    /// from the project's folder, with / between
    pub rel: String,
    pub write: bool,
    pub new: bool,
    /// something runs this file later: it's always asked about
    pub runs: bool,
}
/// May this step be taken? `work`: the plan has had its Go, so files may be changed. What's wrong is told to the AI, and logged.
pub fn check(root: &Path, hide: &[String], work: bool, tool: &str, input: &Value) -> Result<Step> {
    let write = CHANGE.contains(&tool);
    if !LOOK.contains(&tool) && !(write && work) {
        if write {
            bail!("nothing may be changed before the plan has had its Go");
        }
        bail!("a job can only read, search and change files");
    }
    let s = |k: &str| input[k].as_str();
    let p = if tool == "Read" || write { s("file_path").context("it didn\u{2019}t say which file")? } else { s("path").filter(|p| !p.is_empty()).unwrap_or(".") };
    // (what Glob and Grep look for is a pattern under that folder, and may not climb out of it)
    for k in if tool == "Glob" { &["pattern"][..] } else if tool == "Grep" { &["glob"][..] } else { &[] } {
        let g = s(k).unwrap_or("");
        if g.starts_with(['/', '\\', '~']) || g.contains("..") || g.contains(':') {
            bail!("only the project\u{2019}s own folder can be searched");
        }
        // (the names that are left alone are added after it, each on its own: nothing in it may run on into them)
        let mut open = 0i32;
        let even = g.chars().all(|c| {
            open += match c { '{' => 1, '}' => -1, _ => 0 };
            (0..=1).contains(&open)
        });
        if !even || open != 0 || g.contains('\\') {
            bail!("that isn\u{2019}t a pattern that can be used here");
        }
    }
    let path = real(root, p)?;
    let r = path.strip_prefix(root).context("that\u{2019}s outside the project\u{2019}s folder")?;
    if secret(r, hide) {
        bail!("that\u{2019}s left alone: it can have passwords or keys in it");
    }
    let rel = parts(r).join("/");
    let meta = std::fs::metadata(&path).ok();
    if !write {
        if meta.as_ref().is_some_and(|m| !m.is_file() && !m.is_dir()) {
            bail!("that isn\u{2019}t a file");
        }
        return Ok(Step { path, rel, write, new: false, runs: false });
    }
    if let Some(m) = &meta {
        if !m.is_file() {
            bail!("that isn\u{2019}t a file");
        }
        if m.len() > MOST_OLD {
            bail!("that file is too big to keep a copy of, so it isn\u{2019}t changed");
        }
        if names_of(&path, m) != 1 {
            bail!("that file has another name somewhere else (a hard link), so it isn\u{2019}t changed");
        }
        if m.permissions().readonly() {
            bail!("that file is read-only");
        }
    }
    if s("content").or(s("new_string")).is_some_and(|t| t.len() > MOST_NEW) {
        bail!("that\u{2019}s too much for one file: make it smaller, or in parts");
    }
    // (a script can have any name)
    let script = |t: &[u8]| t.starts_with(b"#!") || t.starts_with(b"\xef\xbb\xbf#!");
    let was = meta.is_some() && std::fs::File::open(&path).is_ok_and(|mut f| {
        let mut b = [0u8; 5];
        std::io::Read::read(&mut f, &mut b).is_ok() && script(&b)
    });
    let runs = runs(r) || was || s("content").or(s("new_string")).is_some_and(|t| script(t.as_bytes()));
    Ok(Step { path, rel, write, new: meta.is_none(), runs })
}
/// A step as it's let through. A search is checked for where it starts, but it finds what it finds: so every name that's left
/// alone is taken out of a Grep here too, whatever Claude Code's own rules do about it. (As Grep's `glob` has it: `!name` leaves
/// out files and folders called that at any depth; names are told apart by spaces, so a space in one is "?"; and big and small
/// letters are spelt out, since it tells them apart.) Glob has nowhere to say such a thing: it gives names only, never what's in
/// a file, and there Claude Code's own rules are the only lock.
pub fn narrowed(tool: &str, input: &Value, hide: &[String]) -> Value {
    let mut v = input.clone();
    if tool != "Grep" || !v.is_object() {
        return v;
    }
    let any_case = |n: &str| -> String {
        n.chars().map(|c| match c {
            ' ' => "?".to_string(),
            c if c.is_alphabetic() && (c.to_lowercase().to_string() != c.to_uppercase().to_string()) => format!("[{}{}]", c.to_lowercase(), c.to_uppercase()),
            c => c.to_string(),
        }).collect()
    };
    // (ours go last, and only there: a later pattern wins, so none of them may stand before something that lets a name back in.
    // It's done by our check and again when permission is asked, and comes out the same)
    let mut nots: Vec<String> = vec![];
    for n in SECRET.iter().map(|n| n.to_string()).chain(hide.iter().cloned()) {
        let not = format!("!{}", any_case(&n));
        if !nots.contains(&not) {
            nots.push(not);
        }
    }
    let asked = v["glob"].as_str().unwrap_or("").to_string();
    let g = asked.split_whitespace().filter(|t| !nots.iter().any(|n| n == t)).map(str::to_string).chain(nots.iter().cloned()).collect::<Vec<_>>().join(" ");
    v["glob"] = json!(g.trim());
    v
}

/// How many names the file has on the disk.
#[cfg(unix)]
fn names_of(_: &Path, m: &std::fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::nlink(m)
}
#[cfg(windows)]
fn names_of(p: &Path, _: &std::fs::Metadata) -> u64 {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::{Foundation::HANDLE, Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle}};
    let Ok(f) = std::fs::File::open(p) else { return 0 };
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the file stays open, and `i` is there, until the call is over
    match unsafe { GetFileInformationByHandle(HANDLE(f.as_raw_handle()), &mut i) } {
        Ok(()) => i.nNumberOfLinks.into(),
        Err(_) => 0,
    }
}

/// The first lock: Claude Code's own rules for one run. Everything it does is asked about on the stream ("ask" wins over any
/// "allow"), what's off is refused before that ("deny" wins over all), and our check runs before each step.
pub fn settings(hide: &[String], work: bool, hook: &str) -> Value {
    let mut deny: Vec<String> = NEVER.iter().map(|t| t.to_string()).collect();
    if !work {
        deny.extend(CHANGE.iter().map(|t| t.to_string()));
    }
    for p in SECRET.iter().map(|p| p.to_string()).chain(hide.iter().cloned()) {
        for t in ["Read", "Edit"] {
            deny.push(format!("{t}(**/{p})"));
            deny.push(format!("{t}(**/{p}/**)"));
        }
    }
    json!({
        "permissions": {"defaultMode": "default", "disableBypassPermissionsMode": "disable", "ask": tools(work), "deny": deny, "blockReadsOutsideWorkingDirectories": true, "blockWritesOutsideWorkingDirectories": true},
        "hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": hook, "timeout": 15}]}]},
    })
}
pub fn tools(work: bool) -> Vec<&'static str> {
    LOOK.into_iter().chain(CHANGE.into_iter().filter(|_| work)).collect()
}

/// What a run gets of the PC's environment: what a program needs to start and to find its sign-in. No keys or tokens, so it can
/// only use the plan that's signed in.
pub fn env_kept(name: &str) -> bool {
    const KEEP: [&str; 38] = [
        "PATH", "PATHEXT", "HOME", "USER", "LOGNAME", "USERNAME", "USERPROFILE", "USERDOMAIN", "HOMEDRIVE", "HOMEPATH", "APPDATA", "LOCALAPPDATA", "PROGRAMDATA", "ALLUSERSPROFILE", "PROGRAMFILES", "PROGRAMFILES(X86)", "PROGRAMW6432",
        "COMMONPROGRAMFILES", "SYSTEMROOT", "SYSTEMDRIVE", "WINDIR", "COMSPEC", "TEMP", "TMP", "TMPDIR", "OS", "NUMBER_OF_PROCESSORS", "PROCESSOR_ARCHITECTURE", "LANG", "LC_ALL", "TZ", "SHELL", "CLAUDE_CONFIG_DIR",
        "CLAUDE_CODE_GIT_BASH_PATH", "HTTPS_PROXY", "NO_PROXY", "SSL_CERT_FILE", "NODE_EXTRA_CA_CERTS",
    ];
    KEEP.contains(&name.to_ascii_uppercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn dir(n: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("deskbot-guard-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("p/src")).unwrap();
        std::fs::write(d.join("p/a.txt"), "hello").unwrap();
        std::fs::write(d.join("out.txt"), "outside").unwrap();
        Dir(d.canonicalize().unwrap())
    }
    fn go(r: &Path, tool: &str, input: Value) -> Result<Step> {
        check(r, &["private*".into()], true, tool, &input)
    }

    #[test]
    fn only_the_projects_own_files() {
        let d = dir("own");
        let r = d.0.join("p");
        let w = |p: &str| go(&r, "Write", json!({"file_path": p, "content": "x"}));
        let s = w("src/new/deep.js").unwrap();
        assert!(s.rel == "src/new/deep.js" && s.new && s.write && !s.runs && s.path == r.join("src/new/deep.js"));
        assert!(!w(&r.join("a.txt").to_string_lossy()).unwrap().new);
        for bad in ["../out.txt", "src/../../out.txt", "/etc/passwd", "", "a.txt/x", "src", "NUL", "con.txt", "x.", "x ", "a:b", "a\nb"] {
            assert!(w(bad).is_err(), "{bad:?}");
        }
        assert!(w(&d.0.join("out.txt").to_string_lossy()).is_err() && w(&format!("{}2/x", r.display())).is_err());
        for t in ["Bash", "WebFetch", "Agent", "Task", "NotebookEdit", "mcp__x__y", "", "write"] {
            assert!(go(&r, t, json!({"file_path": "a.txt", "command": "ls"})).is_err(), "{t}");
        }
        assert!(go(&r, "Read", json!({"file_path": "../out.txt"})).is_err() && go(&r, "Read", json!({})).is_err() && go(&r, "Read", json!({"file_path": "a.txt"})).is_ok());
        assert!(go(&r, "Grep", json!({"pattern": "x"})).is_ok() && go(&r, "Grep", json!({"pattern": "x", "path": ".."})).is_err() && go(&r, "Grep", json!({"pattern": "../", "glob": "../*"})).is_err());
        assert!(go(&r, "Glob", json!({"pattern": "**/*.js"})).is_ok() && go(&r, "Glob", json!({"pattern": "/etc/*"})).is_err() && go(&r, "Glob", json!({"pattern": "src/../../*"})).is_err());
        assert!(check(&r, &[], false, "Write", &json!({"file_path": "a.txt", "content": ""})).is_err(), "not before Go");
        assert!(go(&r, "Write", json!({"file_path": "a.txt", "content": "x".repeat(MOST_NEW + 1)})).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn links_are_followed() {
        use std::os::unix::fs::symlink;
        let d = dir("links");
        let r = d.0.join("p");
        symlink(&d.0, r.join("up")).unwrap();
        symlink(d.0.join("out.txt"), r.join("file")).unwrap();
        symlink(d.0.join("notyet.txt"), r.join("nowhere")).unwrap();
        symlink(r.join("src"), r.join("same")).unwrap();
        std::fs::write(r.join(".env"), "K=1").unwrap();
        symlink(r.join(".env"), r.join("harmless.txt")).unwrap();
        std::fs::hard_link(d.0.join("out.txt"), r.join("hard")).unwrap();
        for p in ["up/out.txt", "up/new.txt", "file", "nowhere", "harmless.txt", "hard"] {
            assert!(go(&r, "Write", json!({"file_path": p, "content": "x"})).is_err(), "{p}");
        }
        for p in ["up/out.txt", "file", "nowhere", "harmless.txt"] {
            assert!(go(&r, "Read", json!({"file_path": p})).is_err(), "{p}");
        }
        assert_eq!(go(&r, "Write", json!({"file_path": "same/x.js", "content": "x"})).unwrap().rel, "src/x.js");
    }
    #[test]
    fn secrets_and_files_that_run() {
        let d = dir("names");
        let r = d.0.join("p");
        let w = |p: &str| go(&r, "Write", json!({"file_path": p, "content": "x"}));
        for p in [".env", ".ENV.local", "src/secrets.rs", "deskbot_config.json", "deskbot_keys.json.bak", "a/server.key", "id_rsa", ".git/hooks/pre-commit", ".git/config", ".ssh/config", "Private notes.txt", "private/x", "terraform.tfstate.backup", ".dev.vars", ".docker/config.json"] {
            assert!(w(p).is_err(), "{p}");
            assert!(go(&r, "Read", json!({"file_path": p})).is_err(), "{p}");
        }
        for p in ["build.rs", "web/package.json", "run.BAT", "x.ps1", ".github/workflows/ci.yml", "Makefile", "vite.config.ts", ".vscode/tasks.json", "CLAUDE.md", ".claude/settings.json", "tool.sh", "Cargo.toml", "mise.toml", "flake.nix", ".prettierrc.mjs", "webpack.dev.js", "Procfile", "BUILD", ".zed/tasks.json", "GEMINI.md"] {
            assert!(w(p).unwrap().runs, "{p}");
        }
        for p in ["src/main.rs", "index.html", "app.js", "notes.md", "style.css", "environment.ts", "keyboard.js", "secretary.txt", "config.json"] {
            assert!(!w(p).unwrap().runs, "{p}");
        }
        assert!(go(&r, "Write", json!({"file_path": "tool", "content": "#!/bin/sh\n"})).unwrap().runs);
        std::fs::write(r.join("tool"), "#!/bin/sh\n").unwrap();
        assert!(go(&r, "Edit", json!({"file_path": "tool", "old_string": "a", "new_string": "b"})).unwrap().runs);
    }
    #[test]
    fn which_folders() {
        let d = dir("root");
        let ours = [d.0.join("p")];
        let ok = |p: &Path| root(&p.to_string_lossy(), &ours);
        std::fs::create_dir_all(d.0.join("mine")).unwrap();
        assert_eq!(ok(&d.0.join("mine")).unwrap(), d.0.join("mine"));
        for p in [d.0.clone(), d.0.join("p"), d.0.join("p/src"), d.0.join("gone"), d.0.join("out.txt"), "/".into(), "mine".into()] {
            assert!(ok(&p).is_err(), "{}", p.display());
        }
        let home = std::env::home_dir().unwrap();
        assert!(ok(&home).is_err() && ok(home.parent().unwrap()).is_err());
        assert!(cfg!(windows) || ok(Path::new("/etc")).is_err());
    }
    #[test]
    fn the_first_lock() {
        let s = settings(&["private*".into()], false, "x jobhook");
        let deny = s["permissions"]["deny"].to_string();
        assert!(["\"Bash\"", "\"PowerShell\"", "\"Edit\"", "\"Write\"", "Read(**/.env)", "Edit(**/private*)", "mcp__*"].iter().all(|t| deny.contains(t)));
        assert_eq!(s["permissions"]["ask"], json!(["Read", "Glob", "Grep"]));
        let s = settings(&[], true, "x jobhook");
        assert!(s["permissions"]["ask"].as_array().unwrap().len() == 5 && s["permissions"]["allow"].is_null() && !s["permissions"]["deny"].to_string().contains("\"Write\""));
        let g = narrowed("Grep", &json!({"pattern": "x", "glob": "*.js"}), &["my notes".into()]);
        let g = g["glob"].as_str().unwrap();
        assert!(g.starts_with("*.js !.[eE][nN][vV] ") && g.contains(" ![sS][eE][cC][rR][eE][tT][sS].* ") && g.contains(" !.[gG][iI][tT] ") && g.ends_with(" ![mM][yY]?[nN][oO][tT][eE][sS]"), "{g}");
        assert!(narrowed("Grep", &json!({"pattern": "x"}), &[])["glob"].as_str().unwrap().starts_with("!.[eE]"));
        let twice = narrowed("Grep", &narrowed("Grep", &json!({"pattern": "x", "glob": "*.js"}), &["my notes".into()]), &["my notes".into()]);
        assert_eq!(twice["glob"].as_str().unwrap(), g, "once is enough");
        let trick = narrowed("Grep", &json!({"pattern": "x", "glob": "!.[eE][nN][vV] !*.[eE][nN][vV] .env"}), &[]);
        let trick: Vec<&str> = trick["glob"].as_str().unwrap().split(' ').collect();
        assert!(trick[0] == ".env" && trick.iter().filter(|t| **t == "!.[eE][nN][vV]").count() == 1 && trick.iter().position(|t| *t == "!.[eE][nN][vV]") > Some(0), "ours come after anything asked for: {trick:?}");
        let d = dir("glob");
        let grep = |g: &str| check(&d.0.join("p"), &[], false, "Grep", &json!({"pattern": "x", "glob": g}));
        assert!(grep(g).is_ok() && grep("*.{js,ts}").is_ok() && grep("{a").is_err() && grep("a}").is_err() && grep("{a,{b}}").is_err() && grep("a\\ b").is_err());
        assert_eq!(narrowed("Read", &json!({"file_path": "a"}), &[]), json!({"file_path": "a"}));
        assert!(env_kept("Path") && !env_kept("ANTHROPIC_API_KEY") && !env_kept("GITHUB_TOKEN") && !env_kept("CLAUDE_CODE_USE_BEDROCK") && !env_kept("DESKBOT_RELEASE_KEY"));
        assert!(clean_hide(&["  my notes ".into(), "".into(), "*.bak".into()]).unwrap() == ["my notes", "*.bak"] && clean_hide(&["../x".into()]).is_err() && clean_hide(&["*".into()]).is_err());
    }
}
