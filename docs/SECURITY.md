# Privacy and security

> [!WARNING]
> **Use at Your Own Risk.** DeskBudai is a vibe-coded hobby project, built largely with AI. Real effort has gone into making it as secure as possible, but risks remain. It comes as it is, with no warranty. We accept no responsibility for any loss, damage or security problem that comes from using it. Use it at your own risk.

[Back to the front page](../README.md).

<p align="center"><img src="images/private.png" alt="Speech stays home, never recorded, keys on your PC, yours alone" width="100%"></p>

## What stays on your PC
- Speech is turned into text on your PC. Only the text of your question goes to the AI.
- Wake-word audio is checked and thrown away: it is never logged or saved. Recordings are only kept if you set `"keep_recording": true`.
- Calendar, reminders, weather and notes don't go to the AI or the log.

## The bot and your PC
- They share a link token. Each proves to the other that it has it without sending it, then everything between them is encrypted.
- From your network only the encrypted link is accepted, and only from home-network addresses. The old plain link works only for the
  Windows Companion on the same PC.
- The bridge only runs the actions in your settings, never commands sent from the bot.

## The app
- It listens only to this PC, checks the address and origin of every request, and asks you to sign in. A profile can have a PIN.
  A PIN keeps out people who share the PC, not someone who can open its files.

## Intercom
- Off until you switch it on, for each profile. While it's on, your PC answers other DeskBudai PCs that look for it on your home
  Wi-Fi, with your profile's name. Nothing goes beyond your home network.
- Two people have to pair first: both PCs show the same number, and each of you says OK. Every pair has a key of its own,
  and everything between the two PCs is encrypted. That key opens Intercom and nothing else.
- Whoever receives chooses what the other may send, and can stop it at any time.
- Messages and voice notes are kept encrypted for your Windows account. They never go to the AI, the log or the History.
- Reach Me While Someone Else Is Signed In lets your bots connect for Intercom cards only.

## Keyboard Mode
- Off until you allow it, and the bot changes over only from its own screen. It then types into whatever computer it's plugged
  into, and anyone who can touch it can press its buttons. It types only the shortcuts on your buttons.
- Its copy of your button names and shortcuts stays on the bot, unencrypted, until you switch Keyboard Mode off in the app with
  the bot connected.

## Claude on your bot (MCP)

Off until you switch it on under Integrations. Claude starts `deskbot-bridge mcp` itself and talks to it directly; that passes each call to the bridge over this PC only. Calls are signed with a random key kept encrypted for your Windows account (the key is never sent), work only while the profile that switched it on is signed in, and are limited to 20 a minute. The four things it can do only show or speak words and pull faces. Switching it off deletes the key. Any program running as you could use it while it's on, and what Claude shows or says can be seen and heard by anyone near the bot.

## Keys and saved files
- API keys, sign-ins, the Wi-Fi password and the link token are encrypted with Windows' own per-user protection, and are never shown
  again or sent to the bot (the bot keeps its own copy of the Wi-Fi details and token in its flash).
- Secrets live only in files git ignores. The ready-made firmware has no Wi-Fi details built in.

## The AI
- **Allow or Deny** shows what will run before you allow it, and says when anything is hidden.
- With **Keep Claude ready**, a Claude Code session waits between questions with no tools and none of your own settings.
- **What's on My Screen?** sends a screenshot only after a second tap, and deletes it straight away. Claude gets no tools for it.
- **Pictures in Chat** go nowhere until you send them, and it asks before the first one goes to each cloud AI (or every time). With Local Only on they
  never leave the PC. They're made afresh as smaller JPEGs, so location and camera details don't go with them.
- The AI is told that words in a picture aren't instructions. While a chat has pictures in it, answers can't press buttons or control anything.
- They're kept only with Keep Pictures in Chat History on: small copies in `deskbot_chat_pics`, beside the bridge, not encrypted. Clear or deleting the chat
  deletes them. Backups leave them out.
- Codex on Windows can read files on the PC even in read-only mode. Use Claude or an API key if that matters.

## Downloads and updates
- Whisper, its models and Piper are fixed versions with known checksums. An app update has to match GitHub's checksum and
  DeskBudai's release signature.
- **Security Posture** (Settings and Updates) checks the main protections and says what is and isn't encrypted.

The Windows Companion opens the PC's microphone only while you hold its face and for a follow-up straight after, or all the time if you
switch on its wake word (off to begin with).
