//! "Needs you": when the Claude app posts a Windows notification, the bot says so. Only which program posted is looked at,
//! never what the notification says.

use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use crate::app::hub;

/// What Windows lets us do: 0 not looked yet, 1 allowed, 2 refused, 3 not on this system.
static ACCESS: AtomicU8 = AtomicU8::new(0);

pub fn access() -> &'static str {
    ["", "allowed", "refused", "none"][ACCESS.load(Ordering::Relaxed) as usize]
}

/// Is this the Claude app: the Store kind, or the one installed from the website.
#[cfg(any(windows, test))]
fn is_claude(id: &str, name: &str) -> bool {
    id.starts_with("Claude_") || id.contains("AnthropicClaude") || name == "Claude"
}

/// Which of Claude's notifications are new since last time. The first look only takes note of what's there.
#[derive(Default)]
struct Seen(Option<Vec<u32>>);

impl Seen {
    fn new_ones(&mut self, now: Vec<u32>) -> bool {
        let new = self.0.as_ref().is_some_and(|was| now.iter().any(|n| !was.contains(n)));
        self.0 = Some(now);
        new
    }
}

#[cfg(windows)]
fn look() -> Option<Vec<u32>> {
    use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Access};
    use windows::UI::Notifications::NotificationKinds;
    let ask = || -> windows::core::Result<Option<Vec<u32>>> {
        let l = UserNotificationListener::Current()?;
        let mut a = l.GetAccessStatus()?;
        // asked once; after that the answer is changed in Windows' own settings
        if a == Access::Unspecified && ACCESS.load(Ordering::Relaxed) == 0 {
            a = l.RequestAccessAsync()?.join()?;
        }
        if a != Access::Allowed {
            ACCESS.store(2, Ordering::Relaxed);
            return Ok(None);
        }
        ACCESS.store(1, Ordering::Relaxed);
        let mut ids = vec![];
        for n in l.GetNotificationsAsync(NotificationKinds::Toast)?.join()? {
            // (one that won't say who posted it isn't Claude's)
            let who = n.AppInfo().and_then(|a| Ok((a.AppUserModelId()?.to_string(), a.DisplayInfo()?.DisplayName()?.to_string())));
            if who.is_ok_and(|(id, name)| is_claude(&id, &name)) {
                ids.push(n.Id()?);
            }
        }
        Ok(Some(ids))
    };
    ask().unwrap_or_else(|_| {
        ACCESS.store(3, Ordering::Relaxed);
        None
    })
}
#[cfg(not(windows))]
fn look() -> Option<Vec<u32>> {
    ACCESS.store(3, Ordering::Relaxed);
    None
}

/// Windows' "it's changed" event doesn't work for an ordinary program, so it looks once a second.
pub async fn watch() {
    let mut seen = Seen::default();
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if !hub().cfg().permit.app_alert {
            seen = Seen::default();
            continue;
        }
        let Ok(Some(ids)) = tokio::task::spawn_blocking(look).await else {
            tokio::time::sleep(Duration::from_secs(30)).await;
            continue;
        };
        if !seen.new_ones(ids) {
            continue;
        }
        // no sound while recording or on a call
        if crate::studio::on() || !tokio::task::spawn_blocking(crate::calls::in_use).await.unwrap_or_default().is_empty() {
            crate::extras::tell_task("Claude needs you", "curious", true);
        } else {
            crate::extras::tell_task("Claude needs you", "curious", false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_new_ones_from_claude() {
        assert!(is_claude("Claude_pzs8sxrjxfjjc!Claude", "Claude") && !is_claude("Microsoft.Outlook", "Outlook"));
        let mut s = Seen::default();
        assert!(!s.new_ones(vec![1, 2]), "what was there at the start");
        assert!(!s.new_ones(vec![2]), "one put away");
        assert!(s.new_ones(vec![2, 3]));
        assert!(!s.new_ones(vec![2, 3]));
    }
}
