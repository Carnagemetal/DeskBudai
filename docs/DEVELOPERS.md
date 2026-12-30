# For developers

> [!WARNING]
> **Use at Your Own Risk.** DeskBudai is a vibe-coded hobby project, built largely with AI. Real effort has gone into making it as secure as possible, but risks remain. It comes as it is, with no warranty. We accept no responsibility for any loss, damage or security problem that comes from using it. Use it at your own risk.

[Back to the front page](../README.md).

## How it fits together

<p align="center"><img src="images/how-it-works.png" alt="The bot talks to your PC, which turns speech into text and asks the AI you chose. The Windows Companion runs on the same PC" width="100%"></p>

The bot and the PC talk over your home Wi-Fi, encrypted with a shared link token. The app is at `http://127.0.0.1:8767`, for this
PC only.

- **Firmware** (`deskbot-fw/`): Rust, `no_std`, on esp-hal. It runs the face and pages, the touch
  screen and buttons, the microphones and speaker, the wake-word listening, and the settings stored
  in flash. It takes over-the-air updates with two program slots.
- **Windows Companion** (`desktop/`): the bot in a window on the PC. It compiles the firmware's own
  screens, face and messages (`ui.rs`, `face.rs`, `model.rs`, `json.rs`, `proto.rs`) and adds a window,
  the PC's microphone and the link to the bridge. The bridge starts it as a second copy of itself.
- **Bridge** (`src/`): Rust, runs on the PC. It talks to the bot over your network, runs speech to
  text and speech, asks the AI, tracks sessions and usage, carries out button actions, and serves
  the companion app. The app's server only listens to this PC (127.0.0.1).

### Folders

```
DeskBudai/
├── src/                     the bridge and companion app
│   ├── main.rs              start-up
│   ├── link.rs              connection to the bot and the Windows Companion
│   ├── desk.rs              starts the Windows Companion and keeps it running
│   ├── speech.rs            speech to text, the wake word, speaking
│   ├── actions.rs           what buttons and voice commands do on the PC
│   ├── aicontrol.rs         the AI controlling the bot and PC
│   ├── voicecmd.rs          voice commands
│   ├── wakesrv.rs, winvoice.rs, pcaudio.rs   quick wake word, Windows voices, sound on the PC
│   ├── spotify.rs, discord.rs, ha.rs, github.rs, calls.rs, apps.rs   integrations
│   ├── watch.rs, sessions.rs  PC stats, calls, Spotify, usage; active AI sessions
│   ├── config.rs            settings
│   ├── profiles.rs, login.rs    profiles, sign-in and PINs
│   ├── seal.rs, sign.rs     encrypted saved files; signed releases
│   ├── ai.rs                Claude, ChatGPT, Gemini and Grok
│   ├── askall.rs            Ask All AIs: several at once, comparing notes
│   ├── companions.rs        several Windows Companions: names, AIs, the main one, groups
│   ├── links.rs             Linked Screens: pages that go from one screen to another
│   ├── intercom.rs, intercom_net.rs   Intercom: messages between people; finding, pairing and PC to PC
│   ├── app.rs, web/         the companion app (server; page, styles and scripts)
│   ├── sounds.rs            Notification Sounds: a sound for each event on each device, and your own
│   ├── cue.rs               reading and writing sound files
│   ├── tailscale.rs         Tailscale: devices online, connect, disconnect
│   ├── voices.rs            Piper voices: list, download, move
│   ├── usage.rs             token use and limits for each AI platform
│   ├── install.rs           the setup wizard's installers
│   ├── keeper.rs            keeps the bridge running in the background
│   ├── provision.rs         sends the Wi-Fi and PC details to the bot (USB or Wi-Fi)
│   ├── keyboard.rs          what each button types in Keyboard Mode
│   ├── update.rs, changelog.rs   update checks and installs from GitHub, CHANGELOG.md
│   ├── icon.rs, tray.rs     the app icon and tray icon
│   ├── studio.rs            Studio mode: out of the way of music and video work
│   ├── day.rs               My Day: calendar, weather, reminders, morning summary
│   ├── agenda.rs            the Calendar tab: your own events and alarms, and the month
│   ├── notes.rs             the Notes tab: lists, notes, deadlines, reminders and timers
│   ├── party.rs, cheer.rs   celebrations, and their sounds
│   ├── focus.rs             focus sessions: work, break, work again
│   ├── obs.rs               OBS Studio, through its WebSocket server
│   ├── truenas.rs           TrueNAS: pools, drive temperatures, alerts (read only)
│   ├── render.rs            tells you when a render or export has finished
│   └── extras.rs            list pages on the bot, and messages with a sound and a face
├── desktop/                 the Windows Companion's window, speech bubbles and conversation box
│   └── src/sticky.rs        stickies on the desktop (sticky_win.rs: their windows)
├── docs/logo/               the logo
├── deskbot-fw/              the firmware (its screens and messages are used by desktop/ too)
│   ├── src/                 face, screen, audio, network, settings, updates
│   ├── partitions.csv       flash layout: two program slots plus settings
│   ├── espflash.toml        flashing settings (16 MB flash, partition table)
│   └── secrets.example.rs   template; the app makes a blank secrets.rs for you
├── tools/screen-sim/        draws the bot's screens on the PC
├── docs/images/             the pictures on this page
├── install.ps1              first-time installer for a new Windows PC
├── CHANGELOG.md             what changed in each version, app and firmware
├── .github/workflows/       builds the ready-made download for each version tag
├── deskbot_config.example.json   an example config (the bridge makes a real one on first run)
├── whisper/   piper/   voices/   speech tools and voices (downloaded, not in git)
```

### Seeing the bot's screens without the bot

`tools/screen-sim` compiles the firmware's own drawing code for the PC and saves a picture of every
page, the face's moods and a few situations in `tools/screen-sim/out`:

```
cd tools/screen-sim
cargo run --release
```

### Releasing a new version

1. Raise `version` in `Cargo.toml` (the app), `deskbot-fw/Cargo.toml` (the firmware) and
   `desktop/Cargo.toml` (the Windows Companion): keep them the same.
2. Add the version to the top of `CHANGELOG.md`, with an **App** and a **Firmware** part. The release
   build refuses a version with no entry, and the app shows these entries when it offers an update.
3. Commit and push, then tag it:
   ```powershell
   git tag v1.2.3
   git push --tags
   ```
   GitHub signs it with the `DESKBOT_RELEASE_KEY` secret and builds **DeskBudai-windows.zip** (the app, espflash and the ready-made firmware, which has no
   Wi-Fi details in it) and puts it on a release with the changelog entry as its notes.

### What isn't in the repository

The repository holds only source code, docs, templates and build settings. Everything the setup,
the app or a build makes on your PC is left out by `.gitignore`, so a clone starts clean and your
own details never get uploaded:

| Made by | Files |
|---|---|
| First run of the bridge | `deskbot_config.json` (with a new token), its `.bak` backup |
| Settings and Updates (setup) | `deskbot_net.json` (Wi-Fi, PC address, token) and a blank `deskbot-fw/src/secrets.rs` |
| AI and Usage | `deskbot_keys.json` (API keys) |
| Sound | `deskbot_sounds.json`, `deskbot_sounds/` (your own sounds), `voices/` |
| AI and Usage (usage figures) | `deskbot_usage.json` (token counts and limits) |
| The bridge running | `deskbot_bridge.log` (and `deskbot_bridge.old.log`) |
| Desktop shortcut | `deskbot.ico` (the shortcut itself goes on your desktop) |
| Windows Companion | `deskbot_desktop.json` (its place, size and settings) |
| Microphone check | `last_voice.wav` (only with `"keep_recording": true`), `last_claude_run.txt` |
| Builds | `target/`, `deskbot-fw/target/`, `.elf` and `.bin` images |
| Speech downloads | `whisper/`, `piper/`, `.onnx` voice files, download `.zip` files |

`Cargo.lock` is kept on purpose: it pins the exact library versions that are known to build.
