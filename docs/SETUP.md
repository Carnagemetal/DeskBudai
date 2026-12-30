# Setting up and using DeskBudai

> [!WARNING]
> **Use at Your Own Risk.** DeskBudai is a vibe-coded hobby project, built largely with AI. Real effort has gone into making it as secure as possible, but risks remain. It comes as it is, with no warranty. We accept no responsibility for any loss, damage or security problem that comes from using it. Use it at your own risk.

[Back to the front page](../README.md).

## Set up from scratch

### The ready-made download (no programming tools)

1. Download **DeskBudai-windows.zip** from the newest release on the GitHub **Releases** page, and
   unzip it somewhere you'll keep it (not Downloads), for example `Documents\DeskBudai`.
2. Run **DeskBudai.exe**. Windows may warn that it doesn't know the app: choose **More info → Run
   anyway**. The app opens with its setup wizard.
   **No board?** Do the **Speech** and **AI** steps, skip the rest, and choose **Show it** beside Windows
   Companion in the last step. You're done.
3. The wizard asks what you're setting up (**Desk Bot**, **This PC** or **Both**) and shows only those steps. For the bot,
   plug it in by USB, type your Wi-Fi password and press **Set Up My Bot**.

Everything else in the app works the same as building from source. The app checks GitHub for new
versions (Settings and Updates → Updates), installs them, and then updates the bot: over the
USB-C cable if it's plugged into the PC, otherwise over Wi-Fi.

### Building from source (Windows)

1. Get the code:
   ```powershell
   git clone https://github.com/<you>/DeskBudai.git
   cd DeskBudai
   ```
2. Run the installer:
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\install.ps1
   ```
   It installs what's missing to build the bridge (Visual Studio Build Tools with C++, and Rust,
   both through winget), builds the bridge, starts it and opens the DeskBudai app.
3. The app's **setup wizard** opens. Choose **Desk Bot**, **This PC** or **Both**: it covers speech, the AI, connecting the bot
   (building tools, Wi-Fi and flashing behind one button) and, for the Windows Companion, sound.

   Run it again any time from **Settings and Updates → Run the setup wizard**. If Windows asks whether to allow the
   bridge on networks, choose **Private networks**.

From then on, open DeskBudai from the desktop shortcut or the tray icon, and use **Settings and Updates → Update the bot** for new firmware.

### Running the bridge

- The bridge runs in the background with an icon by the clock. Closing the app window, or the
  window it was started from, doesn't stop it, and it starts again by itself if it crashes.
- **Disconnect** (top of the app, or the tray icon's menu) stops it. The desktop shortcut starts it
  again and opens the app.
- To have it start with Windows: **Settings and Updates → App settings → Start with Windows**.
- Its log is in `deskbot_bridge.log`. To watch the log in the window instead, start it with
  `cargo run --release -- --console`.

### Doing it by hand

Everything the installer and wizard do, if you'd rather:

1. **Rust** from <https://rustup.rs> (with the Visual Studio C++ build tools it asks for), then the
   ESP32 toolchain and the flashing tool:
   ```powershell
   cargo install espup --locked
   espup install
   cargo install espflash --locked
   ```
2. **Speech**: [whisper.cpp](https://github.com/ggml-org/whisper.cpp) for Windows unzipped into
   `whisper\` with `ggml-small.en.bin` (and `ggml-tiny.en.bin` for a faster wake word), and
   [Piper](https://github.com/rhasspy/piper/releases) unzipped into `piper\`. Voices download in the
   app (Sound → Voice → More voices…; hear them on the
   [Piper samples page](https://rhasspy.github.io/piper-samples/)). The commands go in the `voice`
   section of `deskbot_config.json`: see `deskbot_config.example.json`, where `{wav}` stands for
   the sound file.
3. **Start the bridge** with `cargo run --release`. The first run creates `deskbot_config.json` with
   a fresh random token.
4. In the app, on **Settings and Updates**: under **Setup and Connection** fill in **Connection Settings** and press
   **Save and Send**, then under **Advanced Tools** press Find Ports, then Build and Flash. Then **AI and Usage**:

| | With your plan | With an API key |
|---|---|---|
| **Claude** | Install Claude Code (in PowerShell: `irm https://claude.ai/install.ps1 \| iex`), then **Sign in…** | Key from platform.claude.com → Settings → API keys |
| **ChatGPT** | Install Node.js, then `npm i -g @openai/codex`, then **Sign in…** | Key from platform.openai.com/api-keys |
| **Gemini** | (not available) | Key from aistudio.google.com (a free allowance, with limits) |
| **Grok** | (not available) | Key from console.x.ai (add credits first) |

Sign-ins happen in your browser through each company's own tool: DeskBudai never sees your
password. API keys are kept in `deskbot_keys.json` on your PC, and are never shown again or sent
to the bot.

## The Windows Companion

<p align="center"><img src="images/companion.png" alt="The Windows Companion in the corner of a PC screen, answering in a speech bubble" width="100%"></p>

Switch it on in the **Windows Companion** tab (or on Home, or from the tray icon).

| To | Do this |
|---|---|
| Move it | Drag its black border |
| Type a question | Click the face. Enter asks, Esc closes the field |
| Open the conversation box | Double-click the face. Esc goes back to the small one |
| Show the side bar | The button left of the typing field: your active and recent chats |
| Look back at an old chat | **Chat History** at the foot of the side bar: search, carry one on or delete it |
| Clear the words away | **Clear** in the conversation box, with Undo. The AI still remembers them; **New Chat** starts afresh |
| Talk | Hold the face, speak, let go |
| Press a button | Click it: the keyboard stays with the program you're using |
| Change page | Drag sideways across the screen |
| See how it's thinking | Click the thought bubble |
| Read a long answer | Turn the mouse wheel over the speech bubble. Click the bubble to put it away |
| Size, new chat, minimise to the tray | Right-click it |
| Open a link in an answer | Click it |
| Give it its own pages and buttons | Windows Companion tab, **Pages and Buttons** |

- **Hide until I say the wake word** (under Window Settings in its tab): it stays out of sight, comes to the front when
  you call it, and hides again when you've finished.
- **Microphone** (Sound → Sound Desk): the PC's usual one, any other that's plugged in, or the bot's. With the
  bot's, the bot does the listening, and the companion shows and says the answer.
- **Follow the mouse pointer** and **Play now and then** (under Appearance): its eyes follow your pointer for a few seconds,
  and every few minutes it plays: a ball, peekaboo, a dance, a firefly, an eye swap, knocking on the side, or running
  at it until the window falls over. Click it to stop. The window always ends up where you left it.
- **Idle Animations** (in the app, under Bots): how often, how many at a time, and a switch for each one and each
  game. The bot and the companion share them.
- **Bevelled edge** (under Appearance): a fine line and a soft shadow round it, so it stands out.

- **Chat Box Animations** (in its tab): in the conversation box the eyes play peekaboo, fly a paper plane, turn to hearts when
  you say thank you, and clear the words away for New Chat or Clear. They also open and close the box and its side bar. Choose
  how often, which you like, or switch them off. A click or typing skips one.

It shares your AI, conversation and timers with the board, and your pages unless you give it its own. Size, volume, brightness and the
microphone are its own, and it can have its own face. Everything it says plays through the PC.


## Profiles and signing in

- **Profiles** (Settings and Updates → Profiles, or the menu at the top right): each person has their own settings, pages, keys, notes,
  calendar, chats and bot. One is in use at a time, and switching restarts the app for a few seconds.
- **Sign Out**, in the same menu, goes to "Who's Using DeskBudai?". The bot carries on as it was.
- **A PIN** (four figures) is optional. If you forget it, your own bot can show a code instead. A profile can sign out by itself when the PC locks.
- DeskBudai's own window, opened from its icon or shortcut, signs in by itself. Any other browser asks once for a six-figure code shown
  on the bot and the Companion.
- Claude Code and Codex sign-ins belong to your Windows account, so profiles share them.

## Claude Code and Codex status (optional)

In the app, open **Integrations**, **Claude Code and Codex**, and press **Set Up** beside each. It adds DeskBudai to the tool's own hooks
(`%USERPROFILE%\.claude\settings.json`, `%USERPROFILE%\.codex\hooks.json`), leaves everything else in the file alone and keeps a copy
of it as it was. In Codex, type `/hooks` afterwards and trust the new ones. If you move the DeskBudai folder, press Remove and Set Up
again.

To do it by hand, and for the plan limits on the Usage page, add the bridge as a hook and status line
command in Claude Code's `settings.json` (`%USERPROFILE%\.claude\settings.json`). Run
`deskbot-bridge.exe hook` for the hook events (SessionStart, UserPromptSubmit, PreToolUse,
PostToolUse, PermissionRequest, Notification, Stop, SessionEnd) and `deskbot-bridge.exe statusline`
as the status line. For Codex it is `deskbot-bridge.exe hook codex`.

With the PermissionRequest hook in place, the bot also shows what they ask permission for, with **Deny** and **Allow**. The
hook waits up to two minutes for a tap, so leave its `timeout` out, or set it to 150 or more. With no tap, Claude Code's own
question decides. Switch it off in the same place.

## Troubleshooting

- **The bot won't connect**: check the Wi-Fi is 2.4 GHz and the password is right, and that the PC
  address hasn't changed (`ipconfig`). Then plug the bot in by USB and press **Save and send** under
  Settings and Updates → Connection settings.
- **The Windows Companion isn't showing**: check it's on in its tab, then press **Bring it back** there.
- **The Windows Companion can't hear you**: hold its face for about a second before you speak. In Windows, let
  desktop apps use the microphone (Settings → Privacy and security → Microphone).
- **"Access is denied" when flashing**: another program has the USB port (a serial monitor, or a
  terminal running `cargo run` in `deskbot-fw`). Close it and try again.
- **The PC can't find the bot after using Keyboard Mode**: on the bot, open Settings and tap **Back to Full Mode**, or hold
  BOOT for 5 seconds. If the screen doesn't answer, switch the bot off, hold BOOT while you plug it into the PC, let go, and
  update it over USB.
- **An update fails**: the bot keeps its current firmware. Plug it into the PC with a USB-C data cable and press
  **Update the bot** again: the cable is used first.
- **The companion has disappeared**: if **Hide until I say the wake word** is on, say the wake word, or press
  **Show it now** in its tab.
- **Answers are slow**: on AI and Usage, leave **Keep Claude ready** on, choose Haiku or Sonnet, and set effort to
  **Automatic (quick)**.
- **"isn't installed" right after installing a tool yourself**: press **Disconnect**, then open
  DeskBudai from the desktop shortcut. (Tools the wizard installs are found straight away.)
- **Noise from fans or hum in the PC's microphone**: turn on **Cancel background noise** on the Sound Desk and use the test there.
- **The app says it lost the bridge**: it normally restarts within seconds. If it doesn't, the end
  of `deskbot_bridge.log` says why; after 5 crashes in 2 minutes it stops trying.
- **Slow wake word**: run the setup wizard's **Speech** step, which adds the small model for it.
