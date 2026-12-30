//! DeskBudai on the desktop: the same bot as the board, in a small window that stays on top of
//! everything and can be dragged anywhere. The mouse is the finger: click to tap, drag across the
//! screen to change page, hold the face to talk, click it to type.
//!
//! The screens, the face and what the bridge's messages do are the firmware's own code (ui.rs,
//! face.rs, model.rs, json.rs and proto.rs in deskbot-fw/src), compiled here unchanged. Only
//! how shapes and letters are drawn is its own (gfx.rs), so that they're sharp at any size. This crate
//! adds what the board's chips do on the bot: the clock, the link to the bridge, the microphone,
//! and a window instead of a panel.

#![allow(clippy::all)]
// without the window (anywhere but Windows) much of this has nothing to call it
#![cfg_attr(not(windows), allow(dead_code))]
extern crate alloc;

#[allow(dead_code, unused_imports)]
#[path = "../../deskbot-fw/src/face.rs"]
mod face;
#[allow(dead_code, unused_imports)]
#[path = "../../deskbot-fw/src/json.rs"]
mod json;
#[allow(dead_code, unused_imports)]
#[path = "../../deskbot-fw/src/model.rs"]
mod model;
#[allow(dead_code, unused_imports)]
#[path = "../../deskbot-fw/src/proto.rs"]
mod proto;
// (there's no motion sensor in a window: only its tests are for here)
#[cfg(test)]
#[path = "../../deskbot-fw/src/taps.rs"]
mod taps;
#[allow(dead_code, unused_imports)]
#[path = "../../deskbot-fw/src/ui.rs"]
mod ui;

mod acts;
mod audio;
mod denoise;
mod bar;
mod batted;
mod bubble;
mod chat;
pub mod chats;
mod engine;
pub mod film;
mod genie;
pub mod group;
pub mod grp;
mod gfx;
mod jobs;
/// What the bridge has to know about the Message Animations.
pub mod posts {
    pub use crate::face::post::{on_the_ticker, sending_for, words_after};
}
mod link;
mod links;
mod logo;
mod made;
mod mail;
mod net;
#[cfg(test)]
mod mark_tests;
#[cfg(test)]
mod nonet_tests;
mod pics;
mod play;
mod prefs;
mod pull;
mod skin;
mod pour;
mod spring;
mod sticky;
mod team;
#[cfg(windows)]
mod sticky_win;
#[cfg(windows)]
mod ask;
#[cfg(windows)]
mod win;

use std::path::PathBuf;

/// What the bridge tells it when it starts it.
pub struct Opts {
    /// the bridge's port on this PC, and the token that lets a bot in
    pub port: u16,
    pub token: String,
    /// where the size, place and settings are remembered
    pub state: PathBuf,
    /// which Companion this is ("desk" is the first), how many opened before it, and where its chats and those of a group
    /// with its shared box are kept
    pub id: String,
    pub nth: usize,
    pub chats: PathBuf,
    pub group_chats: PathBuf,
    /// the app has just been updated, and they were showing that together: where its window was for it (its corner and side in
    /// real pixels), and how big it's set to there
    pub seat: Option<((i32, i32), i32, u16)>,
}

/// Show the desktop DeskBudai until it's hidden or the bridge stops.
#[cfg(windows)]
pub fn run(o: Opts) -> anyhow::Result<()> {
    win::run(o)
}
#[cfg(not(windows))]
pub fn run(_: Opts) -> anyhow::Result<()> {
    anyhow::bail!("the desktop DeskBudai works on Windows only")
}

#[cfg(test)]
mod tests;
