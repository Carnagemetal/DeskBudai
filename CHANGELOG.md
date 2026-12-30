# Changelog

Every DeskBudai version, with what changed in the app (the bridge and companion app on your PC) and
in the firmware (the bot). The app's update check shows the entries between your version and the
newest, and each GitHub release carries its own entry.

Add a new entry at the top for every version, with both parts, before tagging it.

## First public release: what's in it

DeskBudai has been built in small steps since 20 December 2026. Every version is listed below, back to the first.
The big additions since 0.9.29:

- **More than one buddy:** several bots and Windows Companions, Linked Screens, Task Groups and coding jobs.
- **Talk and ask:** Ask All AIs, a free local AI, pictures in the chat, and bots that ask before they act.
- **Round the house:** Intercom with announcements, messages and voice notes.
- **Away from home:** Keyboard Mode turns the bot into a USB keyboard.
- **Everyday:** routines, NFC tags, Morning Briefing, Quiet Hours, Backup and Restore.
- **Fun:** hundreds of new animations for the chat box, groups of Companions, messages and updates.

## [0.12.5] - 2026-12-30

### App

**Fixed**
- Disconnect now waits until slow Companions have been told to close.
- Tighter checks on the firewall rule that keeps speech on this PC.

### Firmware

**Fixed**
- The vibration motor is stopped before the bot restarts.

## [0.12.4] - 2026-12-30

### App

**Added**
- **A Now Playing Banner switch for each Companion**, on its card under Windows Companion, Companions. Off, that one doesn't show the song under its face or the cover in its place. The bots aren't touched, and the Now Playing page you swipe to stays.

**Changed**
- **Joined Companions show the song once.** Only the main one shows it. In a group without the main one, it's the one with the shared chat box.

**Fixed**
- **Joined Companions came apart when spun or dragged fast.** The one you held moved the others a step at a time, and a step could be lost before a window had taken the last one. Each now goes straight to its place beside the one you hold.
- **Joined Companions twitched while being dragged.** The others no longer pull back towards the one with the shared chat box while the mouse is moving the group.
- **Disconnect from the tray icon left the Companions on the desktop.** They now close, as they do from the app page.
- **No more "public and private networks" pop-up for speech.** DeskBudai blocks Parakeet's speech program in Windows Firewall, so it can't be reached from any network. Windows asks for permission once, and the app says first: "Windows will ask permission so speech stays on this PC only". It asks before Download, or once when you open the app page if you already have Parakeet.
- **If you say no,** nothing changes and Whisper writes your questions down. Press Allow in Sound, Voice Commands, Understanding Your Questions, to be asked again.

### Firmware

No changes. The version number moves with the app.

## [0.12.3] - 2026-12-30

### App

**Added**
- **See which Task Group each bot and Companion is in.** While a group is on, everyone in it has a thin border in the group's colour. A small pill at the top gives the group's name, and what its coding job is doing, such as "Coding · Editing ui.rs".
- **Needs You and Job Done in the pill.** When a job waits for you the dot and border turn amber and slowly pulse, there's one short sound, the eyes glance up at it every few minutes, and a Companion's window gives one small shake. Tap the pill to stop the pulse. Job Done is green for ten seconds.
- **Group Colour:** six to choose from, on each group's card or its Edit page. A new group gets one that isn't in use.
- **Task Groups, Show on Faces:** the border, when the name shows (Always, Now and Then or Never), and each part of the Needs You alert. Desk Bots and Companions have their own switches.
- **Task Groups, Vibration Motor:** for a motor you've added to a Desk Bot yourself. Off until you switch it on. Buzz for Alerts, Buzz for Taps, Strength and Test It. Wiring is in the boards guide.
- **Licences of other people's work:** NOTICE and the LICENSES folder list the fonts and parts that DeskBudai uses, and each download comes with every library's licence.

**Changed**
- Bots in the job's own group show it in the pill instead of the banner at the bottom. Other bots, and bots with the name set to Never, still have the banner.

### Firmware

**Added**
- The border, pill and Needs You alert on the bot's face. A timer, a meeting sign, a focus ring or a lost link comes first, and full-screen animations hide the border while they play.
- **Support for a small vibration motor:** a double buzz for an alert, a longer one for an alarm, and a tick for a tap. The pin isn't touched until the app says there is a motor: GPIO 16 on the DevKitC, GPIO 44 on the Waveshare 2.16. The bot ignores its own buzzing in the motion sensor.

**Changed**
- The large numbers, such as the temperature and the focus countdown, are in a different font, because the old one's licence wasn't clear enough to share.

**Fixed**
- The countdown shown during a focus session no longer has the top of its numbers cut off.

## [0.12.2] - 2026-12-30

### App

**Added**
- **Bots ask in the chat before doing something for you.** A card says who wants to do what, with **Allow Once**, **Always Allow** and **Not Now**. On the bot it's Allow or Deny. No answer in 30 seconds means no.
- **AI and Usage, What Bots May Do:** Ask First, Always or Never for each thing bots can do, and a list of what they can't do yet. Something set to Never says so, with **Just This Once** and **Change the Setting**.
- **Pictures with ComfyUI.** Set it up under Integrations, ComfyUI, then ask a bot: "make me a wide picture of a lighthouse". ComfyUI draws it on your PC. It's saved in Pictures\DeskBudai and shown in the Companion's chat with **Open**, **Show in Folder**, **Copy** and **Another One**.
- **New documents.** A bot can write a Word or text file and save it on your Desktop or in Documents, after you allow it. It never saves over an old file.
- **Bots say plainly when they really can't do something,** such as typing inside another app.

**Changed**
- **Opening and closing apps now asks first,** including when you say it yourself. Press **Always Allow** once to go back to how it was. Turning the bot's and the PC's own things up and down, and web pages, work as before.

### Firmware

No changes to what the bot does. Only its version number, so that it matches the app.

## [0.12.1] - 2026-12-30

### App

**Fixed**
- **Dragging in Linked Screens is smooth.** The screen you pick up is the screen itself: it lifts from where it was, follows the mouse, a dashed place shows where it will go while the others slide aside, and it settles into place when you let go. Escape puts it back, and the page scrolls when you hold it near the top or bottom.
- **A Task Group's chat box opens on the Jobs tab** of the side bar.
- **Renaming a Task Group shows straight away** in the list of jobs under it, on the Companions and the app page.
- **The chat box opening and closing for joined Companions:** the group's name button stays at its edge instead of hanging in the middle, the purple line across the last face's eyes is gone, and the box no longer closes partly off the screen.
- **A joined Companion can't send a page or chat on** from a group whose main Companion keeps to itself (from the security review).

**Added**
- **Right-click a Companion to close it.** **Close <name>** switches that one off, and **Shut Down All Companions** switches them all off. They stay off until you switch them back on in the app. With only one Companion it says **Shut Down the Companion**.

**Changed**
- Companions that stand apart now animate into the chat box even with Only Project Animations on, as joined ones already did. Switching the move off yourself still works.

### Firmware

**Changed**
- Nothing on the bot but the version number.

## [0.12.0] - 2026-12-30

### App

**Added**
- **Each Windows Companion is a screen of its own in Linked Screens.** Swipe or Send To a page from one to another. A new switch makes their order follow where their windows are on the desktop, and **Keeps to Itself** leaves any screen out.
- **A model and effort for each coding job.** On a job's page in the Companion, under Changes: **This job: Model** and **Effort** (Low, Medium, High, Extra High, Max). The first choice is **Same as the Project**, and it says what that is. Your choice is kept with the job and counts from the next time Claude Code runs for it. A model that's charged on top of your plan says so.
- **Search Past Jobs:** a box at the top of the Jobs side bar. It looks through job names, what you asked and what was reported, in every group, on this PC only. What you type isn't sent to any AI or written down. Matches are marked, and tapping one opens the job. A job's steps and file changes aren't searched.
- **No Internet animations.** When the PC loses the internet, every bot and Companion shows it with one of five little films: Desert Island, The Lighthouse, Deep Dive, The Jungle or The Arcade. All your screens play the same one, a different one each time. When the internet is back, the film ends the way it should.
- **It doesn't hold the face for hours.** After 20 seconds, or a tap, the usual face is back with a small "No Internet" under it.
- **In the Companion's chat box too:** the film plays over your messages, and the top says "No Internet" instead of "Claude is ready".
- **No Internet on the Animations page:** Play, Like, Dislike and an on/off switch for each film. Choose bots, Companions, the chat box, speed, sounds and how long it stays. Quiet Hours, meetings and focus sessions show only the words.
- **Nothing is sent to find out.** DeskBudai asks Windows, every ten seconds, whether it has internet. A short blip doesn't count: it has to be gone twice in a row.
- **Banners for coding jobs on desk bots:** a bot with the new firmware shows "Needs You" or "Job Done" with the job's name. "Needs You" goes once you have dealt with it on the PC or tapped it on any bot. Go and Allow are still only on the PC. Other bots and the Companion have the same message as before, and only bots that may show private things get either.

**Changed**
- "Back Online" isn't said in words as well when the chat box has just shown it.

### Firmware

**Added**
- **The five No Internet films,** in pixel art with the bot's own smooth eyes on top, with sounds. Each has a part for going down, one that goes round, and one for coming back.
- **"No Internet" under the face** while the internet is away.
- **A Peek:** the eyes glance down at a banner. "Needs You" is amber and stays until it's tapped or answered on the PC. "Job Done" is green and goes after ten seconds.

## [0.11.0] - 2026-12-29

### App

**Added**
- **Coding jobs in Task Groups.** Each group can have one project folder, a list of jobs and Project Notes. Your own Claude Code does the jobs one after another, on your plan.
- **Jobs in the chat box:** the side bar has Chats and Jobs. Jobs shows your groups, then one group's work: Now, Up Next, Queued and Done. New Job takes what you type. In a group's own chat there's also Ask or Do a Job.
- **Needs Attention:** an amber box at the top of the side bar, and a number on its button, while a job waits for Go, Allow or Deny. Open takes you to it.
- **Each job's page:** a tracker with its steps and Stop, the plan with Go and Cancel, each change with Allow, Deny and Allow All for This Job, then what changed, how to try it, Show Changes and Undo.
- **A change is shown whole** before you allow it, however long it is, with long lines wrapped.
- **Allow is only where the change is shown.** The card on a desk bot or a Companion names the file and can deny it. To allow it, read it on the job's page in the chat box.
- **In the app:** Task Groups, Coding Jobs: the group's folder, Work on Its Own and Project Notes.
- **Add a screenshot to a job** with the + button or by pasting, to show what looks wrong. It goes to Claude with your words; you're asked first, as with any picture sent to a cloud AI. It's only held in memory until Claude has it.
- **Ask how a job is going, or stop it, by voice** or by typing to a Companion: "How's the job going?" and "Stop the job" (add the group's name if there's more than one). Go, Allow and Deny are never by voice.
- **It tells you when it needs you:** the Companion and desk bot say when a plan is ready, and when a job is done or has stopped with something for you to do.
- **Plan first:** a job reads the project and lists what it means to do. Nothing changes until you press Go.
- **Ask Me or Work on Its Own:** each change waits for Allow or Deny, or it carries on by itself. Files that something runs later, such as scripts, build files and package lists, are asked about either way. Allow All for This Job works the same.
- **Files only:** a job can't run commands, use the web, or leave its folder. Files that usually hold passwords and keys are left alone, and you can add names of your own. DeskBudai checks each step itself, as well as Claude Code, and keeps those files out of searches too.
- **With Local Only on there are no coding jobs,** because a job sends the project's files to Claude.
- **Stop, Undo and Show Changes** for each job. Undo tells you first if a file has been changed since.
- No answer to Allow or Deny in five minutes is a no.
- A log of every step, with the names of files but not what's in them.

### Firmware

- No changes. The version number goes up with the app's. The job messages on a desk bot use what it can already show.

## [0.10.4] - 2026-12-29

### App

**Changed**
- **Pictures in Chat has moved** to Windows Companion, Pages and Appearance, under Conversation Box. It was at the bottom of AI and Usage, Platform and Connection.
- **New celebration sounds:** the applause, the cheering crowd and the success chime are now DeskBudai's own, made by `tools/make-sounds.py`, in place of the recordings used before.
- **Tick boxes are in your colours** everywhere, in light and dark, instead of the browser's grey.
- **A box that can't be unticked now shows a padlock,** keeps its colour, and says why: your usual AI always answers on the main bot, or at least one AI has to answer.

**Fixed**
- **Dragging with Text Size above Normal:** the dashed drop box, and what you were holding, landed away from the mouse.
- **The app page on a phone or in a very narrow window:** the preview of the bot or Companion no longer covers the settings beside it, such as Windows Companion, Pages and Appearance. It is left out below 900 pixels.

### Firmware
- No change to the firmware beyond its version number. The bot plays the new celebration sounds, which the app sends it.

## [0.10.3] - 2026-12-29

### App

**Added**
- **Ten new chat box announcements, four of each:** a low battery, ready to merge, focus time starting and ending, due today, a new bot or Companion, a backup saved, a security check, a routine done, and back online. Each is under Announcements with Play, Like, Dislike and its own switch.
- **Downloads,** a page under Settings and Updates: what is downloading, unpacking or installing, how far it is and about how long is left, what waits its turn, and what has finished. Cancel, Remove, Try Again and Clear the List. The same bar shows beside the button that started it, and in the setup wizard.
- **Only Project Animations** in Task Groups: a switch on each group's card, and under When It Starts. While that group is on, only the animations that tell you something play: thinking and replies, Allow or Deny, timers, alarms, reminders and Intercom. Your own settings come back when it ends. Off to begin with.
- **Claude Control sets itself up.** Add It for Me puts DeskBudai into Claude Code or the Claude app, Test It checks it on the bot, and Remove takes it out again. Remove from Both undoes everything. The steps for doing it by hand are there too, for adding and for taking out.
- **One install after another:** a second one now waits for the first. It used to be refused.

**Changed**
- **One Animations page.** Chat Box, Group, Themed, Start-Up and Shutdown, and Message Animations are now one page, Windows Companion, Animations. Message Animations is no longer under Intercom.
- **One set of controls:** Play Animations, Play Their Sounds, How Lively (Calm, Normal or Lively) and Speed set everything at once.
- **Five groups:** In The Chat, Announcements, Together, Themed, and Start-Up And Shutdown. Each has its own switch, and every animation keeps Play, Like and Dislike.
- **More Options** holds the rest. Set Each Group Separately gives each group its own speed and how often again.
- **The menu:** Intercom and NFC Tags have headings of their own, NFC Tags next to Routines. Claude Control is under AI and Usage. Connectivity keeps Bots and Wi-Fi, and Allowed Devices.
- In a narrow window the page hides the Companion preview, to make room.
- The end of a focus session's stretch of work now plays one of the new ones, not Tea Break (still used for break reminders).
- **Platform and Connection:** each AI is a row that opens. Closed, it shows whether it's connected and which is your usual one. Open, it says what's free, what a paid plan covers and what's billed separately, with Make Usual, Test and its set-up. Pressing an AI no longer switches to it: Make Usual does.
- **Local AI (Ollama)** is the last of those rows, in four parts: Setup, Models, Who Answers and Documents. Its own menu entry has gone.
- **Which Bot Uses Which** is a table: a row for each bot and Companion, a box to tick for each connected AI.
- **Dragging:** the others slide out of the way and a dashed box shows where it will land. For the order of pages, buttons on a page, ready-made buttons, Linked Screens, the Morning Briefing and Task Groups. A dragged button now goes in between the others; it used to swap places.
- **What It Does** in Task Groups is a drop-down of jobs. The last choice, Something Else, takes your own words.
- **One box to add from in Task Groups.** It lists your Desk Bots and your Windows Companions: press one to add it. Each part ends with a box for a new one. New Companion makes one with the name, job and AI you give it and puts it straight into the group; New Desk Bot opens the set-up with its USB cable.
- **Back and forward buttons on your mouse** move through the pages you've had open in the app. Alt with the left and right arrows does the same.
- **The internet coming back** is noticed by itself and plays a Back Online animation. Windows is asked every 10 seconds whether it has a connection; nothing is sent or contacted.

**Fixed**
- **A bot that's switched off or out of reach** now shows as disconnected within about 25 seconds. It used to depend on Windows giving up on the connection.
- **The Bot Offline animation** plays about 15 seconds after that in the open chat box, for every bot. It used to wait ten minutes, and never played for the main bot. The ten-minute warning is still there, with its own switch.
- **Smoother chat box and side bar.** The whole box was drawn again, twice, for each step of the side bar. Now only what moves is drawn.
- **No second pair of eyes** left behind the real ones while a shared chat box closes.
- **AIs It Uses** on a Companion's card shows the AI's name, or the marks and how many when there are several, so it fits.
- **From the security review:** Remove from the Claude app now deletes the copy kept from the last change to its settings file, and What Remove Does says where the first copy stays. If Add It Again can’t add DeskBudai to Claude Code, it says that the old entry has already gone. Cancel on the Downloads page can no longer catch an install just as it starts unpacking, and pressing a voice twice can’t download it twice.

### Firmware
- No changes (the version number only).

## [0.10.2] - 2026-12-29

### App

**New**
- **Intercom: choose who an announcement goes to.** Send To lets you tick The Whole House, All My Bots, a location, a group, or bots and Companions one by one. It says who will get it and who will miss it, sends it to each only once, and remembers your last choice.
- **Groups:** name a set of places, bots and Companions, such as Downstairs, then pick it under Send To or say "Announce to Downstairs".
- **Companions have a location,** and more than one bot can share a room. Where two share a room, each needs a nickname of its own, and lists show it.
- **Pages and Buttons: Full Mode or Keyboard Mode.** Choose which you're setting up. Keyboard Mode greys the buttons that need your PC and says why, shows the page as the bot will, and lists only the ready-made buttons that work.
- **Show Page In:** each of your own pages can be for both modes, Full Mode Only or Keyboard Mode Only.
- **Group Animations: joined Companions play together.** They're under Windows Companion, Group Animations.
  - **Idle Together,** eight little games: Catching Yawns, Bubble Keep-Up, Pass It On, Mexican Wave, Staring Contest, Hide And Seek, Nodding Off and Big Sneeze.
    They work with two to eight Companions, and in the chat box they share.
  - **Joining And Moving,** eleven: Warm Welcome, See You Soon, Pass It Along, Copycat, Upsy Daisy, Budge Up, Piggyback, Round The Other Side, All Aboard, Just Teasing and Mind The Drop. Shake a whole group and everyone goes dizzy.
  - **The chat box they share:** everyone's eyes follow your words while you type, and All Eyes On It, You're On and Round Of Applause play when something happens. Heave Ho, Hop Down, Big Breath and Lights Out clear the words for New Chat and Clear.
  - **The side bar,** nine: four ways to open and five to close.
  - **Your choices:** speed, how often, how to pick, Like and Dislike, and a Play button for each. Dislike means it never plays by itself. A click or typing skips one, and they stay still over full-screen apps or when Windows has animations turned off.
- **Themed and Update Animations: 43 big ones, for an app update and now and then just for fun.** They have a page of their own under Windows Companion, Themed Animations.
  - **Update Classics,** eleven: Level Up, Evolution (one giant egg), Power Up (all of them flash and build power at once), Boss Battle, Space Launch, Mad Lab, Vault Heist, Potion Brew, Big Gig, Giant Robot and Storm Voyage.
  - **Wild West:** Wild West, Sunset Showdown and Guard The Town. **Samurai:** Samurai and Samurai Two. **Machines:** Space Mech, Alert Titan and Living Armour. **Games:** The Quest, Soldiers, The Crystals, Crystals, Wandering, Coast Road and Block Jump. All the characters are DeskBudai's own.
  - **The Hive Ship:** The Tracker, Do Not Touch The Egg and Out Of The Airlock. **Machine From Tomorrow:** Arrival and Machine Vision. **The Long Road:** The Cursed Ring, Hold The Bridge, Light The Beacons and The Walking Company. **The Winter Crown:** The Throne Of Plugs, Baby Dragon, The Ice Wall and The Clockwork Map. **Longship:** Dragon Prow, The Forge, The Feast Hall, Shield Wall and All Row.
  - **For one Companion or any number up to eight.** Each animation picks the right version, and everyone gets a turn. The eleven classics bring in guests if you have only one Companion out, apart from the first three.
  - **During an update** one bar runs along the bottom of them all. They move into a row or two for it, carry on where they were after the app restarts, then go back to where you had them. **Just for fun** there's no bar, percentage or version number.
  - **In the shared chat box** they play on the shelf at the top, and your messages stay where they are. Typing, a click or a new answer ends one.
  - **Size In The Chat Box:** the 18 from The Hive Ship to Longship can also fill the box, over your messages. Choose Small, Big When Idle or Big, and how long you have to have left the box alone (1, 5 or 15 minutes). Moving the mouse over it, typing or anything new to read ends a big one at once, and an update that is still going carries on small. A single Companion's own chat box can have the big ones too, just for fun.
  - **How Many Take Part:** Whoever Is There, Whatever Suits It Best or a number you choose, and each animation can have its own. If it needs more, guests come out of the tray and go back afterwards. If it needs fewer, the others shrink, step aside and watch.
  - **Calling Guests In:** ten ways one of yours calls the guests, and how they go home: The Whistle, The Telephone, The Megaphone, The Searchlight, The Dinner Bell, The Fishing Rod, The Paper Plane, The Airstrike (only the confetti goes off), The Parachute Drop, with the wind or a helicopter to take them home, and The Elevator. They have a list of their own with Play, Like and Dislike. With the list off, guests come out of the system tray by themselves. With Move Windows Into Place off, they just appear.
  - **One set of choices for all of them:** on or off for updates, for fun, in the chat box and for each section, how often, speed, sound, how to pick, Like and Dislike, and a Play button for each. Sound just for fun is off to begin with, and Quiet Hours still count.
  - **Move Windows Into Place:** switch it off and yours stay where they are. Nothing moves over a full-screen app, in a meeting or in a focus session. Click any of them to send them all home.
- **Chat Box Animations: 85 new ones, played by whoever is in the open chat box.** They're under Windows Companion, Chat Box Animations, and work with one Companion or any number up to eight sharing a box.
  - **In the chat:** clearing it (High Noon, One Clean Cut, Block Jump, High Tide, Coast Road, Vault Heist), after a reply (Treasure Room, Your Turn, The Big Gig), while it thinks (Suit Up, Night Watch, Mad Lab, Deep Dive), starting a new chat (Lift-Off, Fresh Page, Magic Beans, Tablecloth Trick) and opening an old one (Titan Lift, Rewind, The Big Dig, Attic Box).
  - **Announcements:** four for each of 16 occasions, picked at random: calls to the house, urgent messages, events, timers and alarms, reminders, bad weather, birthdays, Allow or Deny, the Morning Briefing, breaks, a bot going offline, a long job done, an AI limit nearly used up, someone at the door, a failed build and Quiet Hours.
  - **News now shows in the open chat box,** as an animation or a plain card. A task that's due can be ticked off there with Done.
  - **New to hear about:** an AI limit at 90%, a build that failed, and a bot that's back.
  - **The words come first.** An urgent message and an Allow or Deny question stay until you answer. Nothing answers for you, and nothing on screen points at Allow or Deny. A long question is asked the usual way, so you can read all of it.
  - **Your choices, the same for any number of Companions:** each occasion opens to its own animations, with a switch, a Play button, Like and Dislike. Speed, how often for the chat and for announcements, how to pick and sounds are one setting for all. Play is only a preview and answers nothing.
  - A click or typing skips one. They stay still over full-screen apps and when Windows has animations turned off, and Quiet Hours count for the sounds.
- **Message Animations: sending and receiving are something to see.** They're at the bottom of Connectivity, Intercom.
  - **Messages:** Stamp And Send, Pigeon Post. **Voice notes:** Bubble Mail, Message In A Bottle. **Urgent:** Big Red Button. **Announcements:** Town Crier, Megaphone, On Air.
  - **Joined Companions do it together:** Pass The Letter, Air Drop, Sing-Along while a voice note plays, All Hands, Louder Each Time and Big Banner. They fit however many are joined, in one row or two.
  - **Chat Box Post:** with the chat box open, the eyes bat your message out of the box and the next one in. In a box that several share, it's passed along all of them.
  - The same animation plays on your screen and on theirs, unless they've turned that one off. Each has its own sound. An urgent message is never slowed down, and its words are up in a quarter of a second.
  - **Your choices:** on or off for bots, for Companions and for each kind, speed, how often, how to pick, Like and Dislike, and a Play button for each. A tap skips to the words.
- **Pictures in the chat box.** Paste a picture with Ctrl+V, or press the new + button to choose up to four from your PC, and ask about them. The + is in the chat box and in the text bar under a group.
  - They wait above the box with an X on each, and a line says where they'd go: to Claude, say, or to this PC only.
  - **Nothing goes to a cloud AI until you say so.** It asks the first time for each AI, every time or never: your choice. With Local Only on, they never leave your PC.
  - **Local AI looks at them too,** with a model that can. If yours only reads words, it offers one that sees them, or your cloud AI, and sends nothing by itself.
  - **Ask All** shows them to every AI that can see, and says who was left out.
  - They show in the chat, and you can go on asking about them. New Chat and Clear let go of them. They're kept in Chat History only if you switch that on.
  - They're made smaller, and location and camera details are taken off. An answer about a picture can't control your PC, whatever is written in the picture, and that lasts until you press New Chat, even after Clear. Codex is held back just as long, and needs an up-to-date `codex` for it. Your own spoken commands and buttons still work.
  - The settings are under AI and Usage, Platform and Connection, Pictures in Chat.
- **Task Groups: put Companions and bots together for a job, and call them up by name.** They have a page of their own after Linked Screens.
  - **Each group has a name and a job.** Everyone in it has a part, such as "looks for mistakes", and can use a different AI there. Any number can join in, and one can belong to several groups. The job and the part go to the AI with your questions, only while the group is on. Your calendar, reminders and weather never do.
  - **Start it your way:** say "Start Coding" or "End Coding", press Start, use a button on any page, an NFC tag or a set time, or let it end by itself when nobody has used it for a while.
  - **Call Them In:** the one that leads can blow a whistle, telephone them or use a megaphone, and the others set off when they hear it. Choose one, Surprise Me or None, which is how it begins.
  - **When it starts,** its Companions join in a row, two high, or stay apart, and the others make room. It can open the chat box, run a routine and start a focus session. A routine that shuts down or restarts your PC still asks first.
  - **When it ends,** places, AIs and who was joined go back to how they were, even if the PC or the app was restarted in between.
  - **The first in the list leads.** It answers first, and only its AI may control this PC. If it isn't here, the next one leads, and you're told.
  - **On the Companion:** right-click for Save as Task Group and Start a Task Group. In the chat box, press the group's name to change group or end it. Each group keeps its own chat and carries it on next time.
  - Starting a group takes over anyone who is in another one that's on. The page tells you before you press Start.
- **Level Up, Evolution and Power Up as normal animations** for a Companion on its own, with nothing about an update in them. They're in the list of idle animations, each with its own switch.

**Changed**
- **One Companion on its own can show an app update with a themed animation too,** if Update Animation is set to Random. If you've chosen Level Up, Evolution or Power Up there, it keeps to that one.
- **Gather Round** opens smoothly when the group is an uneven shape, and follows the Group Animations speed.
- **The chat box has the same Send To.** Announce takes the place of Everyone, and shows what you announced lately.
- **Hide, show and delete pages on the page pictures.** Press the eye to hide a page, the bin to delete one of your own, and the pencil to rename it. Hidden pages have a row of their own. The All Pages list is gone.
- "Announce" on its own by voice still goes to the whole house, whatever is ticked under Send To.
- **"Announce to" a place DeskBudai doesn't know goes nowhere,** and it tells you. Before, a misheard room could turn into an announcement to the whole house.
- If two bots share a room, a command such as "volume to 30 in the kitchen" is for the one you asked, or the first that's connected. Use a bot's name to choose the other.

### Firmware
- **A Task Groups page on the bot.** Tap a group to start it, see who's in it and who leads, and tap End Group. Swipe up for more groups. Answers say which group they're for. The page appears once you have a group, and needs the bot's update.
- **Level Up, Evolution and Power Up as normal animations** on the bot too, now and then, without the update's bar, numbers or sound. They give way to a touch, a question, a timer, a meeting or a message. Switch each on or off with the other idle animations. This needs the bot's update.
- **Keyboard Mode has its own page order and start page,** so Full Mode Only pages stay out of it and Keyboard Mode Only pages appear. This needs the bot's update. Until then the bot keeps showing the same pages in both modes, without the Keyboard Mode Only ones.
- **Message Animations on the bot,** the eight for one screen, with their sounds. This needs the bot's update. Until then its cards just appear, as before.

## [0.10.1] - 2026-12-28

### App

**Changed**
- **Home:** AI Usage is now top right, PC Resources bottom left and The Bot bottom right.
- **Quiet Hours has moved** from Sound to Organiser.
- **New names:** Little Sounds is now Notification Sounds, Daily Briefing is now Morning Briefing, and Your Day in Integrations is now Everyday. Search still finds the old sound and briefing names.
- **Say "morning briefing" or "daily briefing"** to hear it. No AI is used.
- **Usage and Home show your Fable limit** beside the 5-hour and weekly ones, if your Claude plan has one, and say when it's used up.
- **Forget Wi-Fi on the Bot** lets you choose one bot or all of them. It names them before you agree, and says which can't be told because they aren't connected.
- **Intercom on your other Companions.** Choose All My Bots under Show Messages On, or say "Announce to all my bots" or "Announce to Sprout". Otherwise messages stay on the main Companion.
- **Naming a Companion in a group** makes it the one your next message goes to.
- **Compare** lists everything new: Local AI, Your Faces, Usage for every AI, Morning Briefing, Quiet Hours, Backup and Restore, Search Settings and more.
- The "New" labels are gone.

**Fixed**
- **Swiping a joined Companion's face turns its page** instead of moving the box. To move the group, drag the border, drag slowly, or hold for a moment first.
- **"!" and "?" show on the Companion you asked,** by voice, by holding its face or by typing, and the question goes to that one. Companions with similar names, or one named the same as the wake word, no longer answer for each other.
- **Only one Companion listens at a time.** One waiting for a follow-up stops when you talk to another.
- **Your Claude plan** is no longer shown as Pro when your limits show otherwise. The page says what Claude Code reports, and lets you pick the right plan. An old plan no longer stays after you sign out.
- **Every page has its own heading.** AI and Usage no longer says "Local AI (Ollama)" on each one. Integrations, Windows Companion, NFC Tags, Calendar and Settings and Updates had the same fault.
- The Bots drop-down opens again after you've been to Linked Screens or Intercom.
- The line under the Intercom switch says what happens when it's off, instead of looking as if it is off.
- If a Companion closes by itself, the log now says why. A cancelled Windows shutdown no longer closes them.

**Safety**
- **A cloud AI now needs your Allow** for the same risky things as the local AI, such as closing apps or switching devices. No answer means no.
- **A long document change can be read in full** before you allow it. One too long for the bot or Companion can only be allowed in the app, and you get more time.
- **Opening a backup lists the commands, programs, routines and NFC tags in it** that can start something, with those you don't have now first. A backup that was changed to hide one isn't opened.
- **Always Ask Me Before the Cloud** says when your earlier conversation goes too.
- If a calendar link leads somewhere else, each address is checked first.
- The switches used for testing do nothing in normal builds.

### Firmware
- **The bot starts again.** 0.10.0 ran out of working memory as it drew its first face, so the screen stayed black. The drawing buffer has moved, which leaves about 11 KB free where there was next to nothing, and a new check (`tools/stack-check.py`) catches this before a build is installed.
- **The Allow card** names the AI that's asking and shows how far through a long change you are. It has no Allow button for a change it can't show whole.

## [0.10.0] - 2026-12-28

### App
- Tidied behind the scenes. Internet services (Spotify, weather, calendars, GitHub, updates and the rest) now keep one secure connection open instead of starting a new one each time. Unused and repeated code is gone, and the largest file is split. Nothing looks or works differently.
- **Local AI (Ollama),** new under AI and Usage, and optional: an AI that runs on your own PC. It's free, works without internet and nothing you ask it leaves the PC. It's off until you switch it on.
  - **Install Ollama** from the page (about 4 GB, checked before it's run), choose where models go, then pick a model or type any name from ollama.com. Each can be tested or removed, and models you already have are found.
  - **A model for each job:** Everyday Requests, Harder Thinking and Documents. It can join Ask All and Compare Notes, and you can ask it by name ("ask the local AI…").
  - **Who Answers:** Local First (the cloud only for live facts, hard questions, or if the local model is slow or off), Always Ask Me Before the Cloud, or Local Only. A small label under each reply in the Companion says which one answered.
  - **It asks before anything risky.** Closing apps, saving over a file, pressing your buttons and Home Assistant need Allow, on the bot or the Companion. No answer in 30 seconds means Deny.
  - **Documents:** say "open my holiday plan and add a budget line". Only in folders you choose, and nothing in them goes to the cloud. You see the changes first, then Allow and Save, Save as a Copy or Deny. Text and Markdown can be changed; a Word file is always saved as a new copy. The old version is kept.
- **Step-by-step setup for Claude, ChatGPT, Gemini and Grok** (AI and Usage, Platform and Connection), with Copy buttons for anything to type.
  - **Test Connection** says which service and model answered and how fast, or what went wrong in plain words. It tries once more if the service is busy.
  - **A key that looks like another company's is caught** before it's saved or sent: Move It, Save It Here Anyway or Cancel.
- **Usage: every AI has its own row.** Claude and ChatGPT show their limits. Gemini and Grok show how much you asked in the last hour and 7 days, which is an estimate. Only the times are kept. You can set Gemini a daily limit of your own and it gets a bar.
- **ChatGPT's usage shows again.** It said "--" because Codex had stopped sending the figures. A free plan's monthly limit shows too, and checking uses none of your plan.
- **Your Faces** (Bots, Look, and the Windows Companion's look pages): draw a pixel face of your own, at 16, 32 or 48 pixels a side, or make one from your own pictures, which never leave the page.
  - **Seven moods:** Idle, Blink, Listening, Thinking, Talking, Happy and Sleeping, each with up to 8 frames and its own speed. Only Idle is needed.
  - Pencil, Fill, Mirror, Undo and up to 16 colours. Try It on the Bot before you save, or Play All Moods.
  - Each bot and Companion can have its own. The preview, the Overview and Copy to All use it too. Export one to keep or share, and import it again. You can keep 24, and they go in a backup.
  - The built-in eyes stay as they are, and a face you've saved isn't used until you pick it.
- **Quiet Hours** (Sound, Quiet Hours). One timetable, with other times for the weekend if you like, or press For 1 Hour or Until Morning. Say "quiet for an hour" or "quiet until morning" and it does the same.
  - **You choose what goes quiet:** Intercom, alerts and reminders, small sounds, celebrations, the briefing and automatic bot updates. Alerts still show, without a sound.
  - **Alarms and timers, answers when you ask, and urgent messages still get through,** turned down to the volume you set (20% to start with). Any bot or Companion can be left out.
  - This replaces the hours that updates kept to under Bots, Health.
- **Daily Briefing** (Organiser, Daily Briefing), in place of the morning summary. Each bot and Companion has its own: tick what it tells you and drag it into order. There's a greeting, weather, rain or snow, calendar, special days, reminders, deadlines, alarms, waiting messages and a line of your own.
  - It comes when you first sit down in the morning, at a time you set, or when you ask. It can be said out loud, and the page shows what you'd get, with Hear It to listen. Nothing in it goes to the AI.
- **Backup and Restore** (Settings and Updates). Tick what goes in, choose a password and press Back Up Now. The file is locked with the password, which isn't kept anywhere: without it the backup can't be opened.
  - Your own sounds go in with your settings. Chat history is off until you tick it.
  - **Restore** shows what's in the file first, and you tick what to put back. A copy of what you have now is saved before anything changes.
  - **Every week,** if you switch it on: Sunday evening, or the next time the PC is on. The last four are kept.
  - A backup is of one person's profile. Only restore one you made yourself.
- **Search Settings,** at the top of the side menu. Type a word or two and it lists the pages and settings that match, with where each one is. Enter opens the first.
- **Little Sounds, rebuilt** (Sound, Little Sounds). Pick a bot, a Companion or All Devices, then choose what plays for each thing that happens: Listening, Follow-up, Sent, Something Went Wrong, Hello, Timers and Alarms, Reminders and Notices, Knock on the Screen, Celebrations and Goodbye.
  - **Built in:** Usual, Beep, Chime, Soft Bell, Marimba, Bubble and No Sound. Press the arrow beside one to hear it. Celebrations also has Applause, Success Chime and Crowd Cheer.
  - **Your Sounds:** Add a Sound File (WAV, MP3, M4A, OGG or FLAC), keep the part you want, name it, even out its loudness and hear it here or on the device before saving. Or **Make From Words**, said on your PC in any voice you have. Rename or delete them at any time.
  - Sounds can be up to 2.5 seconds, or 6 for Timers and Alarms. You can keep 40.
  - The listening and follow-up sounds you had are brought over. They no longer change by themselves when you change the voice.
  - Nothing changes until you choose: Sent starts as No Sound, and Goodbye plays when the PC goes to sleep only once you've picked a sound for it. Intercom's own sounds stay as they are.
- **A new side menu.** Home, Overview, Bots, Windows Companion, Linked Screens, Connectivity, Sound, AI and Usage, Pages and Buttons, Integrations, Routines, Organiser, Settings and Updates. Appearance is now part of Bots. Calendar, Notes and Focus are together under Organiser. NFC Tags, Claude Control and Intercom are under Connectivity.
- **Overview:** every bot and Companion in one list. Pick one to see or change its name, group, location, AI, model, wake word and voice, and to find or restart it. A group is any name you like, such as Downstairs.
- **Home is four equal boxes:** Quick Settings, The Bot (choose which one), AI Usage and PC Resources. The other quick settings that were there are on their own tabs.
- **Bots, Look:** each bot's name, eye colour and eye style in one place, with Copy to All.
- **Sound Desk: choose a device first,** or All Devices to change everything at once. A setting that differs between them says Mixed until you move it. Every setting has a line saying what it does, and Test plays on the bot or Companion you picked.
- **Sensitivity,** new: how far away each bot and Companion hears you.
- **Names and Voices,** new: a wake word, how it sounds and a voice of its own for each bot and Companion. Leave them empty to use the usual ones.
- **Speaking Pace** has finer steps and goes further on the fast side.
- **Listening · Stop,** low in the side menu, stops every bot and Companion listening for its wake word, and starts the same ones again. It's remembered after a restart.
- **Allowed Devices,** under Connectivity: what may connect, what was turned away and when, and whether anything from outside your home network tried.
- **A warning when an unknown device tries to connect,** in the app, on your bots and on the Companion. It's blocked either way, and nothing is shared with it.
- **Disconnect Everything** drops every bot and every other PC on Intercom at once, and keeps them out until you let them back in. Companions on this PC keep working.
- **The Organiser's first page** has today, tomorrow or the next seven days, with your notes, focus timer, break reminders and calendar underneath.
- **The preview on the right only shows where you're changing a look:** Bots (Look, Screen and Sleep, Idle Screens, Idle Animations, Celebrations, Motion and Touch) and the Windows Companion's own look pages.
- Parakeet: an optional, much faster way of writing down your questions. Sound, Voice Commands, Understanding Your Questions: press Download (about 500 MB). Whisper takes over if it can't, you can switch back, and the wake word stays on Whisper. Model by NVIDIA (CC BY 4.0), run with sherpa-onnx (Apache 2.0).
- Questions: whisper now skips the silence before it writes down what you said (needs a 1 MB model, which Speech in the setup wizard downloads: run it once).
- **Intercom, a new page under Connectivity** (Advanced), for talking to the people at home. It's off until you switch it on. Nothing leaves your home network, goes to the AI or is written to the log.
- **Announce to the house:** type it or hold **Hold to Speak**, and it's shown and said on every bot that lets you.
- **Pair with someone** on this PC or on another PC at home. Both of you see the same number and both say OK, on the bot or in the app.
- **You choose what each person may send you:** Announcements, Messages, Voice Notes and Urgent Messages, in a drop-down with ticks. Messages and Voice Notes are ticked to start with. Unpair is in the same place.
- **Ask by voice:** "Message Sam, dinner's ready", "Send Sam a voice note", "Announce that we're leaving", "Announce to the kitchen, tea's ready" (only there), "Send Sam an urgent message, come downstairs", "Play my messages".
- **Urgent messages always get through.** They come up over a recording, a reply or any other card but Allow or Deny. A recording or reply left alone closes after a minute.
- **An announcement waits for an answer to finish** before it's said.
- **In the Companion's chat box** there's an **Intercom** button: pick someone, type or hold the microphone, or press **Send Urgent**. It's kept apart from your AI chat and its history.
- **If they aren't there** it waits up to 24 hours, and you can take it back. Messages wait during a meeting or focus time, and so do announcements: they're kept as a message, and the sender is told.
- **Your own settings:** Show Messages On, Urgent Messages and Alarms Break Through (one switch for both, in a meeting), Reach Me While Someone Else Is Signed In, and Keep Voice Notes.
- **Everyday requests stay on your PC,** with no AI and no tokens: notes and stickies ("Take a note…"), lists ("Add milk to my shopping list", "What's on it", "Tick off the milk"), alarms ("Wake me at 7"), more ways to ask for a reminder, "What's on tomorrow", the time and date, sums, unit conversions, days until a date, and a coin or dice. "Undo that" takes back the last note or list change.
- **An idle DeskBudai no longer uses your plan.** "Keep it live" under Usage is now off unless you switch it on. The usage figures still update whenever you ask something.
- **Start with Windows works again.** After a restart of the PC, DeskBudai could stop straight away ("The handle is invalid") and had to be opened by hand.
- **Pick a Companion in the group's chat box and you see it.** Its card and its row in the side bar light up, and its own chat shows. Press its card again, or **Everyone's Chat**, to go back.
- **The message box names the Companion you're writing to,** with its AI.
- **The chat box stays shut until you open it.** Joining Companions, a voice command that fails and spoken answers no longer open it. What a group says aloud shows in a speech bubble beside the one that answers.
- **The chat box opens at the same size** however the Companions are joined, in a line or stacked.
- **Smooth eyes on every card,** kept inside their own borders with nothing cut off.
- **"!" and "?" show on the Companion you're talking to,** not on the main one.
- **The Main Companion is always first,** beside the side bar.
- **The Usage page works again.** It said "wzEsc is not defined" where the usage bars should be.
- **Try It asks the AI you've chosen.** On Model and Effort it always asked your usual AI, so ChatGPT's test was answered by Claude. The answer now says who gave it.
- **Each AI knows who it is.** Gemini and Grok could say they were Claude. Every AI is now told its own name, maker and model, and in a shared chat another AI's answers are marked as that AI's.
- **Gemini, Grok and API keys fail less often.** If the service can't be reached or is too busy, DeskBudai tries once more. If that fails too, it says so in plain words, and the cause goes in the log.
- **A model is chosen when you save a key,** the newest everyday one, so that AI can be used straight away. Pressing one whose key is saved but has no model does the same. You can still change it under Model and Effort.
- **No restart after installing Claude Code or Codex.** Check Again now finds a program installed while DeskBudai is running.
- **Notes: a page each for Lists, Notes and Stickies,** with only that kind on it. Press Notes itself for everything.
- **Integrations: press the tab itself for everything.** The Everything sub-tab has gone.
- **Compare (Basic and Advanced) closes** with a cross at the top or a click outside. It also fits the window when the app's text is made larger; the Close button could be out of sight before.
- **The Live Tap Test notes in the log how the bot is listening for taps,** to help if any are missed.
- **Tidier memory use.** Now Playing asked Windows for a new list of media players every few seconds, which is the likely cause of memory creeping up. It now keeps one. The Companion no longer reads whole Windows fonts into memory for unusual letters.
- **Joined Companions' shared chat window now does what the single one does:**
  - **Carry On With an AI** is for the Companion you've picked. The others in the group go on with their own AI.
  - **Carry On This Chat** gives the AI what every Companion said. Before, only the first one's answer went back when you had asked Everyone.
  - **Chat History lists everyone's chats,** the group's and each Companion's own, with whose each is. Open or carry on any of them.
  - **Hold a Companion's card still to talk to it.** Dragging it still pulls that one out.
  - **"Hide until I say…" hides the whole group,** and brings it all back.
  - A chat sent from a bot shows straight away, even if you were looking at one Companion's own chat.
  - Pages, alerts and messages for your PC come up in the shared window while the Main Companion is closed. Before, they could go to a Companion hidden behind it.
- **Features that got in each other's way now work together:**
  - **"Everyone, take a note…" is done once,** and no AI is asked. Before, the other Companions in a group sent your words to their AIs.
  - **"Everyone, …" asks each AI once.** Two Companions with the same AI share one answer, with both names on it.
  - **Notes, lists, reminders and alarms always stay on your PC,** even with Voice Commands off.
  - **Switching off Ask All AIs only stops Ask All.** "Ask Gemini, …" and bots with several AIs ticked go on working.
  - **"Turn off the alarm" switches a repeating alarm off** instead of deleting it. It stays in the Calendar for you to switch back on.
  - **"Asking Claude" only shows when an AI is asked,** not when your PC answers by itself.
  - **Notes, lists, reminders and calendar answers stay on your PC** when you carry on an old chat. They're left out of what the AI is given.
  - **Two bots can't both answer** when one of them is slow to check the wake word.
  - **What you type to a person in Intercom never goes to the AI, or the other way round.** The AI and each person have a draft of their own.
  - **With several Companions, each has its own Intercom conversation,** voice note and sound. Opening or closing one leaves the others alone.
  - A page or chat sent to your PC shows even while Intercom is open there.
  - "Alert me…" and "Message me…" aren't taken as messages to a person. "Undo that" after a message no longer undoes the note before it. "Turn off the alarm" reaches Home Assistant again when you have no alarm set.
  - A voice note you answer before playing it stays new until you've played it.
  - Links and directions in the app go to the right place: Open the Calendar, What's New, Set It Up on AI and Usage, the guide and the button library. Spotify's messages show beside Spotify again.
  - Basic mode's "Advanced Features Still On" also counts Several Companions and Choose Who Answers.
- **The top bar stays on one row** in a narrower window. "Saved" shows just under it when there isn't room.
- **Joined Companions and the chat box:**
  - **One smooth move when a joined group's chat box opens and closes.** The others slide in behind the main one, the box grows from its eyes, and they open their eyes in their places.
  - **Join on any side, at most two high.** Both edges light up and a dashed outline shows where it will land. The bottom row is always flat: if one leaves from underneath, the one on top drops down.
  - **Drag any face and the whole group moves.** A quick flick sideways still turns that one's page.
  - **An Unclip Button** shows when you point at a join. Press it and they spring apart. Leave the Group on the right-click menu is still there.
  - **One text bar for the group.** Click a face and it drops along the whole bottom; the outlined one gets your message. Click another to change, Enter to ask, Esc to put it away. A second click opens the chat box.
  - **One shelf of eyes along the top of the chat box** instead of cards. The one you picked is bigger, with a line under it.
  - **Drag eyes along the shelf to change the order.** It's remembered. The main one stays first, with a padlock. Drag one off the shelf to take it out of the group.
- **Resize the chat box from any edge or corner.** The size is remembered. Double-click an edge for the usual size.
- **Drag over words to highlight them,** then press Copy or Ctrl+C.
- **Stop:** the microphone turns into Stop while a Companion thinks or answers. Esc does the same, and so does Stop on its face. Then choose Edit My Question, Ask Again or Ask Another. If an answer fails, you get the reason in plain words and the same choices.
- **Say or type "Stop"**, or "Sprout, stop". It stops without a reply. "Stop the music" still means the music.
- **Hear It and Copy on every reply,** with Stop Reading while it reads. The speaker button at the top reads every answer out, or stops doing so.
- **The Main Companion leads Ask All and Compare Notes,** whichever one you picked. It answers first and writes the answer they agree on. The others' answers fold away under it.
- **Eye Colour and Eye Tilt on each Companion:** fourteen colours or your own (very dark ones are made lighter so that they show), and Tilted or Upright.
- **The usage bars have left the chat box.** They're on the AI and Usage tab.
- **A joined Companion shows that it's thinking straight away** when you type its question. Before, that only came once the answer was finished.
- **From the security review:** a paired PC can't make your bots chime over and over. Always Ask Me Before the Cloud now asks for questions to a group of Companions too. A damaged backup can't stop DeskBudai starting. A bot that's part-way through joining when you press Disconnect Everything is put out as well.
- **From the second security review:** a bot that mayn't show private things can't press Disconnect Everything. A pairing request that's repeated chimes once, not every time. A calendar that's far too big is given up on as it arrives. A sound's name in a backup can't point outside your sounds folder. The stand-in addresses the tests use can't be made to point at another computer.

### Firmware
- Tidied: unused code removed, and the timer and message steps it shares with the Companion are written once.
- **Shows a face of your own** in place of the eyes, with its moods. A bot needs this version first; an older one keeps its built-in eyes.
- **Allow or Deny for the local AI:** a card saying what it wants to do, with a red Deny and a green Allow. It shows while the bot is thinking, because the answer waits for it.
- **Quiet Hours on the bot:** its own small sounds, knocks and, if you say so, alarms stay silent; the rest is turned down, and the screen can dim. It keeps time by itself, so it stays quiet with the PC asleep and wakes at the right time.
- **Tap to Stop:** tap the bot while it's thinking and it stops. A line at the bottom of the screen says so. Holding the screen does nothing then, so that you don't stop it by mistake.
- **Its own sound for each thing,** from Little Sounds in the app, with three new ones made on the bot: Soft Bell, Marimba and Bubble. Timers and alarms play theirs three times.
- **Your own sounds on the bot.** They're sent when they're needed, and again after a restart. One that hasn't arrived yet plays the usual sound.
- **Hello comes once it's connected to the PC,** or after 15 seconds without it, so that it can be the sound you chose.
- A bot with older firmware goes on as before: only Listening and Follow-up can be chosen for it.
- **Microphone sensitivity,** set for each bot under Sound. The middle is as it was before.
- **Choose the bot's microphone:** both (as before), the left or the right.
- **The unknown device warning** comes up on the bot, with Disconnect Everything and OK, I'll Check. Long buttons on a card now go one above the other.
- **Intercom on the bot:** announcements, messages, voice notes and urgent messages, each with its own buttons. An urgent one is louder, comes up over other cards and flashes until it's answered.
- **Reply from the bot:** tap OK, On My Way or Busy, say it, or record a voice note of up to 30 seconds. Holding the screen on a message records one too.
- **A line under the eyes** says how many messages are waiting. Tap it to read them.
- The bot needs updating for any of this. An older one goes on as before without it.
- **Taps on the bot's body should be felt again.** If the motion sensor was slow to answer, the bot fell back to a slower way of listening that could never count a tap, however firm. It now gives the sensor more time, tries again if it has to, and the slower way works too.
- **An urgent message sounds even with the small sounds switched off,** as it does on the Companion.
- **The bot goes back to its idle screen after you answer an Intercom card.** It could stay where it was until the next one.
- **A voice note being recorded isn't mixed up with a question** asked through the Companion at the same moment.
- **PC Stats no longer freezes** after a page is swiped to another screen.

## [0.9.32] - 2026-12-26

### App
- **Linked Screens, a new sub-tab under Bots** (Advanced). Move what's on one screen to another: between your bots, and to the Companion on your PC. It's off until you switch it on.
- **Which screens sit side by side:** drag them into the same order as on your desk, or use the arrow keys. The rest are in other rooms.
- **Three ways to move a page,** each with its own switch: Swipe It Across, Choose Where to Send, and Ask by Voice ("Move this to the kitchen", "Bring it here", "Send it back").
- **What comes with it,** each with its own switch: Music Controls, Running Timers, Your Chat, and the Open Note or List.
- **Send To in the Companion's chat box** sends the chat to a bot. A page sent to the PC opens in the chat box, with **Keep It Here** and **Send Back**.
- A bot isn't sent anything it isn't allowed to show. The face, Bot Stats and Settings stay on their own bot.
- **Several Companions on your desktop** (Advanced). **Companions**, a new sub-tab under Windows Companion, has a card for each: its name, the AIs it uses, its eye colour and whether it's on the desktop. Press **Add a Companion** for another, as many as you like. With only one, everything is as it was.
- **A Main Companion,** marked with a star. It answers when you use no name, and gets your alerts, reminders and stickies.
- **Call one by name:** "Sprout, what's the weather?". Names can't be the same, or "Everyone", or an AI's.
- **Snap them together.** Drag one beside, above or below another and the nearest side lights up. Let go and they join as one shape, and move together when you drag the main one. Pull another firmly to take it out, or right-click for **Leave the Group**.
- **One chat box for the group.** Each answer carries its Companion's face, name and AI. Press a face to talk to that one, or say or type "Everyone, …" and each answers in turn. A group has its own chat history, and each Companion keeps its own.
- **Change Settings For,** a drop-down on the other Windows Companion sub-tabs once you have two or more. Set one, or **Copy These to All**.
- **Idle Screens, a new sub-tab under Bots** (Advanced, with more than one bot). Each bot goes back to its idle screen when nobody has touched it for a while: the face, one of its pages, or each page in turn. Keep them **All the Same**, or give **Each Its Own**. It starts as the face, after a minute.
- **Pages and buttons for one bot alone:** press Give It Its Own Pages, or choose the bot beside **Pages For** under Pages and Buttons. They start as a copy of the ones all bots share, and are kept if you switch them off.
- An idle screen stays with its page when you move or rename that page. If the page goes, it's the face again.
- **Ask All AIs** (a new sub-tab under AI and Usage, in Basic too). Say "Ask all, …", or press **Ask All** in the Companion, and every AI you have connected answers the same question. They're found by themselves once they're signed in, or have a key and a model. Leave any out with its switch.
- **Compare Notes**, a switch in the same place and beside Ask All in the Companion. Each AI reads the others' answers, then you get one **Agreed Answer** and **Where They Differ**. It takes about three times as long and uses more of each allowance. You choose who writes the agreed answer.
- **"Ask Gemini, …"** (or Claude, ChatGPT or Grok) asks just that one, just that once.
- **Which AIs Each Bot Uses**, under Platform and Connection and on each bot in the Bots tab: tick one or more for each bot. With two or more, each answers every question. The first is marked "Goes first".
- **Only the AI that goes first can press buttons or control anything.** None can while they compare notes, and what the others say is only ever treated as text.
- **Which Answers to Read Aloud:** Everything, Main Answer (to start with) or Nothing. **Keep Answers Brief** asks for two or three sentences each.
- **Try It** shows the answers side by side in the app, with the agreed one above.
- **The Companion shows each answer in a box of its own,** with Hear It, Copy and Carry On With that AI. The agreed answer opens out to show them all.
- **The Platform cards** say which AI is on which bot, and which is your usual one. Pressing one that isn't connected opens its connection and leaves your usual AI as it is. Model and Effort can now be set for each connected AI without changing over to it.
- "Use Gemini", said on a bot other than the main one, now changes that bot only.
- A bot can't be named "All" or after an AI, so it isn't mistaken for one.
- **Basic and Advanced**, a switch in the top bar with **Compare** beside it. Basic hides the coding and GitHub tools, the home and server ones (NFC tags too) and the extras for several bots. It never switches anything off, and Home says what's still on while hidden.
- **A first install asks how you'd like to start:** Basic, Advanced or Custom (Basic plus the groups or single features you tick). The ticks are also under Settings and Updates, App Settings. An existing install starts on Advanced.
- **A warning the first time** you switch on PC control (a Lock, Restart or Shut Down button, or a bot's Buttons That Change the PC), Claude on Your Bot, Allow or Deny, Home Assistant, or add a second bot.
- **Daily Planner** replaces My Day, under Calendar: today's events and tasks on one timeline, tick them off or add one. Its settings are underneath.
- **Focus and Breaks**, under Calendar: Focus Timer, Meeting Mode and Break Reminders moved there from Integrations.
- **Advanced Tools** is now called **Maintenance**, so it isn't mistaken for Advanced.
- **Alerts, a new sub-tab under Bots** (with more than one bot). Pick a **Default Bot**, then send reminders, alarms and timers, finished tasks, or list and note deadlines somewhere else with tick-box drop-downs. It starts as before: every bot.
- **Follow Me**, off to start with: the kinds you tick go to the bot you last spoke to, touched or tapped. After 2 hours (your choice) without one, or if it isn't connected, they go back to the choices above.
- A reminder, alarm or deadline given rooms of its own still goes only to those. **Where New Ones Go** now covers lists and notes, with the same drop-downs.
- **NFC Tags** (a new tab), for a PN532 reader on this PC's USB (a PCR532, say). A saved tag changes profile or AI model, restores the bot's look and volume, or presses one of your buttons. **My Tags** shows them as tiles, by group or location if you like. **Read And Write**: a new blank tag starts its set up, a known one shows its details and can be edited, and a web link or text can be written on it for phones. Nothing runs while that page is open. Off until you switch the reader on. Not tried with a real reader.
- **Close an app by voice:** "close Spotify", "quit Notepad". It asks the app to close, as its X button does, so anything unsaved is still asked about. It never forces one shut.
- **Your Steam games by name:** "open Portal 2", "play Portal 2" and "close Portal 2". They're also in the list when you pick an app for a button.
- **Built-in pages look like part of Pages and Buttons:** picking Face, PC Stats, Settings and so on now shows its preview beside **About This Page**, with where it sits in the swipe order and buttons to move it or open it on start up.
- **Your Pages shows every page in miniature**, drawn as the bot would draw it, in place of the three grey lines.
- **Pages and Buttons no longer jumps back to the top** while you scroll with a fixed page picked (Face, PC Stats, Settings and so on).
- **Opening something is quiet.** "Open …" and "play <game>" show a short note instead of an answer: nothing is said, and the bot doesn't listen for a follow-up.
- Spoken names are more forgiving: "portal two" finds Portal 2, and a leading "the" isn't needed.
- **Clear commands are quicker.** "Open", "close" and "play" now happen after under half a second of quiet, without waiting for the end of the sentence or going to the AI, as long as what you said can only mean one app or game ("open Chrome" when there's one Chrome). Anything less certain waits and behaves as before.
- **A quicker ear for commands.** The wake word's small speech model listens alongside the main one, and is believed only for a clear command. Conversation still uses the main model.
- **Polite phrasings work:** "could you open up Spotify for me", "I want you to fire up Spotify, thank you".
- The bridge's log now says how long each command took to hear and to do.
- **Control your other bots by voice.** With more than one bot, add its room or nickname, from any bot or the Companion: "set a timer in the kitchen", "stop the kitchen timer", "turn Pebble down", "mute the bedroom bot", "celebrate in the kitchen", "where's the kitchen bot?", "show the stats page on Pebble", "remind me in the kitchen to check the oven", "use Claude on the kitchen bot", "restart the kitchen bot" and "switch off Pebble". They go straight to that bot, without the AI.
- **Send a message to another room.** Say "tell the kitchen dinner's ready" or "tell Pebble that the taxi is here". That bot shows it and says it from its own speaker, whether or not it may show private things. In a meeting or focus session it waits till that's over (a bot that may not show private things isn't sent it: you're told to say it again). "Tell me…" and "tell Pebble a joke" still go to the AI.
- **Silent volume and media commands, if you like.** A new switch under Sound, Voice Commands: they're just done, with a short note, with nothing said and no follow-up. It's off to start with.
- A bot that isn't allowed to change the PC can only send timers, celebrations and "where are you?" to another, and reminders if it may show private things.
- **Meeting Mode.** It comes on while an app on the PC is using its microphone (or say "meeting mode on", "I'm in a meeting"), and goes off when the call ends. No beeps, voice, celebrations or idle tricks; reminders and messages wait, then show together afterwards. The wake word pauses. Each part can be switched off on its card under Integrations. While Studio Mode is on, a microphone in use doesn't count as a call.
- **Focus sessions have their own look and controls:** Pause and Skip, a countdown on the card, "focus for 45 minutes", "pause focus", "resume focus", "skip the break" and "how long left on focus". Messages and sounds are held while you work ("Keep quiet while I work", on to start with). The wake word stays on.
- **Alarms get through focus time.** Alarms and "starts in 5 minutes" reminders still show and sound while you work; everything else waits. "Let alarms through" on the Focus card turns that off. A meeting still holds them.
- The Windows Companion shows the same Meeting Mode sign and focus ring as the bot.
- **Claude on Your Bot.** A new card under Integrations, off to start with. Switched on, Claude (in the Claude app or Claude Code on this PC) can show a message on the bot, pull a face, say something aloud, and tell you when a task is finished. It can't press, change or read anything. It's an MCP server that only works on this PC, every call is signed with a key kept encrypted for your Windows account, and messages wait during a meeting or focus session.
- **Tap gestures.** Tap the bot's body twice and it turns the page. Under Appearance, Motion and Touch (it was Motion Reactions) you can choose what a double and a triple tap do: next or previous page, back to the face, the next profile, or any of your own buttons. "How firm" sets how hard a tap has to be, and the card says when it has just felt one.
- **Live Tap Test,** in its own box under Motion and Touch. A bar jumps with every knock, with a line for Light, Normal and Firm, and the last three knocks are listed with what the bot made of them. Taps set nothing off while it's on, and it stops by itself after two minutes.
- **Hold the screen on any page to talk.** It used to work only on the face. Or choose something else for a hold on the other pages: turn the page, back to the face, the next profile, or one of your own buttons. Holding the face always means talk.
- NFC On is in the lists, greyed out, ready for when the bot has a reader.
- Buttons that ask first (Shut Down, going live, a screenshot for the AI) can't be set off by a tap or a hold. Next Profile skips any profile that asks for its PIN, and the bot disconnects until you change back, as each bot belongs to one profile.
- **Routines** (a new tab, in Advanced): one phrase does several things, such as "close all" or "power down". Set one up **by voice** (say "new routine", then one step at a time) or **by hand**. Steps: open or close an app, close all apps, save where possible (Ctrl+S in Office, editors and the like), show the desktop, lock, screens off, restart or shut down, Home Assistant, one of your buttons, the bot's volume or brightness, say something, wait.
- A routine set up by voice always asks before it runs if it shuts down or restarts the PC, also when it replaces one that didn't ask.
- A new Companion never opens with the chats of one you removed.
- A routine can be given an **NFC tag**, and a tag can be set to **Run Routine**.
- **Ask Before It Runs** puts Cancel and Run on the bot. A tag that shuts down or restarts the PC always asks. Nothing runs until you accept the warning.
- **Keyboard Mode** (a new sub-tab under Pages and Buttons, in Basic too): take the bot away from home and plug it into any computer, where it's a USB keyboard and media controller, with no Wi-Fi and no DeskBudai app. A switch allows it, after a warning the first time, and the bot then keeps its own copy of your buttons.
- **What Works Away From Home** shows your own pages as the bot will, with the buttons that need your PC greyed. Media keys, volume, mute, key shortcuts and Lock PC work. Shortcuts for one program don't, as only the PC can bring it to the front.
- A bot that isn't allowed to change the PC isn't offered Keyboard Mode.

### Firmware
- **Swipe a page off the side** to the screen beside it. It's a long swipe that ends at the edge of the glass; shorter ones turn the page as before. This bot then shows its next page.
- **Hold a page for Send To,** a list of your other screens. While that's switched on it takes the place of what holding does under Motion and Touch. Holding the face still talks.
- **A page that comes** slides in from that side, or chimes and says where it's from. Its buttons work, and it stays until you swipe it away or send it back.
- **Goes back to its idle screen** after the time you chose without a touch. It waits while you're talking to it, or while a message, question or alert is up, and leaves a page that came up with the app in front of you. Taking turns, each page but Settings stays for 20 seconds. With one bot it stays on the page you left, as before.
- **Ask All AIs on the bot.** A letter for each AI sits under the eyes while they think, and lights up as each one answers. Then there's a page for each: swipe across for the next, with **Hear It** and **Carry On** on it. When they compare notes, Agreed and Where They Differ come first.
- **Keyboard Mode.** Settings has **Switch to Keyboard Mode** once it's allowed in the app. It asks first, then restarts as a USB keyboard with Wi-Fi off. It stays that way, unplugged too, until you tap **Back to Full Mode** in Settings (or hold BOOT for 5 seconds). Greyed buttons say **Needs Your PC**. Boards without a screen don't have it.
- It goes back to Full Mode by itself after new firmware, or if it can't get going three times in a row.
- **Folders open again.** On most page orders, a folder button on the bot shut as soon as it opened.
- The bot asks **Cancel or Run** before a routine that asks first, and shows each step with a progress bar.
- The bot's day page is headed **Daily Planner**.
- The bot tells the bridge when its screen is touched, so Follow Me knows you're there.
- **Messages from another room** show on a card headed "Message" for a minute, or till you tap it.
- **Meeting Mode sign:** "In A Meeting" over the face, with how long it's been and how many messages are waiting.
- **Focus ring:** a ring round the screen's edge that runs down, with the time under the eyes. Violet while working, green on a break.
- The screen stays awake while either is showing.
- **It can say how hard each knock was,** and why it wasn't a tap, while the app's live test is on.
- **A hold works on every page,** and never presses the button under your finger as well.
- **It feels double and triple taps** on its body, on boards with a motion sensor. A single knock, typing, being shaken or picked up, and touching the screen or buttons don't count. Taps wake the screen without turning the page as well.

## [0.9.31] - 2026-12-24

### App
- **Bots has its own tab**, second in the list. It was under Settings and Updates.
- **The tabs follow the order you'd use them:** Home, Bots, Appearance, Sound, AI and Usage, Pages and Buttons, Integrations, Calendar, Notes, Windows Companion, with Settings and Updates at the bottom.
- **Bot Status opens up.** The arrow beside a bot shows its Wi-Fi, battery, how long it's been on, IP address and Unique ID (press the symbol to copy one). Each row has a battery symbol, and a plug when the bot is on USB.
- **Restart and Power Down** for each bot, in the same place. Both ask first. Neither counts as a dropped connection, and a bot you power down isn't reported as missing.
- **Setup and Connection** replaces Connections. The setup wizard and guide are there now, and Connection Settings is one card: words on the left, controls on the right. The guide opens when you ask for it, not every time you visit Settings and Updates.
- **Advanced Tools is tidier:** a card each for App and Firmware Update (it was Bridge), Wireless Firmware Update, and First Install, Updates and Repair by USB. Each shows its own progress. The log is a closed drop-down.
- **Update Bots** updates every connected bot that's behind, one at a time, and stops if one fails. It used to update only the first bot.
- **Create Shortcut** has moved to App Settings.
- **Pages and Buttons:** wider tabs with their names on one line, and the ready-made buttons look like the keys they become.
- **Truer previews.** Now Playing shows the bot's own Nothing Playing screen, with no made-up cover, and names songs from any app. PC Stats has the bot's colours and your PC's real figures.

### Firmware
- **Album art sits lower**, clear of the figures at the top, and is slightly smaller to fit. The Companion's too.
- **It tells the app its Unique ID, its battery and whether it's on USB.**
- **It can be restarted or powered down from the app**, saving its settings first. It won't do either halfway through an update.
- **If USB power keeps it on after you power it down, it says so.**

## [0.9.30] - 2026-12-24

### App
- **Bots on more than one kind of board.** Add a Bot has a Board drop-down: the Waveshare 2.16-inch screen, or the ESP32-S3 DevKitC-1 N16R8 with no screen.
- **Each bot gets the update made for its own board**, over Wi-Fi or USB, and the app checks the firmware is for that board before sending it. Releases carry a file for each.
- **If the bot on the cable says it's a different board from the one you chose**, nothing is changed and you're asked which it is.
- **A bot with no screen says so.** Health shows Screen as None, What It Can Do leaves out what needs one, and you're only asked about parts it could have. Sign-in codes aren't counted as shown on a bot that can't show them.
- **Allow or Deny only goes to bots with a touch screen.** With none connected, Claude Code asks on the PC straight away.
- **A wiring guide** for the DevKitC, its microphone and amplifier: `docs/BOARDS.md`.

### Firmware
- **New: a build for the ESP32-S3 DevKitC-1 N16R8**, with an INMP441 microphone, a MAX98357A amplifier and no screen. Hold BOOT to talk, or use the wake word. Not yet tried on a real board.
- **Its light says what it's doing:** red for no Wi-Fi, amber while looking for the PC, blue listening, purple thinking, green speaking, white updating, off when ready.
- **It finds its microphone by itself**, on either side.
- **An update for another kind of board is refused** by the bot as well.
- **Allow or Deny never reaches a bot with no screen**, so its button can't approve anything.
- **Each board is described in a file of its own.** The Waveshare bot should look and work as before; only its start-up code has been rearranged.

## [0.9.29] - 2026-12-24

### App
- **Several bots.** One profile can have a bot in each room. They're under Settings and Updates, Bots: a list on the left, and Settings, Health and Security for each one on the right. Give each a room, a nickname and a colour. Add a Bot puts the firmware and your Wi-Fi details on a new one over USB.
- **Every bot has a key of its own.** Block one, remove it, or give it a new key, and the others carry on.
- **You choose what each may do:** press buttons that change the PC, answer Allow or Deny for Claude Code (off for new bots), show private things, show what's playing.
- **Choose the bots for each thing.** Notes, lists, reminders, alarms and timers can be on one bot, several or all of them, and you can set where new ones usually go. If none of its bots is connected, a reminder comes up on the PC.
- **A drop-down in the top bar** shows every bot: its room and nickname, how it is, its Wi-Fi strength as a phone-style symbol, the AI it uses, and its version.
- **An AI for each bot.** The kitchen can use one and your desk another. Each bot has a conversation of its own.
- **One answers.** When several hear you, the Companion answers if you're at the PC, and otherwise the bot that heard you best. Each bot also answers to "Hey" and its own name. It's all under Who Answers in the Sound tab.
- **Updates go one bot at a time.** The next one starts only when the last is back, on the new version, and has stayed connected for a minute. If one fails, the rest wait and you're told. Not in quiet hours.
- **What It Can Do:** a checklist of each bot's parts and what works with them. You're only asked about a part it couldn't find.
- **An update made for a different board is refused.**
- **Security Posture checks every bot:** its key, encryption and version, and whether it's been away for a month.
- **Turning on Ask for the PIN When Signing In needs the PIN**, as turning it off does.

### Firmware
- **The bot says what it is:** its board, and which of its screen, touch, microphone, speaker, motion sensor and power chip answered when it started.
- **It answers to its own name** when there are several bots, and tells the app how clearly it heard you.

## [0.9.28] - 2026-12-24

### App
- **Quicker spoken commands.** "Open Spotify", "volume down", "next song" and the like are done as soon as you've clearly said them, instead of after the full pause that ends a question. The PC's app list is kept ready, where Windows used to be asked for it each time, and "Hey Desk bot, open Spotify" in one breath uses the speech model that's already loaded.
- **Quicker answers.** Your words are worked out during the pause at the end of a question, not after it. If you carry on talking, it starts again.
- **Everyone has a PIN.** A profile without one asks you to choose it the next time you open it, and a new profile needs one from the start. **Ask for the PIN When Signing In** is a switch of its own: turn it off and DeskBudai warns you that anyone who uses the computer can open your profile and use your bot.
- **A forgotten PIN can be replaced.** Sign in with the code from your bot and you're taken straight to choosing a new one. For ten minutes, in that browser only, the old one isn't needed.
- **A clearer top bar:** Bot Status, App, Bot and Studio Mode, each with its label above it. The bot's version turns amber if it's different. History and Disconnect are round buttons with symbols.
- **Security Posture checks more:** profiles and their PINs, whether signing out on lock can work, whether updates are signed, and every profile's saved secrets, not only yours. It also tries this PC's own network address, to see that the app really is closed to other devices.

### Firmware
- Nothing new on the bot; the version number keeps it level with the app.

## [0.9.27] - 2026-12-24

### App
- **Profiles.** Different people can use one PC, each with their own settings, pages, keys, notes, calendar, chats and bot. One is in use at a time, and switching restarts the app for a few seconds. They're under Settings and Updates, Profiles, and in the new menu at the top right. A new one starts fresh or with a copy of your settings, and gets a link of its own, so a bot only answers to the profile it was paired with. What you have now becomes the first profile, unchanged.
- **Sign Out**, in the same menu. The app goes to a new screen, "Who's Using DeskBudai?", and the Windows Companion goes away until somebody signs in. The bot carries on as it was.
- **A PIN for each profile**, if you want one: four figures, and the eyes open when it's right. If you forget it, your own bot can show a code instead. Five wrong ones and it waits, longer each time. A profile can also sign out by itself when the PC is locked.
- **Pages and Buttons:** the ready-made buttons are in six groups that drop down at the side, like the app's own tabs, with one button to a row. The search box has a clean edge again.
- **Notes:** + New List, + New Note and + New Sticky each say what they're for, in place of the three boxes at the top. Everything is under its own heading, with its deadline, how much is done, or when you last changed it.
- **Studio Mode in the top bar**, to the right of Disconnect, if you use it a lot: turn on Show It in the Top Bar, under Settings and Updates, App Settings, Studio Mode. It's off to begin with.
- **More ways to say it.** Asking the bot or the Companion for "Studio Mode on" or "off" already worked; now "switch", "start", "leave", "go into" and the like do too. While it's on the wake word is paused, so hold the face to say "Studio Mode off".
- **One Sound tab**, in place of Voice and Sound and the Companion's own sound settings. It opens on the Sound Desk: the bot and this PC side by side, each with its volume, beeps, microphone and wake word, plus noise cancelling and which sounds play where. Wake Word and Commands, Voice, and Little Sounds are beside it. The speaker choice that was in two places is now in one.
- **The top bar shows both versions**, the app's and the bot's. It turns amber if they're different. Hold the pointer over it for the bot's address.
- **A tighter sign-in.** The app page no longer uses a cookie, which other programs serving pages on this PC could have been sent. Each browser has a random pass of its own instead, which only DeskBudai's page can read. Any other browser you use needs a six-figure code once more; opening DeskBudai from its icon doesn't.
- **Signed releases.** The app now has DeskBudai's release key, so an update from GitHub is only installed if it carries the matching signature.
- Plan sign-ins, such as Claude Code and Codex, belong to your Windows account, so profiles share those.
- Includes 0.9.26: the sign-in code stays on screen for 2 minutes.

### Firmware
- Includes 0.9.26: the sign-in code stays on screen for 2 minutes, headed "Sign-In Code". Nothing else is new on the bot.

## [0.9.26] - 2026-12-24

### App
- **The sign-in code stays on screen for 2 minutes**, as long as it can be used, instead of 2.5 seconds. It goes as soon as you've signed in, or when you tap it.

### Firmware
- The same on the bot, headed "Sign-In Code".

## [0.9.25] - 2026-12-24

### App
- **Start-Up And Shutdown Animations.** The Windows Companion now arrives and leaves with one of four, all in black and white: Sleepy Head, Can't Wait, Cheeky and Slot Machine. They play when the Companion starts, and when it's switched off or minimised to the tray.
- **Settings for them**, under Windows Companion: on or off for start-up, shutdown and the bot, how often, how fast, and how to pick (Surprise Me, Take Turns or Favourites More Often). Each one has a play button, Like and Dislike. They never repeat twice in a row, a click skips them, and they stay still in full-screen apps or when Windows has animations turned off. Each of those can be changed, and Reset To Defaults puts everything back.
- **A smoother pour out of the tray and back**: one flowing movement with soft edges and a small wobble as it lands.
- Switching the Companion off now waits up to 15 seconds for its goodbye (it was 5).

### Firmware
- **The bot plays the same four with its eyes** when it's switched on, and when you hold its power button to switch it off. A touch skips them.
- The bot remembers these settings itself, so they work before it has reached your PC.

## [0.9.24] - 2026-12-24

The fixes from the fresh security check of 0.9.22.

### App
- **Only the encrypted link is accepted from your network.** The old plain link now works only for the Companion, on this PC. A bot with firmware from before 0.9.18 has to be updated over USB.
- **Allow or Deny always shows what will run.** Before, a command could be written so that part of it was hidden as "[key]". What stands where a program goes is always shown now, and a note says whenever anything is hidden. Invisible characters show as "?", and long gaps are said in words, so nothing can be pushed out of sight.
- **Claude can't open files when you ask about your screen.** The screenshot goes inside the question, and Claude has no tools at all. Its fallback no longer loads your own connected tools either.
- **The link token is encrypted in the settings file**, like your API keys and Wi-Fi password.
- **Your Wi-Fi password and token no longer sit in `secrets.rs`.** Once the bot says it keeps its own copy, the bridge clears them from the firmware folder.
- **Recordings and screenshots are always deleted**, even if speech to text gets stuck or the bridge stops halfway.
- **The app page asks you to sign in.** DeskBudai's own window, opened from its icon or shortcut, signs in by itself. Any other browser asks once for a code shown on the bot and the Companion. This keeps out other Windows accounts and boxed-in programs on this PC.
- **Downloads are checked before they're used.** Whisper, its models and Piper are fixed versions with known checksums, and an app update has to match GitHub's checksum. Releases can also be signed, once a release key has been made.
- Connections that say nothing are closed after 5 seconds, and one device can only have 4 waiting.
- Web addresses written as disguised numbers can't open a page on your home network.
- Security Posture says exactly what is and isn't encrypted.

### Firmware
- The bot saves its Wi-Fi and PC details in its own memory the first time it connects, so new firmware needs none built in.
- When the PC's address changes, the bot only believes an answer that proves the PC's own address, so another device can't pass one on.

## [0.9.23] - 2026-12-24

### App
- **The Windows Companion takes the wake word** when it and the bot both hear it, so its "!" and "?" show again. The bot waits half a second first, so on its own it answers that much later while the Companion is listening.
- Fixed: answers in your own language could be spoken in separate pieces.

### Firmware
- No changes; the version number moves with the app.

## [0.9.22] - 2026-12-24

### App
- **Noise Cancelling for this PC's microphone**, under Voice and Sound. A switch (off until you turn it on), a strength slider and a microphone test: record 5 seconds, then play it cancelled or as heard. It uses RNNoise and runs inside the Windows Companion; the test recording is never saved or sent anywhere. The bot's own microphone isn't changed.
- **Settings and Updates sub-tabs** are now Updates, Advanced Tools, Security Posture, App Settings and Connections. Security Posture has its own sub-tab, marked with ! when there's something to look at.
- **New lasso and magnet** when the Companion's side bar closes, in black and white. The lasso is thrown for real and catches the Chats title.
- **Security Posture** shows whether the bot's link is encrypted.
- Firmware from before 0.9.18 can still connect, so that an older bot can be updated over Wi-Fi.

### Firmware
- **The bot only uses the encrypted link.** It no longer falls back to the old one, so nobody on your network can force it to send its token unencrypted. A bot with this firmware needs a bridge of 0.9.16 or later.

## [0.9.21] - 2026-12-24

### App
- **Drop-down tabs are now the app's tabs.** The tab you're on is filled in, its sub-tab has a dot, and a thin arrow shows which way it opens.
- The Beta tab and the old tabs are gone.
- Fixed: the song and its cover come back on the bot after it restarts. Before, the cover stayed away until the next song.

### Firmware
- No changes; the version number moves with the app.

## [0.9.20] - 2026-12-24

### App
- **Fixed: Now Playing could stop for good.** If a media app didn't answer Windows, the bridge waited for ever, so the bot showed "Nothing playing" and no cover until the bridge was restarted. It now gives up after a few seconds and tries again.

### Firmware
- No behaviour change; only the version number.

## [0.9.19] - 2026-12-24

### App
- **Beta tab: Drop-Down Tabs to try.** Choose between the tabs as they are and drop-down tabs. With drop-down tabs, clicking a tab opens its sub-tabs with a short animation, and each sub-tab shows only its own part of the page. Click the open tab again to fold them away.
- Notes can be narrowed to Lists, Notes or Stickies from its sub-tabs.

### Firmware
- No changes; the version number moves with the app.

## [0.9.18] - 2026-12-24

### App
- **"Claude needs you".** When the Claude app posts a Windows notification, the bot and the Windows Companion say so (with no sound during a call or Studio mode). Only which program posted it is looked at, never what it says. Switch it off under Integrations, Claude Code and Codex.
- **Play any animation.** New Play buttons for opening and closing the chat box, the typing bar, all five side bar moves, and each idle animation and game.
- **Idle speed.** A How Fast slider for idle animations and games, on the bot and the companion. The chat box speed slider already covers opening, closing and the side bar.
- **Animation tweaks.** Hop Down: the words fall the moment the stomp lands. Big Breath: the wind starts a little further right. Lights Out: dark for a shorter time. Side bar stomp: the eyes jump onto the open button, the window dips once, and they jump back.
- **Notes** now says what a List, a Note and a Sticky are each for.
- **Security Posture** is inside Advanced Tools. The closed Advanced Tools banner shows when there's something to fix or look at.
- The bridge's log says whether each link is encrypted: "deskbot connected from ... (deskbot, encrypted)", or "not encrypted" for the old kind.
- On an encrypted link, the bridge now drops the connection if a message arrives that isn't encrypted. Before, it would have accepted one that somebody else on the network slipped in.

### Firmware
- **The link between the bot and the PC is encrypted.** The bot and the bridge prove to each other that they have the same link token without sending it, then encrypt everything: buttons, voice, sounds, album art, settings and updates. Nobody listening on your Wi-Fi can read it any more.
- If the encrypted link can't be set up, the bot uses the old kind for its next try, then goes back to trying encryption. So a bridge from before 0.9.16 still works, and a fault can't cut the bot off from updates. Until this way back is removed, someone able to interfere with your network (not just listen) could still force the old link.
- Plays an idle animation when asked from the app, and follows the idle speed setting.

## [0.9.17] - 2026-12-24

### App
- **Security Posture** now has its own drop-down banner on Settings and Updates, below Updates. It was a card tucked inside Advanced tools. The banner shows the result while closed: All Good, or how many things to fix or look at.
- **Fixed: "Saved secrets encrypted" stayed on a warning.** Keys and Wi-Fi details saved before 0.9.14 were only encrypted the next time you saved them. The bridge now encrypts them when it starts, so there's nothing to type again.

### Firmware
- No behaviour change; only the version number.

## [0.9.16] - 2026-12-24

### App
- **Groundwork for an encrypted bot link.** The bridge now speaks a forward-secret, mutually-authenticated handshake (X25519 key exchange → ChaCha20-Poly1305 on every message), with your link token as the shared secret that proves both ends to each other. It still accepts the old plaintext link, so nothing breaks while the bot is updated. The bot's own half of this lands in the next version, after which the link between bot and PC is fully encrypted; until then this change has no visible effect.
- **Security posture:** the Windows firewall-profile check no longer treats a *Public* network as a problem. For a PC the bot connects to, Public is actually the stricter profile (it blocks more unsolicited incoming traffic), so Public or Private is fine — what guards the link is the home-network limit, the token, and the coming encryption.
- The "AI kept fenced in" note (and the ChatGPT setup help) now spell out that Codex, on Windows, can read files on the PC even in read-only mode, and point to Claude or a ChatGPT API key as the private choices. Claude remains the built-in default for the bot's questions.

### Firmware
- No behaviour change. The shared encryption module is compiled into the firmware, ready to carry the encrypted link in the next version.

## [0.9.15] - 2026-12-23

### App
- **Security posture** card, at the top of Settings and Updates. It checks the main protections — the link token's strength, whether your saved keys and Wi-Fi password are encrypted, Allow or Deny being on, the link being limited to your home network, the AI being kept fenced in, Windows treating the network as Private, and the app and bot being on the same version — and shows each as in place, worth a look, or needs fixing. It runs on boot and re-checks every few minutes; if a protection slips (for example the network switching to Public), the bot tells you. A Re-check button runs it on demand.
- The bot link now accepts connections only from this PC and private home-network addresses (loopback, 192.168.x, 10.x, 172.16–31.x and link-local). Anything from a public address is refused before it can even offer a token. The first time a second, different device joins the link, the bot warns you — a prompt to check it's one of yours.
- Follow-ups from the OWASP review:
  - The screenshot the AI reads (when you ask the bot about what's on screen) is now written to its own folder, and the AI is given read access to just that folder, instead of the whole Windows temp area.
  - The app page's content-security policy no longer allows inline scripts, shrinking the ground any injected markup could stand on. (Every script on the page was already in its own file.)
  - Model-usage names shown on the page are now escaped, so an odd name can't inject markup.
  - A linked calendar URL can no longer point at this PC or another machine on your network (it was already limited to https and size-capped); it must be a real outside address.
  - The local Claude Code / Codex permission port now rate-limits prompts: a process that floods it with permission asks is ignored after a burst, so it can't bury you in prompts until you approve one by reflex.
- All checks pass: 89 bridge tests, 37 companion tests, firmware type-check, and both Windows cross-builds.

### Firmware
- No change (version bumped to match the app).

## [0.9.14] - 2026-12-23

### App
- Security review of the bot-to-PC link, Allow or Deny, the AI tools and the stored keys. Found and confirmed by test: a device on your home network with the bridge's token (if it were ever copied, since it still crosses Wi-Fi unencrypted) can pose as the bot and press buttons. Full findings and a pentest against a local copy are in the project's security review.
- Saved API keys and the Wi-Fi password are now encrypted with Windows' own per-user protection (DPAPI), instead of plain text next to the config. A file saved by an older version is read once as before, then saved encrypted from then on.
- The `zip` library (used when installing an update) is updated from 2.6.1 to 9.10.1, clearing several advisories (one critical) in its own `extract()` function; DeskBudai's own unzip code checks each file's name itself and doesn't use that function, so this was precautionary, not a fix for something reachable here.
- Hardening found during the review: the AI can no longer be talked into opening a `localhost`, `.localhost`, `.internal` web address (it was already blocked from bare IPs and `.local`), closing an SSRF-style gap where a page open could be aimed back at the PC's own services. Two places that put the first letter of an outside name into upper or lower case (a TrueNAS pool status, a note's text) could crash on a name starting with an accented letter or emoji; both are now character-safe. The Claude Code / Codex hook listener on 127.0.0.1:8766 was fuzzed with malformed and oversized events and shrugged them all off.
- Every reply from the home-network integrations (Jellyfin, Plex, Home Assistant, VLC, Spotify, OBS, TrueNAS) is now read with a size cap — 8 MB for data, 16 MB for artwork — so a device on your network posing as one of them can't exhaust the bridge's memory with a giant reply. The OBS and TrueNAS WebSocket links are capped the same way. These services already had their fields read safely (a missing or odd field becomes a default, never a crash).
- Library fault scan (`cargo audit`, 396 dependencies): no known vulnerabilities after the `zip` update. Three libraries (`chrono`, `chrono-tz`, `ttf-parser`) are flagged only as unmaintained, with no replacement available and nothing exploitable; noted for a future update.

### Firmware
- No change.

## [0.9.13] - 2026-12-23

### App
- **Hop Down** shakes the box as the eyes stamp down.
- **Side bar barges** give the box one knock as they hit, opening and shutting.
- **Animation Speed** slider, under Chat Box Animations on the Windows Companion page: from half to double speed, for the box's animations, opening and closing and the side bar.

### Firmware
- No change.

## [0.9.12] - 2026-12-23

### App
- The side bar stomp no longer lands on a button. The button belongs to Lights Out, which clears the words, and stays there.
- Clicking the face while the typing bar or chat box was still closing did nothing. It now counts, and the typing bar opens.

### Firmware
- No change.

## [0.9.11] - 2026-12-23

### App
- **Clicking the face now plays the typing bar opening**: the eyes squish and bounce it up. It didn't run at all before.
- Clicking twice straight from the face opens the chat box from the face. With the typing bar already out, they knock it down first, then open.
- **The side bar no longer shakes, trembles or bounces.** Moving it no longer makes the box jump either.
- When they stomp to open the side bar, they now land on a little button.

### Firmware
- No change.

## [0.9.10] - 2026-12-23

### App
- **Chat box animations in the Windows Companion.** The eyes stay in their corner of the chat box and:
  - after a reply, sometimes play Peekaboo or fly a Paper Plane (they follow it);
  - turn to hearts when you say thank you;
  - clear the words for New Chat or Clear with Hop Down, Big Breath or Lights Out.
- **Opening and closing** the chat: the small typing bar squishes up, and a small hop knocks it down before the usual opening.
- **The side bar** is shoved open (a barge or a stomp) and slammed, lassoed or pulled shut with a magnet.
- **Chat Box Animations** settings on the Windows Companion page: on or off, how often, how they're picked, Play, Like and Dislike for each, and Reset To Defaults.
- They never play the same one twice running, a click or typing skips them, and they stay still during full-screen apps or when Windows has animations turned off. Each of those can be switched off.

### Firmware
- No change.

## [0.9.9] - 2026-12-23

### App
- **Integrations are cards.** Search them, or show only the ones that are on, or one group. A card's button opens it on its own, with the buttons it gives you listed underneath, ready to add to a page. Break reminders, the on a call light and OBS can be switched on or off from the card.
- **Pages and Buttons is redrawn.** Your pages are little bot screens in swipe order: drag to move them. The page you pick is drawn large, with choosing or changing a button in one panel beside it. The kinds of ready-made button are chips. Renaming, deleting and showing hidden pages are under All Pages.

### Firmware
- No change.

## [0.9.8] - 2026-12-23

### App
- **A new setup wizard**: it first asks what you're setting up (Desk Bot, This PC or Both) and shows only those steps.
- **Connect Your Bot** is one screen: the bot is found on USB, this PC's Wi-Fi and address are filled in, and one button does the rest, with a progress list.
- A wrong Wi-Fi password, a missing network or a bot that can't reach this PC are each said in plain words, with Try Again.
- **Sound** step for the Windows Companion: output, input with live bars, volume and wake word.
- Home reminds you of an unfinished setup, and the wizard carries on from where you stopped.
- Downloads that go silent are given up on, installs can be stopped, and errors are in plain English (the full log is under Show Details).

### Firmware
- Tells the app over USB when the Wi-Fi password is refused or the network can't be found.
- If the PC's address changes, the bot asks the home network where it went. The answer has to prove it knows the bot's token, which is never sent.

## [0.9.7] - 2026-12-23

### App
- **A side bar on the Windows Companion's conversation box**, opened by a new button left of the text box. It lists what's going on
  now (this chat, Claude Code, Codex and open AI apps, with whether they need you) and your recent chats. It opens beside the box,
  stays how you left it, and tucks in before the box closes.
- **Chat History**, at the bottom of the side bar: every chat with the bot by day. Search it (type in the bottom field), open one,
  Carry On This Chat, or Delete it (click twice). Typing under an old chat carries it on too.
- Chats are kept on your PC only, in `deskbot_chats.json`, from this version on: up to 200 of them. They hold what was said,
  including anything the bot told you about your day. Clear still only tidies the box.

### Firmware
- No change.

## [0.9.6] - 2026-12-23

### App
- **GitHub: a pull request needs you**: the bot tells you, with a sound, when one is ready to merge (no conflicts, and every check has
  passed) or when somebody comments on one. Your own comments don't count; the ones Claude writes do. In Studio mode it's only the
  message. It follows the repository under Integrations, GitHub, and can be switched off there.
- **Your files aren't written over.** A damaged My Day, Calendar, History or saved keys file is kept as "unread" beside the new one. A
  damaged settings file no longer stops the app from starting: the copy from the save before is used.
- **Allow or Deny shows all of a request**: everything a connected tool is given, when a file is emptied or text taken out, and when a
  command runs outside the sandbox. After a restart, an old question can no longer stand in for a new one.
- **Safer updates**: a build that's cut short or fails leaves you an app to start, and doesn't give the bot newer firmware than the app.
- **A new token** no longer locks the bot out when the Windows Companion connects first.
- **Set Up** notices that DeskBudai's folder has moved, mends only a comma at the end of a line, and keeps your first copy of the settings.
- **GitHub builds and merges**: old builds aren't announced as new, both of two builds are watched, and merges aren't missed.
- **Reminders that come due together** while you're talking are both named.
- **Stickies** go back to a second screen when it returns, and no longer stick to the pointer.
- **The app page** keeps changes made while the app restarts, says why one was refused, and doesn't wipe an address you're typing.
- Choosing a Gemini or Grok model no longer stops the page drawing with settings from before 0.9.0.

### Firmware
- A question hidden behind the update animation can no longer be answered by a tap.
- Reminders that come due together are both named, and a question after a restart is never skipped.

## [0.9.5] - 2026-12-23

### App
- **Sound effects when the app updates**: the Windows Companion's update animation is now heard as well as seen, while the new
  version is built and when it shows it off. They were left out whenever the bot was connected, as if the bot were playing them.
- **Update Sounds** switch, under Update Animation: turns the update sounds on or off, for the companion and the bot. On to begin with.
- **The message in the top bar says what finished**, such as Bot Updated, in place of Done, and fades after a few seconds. What went wrong stays longer.
- **History**, a button in the top bar, drops down a list of what the app has done: settings saved (which part, not what to), updates and
  installs, and what didn't work. It keeps the last 100, only on your PC, and carries on after an update.
- **The light and dark button is gone from the top bar.** Light or Dark on Home and in Settings does the same, and can follow Windows.
- **Button descriptions have a place of their own** in Pages and Buttons: it's as tall as the longest one, so nothing moves as you
  point from button to button, and it stays in view as you scroll down the list.
- **The Settings and Updates tab fills up during an update**, and says the percentage when you point at it: green once it's done, red if it didn't work.

### Firmware
- Follows the new Update Sounds switch.

## [0.9.4] - 2026-12-23

### App
- No visible change: rebuilt to match the firmware.

### Firmware
- **Less work to draw the awake face**, to bring the processor down. Each eye's outline is worked out once a picture instead of on
  every row, dividing (slow on this chip) is mostly gone from the eyes, and what changed goes straight to the screen's buffer
  instead of being packed first. Strips the moving eyes are on are sent without checking them for changes.
- It looks the same: over 15,000 pictures compared with 0.9.3, at most 5 pixels in one differ, by the smallest step of colour.
- How much it saves on the bot hasn't been measured yet.

## [0.9.3] - 2026-12-23

### App
- No visible change: rebuilt to match the firmware.

### Firmware
- **Timing of the face's drawing, part by part**, sent to the app, to find what's still slow. The face looks and moves as before.

## [0.9.2] - 2026-12-23

### App
- No visible change: rebuilt to match the firmware.

### Firmware
- **Quicker drawing of the awake face**: long runs of colour are written two pixels at a time, and the eyes' soft edges need far
  less dividing. The pictures look the same. How much faster it is on the bot hasn't been measured yet.
- The bot now tells the app how long it spends reading input, drawing and sending each picture.

## [0.9.1] - 2026-12-23

### App
- **A progress bar for installs**, on Home and in Settings and Updates: how far it has got, about how long is left, and which of the
  three steps it's on (Build the App, Restart, Update the Bot). It picks up again by itself after the app restarts. While something
  is being built the percentage is a guess from how long the last one took; what's sent to the bot over Wi-Fi is counted.
- **The Windows Companion shows the app updating**: while a new version is built, its face plays your chosen update animation, and
  once the app has restarted it shows off the new version, with the old number and the new one. With Random, the bot and the
  companion get the same one. You can still use it: it stops for a question or a click, then goes back to it. It leaves out the
  sounds that never stop (the hum and the egg stirring), and in Studio mode it only shows the end. If it's waiting out of sight,
  it comes out for the start and for the end. When the bot is updated straight after the app, it doesn't show the same news twice.
- **Where Now Playing shows** is one menu instead of three switches: Under the Face When the Song Changes, Under the Face All the
  Time, In Place of the Face, or Not With the Face. Choosing one that keeps the face goes back to the face straight away.
- **All the Claude models on your plan**: the Model menu asks Claude Code which ones your sign-in has, with their versions, so new ones
  turn up by themselves. One that isn't part of your plan says Costs Extra (Fable on Pro is charged to usage credits, and Claude
  Code doesn't ask first). Type a Name is still there, and Ultra is now one of the plans.
- **Set Up for Claude Code and Codex** says in plain words when the tool's own settings file has a mistake in it. If it's only a comma
  missing or one too many, Fix It and Set Up puts it right, with a copy kept of the file as it was.
- **Idle Animations**: the button that puts everything back now says Reset.

### Firmware
- When the app asks the bot for a page (Show on Bot, or going back to the face), its screen comes on if it had gone off.

## [0.9.0] - 2026-12-23

### App
- **Notes tab**: to-do lists, notes and stickies, each in a colour of its own. Choose one and it opens as a coloured card you
  type on directly, with everything else about it underneath.
- **Tasks** can have a deadline, a note and a timer, move up and down, and go to another list. Tick one and the bot's eyes turn
  to hearts; finish the list and it celebrates (the sound is the one for reminders ticked off, under Celebrations).
- **Reminders for tasks, lists and notes**: when it's due, or from 15 minutes, 2 hours, a day or a week before, then again every
  10, 30 or 60 minutes or every day until it's done. If the PC was off, you're told once when it's back. Repeats wait while
  nobody is at the PC.
- **Knocking on the glass**: for a reminder the bot's eyes knock on the inside of the screen, with a tap you can hear, and then
  move up to show the task and when it's due. Gently when something is coming up, and with a frown when it's due. Choose Knock on
  the Glass, Knock and Say It Out Loud, or Message Only for each task. In Studio mode it's only ever the message.
- **Windows Companion**: it knocks too, and its window jumps with each tap (unless Windows' animations are off).
- **Stickies on the desktop**: Show It on the Desktop gives any list, note or sticky a small window of its own, as many as you
  like. Drag it anywhere and it's there again next time; tick things off on it for the same hearts and confetti; timers count
  down. The – makes it just its name, and the × takes it off the desktop but keeps it in the app. Each is in its own colour, or
  all of them dark: How They Look on the Desktop. New stickies are on the desktop by themselves. They lie among your other
  windows, never take the keyboard, and are there while the Windows Companion is on.
- **The DeskBudai logo stays when you rename the bot**: it's always at the top of the conversation box now, with your bot's name
  below it, and the name also shows beside the logo at the top of the app. The dot on the logo's "i" is no longer cut off.
- **Turn a list into a note** and back, copy it, or delete it. Undo brings back whatever was last deleted, removed or turned,
  and keeps anything written since.
- **Nothing typed gets lost**: if the bridge is away, what you've typed is kept and saved when it's back. If the same note is
  changed in two windows at once, both versions are kept.
- **Calendar tab**: deadlines are in the month, and can be ticked off or opened from there.
- **Update animations**: choose one for when the bot's updated, or Random, under Appearance, Celebrations: Level Up, Evolution or
  Power Up. Try It shows the end of it, on the bot and the Windows Companion. Each has sounds to go with it.
- **Now Playing for any app**: songs and videos from Spotify, YouTube and other websites, Apple Music, TIDAL and anything else in
  Windows' volume pop-up, with the cover. The bot's buttons work the app it's showing. VLC works too, through its own Web
  interface and a password. Spotify no longer has to be connected for any of this.
- **Jellyfin and Plex**: what's playing on your own server, on any TV, phone or browser, with its cover, and only one person's
  viewing if you like. The buttons work Jellyfin; many newer Plex apps don't take them.
- **Auto Detect, or one app**: show whatever is playing, or choose one app and leave out the rest (Integrations, Now Playing).
- **Gemini**: a fourth AI, beside Claude, ChatGPT and Grok, with a key from Google AI Studio (there's a free allowance, with limits).
  Choose its model and effort, say "switch to Gemini", or use the Switch AI button. Its questions and tokens are on the Usage page,
  and gemini.google.com tabs show on the bot's Active Sessions page. It's by key only: Google's plans don't include one.
- **Codex on the bot**: what it's working on, when it needs you and when it's done, with Allow or Deny for its questions. Claude Code
  and Codex now both show on Active Sessions whichever AI you've chosen, each under its own name, and long tasks in either one
  are celebrated.
- **Set Up button for Claude Code and Codex** (Integrations, Claude Code and Codex): adds DeskBudai to the tool's own settings, with a
  copy kept of the file as it was, and Remove takes it out again. In Codex, type /hooks afterwards and trust the new ones.
- **Celebrations for your GitHub project**: a chime when work is pushed (at most every 10 minutes), applause when a pull request is
  merged and a cheer when a version is released, each with a message saying what. Change the sounds or switch them off under
  Celebrations, or all of it under Integrations, GitHub.
- **Allow or Deny for Claude Code**: when it asks for permission, the bot and the companion show the whole command. Nothing is
  allowed without a tap, a long command has to be read to the end first, and keys are shown as [key]. You can still answer on
  the PC. It can be switched off under Integrations, Claude Code and Codex.
- **Break reminders**: a message, a sound and a yawn after 50 minutes at the PC (or your own time). Time away counts as the
  break, and it keeps quiet in focus sessions, in Studio mode and on calls. Off until you switch it on.
- Notes are kept on this PC (`deskbot_notes.json`). They never go to the AI or the log.
- One-off questions to Claude no longer start in the bridge's own folder, where it could read the project's notes each time.
- **Companion, calmer play**: a game every 4 to 7 minutes (it was 2 to 4½), and it follows the pointer less often. It no
  longer starts a game the moment you finish talking to it, or does something else straight after one.
- **Companion, idle animations**: every 25 to 45 seconds (it was 12 to 24), and never the same one twice running. Left alone, it stays
  up for 2 minutes (it was 25 seconds), naps for 4 to 6, then wakes and looks round.
- **Idle Animations, your way** (under Appearance): sliders for how often they come and how many at a time, and a switch for each
  one, naps included. The bot and the companion share them. The companion's games have a slider and switches of their own.

### Firmware
- **A Notes page**: the list or note you choose, with what's still to do first, when it's due and the time left on its timer.
  Hidden until you switch it on in the Notes tab.
- **Livelier when left alone**: it used to fall asleep after 25 seconds and stay asleep. Now it stays up for 2 minutes, naps for 4 to
  6, wakes, looks round the room, and so on.
- **Idle animations as you choose them**: how often, how many at a time, and which. The PC keeps the choices and tells the bot each
  time it connects; until then it goes by the usual ones.
- **Saves its battery**: without USB power the screen goes off 30 seconds after you last used it (it was 2 minutes), it doesn't play
  about by itself, and with the screen off it stops drawing and stops listening for its name. Touch it, pick it up or press a button to
  wake it. Reminders, alarms and messages still light it up. Plugged in, it's as lively as ever.
- With the screen off it no longer draws the face behind it, on USB either, so it runs cooler.
- **Idle animations** come every 25 to 45 seconds while it's awake (it was 12 to 24), and never the same one twice running.
- **Knocking on the glass**, in all the face styles, with a tap sound worked out on the bot itself. The waves on the glass come
  from whichever eye lands, or as one wave round the two of them when both do. Touch the face once you've
  read it. With a question going on it waits; on another page it's a Reminder card, which stays for ten seconds.
- **Update animations**, in all the face styles, in place of the "Updating" bar, following the real percentage. The eyes stay
  smooth; what's round them is pixel art. (The update to 0.9.0 itself still shows the old bar: it's the old firmware that draws it.)
  - **Level Up**: the eyes collect experience and grow, with a chime for each piece, each one a note higher than the last and a
    little softer. After the restart it jumps, and LEVELLED UP bounces in a wave from left to right over the new version.
  - **Evolution**: the eyes turn into an egg that wobbles and cracks, and you can hear both. A box along the bottom says who's
    evolving, by the bot's name. After the restart it hatches, and the box says which version evolved into which.
  - **Power Up**: the eyes strain, and the blaze, the rocks, the lightning, the shaking and the broken ground all grow with the
    percentage, with a hum that gets stronger and quicker and a blast at each quarter. Then it all comes at once: IT'S OVER, and the
    version.
- **Faster screen**: pictures go to the screen at twice the speed, and the next strip is drawn while the last one is still being
  sent. It also needs about 13 KB less memory.
- **Claude Asks, or Codex Asks**: the tool's question over any page, with Deny, Allow and Answer on the PC. It wakes the screen.
- **Now Playing** shows a plain tile for something with no cover, instead of the last one's.

## [0.8.2] - 2026-12-23

### App
- **Calendar tab**: a month with everything in it, each calendar in its own colour, and the day you choose beside it.
  Add an event, an alarm or a reminder there. Events can last all day or several days, repeat, tell you beforehand and end
  in confetti; one day of a repeating event can be taken out. Double-click a day to add to it. The names under the
  month show or hide each kind.
- **Alarms**: once, or every day, on weekdays, at weekends, weekly and so on. The bot lights up, rings three times and says
  what it's for. Each can be switched off and kept. The PC has to be on.
- **Link more calendars**: Google Calendar, Outlook, iCloud, Proton Calendar, Fastmail and any other with an iCal link, as many
  as you like, with the steps for each. A link is tried before it's kept. Any calendar you had already carries over.
- **Celebrations, for more things**: choose a sound, or Off, for each of finished renders, long AI answers, birthdays and
  special days, reminders ticked off, finished focus sessions, timers and GitHub builds that pass. Calendar events can be
  special by a word in their name, one by one, or a whole calendar at a time.
- **Special Days**: birthdays and anniversaries of your own, every year, celebrated the first time you sit down that day.
- **Import birthdays**: from a contacts file saved from Google, iCloud or Outlook. Choose which to keep; the file is read on the PC.
- **Name your bot** (under Appearance): it's shown in the Windows Companion's conversation box, and the AI answers to it.
- **Tick off a reminder**: in the app, with a button, or by saying "tick off call Mum". New ready-made buttons: Celebrate and
  Tick Off a Reminder. "Let's celebrate" works out loud too.
- **Updates**: Build and Restart Bridge goes on to update the bot by itself once the new version is running.
- Fixed: Home could say an update was ready when the version on the PC was the newer one.
- Fixed: two settings from the same place changed within half a second of each other could lose the first.
- The calendar, reminder and special day settings moved from My Day (under Integrations) to the Calendar tab.

### Firmware
- **An animation when it's been updated**: a ring fills around each eye, the eyes burst out with arrows flying up, and it shows
  the new version with a little fanfare. Once, after each update, in all the face styles.
- The Bot Stats page goes by the name you've given it.
- It keeps all three celebration sounds, so each kind of celebration can have its own.

## [0.8.1] - 2026-12-23

### App
- **Celebrations** (under Appearance): when something long has finished, the eyes squash down, tremble with excitement and
  burst up as confetti pops out of the top. For renders and exports in the folders you've chosen under Render Alerts,
  for AI answers asked through DeskBudai, and for Claude Code tasks. Choose which, and how long an answer has to take
  (30 seconds or more to begin with).
- **A sound to go with it**: Applause, a Success Chime, a Crowd Cheer or No Sound. Pressing one
  shows and plays it.
  It's heard wherever alerts play, over an answer that's being read out if there is one.
- **Windows Companion**: the confetti goes up out of the window and flutters down over it, from the conversation box too.
  It follows Windows' "animation effects" setting.
- After a render, the message with its name and size comes once the confetti is over.

### Firmware
- **Confetti**: up from behind the eyes, out of the top of the screen and down again. If an answer or another page is up,
  it waits for the face to come back, for up to a minute. It wakes the screen.
- The bot keeps the chosen sound and plays it itself, exactly as the confetti pops. If it hasn't got it, it plays a chime
  of its own.

## [0.8.0] - 2026-12-23

### App
- **Windows Companion**: its eyes move the new way too, just as the bot's do.
- **Windows Companion**: closing the conversation box, its lid now comes down with the eyes and slows to a stop as they
  land. Both ways, the animation starts from wherever the eyes are and ends in a blink that the usual face opens from.
- **The firefly** drifts in from outside the window, and shoots off out of it at the end. The eyes can't stop: they go on
  rolling, slower and slower, into being dizzy.
- The app has one design now. The old look and its switch are gone.
- A new guide on GitHub, with pictures of everything.

### Firmware
- **New eye motion**: glances ease in and out, everything floats a little and settles softly, and the eyes bend round a
  glass dome as they move. In the Flow style their edges are soft as well. All the moods, marks, weather and games move
  this way, in every style.
- A mood asked for in the middle of an idle routine is no longer replaced by the routine's own.
- **Dizzy**: the eyes round off and a swirl winds into them, both turning clockwise.
- It no longer blinks in the middle of opening its eyes out of a grin, which made them vanish for a moment.

## [0.7.9] - 2026-12-22

### App
- **Home in one view**: a small picture of the bot, Quick Settings as a tidy grid, and three cards side by side with the
  full figures for AI usage, this PC (graphics, disk, network and temperatures too, where Windows gives them) and the
  bot. Every part folds away. Open the Conversation, Change Its Face and the bars-or-rings choice are gone from Home.
- **Weather** has a banner of its own: now, what's coming and the next five days, a page on the bot, a message about
  half an hour before rain, and (if you switch it on) rain, snow, thunder or heat on the face now and then.
- **Integrations** are grouped by type: Your Day, Music and Creative, Calls and Work, Home and Network.
- **Appearance** and **AI and Usage** are drop-down banners, like the other tabs.
- **Windows Companion**: opening the conversation, the eyes hop to the corner, push down and leap, and spring the box
  open. Closing, they drop to the floor and it snaps shut round them. It follows Windows' "animation effects" setting.
- **Clear** in the conversation box wipes the words, with Undo. The AI still remembers them; New Chat starts afresh.
- Clearer banner names on Voice and Sound and Windows Companion: Listening Settings, Voice Settings, Audio Output
  Settings, Volume Settings, Window Settings, Appearance, Audio Settings and Companion Link.
- The New look switch and Text size are in Settings and Updates, under App Settings.

### Firmware
- A **Weather** page: now, what the rest of today brings and the next five days. Hidden until you switch it on.
- The face can join in with the weather. It never does while it's listening, thinking or asleep.

## [0.7.8] - 2026-12-22

### App
- **Buttons for 19 programs**, each a drop-down of its own under Programs: Photoshop, Lightroom Classic, Premiere Pro,
  After Effects, DaVinci Resolve, Cubase, OBS Studio, Ableton Live, FL Studio, Illustrator, Blender, Figma, VS Code,
  Word, Excel, PowerPoint, Outlook, Zoom and web browsers. A button brings its program to the front, then presses its
  keys. **Add as a Page** makes a page of the first six, which comes up by itself while that program is in front.
- **My Day**: your calendar (from its private link), the weather and reminders. A nudge before something starts, a
  summary when you first sit down in the morning, and answers to "what's my day like?" and "what's my next meeting?".
  Say "remind me to call Mum at five", or add reminders in the app.
- **Focus timer**: work, a short break and work again, with a longer break after a few rounds. The face joins in.
- **Render alerts**: choose the folders you export to, and the bot tells you when a video or audio file is finished,
  whichever program made it.
- **TrueNAS**: pool health and space, the hottest drive and alerts, with a sound when a pool or drive has a problem.
  It only reads, and always over an encrypted connection.
- **OBS Studio**: record, pause, scenes, mic, replay, virtual camera and go live, from buttons or (except going live)
  by voice.
- **Voice and sound** has a banner for each job: wake word, listening sounds, commands, spoken answers, where it plays,
  and volume.
- **Calmer colours**: neutral greys in dark and light. Violet is kept for main buttons, switches and sliders.
- Home shows what DeskBudai and the whole PC are using, and Quick settings explain themselves when you point at them.
- Tabs, banners, buttons and menus are in Title Case.
- Shortcuts can use the number pad and Insert, and can be kept to one program.

### Firmware
- Two new pages, **My Day** and **Server** (TrueNAS). They're hidden until you switch them on in the app.

## [0.7.7] - 2026-12-22

### App
- The speech model for your questions, several hundred MB, leaves the PC's memory five minutes after the last question
  (one minute in Studio mode). It loads again as you start to speak, so there's nothing to wait for.

### Firmware
- No changes: the version keeps pace with the app's.

## [0.7.6] - 2026-12-22

### App
- The dividers between the panes have a handle you can see. Drag it to resize them, double-click it to put them back.
- New look: a darker background and brighter small text in dark mode, and darker small text in light mode.

### Firmware
- Counting sheep: small bubbles rise from its head one after the other and the last one swells into the dream. All of it
  fits under the status bar now. (The companion too.)

## [0.7.5] - 2026-12-22

### App
- **Studio mode** keeps DeskBudai out of the way of music and video work: the wake word is paused, its speech program
  closes and the companion stops playing about. Hold the face to talk; buttons work as usual. It comes on by itself
  while Cubase, Premiere or DaVinci Resolve is open (choose your own in Settings and updates: from the programs
  open now or installed, or browse the PC for one). Switch it on Home, from the
  tray icon, with a ready-made button, by saying "studio mode off", or with the bot's middle side button.
- **Lighter wake word**: each check takes less than half the work, and hears "Hey Desk bot" more reliably.
- **Lighter tray icon**: built in, in place of a PowerShell script that took over 100 MB. Its menu has Studio mode.
- Disconnect closes the speech programs too. They used to stay in memory.
- New look: the top bar fits narrow windows.

### Firmware
- Hold the middle side button for a second, until it ticks, and let go: Studio mode on or off. (A tap still starts a new
  chat, and 3 seconds still switches the bot off.) A violet dot in the top bar shows that it's on.

## [0.7.4] - 2026-12-22

### App
- New look: dark mode is lighter, and long headings on narrow windows keep their arrow at the side.

### Firmware
- Asleep, the bot draws only as often as it needs to, so its chip works less and runs cooler.

## [0.7.3] - 2026-12-22

### App
- **Windows Companion**
  - It pours into the tray when it's minimised or hidden, and flows back out when it's called. ("Close" in its
    right-click menu is now "Minimise to the tray".) Windows' own "Animation effects" setting switches this off.
  - While you type, its eyes read along with the letters.
  - In the conversation box, "!" and "?" go beside the eyes, so nothing is cut off.
  - Web addresses in an answer are short, coloured and can be clicked.
- **Web pages by asking**: "open the BBC weather page" opens it in your browser. Addresses aren't read out.
- A change to the voice or its pace is used from the next sentence, even in the middle of an answer.
- The desktop and start-up shortcuts get the violet icon by themselves.
- **New look (beta)**: a switch at the top of the app tries out the new design, in the bot's violet, for light and dark
  mode. Everything works the same, and it can be switched back at any time.
- **The companion's own pages and buttons**: on Windows Companion, "Pages and buttons" gives it a set of its own, separate
  from the bot's. It starts with a copy; switched off, it shares the bot's again.
- **Tailscale** on Integrations: whether this PC is connected, which of your devices are online, connect, disconnect and
  copy this PC's address, with four ready-made buttons. It uses the Tailscale app already on the PC.
- **PC resources** on Settings and updates shows how much processor and memory each part of DeskBudai uses.
- **Lighter on the PC**: it no longer starts PowerShell every few seconds to look for open AI windows, the companion
  draws less often when nothing is going on, and understanding speech and speaking give way to other programs.

### Firmware
- **Falling asleep**: a yawn about 10 seconds before, then another, then it counts sheep in a dream bubble, like an old
  black and white video game, while its eyelids come down. Asleep, its eyes are closed and it breathes slowly.
- **Dizzy**: swirls take the place of its eyes, and it shakes its head clear to bring them back.

## [0.7.2] - 2026-12-22

### App
- **Windows Companion**: two more ways to play.
  - It knocks on the side of its window, which rattles.
  - It runs at the side so hard that the window falls over, sees stars, and heaves itself back up. It falls towards
    whichever side has room, a click stands it straight up again, and it always ends up where you left it.

### Firmware
- No changes to how the bot works. The version goes up to match the app.

## [0.7.1] - 2026-12-22

### App
- **Windows Companion**
  - Its eyes follow your mouse pointer for a few seconds now and then.
  - It plays every few minutes while you're using the PC: a bouncing ball, peekaboo, a dance, chasing a firefly
    until it's dizzy, or its eyes swapping places. It stops as soon as you talk to it, type or click it.
  - A switch for each of these under Look in its tab.
  - No plan usage along the top any more. A timer, a call or a lost connection still shows there.
  - The conversation box shows how much of your plan's 5-hour and weekly limits is used, as bars with
    percentages and when each one resets.

### Firmware
- No changes to how the bot works. The version goes up to match the app.

## [0.7.0] - 2026-12-22

In short: answers start much sooner, the Windows Companion is sharp and talks in speech bubbles, there's a
conversation box, and DeskBudai has a logo.

### App
- **Faster answers** (Claude with your plan). Claude Code is kept open and waiting while you use the bot,
  instead of starting afresh for every question. The answer appears as it's written, and is read out a
  sentence at a time from the first one, instead of after the whole answer is ready.
  - Effort left on its default now means quick answers ("Automatic"). Choose a level for more thought.
  - The main speech recogniser stays loaded too, so your question is understood sooner.
  - "Keep Claude ready" on AI and usage switches this off. It closes after 20 minutes without a question.
- **Windows Companion**
  - Drawn at your screen's own resolution: the face, words and icons are sharp at every size.
  - Speech bubbles for your question and its answer, so the face stays in view. The mouse wheel scrolls a
    long answer, a click puts it away, and it goes by itself once there's been time to read it.
  - A thought bubble while it thinks. Click it to see each step, and Claude's own notes when it gives them.
  - A conversation box: a small chat window with everything you've said, a field to type in, a microphone
    button, and its eyes in the top corner reacting as you go. Double-click the face to open it.
  - Hide until I say the wake word: it comes to the front when it's called, and hides again after.
  - A choice of microphone: any on the PC, or the bot's. With the bot's, the bot listens and the companion
    shows and says the answer.
  - A bevelled edge with a fine line and soft shadow, so it stands out. It can be switched off.
- **Updating the bot** uses the USB-C cable if it's plugged into the PC, and Wi-Fi if not. If the cable doesn't
  work, it tries Wi-Fi. A board that isn't a DeskBudai is left alone.
- A tap stops the talking even while the answer is still being written.
- A logo, for the app, the tray icon and the desktop shortcut. All its versions are in `docs/logo`.
- Guides, help pages and README brought up to date, with new pictures.

### Firmware
- Shows an answer as it's being written, and starts saying it straight away.
- Can lend its microphone to the Windows Companion.
- Hands-free questions are sent 0.9 s after you stop talking (it was 1.2 s).

## [0.6.8] - 2026-12-22

The first release since 0.6.0. In short, since then:

- **Windows Companion**: the bot in a small window on the PC, always on top, with its own tab. Click it
  to type, hold it to talk. It works beside the board or without one, and shows the board's answers.
- **Ask in your own words**: "make the screen dimmer", "show my stats", "start a tea timer".
- **A tidier app**: drop-down banners, updates that show their progress in place, start with Windows,
  light and dark, and text size.

Full details of 0.6.1 to 0.6.7 are in
[CHANGELOG.md](https://github.com/Carnagemetal/DeskBudai/blob/main/CHANGELOG.md).

### App
- Every guide and instruction checked against the app and corrected: the setup guide, the wizard, the
  Problems page, error messages and the README.
  - Messages no longer point to pages that have since been renamed ("Setup page", "AI page", "Display").
  - The wizard and the guide explain how to use DeskBudai without a board, and the wizard's last step
    can switch on the Windows Companion.
  - The wizard now says exactly where your Wi-Fi password and API keys go.
  - Claude Code's own recommended installer is given, and xAI's current billing steps.
  - New help for a Windows Companion that isn't showing or can't hear you.
- The README has a shorter list of features, and pictures.

### Firmware
- No changes to how the bot works since 0.6.1.

## [0.6.7] - 2026-12-22

### App
- A tab of its own for the bot in a window on the PC, now called the Windows Companion, with all its
  settings: size (any, on a slider), always on top, bringing it back, face and eye colour,
  brightness, reacting to being moved, volume, speakers, little sounds, the wake word, and how to
  use it. It replaces the "Desktop DeskBudai" banner in Settings and updates.
- Talk to the bot and its answer shows on the Windows Companion too. The bot does the speaking, the
  companion doesn't listen, and the answer clears itself after 45 seconds. It can be switched off.
- The companion can have a face style and eye colour of its own instead of the bot's.
- The bot's "little sounds" and "react to being moved" switches no longer change the companion's.

### Firmware
- No changes.

## [0.6.6] - 2026-12-22

### App
- The desktop DeskBudai no longer shows a power status along the top: it has no battery or USB of its
  own. The plan's 5-hour and weekly figures sit in the middle, and move over when a timer is running.

### Firmware
- No changes to how the bot works: the board still shows its battery or USB power.

## [0.6.5] - 2026-12-22

### App
- Type to the desktop DeskBudai: click its face (or right-click, "Type a question") and a field opens
  along its bottom edge. Enter asks, and the field stays open for the next question. Esc, or a click in another
  program, closes it, and Esc gives the keyboard back to the program you were in.
- Typed questions can do everything spoken ones can: timers, music, buttons, and asking the AI to
  change the bot. The answer shows on its screen. It's read out only if "Read answers aloud" is set
  to "Every answer", and the microphone stays off.

### Firmware
- No changes to how the bot works (one addition for the desktop version, in a shared file).

## [0.6.4] - 2026-12-22

### App
- DeskBudai on the desktop: the bot in a small window on the PC, always on top of everything else.
  It has the same face, pages, buttons, timers, now playing and spoken answers as the board, from
  the same code, and works beside a board or without one.
  - Drag it anywhere by its black border. Inside, the mouse is your finger: click to press, drag
    sideways to change page, hold the face to talk. It reacts to being moved, as the board does.
  - Clicking it never takes the keyboard away from the program you're using, so buttons like Copy
    and Paste act on that program.
  - Right-click for a new chat, the size (small, medium, large, full size), always on top, listening
    for the wake word, opening the app and hiding it.
  - It uses the PC's microphone only while you hold the face, and for a follow-up straight after an
    answer. Listening for the wake word is a separate switch, off to begin with, because it keeps
    the microphone on.
  - It remembers its place, size and settings, and comes back when DeskBudai starts.
  - If a board and the desktop one both hear the wake word, only the first answers.
- Settings and updates has a "Desktop DeskBudai" banner to show it and set it up, Home has a switch
  for it, and the tray icon's menu can show or hide it.

### Firmware
- What the bridge's messages do is now in a file of its own (proto.rs), shared with the desktop
  version. Nothing on the bot changes.

## [0.6.3] - 2026-12-22

### App
- Updating the app or the bot just starts: nothing else opens. Progress, the result and any error show
  beside the button, on Settings and updates and on Home, with a link to the log if it fails.
- Clearer names on Settings and updates: "Advanced tools" (was "Fix or reinstall"), "App settings" (was
  "This app") and "Connection settings" (was "Connection").

### Firmware
- No changes since 0.6.1 (the version number stays in step with the app).

## [0.6.2] - 2026-12-22

### App
- Pages and buttons is laid out as banners: "Page open on start up" at the top (was "Open at
  start-up"), then Pages and Buttons as drop-downs, each showing how many you have.
- Ready-made buttons are a drop-down beside the grid instead of a pop-up, with search and a drop-down
  for each kind. Drag one onto any place, or click it to use it for the selected one. Undo stays in
  view after you pick one, and choosing an empty place opens the list.
- "Or set it up yourself" is a second drop-down under it, for the label, icon and action.

### Firmware
- No changes since 0.6.1 (the version number stays in step with the app).

## [0.6.1] - 2026-12-22

### App
- The AI can control the bot and the PC: ask in your own words, like "make the screen dimmer", "show
  my stats" or "turn the volume down and start a tea timer". It can show a page, change the bot's
  volume and brightness, switch the wake word, make the face react, and do everything the voice
  commands do. It acts only when asked, never presses buttons that ask for a second tap, and has a
  switch on Voice and sound.
- Settings and updates is laid out as drop-down banners with a status on each: Updates, Fix or
  reinstall, This app and Connection. Setup help is at the top, and the setup guide opens beside the
  page by itself, with a button to close it.
- Connection: a clear last step, "Send it to the bot", says what you have changed but not sent, and
  whether it goes over Wi-Fi or the USB cable. The banner opens by itself when it needs something.
- This app: start with Windows (in the background, or with the window open), light, dark or the same
  as Windows, and text size.
- Light mode: darker text and outlines, and buttons and their pictures are dark tiles as on the bot.
- Fixed: button pictures were almost invisible after switching from dark to light mode.
- Fixed: some help in 0.6.0 called "Build and update over Wi-Fi" "Settings and updates over Wi-Fi".

### Firmware
- Japanese and Chinese characters are larger next to larger text, and sit level with it.
- Bot stats page: the details no longer overlap the rings or each other.
- The face can react when the AI asks it to (happy, love, laugh and others).

### For developers
- tools/screen-sim draws every bot screen on the PC with the firmware's own drawing code.
- The bridge's main.rs is split into config, actions, watch, sessions, speech and link, and the app's
  page into index.html, app.css, app.js and layout.js. Nothing works differently because of it.

## [0.6.0] - 2026-12-22

Everything since 0.4.0 (0.5.0 to 0.5.2 were never released on their own). Update both the app and
the bot: several features need the new firmware.

### App: a new layout
- Seven tabs instead of ten, in one layout:
  - **Home:** the bot's status with live meters, the AI in use with its 5-hour and weekly limits,
    quick settings (volume, brightness, where sounds play, read answers aloud, wake word) and a
    notice when an update is ready.
  - **Pages and buttons:** the page list on the left (drag to reorder, click a button page to edit
    it), its buttons in the middle and the button editor on the right. Ready-made buttons open in a
    pop-up with search, categories and a description of each.
  - **Appearance:** the face and eye colour, brightness, when the screen sleeps, motion reactions.
  - **Voice and sound:** hearing you (wake word, listening and follow-up sounds, voice commands),
    answering (read aloud, voice, pace, where sounds play, other languages) and the speaker. The
    voice download list opens from "More voices…".
  - **AI and usage:** the AI, its sign-in, model and effort, and its usage (the other AIs' usage on
    request).
  - **Integrations.**
  - **Settings and updates:** updates first, then the setup guide and wizard, then the Wi-Fi, PC and
    token details. Firmware over USB, wireless updates, rebuilding the bridge, the log and the desktop
    shortcut are under "Fix or reinstall".
- The connection status in the top bar is a green or red pill, in place of a note on each tab.
- Live meters for the bot on Home: CPU, RAM, PSRAM, flash and Wi-Fi signal as percentages, and the
  chip's temperature in °C, each with details, as bars or rings (a switch on the card, remembered).
  They turn amber at 75% and red at 90% (for temperature, about 64 °C and 77 °C).
- Light and dark mode: a button in the top bar. It follows Windows until pressed, then remembers.
- Text size in the top bar, from Small to Largest, scaling the whole app.
- The dividers between the panes can be dragged (double-click one to put it back; arrow keys work
  too), and the sizes are remembered.

### App: buttons and pages
- Folders: a button can open its own page of up to 5 buttons on the bot, with Back first. Folders
  can hold folders, 3 deep. Ready-made folders for media, Spotify, timers and AI rewrites.
- "Open an app" buttons: pick from the PC's apps (with a search box), or give a program or shortcut.
  If the app is already open, the button switches to it instead.
- Pages that follow the app in front: link apps to a button page (under "Page options") and the bot
  switches to it while that app is in front, then goes back. One switch turns it off.
- Record keys: on a "Press keys" button, press Record keys, then the shortcut itself (several keys
  held together, like Ctrl + Alt + T); it's saved when you let go. Shortcuts Windows keeps for itself
  (Ctrl + Alt + Delete, Windows + L) can't be recorded or pressed by any app, and the app says so.
- The description pane covers folders, app buttons and Spotify buttons too.

### App: integrations
- An Integrations tab with Spotify, Discord, Microsoft Teams, Home Assistant, GitHub and the "on a
  call" light, each in its own section with a status badge.
- Spotify: step-by-step sign-in with your own Spotify app (Client ID and redirect address, no
  secret). Buttons can like or unlike the song, shuffle, repeat, change Spotify's volume, show what's
  playing and start a playlist, album or song from its link, without Spotify being in front.
  Playback control needs Premium (Spotify's rule; Duo and Family count); liking works on any
  account. Uses Spotify's 2026 library calls.
- Spotify on the bot: now playing in place of the face (album art, song, artist, album, progress,
  previous, play/pause and next), as a page of its own, or as a line under the face that scrolls the
  song when it changes or all the time.
- Discord: mute, deafen and leave voice through the Discord app, with your own Discord application.
- Microsoft Teams: mute, camera, raise hand, share, leave, answer, decline and blur, using Teams' own
  shortcuts (Microsoft retired Teams' remote-control connection on 30 June 2026).
- Home Assistant: lights, plugs, scenes, scripts and sensors, with an entity picker, and by voice
  ("turn on the desk lamp").
- GitHub: reviews waiting, your pull requests, notifications and build status on the bot, and a
  message when a build finishes.
- "On a call" light: a red dot on the bot while any app uses the PC's microphone.

### App: voice and sound
- Where sounds play: all on the bot, all on the PC's speakers, or mixed, choosing for spoken
  answers, the listening and follow-up sounds, and beeps and alerts separately (the bot, the PC, or
  both). Pick the PC output (any speakers or headphones Windows has) and its loudness, with a Test
  button. On the PC, the bot's face still talks along and its mics stay muted while a sound plays.
- Voice commands: "set a 10 minute timer (called tea)", "stop the timer", "volume up", "set the
  volume to 30", "mute", "mute my microphone", "pause", "next song", "like this song", "shuffle",
  "what's playing", "lock the computer", "turn the screens off", "new chat", "switch to ChatGPT",
  "open Calculator", "press Focus". They happen on the PC straight away; anything else goes to the
  AI. Buttons that ask for a second tap are never pressed by voice. Can be turned off.
- Faster wake word: whisper's server stays running with the model loaded, so the bot says it's
  listening much sooner (it falls back to the old check if the server isn't there).
- A follow-up sound: words the bot says when it listens again for a follow-up question, like
  "Anything else?".
- Speaking pace: a slider next to the voice picker. The default is now 12% slower than Piper's own.
- Other languages in a native voice: when an answer includes another language, the AI marks it and
  it's spoken by a Piper voice for that language, or by Windows' own voice from a language pack with
  text-to-speech (Japanese, Chinese and Korean use Windows' voice first). The AI is told which
  languages have a voice. One switch turns it off.
- Japanese and other non-Latin scripts: the answer on the bot keeps the original script with the
  romanised reading after it, like "こんにちは (konnichiwa)", and with no voice for the language the
  English voice says the reading instead of "Japanese letter".

### App: under the hood
- Messages to the bot say what kind of data they carry (speech, update piece, sound clip, album art)
  in a standard way. Older firmware still gets the old form, so nothing breaks while updating.

### Firmware
- Folders, with Back first; they work even while the PC is away.
- Follows the app in front on the PC, and goes back to the page you were on afterwards.
- Now playing in place of the face, or as a page of its own, with touch buttons that hide 5 seconds
  after the last touch (touching the screen brings them back without pressing anything), or a
  scrolling song line under the face.
- Bot stats page after PC stats: CPU, internal RAM, PSRAM and flash as rings with details, plus Wi-Fi
  signal, chip temperature and uptime. Stats go to the app every 2 seconds for its live meters.
- Japanese and Chinese characters show on the screen (answers, song titles and everywhere else), with
  a bold 16-pixel Japanese font holding the kana and about 7,000 kanji. Before, each was a "?".
- Sounds heard on the PC: the bot tells the bridge each time a sound plays, and plays it silently
  itself when only the PC should be heard, so its face moves and its mics stay muted.
- Motion: the face looks surprised when the bot is picked up, curious when it's knocked, and the
  screen wakes. Shaking still makes it dizzy. Can be turned off.
- Battery: on the battery the screen is a little dimmer and sleeps after 2 minutes at most, and the
  bot warns at 20%, 10% and 5% with a sound. Back to normal on USB.
- Voice timers replace a running timer, and "stop the timer" stops it.
- The red "on a call" dot in the top bar.
- A 0.5 second pause after the wake word before it listens and answers; its listening burst ends
  sooner (0.32 s of quiet instead of 0.45 s).
- A separate follow-up sound when listening again after an answer.
- Album art, sound clips and the buffer for incoming messages live in PSRAM, leaving internal RAM for
  Wi-Fi (an 80 KB picture could otherwise cause Wi-Fi dropouts).

## [0.4.0] - 2026-12-21

### App
- Ready-made buttons on the Buttons page, like a macropad's keycode list: pick a place on a page,
  then click a ready-made button (or drag one onto any place). Search, or browse by kind: Media,
  Spotify, Windows, Editing, AI, Timers and Power. Undo puts back what was there. Everything stays
  editable afterwards. No pages are added.
- Clicking an empty place now selects it; "Make my own" makes a blank button there.
- The right-hand pane explains what a button does: point at a ready-made button to read about it
  before you pick it, or select a button on the page to see what it does and how (the keys it
  presses, what it opens, what it asks the AI).
- New things a button can do:
  - Ask the AI about copied text and put the answer back on the clipboard, ready to paste (fix
    grammar, make shorter, more polite, translate, tidy code).
  - Ask the AI about the screen: a screenshot of every monitor goes to the AI you use and the answer
    shows on the bot. It always asks for a second tap first.
  - Switch to the next AI you've set up.
  - Start a timer on the bot (press again to stop it).
  - Turn the PC's microphone off or on, for every app.
  - Turn the screens off.
- Media keys: stop, plus arrows, Home, End, Page Up/Down, Delete, Backspace, F1-F12 and Print Screen
  for key buttons.
- Spotify: open the app, Liked Songs, search Spotify for the copied text, and Spotify web links open
  in the app. "Open" buttons can use {clipboard} in what they open.
- 21 new icons: mic, timer, clipboard, screen, screen off, headphones, music, stop, folder, list,
  swap, emoji, AI, eye, left, right, settings, heart, shuffle, repeat and search.
- A plain message when a clipboard button finds nothing copied.

### Firmware
- Timers: a countdown with a progress bar in the top bar (where the power is shown), a sound and
  "Time's up" when it ends. Pressing the timer button again stops it.
- The 21 new icons.

## [0.3.0] - 2026-12-21

### App
- Ready-made download: the app can now put ready-made firmware on the bot, so people who just want
  to use DeskBudai need no Rust or build tools. GitHub builds the download (app, espflash and
  firmware) for every version tag.
- Wi-Fi and PC details go straight to the bot: over Wi-Fi when it's connected, over USB when it's
  plugged in, and right after a USB flash. The Setup page's button is now "Save and send to the
  bot", and there's a new "Forget Wi-Fi on the bot".
- Updates: a new Updates card checks GitHub for new versions of the app and the bot's firmware,
  shows every change between your version and the newest, and installs them (git pull and rebuild
  when built from source, or the new download otherwise). Checks daily, can be turned off.
- Firmware status: shows which firmware the bot is on, and offers "Update the bot" with its changes
  when a newer one is ready.
- After an update is installed, everything ends up on the new version by itself: the app restarts,
  any open window reloads, and once the bot connects it gets the new firmware over Wi-Fi if it's
  behind. An open window also reloads after any restart of the bridge. A USB flash of the
  ready-made firmware restarts the bot afterwards.
- CHANGELOG.md with the app and firmware changes for every version.
- Renamed to DeskBudai in the app, tray icon, installer and README. The desktop shortcut is now
  "DeskBudai" (making it again removes the old "Deskbot" one).
- Usage page: token use, 5-hour and weekly limits with reset times, and API rate limits for Claude,
  ChatGPT and Grok, with the platform in use first.
- Live usage: while the bot is connected, plan limits are checked every 10 minutes (5 to 30, or
  off) with a one-word question to the smallest model, plus a "Check now" button.
- The plan you're on (Pro, Max 5x, Max 20x, Plus...) is found from Claude Code or Codex, or can be
  set by hand on the Usage page.
- The bridge runs in the background with no window to close by accident, restarts itself if it
  crashes (gives up after 5 crashes in 2 minutes), and stops only with the new Disconnect button
  or the tray menu. Its log is in deskbot_bridge.log.
- First-run setup wizard (also from Setup → Run the setup wizard), and install.ps1 for a new PC.
  The wizard can install the ESP32 toolchain, espflash, speech (whisper.cpp, Piper and a voice),
  Node.js, Claude Code and Codex.
- Sleep with the PC (Display page): the bot's screen sleeps when the PC is left alone and wakes
  when you're back.
- The app window reloads itself after a rebuild, so it never runs an old page.
- The wake word falls back to the main speech model if the fast wake model is missing.
- A heartbeat every 15 s to the bot, and the bot's reason for reconnecting is written to the log.
- Clearer message when the bridge isn't running, instead of "Failed to fetch".
- The Setup page's guide covers everything new: the two ways to install, the wizard's installs,
  Wi-Fi details kept on the bot, running in the background, Sleep with the PC, the Usage pages and
  updates. The Problems tab has new entries for "Not set up yet", new Wi-Fi details not taking,
  disconnects, update checks, the Windows warning and usage not updating.

### Firmware
- Wi-Fi and PC details are kept on the bot (sent by the app over USB or Wi-Fi), so one ready-made
  firmware works for everyone. A firmware built with secrets.rs still uses those until the app
  sends its own.
- New details sent over Wi-Fi are tried first, kept only once the bot reaches the bridge with
  them, and the old ones come back after 90 s if they don't work.
- "Not set up yet" on the screen until the bot has its details, with what to do.
- AI usage page: the platform, plan, model and effort, 5-hour and weekly use as rings, and when each
  resets (date, time and a countdown), plus the bot's own tokens.
- Fixed the connection dropping every few minutes: the bot now pings every 10 s whatever else is
  going on, and uses TCP keep-alives. It tells the bridge why its last link ended.
- The screen dims 20 s before it goes off, sleeps a minute after the PC is left alone, and wakes
  when you're back at the PC.

## [0.2.0] - 2026-12-21

### App
- Versions of the app and the bot's firmware shown in the header; a wireless update checks the bot
  restarted on the new version.
- Voices: a catalogue of Piper voices to download (with checksums), a link to hear them first,
  and a voices folder with a button to move existing voices into it.
- Wake word can be changed, and the listening sound can be a beep, a chime, your own sound file,
  spoken words or nothing.
- AI tab: Claude, ChatGPT or Grok, signed in with your plan or an API key, with model and effort
  level, and a test question.
- Setup tab: Wi-Fi, this PC's address and the token, written to secrets.rs, with a step-by-step
  guide for setting up the bot and each AI.
- "Active sessions" shows the sessions of whichever AI is in use.
- README, .gitignore and an example config for GitHub.

### Firmware
- Active sessions page renamed and shows the AI in use.
- Listening sound options (beep, chime, a sound sent from the app, or none).
- Faster wake word response.

## [0.1.0] - 2026-12-20

### App
- PC bridge: connects the bot to Claude, runs the bot's buttons on the PC, sends PC stats and the
  AI plan's 5-hour and weekly usage.
- Speech on the PC: whisper.cpp for what you say, Piper for the bot's voice, and the "Hey Desk bot"
  wake word.
- Companion app with tray icon and desktop shortcut: arrange pages, edit buttons, face and display,
  sound and voice, with a square preview of the bot's screen.
- Build and restart the bridge, build and flash the firmware over USB, and wireless updates.

### Firmware
- Expressive eyes-only face with a listening animation.
- Swipe pages: PC stats with ring gauges, active Claude Code sessions, button pages with icons, and
  settings (volume, brightness, wake word), all remembered after a restart.
- Top bar with battery and the AI plan's 5-hour and weekly usage.
- Talking: hold the face or say "Hey Desk bot", spoken answers through the speaker, sound cues.
- Wireless firmware updates with two app slots.
