// DeskBudai app: drop-down tabs. Each tab in the panel opens to its own sub-tabs, and a sub-tab
// shows only its cards. Runs after layout.js and uses its globals.
(() => {
  const q = (sel) => document.querySelector(sel);
  // cards: the ids a sub-tab shows. press: a control already on the page that does the choosing.
  const chip = (v) => () => q('#s-integrations .igchip[data-v="' + v + '"]');
  const who = (n) => () => $("pbWho").querySelectorAll("button")[n];
  const SUBS = {
    bots: [["My bots", {cards: ["btMine"]}], ["Idle screens", {cards: ["btIdle"]}], ["Linked screens", {cards: ["btLinks"]}], ["Alerts", {cards: ["btAlerts"]}], ["Intercom", {cards: ["btIntercom"]}]],
    pb: [["The bot", {press: who(0)}], ["Windows Companion", {press: who(1)}], ["Keyboard mode", {press: who(0)}]],
    calendar: [["Month", {cards: ["calCard"]}], ["Daily planner", {cards: ["calPlan", "orgMore", "inDay"]}], ["Focus and breaks", {cards: ["inFocus", "inMeeting", "inBreaks"]}], ["Linked calendars", {cards: ["calLinks"]}], ["Alarms", {cards: ["calAlarmsBox"]}], ["Reminders", {cards: ["calRem"]}], ["Special days", {cards: ["calDays"]}], ["Morning briefing", {cards: ["calBrief"]}], ["Quiet hours", {cards: ["vQuiet"]}]],
    notes: [["Lists", {kind: "list"}], ["Notes", {kind: "note"}], ["Stickies", {kind: "sticky"}]],
    nfc: [["My tags", {nfc: 0}], ["Read and write", {nfc: 1}]],
    appearance: [["Name and face", {cards: ["apName", "apStyle", "apEyes"]}], ["Screen and sleep", {cards: ["apScreen"]}], ["Idle animations", {cards: ["apIdle"]}], ["Celebrations", {cards: ["apParty"]}], ["Motion and touch", {cards: ["apMotion", "apTapTest"]}]],
    voice: [["Sound desk", {cards: ["soundDesk"]}], ["Names and voices", {cards: ["nvAt", "vWake", "vSay", "vWho"]}], ["Voice commands", {cards: ["vCmd", "vStt"]}], ["Notification sounds", {cards: ["lsBox"]}]],
    connect: [["Bots and Wi-Fi", {cards: ["cnBots"]}], ["Allowed devices", {cards: ["cnAllow"]}], ["Claude control", {cards: ["inMcp"]}]],
    aiusage: [["Platform and connection", {cards: ["auPlat", "auWhich"]}], ["Model and effort", {cards: ["auModel"]}], ["Ask All AIs", {cards: ["auAsk"]}], ["Usage", {cards: ["auUse"]}], ["What bots may do", {cards: ["auMay", "auCant"]}]],
    companion: [["Companions", {cards: ["wcLead", "wcMany"]}], ["Size and position", {cards: ["wcFor", "wcTop", "wcWindow"]}], ["Pages and appearance", {cards: ["wcFor", "wcTop", "auPics", "wcPages", "wcLook"]}], ["Animations", {cards: ["wcFor", "wcTop", "anAll"]}], ["Link and help", {cards: ["wcFor", "wcTop", "wcBot", "wcHow"]}]],
    integrations: [["Everyday", {press: chip("ig1")}], ["Music and creative", {press: chip("ig2")}], ["Calls and work", {press: chip("ig3")}], ["Home and network", {press: chip("ig4")}]],
    device: [["Updates", {cards: ["devUpd"]}], ["Maintenance", {cards: ["devMore"]}], ["Security posture", {cards: ["devSec"]}], ["App settings", {cards: ["devApp", "devStudio", "devUse"]}], ["Setup and connection", {cards: ["devHelp", "devConn"]}], ["Profiles", {cards: ["devProf"]}], ["Backup and restore", {cards: ["devBackup"]}], ["Downloads", {cards: ["devDown"]}]],
  };
  // these tabs show everything themselves (chosen: -1), and each sub-tab one kind
  const WHOLE = {notes: {kind: ""}, integrations: {press: chip("all")}};
  // The panel on the left. Each heading opens to its entries: [name, page, sub-tab of that page], and an entry with a list
  // of the page's sub-tabs has those as buttons at the top of the page. A heading that isn't here is a page with its own.
  const MENU = {
    bots: [["My bots", "bots", 0], ["Screen and sleep", "appearance", 1], ["Idle screens", "bots", 1], ["Idle animations", "appearance", 2], ["Celebrations", "appearance", 3], ["Motion and touch", "appearance", 4], ["Alerts", "bots", 3]],
    links: [["Linked screens", "bots", 2]],
    intercom: [["Intercom", "bots", 4]],
    nfc: [["NFC tags", "nfc", 0, [0, 1]]],
    connect: [["Bots and Wi-Fi", "connect", 0], ["Allowed devices", "connect", 1]],
    organiser: [["Morning briefing", "calendar", 7], ["Daily planner", "calendar", 1], ["Calendar", "calendar", 0, [0, 3, 4, 5, 6]], ["Notes and lists", "notes", -1, [-1, 0, 1, 2]], ["Focus and breaks", "calendar", 2], ["Quiet hours", "calendar", 8]],
  };
  for (const id in SUBS) if (!["bots", "appearance", "calendar", "notes", "nfc", "connect"].includes(id)) MENU[id] = SUBS[id].map(([name], n) => [name, id, n]);
  MENU.device.splice(1, 0, MENU.device.pop()); // (Downloads, after Updates)
  MENU.aiusage.push(["Claude control", "connect", 2]);
  MENU.aiusage.push(...MENU.aiusage.splice(MENU.aiusage.findIndex((e) => e[0] === "What bots may do"), 1)); // (it goes last)
  const ALONE = ["links", "intercom", "nfc"]; // one page, so nothing to open
  // pages that have moved: a link to the old place goes to the new one
  const MOVED = {"voice:4": ["calendar", 8]};
  for (const n of [5, 6, 7]) MOVED["companion:" + n] = ["companion", n === 5 ? 4 : 3];
  // what each page is called, and the line under that. (Notes and Pages and Buttons see to their own; a new one that
  // isn't here goes by its name in the menu, never by the page before it.)
  const TITLES = {
    "aiusage:0": ["Platform and Connection", "Every AI in one place. Press one to set it up, test it, or see what it costs."], "aiusage:1": ["Model and Effort", "Which model each AI uses, and how hard it thinks."], "aiusage:2": ["Ask All AIs", "One question to every AI you have connected."], "aiusage:3": ["Usage", "How much of each AI's plan is used, and when it resets."], "aiusage:4": ["What Bots May Do", "One place for every permission. Bots ask in chat when they need one."],
    "companion:1": ["Size and Position", "How big the Companion is, and where it sits on your desktop."], "companion:2": ["Pages and Appearance", "What it shows, and how it looks."], "companion:3": ["Animations", "Everything your Companions play, in one place."], "companion:4": ["Link and Help", "Its link to the bot, and how to use it."],
    "integrations:0": ["Everyday", "The weather, and what your bot says about it."], "integrations:1": ["Music and Creative", "What's playing, and the programs you make things with."], "integrations:2": ["Calls and Work", "Calls, code and what needs you."], "integrations:3": ["Home and Network", "Your home, your server and your private network."],
    "device:7": ["Downloads", "Everything DeskBudai is downloading, unpacking or installing on this PC."], "device:0": ["Updates", "New versions of the app and the bot's firmware."], "device:1": ["Maintenance", "Repairs, the log and Advanced Tools."], "device:2": ["Security Posture", "How well protected DeskBudai is on this PC."], "device:3": ["App Settings", "How this app looks, starts and behaves."], "device:4": ["Setup and Connection", "Set up a bot, and its Wi-Fi and link to this PC."], "device:5": ["Profiles", "Different people, each with their own settings and bot. One is in use at a time."], "device:6": ["Backup and Restore", "Keep a copy of your setup, and put it back after a new PC or a mistake."],
    "nfc:0": ["NFC Tags", "Put a tag on a reader on this PC and DeskBudai does what you chose for it."], "nfc:1": ["Read and Write", "See what is on a tag, or put something on one."],
    "bots:0": ["Bots", "Each bot has its own look and settings."], "bots:1": ["Idle Screens", "Each bot returns to its idle screen when nobody has touched it for a while."], "bots:2": ["Linked Screens", "Move what is on one screen to another: between your bots and your PC."],
    "bots:3": ["Alerts", "Which bots tell you things."], "bots:4": ["Intercom", "Announce to the house, and send messages and voice notes to people you have paired with."],
    "appearance:1": ["Screen and Sleep", "The screen's brightness, and when it goes dark."], "appearance:2": ["Idle Animations", "What your bots do by themselves, and how often."], "appearance:3": ["Celebrations", "Confetti for things that go well."], "appearance:4": ["Motion and Touch", "What happens when a bot is moved, tapped or held."],
    "calendar:1": ["Organiser", "Your day, calendar, notes and focus timer together."], "calendar:2": ["Focus and Breaks", "Focus sessions, meetings and break reminders."], "calendar:3": ["Linked Calendars", "Google, Outlook, iCloud and other calendars, by their private link."], "calendar:4": ["Alarms", "Once, or on the days you choose."], "calendar:5": ["Reminders", "Things to be told about, at a time or not."], "calendar:6": ["Special Days", "Birthdays and other dates to remember."], "calendar:8": ["Quiet Hours", "One switch and one timetable for Intercom, alerts and sounds."], "calendar:7": ["Morning Briefing", "Choose what each one tells you in the morning, and in what order. Drag to reorder."], "calendar:0": ["Calendar", "Everything from your linked calendars, with events, alarms and reminders of your own."],
    "voice:0": ["Sound", "Pick a device, then set it up."], "voice:1": ["Names and Voices", "Each bot and Companion can have its own wake word, how to say it, and voice."], "voice:2": ["Voice Commands", "What you can do by talking, and what turns your voice into words."], "voice:3": ["Notification Sounds", "Pick which sound plays, and add your own."],
    "connect:0": ["Connectivity", "Your bots, their Wi-Fi, and what may connect to DeskBudai."], "connect:1": ["Allowed Devices", "Only devices you set up here may connect. Anything else is blocked and you are told."], "connect:2": ["Claude Control", "Let Claude show messages and faces on your bot, and speak."],
  };

  const FIRST = {}, OWN = ["notes", "pb"]; // (as the page came: for when it's showing everything)
  for (const id in SUBS) { const s = $("s-" + id); FIRST[id] = [s.querySelector(":scope > h1").textContent, s.querySelector(":scope > .lead").textContent]; }
  const heading = (id, n) => OWN.includes(id) ? null : n < 0 ? FIRST[id] : TITLES[id + ":" + n] || [titleCase(SUBS[id][n][0]), FIRST[id][1]];

  const nav = q("nav"), groups = {};
  let open = "", tab = "home", sub = false;
  const chosen = {}, last = {organiser: ["calendar", 1], bots: ["bots", 0]}, rows = {};
  for (const id in SUBS) chosen[id] = WHOLE[id] ? -1 : 0;
  chosen.appearance = 1; chosen.calendar = 1;
  const fits = (e, page, view) => e[1] === page && (e[3] ? e[3].includes(view) : e[2] === view);
  /** Where in the panel what's showing is: [its heading, which entry]. */
  function place() {
    if (!SUBS[tab]) return [tab, -1];
    for (const id in MENU) { const n = MENU[id].findIndex((e) => fits(e, tab, chosen[tab])); if (n >= 0) return [id, n]; }
    return [tab, -1]; // (a page that's showing everything it has)
  }
  let moved = "";
  function go(page, view) {
    chosen[page] = view; moved = "";
    if (tab !== page) { sub = true; showSection(page); sub = false; } else apply(true);
  }
  for (const [id, entries] of Object.entries(MENU)) {
    if (ALONE.includes(id)) continue;
    const head = nav.querySelector('[data-s="' + id + '"]'), box = document.createElement("div"), inner = document.createElement("div");
    box.className = "subs"; box.id = "subs-" + id; box.inert = true; box.append(inner);
    entries.forEach(([name, page, view], n) => {
      const b = document.createElement("button"); b.type = "button"; b.textContent = titleCase(name); b.style.setProperty("--n", n); b.dataset.e = page + ":" + view;
      // (back where you were in it, if it has more than one)
      b.onclick = () => { const e = entries[n]; go(page, e[3] && e[3].includes(chosen[page]) && place()[0] !== id ? chosen[page] : view); };
      inner.append(b);
    });
    head.after(box); head.classList.add("has-subs"); head.setAttribute("aria-controls", box.id);
    groups[id] = {head, box};
  }
  // the buttons at the top of a page with more than one
  for (const e of Object.values(MENU).flat().filter((e) => e[3])) {
    const [, page, , views] = e, r = document.createElement("div"); r.className = "chips lv3"; r.id = "lv3-" + page; r.setAttribute("role", "group"); r.setAttribute("aria-label", titleCase(e[0]));
    for (const v of views) { const b = document.createElement("button"); b.type = "button"; b.className = "chip"; b.dataset.v = v; b.textContent = v < 0 ? "Everything" : titleCase(SUBS[page][v][0]); b.onclick = () => go(page, v); r.append(b); }
    $("s-" + page).querySelector(".lead").after(r); rows[page] = [r, views];
  }

  function unfold(id) {
    open = id;
    for (const [k, {head, box}] of Object.entries(groups)) {
      const is = k === id;
      box.classList.toggle("open", is); box.inert = !is; head.classList.toggle("open", is);
      head.setAttribute("aria-expanded", String(is));
    }
    // the panel may need to scroll for the last tabs' sub-tabs to be seen
    if (groups[id]) setTimeout(() => groups[id].box.scrollIntoView({block: "nearest", behavior: "smooth"}), 260);
  }

  /** The panel, the title and the buttons at the top say what's showing. */
  let marked = "";
  function mark() {
    const [id, n] = place(), view = chosen[tab];
    for (const b of nav.querySelectorAll("button[data-s]")) b.dataset.s === id ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current");
    for (const g in groups) [...groups[g].box.firstChild.children].forEach((b, i) => g === id && i === n ? b.setAttribute("aria-current", "true") : b.removeAttribute("aria-current"));
    if (MENU[id]) last[id] = [tab, view];
    const t = SUBS[tab] && heading(tab, view), s = $("s-" + tab);
    if (t) { s.querySelector(":scope > h1").textContent = t[0]; s.querySelector(":scope > .lead").textContent = t[1]; }
    if (rows[tab]) { const [r, views] = rows[tab]; r.hidden = !views.includes(view); for (const b of r.children) b.setAttribute("aria-pressed", String(+b.dataset.v === view)); }
    if (marked !== id) { marked = id; unfold(groups[id] ? id : ""); }
    preview(); remember();
  }
  // Back and Forward (the buttons on the side of a mouse, Alt with the arrows) go through the pages that were open: each is
  // a step in the window's own history. (A moment later, as getting to a page can take a few changes.)
  let step = 0, how = "replaceState";
  function remember() {
    clearTimeout(step);
    step = setTimeout(() => {
      const at = {page: tab, view: SUBS[tab] ? chosen[tab] : 0}, was = history.state;
      if (how === "replaceState" || !was || was.page !== at.page || was.view !== at.view) history[how](at, "");
      how = "pushState";
    });
  }
  window.addEventListener("popstate", (e) => {
    const at = e.state;
    if (!at || !$("s-" + at.page)) return;
    how = "replaceState"; // (it's a step that is there already, even if it opens as something else now)
    if (SUBS[at.page]) go(at.page, at.view); else showSection(at.page);
    remember();
  });
  // The preview on the right is only beside what changes how a bot or the Companion looks
  const LOOKS = ["bots:1", "appearance:1", "appearance:2", "appearance:3", "appearance:4", "companion:2", "companion:3"];
  const narrow = matchMedia("(max-width: 1100px)"), phone = matchMedia("(max-width: 900px)");
  narrow.onchange = phone.onchange = () => preview();
  function preview() {
    // (the Animations page is long and wide: in a narrow window it has the room to itself. On a phone every page does)
    const v = tab + ":" + chosen[tab], on = !phone.matches && (LOOKS.includes(v) && !(v === "companion:3" && narrow.matches) || v === "bots:0" && !!window.botLook && botLook() != null);
    if (on !== document.body.classList.contains("pv")) document.body.classList.toggle("pv", on);
  }
  window.pvShow = () => { preview(); drawPreview(); };

  /** Show the chosen sub-tab of the tab that's open. */
  function apply(animate) {
    for (const e of document.querySelectorAll(".sub-off, .sub-in")) e.classList.remove("sub-off", "sub-in");
    document.body.classList.toggle("on-kb", tab === "pb" && chosen.pb === 2);
    if (!chosen.companion && document.body.classList.contains("no-companions")) chosen.companion = 1;
    document.body.classList.toggle("on-companions", tab === "companion" && !chosen.companion);
    if (!SUBS[tab]) return mark();
    const pick = chosen[tab] < 0 ? WHOLE[tab] : SUBS[tab][chosen[tab]][1];
    if (pick.cards) {
      for (const [, s] of SUBS[tab]) for (const c of s.cards) if ($(c) && !pick.cards.includes(c)) $(c).classList.add("sub-off");
      for (const c of pick.cards) { const e = $(c); if (!e) continue; if (e.tagName === "DETAILS" && c !== "inDay" && c !== "inBreaks" && c !== "inMeeting") e.open = true; if (animate) { void e.offsetWidth; e.classList.add("sub-in"); } }
    }
    const b = pick.press && pick.press();
    // (only if it isn't chosen already: the pages' own switch comes back through here)
    if (b && b.getAttribute("aria-pressed") !== "true") b.click();
    if (pick.kind != null) window.notesKind(pick.kind);
    if (pick.nfc != null) window.nfcShow(pick.nfc);
    mark();
    if (tab === "companion") window.companionsDraw(true);
    // (the message animations come with Intercom's state)
    if (tab === "companion" && chosen.companion === 3) { window.loadIntercom(); window.animationsDraw(); }
    window.eveningsShown();
    if (animate) q("main").scrollTop = 0;
  }

  /** The page's own controls do the same choosing, so the panel follows them. */
  function follow() {
    if (tab === "pb" && chosen.pb !== 2) chosen.pb = who(1)().getAttribute("aria-pressed") === "true" ? 1 : 0;
    if (tab === "integrations") chosen.integrations = SUBS.integrations.findIndex(([, s]) => s.press() && s.press().getAttribute("aria-pressed") === "true");
    if (SUBS[tab]) mark();
  }
  q("main").addEventListener("click", follow);

  const show = showSection;
  window.showSection = (s) => {
    const before = tab;
    if (moved && !sub && MOVED[moved] && s === moved.split(":")[0]) s = MOVED[moved][0];
    moved = ""; show(s);
    tab = document.body.dataset.tab;
    // the log and the bridge's tools are under Advanced tools, wherever the link came from
    if (s === "build") chosen.device = 1;
    // a link from elsewhere is to the pages themselves
    if (tab !== before && !sub && chosen.pb === 2) chosen.pb = 0;
    apply(tab !== before);
    if (window.DV) { drawOverview(true); drawSound(true); drawConnect(true); drawOrg(); }
  };
  // a tab that's already showing folds its sub-tabs away, or brings them back
  for (const b of nav.querySelectorAll("button[data-s]")) b.onclick = () => {
    const s = b.dataset.s, here = place()[0] === s;
    if (WHOLE[s]) {
      const back = $("igBack"), viewing = s === "integrations" && !back.hidden, was = chosen[s] >= 0 || viewing;
      if (viewing) back.click(); // (which has the panel follow the page, so the choice comes after)
      chosen[s] = -1;
      if (here && was) { if (open !== s) unfold(s); return apply(true); }
    }
    if (here && groups[s]) return unfold(open === s ? "" : s);
    if (!MENU[s] || SUBS[s] && MENU[s][0][1] === s && !last[s]) return showSection(s);
    // where you were in it, unless Basic hides that
    const [page, view] = last[s] || MENU[s][0].slice(1, 3), e = MENU[s].findIndex((x) => fits(x, page, view)), entry = groups[s] && groups[s].box.firstChild.children[e];
    if (entry && getComputedStyle(entry).display === "none") go(MENU[s][0][1], MENU[s][0][2]); else go(page, view);
  };
  // the update badge and the calendar's edit buttons lead to a card another sub-tab may be hiding
  $("updBadge").addEventListener("click", () => { chosen.device = 0; apply(false); $("devUpd").open = true; });
  new MutationObserver(() => { if (!$("calForm").hidden && chosen.calendar) { chosen.calendar = 0; apply(false); } }).observe($("calForm"), {attributes: true, attributeFilter: ["hidden"]});
  window.subFlag = (page, n, on) => { const b = nav.querySelector('.subs [data-e="' + page + ":" + n + '"]'); if (b) b.classList.toggle("flag", on); };
  window.subMap = {SUBS, MENU}; // (search.js looks through these)
  /** What is chosen in a tab. (On the way in, the cards of the one before are still showing.) */
  window.subNow = (id) => tab === id ? chosen[id] : -1;
  window.subTab = (id, n) => { const to = MOVED[id + ":" + n]; moved = to ? id + ":" + n : ""; if (to) [id, n] = to; chosen[id] = n; if (tab === id) apply(false); };

  // the drop-down styles hang on this; then show whatever tab is up
  nav.classList.add("drop");
  apply(false);
})();
