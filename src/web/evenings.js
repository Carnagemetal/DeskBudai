// DeskBudai app: Quiet Hours and the Morning Briefing (under Organiser) and Backup and Restore (under Settings and
// Updates). The rules are the bridge's: src/quiet.rs, day.rs and backup.rs. Runs after links.js, before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, on, cls) => { const b = el("button", "btn" + (cls ? " " + cls : ""), text); b.type = "button"; b.dataset.k = text; b.onclick = on; return b; };
  const words = (t, s) => { const w = el("div", "what", el("b", "", t)); if (s) w.append(el("small", "", s)); return w; };
  const line = (t, s, ...ctl) => el("div", "line", words(t, s), ...ctl);
  const card = (t, ...kids) => el("div", "card", el("h2", "", t), ...kids);
  const input = (type, label, value, then) => { const i = el("input"); i.type = type; i.setAttribute("aria-label", label); i.dataset.k = label; i[type === "checkbox" ? "checked" : "value"] = value; if (then) i.onchange = () => then(type === "checkbox" ? i.checked : i.value); return i; };
  const sw = (label, on, then) => el("label", "switch", input("checkbox", label, on, then), el("span"));
  const tick = (t, s, on, then) => { const l = el("label", "ev-tk", input("checkbox", t, on, then), el("span", "", el("b", "", t))); if (s) l.lastChild.append(el("small", "", s)); return l; };
  const pick = (label, list, value, then) => { const s = el("select"); s.setAttribute("aria-label", label); s.dataset.k = label; for (const [v, t] of list) { const o = el("option", "", t); o.value = v; s.append(o); } s.value = value; s.onchange = () => then(s.value); return s; };
  const at = (into, id) => { const e = el("div", "ev"); e.id = id; $(into).append(e); return e; };
  /** Draw `box` afresh and keep the place of whoever is using it. */
  function put(box, kids) {
    const k = box.contains(document.activeElement) && document.activeElement.dataset.k;
    box.replaceChildren(...kids);
    const f = k && [...box.querySelectorAll("[data-k]")].find((x) => x.dataset.k === k); if (f) f.focus({preventScroll: true});
  }
  const typing = (box) => box.contains(document.activeElement) && /^(time|text|password|range)$/.test(document.activeElement.type);
  const bots = () => ((S.bots || {}).list || []).filter((b) => !b.blocked), desks = () => ((S.desktop || {}).companions || {}).list || [];
  const nameOf = (b) => b.name || b.room || "The Bot";

  // ------------------------------------------------------------ Quiet Hours ---
  const qBox = at("s-calendar", "vQuiet"), DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
  const setQ = (ch) => { Object.assign(S.quiet, ch); queueSave({quiet: ch}, 0); drawQ(true); };
  let wrong = "";
  async function now(b) { wrong = ""; try { S.quiet = (await api("/api/quiet", b)).quiet; } catch (e) { wrong = e.message; } drawQ(true); }
  function until(t) {
    const d = new Date(t * 1000), h = d.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"});
    return d.toDateString() === new Date().toDateString() || d - Date.now() < 864e5 ? h : DAYS[(d.getDay() + 6) % 7] + " " + h;
  }
  function drawQ(force) {
    const q = S.quiet; if (!q) return;
    const sig = JSON.stringify([q, bots().map((b) => [b.id, b.name, b.room]), desks().map((c) => [c.id, c.name])]);
    if (!force && (qBox.dataset.for === sig || typing(qBox))) return;
    qBox.dataset.for = sig;
    const time = (label, k, off) => { const i = input("time", label, q[k], (v) => v && setQ({[k]: v})); i.disabled = off; return i; };
    const days = el("div", "ev-days"); days.setAttribute("role", "group"); days.setAttribute("aria-label", "Nights");
    DAYS.forEach((d, n) => { const b = btn(d.slice(0, 3), () => setQ({days: q.days.map((x, i) => i === n ? !x : x)}), "small"); b.setAttribute("aria-pressed", String(q.days[n])); b.setAttribute("aria-label", d); days.append(b); });
    const T = (k, t, s) => tick(t, s, q[k], (v) => setQ({[k]: v}));
    const pill = el("span", "pill" + (q.ends ? " ok" : ""), q.ends ? "On Now" : q.on ? "Waiting" : "Off");
    const vol = input("range", "Volume for what gets through", q.volume), pct = el("b", "ev-pct", q.volume + "%");
    vol.min = 5; vol.max = 100; vol.step = 5; vol.value = q.volume; vol.oninput = () => { pct.textContent = vol.value + "%"; }; vol.onchange = () => setQ({volume: +vol.value});
    const who = (id, name, what) => tick(name, what, !q.off.includes(id), (v) => setQ({off: v ? q.off.filter((x) => x !== id) : [...q.off, id]}));
    put(qBox, [
      card("Schedule",
        line("Quiet Hours", q.ends ? "On now until " + until(q.ends) + "." : "Every night, by the times below.", pill, sw("Quiet Hours", q.on, (v) => setQ({on: v}))),
        line("Every Night", "From and until.", el("div", "ev-t", time("From", "from"), time("Until", "until"))),
        line("Different Times at Weekends", "Friday and Saturday nights.", el("div", "ev-t", time("From, at weekends", "wfrom", !q.weekend), time("Until, at weekends", "wuntil", !q.weekend), sw("Different times at weekends", q.weekend, (v) => setQ({weekend: v})))),
        line("Days", "The night that begins on each.", days),
        line("Quiet Right Now", "Or say “quiet for an hour”.", el("div", "ev-t", ...(q.ends ? [btn("End It Now", () => now({do: "stop"}))] : [btn("For 1 Hour", () => now({do: "for", mins: 60})), btn("Until Morning", () => now({do: "morning"}))]))), ...(wrong ? [el("p", "err", wrong)] : [])),
      el("div", "ev-two",
        card("Goes Quiet", T("intercom", "Intercom", "Announcements, messages and voice notes are held. No chime, nothing read out."), T("alerts", "Alerts and Reminders", "Shown on screen without a sound."), T("sounds", "Beeps and Notification Sounds", "Hello, goodbye, sent and error sounds."),
          T("party", "Celebrations", "Wait until morning."), T("briefing", "Morning Briefing", "Waits until quiet hours end."), T("updates", "Automatic Bot Updates", "Uses these hours instead of its own on the Bots tab.")),
        card("Still Gets Through", T("alarms", "Alarms and Timers", "Ones you set yourself still ring."), T("answers", "Answers When You Ask", "If you speak to it, it speaks back, quietly."), T("urgent", "Urgent Intercom Alerts", "From people you paired with."),
          line("Volume for What Gets Through", "The most it may be. Quieter ones stay as they are.", el("div", "ev-t", vol, pct)))),
      card("Which Devices", el("p", "hint", "Untick one to leave it out."), ...bots().map((b) => who(b.id, nameOf(b), b.name && b.room ? b.room + ", desk bot" : "Desk bot")), ...desks().map((c) => who(c.id, c.name || "Windows Companion", "Windows Companion")),
        line("Dim the Bot Screens Too", "A quarter of the usual brightness until it is over.", sw("Dim the bot screens too", q.dim, (v) => setQ({dim: v}))))]);
  }

  // --------------------------------------------------------- Morning Briefing ---
  const bBox = at("s-calendar", "calBrief");
  const PARTS = {
    greeting: ["Greeting", () => "“" + (heard.hello || "Good morning.") + "”"], weather: ["Weather Now and High", "Temperature and sky."], rain: ["Rain or Snow", "Only when the chance is 40% or more."], calendar: ["Calendar", ""],
    special: ["Special Days", "Birthdays and other dates."], reminders: ["Reminders", "Today’s, and ones with no time."], deadlines: ["Deadlines", "Due today or overdue, from your notes."], alarms: ["Alarms", "The next one you have set."],
    intercom: ["Intercom Messages", "How many are waiting, not what they say."], line: ["Your Own Line", ""],
  };
  let heard = {}, hearOn = "", hearing = false, moving = false, saying = "";
  const B = () => S.day.brief;
  async function preview() { try { heard = await api("/api/day/brief"); } catch (e) { return; } drawB(true); }
  let soon = 0;
  const setB = (ch) => { Object.assign(B(), ch); queueSave({day: {brief: ch}}, 0); drawB(true); clearTimeout(soon); soon = setTimeout(preview, 500); };
  function grip(row, p) {
    const g = el("button", "ev-grip", "⠿"); g.type = "button"; g.dataset.k = "grip" + p; g.title = "Drag, or use the arrow keys"; g.setAttribute("aria-label", "Move " + PARTS[p][0]);
    g.onkeydown = (e) => {
      const l = [...B().order], i = l.indexOf(p), to = i + ({ArrowUp: -1, ArrowDown: 1}[e.key] || 0);
      if (to === i || to < 0 || to >= l.length) return;
      e.preventDefault(); l.splice(i, 1); l.splice(to, 0, p); setB({order: l});
    };
    g.onpointerdown = (e) => {
      if (e.button) return;
      g.focus(); moving = true; addEventListener("pointerup", () => setTimeout(() => { moving = false; }, 0), {once: true, capture: true});
      drag.hold(e, row, () => [...row.parentElement.querySelectorAll(".ev-row[data-p]")], (from, to) => { const l = [...B().order]; l.splice(to, 0, l.splice(from, 1)[0]); moving = false; setB({order: l}); }, () => { moving = false; });
    };
    return g;
  }
  function drawB(force) {
    if (!S.day || !S.day.brief || moving) return;
    const b = B(), sig = JSON.stringify([b, S.day.morning, heard, bots().map((x) => [x.id, x.name, x.connected]), desks()]);
    if (!force && (bBox.dataset.for === sig || typing(bBox))) return;
    if (force && typing(bBox) && document.activeElement.type === "text") return;
    bBox.dataset.for = sig;
    const row = (p) => {
      const [t, s] = PARTS[p], r = el("div", "ev-row"), w = el("div", "ev-w", el("b", "", t)); r.dataset.p = p;
      if (p === "calendar") w.append(el("small", "", "How much: ", pick("How much of the calendar", [["every", "Every Event"], ["first", "The First One"], ["count", "Only How Many"]], b.cal, (v) => setB({cal: v}))));
      else if (p === "line") { const i = input("text", "Your own line", b.line, (v) => setB({line: v})); i.maxLength = 160; i.placeholder = "Take your tablets."; w.append(i); }
      else w.append(el("small", "", typeof s === "function" ? s() : s));
      const c = (k, who) => input("checkbox", t + ", " + who, b[k].includes(p), (v) => setB({[k]: v ? [...b[k], p] : b[k].filter((x) => x !== p)}));
      r.append(grip(r, p), w, c("bot", "bot"), c("desk", "Companion")); return r;
    };
    const top = el("div", "ev-row ev-top", el("span"), el("span", "", "Read in This Order"), el("span", "", "Bot"), el("span", "", "Companion"));
    const ons = [...bots().filter((x) => x.connected).map((x) => [x.id, nameOf(x) + ", desk bot"]), ...((S.desktop || {}).connected ? [["desk", "Windows Companion"]] : [])];
    if (!ons.some(([id]) => id === hearOn)) hearOn = ons.length ? ons[0][0] : "";
    const text = hearOn === "desk" ? heard.desk : heard.bot, say = btn(hearing ? "Saying It…" : "Hear It", async () => {
      hearing = true; saying = ""; drawB(true);
      try { await api("/api/day/brief", {on: hearOn}); } catch (e) { saying = e.message; }
      hearing = false; drawB(true);
    }, "primary"); say.dataset.k = "hear"; say.disabled = hearing || !hearOn;
    const time = input("time", "At", b.at, (v) => v && setB({at: v})); time.disabled = !b.timed;
    put(bBox, [
      card("What Is in It", top, el("div", "ev-rows", ...b.order.map(row))),
      el("div", "ev-two",
        card("When", line("When I First Sit Down", "Between 05:00 and 12:00.", sw("When I first sit down", S.day.morning !== false, (v) => { S.day.morning = v; queueSave({day: {morning: v}}, 0); drawB(true); })),
          line("At a Set Time", "Weekdays.", el("div", "ev-t", time, sw("At a set time", b.timed, (v) => setB({timed: v})))),
          line("When I Ask", "“Good morning” or “what’s my day like”.", el("span", "pill ok", "Always")),
          line("Say It Out Loud", "Off shows it on screen only.", sw("Say it out loud", b.say, (v) => setB({say: v})))),
        card("What You Will Hear", el("p", "hint", "Put together on your PC. None of it goes to the AI."), el("p", "ev-say", text || "Nothing yet: tick something above."),
          line("Try It On", "", el("div", "ev-t", ons.length ? pick("Try it on", ons, hearOn, (v) => { hearOn = v; drawB(true); }) : el("span", "hint", "Nothing is connected."), say)), ...(saying ? [el("p", "err", saying)] : [])))]);
  }

  // ----------------------------------------------------- Backup and Restore ---
  const kBox = at("s-device", "devBackup");
  const WHAT = [["settings", "Settings", "Every tab: looks, sound, AI, pages and buttons, profile name."], ["routines", "Routines", "Your voice routines and their steps."], ["notes", "Notes, Lists and Stickies", "Including ticked items and deadlines."],
    ["calendar", "Calendar", "Your own events, alarms, reminders and special days."], ["pairings", "Pairings", "Your bots with their own names, looks and pages, and other households on Intercom."], ["chats", "Chat History", "Off unless you tick it."]];
  const NAMES = Object.fromEntries(WHAT);
  let K = null, busy = "", said = {}, chosen = null, has = null, runs = [], picks = [], weekly = false;
  const word = {}; // what's typed in the password boxes: kept while the page is redrawn, never saved
  const pass = (label, k) => { const i = input("password", label, word[k] || ""); i.autocomplete = "new-password"; i.oninput = () => { word[k] = i.value; }; return i; };
  const forget = () => { for (const k in word) delete word[k]; };
  const note = (k) => said[k] ? [el("p", said[k].bad ? "err" : "ev-ok", said[k].text)] : [];
  async function run(k, b) {
    busy = k; said = {}; drawK();
    let r = null; try { r = await api("/api/backup", b); } catch (e) { said[k] = {bad: true, text: e.message}; }
    busy = ""; return r;
  }
  /** The two boxes say the same, and it's long enough. */
  function fits(k, a, b) {
    const t = (word[a] || "").length < K.shortest ? "Use a password of at least " + K.shortest + " characters." : word[a] !== word[b] ? "The two passwords are not the same." : "";
    if (t) { said = {[k]: {bad: true, text: t}}; drawK(); } return !t;
  }
  async function loadK(keep) {
    try { K = await api("/api/backup"); } catch (e) { return; }
    if (!keep && !chosen && K.files.length) { try { chosen = await api("/api/backup", {do: "pick", name: K.files[0].name}); } catch (e) { /* it can still be chosen by hand */ } }
    drawK();
  }
  const when = (t) => { const d = new Date(t * 1000), h = d.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"}); return (d.toDateString() === new Date().toDateString() ? "Today" : d.toLocaleDateString("en-GB", {day: "numeric", month: "long"})) + ", " + h; };
  const list = (l) => l.map((p) => NAMES[p]).join(", ");
  const many = (n, one, more) => n + " " + (n === 1 ? one : more);
  function took(c) { chosen = c; has = null; runs = []; picks = []; delete word.open; }
  const file = el("input"); file.type = "file"; file.accept = ".backup"; file.hidden = true; $("s-device").append(file);
  file.onchange = async () => {
    const f = file.files[0]; file.value = ""; if (!f) return;
    said = {}; busy = "file"; drawK();
    try {
      const r = await fetch("/api/backup/file", {method: "POST", headers: {"X-Deskbot": "1"}, body: f}), v = await r.json().catch(() => ({error: "that file is too big to be a backup"}));
      if (!r.ok) throw new Error(v.error || "that file can't be used");
      took({...v, name: f.name});
    } catch (e) { said.file = {bad: true, text: e.message}; }
    busy = ""; drawK();
  };
  const holds = (p) => { const n = has[p]; return p === "settings" ? "Replaces what you have now." : p === "pairings" ? many(n.bots, "bot", "bots") + ", " + many(n.homes, "household", "households") + "." : p === "routines" ? many(n, "routine", "routines") + "." : p === "notes" ? many(n, "item", "items") + "." : p === "chats" ? many(n, "conversation", "conversations") + "." : n + (n === 1 ? " event or reminder." : " events and reminders."); };
  /** What the ticked parts can start on this PC, to be looked through before Restore. */
  function warn() {
    const l = runs.filter((r) => picks.includes(r.part)), n = l.filter((r) => r.new).length;
    if (!l.length) return [];
    const said = !n ? "You have all of these already." : (l.length === 1 ? "This is not" : n === l.length ? "None of these are" : n + " of these " + (n === 1 ? "is" : "are") + " not") + " in your setup now. Look through " + (n === 1 ? "it" : "them") + ", and do not restore if there is one you do not know.";
    return [el("div", "ev-runs" + (n ? " bad" : ""), el("b", "", "This Backup Can Start Things on This PC"), el("p", "hint", said),
      el("div", "ev-list", ...l.map((r) => el("div", r.new ? "new" : "", el("strong", "", r.name + (r.new ? " (Not Here Now)" : "")), el("span", "", r.what)))))];
  }
  async function restore() {
    if (!await run("restore", {do: "restore", what: picks, password: word.open})) return drawK();
    forget(); busy = "restarting"; drawK();
    // it starts again with them in place, and then this page has to be read again too
    let away = false;
    for (let i = 0; i < 90; i++) {
      await new Promise((r) => setTimeout(r, 1000));
      try { const v = await (await fetch("/api/backup")).json(); if (v.done || away) return location.reload(); } catch (e) { away = true; }
    }
    busy = ""; said.restore = {bad: true, text: "DeskBudai has not come back yet. Open it from the desktop shortcut."}; drawK();
  }
  function drawK() {
    if (!K) return;
    const b = (text, k, then, cls) => { const e = btn(busy === k ? "Working…" : text, then, cls); e.dataset.k = text; e.disabled = !!busy; return e; };
    const ticks = (l, on, set, about) => l.map(([k, t, s]) => tick(t, about ? about(k) : s, on.includes(k), (v) => set(v ? [...on, k] : on.filter((x) => x !== k))));
    const save = card("Back Up", ...ticks(WHAT, K.what, (l) => { K.what = l; queueSave({backup: {what: l}}, 0); drawK(); }),
      line("Password", "Needed to open the backup. It holds keys, so keep it safe. It cannot be recovered.", pass("Password for the backup", "a")), line("Type It Again", "", pass("Type the password again", "b")),
      line("Save To", K.folder, b("Change", "folder", async () => { if (await run("folder", {do: "folder"})) { chosen = null; await loadK(); } else drawK(); }, "small")), ...note("folder"),
      el("div", "ev-go", b("Back Up Now", "now", async () => {
        if (!fits("now", "a", "b")) return;
        const r = await run("now", {do: "now", what: K.what, password: word.a}); if (r) { forget(); chosen = null; await loadK(); said.now = {text: "Saved as " + r.name}; } drawK();
      }, "primary")), ...note("now"));
    const back = card("Restore");
    if (K.done) back.append(el("p", K.done.missed.length ? "err" : "ev-ok", "Put back: " + list(K.done.what.filter((p) => !K.done.missed.includes(p))) + "." + (K.done.missed.length ? " Not put back: " + list(K.done.missed) + "." : "")));
    if (busy === "restarting") back.append(line("Putting It Back…", "DeskBudai is starting again. This page comes back by itself."));
    else {
      const other = b("Choose Another File", "file", () => file.click(), "small");
      if (!chosen) back.append(line("No Backup Chosen", "There are none in the folder yet.", other));
      else {
        const name = line(chosen.name, "Made " + when(chosen.made).replace(/,.*/, "").replace("Today", "today") + (chosen.here ? " on this PC" : " on another PC") + ", version " + chosen.version + ".", other); name.classList.add("ev-file"); back.append(name);
      }
      back.append(...note("file"));
      if (K.files.length > 1) back.append(line("In the Backup Folder", "", pick("Backups in the folder", [...(chosen && K.files.some((f) => f.name === chosen.name) ? [] : [["", "Choose One"]]), ...K.files.map((f) => [f.name, f.name])], chosen && K.files.some((f) => f.name === chosen.name) ? chosen.name : "", async (v) => { if (!v) return; const r = await run("file", {do: "pick", name: v}); if (r) took(r); drawK(); })));
      if (chosen && !has) back.append(line("Its Password", "The one it was made with.", el("div", "ev-t", pass("The backup's password", "open"), b("Open", "open", async () => { const r = await run("open", {do: "open", password: word.open}); if (r) { has = r.has; runs = r.runs || []; picks = Object.keys(has).filter((p) => p !== "chats"); } drawK(); }, "small"))), ...note("open"));
      if (has) back.append(...ticks(WHAT.filter(([k]) => k in has), picks, (l) => { picks = l; drawK(); }, holds), ...warn(),
        line("A Safety Copy of Today Is Saved First", "So you can put things back. DeskBudai then starts again.", b("Restore Ticked", "restore", restore, "primary")), ...note("restore"));
      back.append(el("p", "hint", "Only restore a backup you made yourself: it can change what your buttons do."));
    }
    const auto = card("Automatic Backup", line("Every Week", "Sunday evening. Keeps the last 4.", sw("Back up every week", K.weekly || weekly, async (v) => {
      if (v) { weekly = true; said = {}; return drawK(); }
      if (!K.weekly) { weekly = false; return drawK(); }
      if (await run("weekly", {do: "weekly", on: false})) await loadK(true); drawK();
    })));
    if (weekly && !K.weekly) auto.append(line("Choose a Password for It", "Used for every weekly backup. It cannot be recovered.", pass("Password for the weekly backup", "c")), line("Type It Again", "", pass("Type the weekly password again", "d")),
      el("div", "ev-go", b("Switch It On", "weekly", async () => { if (!fits("weekly", "c", "d")) return; if (await run("weekly", {do: "weekly", on: true, password: word.c})) { weekly = false; forget(); await loadK(true); } drawK(); }, "primary")));
    auto.append(...note("weekly"), line("Last Backup", K.last ? when(K.last) : "None yet.", el("span", "pill" + (K.last ? " ok" : ""), K.last ? "Saved" : "None")));
    put(kBox, [el("div", "ev-two", save, el("div", "", back, auto))]);
    for (const s of kBox.querySelectorAll(".switch input")) s.disabled = !!busy;
  }

  // ---- drawn with the rest of the page; the two that have to be asked for, when they come up
  const shows = (e) => !e.classList.contains("sub-off") && !e.closest("[hidden]");
  let was = "";
  const before = window.companionsDraw;
  window.companionsDraw = (force) => { if (before) before(force); if (!S) return; drawQ(); drawB(); look(); };
  function look() {
    const up = shows(bBox) ? "brief" : shows(kBox) ? "backup" : "";
    if (up === was) return;
    was = up;
    if (up === "brief") preview(); else if (up === "backup") loadK();
  }
  window.eveningsShown = look;
})();
