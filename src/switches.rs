//! The switches the page tests need (`DESKBOT_DRYRUN`, and those that point DeskBudai at stand-ins for other services).
//! They only work in a build made with the `test-switches` feature, which `tools/app-test/run.sh` makes for itself. In every
//! other build they're taken away before anything can read them, so setting one does nothing.

/// Two of ours are no test switches: the keeper's own mark on the bridge it starts, and the key releases are signed with.
const REAL: [&str; 2] = [crate::keeper::WORKER_ENV, crate::sign::SECRET_ENV];

/// A test switch, however it's written (on Windows, big and small letters are the same).
fn is_one(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    n.starts_with("DESKBOT_") && !REAL.contains(&n.as_str())
}

/// Call it first of all, before there are other threads.
pub fn take_away() {
    if cfg!(feature = "test-switches") {
        return;
    }
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(is_one) {
            // SAFETY: the program has only just begun, with one thread, so nothing else reads them meanwhile
            unsafe { std::env::remove_var(&name) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_tests_own() {
        for n in ["DESKBOT_DRYRUN", "deskbot_dryrun", "DESKBOT_LOGIN", "DESKBOT_TEST_DAY", "DESKBOT_OLLAMA_BASE", "DESKBOT_GITHUB_API"] {
            assert!(is_one(n), "{n}");
        }
        for n in ["DESKBOT_WORKER", "DESKBOT_RELEASE_KEY", "PATH", "RUST_LOG"] {
            assert!(!is_one(n), "{n}");
        }
    }
    #[test]
    fn off_unless_asked_for() {
        let t = include_str!("../Cargo.toml");
        assert!(t.contains("\ntest-switches = []\n") && !t.lines().any(|l| l.starts_with("default") && l.contains("test-switches")));
    }
}
