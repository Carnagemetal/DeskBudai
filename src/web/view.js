// DeskBudai app: Basic and Advanced, the first-time choice, the warnings on risky features and the Daily Planner.
// Basic only hides: nothing here switches a feature on or off. Runs after subtabs.js and uses app.js's globals.
(() => {
  const el = elText;
  const btn = (text, on, cls) => { const b = el("button", "btn" + (cls ? " " + cls : ""), text); b.type = "button"; b.onclick = on; return b; };
  const view = () => (S && S.view) || {mode: "", extras: [], warned: []};
  const basic = () => view().mode === "basic";
  function set(change) { Object.assign(S.view, change); queueSave({view: change}, 0); apply(); }

  // ---- what Basic hides, in the groups Custom ticks them in (the ids are app.rs's VIEW_EXTRAS)
  const GROUPS = [
    ["Coding and GitHub", "Claude Code and Codex, GitHub alerts, Claude on Your Bot", [["cc", "Claude Code and Codex Status"], ["allow", "Allow or Deny"], ["github", "GitHub Alerts and Celebrations"], ["mcp", "Claude on Your Bot"]]],
    ["Home and Server", "Home Assistant, TrueNAS, Tailscale, routines, NFC tags", [["ha", "Home Assistant"], ["routines", "Routines"], ["nas", "TrueNAS"], ["tail", "Tailscale"], ["nfc", "NFC Tags"]]],
    ["Several Bots", "Nicknames and rooms, an AI each, who answers, idle screens, where alerts go, Intercom", [["rooms", "Nicknames and Rooms"], ["who", "Choose Who Answers"], ["aieach", "A Different AI for Each"], ["idle", "Idle Screens and Own Pages"], ["companions", "Several Companions"], ["links", "Linked Screens"], ["taskgroups", "Task Groups"], ["alerts", "Choose Where Alerts Go"], ["intercom", "Intercom"]]],
  ];
  const ALL = GROUPS.flatMap((g) => g[2]);
  const hidden = (k) => basic() && !view().extras.includes(k);

  /** The group ticks, each with its fold of single ones. A group tick takes all of it; then untick what isn't wanted. */
  function ticks(box, chosen, changed) {
    const open = new Set([...box.querySelectorAll("details[open]")].map((d) => d.dataset.g));
    box.textContent = "";
    for (const [name, about, list] of GROUPS) {
      const n = list.filter(([k]) => chosen.has(k)).length, g = el("div", "vw-grp"), top = el("label", "vw-tk"), all = el("input"), words = el("span");
      all.type = "checkbox"; all.checked = n === list.length; all.indeterminate = n > 0 && n < list.length;
      all.onchange = () => { for (const [k] of list) all.checked ? chosen.add(k) : chosen.delete(k); changed(); ticks(box, chosen, changed); };
      words.append(el("b", "", name), el("small", "", about)); top.append(all, words);
      const fold = el("details"), sum = el("summary", "", "Choose One by One" + (n ? " (" + n + " of " + list.length + ")" : "")), ones = el("div", "vw-ones");
      fold.dataset.g = name; fold.open = open.has(name);
      for (const [k, t] of list) {
        const l = el("label"), c = el("input"); c.type = "checkbox"; c.checked = chosen.has(k);
        c.onchange = () => { c.checked ? chosen.add(k) : chosen.delete(k); changed(); ticks(box, chosen, changed); };
        l.append(c, t); ones.append(l);
      }
      fold.append(sum, ones); g.append(top, fold); box.append(g);
    }
  }

  // ---- the switch in the top bar, its note and Compare
  const mode = el("div", "vw-mode"), seg = el("div", "vw-seg"), pop = el("div", "vw-pop");
  seg.setAttribute("role", "group"); seg.setAttribute("aria-label", "Basic or Advanced");
  for (const [m, t] of [["basic", "Basic"], ["advanced", "Advanced"]]) { const b = el("button", "", t); b.type = "button"; b.dataset.m = m; b.setAttribute("aria-describedby", "vwPop"); b.onclick = () => set({mode: m}); seg.append(b); }
  pop.id = "vwPop"; pop.setAttribute("role", "tooltip");
  for (const [t, d] of [["Basic", "The everyday features."], ["Advanced", "Everything, including coding, home and several bots."]]) { const s = el("section"); s.append(el("b", "", t), d); pop.append(s); }
  pop.append(el("footer", "", "Switching never turns anything off."));
  const compareLink = el("button", "vw-link", "Compare"); compareLink.type = "button"; compareLink.onclick = () => compare();
  const holder = el("div", "vw-hold"); holder.append(seg, pop); mode.append(holder, compareLink);
  document.querySelector("header .status").prepend(mode);

  // ---- Compare: the features, side by side (the same list as "DeskBudai Basic and Advanced")
  const ROWS = [
    ["Talking to It", [["Voice: your own wake word and voice for each bot and Companion, how far away it hears you, one button to stop listening, hold the face to talk, tap and hold gestures, follow-ups, typing on the Companion", 1], ["Voices and listening: Piper voices, other languages, pace, noise cancelling, speech to text on your PC (Whisper, or the faster Parakeet)", 1], ["Voice commands: timers, reminders, music, weather, bot settings, silent volume option, quick open, close and play of apps and Steam games", 1], ["Everyday requests on your PC, with no AI: notes, stickies, lists, alarms, reminders, what's on, the time, sums, conversions, undo that", 1], ["Choice of AI: Claude, ChatGPT, Gemini or Grok, plan or API key, model and effort, usage limits, ask about copied text or your screen", 1], ["Ask All AIs: one question to every connected AI, comparing notes, one by name, several on a bot", 1], ["AI setup: step-by-step setup and Test Connection for each AI", 1], ["Usage for every AI: hourly and weekly limits, or an estimate where the AI gives none, and when they reset", 1], ["Local AI (Ollama): a free AI on your own PC that can answer first, and work on documents in folders you choose", 1]]],
    ["Your Day", [["Lists, notes and stickies: to-dos, repeating reminders, desktop stickies, pages on the bot, undo, due-date knock", 1], ["Calendar and alarms: iCal calendars, your own events, alarms, birthdays, Daily Planner", 1], ["Morning Briefing: choose what each bot and Companion tells you in the morning, in what order, and when", 1], ["Quiet Hours: one timetable for Intercom, alerts, sounds and updates, or “quiet for an hour”", 1], ["Focus and breaks: focus timer and ring, break reminders, alarms get through focus time", 1], ["Weather: five days, rain warning, weather on the face", 1], ["Now Playing: any app, Jellyfin and Plex, covers and controls, Spotify extras, choose where it shows", 1]]],
    ["Buttons and Apps", [["Buttons and pages: over 400 ready-made and your own, 19 programs, key recording, folders, app pages", 1], ["Keyboard Mode: the bot as a USB keyboard and media controller for any computer, away from home", 1], ["Calls and creator tools: Discord, Microsoft Teams, Meeting Mode, On a Call light, OBS, render alerts, studio mode", 1], ["Coding and GitHub: Claude Code and Codex status, Allow or Deny, GitHub alerts and celebrations, Claude on Your Bot (MCP)", 0]]],
    ["Home and Network", [["PC and bot: stats for both, sleeps and wakes with the PC", 1], ["Home and server: Home Assistant devices and voice control, TrueNAS, Tailscale, NFC tags, voice routines", 0]]],
    ["Character and Companion", [["Personality: faces, eye colour, moods, reactions, animations, naps, name, confetti, sounds", 1], ["Your Faces: draw a pixel face of your own, or make one from your own pictures, with seven moods, for any bot or Companion", 1], ["Notification Sounds: choose what plays for each event on each bot and Companion, from built-in sounds, your own files, or words said in a voice", 1], ["Windows Companion: small window you can resize, side bar, chat history, bubbles, games, hide until called, eye colour and tilt", 1], ["Chat box: Stop, Edit My Question, Ask Again, Hear It, Copy, and highlight words to copy", 1], ["Stop by saying “Stop” or tapping the bot while it thinks", 1]]],
    ["Setup, Bots and Security", [["Overview: every bot and Companion in one list, with name, group, location, AI, wake word and voice", 1], ["Allowed Devices: what may connect, a warning when an unknown device is blocked, Disconnect Everything", 1], ["Setup and updates: wizard, ready-made download, USB or Wi-Fi updates, light and dark, sound output, Basic or Advanced switch", 1], ["Backup and Restore: a password-protected copy of your setup, by hand or every week", 1], ["Search Settings: find any page or setting from the side menu", 1], ["Bot controls: status, restart, power down, and Forget Wi-Fi for one bot or all of them", 1], ["Profiles and security: profiles, PINs, encrypted link, Security Posture, keys kept local, notes kept from AI", 1], ["Several bots: nicknames and rooms, who answers, an AI each, an idle screen each, pages and buttons each, control by voice, announcements, where alerts go", 0], ["Linked Screens: swipe a page to the bot beside you, send it to another room or your PC, or ask by voice; music controls, timers, your chat or an open note come with it", 0], ["Intercom: announce to the house, and send messages, voice notes and urgent messages to people you have paired with, on this PC or another at home, on any bot or Companion; nothing leaves your home network", 0], ["Several Companions: each with its own name, look and AIs, a main one that leads Ask All, and joined into one group with one text bar and one chat box", 0], ["Group Animations: joined Companions play together, on the desktop, in their chat box and with the side bar", 0]]],
  ];
  function dialog(cls) {
    const d = el("dialog", "vw " + cls), inner = el("div", "vw-in"); d.append(inner); document.body.append(d);
    d.addEventListener("close", () => d.remove()); return [d, inner];
  }
  function compare() {
    const [d, box] = dialog("vw-cmp"), wrap = el("div", "vw-scroll"), t = el("table"), head = el("tr"), foot = el("div", "toolbar");
    const mark = (yes) => { const td = el("td", yes ? "yes" : "no", yes ? "✓" : "✕"); td.setAttribute("aria-label", yes ? "Yes" : "No"); return td; };
    for (const n of ["Feature", "Basic", "Advanced"]) head.append(el("th", "", n)); t.createTHead().append(head);
    const body = t.createTBody();
    for (const [name, rows] of ROWS) {
      const g = el("tr", "g"), th = el("th", "", name); th.colSpan = 3; g.append(th); body.append(g);
      for (const [what, b] of rows) { const r = el("tr"); r.append(el("td", "", what), mark(b), mark(true)); body.append(r); }
    }
    wrap.append(t); foot.append(btn("Close", () => d.close(), "primary"));
    const top = el("div", "vw-top"), x = el("button", "vw-x", "✕"); x.type = "button"; x.setAttribute("aria-label", "Close"); x.onclick = () => d.close();
    top.append(el("h2", "", "Basic and Advanced"), x);
    // a click outside closes it too (one that began outside: not the end of selecting some words)
    let out = false; d.addEventListener("pointerdown", (e) => { out = e.target === d; }); d.addEventListener("click", (e) => { if (out && e.target === d) d.close(); });
    box.append(top, el("p", "", "Basic only hides things. Anything you have set up carries on working."), wrap, foot);
    d.showModal();
  }

  // ---- the first time: Basic, Advanced or Custom
  window.viewFirstRun = () => new Promise((done) => {
    const [d, box] = dialog("vw-first"), chosen = new Set(view().extras);
    d.addEventListener("cancel", (e) => e.preventDefault());
    const finish = (m, extras) => { set({mode: m, extras}); d.close(); done(); };
    let pick = "basic";
    const start = () => {
      box.textContent = "";
      const cards = el("div", "vw-three"), foot = el("div", "toolbar vw-foot");
      for (const [k, t, list] of [["basic", "Basic", ["Voice, AI and the face", "Calendar, lists, weather and music", "Buttons, calls and creator tools"]], ["advanced", "Advanced", ["Everything in Basic", "Coding and GitHub", "Home and server, several bots"]], ["custom", "Custom", ["Basic, plus the extras you tick"]]]) {
        const c = el("button", "vw-pick"), ul = el("ul"); c.type = "button"; c.setAttribute("aria-pressed", String(pick === k)); for (const x of list) ul.append(el("li", "", x));
        c.append(el("b", "", t), ul); c.onclick = () => { pick = k; start(); }; cards.append(c);
      }
      const link = el("button", "vw-link", "Compare Every Feature"); link.type = "button"; link.onclick = () => compare();
      foot.append(link, btn("Continue With " + titleCase(pick), () => pick === "custom" ? custom() : finish(pick, []), "primary"));
      box.append(el("h2", "", "How Would You Like to Start?"), el("p", "", "You can change this at any time, from the top bar."), cards, foot);
    };
    const custom = () => {
      box.textContent = "";
      const t = el("div"), foot = el("div", "toolbar vw-foot"); ticks(t, chosen, () => {});
      foot.append(btn("Back", start), btn("Continue With Custom", () => finish("basic", [...chosen]), "primary"));
      box.append(el("h2", "", "Pick Your Extras"), el("p", "", "Tick a whole group, or open it and choose one by one."), t, el("p", "hint", "Voice, setup and security are always on. You can change these later, under Settings and Updates, App Settings."), foot);
    };
    start(); d.showModal();
  });

  // ---- the settings' own copy of the choice
  $("viewSel").onchange = (e) => set({mode: e.target.value});

  // ---- a warning the first time a risky feature is switched on (the ids are app.rs's VIEW_WARNINGS)
  const WARN = {
    pc: ["PC Control and Power", "Buttons and voice can then lock, sleep, restart or shut down this PC, and open or close apps. Anyone who can touch or talk to the bot can do it. Unsaved work may be lost.", "Allow PC Control"],
    mcp: ["Claude on Your Bot", "Claude on this PC can then show messages and say things aloud on the bot, where anyone nearby can see and hear them. It cannot press anything or read anything back.", "Let Claude Use the Bot"],
    allow: ["Allow or Deny", "A tap on the bot can then let Claude Code or Codex run a command on this PC. Read the whole command first. Keep this to the bot on your own desk.", "Turn On Allow or Deny"],
    ha: ["Home Assistant", "The bot and your voice can then switch real things in your home. A misheard command or a guest could switch the wrong one, so leave locks, heaters and alarms out.", "Connect Home Assistant"],
    routines: ["Routines Can Do Several Things at Once", "One phrase or one tap of a tag can close your apps, shut down this PC and switch things in your home. A misheard word, a guest or a video could set one off. Turn on Ask Before It Runs for anything you would not want done by accident, and leave locks, heaters and alarms out.", "Turn On Routines"],
    keyboard: ["Keyboard Mode", "The bot then types into whatever computer it is plugged into, and anyone who can touch it can press those buttons, Lock PC and shortcuts included. Only plug it into a computer you are allowed to use; a work computer may block it. Wi-Fi, voice and alerts are off until you go back to Full Mode.", "Allow Keyboard Mode"],
    bots: ["Control Other Bots", "One bot can then set timers, change the volume and send spoken messages in another room, where someone else may hear them or be disturbed.", "Add the Bot"],
  };
  const warned = (k) => !S || !S.view || S.view.warned.includes(k);
  function warn(k, yes, no) {
    const [t, text, ok] = WARN[k], [d, box] = dialog("vw-warn"), foot = el("div", "toolbar vw-foot"); let go = false;
    foot.append(btn("Not Now", () => d.close()), btn(ok, () => { go = true; d.close(); }, "primary"));
    box.append(el("h2", "", "⚠ " + t), el("p", "", text), foot);
    d.addEventListener("close", () => { if (go) { set({warned: [...S.view.warned, k]}); yes(); } else if (no) no(); });
    d.showModal();
  }
  window.viewWarn = warn;
  // caught on the way down, before the page's own handlers: held until the warning is accepted
  const hold = (e) => { e.stopImmediatePropagation(); e.preventDefault(); };
  document.addEventListener("change", (e) => {
    const t = e.target; if (!t.checked) return;
    const k = t.id === "mcOn" ? "mcp" : t.id === "pmOn" ? "allow" : t.getAttribute("aria-label") === "Buttons That Change the PC" ? "pc" : null;
    if (!k || warned(k)) return;
    hold(e); t.checked = false;
    warn(k, () => { t.checked = true; t.dispatchEvent(new Event("change", {bubbles: true})); });
  }, true);
  document.addEventListener("click", (e) => {
    const t = e.target.closest && e.target.closest("#haSave"); if (!t || warned("ha")) return;
    hold(e); warn("ha", () => t.click());
  }, true);
  document.addEventListener("submit", (e) => {
    const f = e.target; if (!f.classList.contains("pnew") || !f.closest("#btCard") || warned("bots")) return;
    hold(e); warn("bots", () => f.requestSubmit());
  }, true);
  // a first button that locks, restarts or shuts down the PC, however it was added: asked before it's saved
  const POWER = /"type":"(lock|restart|shutdown)"/, save = window.queueSave;
  window.queueSave = (change, delay) => {
    const p = change.pages || (change.desktop && change.desktop.pages) || (change.bot_pages && Object.values(change.bot_pages).map((o) => o.pages).filter(Boolean)[0]);
    if (!p || warned("pc") || !POWER.test(JSON.stringify(p)) || POWER.test(JSON.stringify([S.pages, S.desktop.pages, S.bot_pages]))) return save(change, delay);
    warn("pc", () => save(change, delay), () => load(false).catch(() => {}));
  };

  // ---- show and hide
  const note = el("div", "vw-note"); note.hidden = true; $("s-home").prepend(note);
  let asked = false;
  function inUse() {
    const g = (integ && integ.github) || {}, h = (integ && integ.home_assistant) || {}, p = S.permit || {}, set = Object.values(p.tools || {}).some((t) => t.set);
    const on = {cc: set, allow: set && p.on, github: !!g.login, mcp: S.mcp && S.mcp.on, ha: h.connected, nas: integ && integ.truenas && integ.truenas.connected, tail: integ && integ.tailscale && integ.tailscale.connected,
      nfc: S.nfc && S.nfc.on, routines: S.routines, idle: window.idleSet && idleSet(), links: S.links && S.links.on, taskgroups: S.tasks && S.tasks.any, alerts: S.bots && S.bots.alerts && S.bots.alerts.follow, who: S.bots && S.bots.answers, companions: S.desktop && S.desktop.companions && S.desktop.companions.list.length > 1, intercom: window.intercomOn && intercomOn()};
    return ALL.filter(([k]) => on[k] && hidden(k)).map(([, t]) => t);
  }
  function apply() {
    if (!S || !S.view) return;
    for (const [k] of ALL) document.body.classList.toggle("no-" + k, hidden(k));
    for (const b of seg.children) b.setAttribute("aria-pressed", String(b.dataset.m === (basic() ? "basic" : "advanced")));
    if (document.activeElement !== $("viewSel")) $("viewSel").value = basic() ? "basic" : "advanced";
    const x = $("viewExtras"), chosen = new Set(view().extras); x.hidden = !basic();
    const key = JSON.stringify(view().extras);
    if (basic() && x.dataset.k !== key) { x.dataset.k = key; ticks(x, chosen, () => { x.dataset.k = JSON.stringify([...chosen]); set({extras: [...chosen]}); }); }
    if (basic() && !asked && !integ) { asked = true; loadIntegrations().then(apply); }
    const on = inUse(); note.hidden = !on.length;
    const nk = on.join();
    if (on.length && note.dataset.k !== nk) {
      note.dataset.k = nk; note.textContent = "";
      const words = el("span"); words.append(el("b", "", on.length + (on.length === 1 ? " Advanced Feature Still On. " : " Advanced Features Still On. ")), on.join(", ") + (on.length === 1 ? " carries on working while it is hidden." : " carry on working while they are hidden."));
      note.append(words, btn("Show in Advanced", () => set({mode: "advanced"}), "small"));
    }
    // if what's on screen has just been hidden, go somewhere that isn't
    if (hidden("nfc") && document.body.dataset.tab === "nfc") showSection("home");
    if (hidden("routines") && document.body.dataset.tab === "routines") showSection("home");
    if (hidden("taskgroups") && document.body.dataset.tab === "taskgroups") showSection("home");
    if (hidden("idle") && pbOne()) setPbFor("bot");
    if (hidden("idle") && subNow("bots") === 1) subTab("bots", 0);
    if (hidden("links") && subNow("bots") === 2) subTab("bots", 0);
    if (hidden("intercom") && subNow("bots") === 4) subTab("bots", 0);
    if (hidden("mcp") && subNow("connect") === 2) subTab("connect", 0);
    if (hidden("companions") && document.body.classList.contains("on-companions")) subTab("companion", 1);
    if (hidden("alerts") && subNow("bots") === 3) subTab("bots", 0);
    if (window.igFilter) igFilter();
  }
  const all = renderAll;
  window.renderAll = () => { all(); apply(); };

  // ---- the Daily Planner: today's events and tasks down one line, under Calendar
  let today = [], done = [], span = 0; // 0 today, 1 tomorrow, 2 the next seven days
  const pad = (n) => String(n).padStart(2, "0"), iso = (d) => d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate());
  async function fetchToday() {
    const n = new Date(), from = new Date(n.getFullYear(), n.getMonth(), n.getDate() + (span === 1 ? 1 : 0)), next = new Date(n.getFullYear(), n.getMonth(), n.getDate() + [1, 2, 7][span]);
    try { today = (await api("/api/calendar?from=" + iso(from) + "&to=" + iso(next))).items; } catch (e) { say("plMsg", String(e.message || e)); }
    planner();
  }
  function planner() {
    if (document.body.dataset.tab !== "calendar") return;
    const now = new Date(), first = new Date(now.getFullYear(), now.getMonth(), now.getDate() + (span === 1 ? 1 : 0)), d = iso(first), at = iso(now) + "T" + pad(now.getHours()) + ":" + pad(now.getMinutes()), day = (integ && integ.day) || {}, rows = [];
    for (const b of $("plWhen").children) b.setAttribute("aria-pressed", String(+b.dataset.v === span));
    $("plNew").hidden = $("plAdd").hidden = span > 0;
    $("plTitle").textContent = span === 2 ? "The Next Seven Days" : first.toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"});
    for (const i of today) {
      if (i.kind === "alarm" && i.off) continue;
      const time = i.all_day || i.start.slice(0, 10) < d ? "" : i.start.slice(11, 16), task = i.kind === "reminder" || i.kind === "deadline" && !!i.task;
      rows.push({time, title: i.title, task, done: i.kind === "deadline" && i.off, day: i.start.slice(0, 10) < d ? d : i.start.slice(0, 10), key: i.kind + i.id + (i.task || ""), from: i.start, note: {linked: "Calendar", event: "Your event", alarm: "Alarm", reminder: "Reminder", special: "Special day", deadline: "Due"}[i.kind],
        tick: task ? () => i.kind === "reminder" ? api("/api/day/remind", {done: i.id}) : api("/api/notes", {op: "tick", id: i.id, task: i.task, done: true}) : null});
    }
    if (span !== 1) for (const r of day.reminders || []) if (!r.when) rows.push({time: "", day: d, title: r.text, task: true, key: "reminder" + r.id, note: "Reminder", tick: () => api("/api/day/remind", {done: r.id})});
    // ticked here today: kept, struck through, after the bridge has let go of it
    if (span !== 1) for (const r of done) if (r.day === d && !rows.some((x) => x.key === r.key)) rows.push(r);
    rows.sort((a, b) => a.day.localeCompare(b.day) || (a.time || "").localeCompare(b.time || ""));
    const next = rows.find((r) => !r.task && r.time && r.from >= at), left = rows.filter((r) => r.task && !r.done).length, events = rows.filter((r) => !r.task).length;
    const stats = $("plStats"); stats.textContent = "";
    for (const t of [span ? "" : day.weather, events + (events === 1 ? " event" : " events"), left + (left === 1 ? " task left" : " tasks left")]) if (t) stats.append(el("span", "", t));
    const list = $("plList"); list.textContent = "";
    if (!rows.length) list.append(el("p", "hint", span ? "Nothing on " + (span === 1 ? "tomorrow." : "this week.") : "Nothing on today. Add a task below."));
    let head = "";
    for (const r of rows) {
      if (span === 2 && r.day !== head) { head = r.day; list.append(el("h3", "", new Date(r.day + "T12:00").toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"}))); }
      const row = el("div", "pl-row" + (r.done ? " done" : "")), card = el(r.task ? "label" : "div", "pl-card" + (r === next ? " next" : ""));
      if (r.task) { const c = el("input"); c.type = "checkbox"; c.checked = !!r.done; c.disabled = !!r.done;
        c.onchange = async () => { try { await r.tick(); done.push({...r, done: true, day: d}); await loadIntegrations(); await fetchToday(); } catch (e) { c.checked = false; say("plMsg", String(e.message || e)); } };
        card.append(c); }
      let small = r.note;
      if (r === next && r.day === iso(now)) { const [h, m] = r.time.split(":"), mins = h * 60 + +m - now.getHours() * 60 - now.getMinutes(); small = mins < 1 ? "Now" : mins < 60 ? "Next, in " + mins + (mins === 1 ? " minute" : " minutes") : "Next"; }
      card.append(el("span", "t", r.title), el("small", "", small));
      row.append(el("time", "", r.time || (r.task ? "Any time" : "All day")), el("u"), card); list.append(row);
    }
  }
  async function addTask() {
    const text = $("plWhat").value.trim(); if (!text) return $("plWhat").focus();
    try { await api("/api/day/remind", {text}); $("plWhat").value = ""; say("plMsg", ""); await loadIntegrations(); planner(); } catch (e) { say("plMsg", String(e.message || e)); }
  }
  for (const b of $("plWhen").children) b.onclick = () => { span = +b.dataset.v; fetchToday(); };
  $("plSave").onclick = addTask; $("plWhat").onkeydown = (e) => { if (e.key === "Enter") addTask(); };
  $("plAdd").onclick = () => { $("plWhat").scrollIntoView({block: "nearest"}); $("plWhat").focus(); };
  const cal = window.loadCalendar; window.loadCalendar = async () => { await cal(); await fetchToday(); };
  const drawn = renderIntegrations; window.renderIntegrations = () => { drawn(); planner(); apply(); };
  setInterval(() => { if (document.body.dataset.tab === "calendar" && !$("calPlan").classList.contains("sub-off")) fetchToday(); }, 60000);
  apply();
})();
