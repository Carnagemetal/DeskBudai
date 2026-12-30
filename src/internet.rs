//! Notices the PC's internet connection going and coming back, for the No Internet animations (nonet.rs)
//! and the Companion's "Back Online". Nothing is sent
//! or contacted for this: Windows keeps track of it already (it's what the network sign by the clock shows), and is asked
//! every ten seconds.

use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(10);
/// Not reachable this many times in a row: it has gone, and it wasn't only a blip.
const MISSES: u8 = 2;

#[derive(Debug, Default, PartialEq)]
struct Line {
    misses: u8,
    down: bool,
}
#[derive(Debug, PartialEq)]
enum Turn {
    Gone,
    Back,
}
impl Line {
    fn heard(&mut self, up: bool) -> Option<Turn> {
        if up {
            self.misses = 0;
            return std::mem::take(&mut self.down).then_some(Turn::Back);
        }
        self.misses = self.misses.saturating_add(1);
        (self.misses >= MISSES && !std::mem::replace(&mut self.down, self.misses >= MISSES)).then_some(Turn::Gone)
    }
}

pub async fn watch() {
    let (mut line, mut last) = (Line::default(), Instant::now());
    loop {
        tokio::time::sleep(EVERY).await;
        // the PC slept: it takes a moment to get its connection back, which isn't worth a word
        if last.elapsed() > EVERY * 3 {
            line = Line::default();
            crate::nonet::afresh();
            tokio::time::sleep(EVERY * 2).await;
        }
        last = Instant::now();
        let Ok(Some(up)) = tokio::task::spawn_blocking(up).await else { continue };
        match line.heard(up) {
            Some(Turn::Gone) => {
                tracing::info!("the internet connection has gone");
                crate::ai::cut_off();
                crate::nonet::gone();
            }
            Some(Turn::Back) => {
                tracing::info!("the internet connection is back");
                crate::nonet::back();
                crate::ai::online("The internet");
            }
            None => {}
        }
    }
}

/// Whether Windows says any connection reaches the internet. None: it can't tell.
#[cfg(windows)]
fn up() -> Option<bool> {
    use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
    let l = NetworkInformation::GetConnectionProfiles().ok()?;
    Some(l.into_iter().any(|p| p.GetNetworkConnectivityLevel().is_ok_and(|v| v == NetworkConnectivityLevel::InternetAccess)))
}
/// (Only for the page tests: a file that says so.)
#[cfg(not(windows))]
fn up() -> Option<bool> {
    std::fs::read_to_string(std::env::var("DESKBOT_TEST_INTERNET").ok()?).ok().map(|t| t.trim() != "gone")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_blip_is_nothing_and_each_drop_is_told_once() {
        let mut l = Line::default();
        assert_eq!([true, false, true].map(|u| l.heard(u)), [None, None, None], "a blip");
        assert_eq!([false, false, false].map(|u| l.heard(u)), [None, Some(Turn::Gone), None]);
        assert_eq!([true, true].map(|u| l.heard(u)), [Some(Turn::Back), None]);
    }
}
