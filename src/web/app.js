// DeskBudai app: the main script (settings, pages, buttons, preview, voice, AI, setup).
// layout.js adds the app's layout on top: Home, the tabs, pane sizes, text size, light and dark.

"use strict";
const $ = (id) => document.getElementById(id);
const api = async (path, body) => {
  let r;
  try {
    r = await fetch(path, body === undefined ? {} : {
      method: "POST", headers: {"Content-Type": "application/json", "X-Deskbot": "1"}, body: JSON.stringify(body)
    });
  } catch (e) {
    // the browser says only "Failed to fetch" when nothing answers
    throw Object.assign(new Error(stopped ? "the bridge is stopped: open DeskBudai from the desktop shortcut to start it again"
      : "can't reach the bridge right now: it is restarting, so try again in a few seconds"), {away: true});
  }
  let j = {};
  try { j = await r.json(); } catch (e) {}

  if (!r.ok) throw Object.assign(new Error(j.error || ("HTTP " + r.status)), {info: j});
  return j;
};

let S = null;           // state from the bridge
let U = null;           // usage for each AI platform
let pageId = null;      // which build of this page is open
let stopped = false;    // the bridge was stopped with Disconnect
const DOWN_TEXT = document.getElementById("down").textContent;
let pages = [];         // button pages being edited (full, with actions)
let layout = {order: [], start: "face"};
let dev = null;         // the bot's settings
let section = "home";
let selRow = "face";    // selected row on Pages and buttons
let btnPage = 0, btnSlot = 0;
// the folder open in the button editor: button positions, outermost first
let btnPath = [];
/** What the button editor shows: the page's buttons, or the open folder's. */
function cur() {
  const p = pages[btnPage];
  if (!p) return {p: null, list: [], max: 6, where: "", inside: false};
  let list = p.buttons, where = p.title;
  for (let d = 0; d < btnPath.length; d++) {
    const b = list[btnPath[d]];
    if (!b || !b.action || b.action.type !== "folder") { btnPath = btnPath.slice(0, d); break; }
    list = b.action.buttons || (b.action.buttons = []); where += " › " + b.label;
  }
  return {p, list, max: btnPath.length ? 5 : 6, where, inside: btnPath.length > 0};
}
let touched = 0;        // when a slider was last moved (ignore the bot's echo for a moment)

// ------------------------------------------------------------ saving ---
let saveTimer = null, pendingChange = {};
// what's just happened, in the top bar: it fades after a few seconds (what went wrong stays longer), and History keeps it
let savedT = null;
function setSaved(kind, text) {
  const e = $("saved"); clearTimeout(savedT); e.className = kind; e.textContent = text;
  if (kind !== "busy") savedT = setTimeout(() => { e.classList.add("gone"); savedT = setTimeout(() => { e.className = ""; e.textContent = ""; }, 600); }, kind === "err" ? 15000 : 6000);
}
async function loadHistory() {
  if ($("histBox").hidden) return;
  const list = $("histList");
  let items; try { items = await api("/api/history"); } catch (e) { list.textContent = e.message; return; }
  list.textContent = ""; $("histClear").hidden = !items.length;
  if (!items.length) { list.textContent = "Nothing yet. Saved settings, updates and installs are listed here."; return; }
  const day = (d) => d.toDateString(), now = new Date(), before = new Date(now); before.setDate(now.getDate() - 1);
  let last = "";
  for (const i of items) {
    const at = new Date(i.at * 1000);
    if (day(at) !== last) {
      last = day(at); const h = document.createElement("h3"); list.append(h);
      h.textContent = last === day(now) ? "Today" : last === day(before) ? "Yesterday" : at.toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"});
    }
    const row = document.createElement("div"), t = document.createElement("time"), s = document.createElement("span");
    row.className = i.ok ? "ok" : "err"; t.textContent = at.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"}); s.textContent = i.text;
    row.append(s, t); list.append(row);
  }
}
function showHistory(on) { $("histBox").hidden = !on; $("histBtn").setAttribute("aria-expanded", String(on)); loadHistory(); }
$("histBtn").onclick = () => showHistory($("histBox").hidden);
$("histClear").onclick = () => api("/api/history", {}).catch((e) => setSaved("err", e.message));
document.addEventListener("click", (e) => { if (!$("histBox").hidden && !e.target.closest(".hist")) showHistory(false); });
document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !$("histBox").hidden) { showHistory(false); $("histBtn").focus(); } });
// whose pages and buttons are being edited: the ones all bots share, one bot's own (its id), or the Windows Companion's own
let pbFor = "bot";
const pbOne = () => pbFor !== "bot" && pbFor !== "desk";
// a bot without its own has the shared ones
const pagesOf = (id) => { const o = S.bot_pages && S.bot_pages[id]; return o && o.own_pages ? o : S; };
const pbSrc = () => pbFor === "desk" ? (S.desktop || {}) : pbOne() ? pagesOf(pbFor) : S;
function setPbFor(w) {
  if (!S || w === pbFor) return;
  if (!pbOne() || pbSrc() !== S) pbSrc().layout = layout; // what was changed here goes back where it came from
  pbFor = w; pages = pbSrc().pages || []; layout = JSON.parse(JSON.stringify(pbSrc().layout || {order: [], start: "face"}));
  btnPage = 0; btnSlot = 0; btnPath = []; selRow = "face"; renderAll();
}
// what couldn't be saved while the bridge was away, once it's back
async function saveKept() {
  if (saveTimer || !Object.keys(pendingChange).length) return;
  const c = pendingChange; pendingChange = {};
  try { await api("/api/config", c); setSaved("ok", "Saved"); $("edErr").textContent = ""; } catch (e) { setSaved("err", "Not saved: " + e.message); $("edErr").textContent = e.message; }
}
function queueSave(change, delay = 500) {
  if (pbFor === "desk" && (change.pages || change.layout)) {
    const {pages: p, layout: l, ...rest} = change; change = {...rest, desktop: {...(p && {pages: p}), ...(l && {layout: l})}};
  }
  if (pbOne() && (change.pages || change.layout)) {
    const {pages: p, layout: l, ...rest} = change; change = {...rest, bot_pages: {[pbFor]: {...(p && {pages: p}), ...(l && {layout: l})}}};
  }
  if (change.desktop) change = {...change, desktop: {...pendingChange.desktop, ...change.desktop}};
  // two changes to one part of the settings in a row are both kept (the pages and lists are always sent whole)
  const both = (a, b) => { for (const k in b) { const v = b[k], w = a[k], part = (x) => x && typeof x === "object" && !Array.isArray(x); if (part(v) && part(w) && k !== "layout") both(w, v); else a[k] = part(v) ? {...v} : v; } return a; };
  both(pendingChange, change);
  setSaved("busy", "Saving…");
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    const c = pendingChange; pendingChange = {}; saveTimer = null;
    try { await api("/api/config", c); setSaved("ok", dev ? "Saved · on the bot" : "Saved"); $("edErr").textContent = ""; }
    catch (e) {
      $("edErr").textContent = e.message;
      if (e.away) { // the bridge isn't there: keep it, under anything newer, for when it's back (connectEvents)
        const newer = pendingChange; pendingChange = both(c, newer); setSaved("err", "Not saved yet: " + e.message); return;
      }
      setSaved("err", "Not saved: " + e.message); if (!c.pages && !c.layout && !c.desktop && !c.bot_pages) load(true).catch(() => {}); // show what is really saved (a button being edited stays, to be put right)
    }
  }, delay);
}
function saveDevice(change) {
  if (!dev) return;
  Object.assign(dev, change);
  api("/api/device", change).catch((e) => setSaved("err", e.message));
}

// ------------------------------------------------------------ pages ---
function pageName(id) {
  if (id === "face") return "Face";
  if (id === "stats") return "PC Stats";
  if (id === "usage") return "AI Usage";
  if (id === "music") return "Now Playing";
  if (id === "system") return "Bot Stats";
  if (id === "code") return "Active Sessions";
  if (id === "day") return "Daily Planner";
  if (id === "nas") return "Server";
  if (id === "weather") return "Weather";
  if (id === "notes") return "Notes";
  if (id === "groups") return "Task Groups";
  if (id === "settings") return "Settings";
  const p = pages[+id.slice(1)]; return p ? p.title : id;
}
function allIds() {
  const ids = ["stats", "system", "usage", "music", "code", "day", "notes", "weather", "nas", ...pages.map((_, i) => "p" + i), ...(S.tasks && S.tasks.any && pbFor !== "desk" ? ["groups"] : []), "settings"];
  const shown = layout.order.filter((id) => ids.includes(id));
  return [...shown, ...ids.filter((id) => !shown.includes(id))];
}
/** The page tiles are drawn by layout.js, which follows this. */
function renderPages() {}
/** Show a page, last but for Settings as a new one is, or hide it. */
function showPage(id, on) {
  if (id === "face" || id === "settings" || layout.order.includes(id) === on) return;
  if (on) {
    const si = layout.order.indexOf("settings"); layout.order.splice(si < 0 ? layout.order.length : si, 0, id);
  } else { layout.order = layout.order.filter((x) => x !== id); if (layout.start === id) layout.start = "face"; }
  queueSave({layout}); renderPages(); renderStart(); drawPreview();
}
function renamePage(i, title) {
  const t = title.trim(); if (!t || t === pages[i].title) return;
  pages[i].title = t; queueSave({pages}); renderButtonsTabs(); renderPages(); renderStart(); drawPreview();
}
// put the pages in a new order, keeping which are shown
function reorder(all) {
  const shown = new Set(layout.order);
  layout.order = all.filter((x) => shown.has(x));
  queueSave({layout}); renderPages(); renderStart(); drawPreview();
}
function dropPage(from, before) {
  const all = allIds().filter((x) => x !== from);
  all.splice(before ? all.indexOf(before) : all.length, 0, from); // (no `before`: last)
  reorder(all);
}
function renumber(fn) {
  const map = (id) => id[0] === "p" ? fn(+id.slice(1)) : id;
  layout.order = layout.order.map(map).filter(Boolean);
  const s = map(layout.start); layout.start = s || "face";
}
function deletePage(i) {
  pages.splice(i, 1);
  renumber((n) => n === i ? null : "p" + (n > i ? n - 1 : n));
  if (selRow === "p" + i) selRow = "face";
  if (btnPage >= pages.length) btnPage = Math.max(0, pages.length - 1);
  queueSave({pages, layout}); renderAll();
}
function newPage() {
  if (pages.length >= 12) return;
  pages.push({title: "New page", buttons: []});
  const id = "p" + (pages.length - 1);
  const si = layout.order.indexOf("settings");
  layout.order.splice(si < 0 ? layout.order.length : si, 0, id);
  selRow = id; btnPage = pages.length - 1;
  queueSave({pages, layout}); renderAll();
}
function renderStart() {
  const sel = $("startPage"); sel.textContent = "";
  for (const id of ["face", ...layout.order]) {
    const o = document.createElement("option"); o.value = id; o.textContent = pageName(id); sel.append(o);
  }
  sel.value = layout.order.includes(layout.start) ? layout.start : "face";
}
$("startPage").onchange = (e) => { layout.start = e.target.value; queueSave({layout}); };

// ------------------------------------------------------------ buttons ---
function goButtonPage(i) {
  btnPage = i; btnSlot = 0; btnPath = []; selRow = "p" + i;
  renderPages(); renderButtonsTabs(); renderSlots(); renderEditor(); renderPageApps(); drawPreview();
}
function renderButtonsTabs() {
  const sel = $("btnPageSel"); sel.textContent = "";
  pages.forEach((p, i) => { const o = document.createElement("option"); o.value = i; o.textContent = p.title; sel.append(o); });
  sel.value = btnPage; sel.hidden = !pages.length; $("pbNone").hidden = !!pages.length;
  const box = $("btnPages"); box.textContent = "";
  pages.forEach((p, i) => {
    const b = document.createElement("button"); b.className = "chip"; b.textContent = p.title;
    b.setAttribute("aria-pressed", i === btnPage ? "true" : "false");
    b.onclick = () => { btnPage = i; btnSlot = 0; btnPath = []; renderButtonsTabs(); renderSlots(); renderEditor(); renderPageApps(); drawPreview(); };
    box.append(b);
  });
  if (!pages.length) { const s = document.createElement("span"); s.style.color = "var(--muted)"; s.textContent = "No button pages yet: add one on Pages and buttons."; box.append(s); }
}
function iconCanvas(name, size, col) {
  const c = document.createElement("canvas"); c.width = size * 2; c.height = size * 2;
  const x = c.getContext("2d"); x.scale(size * 2 / 40, size * 2 / 40);
  drawIcon(x, name, 20, 20, col); return c;
}
function renderSlots() {
  if (window.pbTitle) pbTitle();
  const box = $("slots"); box.textContent = "";
  const {p, list: L, max, where, inside} = cur(); if (!p) { $("editor").hidden = true; $("btnCrumb").hidden = true; return; }
  $("btnCrumb").hidden = !inside; $("crumbWhere").textContent = where;
  for (let i = 0; i < max; i++) {
    const b = L[i];
    const s = document.createElement("div"); s.tabIndex = 0; s.setAttribute("role", "button");
    const sel = b ? i === btnSlot : btnSlot >= L.length && i === L.length;
    s.className = "slot" + (b ? "" : " empty") + (sel ? " sel" : "");
    if (b) {
      if (b.icon) s.append(iconCanvas(b.icon, 15, "#ffffff"));
      const t = document.createElement("span"); t.textContent = b.label; s.append(t);
      s.setAttribute("aria-label", "Button " + (i + 1) + ": " + b.label);
      s.onpointerdown = (e) => drag.hold(e, s, () => [...s.parentElement.querySelectorAll(".slot:not(.empty)")], (from, to) => {
        L.splice(to, 0, L.splice(from, 1)[0]); btnSlot = to; queueSave({pages}); renderSlots(); renderEditor(); drawPreview(); });
    } else { s.textContent = sel ? "Pick a button below" : "+ Add button"; s.setAttribute("aria-label", "Empty place " + (i + 1)); }
    if (b && b.action && b.action.type === "folder") { s.classList.add("is-folder"); s.ondblclick = () => openFolder(i); }
    s.onclick = () => {
      // an empty place is only selected: a ready-made button or "Make my own" fills it
      btnSlot = b ? i : Math.min(i, L.length);
      renderSlots(); renderEditor(); drawPreview();
    };
    s.onkeydown = (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); s.onclick(); } };
    box.append(s);
  }
  renderLibrary(); renderBtnInfo();
}
function field(label, el, hint) {
  const l = document.createElement("label"); l.className = "field";
  const s = document.createElement("span"); s.className = "l"; s.textContent = label; l.append(s, el);
  if (hint) { const h = document.createElement("span"); h.textContent = hint; l.append(h); }
  return l;
}
function renderEditor() {
  renderBtnInfo();
  const {p, list, max, where} = cur(); const b = p && list[btnSlot];
  $("editor").hidden = !b;
  $("edEmpty").hidden = !p || !!b || list.length >= max;
  if (p && !b) $("edEmptyTitle").textContent = "Place " + (list.length + 1) + " in " + where + " is empty";
  if (!b) return;
  $("edTitle").textContent = "Button " + (btnSlot + 1) + " in " + where;
  $("edHint").textContent = "Changes are saved and sent to the bot as you type.";
  $("edLabel").value = b.label;
  const ic = $("edIcons"); ic.textContent = "";
  const none = document.createElement("button"); none.textContent = "None"; none.setAttribute("aria-pressed", !b.icon ? "true" : "false");
  none.onclick = () => { b.icon = ""; changed(); renderEditor(); }; ic.append(none);
  for (const name of S.icons) {
    const x = document.createElement("button"); x.title = name; x.setAttribute("aria-label", "Icon " + name);
    x.setAttribute("aria-pressed", b.icon === name ? "true" : "false");
    x.append(iconCanvas(name, 13, "#ffffff"));
    x.onclick = () => { b.icon = name; changed(); renderEditor(); }; ic.append(x);
  }
  const a = b.action || (b.action = {type: "lock"});
  $("edType").value = a.type;
  const always = ["restart", "shutdown", "screen_ask"].includes(a.type) || a.type === "obs" && a.cmd === "stream";
  $("edConfirm").checked = !!a.confirm || always;
  $("edConfirm").disabled = always;
  const f = $("edFields"); f.textContent = "";
  if (recStop) recStop(false);
  const text = (key, label, hint, ph) => { const i = document.createElement("input"); i.type = "text"; i.value = a[key] || ""; i.placeholder = ph || ""; i.dataset.key = key;
    i.oninput = () => { a[key] = i.value; changed(); }; f.append(field(label, i, hint)); };
  if (a.type === "key") { text("keys", "Keys", "For example ctrl+c, win+shift+s, alt+tab, playpause, nexttrack, mediastop, volumemute, f5, left, pageup, delete.", "ctrl+shift+esc");
    keyRecorder(f, a);
    text("app", "Only in this program (optional)", "The start of its file name, like cubase. It's brought to the front first, so the keys go to the right window.", "");
    text("toast", "Message on the bot afterwards (optional)", "", ""); }
  if (a.type === "launch") text("target", "What to open", "A web address, or the full path of a program or file.", "https://claude.ai");
  if (a.type === "volume") { const i = document.createElement("input"); i.type = "number"; i.min = -50; i.max = 50; i.value = a.step ?? 5;
    i.oninput = () => { a.step = Math.max(-50, Math.min(50, Math.round(+i.value || 0))); changed(); };
    f.append(field("Step (percent)", i, "Negative for quieter, for example -5.")); }
  if (a.type === "claude") { const t = document.createElement("textarea"); t.value = a.prompt || "";
    t.oninput = () => { a.prompt = t.value; changed(); };
    f.append(field("What to ask", t, "Put {clipboard} where the copied text should go.")); }
  if (a.type === "folder") {
    const n = (a.buttons || []).length;
    const h = document.createElement("p"); h.className = "hint";
    h.textContent = "Tapping it on the bot opens its own page of buttons, with Back first. It holds up to 5 buttons" + (btnPath.length < 2 ? ", and can hold folders too." : ".") + " It has " + n + " now.";
    const o = document.createElement("button"); o.className = "btn small"; o.textContent = "Open the folder to add buttons";
    o.onclick = () => openFolder(btnSlot); f.append(h, o);
  }
  if (a.type === "app") renderAppPicker(f, b, a);
  const pick = (label, opts, hint) => { const sel = document.createElement("select"); for (const [v, t] of opts) sel.append(new Option(t, v));
    sel.value = a.cmd || opts[0][0]; sel.onchange = () => { a.cmd = sel.value; changed(); }; f.append(field(label, sel, hint)); };
  if (a.type === "discord") pick("What it does", [["mute", "Mute or unmute"], ["deafen", "Deafen or undeafen"], ["leave", "Leave the voice channel"]],
    (integ && integ.discord && integ.discord.connected) ? "" : "Connect Discord on the Integrations page for these to work.");
  if (a.type === "teams") pick("What it does", TEAMS_CMDS, "Teams comes to the front for a moment, then the window you were using comes back.");
  if (a.type === "github") pick("What it shows", GITHUB_CMDS, "Set GitHub up on the Integrations page.");
  if (a.type === "tailscale") {
    pick("What it does", TS_CMDS, TS_SETUP);
    const cmdSel = f.lastElementChild.querySelector("select"), was = cmdSel.onchange;
    cmdSel.onchange = () => { was(); renderEditor(); };
    if (a.cmd === "device") {
      const names = ((integ && integ.tailscale && integ.tailscale.peers) || []).map((p) => p.name);
      if (a.device && !names.includes(a.device)) names.unshift(a.device);
      const d = document.createElement("select"); d.append(new Option("Choose one", "")); for (const n of names) d.append(new Option(n, n));
      d.value = a.device || ""; d.onchange = () => { a.device = d.value; changed(); };
      f.append(field("Which device", d, names.length ? "" : "Open Integrations once to load your devices."));
    }
  }
  if (a.type === "day") pick("What it does", DAY_CMDS, DAY_SETUP);
  if (a.type === "celebrate") { const s = document.createElement("select"); for (const [v, n] of PARTY_SOUNDS) s.append(new Option(n, v)); s.value = a.sound || "applause"; s.onchange = () => { a.sound = s.value; changed(); }; f.append(field("Sound", s, "Confetti pops on the bot and the Windows Companion.")); }
  if (a.type === "truenas") pick("What it does", NAS_CMDS, NAS_SETUP);
  if (a.type === "obs") {
    pick("What it does", OBS_CMDS, OBS_SETUP);
    const cmdSel = f.lastElementChild.querySelector("select"), was = cmdSel.onchange;
    cmdSel.onchange = () => { was(); if (a.cmd === "scene") a.scene = a.scene || ""; else delete a.scene; renderEditor(); };
    if (a.cmd === "scene") {
      const names = ((integ && integ.obs && integ.obs.scenes) || []).slice(); if (a.scene && !names.includes(a.scene)) names.unshift(a.scene);
      const d = document.createElement("select"); d.append(new Option("Choose one", "")); for (const n of names) d.append(new Option(n, n));
      d.value = a.scene || ""; d.onchange = () => { a.scene = d.value; if (b.label === "Scene" && d.value) { b.label = d.value.slice(0, 40); $("edLabel").value = b.label; } changed(); };
      f.append(field("Which scene", d, names.length ? "" : "Open Integrations once, with OBS open, to load your scenes."));
    }
  }
  if (a.type === "home_assistant") renderHaPicker(f, b, a);
  if (a.type === "spotify") {
    const sel = document.createElement("select");
    for (const [v, t] of [["playpause", "Play or pause"], ["next", "Next song"], ["prev", "Previous song"], ["like", "Like or unlike the song"], ["shuffle", "Shuffle on or off"],
      ["repeat", "Repeat: off, playlist, song"], ["vol_up", "Spotify volume up"], ["vol_down", "Spotify volume down"], ["now", "Show what's playing"], ["play", "Play a playlist, album or song"]]) sel.append(new Option(t, v));
    sel.value = a.cmd || "playpause";
    sel.onchange = () => { a.cmd = sel.value; if (a.cmd === "play") a.uri = a.uri || ""; else delete a.uri; changed(); renderEditor(); };
    f.append(field("What it does", sel, (spot && spot.connected) ? "" : "Connect Spotify on the Integrations page for these to work."));
    if (a.cmd === "play") text("uri", "Spotify link", "In Spotify: Share, then Copy link. A playlist, album, artist or song.", "https://open.spotify.com/playlist/…");
  }
  if (a.type === "ai_clip") { const t = document.createElement("textarea"); t.value = a.prompt || "";
    t.oninput = () => { a.prompt = t.value; changed(); };
    f.append(field("What to ask", t, "Put {clipboard} where the copied text should go. The answer replaces what you copied, ready to paste.")); }
  if (a.type === "screen_ask") { const t = document.createElement("textarea"); t.value = a.prompt || "";
    t.oninput = () => { a.prompt = t.value; changed(); };
    f.append(field("What to ask about the screen", t, "A screenshot of every monitor goes to the AI you use. It always asks for a second tap first.")); }
  if (a.type === "timer") { const i = document.createElement("input"); i.type = "number"; i.min = 0.5; i.max = 1440; i.step = 0.5; i.value = a.minutes ?? 5;
    i.oninput = () => { a.minutes = Math.max(0.5, Math.min(1440, +i.value || 5)); changed(); };
    f.append(field("Minutes", i, "Pressing the button while the timer runs stops it."));
    text("label", "Name (optional)", "Shown when it ends, for example Tea.", "Focus"); }
  if (a.type === "launch") { const h = f.querySelector(".field span:last-child"); if (h) h.textContent = "A web address, a Spotify link, or the full path of a program or file. {clipboard} puts in the copied text."; }
  if (a.type === "shell") { const t = document.createElement("textarea"); t.value = (a.argv || []).join("\n");
    t.placeholder = "C:\\Windows\\System32\\notepad.exe";
    t.oninput = () => { a.argv = t.value.split("\n").map((s) => s.trim()).filter(Boolean); changed(); };
    f.append(field("Program and its arguments, one per line", t, "Runs exactly this, with no shell in between."));
    text("toast", "Message on the bot afterwards (optional)", "", ""); }
}
function changed() { queueSave({pages}, 600); renderSlots(); drawPreview(); }

// ------------------------------------------------------------ record a shortcut from the keyboard ---
// The key names the bridge understands, from the browser's names for keys.
const REC_KEYS = {Control: "ctrl", Shift: "shift", Alt: "alt", AltGraph: "alt", Meta: "win", OS: "win", Enter: "enter", Escape: "esc", Tab: "tab", " ": "space",
  ArrowLeft: "left", ArrowRight: "right", ArrowUp: "up", ArrowDown: "down", Home: "home", End: "end", PageUp: "pageup", PageDown: "pagedown", Insert: "insert",
  Delete: "delete", Backspace: "backspace", PrintScreen: "printscreen", MediaPlayPause: "playpause", MediaTrackNext: "nexttrack",
  MediaTrackPrevious: "prevtrack", MediaStop: "mediastop", AudioVolumeUp: "volumeup", AudioVolumeDown: "volumedown", AudioVolumeMute: "volumemute"};
const REC_MODS = ["ctrl", "shift", "alt", "win"];
function recName(e) {
  if (REC_KEYS[e.key]) return REC_KEYS[e.key];
  if (/^F([1-9]|1[0-2])$/.test(e.key)) return e.key.toLowerCase();
  // letters and digits by where they are on the keyboard, so Shift or a layout doesn't change them
  if (/^Key[A-Z]$/.test(e.code)) return e.code.slice(3).toLowerCase();
  if (/^Digit[0-9]$/.test(e.code)) return e.code.slice(5);
  if (/^Numpad[0-9]$/.test(e.code)) return "num" + e.code.slice(6);
  const pad = {NumpadMultiply: "num*", NumpadDivide: "num/", NumpadAdd: "numplus", NumpadSubtract: "numminus", NumpadDecimal: "num."}[e.code]; if (pad) return pad;
  if (e.key.length === 1 && e.key !== "+") return e.key.toLowerCase();
  return null;
}
let recStop = null;
function keyRecorder(f, a) {
  const row = document.createElement("div"); row.className = "toolbar"; row.style.margin = "-4px 0 12px";
  const btn = document.createElement("button"); btn.className = "btn small"; btn.textContent = "Record keys";
  const show = document.createElement("span"); show.className = "keycombo"; show.setAttribute("aria-live", "polite");
  const hint = document.createElement("p"); hint.className = "hint"; hint.style.margin = "0 0 12px";
  hint.textContent = "Press Record keys, then press the shortcut: hold the keys down together (like Ctrl + Alt + T) and let go. It's saved when you let go of them all.";
  const pretty = (k) => k.split("+").map((x) => x.length === 1 ? x.toUpperCase() : x[0].toUpperCase() + x.slice(1)).join(" + ");
  show.textContent = a.keys ? pretty(a.keys) : "";
  let held = new Set(), combo = [], on = false;
  const stop = (save) => {
    if (!on) return; on = false; recStop = null;
    document.removeEventListener("keydown", down, true); document.removeEventListener("keyup", up, true); window.removeEventListener("blur", lost);
    btn.textContent = "Record keys"; btn.classList.remove("primary");
    if (save && combo.length) {
      // modifiers first, in a fixed order, then the other keys in the order pressed
      const keys = REC_MODS.filter((m) => combo.includes(m)).concat(combo.filter((k) => !REC_MODS.includes(k)));
      a.keys = keys.join("+"); show.textContent = pretty(a.keys);
      const inp = f.querySelector('input[data-key="keys"]'); if (inp) inp.value = a.keys;
      changed();
      hint.textContent = keys.length === 1 && REC_MODS.includes(keys[0]) ? "That's only a modifier key on its own: hold it with another key." : "Saved. Press Record keys to change it.";
    } else if (!combo.length) { show.textContent = a.keys ? pretty(a.keys) : ""; }
  };
  const down = (e) => {
    e.preventDefault(); e.stopPropagation();
    if (e.repeat) return;
    if (e.key === "Escape" && !held.size && !combo.length) { stop(false); hint.textContent = "Not changed."; return; }
    const k = recName(e);
    if (!k) { hint.textContent = "That key (" + e.key + ") can't be used in a shortcut here."; return; }
    held.add(k); if (!combo.includes(k)) combo.push(k);
    show.textContent = pretty(REC_MODS.filter((m) => combo.includes(m)).concat(combo.filter((x) => !REC_MODS.includes(x))).join("+"));
  };
  const up = (e) => {
    e.preventDefault(); e.stopPropagation();
    const k = recName(e); if (k) held.delete(k);
    // Windows doesn't always report every key coming up (the Windows key especially), so the last
    // non-modifier key coming up also counts as letting go
    if (!held.size || (k && !REC_MODS.includes(k))) stop(true);
  };
  // Windows took the keys for itself (Ctrl + Alt + Delete, Windows + L): nothing more will come
  const lost = () => { if (on) { stop(combo.length > 0); hint.textContent = "Windows kept that shortcut for itself, so it can't be recorded or pressed by an app (Ctrl + Alt + Delete and Windows + L are like that). Lock the PC has its own button type."; } };
  btn.onclick = () => {
    if (on) { stop(false); return; }
    if (recStop) recStop(false);
    held = new Set(); combo = []; on = true; recStop = stop;
    btn.textContent = "Stop"; btn.classList.add("primary"); show.textContent = "Press the keys…";
    hint.textContent = "Listening for keys. Esc on its own cancels.";
    document.addEventListener("keydown", down, true); document.addEventListener("keyup", up, true); window.addEventListener("blur", lost);
    btn.blur();
  };
  row.append(btn, show); f.append(row, hint);
}
$("edMake").onclick = () => {
  const {p, list, max} = cur(); if (!p || list.length >= max) return;
  list.push({id: newBtnId(), label: "New button", icon: "", action: {type: "key", keys: ""}});
  btnSlot = list.length - 1; changed(); renderEditor(); $("edLabel").select();
};
$("edLabel").oninput = () => { const b = cur().list[btnSlot]; b.label = $("edLabel").value; if (b.label.trim()) changed(); };
$("edType").onchange = () => {
  const b = cur().list[btnSlot]; const t = $("edType").value; const c = !!b.action.confirm;
  if (b.action.type === "folder" && (b.action.buttons || []).length && !confirm("This folder's " + b.action.buttons.length + " buttons will be deleted. Go on?")) { $("edType").value = "folder"; return; }
  if (t === "folder" && btnPath.length >= 3) { alert("Folders go 3 deep at most."); $("edType").value = b.action.type; return; }
  b.action = {type: t}; if (c) b.action.confirm = true;
  if (t === "key") b.action.keys = ""; if (t === "launch") b.action.target = ""; if (t === "volume") b.action.step = 5;
  if (t === "claude" || t === "ai_clip") b.action.prompt = "{clipboard}"; if (t === "shell") b.action.argv = [];
  if (t === "screen_ask") b.action.prompt = "What's on my screen? Be brief."; if (t === "timer") { b.action.minutes = 5; b.action.label = ""; }
  if (t === "spotify") b.action.cmd = "playpause";
  if (t === "discord") b.action.cmd = "mute"; if (t === "teams") b.action.cmd = "mute"; if (t === "github") b.action.cmd = "reviews"; if (t === "tailscale" || t === "truenas") b.action.cmd = "status"; if (t === "day") b.action.cmd = "summary"; if (t === "celebrate") b.action.sound = "cheer"; if (t === "obs") b.action.cmd = "record";
  if (t === "home_assistant") { b.action.cmd = "toggle"; b.action.entity = ""; }
  if (t === "folder") { b.action.buttons = []; if (!b.icon) b.icon = "folder"; } if (t === "app") { b.action.target = ""; b.action.exe = ""; b.action.name = ""; }
  changed(); renderEditor();
};
$("edConfirm").onchange = () => { const a = cur().list[btnSlot].action; if ($("edConfirm").checked) a.confirm = true; else delete a.confirm; changed(); };
$("edDelete").onclick = () => {
  const btn = $("edDelete");
  if (btn.dataset.armed !== "1") { btn.dataset.armed = "1"; btn.textContent = "Delete it?"; setTimeout(() => { btn.dataset.armed = ""; btn.textContent = "Delete button"; }, 3000); return; }
  btn.dataset.armed = ""; btn.textContent = "Delete button";
  const L = cur().list; const gone = L[btnSlot];
  if (gone && gone.action.type === "folder" && (gone.action.buttons || []).length && !confirm("Delete the folder and its " + gone.action.buttons.length + " buttons?")) return;
  L.splice(btnSlot, 1); btnSlot = Math.max(0, btnSlot - 1); changed(); renderEditor();
};

// ------------------------------------------------------------ ready-made buttons ---
// Like a macropad's keycode list: pick a place on the page, then a ready-made button (or drag one
// onto a place). Everything stays editable afterwards.
const K = (keys) => ({type: "key", keys});
const ASK = (prompt) => ({type: "claude", prompt});
const CLIP = (prompt) => ({type: "ai_clip", prompt});
const OPEN = (target) => ({type: "launch", target});
const SPOTIFY_FRONT = "Spotify needs to be the window in front for this one.";
const SP_CONNECT = "Needs Spotify connected on the Integrations page.";
const DC_CONNECT = "Needs Discord connected on the Integrations page.";
const HA_SETUP = "Needs Home Assistant set up on the Integrations page; pick the light, plug or scene in the button.";
const GH_SETUP = "Needs GitHub set up on the Integrations page.";
const TEAMS_CMDS = [["mute", "Mute or unmute"], ["camera", "Camera on or off"], ["hand", "Raise or lower hand"], ["share", "Share screen"], ["leave", "Leave the call"],
  ["accept", "Answer (audio)"], ["accept_video", "Answer with video"], ["decline", "Decline a call"], ["blur", "Background blur"]];
const GITHUB_CMDS = [["reviews", "Pull requests waiting for my review"], ["mine", "My open pull requests"], ["notifications", "Unread notifications"],
  ["ci", "Latest build of my repository"], ["open_reviews", "Open my review list in the browser"], ["open_repo", "Open my repository in the browser"]];
const TS_CMDS = [["status", "Show which devices are online"], ["device", "Check one device"], ["toggle", "Connect or disconnect"], ["connect", "Connect"], ["disconnect", "Disconnect"], ["copy_ip", "Copy this PC's Tailscale address"]];
const TS_SETUP = "Uses the Tailscale app on this PC.";
const TEAMS = (cmd) => ({type: "teams", cmd});
const LIB = [
  ["Media", [
    ["Play / pause", "play", K("playpause"), "Plays or pauses whatever is playing: Spotify, YouTube, a video…"],
    ["Next", "next", K("nexttrack"), "Skips to the next track."],
    ["Previous", "prev", K("prevtrack"), "Goes back a track."],
    ["Stop", "stop", K("mediastop"), "Stops playback."],
    ["Volume up", "vol+", {type: "volume", step: 5}, "Turns the PC's volume up 5%."],
    ["Volume down", "vol-", {type: "volume", step: -5}, "Turns the PC's volume down 5%."],
    ["Mute", "mute", K("volumemute"), "Mutes or unmutes the PC's sound."],
    ["Sound output", "audio", K("win+ctrl+v"), "Opens the speaker and headphones picker (Windows 11)."],
  ]],
  ["Spotify", [
    ["Spotify", "music", OPEN("spotify:"), "Opens the Spotify app."],
    ["Play / pause", "play", K("playpause"), "Plays or pauses Spotify (or whatever played last)."],
    ["Next", "next", K("nexttrack"), "Next track."],
    ["Previous", "prev", K("prevtrack"), "Previous track."],
    ["Liked Songs", "heart", OPEN("spotify:collection:tracks"), "Opens your Liked Songs in Spotify."],
    ["Search Spotify", "search", OPEN("spotify:search:{clipboard}"), "Searches Spotify for the copied text."],
    ["My playlist", "music", OPEN(""), "Paste a Spotify playlist, album or song link under What to open: it opens in the app."],
    ["Like song", "heart", {type: "spotify", cmd: "like"}, "Adds the playing song to Liked Songs, or takes it out if it's there. " + SP_CONNECT],
    ["Shuffle", "shuffle", {type: "spotify", cmd: "shuffle"}, "Shuffle on or off. " + SP_CONNECT],
    ["Repeat", "repeat", {type: "spotify", cmd: "repeat"}, "Repeat: off, then the playlist, then this song. " + SP_CONNECT],
    ["Now playing", "music", {type: "spotify", cmd: "now"}, "Shows the song and artist on the bot. " + SP_CONNECT],
    ["Play playlist", "play", {type: "spotify", cmd: "play", uri: ""}, "Starts a playlist, album or song straight away: paste its Spotify link in the button. " + SP_CONNECT],
    ["Spotify vol +", "vol+", {type: "spotify", cmd: "vol_up"}, "Spotify's own volume up 10%. " + SP_CONNECT],
    ["Spotify vol -", "vol-", {type: "spotify", cmd: "vol_down"}, "Spotify's own volume down 10%. " + SP_CONNECT],
    ["Like (keys)", "heart", K("alt+shift+b"), "Likes the song with Spotify's keyboard shortcut, no connecting needed. " + SPOTIFY_FRONT],
    ["Shuffle (keys)", "shuffle", K("ctrl+s"), "Shuffle with Spotify's keyboard shortcut. " + SPOTIFY_FRONT],
  ]],
  ["Discord", [
    ["Mute", "mic", {type: "discord", cmd: "mute"}, "Mutes or unmutes you in Discord. " + DC_CONNECT],
    ["Deafen", "audio", {type: "discord", cmd: "deafen"}, "Deafens or undeafens you in Discord. " + DC_CONNECT],
    ["Leave voice", "power", {type: "discord", cmd: "leave"}, "Leaves the Discord voice channel. " + DC_CONNECT],
    ["Discord", "emoji", OPEN("discord:"), "Opens the Discord app."],
  ]],
  ["Teams", [
    ["Mute", "mic", TEAMS("mute"), "Mutes or unmutes you in the Teams meeting (Ctrl + Shift + M in Teams)."],
    ["Camera", "look", TEAMS("camera"), "Turns your camera on or off in the meeting (Ctrl + Shift + O)."],
    ["Raise hand", "info", TEAMS("hand"), "Raises or lowers your hand (Ctrl + Shift + K)."],
    ["Share", "screen", TEAMS("share"), "Starts sharing your screen (Ctrl + Shift + E)."],
    ["Leave", "power", TEAMS("leave"), "Leaves the call (Ctrl + Shift + H)."],
    ["Answer", "play", TEAMS("accept"), "Answers an incoming call (Ctrl + Shift + S)."],
    ["Decline", "stop", TEAMS("decline"), "Declines an incoming call (Ctrl + Shift + D)."],
    ["Blur", "dark", TEAMS("blur"), "Background blur on or off (Ctrl + Shift + P)."],
  ]],
  ["Home", [
    ["Toggle a light", "info", {type: "home_assistant", cmd: "toggle", entity: ""}, "Switches a light, plug or fan on or off. " + HA_SETUP],
    ["Scene", "play", {type: "home_assistant", cmd: "on", entity: ""}, "Runs a scene or script. " + HA_SETUP],
    ["Sensor", "sum", {type: "home_assistant", cmd: "show", entity: ""}, "Shows a sensor (a temperature, a door) on the bot. " + HA_SETUP],
  ]],
  ["GitHub", [
    ["Reviews", "bug", {type: "github", cmd: "reviews"}, "How many pull requests wait for your review, and their titles, on the bot. " + GH_SETUP],
    ["My PRs", "tasks", {type: "github", cmd: "mine"}, "Your open pull requests on the bot. " + GH_SETUP],
    ["Notifications", "info", {type: "github", cmd: "notifications"}, "How many unread GitHub notifications you have. " + GH_SETUP],
    ["Build", "restart", {type: "github", cmd: "ci"}, "The latest build of your repository: passed, failed or running. " + GH_SETUP],
    ["Review list", "web", {type: "github", cmd: "open_reviews"}, "Opens your review list in the browser."],
  ]],
  ["Tailscale", [
    ["Tailscale", "web", {type: "tailscale", cmd: "toggle"}, "Connects this PC to your tailnet, or disconnects it. " + TS_SETUP],
    ["Devices", "desk", {type: "tailscale", cmd: "status"}, "How many of your devices are online, and their names. " + TS_SETUP],
    ["Is it on?", "info", {type: "tailscale", cmd: "device", device: ""}, "Says whether one device, like a server, is online. Pick it in the button. " + TS_SETUP],
    ["My address", "clip", {type: "tailscale", cmd: "copy_ip"}, "Copies this PC's Tailscale address. " + TS_SETUP],
  ]],
  ["Windows", [
    ["Lock", "lock", {type: "lock"}, "Locks the PC."],
    ["Open app", "web", {type: "app", target: "", exe: "", name: ""}, "Opens an app you pick from the PC's apps, or switches to it if it's already open."],
    ["Screenshot", "snip", K("win+shift+s"), "Snipping tool: pick an area to copy."],
    ["Desktop", "desk", K("win+d"), "Shows the desktop; press again to bring the windows back."],
    ["Files", "folder", K("win+e"), "Opens File Explorer."],
    ["Task Manager", "tasks", K("ctrl+shift+esc"), "Opens Task Manager."],
    ["Clipboard", "clip", K("win+v"), "Clipboard history."],
    ["Emoji", "emoji", K("win+."), "The emoji picker."],
    ["Last window", "swap", K("alt+tab"), "Switches to the window you used before."],
    ["Snap left", "left", K("win+left"), "Snaps the window to the left half."],
    ["Snap right", "right", K("win+right"), "Snaps the window to the right half."],
    ["Next desktop", "right", K("ctrl+win+right"), "Moves to the next virtual desktop."],
    ["Prev desktop", "left", K("ctrl+win+left"), "Moves to the previous virtual desktop."],
    ["Mic off / on", "mic", {type: "mic_mute"}, "Turns the PC's microphone off or on for every app."],
    ["Mute in call", "mic", K("win+alt+k"), "Mutes you in the call you're in, in apps that support it (Windows 11)."],
    ["Screens off", "dark", {type: "screens_off"}, "Turns the monitors off; move the mouse to wake them."],
    ["Studio", "audio", {type: "studio"}, "Studio mode on or off: pauses the wake word and keeps DeskBudai out of the way of music and video work."],
    ["Settings", "gear", K("win+i"), "Opens Windows Settings."],
  ]],
  ["Editing", [
    ["Copy", "clip", K("ctrl+c"), "Copy."],
    ["Paste", "clip", K("ctrl+v"), "Paste."],
    ["Undo", "restart", K("ctrl+z"), "Undo."],
    ["Redo", "swap", K("ctrl+y"), "Redo."],
    ["Save", "new", K("ctrl+s"), "Save."],
    ["Find", "search", K("ctrl+f"), "Find on the page or in the file."],
    ["Refresh", "restart", K("f5"), "Refresh."],
    ["Full screen", "screen", K("f11"), "Full screen on or off."],
  ]],
  ["AI", [
    ["Explain", "info", ASK("Explain this simply:\n\n{clipboard}"), "Explains the copied text; the answer shows on the bot."],
    ["Explain error", "bug", ASK("Explain this error and how to fix it, briefly:\n\n{clipboard}"), "Explains a copied error message."],
    ["Summarise", "sum", ASK("Summarise this in three short points:\n\n{clipboard}"), "Sums up the copied text on the bot."],
    ["Translate", "lang", ASK("Translate this into English:\n\n{clipboard}"), "Translates the copied text; the answer shows on the bot."],
    ["What's on screen?", "look", {type: "screen_ask", prompt: "What's on my screen? Be brief."}, "Sends a screenshot of this PC to the AI and shows its answer. Always asks for a second tap first."],
    ["Fix grammar", "fix", CLIP("Correct the spelling and grammar of this text, keeping its meaning and tone:\n\n{clipboard}"), "Fixes the copied text and puts it back on the clipboard: just paste."],
    ["Shorter", "sum", CLIP("Make this shorter, keeping what matters:\n\n{clipboard}"), "Shortens the copied text, ready to paste."],
    ["More polite", "emoji", CLIP("Rewrite this to sound friendly and polite:\n\n{clipboard}"), "Rewrites the copied text, ready to paste."],
    ["To English", "lang", CLIP("Translate this into English:\n\n{clipboard}"), "Translates the copied text, ready to paste."],
    ["Tidy code", "fix", CLIP("Tidy this code: consistent formatting and clear names, same behaviour. Code only:\n\n{clipboard}"), "Tidies copied code, ready to paste."],
    ["New chat", "new", {type: "reset_chat"}, "Starts a new conversation with the AI."],
    ["Switch AI", "ai", {type: "next_ai"}, "Switches to the next AI you've set up (Claude, ChatGPT, Gemini, Grok)."],
    ["Claude", "ai", OPEN("https://claude.ai"), "Opens Claude in the browser."],
    ["ChatGPT", "ai", OPEN("https://chatgpt.com"), "Opens ChatGPT in the browser."],
    ["Gemini", "ai", OPEN("https://gemini.google.com"), "Opens Gemini in the browser."],
    ["Grok", "ai", OPEN("https://grok.com"), "Opens Grok in the browser."],
  ]],
  ["Timers", [
    ["5 min", "timer", {type: "timer", minutes: 5, label: ""}, "A 5-minute countdown on the bot. Press again to stop it."],
    ["10 min", "timer", {type: "timer", minutes: 10, label: ""}, "A 10-minute countdown. Press again to stop it."],
    ["Focus 25", "timer", {type: "timer", minutes: 25, label: "Focus"}, "25 minutes of focus. Press again to stop it."],
    ["Break 5", "timer", {type: "timer", minutes: 5, label: "Break"}, "A 5-minute break. Press again to stop it."],
    ["Tea", "timer", {type: "timer", minutes: 4, label: "Tea"}, "4 minutes. Press again to stop it."],
    ["1 hour", "timer", {type: "timer", minutes: 60, label: ""}, "An hour. Press again to stop it."],
  ]],
  ["Folders", [
    ["Folder", "folder", {type: "folder", buttons: []}, "An empty folder: a button that opens its own page of up to 5 buttons on the bot. Open it here to fill it."],
    ["Media", "music", {type: "folder", buttons: [
      {id: "x", label: "Play / pause", icon: "play", action: K("playpause")}, {id: "x", label: "Next", icon: "next", action: K("nexttrack")},
      {id: "x", label: "Previous", icon: "prev", action: K("prevtrack")}, {id: "x", label: "Volume up", icon: "vol+", action: {type: "volume", step: 5}},
      {id: "x", label: "Volume down", icon: "vol-", action: {type: "volume", step: -5}}]}, "A folder of media controls: play/pause, next, previous, volume up and down."],
    ["Spotify", "music", {type: "folder", buttons: [
      {id: "x", label: "Spotify", icon: "music", action: OPEN("spotify:")}, {id: "x", label: "Like song", icon: "heart", action: {type: "spotify", cmd: "like"}},
      {id: "x", label: "Shuffle", icon: "shuffle", action: {type: "spotify", cmd: "shuffle"}}, {id: "x", label: "Repeat", icon: "repeat", action: {type: "spotify", cmd: "repeat"}},
      {id: "x", label: "Liked Songs", icon: "heart", action: OPEN("spotify:collection:tracks")}]}, "A Spotify folder: open Spotify, like the song, shuffle, repeat and Liked Songs. Like, shuffle and repeat need Spotify connected in Setup."],
    ["Timers", "timer", {type: "folder", buttons: [
      {id: "x", label: "5 min", icon: "timer", action: {type: "timer", minutes: 5, label: ""}}, {id: "x", label: "10 min", icon: "timer", action: {type: "timer", minutes: 10, label: ""}},
      {id: "x", label: "Focus 25", icon: "timer", action: {type: "timer", minutes: 25, label: "Focus"}}, {id: "x", label: "Break 5", icon: "timer", action: {type: "timer", minutes: 5, label: "Break"}},
      {id: "x", label: "Tea", icon: "timer", action: {type: "timer", minutes: 4, label: "Tea"}}]}, "A folder of timers: 5 and 10 minutes, focus, break and tea."],
    ["AI rewrites", "ai", {type: "folder", buttons: [
      {id: "x", label: "Fix grammar", icon: "fix", action: CLIP("Correct the spelling and grammar of this text, keeping its meaning and tone:\n\n{clipboard}")},
      {id: "x", label: "Shorter", icon: "sum", action: CLIP("Make this shorter, keeping what matters:\n\n{clipboard}")},
      {id: "x", label: "More polite", icon: "emoji", action: CLIP("Rewrite this to sound friendly and polite:\n\n{clipboard}")},
      {id: "x", label: "To English", icon: "lang", action: CLIP("Translate this into English:\n\n{clipboard}")},
      {id: "x", label: "Tidy code", icon: "fix", action: CLIP("Tidy this code: consistent formatting and clear names, same behaviour. Code only:\n\n{clipboard}")}]},
      "A folder of AI rewrites that go back to the clipboard, ready to paste."],
  ]],
  ["Power", [
    ["Restart", "restart", {type: "restart"}, "Restarts the PC. Always asks for a second tap."],
    ["Shut down", "power", {type: "shutdown"}, "Shuts the PC down. Always asks for a second tap."],
    ["Screens off", "dark", {type: "screens_off"}, "Turns the monitors off."],
    ["Lock", "lock", {type: "lock"}, "Locks the PC."],
  ]],
];
let libCat = "Media", libUndo = null;
// the groups the picker sorts the kinds of button into; one that's in none of them goes in the last
const LIB_GROUPS = [
  ["Everyday", ["Media", "Windows", "Editing", "Timers", "Folders", "Power", "Daily Planner", "Web Browser"]],
  ["Chat and Calls", ["Discord", "Teams", "Zoom"]],
  ["Music and Streaming", ["Spotify", "OBS Studio", "Cubase", "Ableton Live", "FL Studio"]],
  ["Design and Video", ["Photoshop", "Lightroom Classic", "Premiere Pro", "After Effects", "DaVinci Resolve", "Illustrator", "Blender", "Figma"]],
  ["Office", ["Word", "Excel", "PowerPoint", "Outlook"]],
  ["Work and Home", ["AI", "GitHub", "VS Code", "Tailscale", "TrueNAS", "Home"]],
];
let libGroup = null; // the open one, "" for none, null for the chosen kind's own
function libGroups() {
  const names = LIB.map((c) => c[0]), g = LIB_GROUPS.map(([n, l]) => [n, l.filter((x) => names.includes(x))]);
  g[g.length - 1][1].push(...names.filter((x) => !LIB_GROUPS.some(([, l]) => l.includes(x))));
  return g;
}
function newBtnId() { return "b_" + Date.now().toString(36) + Math.floor(Math.random() * 1e6).toString(36); }
/** New ids for the buttons in a ready-made folder, so each copy has its own. */
function freshIds(list) { (list || []).forEach((b) => { b.id = newBtnId(); if (b.action && b.action.buttons) freshIds(b.action.buttons); }); }
function openFolder(i) {
  const b = cur().list[i]; if (!b || b.action.type !== "folder") return;
  btnPath.push(i); btnSlot = 0; renderSlots(); renderEditor(); drawPreview();
}
function closeFolder() { if (!btnPath.length) return; btnSlot = btnPath.pop(); renderSlots(); renderEditor(); drawPreview(); }
function renderLibrary() {
  const p = pages[btnPage]; $("library").hidden = !p; if (!p) return;
  const q = $("libFind").value.trim().toLowerCase();
  // the groups drop down to their kinds of button; searching shows every match in one list instead
  const cats = $("libCats"), box = $("libTiles"); cats.textContent = ""; box.textContent = "";
  const tile = (cat, it, ci, ii) => {
    const [name, icon, , what] = it;
    const t = document.createElement("button"); t.className = "tile"; t.title = what;
    t.setAttribute("aria-label", name + (q ? " (" + cat + ")" : "") + ": " + what);
    t.append(iconCanvas(icon, 13, "#ffffff"));
    const s = document.createElement("span"); s.textContent = name; t.append(s);
    if (q) { const c = document.createElement("small"); c.textContent = cat; t.append(c); }
    if (window.kbPicks) kbPicks.mark(t, it);
    t.onclick = () => applyPreset(ci, ii, btnSlot);
    t.onmouseenter = t.onfocus = () => { infoHover = [cat, it]; renderBtnInfo(); };
    t.onmouseleave = t.onblur = () => { if (infoHover && infoHover[1] === it) { infoHover = null; renderBtnInfo(); } };
    t.onpointerdown = (e) => drag.bring(e, t, () => [...$("slots").querySelectorAll(".slot")], () => cur().list.length, (at, room) => applyPreset(ci, ii, at, room));
    return t;
  };
  // (keyboard.js: only what works in Keyboard Mode, while that's what is being looked at)
  const only = !!window.kbPicks && kbPicks.only(), fits = (it) => !only || kbPicks.works(it), has = (cat) => LIB.some((c) => c[0] === cat && c[1].some(fits));
  if (!has(libCat)) { const c = LIB.find((c) => c[1].some(fits)); if (c) { libCat = c[0]; libGroup = null; } }
  if (box.parentElement.classList.contains("librail")) box.parentElement.classList.toggle("found", !!q);
  if (!q) {
    const groups = libGroups().map(([n, l]) => [n, only ? l.filter(has) : l]).filter(([, l]) => l.length || !only); if (libGroup === null) libGroup = groups.find(([, l]) => l.includes(libCat))?.[0] ?? "";
    const again = (sel) => { renderLibrary(); cats.querySelector(sel)?.focus(); };
    groups.forEach(([group, list], gi) => {
      const open = group === libGroup, h = document.createElement("button"); h.type = "button"; h.className = "grp"; h.dataset.group = gi; h.setAttribute("aria-expanded", String(open));
      const n = document.createElement("span"), c = document.createElement("small"); n.textContent = group; c.textContent = list.length; c.title = list.length + " kinds"; h.append(n, c); cats.append(h);
      // opening a group shows its first kind of button straight away
      h.onclick = () => { if (open) libGroup = ""; else { libGroup = group; if (!list.includes(libCat)) libCat = list[0]; } again('[data-group="' + gi + '"]'); };
      if (!open) return;
      const a = document.createElement("div"); a.className = "apps"; cats.append(a);
      for (const cat of list) {
        const b = document.createElement("button"); b.type = "button"; b.className = "cat"; b.dataset.cat = cat; b.textContent = cat;
        if (cat === libCat) b.setAttribute("aria-current", "true");
        b.onclick = () => { libCat = cat; again('[data-cat="' + cat + '"]'); };
        a.append(b);
      }
    });
  }
  LIB.forEach(([cat, items], ci) => {
    if (q) {
      items.forEach((it, ii) => { if (fits(it) && (it[0] + " " + it[3] + " " + cat).toLowerCase().includes(q)) box.append(tile(cat, it, ci, ii)); });
      return;
    }
    const prog = LIB[ci][2];
    if (cat !== libCat) return;
    items.forEach((it, ii) => { if (fits(it)) box.append(tile(cat, it, ci, ii)); });
    if (prog && !only) {
      const w = document.createElement("div"); w.className = "lib-page";
      const mk = document.createElement("button"); mk.className = "btn small"; const have = pages.some((q) => q.title === cat);
      mk.textContent = have ? "Go to its Page" : "Add as a Page"; mk.onclick = () => addProgramPage(ci);
      const s = document.createElement("small"); s.textContent = (have ? "You have a " + cat + " page." : "A new page of the first six, shown by itself while " + cat + " is in front.") + (prog.note ? " " + prog.note : "");
      w.append(mk, s); box.append(w);
    }
  });
  if (q && !box.children.length) { const s = document.createElement("span"); s.className = "hint"; s.textContent = only ? "Nothing that works in Keyboard Mode matches. Show All looks through the rest." : "Nothing matches. Try another word, or set it up yourself below."; box.append(s); }
}
$("libFind").oninput = renderLibrary;
/** A ready-made button goes in place of the one there, or (`between`) beside it with the rest moving along. */
function applyPreset(ci, ii, slot, between) {
  const {p, list, max} = cur(); if (!p) return;
  const [name, icon, action] = LIB[ci][1][ii];
  if (action.type === "folder" && btnPath.length >= 3) { alert("Folders go 3 deep at most."); return; }
  const old = between ? null : list[slot];
  if (!old && list.length >= max) return;
  const b = {id: old ? old.id : newBtnId(), label: name, icon, action: JSON.parse(JSON.stringify(action))};
  freshIds(b.action.buttons);
  if (old) list[slot] = b; else { if (!between) slot = list.length; list.splice(slot, 0, b); }
  libUndo = {page: btnPage, path: btnPath.slice(), slot, old: old ? JSON.parse(JSON.stringify(old)) : null};
  btnSlot = slot; changed(); renderEditor();
  const m = $("libDone"); m.hidden = false; $("libUndo").hidden = false;
  $("libDoneText").textContent = (old ? "Button " + (slot + 1) + " is now " : "Added ") + name + (old ? " (was " + old.label + ")." : " as button " + (slot + 1) + ".");
  if (action.type === "launch" && !action.target) $("ownBox").open = true;
  if (action.type === "launch" && !action.target) $("edFields").querySelector("input")?.focus();
}
$("libUndo").onclick = () => {
  if (!libUndo) return; btnPage = libUndo.page; btnPath = libUndo.path; const {p, list} = cur(); if (!p) return;
  if (libUndo.old) list[libUndo.slot] = libUndo.old; else list.splice(libUndo.slot, 1);
  btnSlot = Math.min(libUndo.slot, Math.max(0, list.length - 1)); libUndo = null; renderButtonsTabs();
  $("libDone").hidden = true; changed(); renderEditor();
};

// ------------------------------------------------------------ apps: "Open an app" buttons, pages for apps ---
let appList = null, appListErr = "";
async function loadApps() {
  if (appList) return appList;
  try { const r = await api("/api/apps"); appList = r.apps || []; appListErr = ""; }
  catch (e) { appList = []; appListErr = String(e.message || e); }
  return appList;
}
const exeOf = (path) => (path || "").split(/[\\/]/).pop().replace(/"/g, "").toLowerCase();
function renderAppPicker(f, b, a) {
  const cho = document.createElement("p"); cho.className = "hint";
  const say = () => cho.textContent = a.target ? "Opens " + (a.name || a.target) + (a.exe ? " (or switches to it if it's open)." : ".") : "Pick an app below.";
  say();
  const find = document.createElement("input"); find.type = "search"; find.placeholder = "Find an app"; find.setAttribute("aria-label", "Find an app");
  const box = document.createElement("div"); box.className = "app-list"; box.setAttribute("role", "listbox");
  const draw = () => {
    box.textContent = "";
    if (!appList) { box.textContent = "Loading the PC's apps…"; return; }
    if (appListErr) { const e = document.createElement("p"); e.className = "hint"; e.style.padding = "6px 10px"; e.textContent = "Couldn't list the apps: " + appListErr + ". Use a program path below."; box.append(e); return; }
    const q = find.value.trim().toLowerCase();
    for (const app of appList.filter((x) => !q || x.name.toLowerCase().includes(q)).slice(0, 200)) {
      const o = document.createElement("button"); o.textContent = app.name; o.setAttribute("aria-pressed", a.target === app.target ? "true" : "false");
      o.onclick = () => {
        a.target = app.target; a.exe = app.exe || ""; a.name = app.name;
        if (!b.label || b.label === "New button" || b.label === "Open app") { b.label = app.name.slice(0, 40); $("edLabel").value = b.label; }
        if (!b.icon) b.icon = "web";
        say(); draw(); changed();
      };
      box.append(o);
    }
  };
  find.oninput = draw;
  f.append(field("App", find, ""), box, cho);
  const path = document.createElement("input"); path.type = "text"; path.value = a.target && !a.target.startsWith("shell:") ? a.target : "";
  path.placeholder = "C:\\Program Files\\App\\app.exe";
  path.oninput = () => { a.target = path.value.trim(); a.exe = a.target.toLowerCase().endsWith(".exe") ? exeOf(a.target) : ""; a.name = a.exe ? a.exe.replace(/\.exe$/, "") : ""; say(); changed(); };
  f.append(field("Or a program or shortcut", path, "The full path of an .exe or a shortcut."));
  const exe = document.createElement("input"); exe.type = "text"; exe.value = a.exe || ""; exe.placeholder = "spotify.exe";
  exe.oninput = () => { a.exe = exe.value.trim().toLowerCase(); say(); changed(); };
  f.append(field("Its program name (optional)", exe, "If it's set and the app is already open, the button switches to it instead of opening another."));
  draw(); loadApps().then(draw);
}

function renderPageApps() {
  const p = pages[btnPage]; $("pageApps").hidden = !p; if (!p) return;
  $("followApps").checked = S.presence ? S.presence.follow_apps !== false : true;
  const box = $("paList"); box.textContent = "";
  p.apps = p.apps || [];
  if (!p.apps.length) { const s = document.createElement("span"); s.className = "hint"; s.textContent = "None yet."; box.append(s); }
  for (const exe of p.apps) {
    const owner = pages.find((q) => q !== p && (q.apps || []).includes(exe));
    const c = document.createElement("button"); c.className = "chip"; c.title = "Remove " + exe;
    c.textContent = exe + (owner ? " (also on " + owner.title + ")" : "");
    const x = document.createElement("span"); x.className = "x"; x.textContent = "×"; c.append(x);
    c.onclick = () => { p.apps = p.apps.filter((e) => e !== exe); queueSave({pages}); renderPageApps(); };
    box.append(c);
  }
  // recent apps first (they have program names), then installed apps whose program name is known
  const sel = $("paPick"); sel.textContent = "";
  sel.append(new Option("Add an app…", ""));
  api("/api/apps/front").then((r) => {
    const recent = (r.recent || []).filter((x) => !p.apps.includes(x.exe));
    if (recent.length) { const g = document.createElement("optgroup"); g.label = "Used lately";
      recent.forEach((x) => g.append(new Option(x.exe + (x.title ? " · " + x.title.slice(0, 40) : ""), x.exe))); sel.append(g); }
    return loadApps();
  }).then((list) => {
    const known = (list || []).filter((x) => x.exe && !p.apps.includes(x.exe));
    if (known.length) { const g = document.createElement("optgroup"); g.label = "Installed";
      known.forEach((x) => g.append(new Option(x.name + " (" + x.exe + ")", x.exe))); sel.append(g); }
  }).catch(() => {});
}
function addPageApp(exe) {
  const p = pages[btnPage]; exe = exeOf(exe.trim()); if (!p || !exe) return;
  if (!/\.exe$/.test(exe)) exe += ".exe";
  p.apps = p.apps || []; if (!p.apps.includes(exe) && p.apps.length < 12) p.apps.push(exe);
  queueSave({pages}); renderPageApps();
}
$("paPick").onchange = () => { if ($("paPick").value) addPageApp($("paPick").value); };
$("paAdd").onclick = () => { addPageApp($("paExe").value); $("paExe").value = ""; };
$("paExe").onkeydown = (e) => { if (e.key === "Enter") $("paAdd").onclick(); };
$("followApps").onchange = (e) => { S.presence.follow_apps = e.target.checked; queueSave({presence: {follow_apps: e.target.checked}}, 0); };
$("crumbBack").onclick = closeFolder;

// ------------------------------------------------------------ Spotify (Integrations page) ---
let spot = null;
async function loadSpotify() {
  try { spot = await api("/api/spotify"); } catch (e) { spot = {error: String(e.message || e)}; }
  renderSpotify();
}
function renderSpotify() {
  if (!spot) return;
  $("spRedirect").value = spot.redirect || ("http://127.0.0.1:" + location.port + "/api/spotify/callback");
  if (document.activeElement !== $("spId")) $("spId").value = (S.spotify && S.spotify.client_id) || "";
  $("npWhere").value = spot.now_playing ? "face" : spot.marquee_always ? "always" : spot.show_song ? "change" : "none";
  $("npWhereHow").textContent = {change: "A line scrolls along the bottom for 25 seconds when a new song or video starts. The face stays.", always: "A line scrolls along the bottom the whole time something plays. The face stays.",
    face: "The cover and the buttons take the face's place while something plays. The face comes back when nothing does, or after 3 minutes paused.", none: "Only on a page of its own, if that's switched on below."}[$("npWhere").value];
  $("spPage").checked = layout.order.includes("music");
  const st = $("spState"); const on = !!spot.connected;
  st.className = "pill " + (on ? "ok" : "");
  st.textContent = on ? "Connected" + (spot.name ? " as " + spot.name : "") : spot.client_id ? "Not connected" : "Needs a Client ID";
  $("spConnect").textContent = on ? "Connect again" : "Connect to Spotify";
  $("spConnect").disabled = !$("spId").value.trim();
  $("spOut").hidden = !on;
  let note = "";
  if (spot.error) note = spot.error;
  else if (on && spot.premium === false) note = "Spotify says this account isn't Premium: liking songs works, but Spotify only lets Premium accounts control playback.";
  else if (on && spot.now && spot.now.song) note = "Playing now: " + spot.now.song + " - " + spot.now.artists + (spot.now.device ? " (on " + spot.now.device + ")" : "");
  else if (on) note = "Nothing is playing right now.";
  $("spNote").textContent = note;
}
$("spCopy").onclick = async () => { try { await navigator.clipboard.writeText($("spRedirect").value); $("spCopy").textContent = "Copied"; } catch { $("spRedirect").select(); } setTimeout(() => $("spCopy").textContent = "Copy", 1500); };
$("spOpenDash").onclick = () => api("/api/spotify/dashboard", {}).catch(() => window.open("https://developer.spotify.com/dashboard"));
$("spId").oninput = () => { $("spConnect").disabled = !$("spId").value.trim(); };
$("spSave").onclick = async () => {
  const id = $("spId").value.trim();
  try { await api("/api/config", {spotify: {client_id: id}}); S.spotify = Object.assign(S.spotify || {}, {client_id: id}); $("spMsg").textContent = "Saved."; loadSpotify(); }
  catch (e) { $("spMsg").textContent = String(e.message || e); }
};
$("spConnect").onclick = async () => {
  const id = $("spId").value.trim();
  try {
    if (!S.spotify || S.spotify.client_id !== id) { await api("/api/config", {spotify: {client_id: id}}); S.spotify = Object.assign(S.spotify || {}, {client_id: id}); }
    const r = await api("/api/spotify/login", {});
    $("spMsg").textContent = r.opened ? "Your browser opened Spotify: agree there, then come back." : "Open this in your browser: " + r.url;
    // look for the sign-in finishing
    let n = 0; const t = setInterval(async () => { n++; await loadSpotify(); if ((spot && spot.connected) || n > 60) { clearInterval(t); if (spot && spot.connected) $("spMsg").textContent = "Connected."; } }, 3000);
  } catch (e) { $("spMsg").textContent = String(e.message || e); }
};
$("spOut").onclick = async () => { await api("/api/spotify/logout", {}).catch(() => {}); $("spMsg").textContent = "Disconnected."; loadSpotify(); };
$("npWhere").onchange = (e) => {
  const v = e.target.value, set = {now_playing: v === "face", marquee_always: v === "always", show_song: v === "change"};
  Object.assign(spot, set); queueSave({spotify: set}, 0); renderSpotify();
  if (v !== "face") api("/api/show", {page: "face"}).catch(() => {}); // so that it's seen straight away
};
$("spPage").onchange = (e) => {
  layout.order = layout.order.filter((x) => x !== "music");
  // straight after the face, where it's one swipe away
  if (e.target.checked) layout.order.unshift("music");
  queueSave({layout}, 0); renderPages(); renderStart(); drawPreview();
};

// ------------------------------------------------------------ Integrations page ---
let integ = null;
// boxes being filled in: what's typed stays, whatever refreshes, until it's saved
const typing = new Set();
for (const id of ["dcId", "haUrl", "ghRepo", "jfUrl", "pxUrl"]) $(id).addEventListener("input", () => typing.add(id));
const fill = (id, v) => { if (!typing.has(id) && document.activeElement !== $(id)) $(id).value = v || ""; };
async function loadIntegrations() {
  // when it can't be asked, what's shown stays: blank boxes could be saved over what's there
  try { integ = await api("/api/integrations"); } catch (e) { setSaved("err", String(e.message || e)); return; }
  spot = integ.spotify || spot; renderSpotify(); renderIntegrations();
}
function pill(id, ok, text) { const p = $(id); p.className = "pill" + (ok ? " ok" : ""); p.textContent = text; }
function secretState(id, saved) { $(id).textContent = saved ? "saved (paste to replace)" : ""; }
function renderIntegrations() {
  if (!integ) return;
  const d = integ.discord || {};
  fill("dcId", d.client_id);
  $("dcRedirect").textContent = d.redirect || "http://127.0.0.1";
  secretState("dcSecretState", d.has_secret);
  pill("dcState", d.connected, d.connected ? "Connected" : d.client_id && d.has_secret ? "Not connected" : "Not set up");
  $("dcOut").hidden = !d.connected; $("dcTest").hidden = !d.connected;
  $("dcConnect").textContent = d.connected ? "Connect again" : "Connect";
  const h = integ.home_assistant || {};
  fill("haUrl", h.url);
  secretState("haTokenState", h.has_token);
  pill("haState", h.connected, h.connected ? "Connected" + (h.name ? " to " + h.name : "") : h.url && h.has_token ? "Can't connect" : "Not set up");
  if (h.error && !$("haMsg").textContent) $("haMsg").textContent = h.error;
  const g = integ.github || {};
  fill("ghRepo", g.repo);
  $("ghWatch").checked = !!g.watch_builds; $("ghParty").checked = g.celebrate !== false; $("ghNeeds").checked = g.needs_you !== false;
  secretState("ghTokenState", g.has_token);
  pill("ghState", !!g.login, g.login ? "Signed in as " + g.login + (g.via === "gh" ? " (GitHub CLI)" : "") : g.via ? "Can't sign in" : "Not set up");
  if (g.error && !$("ghMsg").textContent) $("ghMsg").textContent = g.error;
  renderTail(); renderMore(); renderMedia();
  const c = integ.calls || {};
  $("clOn").checked = c.light !== false;
  pill("clState", c.light !== false, c.light === false ? "Off" : (c.now || []).length ? "On a call" : "On");
  $("clNow").textContent = (c.now || []).length ? "In use now by " + c.now.join(", ") + "." : "No app is using the microphone right now.";
}
async function saveKey(id, input) {
  const v = $(input).value.trim(); if (!v) return;
  await api("/api/integrations/key", {id, value: v}); $(input).value = "";
}
$("dcPortal").onclick = () => api("/api/discord/portal", {}).catch(() => {});
$("dcSave").onclick = async () => {
  try { await api("/api/config", {discord: {client_id: $("dcId").value.trim()}}); typing.delete("dcId"); await saveKey("discord_secret", "dcSecret"); $("dcMsg").textContent = "Saved."; loadIntegrations(); }
  catch (e) { $("dcMsg").textContent = String(e.message || e); }
};
$("dcConnect").onclick = async () => {
  $("dcMsg").textContent = "Saving…";
  try {
    await api("/api/config", {discord: {client_id: $("dcId").value.trim()}}); typing.delete("dcId"); await saveKey("discord_secret", "dcSecret");
    $("dcMsg").textContent = "Look at Discord: allow DeskBudai in the window it shows.";
    const r = await api("/api/discord/connect", {}); $("dcMsg").textContent = "Connected as " + r.name + ".";
  } catch (e) { $("dcMsg").textContent = String(e.message || e); }
  loadIntegrations();
};
$("dcOut").onclick = async () => { await api("/api/discord/disconnect", {}).catch(() => {}); $("dcMsg").textContent = "Disconnected."; loadIntegrations(); };
$("dcTest").onclick = async () => { try { const r = await api("/api/integrations/test", {app: "discord", cmd: "mute"}); $("dcMsg").textContent = r.text; } catch (e) { $("dcMsg").textContent = String(e.message || e); } };
$("haSave").onclick = async () => {
  $("haMsg").textContent = "Testing…";
  try { await api("/api/config", {home_assistant: {url: $("haUrl").value.trim()}}); typing.delete("haUrl"); await saveKey("ha_token", "haToken"); haEntities = null; $("haMsg").textContent = ""; await loadIntegrations();
    if (integ.home_assistant && integ.home_assistant.connected) $("haMsg").textContent = "Connected. Pick lights and scenes for buttons on Pages and buttons."; }
  catch (e) { $("haMsg").textContent = String(e.message || e); }
};
$("ghSave").onclick = async () => {
  $("ghMsg").textContent = "Testing…";
  try { await api("/api/config", {github: {repo: $("ghRepo").value.trim(), watch_builds: $("ghWatch").checked}}); typing.delete("ghRepo"); await saveKey("github_token", "ghToken"); $("ghMsg").textContent = ""; await loadIntegrations();
    if (integ.github && integ.github.login && $("ghRepo").value.trim()) { const r = await api("/api/integrations/test", {app: "github", cmd: "ci"}).catch((e) => ({text: String(e.message || e)})); $("ghMsg").textContent = r.text; } }
  catch (e) { $("ghMsg").textContent = String(e.message || e); }
};
const exeName = (x) => x.trim().toLowerCase().replace(/\.exe$/, "");
const STUDIO_NAMES = {cubase: "Cubase", "adobe premiere": "Adobe Premiere", resolve: "DaVinci Resolve"};
function renderStudio() {
  const st = S.studio || {}, apps = st.apps || [], nice = (a) => STUDIO_NAMES[a] || a;
  $("studioOn").checked = $("barStudioOn").checked = !!st.on; $("studioBar").checked = !!st.bar; $("barStudio").hidden = !st.bar; $("studioAuto").checked = st.auto !== false;
  pill("stPill", !!st.on, st.on ? "On" + (st.open ? ", " + nice(st.open) + " is open" : "") : "Off");
  const box = $("stApps"); box.textContent = "";
  for (const a of apps) { const c = document.createElement("button"); c.className = "chip"; c.title = "Remove " + nice(a); c.textContent = nice(a);
    const x = document.createElement("span"); x.className = "x"; x.textContent = "×"; c.append(x);
    c.onclick = () => saveStudio(apps.filter((e) => e !== a)); box.append(c); }
}
function saveStudio(apps) { S.studio.apps = apps; queueSave({studio: {auto: S.studio.auto !== false, apps}}, 0); renderStudio(); if ($("devStudio").open) studioPicks(); }
function addStudio(n) { n = exeName(n); $("stErr").textContent = ""; const a = (S.studio || {}).apps || []; if (n && !a.includes(n)) saveStudio([...a, n]); }
$("studioOn").onchange = (e) => api("/api/studio", {on: e.target.checked}).catch((x) => setSaved("err", x.message));
$("barStudioOn").onchange = (e) => { $("studioOn").checked = e.target.checked; $("studioOn").onchange(e); };
$("studioBar").onchange = (e) => { S.studio.bar = e.target.checked; queueSave({studio: {bar: S.studio.bar}}, 0); renderStudio(); };
$("studioAuto").onchange = (e) => { S.studio.auto = e.target.checked; queueSave({studio: {auto: e.target.checked, apps: S.studio.apps}}, 0); };
$("stPick").onchange = (e) => { if (e.target.value) addStudio(e.target.value); e.target.value = ""; };
$("stBrowse").onclick = () => { $("stErr").textContent = ""; $("stFile").value = ""; $("stFile").click(); };
$("stFile").onchange = (e) => {
  const f = e.target.files[0]; if (!f) return;
  if (/\.exe$/i.test(f.name)) addStudio(f.name); else $("stErr").textContent = "That isn't a program file. Pick the one that ends in .exe.";
};
// programs to choose from: open now or used lately, then the installed ones whose program name is known
async function studioPicks() {
  const sel = $("stPick"), have = (x) => ((S.studio || {}).apps || []).some((a) => exeName(x).startsWith(exeName(a)));
  const group = (label, list) => { const g = document.createElement("optgroup"); g.label = label;
    for (const [exe, text] of list) if (!have(exe)) g.append(new Option(text, exeName(exe))); if (g.children.length) sel.append(g); };
  const r = await api("/api/apps/front").catch(() => ({})), all = await loadApps().catch(() => []);
  while (sel.children.length > 1) sel.lastChild.remove();
  const open = r.open || [], late = (r.recent || []).filter((x) => !open.some((o) => exeName(o.exe) === exeName(x.exe)));
  const line = (x) => [x.exe, exeName(x.exe) + (x.title ? " · " + x.title.slice(0, 40) : "")];
  group("Open now", open.map(line)); group("Used lately", late.map(line));
  group("Installed", (all || []).filter((x) => x.exe).map((x) => [x.exe, x.name + " (" + x.exe + ")"]));
}
$("devStudio").addEventListener("toggle", () => { if ($("devStudio").open) studioPicks(); });
function renderTail() {
  const t = (integ && integ.tailscale) || {}, peers = t.peers || [], on = peers.filter((p) => p.online).length;
  pill("tsState", !!t.connected, t.connected ? "Connected, " + on + " of " + peers.length + " online" : !t.installed ? "Not installed" : t.state === "NeedsLogin" ? "Needs signing in" : t.error ? "Not running" : "Off");
  const rows = (id, list) => { const e = $(id); e.textContent = ""; for (const r of list) for (const [i, x] of r.entries()) { const c = document.createElement(i ? "div" : "span"); if (x instanceof Node) c.append(x); else c.textContent = x; e.append(c); } };
  rows("tsMe", t.name ? [["This PC", t.name], ...(t.ip ? [["Its address", t.ip]] : [])] : []);
  rows("tsPeers", peers.map((p) => { const d = document.createElement("i"); d.className = "dot " + (p.online ? "on" : ""); return [d, p.name + (p.os ? " (" + p.os + ")" : ""), p.ip, p.online ? "online" : "offline"]; }));
  $("tsToggle").textContent = t.connected ? "Disconnect" : "Connect"; $("tsToggle").classList.toggle("primary", !t.connected);
  $("tsToggle").disabled = !t.installed || t.state === "NeedsLogin"; $("tsCopy").disabled = !t.ip;
  if (t.error) $("tsMsg").textContent = t.error; else if (!t.installed && integ) $("tsMsg").textContent = "Get it from tailscale.com, sign in, then press Check again.";
}
async function tailDo(cmd) {
  $("tsMsg").textContent = cmd ? "Working…" : "Checking…";
  let m = ""; if (cmd) try { m = (await api("/api/integrations/test", {app: "tailscale", cmd})).text; } catch (e) { m = String(e.message || e); }
  $("tsMsg").textContent = ""; await loadIntegrations(); if (m) $("tsMsg").textContent = m;
}
$("tsToggle").onclick = () => tailDo(integ && integ.tailscale && integ.tailscale.connected ? "disconnect" : "connect");
$("tsCopy").onclick = () => tailDo("copy_ip"); $("tsAgain").onclick = () => tailDo("");
$("ghNeeds").onchange = (e) => queueSave({github: {needs_you: e.target.checked}}, 0);
$("ghParty").onchange = (e) => queueSave({github: {celebrate: e.target.checked}}, 0);
$("ghWatch").onchange = (e) => queueSave({github: {watch_builds: e.target.checked}}, 0);
$("clOn").onchange = (e) => { queueSave({calls: {light: e.target.checked}}, 0); setTimeout(loadIntegrations, 800); };
// remember which sections are open
document.querySelectorAll("details.integ").forEach((d) => {
  try { const o = localStorage.getItem("integ-open-" + d.id); if (o) d.open = o === "1"; } catch {}
  d.addEventListener("toggle", () => { try { localStorage.setItem("integ-open-" + d.id, d.open ? "1" : "0"); } catch {} });
});

// Home Assistant entities, for its buttons
let haEntities = null;
async function loadHaEntities() {
  if (haEntities) return haEntities;
  try { haEntities = (await api("/api/ha/entities")).entities || []; } catch (e) { haEntities = {error: String(e.message || e)}; }
  return haEntities;
}
function renderHaPicker(f, b, a) {
  const cmd = document.createElement("select");
  for (const [v, t] of [["toggle", "Switch on or off"], ["on", "Turn on"], ["off", "Turn off"], ["show", "Show its state on the bot"]]) cmd.append(new Option(t, v));
  cmd.value = a.cmd || "toggle"; cmd.onchange = () => { a.cmd = cmd.value; changed(); };
  f.append(field("What it does", cmd, "Scenes and scripts run, whichever you pick."));
  const find = document.createElement("input"); find.type = "search"; find.placeholder = "Find a light, plug, scene or sensor"; find.setAttribute("aria-label", "Find an entity");
  const box = document.createElement("div"); box.className = "app-list";
  const chosen = document.createElement("p"); chosen.className = "hint"; chosen.textContent = a.entity ? "Chosen: " + a.entity : "Pick one below.";
  const draw = () => {
    box.textContent = "";
    if (!haEntities) { box.textContent = "Loading from Home Assistant…"; return; }
    if (haEntities.error) { const e = document.createElement("p"); e.className = "hint"; e.style.padding = "6px 10px"; e.textContent = haEntities.error + ". Set it up on the Integrations page."; box.append(e); return; }
    const q = find.value.trim().toLowerCase();
    for (const en of haEntities.filter((x) => !q || (x.name + " " + x.id).toLowerCase().includes(q)).slice(0, 150)) {
      const o = document.createElement("button"); o.textContent = en.name + " · " + en.id + " (" + en.state + ")";
      o.setAttribute("aria-pressed", a.entity === en.id ? "true" : "false");
      o.onclick = () => { a.entity = en.id; chosen.textContent = "Chosen: " + en.id;
        if (!b.label || b.label === "New button" || b.label.startsWith("Toggle a") || b.label === "Scene" || b.label === "Sensor") { b.label = String(en.name).slice(0, 40); $("edLabel").value = b.label; }
        draw(); changed(); };
      box.append(o);
    }
  };
  find.oninput = draw;
  f.append(field("Entity", find, ""), box, chosen);
  draw(); loadHaEntities().then(draw);
}

// ------------------------------------------------------------ what a button does (right-hand pane) ---
const KEY_NAMES = {playpause: "Play/Pause", nexttrack: "Next track", prevtrack: "Previous track", mediastop: "Stop", volumeup: "Volume up",
  volumedown: "Volume down", volumemute: "Mute", win: "Windows key", ctrl: "Ctrl", shift: "Shift", alt: "Alt", esc: "Esc", enter: "Enter",
  left: "Left arrow", right: "Right arrow", insert: "Insert", delete: "Delete", backspace: "Backspace", space: "Space", tab: "Tab", "num*": "Num *", "num/": "Num /", "num.": "Num .", numplus: "Num +", numminus: "Num -", num0: "Num 0", num1: "Num 1", num3: "Num 3", num7: "Num 7", up: "Up arrow", down: "Down arrow", printscreen: "Print Screen", pageup: "Page Up", pagedown: "Page Down"};
const keyText = (k) => (k || "").split("+").map((p) => KEY_NAMES[p.trim().toLowerCase()] || (p.trim().length === 1 ? p.trim().toUpperCase() : p.trim())).join(" + ");
const asked = (p) => { const t = (p || "").replace(/\{clipboard\}/g, "[the text you copied]").trim(); return t.length > 140 ? t.slice(0, 140) + "…" : t; };
function presetFor(a) {
  const j = JSON.stringify(a, Object.keys(a).filter((k) => k !== "confirm").sort());
  for (const [cat, items] of LIB) for (const it of items) {
    const b = it[2]; if (JSON.stringify(b, Object.keys(b).sort()) === j) return [cat, it];
  }
  return null;
}
// [what it does, how it does it]
function describeAction(a) {
  if (!a) return ["", ""];
  const tgt = (a.target || "").trim();
  switch (a.type) {
    case "key": return [a.keys ? (a.app ? "Brings the program to the front and presses its keys." : "Presses keys on the PC, as if you typed them.") : "Presses keys on the PC: none set yet.", a.keys ? "Keys: " + keyText(a.keys) : ""];
    case "launch": {
      let what = !tgt ? "nothing yet: add a web address, Spotify link or program under What to open"
        : tgt === "spotify:" ? "the Spotify app" : tgt.startsWith("spotify:search:") ? "a Spotify search for the text you copied"
        : tgt.startsWith("spotify:") || tgt.startsWith("https://open.spotify.com/") ? "this in the Spotify app" : /^https?:/.test(tgt) ? "this page in your browser" : "this program or file";
      return ["Opens " + what + ".", tgt ? "Opens: " + tgt.replace("{clipboard}", "[the text you copied]") : ""]; }
    case "volume": return [`Turns the PC's volume ${(a.step ?? 5) >= 0 ? "up" : "down"} by ${Math.abs(a.step ?? 5)}%.`, ""];
    case "claude": return ["Asks the AI and shows its answer on the bot (it can read it out too).", "Asks: " + asked(a.prompt)];
    case "ai_clip": return ["Sends the text you copied to the AI and puts its answer back on the clipboard. Copy, press, then paste.", "Asks: " + asked(a.prompt)];
    case "screen_ask": return ["Takes a screenshot of every monitor, sends it to the AI you use, and shows the answer on the bot. Always asks for a second tap first.", "Asks: " + asked(a.prompt)];
    case "next_ai": return ["Switches to the next AI you've set up (Claude, ChatGPT, Gemini, Grok). The bot shows which one it's using now.", ""];
    case "timer": return [`Starts a ${a.minutes ?? 5}-minute countdown on the bot's top bar, with a sound when it ends. Press again to stop it.`, a.label ? "Shows: Time's up: " + a.label : ""];
    case "mic_mute": return ["Turns the PC's microphone off, or back on, for every app at once.", "Windows only."];
    case "screens_off": return ["Turns the PC's monitors off. Move the mouse or press a key to wake them.", "Windows only."];
    case "lock": return ["Locks the PC (like Windows + L).", ""];
    case "folder": return ["Opens a page of more buttons on the bot, with Back first. Double-click it here, or use Open the folder, to change what's inside.", (a.buttons || []).length + " buttons inside" + ((a.buttons || []).length ? ": " + a.buttons.map((x) => x.label).join(", ") : "")];
    case "spotify": return [({playpause: "Plays or pauses Spotify", next: "Skips to the next song on Spotify", prev: "Goes back a song on Spotify", like: "Likes the song Spotify is playing (or unlikes it)",
      shuffle: "Turns Spotify's shuffle on or off", repeat: "Steps Spotify's repeat: off, the playlist, this song", vol_up: "Turns Spotify's own volume up 10%", vol_down: "Turns Spotify's own volume down 10%",
      now: "Shows the song and artist on the bot", play: "Starts this on Spotify"}[a.cmd] || "Controls Spotify") + ", without Spotify being in front. Needs Spotify connected on the Integrations page.", a.cmd === "play" && a.uri ? "Plays: " + a.uri : ""];
    case "discord": return [({mute: "Mutes or unmutes you in Discord", deafen: "Deafens or undeafens you in Discord", leave: "Leaves the Discord voice channel"}[a.cmd] || "Controls Discord") + ", without Discord being in front. " + DC_CONNECT, ""];
    case "teams": { const t = (TEAMS_CMDS.find((x) => x[0] === a.cmd) || ["", "Controls Teams"])[1];
      return [t + " in Teams: Teams comes to the front for a moment, presses its own shortcut, and the window you were using comes back.", ""]; }
    case "home_assistant": return [a.cmd === "show" ? "Shows this on the bot, like \"Office: 21.5 °C\"." : a.cmd === "on" ? "Turns this on (or runs it, for a scene or script)." : a.cmd === "off" ? "Turns this off." : "Switches this on or off (or runs it, for a scene or script).",
      a.entity ? "Home Assistant: " + a.entity : "No entity chosen yet."];
    case "github": return [((GITHUB_CMDS.find((x) => x[0] === a.cmd) || ["", "GitHub"])[1]) + ".", GH_SETUP];
    case "tailscale": return [((TS_CMDS.find((x) => x[0] === a.cmd) || ["", "Tailscale"])[1]) + (a.cmd === "device" ? ": " + (a.device || "none chosen yet") : "") + ".", TS_SETUP];
    case "day": return [((DAY_CMDS.find((x) => x[0] === a.cmd) || ["", "My day"])[1]) + ", on the bot.", DAY_SETUP];
    case "celebrate": return ["Confetti on the bot and the Windows Companion, with a sound: " + (PARTY_SOUNDS.find((x) => x[0] === (a.sound || "applause")) || ["", "Applause"])[1] + ".", ""];
    case "focus": return ["Starts a focus session: work, a short break, and work again. Press again to stop it.", ""];
    case "task_group": return ["Starts one of your task groups. Press again to end it.", "Set it up under Task Groups."];
    case "truenas": return [((NAS_CMDS.find((x) => x[0] === a.cmd) || ["", "TrueNAS"])[1]) + ".", NAS_SETUP];
    case "obs": return [((OBS_CMDS.find((x) => x[0] === a.cmd) || ["", "OBS"])[1]) + (a.cmd === "scene" ? ": " + (a.scene || "none chosen yet") : "") + "." + (a.cmd === "stream" ? " Always asks for a second tap." : ""), OBS_SETUP];
    case "app": return [a.target ? "Opens " + (a.name || "the app") + (a.exe ? ", or switches to it when it's already open." : ".") : "Opens an app: none chosen yet.", a.exe ? "Program: " + a.exe : ""];
    case "studio": return ["Switches Studio mode on or off: the wake word is paused and DeskBudai keeps out of the way of music and video work.", ""];
    case "reset_chat": return ["Starts a new conversation with the AI, forgetting the earlier one.", ""];
    case "restart": return ["Restarts the PC. Always asks for a second tap.", ""];
    case "shutdown": return ["Shuts the PC down. Always asks for a second tap.", ""];
    case "shell": return ["Runs a program on the PC.", (a.argv || []).length ? "Runs: " + a.argv.join(" ") : "No program set yet."];
  }
  return ["", ""];
}
let infoHover = null;
// The description's place is as tall as the longest ready-made one at this width, so nothing under it moves from one to the next.
let infoFor = "";
function sizeBtnInfo() {
  const box = $("btnInfo"), wide = box.clientWidth; if (!wide) return;
  const key = wide + " " + getComputedStyle(box).fontSize + " " + LIB.reduce((n, [, items]) => n + items.length, 0); if (key === infoFor) return;
  infoFor = key;
  const twin = box.cloneNode(false); twin.removeAttribute("id"); twin.removeAttribute("role"); twin.removeAttribute("aria-live"); twin.setAttribute("aria-hidden", "true");
  twin.style.cssText = "position:absolute;visibility:hidden;height:auto;width:" + box.offsetWidth + "px"; box.after(twin);
  let most = 0;
  for (const [cat, items] of LIB) for (const it of items) { fillBtnInfo(twin, "Ready-made · " + cat, it[0], null, it[3], describeAction(it[2])[1], true); most = Math.max(most, twin.offsetHeight); }
  twin.remove(); box.style.height = Math.ceil(most) + "px";
}
new ResizeObserver(sizeBtnInfo).observe($("btnInfo"));
document.fonts.ready.then(() => { infoFor = ""; sizeBtnInfo(); });
function fillBtnInfo(box, from, title, icon, what, how, room) {
  box.textContent = "";
  const h = document.createElement("div"); h.className = "bi-head";
  if (icon || room) h.append(icon ? iconCanvas(icon, 13, "#ffffff") : document.createElement("canvas"));
  const t = document.createElement("b"); t.textContent = title; h.append(t);
  const f = document.createElement("small"); f.textContent = from;
  const w = document.createElement("p"); w.textContent = what;
  box.append(f, h, w);
  if (how) { const x = document.createElement("p"); x.className = "bi-how"; x.textContent = how; box.append(x); }
}
function renderBtnInfo() {
  const box = $("btnInfo"); if (!box) return;
  const {p, list, where} = cur(); const b = p && list[btnSlot];
  const show = section === "buttons" && !!p;
  box.hidden = !show; if (!show) return;
  sizeBtnInfo();
  let title, what, how, from, icon;
  if (infoHover) {
    const [cat, it] = infoHover; title = it[0]; icon = it[1]; from = "Ready-made · " + cat;
    what = it[3]; how = describeAction(it[2])[1];
  } else if (b) {
    const pre = presetFor(b.action || {}); const d = describeAction(b.action);
    title = b.label; icon = b.icon; from = "Button " + (btnSlot + 1) + " in " + where + (pre ? " · ready-made" : "");
    what = pre ? pre[1][3] : d[0]; how = d[1];
    if (b.action && b.action.confirm && !["restart", "shutdown", "screen_ask"].includes(b.action.type)) how = (how ? how + " · " : "") + "Asks for a second tap.";
  } else {
    title = "Empty place"; from = where; what = "Pick a ready-made button for it, or press Make my own. Point at a ready-made button to see what it does."; how = "";
  }
  fillBtnInfo(box, from, title, icon, what, how); box.scrollTop = 0;
}

// ------------------------------------------------------------ face, display, sound ---
const STYLES = [["Classic", 0], ["Mecha", 1], ["Flow", 2]];
const EYES = [[-1, "Style colour"], [0xf6f6f8, "White"], [0xbfe3ff, "Ice"], [0x54d6ff, "Cyan"], [0x7af0c0, "Mint"], [0x6ee36e, "Green"],
  [0xffba38, "Amber"], [0xff7a5c, "Coral"], [0xff8fc0, "Pink"], [0xb9a3ff, "Lavender"]];
// The style and eye colour choices, for the bot (Appearance) and the Windows Companion.
function lookPicker(st, sw, look, on, set) {
  st.textContent = "";
  for (const [name, n] of STYLES) {
    const b = document.createElement("button"); b.className = "style"; b.disabled = !on;
    b.setAttribute("aria-pressed", look && look.theme === n ? "true" : "false");
    const c = document.createElement("canvas"); c.width = 240; c.height = 240;
    const x = c.getContext("2d"); x.scale(0.5, 0.5); x.fillStyle = "#000"; x.fillRect(0, 0, 480, 480);
    drawFace(x, n, look ? look.eye : -1);
    b.append(c, name); b.onclick = () => set({theme: n});
    st.append(b);
  }
  sw.textContent = "";
  for (const [rgb, name] of EYES) {
    const b = document.createElement("button"); b.className = "swatch" + (rgb < 0 ? " def" : ""); b.disabled = !on;
    if (rgb >= 0) b.style.background = hex(rgb);
    b.title = name; b.setAttribute("aria-label", name);
    b.setAttribute("aria-pressed", look && nearEye(look.eye, rgb) ? "true" : "false");
    b.onclick = () => set({eye: rgb});
    sw.append(b);
  }
}
function renderFace() {
  const on = !!dev; $("faceOff").hidden = on;
  const set = (c) => { saveDevice(c); renderFace(); drawPreview(); if (window.renderHome) renderHome(); };
  lookPicker($("styles"), $("swatches"), dev, on, set);
}
// the bot keeps colours as RGB565, so they come back slightly changed
function nearEye(a, b) { if (a < 0 || b < 0) return a === b;
  return Math.abs((a >> 16) - (b >> 16)) < 9 && Math.abs(((a >> 8) & 255) - ((b >> 8) & 255)) < 5 && Math.abs((a & 255) - (b & 255)) < 9; }
const hex = (n) => "#" + n.toString(16).padStart(6, "0");
function throttle(fn, ms) { let t = 0, last = null, timer = null;
  return (v) => { last = v; const now = Date.now(); if (now - t >= ms) { t = now; fn(v); } else { clearTimeout(timer); timer = setTimeout(() => { t = Date.now(); fn(last); }, ms); } }; }
const sendBright = throttle((v) => saveDevice({brightness: v}), 120);
const sendVol = throttle((v) => saveDevice({volume: v}), 120);
$("bright").oninput = (e) => { touched = Date.now(); $("brightV").textContent = e.target.value + "%"; sendBright(+e.target.value); };
$("vol").oninput = (e) => { touched = Date.now(); $("volV").textContent = e.target.value + "%"; sendVol(+e.target.value); };
$("screenOff").onchange = (e) => saveDevice({screen_off: +e.target.value});
$("pcSleep").onchange = (e) => { S.presence.sleep_with_pc = e.target.checked; $("pcAway").disabled = !e.target.checked; queueSave({presence: {sleep_with_pc: e.target.checked, away_min: +$("pcAway").value}}, 0); };
async function tryUpgrade() { try { await api("/api/party", {updated: true, upgrade: $("upStyle").value}); $("ptMsg").textContent = ""; } catch (e) { $("ptMsg").textContent = String(e.message || e); } }
// ---- idle animations: the sliders go from seldom to often ----
const ID_EVERY = [300, 180, 120, 90, 60, 45, 35, 25, 20, 15, 10], ID_PLAY = [30, 20, 12, 8, 5, 3, 2, 1];
const ID_FACE = [["look", "Look round the room", "Left, right and back"], ["double", "Double take", "Looks away, then back with wide eyes"], ["think", "Think", "Gazes up and away"], ["curious", "Curious", "One eye bigger than the other"], ["smile", "Smile", "A happy face for a moment"], ["laugh", "Laugh", "A little chuckle"], ["wink", "Wink", "Just the one"], ["nod", "Nod", "Yes"], ["shake", "Shake its head", "No"], ["yawn", "Yawn", "Now and then, not only before a nap"], ["level", "Level Up", "Little pieces of experience, then a jump for joy"], ["evolve", "Evolution", "Turns into an egg and hatches"], ["power", "Power Up", "Blazes and builds up power"], ["naps", "Naps", "Counts sheep and dozes off. Switch it off to keep it awake"]];
const ID_GAMES = [["ball", "Ball", "One bounces past"], ["peek", "Peekaboo", "Hides, peeps and pops up"], ["dance", "Dance", "Hops to a few notes"], ["firefly", "Firefly", "Chases it until it's dizzy"], ["swap", "Eye swap", "The eyes change places"], ["knock", "Knock on the side", "Rattles its window"], ["topple", "Fall over", "Tips its window right over"]];
// the number the bot and companion know each one by: its place in the bridge's list, games from 16
const ID_NUM = {laugh: 0, curious: 1, wink: 2, yawn: 3, smile: 4, look: 5, double: 6, think: 7, shake: 8, nod: 9, level: 11, evolve: 12, power: 13, ball: 16, peek: 17, dance: 18, firefly: 19, swap: 20, knock: 21, topple: 22};
const idNear = (l, v) => l.reduce((b, x, i) => Math.abs(x - v) < Math.abs(l[b] - v) ? i : b, 0);
function idWords() {
  const e = ID_EVERY[+$("idEvery").value], m = +$("idMany").value, p = ID_PLAY[+$("idPlay").value];
  $("idEveryV").textContent = "About every " + (e < 60 ? e + " seconds" : e === 60 ? "minute" : e / 60 + " minutes") + " while it's awake";
  $("idManyV").textContent = m === 1 ? "One each time" : m + " each time, one after another";
  const s = +$("idPace").value; $("idPaceV").textContent = s === 100 ? "Normal." : `${s}% of normal speed.`;
  $("idPlayV").textContent = "About every " + (p === 1 ? "minute" : p + " minutes") + " while you're using the PC";
}
function renderIdle() {
  const c = S.idle || {every: 35, many: 1, play_every: 5, off: []};
  for (const [id, v] of [["idEvery", idNear(ID_EVERY, c.every)], ["idMany", c.many], ["idPlay", idNear(ID_PLAY, c.play_every)], ["idPace", c.pace || 100]]) if (document.activeElement !== $(id)) $(id).value = v;
  for (const [at, list] of [["idFace", ID_FACE], ["idGames", ID_GAMES]]) {
    if (!$(at).children.length) for (const [k, name, what] of list) {
      const d = document.createElement("div"); d.className = "line"; d.innerHTML = '<div class="what"><b></b><small></small></div><label class="switch"><input type="checkbox"><span></span></label>';
      d.querySelector("b").textContent = name; d.querySelector("small").textContent = what; const box = d.querySelector("input"); box.dataset.k = k; box.setAttribute("aria-label", name);
      box.onchange = () => { const off = new Set(S.idle.off); box.checked ? off.delete(k) : off.add(k); idSave({off: [...off]}); };
      if (k in ID_NUM) { const b = document.createElement("button"); b.className = "btn small"; b.textContent = "Play"; b.dataset.idle = k; b.setAttribute("aria-label", "Play " + name);
        b.onclick = () => api("/api/idle/play", {n: ID_NUM[k]}).catch((e) => setSaved("err", e.message || String(e))); d.querySelector(".switch").before(b); }
      $(at).append(d);
    }
    for (const b of $(at).querySelectorAll("input")) b.checked = !c.off.includes(b.dataset.k);
  }
  idWords();
}
function idSave(ch) { S.idle = {...S.idle, ...ch}; queueSave({idle: ch}, 300); renderIdle(); }
for (const id of ["idEvery", "idMany", "idPlay", "idPace"]) $(id).oninput = idWords;
$("idPace").onchange = (e) => idSave({pace: +e.target.value});
$("idEvery").onchange = (e) => idSave({every: ID_EVERY[+e.target.value]});
$("idMany").onchange = (e) => idSave({many: +e.target.value});
$("idPlay").onchange = (e) => idSave({play_every: ID_PLAY[+e.target.value]});
$("idUsual").onclick = () => { document.activeElement.blur(); idSave({every: 35, many: 1, play_every: 5, pace: 100, off: []}); };
$("upStyle").onchange = (e) => { S.upgrade = e.target.value; queueSave({party: {upgrade: e.target.value}}, 0); };
$("upSound").onchange = (e) => { S.upgrade_sound = e.target.checked; queueSave({party: {upgrade_sound: e.target.checked}}, 0); };
$("upTry").onclick = tryUpgrade;
$("pcAway").onchange = (e) => { S.presence.away_min = +e.target.value; queueSave({presence: {sleep_with_pc: $("pcSleep").checked, away_min: +e.target.value}}, 0); };
$("cues").onchange = (e) => saveDevice({cues: e.target.checked});
$("motion").onchange = (e) => saveDevice({motion: e.target.checked});
$("wake").onchange = (e) => saveDevice({wake_word: e.target.checked});
function paceLabel() {
  const d = Math.round((+$("pace").value - 1.12) * 100); // (1.12 is how it comes)
  $("paceV").textContent = d === 0 ? "Usual" : Math.abs(d) + "% " + (d > 0 ? "slower" : "faster");
}
$("pace").oninput = paceLabel;
$("pace").onchange = (e) => { S.voice.pace = +e.target.value; queueSave({voice: {pace: +e.target.value}}, 0); };
$("aictl").onchange = (e) => { S.voice.ai_control = e.target.checked; queueSave({voice: {ai_control: e.target.checked}}, 0); };
$("vquiet").onchange = (e) => { S.voice.quiet_controls = e.target.checked; queueSave({voice: {quiet_controls: e.target.checked}}, 0); };
$("vcmd").onchange = (e) => { S.voice.commands = e.target.checked; queueSave({voice: {commands: e.target.checked}}, 0); };
$("speak").onchange = (e) => queueSave({voice: {speak: e.target.value}}, 0);
$("sttWith").onchange = (e) => queueSave({voice: {questions_with: e.target.value}}, 0);
// Windows asks for an administrator to block the speech program from the network, so say why first
const PK_WHY = "Windows will ask permission so speech stays on this PC only.";
async function pkRun(what) {
  try { await api("/api/build", {what}); }
  catch (e) { $("pkState").textContent = e.message; }
}
$("pkGet").onclick = () => { if (confirm(PK_WHY)) pkRun("install_parakeet"); };
$("pkAllow").onclick = () => { if (confirm(PK_WHY)) pkRun("speech_firewall"); };
/** A PC that already has Parakeet is asked once, when the page is opened; the button stays for later. */
let pkAsked = false;
function pkOffer() {
  if (pkAsked || !S.voice.parakeet_ask || S.job || localStorage.getItem("pkAsked")) return;
  pkAsked = true;
  setTimeout(() => { localStorage.setItem("pkAsked", "1"); if (confirm(PK_WHY)) pkRun("speech_firewall"); }, 800);
}
$("voice").onchange = (e) => queueSave({voice: {voice: e.target.value}}, 0);
/** Where each kind of sound plays now, whichever way it was chosen. */
function mixNow() { const v = S.voice, o = v.output || "bot"; return o === "mixed" ? {speech: "pc", listen: "bot", alerts: "bot", ...(v.mix || {})} : o === "both" ? {speech: "both", listen: "bot", alerts: "bot"} : {speech: o, listen: o, alerts: o}; }
function usesPc() { const v = S.voice, m = v.mix || {}; return v.output === "pc" || v.output === "both" || (v.output === "mixed" && ["speech", "listen", "alerts"].some((k) => m[k] && m[k] !== "bot")); }
function renderOut() {
  const o = S.voice.output === "both" ? "mixed" : (S.voice.output || "bot");
  $("outWhere").value = o;
  const m = mixNow();
  for (const sel of document.querySelectorAll(".mixSel")) {
    if (!sel.options.length) sel.innerHTML = '<option value="bot">The bot</option><option value="pc">The PC</option><option value="both">Both</option>';
    sel.value = m[sel.dataset.k] || "bot";
  }
  $("pcVolRow").hidden = !usesPc(); loadPcDevices();
}
$("outWhere").onchange = (e) => {
  S.voice.output = e.target.value;
  const ch = {output: e.target.value};
  if (e.target.value === "mixed") { S.voice.mix = S.voice.mix || {speech: "pc", listen: "bot", alerts: "bot"}; ch.mix = S.voice.mix; }
  queueSave({voice: ch}, 0); renderOut();
};
for (const sel of document.querySelectorAll(".mixSel")) sel.onchange = () => {
  const m = S.voice.mix = {...mixNow(), [sel.dataset.k]: sel.value}, all = m.speech;
  // (all in one place is the same as choosing that for everything)
  S.voice.output = all !== "both" && m.listen === all && m.alerts === all ? all : "mixed";
  queueSave({voice: {output: S.voice.output, mix: m}}, 0); renderOut();
};
$("pcDev").onchange = (e) => { S.voice.pc_device = e.target.value; queueSave({voice: {pc_device: e.target.value}}, 0); };
const pcVolLabel = () => { $("pcVolV").textContent = Math.round($("pcVol").value * 100) + "%"; };
$("pcVol").oninput = pcVolLabel;
$("pcVol").onchange = (e) => { S.voice.pc_volume = +e.target.value; queueSave({voice: {pc_volume: +e.target.value}}, 0); };
$("langs").onchange = (e) => { S.voice.languages = e.target.checked; queueSave({voice: {languages: e.target.checked}}, 0); };
$("pcTest").onclick = async () => { $("sdErr").textContent = "";
  try { await api("/api/audio-test", {}); } catch (e) { $("sdErr").textContent = e.message; } };
let pcDevsLoaded = false;
async function loadPcDevices() {
  if (pcDevsLoaded) return;
  try {
    const r = await (await fetch("/api/audio-devices")).json(), sel = $("pcDev");
    sel.innerHTML = '<option value="">Windows\' default output</option>';
    for (const d of r.devices || []) { const o = document.createElement("option"); o.value = d; o.textContent = d; sel.append(o); }
    if (S.voice.pc_device && ![...sel.options].some((o) => o.value === S.voice.pc_device)) {
      const o = document.createElement("option"); o.value = S.voice.pc_device; o.textContent = S.voice.pc_device + " (not connected)"; sel.append(o);
    }
    sel.value = S.voice.pc_device || ""; pcDevsLoaded = true;
  } catch (e) {}
}
$("sayBtn").onclick = async () => { $("sndErr").textContent = "";
  try { await api("/api/say", {text: $("sayText").value}); } catch (e) { $("sndErr").textContent = e.message; } };
function renderDevice() {
  if (window.renderTaps) renderTaps();
  if (S && S.presence) {
    renderIdle();
    $("upSound").checked = S.upgrade_sound !== false;
    if (document.activeElement !== $("upStyle")) $("upStyle").value = S.upgrade || "surprise";
    $("pcSleep").checked = S.presence.sleep_with_pc;
    const sel = $("pcAway"), m = String(S.presence.away_min);
    if (![...sel.options].some((o) => o.value === m)) { const o = document.createElement("option"); o.value = m; o.textContent = "after " + m + " minutes"; sel.append(o); }
    sel.value = m; sel.disabled = !S.presence.sleep_with_pc;
  }
  const on = !!dev;
  for (const id of ["bright", "screenOff", "vol", "cues", "wake", "motion"]) $(id).disabled = !on;
  $("dispOff").hidden = on; $("sndOff").hidden = on;
  if (on && Date.now() - touched > 900) {
    $("bright").value = Math.max(6, dev.brightness); $("brightV").textContent = dev.brightness + "%";
    $("vol").value = dev.volume; $("volV").textContent = dev.volume + "%";
  }
  if (on) { $("screenOff").value = String(dev.screen_off); $("cues").checked = dev.cues; $("wake").checked = dev.wake_word; $("motion").checked = dev.motion !== false; }
  if (S && S.voice) $("wakeName").textContent = "Listen for \u201c" + S.voice.wake_phrase + "\u201d";
  if (S && !S.voice.wake_available) { $("wake").disabled = true; $("wakeHint").textContent = "Needs speech to text (stt) in the bridge config."; }
}
const vLabel = (x) => x.name + " \u00b7 " + (x.quality || "").replace("x_low", "extra low");
function renderVoice() {
  $("sttWith").value = S.voice.questions_with || "parakeet";
  pkOffer();
  $("speak").value = S.voice.speak; $("pace").value = S.voice.pace || 1.12; paceLabel();
  renderOut();
  $("pcVol").value = S.voice.pc_volume ?? 1; pcVolLabel(); $("langs").checked = S.voice.languages !== false;
  const ol = [...new Set([...(S.voice.other_languages || []), ...(S.voice.windows_languages || [])])].sort();
  $("langHint").textContent = "Foreign words and phrases in an answer are spoken by a voice for that language: a Piper voice you've added, or a Windows voice from a language pack (Settings > Time & language > Language, with Text-to-speech). " +
    (ol.length ? "Voices here for: " + ol.join(", ") + "." : "None found yet."); $("vcmd").checked = S.voice.commands !== false; $("vquiet").checked = !!S.voice.quiet_controls; $("aictl").checked = S.voice.ai_control !== false;
  const v = $("voice"); v.textContent = "";
  if (!S.voice.voices.length) { const o = document.createElement("option"); o.textContent = S.voice.tts ? "No voices found" : "No speech program set"; v.append(o); v.disabled = true; }
  else {
    v.disabled = !S.voice.tts;
    // grouped by language
    const groups = {};
    for (const x of S.voice.voices) (groups[x.language] = groups[x.language] || []).push(x);
    for (const lang of Object.keys(groups).sort()) {
      const g = document.createElement("optgroup"); g.label = lang;
      for (const x of groups[lang]) { const o = document.createElement("option"); o.value = x.file; o.textContent = vLabel(x) + (x.has_config ? "" : " (no .json)"); g.append(o); }
      v.append(g);
    }
    v.value = S.voice.voice;
  }
  $("sayBtn").disabled = !S.voice.tts;
  $("vDir").textContent = S.voice.voices_dir;
  $("vMigrate").hidden = !S.voice.needs_migrate;
  if (vCat) renderCatalogue();
}
// ---- more voices: the official catalogue
let vCat = null; const vDl = {};
async function loadCatalogue() {
  $("vErr").textContent = ""; $("vLoad").textContent = "Loading…";
  try { vCat = (await api("/api/voices/catalogue")).voices; } catch (e) { $("vErr").textContent = e.message; }
  $("vLoad").textContent = "Refresh";
  if (vCat) {
    const sel = $("vLang"), keep = sel.value || "English (Great Britain)"; sel.textContent = "";
    const all = document.createElement("option"); all.value = ""; all.textContent = "All languages"; sel.append(all);
    for (const l of [...new Set(vCat.map((x) => x.language))]) { const o = document.createElement("option"); o.value = l; o.textContent = l; sel.append(o); }
    sel.value = [...sel.options].some((o) => o.value === keep) ? keep : "";
    renderCatalogue();
  }
}
function renderCatalogue() {
  const box = $("vList"); box.textContent = "";
  const q = $("vSearch").value.trim().toLowerCase(), lang = $("vLang").value, qual = $("vQual").value;
  const have = new Set(S.voice.voices.map((x) => x.file));
  const list = vCat.filter((x) => (!lang || x.language === lang) && (!qual || x.quality === qual) && (!q || (x.name + " " + x.language + " " + x.key).toLowerCase().includes(q)));
  if (!list.length) { const p = document.createElement("p"); p.className = "hint"; p.textContent = "No voices match."; box.append(p); return; }
  for (const x of list.slice(0, 200)) {
    const row = document.createElement("div"); row.className = "row";
    const name = document.createElement("span"); name.className = "name";
    name.textContent = vLabel(x) + (lang ? "" : "  \u2014  " + x.language) + (x.speakers > 1 ? "  (" + x.speakers + " speakers)" : "");
    const size = document.createElement("span"); size.className = "tag"; size.textContent = Math.round(x.size / 1e6) + " MB";
    row.append(name, size);
    const file = x.key + ".onnx", d = vDl[x.key];
    if (have.has(file)) {
      if (S.voice.voice === file) { const t = document.createElement("span"); t.className = "tag"; t.style.color = "var(--ok)"; t.textContent = "In use"; row.append(t); }
      else {
        const use = document.createElement("button"); use.className = "btn small"; use.textContent = "Use";
        use.onclick = () => { queueSave({voice: {voice: file}}, 0); S.voice.voice = file; renderVoice(); };
        const rm = document.createElement("button"); rm.className = "btn small danger"; rm.textContent = "Remove";
        rm.onclick = async () => { if (rm.dataset.armed !== "1") { rm.dataset.armed = "1"; rm.textContent = "Delete it?"; return; }
          try { await api("/api/voices/remove", {file}); await load(true); } catch (e) { $("vErr").textContent = e.message; } };
        row.append(use, rm);
      }
    } else if (d && d.pct !== undefined && !d.error) {
      const t = document.createElement("span"); t.className = "tag"; t.textContent = "Downloading " + d.pct + "%"; const at = document.createElement("div"); at.className = "dl-here"; at.dataset.dl = "voice:" + x.key; row.classList.add("dl-row"); row.append(t, at);
    } else {
      const b = document.createElement("button"); b.className = "btn small"; b.textContent = d && d.error ? "Try again" : "Download";
      if (d && d.error) b.title = d.error;
      b.onclick = async () => { vDl[x.key] = {pct: 0}; renderCatalogue();
        try { await api("/api/voices/download", {key: x.key}); } catch (e) { vDl[x.key] = {error: e.message}; $("vErr").textContent = e.message; renderCatalogue(); } };
      row.append(b);
    }
    box.append(row);
  }
  if (list.length > 200) { const p = document.createElement("p"); p.className = "hint"; p.textContent = "Showing 200 of " + list.length + ": search to narrow it down."; box.append(p); }
  if (window.dlPaint) dlPaint();
}
$("vLoad").onclick = loadCatalogue;
$("vSearch").oninput = () => vCat && renderCatalogue();
$("vLang").onchange = () => vCat && renderCatalogue();
$("vQual").onchange = () => vCat && renderCatalogue();
$("vMigrateBtn").onclick = async () => { $("vErr").textContent = "";
  try { const r = await api("/api/voices/migrate", {}); setSaved("ok", r.moved + " voice files moved"); await load(true); } catch (e) { $("vErr").textContent = e.message; } };

// ------------------------------------------------------------ build ---
function logLine(line) {
  const log = $("log"); const atEnd = log.scrollTop + log.clientHeight >= log.scrollHeight - 30;
  const d = document.createElement("div"); d.textContent = line;
  if (line.startsWith("✔")) d.className = "ok"; else if (line.startsWith("✘") || /^error/i.test(line)) d.className = "bad"; else if (line.startsWith("> ")) d.className = "cmd";
  log.append(d); while (log.childElementCount > 3000) log.firstChild.remove();
  if (atEnd) log.scrollTop = log.scrollHeight;
  if (window.wzLog) wzLog(line, d.className);
}
$("clearLog").onclick = () => { $("log").textContent = ""; };
// the download has the ready-made firmware and no source: no building, just flashing
function renderMode() {
  if (!S) return;
  const src = S.source;
  $("bridgeCard").hidden = !src;
  for (const [id, a, b] of [["flashBtn", "Build and Flash", "Flash the Bot"]]) {
    const e = $(id); e.dataset.label = src ? a : b; if (!S.job) e.textContent = e.dataset.label;
  }
  const behind = !src && S.bundle && dev && dev.version && dev.version !== S.bundle;
  $("otaBtn").classList.toggle("glow", !!behind);
  renderUpdate();
}
function renderUpdate() {
  setTimeout(() => { const n = !$("updInstall").hidden || !$("updFwBtn").hidden, p = $("updPill"); p.textContent = n ? "Update ready" : S && S.update ? "Up to date" : "Not checked yet"; p.className = "pill " + (n ? "warn" : S && S.update ? "on" : ""); });
  const u = S && S.update;
  $("updAuto").checked = S && S.app ? S.app.check_updates !== false : true;
  const here = "This is DeskBudai " + (S ? S.bridge_version : "") + (S && S.bundle && !S.source ? " with bot firmware " + S.bundle : "") + ". ";
  if (!u) { $("updText").textContent = here + "It checks GitHub for new versions once a day."; $("updInstall").hidden = true; $("updNotes").hidden = true; renderFwUpdate(); return; }
  if (u.newer) {
    $("updText").textContent = here + (u.mode === "source"
      ? (u.latest && newerVer(u.latest, S.bridge_version) ? "DeskBudai " + u.latest + " is on GitHub" : u.behind + " new change" + (u.behind === 1 ? "" : "s") + " on GitHub") + ": Install pulls the code and rebuilds the app. Then update the bot below."
      : "DeskBudai " + u.latest + " is out: Install downloads it and restarts the app. Then update the bot below.");
    $("updInstall").hidden = false;
    $("updNotes").textContent = u.notes ? "What's new:\n" + u.notes.replace(/\*\*/g, "") : ""; $("updNotes").hidden = !u.notes;
  } else {
    $("updText").textContent = here + "You're up to date.";
    $("updInstall").hidden = true; $("updNotes").hidden = true;
  }
  renderFwUpdate();
}
// the bot's firmware against the one this app has for it (ready-made, or the source's version)
let fwNotesFor = "";
function newerVer(a, b) { const p = (v) => String(v || "").replace(/^v/, "").split(".").map((x) => parseInt(x) || 0);
  const x = p(a), y = p(b); for (let i = 0; i < 3; i++) { if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0); } return false; }
function renderFwUpdate() {
  if (!S) return;
  const bot = dev && dev.version, target = S.fw_target, behind = !!(bot && target && newerVer(target, bot));
  $("updFw").textContent = !bot ? "The bot isn't connected. Plug it in by USB-C to update it anyway." : !target ? "The bot is on firmware " + bot + "."
    : behind ? "The bot is on firmware " + bot + ", and " + target + " is ready for it. This uses the USB-C cable if it's plugged in, and Wi-Fi if not." : "The bot is on firmware " + bot + ": up to date.";
  $("updFwBtn").hidden = !behind && !!bot;
  $("updFwNotes").hidden = !behind;
  const key = bot + ">" + target;
  if (behind && fwNotesFor !== key) {
    fwNotesFor = key;
    api("/api/changelog?part=firmware&from=" + encodeURIComponent(bot) + "&to=" + encodeURIComponent(target))
      .then((r) => { $("updFwNotes").textContent = r.notes ? "What's new for the bot:\n" + r.notes.replace(/\*\*/g, "") : ""; $("updFwNotes").hidden = !r.notes; }).catch(() => {});
  }
  $("updBadge").hidden = !((S.update && S.update.newer) || behind);
  $("updBadge").textContent = S.update && S.update.newer ? "Update available" : "Bot update ready";
}
$("updBadge").onclick = () => { showSection("device"); $("devUpd").open = true; };
$("updCheck").onclick = async () => {
  $("updText").textContent = "Checking GitHub…";
  try { S.update = await api("/api/update/check", {}); renderUpdate(); }
  catch (e) { $("updText").textContent = "Couldn't check: " + e.message; }
};
$("updAuto").onchange = (e) => { S.app.check_updates = e.target.checked; queueSave({app: {check_updates: e.target.checked}}, 0); };
// the bots here now, and those with an update they can take over Wi-Fi
const botsHere = () => ((S && S.bots && S.bots.list) || []).filter((b) => b.connected && !b.blocked);
const otaReady = () => botsHere().filter((b) => b.behind && b.live && b.live.settings && b.live.settings.ota);
function setJob(name) {
  document.querySelectorAll("[data-build]").forEach((b) => {
    b.disabled = !!name || (b.dataset.build === "ota" && !otaReady().length) || (b.dataset.build === "flash" && !$("port").value);
    if (b.dataset.label === undefined) b.dataset.label = b.textContent;
    b.textContent = name === b.dataset.build ? "Working…" : b.dataset.label;
  });
  const here = botsHere();
  $("otaHint").textContent = !here.length ? "Connect a bot first." : otaReady().length ? "Bots only, over Wi-Fi. One at a time, and it stops if one fails."
    : here.some((b) => b.behind) ? "A bot that needs an update can't take one over Wi-Fi yet: use the USB cable once." : "Every connected bot is up to date.";
}
document.querySelectorAll("[data-build]").forEach((b) => b.onclick = async () => {
  const what = b.dataset.build;
  try { await api("/api/build", {what}); }
  catch (e) { logLine("✘ " + e.message); if (UPD_JOBS[what]) { updProg = {what, state: "failed", msg: e.message}; renderUpdProg(); } }
});
window.toolsReady = () => setJob(S.job);
// An update's progress, where it was started: the Updates card and Home.
const UPD_JOBS = {update: "Updating the app", bridge: "Rebuilding the app", ota: "Updating the bots", fw: "Updating the bot", flash: "Updating the bot"};
const APP_JOBS = ["update", "bridge"];
let updProg = null, updProgT = null;
// (nobody needs seconds from a guess: half minutes, then tens of seconds)
function fmtAbout(s) {
  if (s < 8) return "Nearly done";
  if (s < 55) return "About " + Math.ceil(s / 10) * 10 + " seconds left";
  const h = Math.round(s / 30), m = Math.floor(h / 2);
  return "About " + m + (m === 1 ? " minute" : " minutes") + (h % 2 ? " 30 seconds" : "") + " left";
}
function renderUpdProg() {
  const u = updProg, p = u && u.p;
  // the tab fills up too, so it shows from any page
  const tab = document.querySelector('nav [data-s="device"]');
  tab.classList.toggle("filling", !!u); tab.classList.toggle("bad", !!u && u.state === "failed"); tab.classList.toggle("full", !!u && u.state === "ok");
  tab.style.setProperty("--done", (!u ? 0 : u.state === "running" ? (p ? p.pct : 3) : 100) + "%");
  if (u) tab.title = u.state === "failed" ? "The update didn't work" : u.state === "ok" ? "The update is done" : p ? "Updating: " + p.pct + "%" : "Updating"; else tab.removeAttribute("title");
  for (const el of document.querySelectorAll("[data-uprog]")) {
    // (under Maintenance each card shows only its own)
    el.hidden = !u || !!el.dataset.uprog && !el.dataset.uprog.split(" ").includes(u.what); if (el.hidden) continue;
    const run = u.state === "running", bad = u.state === "failed", all = run && p && p.step != null, bar = el.querySelector(".bar");
    const [small, left] = el.querySelectorAll("small"), put = (n, t) => { if (n.textContent !== t) n.textContent = t; };
    el.className = "uprog" + (bad ? " bad" : run ? "" : " ok");
    put(el.querySelector("b"), all ? "Installing DeskBudai " + p.to : run ? UPD_JOBS[u.what] + "…" : bad ? UPD_JOBS[u.what] + " didn't work" : u.done ? "DeskBudai " + u.done + " is installed" : APP_JOBS.includes(u.what) ? "The app is updated" : "The bot is updated");
    put(el.querySelector(".t span"), run && p ? p.pct + "%" : "");
    bar.hidden = !run; bar.classList.toggle("busy", run && !p);
    bar.firstElementChild.style.width = (p ? p.pct : 30) + "%";
    if (p) bar.setAttribute("aria-valuenow", p.pct); else bar.removeAttribute("aria-valuenow");
    put(small, (run ? (p ? p.line : "Starting") : u.msg) || ""); put(left, run && p ? fmtAbout(p.left) : "");
    const ol = el.querySelector("ol"); ol.hidden = !all;
    if (all) [...ol.children].forEach((li, i) => { li.className = i < p.step ? "ok" : i === p.step ? "now" : ""; if (i === p.step) li.setAttribute("aria-current", "step"); else li.removeAttribute("aria-current"); });
    el.querySelector("button").hidden = !bad;
    el.querySelector("button").onclick = () => { showSection("build"); $("logCard").open = true; $("log").scrollIntoView({block: "center"}); };
  }
  if (window.renderHome) renderHome();
}
function updOver() { clearTimeout(updProgT); updProgT = setTimeout(() => { updProg = null; renderUpdProg(); }, 20000); }
function updJob(e) {
  if (!UPD_JOBS[e.name]) return;
  if (e.state === "ok" && APP_JOBS.includes(e.name)) return; // it still has to start again
  clearTimeout(updProgT);
  updProg = {what: e.name, state: e.state, msg: e.msg, p: e.state === "running" && updProg && updProg.state === "running" ? updProg.p : null};
  if (e.state === "ok") updOver();
  renderUpdProg();
}
// How far along it is, from the bridge: once a second, when it's done, and nothing (null) when there's nothing to show.
function updStep(p) {
  if (!p) { if (updProg && (updProg.state === "running" || updProg.done)) { updProg = null; renderUpdProg(); } return; }
  if (p.done) { updProg = {what: "update", state: "ok", done: p.to, msg: p.line}; updOver(); }
  else { clearTimeout(updProgT); updProg = {what: S.job && UPD_JOBS[S.job] ? S.job : (updProg && updProg.what) || "update", state: "running", p}; }
  renderUpdProg();
}
async function findPorts() {
  $("portErr").textContent = "Looking…";
  try {
    const r = await api("/api/ports"); const sel = $("port"); const keep = S.app.serial_port; sel.textContent = "";
    const ports = [...new Set([...(keep ? [keep] : []), ...r.ports])];
    if (!ports.length) { const o = document.createElement("option"); o.value = ""; o.textContent = "No ports found"; sel.append(o); }
    for (const p of ports) { const o = document.createElement("option"); o.value = p; o.textContent = p; sel.append(o); }
    sel.value = keep || ports[0] || "";
    if (sel.value && sel.value !== keep) queueSave({app: {serial_port: sel.value}}, 0);
    $("portErr").textContent = r.ports.length ? "" : (r.text || "").trim().split("\n").slice(-1)[0];
  } catch (e) { $("portErr").textContent = e.message; }
  setJob(S.job);
}
$("ports").onclick = findPorts;
$("port").onchange = (e) => { queueSave({app: {serial_port: e.target.value}}, 0); S.app.serial_port = e.target.value; setJob(S.job); };
$("autoStart").onchange = async (e) => { $("autoErr").textContent = "";
  try { S.autostart = (await api("/api/autostart", {mode: e.target.value})).mode; } catch (x) { $("autoErr").textContent = x.message; }
  e.target.value = S.autostart || "off"; };
// the Windows Companion: shown or hidden is in the config, the rest it keeps itself
let deskTouched = 0;
async function deskPost(body, box) { $("deskErr").textContent = $("sdErr").textContent = "";
  if (S.desktop && !("on" in body)) S.desktop.state = {...(S.desktop.state || {}), ...body};
  const id = window.companionId && companionId(); if (id) body = {...body, id};
  try { await api("/api/desktop", body); if ("on" in body) S.desktop.on = body.on; renderDesk(); } catch (x) { $("deskErr").textContent = $("sdErr").textContent = x.message; if (box) box.checked = !box.checked; } }
$("deskOn").onchange = (e) => deskPost({on: e.target.checked}, e.target);
$("deskReset").onclick = () => deskPost({reset_place: true});
$("deskChat").onclick = () => deskPost({chat: true});
$("deskPop").onclick = () => deskPost({pop: true});
$("deskMic").onchange = (e) => deskPost({mic: e.target.value});
$("ncOn").onchange = (e) => deskPost({noise: e.target.checked}, e.target);
{ const go = throttle((v) => deskPost({noise_strength: v}), 150);
  $("ncStrength").oninput = (e) => { deskTouched = Date.now(); $("ncStrengthV").textContent = e.target.value + "%"; go(+e.target.value); }; }
for (const [id, n] of [["ncRec", 1], ["ncPlay", 2], ["ncRaw", 3]]) $(id).onclick = () => deskPost({mic_test: n});
/** Noise cancelling is the companion's: it holds the settings and does the test. */
function renderNoise(st, up) {
  const botMic = st.mic === "bot" && !!S.connected, t = st.mic_test || 0;
  $("ncOff").textContent = !up ? "Turn the Windows Companion on to change most of these: it's what listens and answers on this PC." : botMic ? "The Companion is using the bot's microphone, so this PC's isn't in use. Choose another under Microphone to change that." : "";
  $("ncOff").hidden = !$("ncOff").textContent;
  $("ncOn").checked = !!st.noise;
  if (st.noise_strength != null && Date.now() - deskTouched > 1500) { $("ncStrength").value = st.noise_strength; $("ncStrengthV").textContent = st.noise_strength + "%"; }
  for (const id of ["ncOn", "ncStrength"]) $(id).disabled = !up;
  $("ncRec").disabled = !up || botMic || t === 1 || t === 3;
  for (const id of ["ncPlay", "ncRaw"]) $(id).disabled = !up || botMic || t !== 2;
  $("ncTestHint").textContent = t === 1 ? "Recording… talk as you normally would." : t === 3 ? "Playing…" : t === 2 ? "Recorded. Play it both ways and compare. Move the strength and play it again: no need to record again."
    : "Record a few words with the room's usual noise, then hear them with and without cancelling. The recording stays on this PC and is never saved.";
  $("ncStrengthRow").hidden = !st.noise;
}
for (const [id, k] of [["deskTop", "on_top"], ["deskWake", "wake"], ["deskMotion", "motion"], ["deskCues", "cues"], ["deskFollow", "follow"], ["deskTuck", "tuck"], ["deskEdge", "edge"], ["deskPointer", "follow_pointer"], ["deskPlay", "playful"]]) $(id).onchange = (e) => deskPost({[k]: e.target.checked}, e.target);
$("deskSame").onchange = (e) => deskPost({own_look: !e.target.checked}, e.target);
const DESK_RANGES = [["deskSize", "size", ""], ["deskBright", "brightness", "%"], ["deskVol", "volume", "%"]];
for (const [id, k, unit] of DESK_RANGES) { const go = throttle((v) => deskPost({[k]: v}), 150);
  $(id).oninput = (e) => { deskTouched = Date.now(); $(id + "V").textContent = e.target.value + unit; go(+e.target.value); }; }
document.querySelectorAll("[data-wcgo]").forEach((b) => b.onclick = () => showSection(b.dataset.wcgo));
// starting up and shutting down: the companion keeps these too, and the bridge passes them on to the bot
const SHOW_DEFAULTS = {on: true, start: true, stop: true, bot: true, chance: 100, speed: 100, pick: 0, repeat: true, skip: true, full: true, windows: true, like: 15, dislike: 0};
// [name, what it does]; the place in the list is its number on the companion and the bot
const SHOWS = [["Sleepy Head", "Dozes, stretches, counts sheep to close"], ["Can’t Wait", "Rushes in and hates to leave"], ["Cheeky", "Peeks from the edges, stamps the window shut"], ["Slot Machine", "Eyes spin like reels"]];
const SHOW_SWITCHES = [["showOn", "on"], ["showStart", "start"], ["showStop", "stop"], ["showBot", "bot"], ["showRepeat", "repeat"], ["showSkip", "skip"], ["showFull", "full"], ["showWindows", "windows"]];
const show = () => ({...SHOW_DEFAULTS, ...(((S.desktop || {}).state || {}).show || {})});
const showKeep = (change) => { if (S.desktop) S.desktop.state = {...(S.desktop.state || {}), show: {...show(), ...change}}; };
function showSet(change) {
  showKeep(change);
  deskPost(Object.fromEntries(Object.entries(change).map(([k, v]) => ["show_" + k, v])));
  renderShow();
}
SHOWS.forEach(([name, does], i) => {
  const line = document.createElement("div"); line.className = "line";
  const what = document.createElement("div"); what.className = "what";
  const b = document.createElement("b"); b.textContent = name; const s = document.createElement("small"); s.textContent = does; what.append(b, s);
  const bar = document.createElement("span"); bar.className = "toolbar";
  const button = (label, act, id) => { const x = document.createElement("button"); x.className = "btn small"; x.textContent = label; x.dataset.show = id; x.setAttribute("aria-label", label + " " + name); x.onclick = act; bar.append(x); };
  const play = document.createElement("button"); play.className = "play"; play.dataset.show = "play" + i; play.setAttribute("aria-label", "Play " + name);
  play.title = "Play it shutting down, then starting up"; play.onclick = () => deskPost({show_play: i});
  const mark = (key, other) => () => { const a = show(), bit = 1 << i; showSet({[key]: a[key] ^ bit, [other]: a[other] & ~bit}); };
  button("Like", mark("like", "dislike"), "like" + i);
  button("Dislike", mark("dislike", "like"), "dislike" + i);
  line.append(play, what, bar); $("showList").append(line);
});
function renderShow() {
  const a = show();
  for (const [id, k] of SHOW_SWITCHES) $(id).checked = !!a[k];
  if (Date.now() - deskTouched > 1500) { $("showChance").value = a.chance; $("showSpeed").value = a.speed; }
  const f = +$("showSpeed").value, n = +$("showChance").value;
  $("showFast").textContent = f === 100 ? "100%, as you approved" : `${f}%`;
  $("showOften").textContent = n === 0 ? "0%, never" : n === 100 ? "100%, every time" : `${n}%`;
  $("showPick").querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(+b.dataset.v === a.pick)));
  SHOWS.forEach((_, i) => { for (const k of ["like", "dislike"]) {
    const b = $("showList").querySelector(`[data-show="${k}${i}"]`), on = !!(a[k] & (1 << i));
    b.setAttribute("aria-pressed", String(on)); b.classList.toggle("primary", on); } });
}
for (const [id, k] of SHOW_SWITCHES) $(id).onchange = (e) => showSet({[k]: e.target.checked});
for (const [id, k] of [["showChance", "chance"], ["showSpeed", "speed"]]) { let wait; const go = (v) => { clearTimeout(wait); wait = setTimeout(() => showSet({[k]: v}), 250); };
  $(id).oninput = (e) => { deskTouched = Date.now(); showKeep({[k]: +e.target.value}); go(+e.target.value); renderShow(); }; }
$("showPick").querySelectorAll("button").forEach((b) => b.onclick = () => showSet({pick: +b.dataset.v}));
$("showReset").onclick = () => { deskTouched = 0; showSet({...SHOW_DEFAULTS}); };
// the look the companion has now: its own, or the bot's
const deskLook = () => { const st = (S.desktop || {}).state || {}; return {theme: st.theme ?? 2, eye: st.eye ?? -1}; };
function renderDesk() {
  if (window.companionNow) companionNow();
  const d = S.desktop || {}, st = d.state || {}, up = !!(d.on && d.connected);
  $("deskOn").checked = !!d.on; $("deskOn").disabled = !d.supported;
  if (!d.supported) $("deskErr").textContent = "This works on Windows only.";
  $("deskOffHint").hidden = up || !d.supported;
  document.querySelectorAll("#sdPc .desk input, #sdPc .desk select, #s-companion details.integ input:not(#wcGroup input, #wcBig input, #pstAnim input, #netAnim input, #anAll input), #s-companion details.integ select:not(#wcBig select, #anAll select), #wcAnim button, #wcAnim input, #wcShow button, #wcShow input, #anAll [data-anim], #anAll [data-show], #anAll [data-deskonly] input, #anAll [data-deskonly] button, #deskReset, #deskPop, #deskChat, #deskStyles button, #deskSwatches button").forEach((e) => e.disabled = !up);
  for (const [id, k, unit] of DESK_RANGES) if (st[k] != null && Date.now() - deskTouched > 1500) { $(id).value = st[k]; $(id + "V").textContent = st[k] + unit; }
  $("deskTop").checked = st.on_top !== false; $("deskWake").checked = !!st.wake; $("deskMotion").checked = st.motion !== false; $("deskCues").checked = st.cues !== false;
  $("deskTuck").checked = !!st.tuck; $("deskEdge").checked = st.edge !== false; $("deskPointer").checked = st.follow_pointer !== false; $("deskPlay").checked = st.playful !== false; $("deskPop").hidden = !st.tuck;
  if (window.renderAnim) renderAnim();
  renderShow();
  renderNoise(st, up);
  const phrase = "“" + ((S.voice && S.voice.wake_phrase) || "Hey Desk bot") + "”", botMic = st.mic === "bot", noWake = !(S.voice && S.voice.wake_available);
  $("deskTuckHint").textContent = noWake ? "Switch on the wake word under Sound first. Until then it stays where it is." : "It stays out of sight, comes to the front when you say " + phrase + ", and hides again when you've finished.";
  const mics = [["", "This PC's usual microphone"], ["bot", "The bot's microphone"], ...(st.mics || []).map((m) => [m, m])];
  if (st.mic && !mics.some((m) => m[0] === st.mic)) mics.push([st.mic, st.mic + " (not connected)"]);
  if ($("deskMic").dataset.list !== JSON.stringify(mics)) { $("deskMic").dataset.list = JSON.stringify(mics); $("deskMic").replaceChildren(...mics.map(([v, t]) => { const o = document.createElement("option"); o.value = v; o.textContent = t; return o; })); }
  $("deskMic").value = st.mic || "";
  $("deskMicHint").textContent = botMic ? (S.connected ? "The bot listens; the companion shows and says the answer." : "The bot isn't connected, so this PC's microphone is used for now.") : "What the companion hears you with.";
  $("deskWakeLine").hidden = botMic && !!S.connected;
  $("deskWakeHint").textContent = botMic ? "Say " + phrase + " to the bot, or hold the companion's face, and talk to the bot. Holding the bot's own face still asks the bot." : "With the bot on your desk you can leave this off and talk to the bot instead. If both hear the wake word, the Companion answers.";
  $("deskFollow").checked = st.follow !== false; $("deskSame").checked = !st.own_look; $("deskOwn").hidden = !st.own_look;
  if (st.own_look) {
    const look = deskLook(); lookPicker($("deskStyles"), $("deskSwatches"), look, up, (c) => deskPost(c));
  }
  $("deskPill").textContent = !d.on ? "Off" : up ? "Showing" : "Starting"; $("deskPill").className = "pill" + (up ? " on" : "");
  if (betaTab === "companion") { drawPreview(); if (window.companionsDraw) companionsDraw(); if (window.groupAnimDraw) groupAnimDraw(); }
}
$("shortcut").onclick = async () => { $("scMsg").textContent = "";
  try { const r = await api("/api/shortcut", {}); $("scMsg").textContent = "Made: " + r.path; } catch (e) { $("scMsg").textContent = e.message; } };

// ------------------------------------------------------------ preview (the bot's 480 x 480 screen) ---
const C = {fg: "#f7f7f7", dim: "#8c8e9c", faint: "#3a3d4a", btn: "#292d3a", accent: "#5aa2ff", green: "#42ca63", amber: "#f8b520", red: "#ef7139"};
const F = (w, px) => `${w} ${px}px "Segoe UI", system-ui, sans-serif`;
const TITLE = F(600, 34), LABEL = F(600, 26), SMALL = F(400, 19);
function txt(x, s, cx, cy, font, col) { x.font = font; x.fillStyle = col; x.textAlign = "center"; x.textBaseline = "middle"; x.fillText(s, cx, cy); }
function rrect(x, cx, cy, w, h, r) { x.beginPath(); x.roundRect(cx - w / 2, cy - h / 2, w, h, r); }
function drawIcon(x, name, cx, cy, col) {
  x.save(); x.translate(cx, cy); x.strokeStyle = col; x.fillStyle = col; x.lineWidth = 3; x.lineCap = "round"; x.lineJoin = "round";
  const L = (a, b, c, d, w) => { x.beginPath(); x.lineWidth = w || 3; x.moveTo(a, b); x.lineTo(c, d); x.stroke(); };
  const circ = (a, b, r, fill) => { x.beginPath(); x.arc(a, b, r, 0, Math.PI * 2); fill ? x.fill() : x.stroke(); };
  const tri = (p) => { x.beginPath(); x.moveTo(p[0], p[1]); x.lineTo(p[2], p[3]); x.lineTo(p[4], p[5]); x.closePath(); x.fill(); };
  const d = Math.PI / 180;
  switch (name) {
    case "lock": x.beginPath(); x.arc(0, -4, 9, Math.PI, 0); x.stroke(); L(-9, -4, -9, 2); L(9, -4, 9, 2); rrect(x, 0, 7, 26, 18, 4); x.fill(); break;
    case "snip": circ(-8, 9, 5); circ(8, 9, 5); L(-5, 4, 9, -14); L(5, 4, -9, -14); break;
    case "desk": rrect(x, 0, -3, 32, 21, 3); x.stroke(); L(0, 8, 0, 12); L(-9, 13, 9, 13); break;
    case "web": circ(0, 0, 14); x.lineWidth = 2; x.beginPath(); x.ellipse(0, 0, 6, 14, 0, 0, Math.PI * 2); x.stroke(); L(-13, 0, 13, 0, 2); break;
    case "restart": x.beginPath(); x.arc(0, 0, 12.5, -40 * d, 250 * d); x.stroke(); tri([4, -16, 15, -12, 7, -3]); break;
    case "power": x.beginPath(); x.arc(0, 2, 12.5, -55 * d, 235 * d); x.stroke(); L(0, -14, 0, 0); break;
    case "sum": L(-13, -9, 13, -9); L(-13, -1, 13, -1); L(-13, 7, 4, 7); L(-13, 15, -2, 15); break;
    case "info": circ(0, 0, 14); circ(0, -7, 2.5, true); L(0, -1, 0, 8); break;
    case "fix": L(-8, 8, 9, -9, 7); tri([-14, 14, -12, 5, -5, 12]); L(-2, 15, 14, 15); break;
    case "lang": rrect(x, 0, -3, 30, 22, 6); x.stroke(); tri([-8, 7, 0, 7, -9, 15]); txt(x, "Aa", 0, -3, F(400, 13), col); break;
    case "bug": x.beginPath(); x.ellipse(0, 3, 8, 11, 0, 0, Math.PI * 2); x.fill(); circ(0, -10, 4.5, true);
      for (const [a, b, c, e] of [[-7, -1, -14, -5], [-8, 4, -15, 4], [-7, 9, -14, 14], [7, -1, 14, -5], [8, 4, 15, 4], [7, 9, 14, 14], [-2, -13, -6, -17], [2, -13, 6, -17]]) L(a, b, c, e, 2); break;
    case "new": circ(0, 0, 14); L(-7, 0, 7, 0); L(0, -7, 0, 7); break;
    case "play": tri([-8, -12, -8, 12, 12, 0]); break;
    case "prev": case "next": { const s = name === "next" ? 1 : -1; tri([-10 * s, -10, -10 * s, 10, 3 * s, 0]); L(8 * s, -10, 8 * s, 10); break; }
    case "mic": rrect(x, 0, -6, 12, 20, 6); x.fill(); x.beginPath(); x.arc(0, -2, 12, 0, Math.PI); x.stroke(); L(0, 10, 0, 15); L(-6, 15, 6, 15); break;
    case "timer": circ(0, 3, 13); L(-4, -14, 4, -14); L(0, 3, 0, -4); L(0, 3, 5, 7); break;
    case "clip": rrect(x, 0, 2, 24, 28, 3); x.stroke(); rrect(x, 0, -12, 12, 7, 2); x.fill(); L(-5, 0, 5, 0); L(-5, 7, 5, 7); break;
    case "screen": case "dark": rrect(x, 0, -3, 32, 21, 3); x.stroke(); L(-9, 13, 9, 13);
      if (name === "dark") L(-9, -10, 9, 4); else { x.lineWidth = 2; circ(0, -3, 4.5); circ(0, -3, 1.5, true); } break;
    case "audio": x.beginPath(); x.arc(0, 2, 14, Math.PI, 0); x.stroke(); rrect(x, -12, 8, 7, 13, 2); x.fill(); rrect(x, 12, 8, 7, 13, 2); x.fill(); break;
    case "music": x.beginPath(); x.ellipse(-8, 10, 5.5, 4, 0, 0, Math.PI * 2); x.fill(); x.beginPath(); x.ellipse(9, 7, 5.5, 4, 0, 0, Math.PI * 2); x.fill();
      L(-3, 10, -3, -12); L(14, 7, 14, -15); L(-3, -12, 14, -15, 5); break;
    case "stop": rrect(x, 0, 0, 20, 20, 3); x.fill(); break;
    case "folder": rrect(x, 0, 3, 30, 20, 3); x.stroke(); rrect(x, -8, -8, 12, 5, 2); x.fill(); break;
    case "tasks": for (const dy of [-9, 0, 9]) { x.fillRect(-13.5, dy - 2.5, 5, 5); L(-5, dy, 14, dy); } break;
    case "swap": L(-13, -6, 11, -6); tri([8, -12, 15, -6, 8, 0]); L(13, 6, -11, 6); tri([-8, 0, -15, 6, -8, 12]); break;
    case "repeat": L(-13, 2, -13, -6); L(-13, -6, 9, -6); tri([8, -12, 15, -6, 8, 0]); L(13, -2, 13, 6); L(13, 6, -9, 6); tri([-8, 0, -15, 6, -8, 12]); break;
    case "emoji": circ(0, 0, 14); circ(-5, -4, 2, true); circ(5, -4, 2, true); x.lineWidth = 2; x.beginPath(); x.arc(0, 1, 8, 20 * d, 160 * d); x.stroke(); break;
    case "ai": tri([-3, -14, 3, -14, 0, 14]); tri([0, -16, -3, 0, 3, 0]); tri([0, 16, -3, 0, 3, 0]); tri([-14, 0, 0, -3, 0, 3]); tri([14, 0, 0, -3, 0, 3]); circ(11, -11, 3, true); break;
    case "look": x.beginPath(); x.ellipse(0, 0, 16, 9, 0, 0, Math.PI * 2); x.stroke(); circ(0, 0, 4.5, true); break;
    case "left": case "right": { const s = name === "right" ? 1 : -1; L(-12 * s, 0, 10 * s, 0); tri([4 * s, -9, 14 * s, 0, 4 * s, 9]); break; }
    case "gear": circ(0, 0, 11); x.lineWidth = 4; circ(0, 0, 11); for (const [a, b] of [[0, -14], [0, 14], [-14, 0], [14, 0], [-10, -10], [10, 10], [-10, 10], [10, -10]]) x.fillRect(a - 3, b - 3, 6, 6); break;
    case "heart": circ(-6, -4, 7.5, true); circ(6, -4, 7.5, true); tri([-13, 0, 13, 0, 0, 14]); break;
    case "shuffle": L(-14, -8, -5, -8); L(-5, -8, 5, 8); L(5, 8, 10, 8); L(-14, 8, -5, 8); L(-5, 8, 5, -8); L(5, -8, 10, -8); tri([9, -13, 16, -8, 9, -3]); tri([9, 3, 16, 8, 9, 13]); break;
    case "search": circ(-4, -4, 10); L(4, 4, 13, 13, 5); break;
    case "mute": case "vol-": case "vol+":
      x.fillRect(-13.5, -5, 7, 10); tri([-8, 0, 1, -11, 1, 11]);
      if (name === "mute") { L(5, -5, 14, 5); L(5, 5, 14, -5); } else if (name === "vol-") L(5, 0, 14, 0); else { L(5, 0, 15, 0); L(10, -5, 10, 5); }
      break;
  }
  x.restore();
}
function wrap(x, s, font, w) {
  x.font = font; const out = []; let cur = "";
  for (const word of s.split(/\s+/)) { const t = cur ? cur + " " + word : word; if (x.measureText(t).width <= w || !cur) cur = t; else { out.push(cur); cur = word; } }
  if (cur) out.push(cur); return out;
}
function drawBar(x) {
  // the real figures for the platform in use, like the bot shows them
  const win = (w) => { const u = U && U[U.selected] && U[U.selected].windows[w]; return u ? Math.round(u.pct) : null; };
  const col = (v) => v === null ? C.dim : v > 90 ? C.red : v > 70 ? C.amber : C.green;
  const h5 = win("five_hour"), wk = win("seven_day");
  const y = (dev && dev.sys) || {}, bat = y.usb === false && y.battery != null ? y.battery : null;
  const cols = [154, 240, 326]; const items = [bat == null ? ["USB", 100, C.green] : [bat + "%", bat, bat <= 10 ? C.red : bat <= 20 ? C.amber : C.green], ["5h " + (h5 === null ? "--" : h5 + "%"), h5 || 0, col(h5)], ["wk " + (wk === null ? "--" : wk + "%"), wk || 0, col(wk)]];
  items.forEach(([t, p, col], i) => { txt(x, t, cols[i], 36, F(400, 19), i === 0 ? C.dim : col);
    x.fillStyle = C.faint; x.beginPath(); x.roundRect(cols[i] - 28, 52, 56, 5, 2.5); x.fill();
    x.fillStyle = col; x.beginPath(); x.roundRect(cols[i] - 28, 52, Math.max(5, 56 * p / 100), 5, 2.5); x.fill(); });
}
function drawDots(x, n, cur) { const x0 = 240 - (n - 1) * 11; for (let i = 0; i < n; i++) { x.fillStyle = i === cur ? C.fg : C.faint; x.beginPath(); x.arc(x0 + i * 22, 448, 5, 0, Math.PI * 2); x.fill(); } }
// the bot's own stats page, from what the bot last reported
function drawSystem(x) {
  const y = (dev && dev.sys) || {};
  txt(x, "DeskBudai", 240, 84, TITLE, C.fg);
  const kb = (v) => v >= 1024 ? (v / 1024).toFixed(1) + " MB" : Math.round(v) + " KB";
  const rings = [["CPU", y.cpu], ["RAM", y.ram_pct], ["PSRAM", y.psram_pct], ["Flash", y.flash_pct]];
  rings.forEach(([n, v], k) => { const cx = [170, 310][k % 2], cy = [168, 296][k >> 1];
    ring(x, cx, cy, v ?? 0, n, v == null ? "--" : v + "%", v == null ? C.dim : v >= 85 ? C.red : v >= 60 ? C.amber : C.accent); });
  const l1 = y.fps ? y.fps + " fps · Wi-Fi " + (y.rssi ?? "--") + " dBm" : "Connect the bot to see its stats";
  txt(x, l1, 240, 392, SMALL, C.dim);
  if (y.temp != null) txt(x, y.temp + "\u00b0C · up " + (y.uptime || ""), 240, 416, SMALL, C.dim);
}
// the Now playing page, as the bot shows it (with a placeholder for the album art)
function drawMusic(x) {
  const on = integ && integ.media && integ.media.now, sp = spot && spot.now, same = on && sp && sp.song === on.song;
  if (!on || !on.song) { drawIcon(x, "music", 240, 210, C.dim); txt(x, "Nothing playing", 240, 262, LABEL, C.dim); txt(x, "Play something on the PC", 240, 292, SMALL, C.faint); return; }
  // (the same places as draw_np in the firmware's ui.rs)
  x.fillStyle = C.btn; x.beginPath(); x.roundRect(146, 72, 188, 188, 16); x.fill();
  drawIcon(x, "music", 240, 166, C.dim);
  const short = (t, font) => { x.font = font; if (x.measureText(t).width <= 400) return t; while (t && x.measureText(t + "...").width > 400) t = t.slice(0, -1); return t + "..."; };
  txt(x, short(on.song, LABEL), 240, 287, LABEL, C.fg); txt(x, short(on.artist || "", SMALL), 240, 316, SMALL, C.dim); txt(x, short((same && sp.album) || "", SMALL), 240, 339, SMALL, C.faint);
  x.fillStyle = C.faint; x.beginPath(); x.roundRect(110, 359, 260, 5, 2); x.fill();
  [[150, "prev", 34], [240, "", 40], [330, "next", 34]].forEach(([cx, ic, r], i) => {
    x.fillStyle = i === 1 ? C.fg : C.btn; x.beginPath(); x.arc(cx, 400, r, 0, Math.PI * 2); x.fill();
    if (ic) drawIcon(x, ic, cx, 400, C.fg); else drawIcon(x, "play", cx + 2, 400, "#000");
  });
}
function drawButtons(x, p) {
  // with a folder open in the editor, the preview shows what the bot shows inside it: Back first
  const mine = section === "buttons" && pages[btnPage] === p; const c = mine ? cur() : null;
  const inside = !!(c && c.inside);
  txt(x, inside ? c.where.split(" › ").pop() : p.title, 240, 90, TITLE, C.fg);
  const BX = [158, 322], BY = [168, 258, 348];
  const shown = inside ? [{label: "Back", icon: "left", back: true}].concat(c.list.slice(0, 5)) : p.buttons.slice(0, 6);
  shown.forEach((b, i) => {
    const cx = BX[i % 2], cy = BY[Math.floor(i / 2)];
    const k = inside ? i - 1 : i;
    x.fillStyle = b.back ? "#1d1f26" : mine && k === btnSlot ? "#3a4560" : C.btn; rrect(x, cx, cy, 156, 78, 22); x.fill();
    if (b.action && b.action.type === "folder" && !(S.icons || []).includes(b.icon)) b = Object.assign({}, b, {icon: "folder"});
    const icon = (S.icons || []).includes(b.icon);
    x.font = SMALL;
    if (icon) {
      if (x.measureText(b.label).width <= 140) { drawIcon(x, b.icon, cx, cy - 11, C.fg); txt(x, b.label, cx, cy + 22, SMALL, C.fg); }
      else { drawIcon(x, b.icon, cx, cy - 19, C.fg); wrap(x, b.label, SMALL, 140).slice(0, 2).forEach((l, k) => txt(x, l, cx, cy + 9 + k * 19, SMALL, C.fg)); }
    } else {
      const lines = wrap(x, b.label, LABEL, 136);
      if (lines.length <= 1) txt(x, b.label, cx, cy, LABEL, C.fg);
      else { const ls = wrap(x, b.label, SMALL, 140).slice(0, 3); const n = ls.length; ls.forEach((l, k) => txt(x, l, cx, cy + (k * 2 - (n - 1)) * 11, SMALL, C.fg)); }
    }
  });
}
function ring(x, cx, cy, pct, label, value, col, words) {
  x.lineWidth = 12; x.lineCap = "round"; const a0 = 135 * Math.PI / 180, sweep = 270 * Math.PI / 180;
  x.strokeStyle = C.faint; x.beginPath(); x.arc(cx, cy, 58, a0, a0 + sweep); x.stroke();
  x.strokeStyle = col || "#9a9ca8"; x.beginPath(); x.arc(cx, cy, 58, a0, a0 + sweep * pct / 100); x.stroke();
  txt(x, value, cx, cy - 6, F(600, 28), words || "#c9cad2"); txt(x, label, cx, cy + 24, F(400, 18), "#9a9ca8");
}
// the PC's own figures, as the bot shows them: at most four rings, and a lone last one in the middle
let pcNow = null;
function drawStats(x) {
  txt(x, "PC", 240, 84, TITLE, C.fg);
  if (!pcNow) { setTimeout(livePreview, 0); txt(x, "Waiting for stats", 240, 230, F(400, 22), C.dim); return; }
  const p = pcNow.pc || {}, mem = p.ram != null ? p.ram : 100 * pcNow.pc_mem / pcNow.total;
  const l = [["CPU", p.cpu != null ? p.cpu : pcNow.pc_cpu, p.cpu_temp], ["GPU", p.gpu, p.gpu_temp], ["RAM", mem], ["VRAM", p.vram], ["Disk", p.disk]].filter((r) => r[1] != null).slice(0, 4);
  l.forEach(([n, v, t], k) => { v = Math.round(v); const alone = k === l.length - 1 && k % 2 === 0;
    ring(x, alone ? 240 : k % 2 ? 310 : 170, k < 2 ? 176 : 316, v, n + (t != null ? " " + Math.round(t) + "\u00b0" : ""), v + "%", v >= 85 ? C.red : v >= 60 ? C.amber : C.accent, C.fg); });
  if (p.down == null && p.up == null) return;
  const rate = (k) => k >= 1024 ? (Math.floor(k * 10 / 1024) / 10).toFixed(1) + " MB/s" : Math.round(k || 0) + " KB/s", font = F(400, 18); x.font = font;
  const bits = [["▼ ", C.accent], [rate(p.down) + "    ", C.fg], ["▲ ", C.amber], [rate(p.up), C.fg]]; let at = 240 - bits.reduce((w, [t]) => w + x.measureText(t).width, 0) / 2;
  x.textAlign = "left"; for (const [t, c] of bits) { x.fillStyle = c; x.fillText(t, at, 408); at += x.measureText(t).width; } x.textAlign = "center";
}
// kept up to date while one of these pages is the one on show
let pvBusy = false;
async function livePreview() {
  if (pvBusy || !S || document.hidden || betaTab !== "pb") return;
  const id = previewId(); if (id !== "stats" && id !== "music") return;
  pvBusy = true;
  try { if (id === "stats") pcNow = await api("/api/own-use?pc=1"); else integ = {...integ, media: (await api("/api/integrations")).media}; if (previewId() === id) drawPreview(); } catch (e) { /* the next look will do */ }
  pvBusy = false;
}
setInterval(livePreview, 3000);
// the bot's AI usage page, with the real figures when there are some
function drawUsage(x) {
  txt(x, "AI usage", 240, 84, TITLE, C.fg);
  const p = S && S.ai ? S.ai.platform : "claude", cfg = S && S.ai ? S.ai[p] : {}, u = U && U[p];
  const api = keyOnly(p) || (cfg && cfg.via === "api");
  const plan = !api && u && u.plan ? u.plan : "";
  txt(x, (S && S.ai ? S.ai.info[p].name : "Claude") + (plan ? " " + plan : ""), 240, 128, F(400, 22), C.accent);
  txt(x, (cfg.model || "default model") + (cfg.effort ? " · " + cfg.effort + " effort" : "") + (api ? " · API key" : plan ? "" : " · plan"), 240, 158, SMALL, C.dim);
  if (api) { txt(x, "No 5-hour or weekly limits", 240, 236, F(400, 22), C.fg); txt(x, "API keys are paid per token", 240, 270, SMALL, C.dim); return; }
  const when = (at) => { if (!at) return ""; const t = new Date(at * 1000), d = new Date(), tm = new Date(Date.now() + 86400000);
    const hm = t.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"});
    return t.toDateString() === d.toDateString() ? "Today " + hm : t.toDateString() === tm.toDateString() ? "Tomorrow " + hm
      : t.toLocaleDateString("en-GB", {weekday: "short", day: "numeric", month: "short"}).replace(",", "") + " " + hm; };
  if (u && u.windows.month && !u.windows.five_hour && !u.windows.seven_day) { txt(x, Math.round(u.windows.month.pct) + "% of this month's limit", 240, 250, F(400, 22), C.fg); return; }
  for (const [w, name, cx] of [["five_hour", "5 hours", 150], ["seven_day", "Week", 330]]) {
    const win = u && u.windows[w], v = win ? Math.round(win.pct) : null;
    ring(x, cx, 256, v || 0, name, v === null ? "--" : v + "%", v === null ? C.dim : v > 90 ? C.red : v > 70 ? C.amber : C.green);
    if (win && win.resets_at) { txt(x, "Resets", cx, 340, SMALL, C.dim); txt(x, when(win.resets_at), cx, 364, SMALL, C.fg); txt(x, "in " + fmtLeft(win.resets_at), cx, 388, SMALL, C.dim); }
  }
}
function drawCode(x) { txt(x, "Active sessions", 240, 84, TITLE, C.fg);
  const ai = S && S.ai ? S.ai.platform : "claude";
  const rows = ai === "chatgpt" ? [["Trip ideas", "chatgpt.com", C.dim], ["Open", "ChatGPT app", C.dim]]
    : ai === "gemini" ? [["Weekend plans", "gemini.google.com", C.dim]]
    : ai === "grok" ? [["News summary", "grok.com", C.dim], ["Open", "Grok app", C.dim]]
    : [["deskbot-bridge", "Working · Edit", C.accent], ["Recipe ideas", "claude.ai", C.dim], ["Open", "Claude app", C.dim]];
  rows.forEach(([n, s, col], i) => {
    const y = 160 + i * 74; x.fillStyle = C.btn; rrect(x, 240, y, 340, 62, 16); x.fill();
    x.fillStyle = col; x.beginPath(); x.arc(98, y, 7, 0, Math.PI * 2); x.fill();
    x.font = F(600, 21); x.fillStyle = C.fg; x.textAlign = "left"; x.textBaseline = "middle"; x.fillText(n, 118, y - 11);
    x.font = F(400, 17); x.fillStyle = C.dim; x.fillText(s, 118, y + 13); }); }
function drawSettings(x) {
  txt(x, "Settings", 240, 90, TITLE, C.fg);
  const v = dev || {volume: 60, brightness: 82, wake_word: true};
  [[168, "Volume", v.volume], [262, "Brightness", v.brightness]].forEach(([y, l, val]) => {
    txt(x, l, 240, y - 34, SMALL, C.dim);
    for (const [cx, plus] of [[118, false], [362, true]]) { x.fillStyle = "#596073"; x.beginPath(); x.arc(cx, y, 28, 0, Math.PI * 2); x.fill();
      x.strokeStyle = C.fg; x.lineWidth = 4; x.lineCap = "butt"; x.beginPath(); x.moveTo(cx - 11, y); x.lineTo(cx + 11, y); if (plus) { x.moveTo(cx, y - 11); x.lineTo(cx, y + 11); } x.stroke(); }
    x.fillStyle = C.faint; x.beginPath(); x.roundRect(160, y - 5, 160, 10, 5); x.fill();
    x.fillStyle = C.accent; x.beginPath(); x.roundRect(160, y - 5, Math.max(10, 160 * val / 100), 10, 5); x.fill(); });
  txt(x, "\"Hey Desk bot\"", 240, 312, SMALL, C.dim);
  x.fillStyle = v.wake_word ? C.green : "#596073"; rrect(x, 240, 352, 132, 48, 24); x.fill();
  txt(x, v.wake_word ? "On" : "Off", 240, 352, LABEL, v.wake_word ? "#000" : C.fg);
  txt(x, "v" + (dev ? dev.version : "0.1.0"), 240, 414, SMALL, C.faint);
}
function drawFace(x, theme, eye) {
  const own = [0xf6f6f8, 0xffba38, 0xf6f6f8][theme] ?? 0xf6f6f8;
  const col = hex(eye >= 0 ? eye : own);
  if (theme === 2) { for (const cx of [168, 312]) { x.fillStyle = col; rrect(x, cx, 250, 92, 150, 46); x.fill(); } return; }
  if (theme === 1) {
    for (const cx of [160, 320]) { x.fillStyle = col; rrect(x, cx, 220, 120, 96, 26); x.fill(); x.fillStyle = "#180800"; rrect(x, cx, 220, 18, 74, 9); x.fill(); }
    x.strokeStyle = "#54d6ff"; x.lineWidth = 8; x.lineCap = "round"; x.beginPath(); x.moveTo(200, 345); x.lineTo(280, 345); x.stroke(); return;
  }
  for (const cx of [165, 315]) { x.fillStyle = col; x.beginPath(); x.ellipse(cx, 220, 52, 66, 0, 0, Math.PI * 2); x.fill();
    x.fillStyle = "#121218"; x.beginPath(); x.ellipse(cx + 6, 230, 24, 30, 0, 0, Math.PI * 2); x.fill(); }
  x.strokeStyle = col; x.lineWidth = 8; x.lineCap = "round"; x.beginPath(); x.arc(240, 320, 40, 0.15 * Math.PI, 0.85 * Math.PI); x.stroke();
}
/** The face on a bot or Companion: its own, if it has one (faces.js), or the built-in eyes. */
function drawFaceOf(x, id, theme, eye) { if (!(window.ownFace && ownFace(x, id))) drawFace(x, theme, eye); }
function previewId() {
  if (section === "pages") return selRow;
  if (section === "buttons" && betaTab === "pb" && selRow[0] !== "p") return selRow;
  if (section === "buttons") return pages[btnPage] ? "p" + btnPage : "face";
  if (section === "display" || section === "sound") return section === "display" ? "settings" : "face";
  return "face";
}
// one page as the bot would draw it: for the preview and the miniatures in Your Pages
function drawPage(x, id) {
  const order = ["face", ...layout.order]; const idx = order.indexOf(id);
  x.fillStyle = "#000"; x.fillRect(0, 0, 480, 480);
  if (id === "face") drawFaceOf(x, faceFor, dev ? dev.theme : 2, dev ? dev.eye : -1);
  else if (id === "stats") drawStats(x); else if (id === "usage") drawUsage(x); else if (id === "music") drawMusic(x); else if (id === "system") drawSystem(x); else if (id === "code") drawCode(x); else if (id === "day" || id === "nas" || id === "notes") drawBoardPv(x, id); else if (id === "weather") drawWeatherPv(x); else if (id === "groups") drawGroupsPv(x); else if (id === "settings") drawSettings(x);
  else if (id[0] === "p" && pages[+id.slice(1)]) drawButtons(x, pages[+id.slice(1)]);
  drawBar(x);
  if (id !== "face") drawDots(x, order.length, idx);
}
// the same for a page of another set, on a bot with these settings
let faceFor = "main";
function drawPageOf(x, id, src, on, bot) {
  const was = [pages, layout, dev];
  pages = src.pages || []; layout = src.layout; dev = on; faceFor = bot || "main";
  try { drawPage(x, id); } finally { [pages, layout, dev] = was; faceFor = "main"; }
}
function drawPreview() {
  if (!S) return;
  const x = $("pv").getContext("2d");
  $("showOnBot").hidden = betaTab === "companion";
  if (betaTab === "companion") {
    x.fillStyle = "#000"; x.fillRect(0, 0, 480, 480);
    const l = deskLook(); drawFaceOf(x, "pc", l.theme, l.eye);
    $("pvName").textContent = "Windows Companion"; $("pv").setAttribute("aria-label", "Preview of the Windows Companion"); return;
  }
  const b = betaTab === "bots" && window.botLook && botLook();
  if (b) {
    const v = b.main && dev || (b.live && b.live.settings) || {}; x.fillStyle = "#000"; x.fillRect(0, 0, 480, 480); drawFaceOf(x, b.id, v.theme == null ? 2 : v.theme, v.eye == null ? -1 : v.eye);
    $("pvName").textContent = b.room; $("pv").setAttribute("aria-label", "Preview of the " + b.room + " bot"); $("showOnBot").textContent = "Show on bot"; $("showOnBot").disabled = !b.connected; return;
  }
  const id = previewId(); const idx = ["face", ...layout.order].indexOf(id);
  drawPage(x, id);
  $("pvName").textContent = pageName(id) + (idx < 0 ? " (hidden)" : "");
  $("pv").setAttribute("aria-label", "Preview of the bot's screen: " + pageName(id));
  const cmp = pbFor === "desk"; $("showOnBot").textContent = cmp ? "Show on the companion" : "Show on bot";
  $("showOnBot").disabled = (cmp ? !(S.desktop && S.desktop.connected) : !dev) || idx < 0;
}
$("showOnBot").onclick = () => api("/api/show", betaTab === "bots" && botLook() ? {page: "face", bot: botLook().id} : {page: previewId(), desk: pbFor === "desk", ...(pbOne() && {bot: pbFor})}).catch((e) => setSaved("err", e.message));


// ------------------------------------------------------------ AI ---
// (each one's steps and links are in aisetup.js)
const AI_TOOL = {claude: "Claude Code", chatgpt: "Codex"};
const AIS = ["claude", "chatgpt", "gemini", "grok"], keyOnly = (p) => p === "gemini" || p === "grok";
let aiStatus = null, aiSel = null;
const aiP = () => aiSel || S.ai.platform;
// a letter in a colour of its own for each: not anybody's logo
const AI_MARK = {claude: ["C", "#c25f38"], gemini: ["G", "#3f74dc"], chatgpt: ["O", "#1f8566"], grok: ["X", "#666978"], ollama: ["L", "#7a4fc4"]};
function aiBadge(p, size) {
  const [l, c] = AI_MARK[p] || ["?", "#666978"], i = document.createElement("i"); i.className = "aib"; i.textContent = l; i.setAttribute("aria-hidden", "true");
  i.style.background = c; i.style.setProperty("--s", (size || 26) + "px"); return i;
}
/** Its key is saved, but it can't answer till a model is chosen. */
const aiNoModel = (p) => S.ai[p].via === "api" && !S.ai[p].model && (S.ai.info[p].key || S.ai.info[p].env_key);
/** Has the bridge choose a model to start with for it. False (and said why) if that didn't work. */
async function aiModelFor(p) {
  renderAi(); $("aiErr").textContent = "";
  try { await api("/api/ai/model", {platform: p}); await load(true); return true; }
  catch (e) { $("aiErr").textContent = "No model could be chosen for " + S.ai.info[p].name + ": " + e.message; return false; }
}
/** Which bots it's ticked on: "On Desk and the Companion", or what pressing it does. */
function aiWhere(p) {
  const bots = ((S.bots && S.bots.list) || []).filter((b) => !b.blocked), on = bots.filter((b) => b.ais.includes(p));
  if (on.length) return bots.length < 2 ? "On your bot" : "On " + on.map((b) => b.main ? b.room + " and the Companion" : b.room).join(", ");
  return S.ask.connected.includes(p) ? "Ready to use" : "";
}
function aiSummary(p) {
  const info = S.ai.info[p], cfg = S.ai[p];
  const day = (t) => new Date(t).setHours(0, 0, 0, 0), days = info.tested ? Math.round((day(Date.now()) - day(info.tested * 1000)) / 86400000) : -1;
  const tested = days < 0 ? "" : " · tested " + (!days ? "today" : days === 1 ? "yesterday" : days + " days ago");
  if (cfg.via === "api") return info.key || info.env_key ? "API key saved" + tested : "Needs an API key";
  const st = aiStatus && aiStatus[p];
  if (!st) return "Checking…";
  if (!st.installed) return (AI_TOOL[p] || "Its tool") + " not installed";
  return st.signed_in ? "Signed in" + tested : "Not signed in";
}
function renderAi() {
  if (!S || !S.ai) return;
  const p = aiP(), info = S.ai.info[p], cfg = S.ai[p];
  // whose model and effort: only asked when there's more than one
  const whose = $("aiWhose"), some = AIS.filter((x) => S.ask.connected.includes(x) || aiNoModel(x) || x === p); whose.textContent = ""; whose.hidden = some.length < 2;
  for (const x of some) { const c = document.createElement("button"); c.className = "chip"; c.type = "button"; c.textContent = S.ai.info[x].name; c.setAttribute("aria-pressed", String(x === p)); c.onclick = () => { aiSel = x; aiTyping = false; renderAi(); if (!aiList[aiListOf()]) loadModels(false); }; whose.append(c); }
  $("aiConnTitle").textContent = "Set Up " + info.name;
  $("aiConnHint").textContent = cfg.via === "cli" ? "DeskBudai never asks for or keeps your password: sign-in happens in your browser."
    : "The key is kept in deskbot_keys.json on this PC and never shown again.";
  const ways = $("aiWays"); ways.textContent = ""; ways.hidden = info.ways.length < 2;
  for (const w of info.ways) {
    const c = document.createElement("button"); c.className = "chip"; c.textContent = w === "cli" ? "Use my " + info.name + " plan" : "Use an API key";
    c.setAttribute("aria-pressed", cfg.via === w ? "true" : "false");
    c.onclick = () => { cfg.via = w; const e = S.ai.info[p].efforts[w]; if (cfg.effort && !e.includes(cfg.effort)) cfg.effort = "";
      cfg.model = ""; queueSave({ai: {[p]: {via: w, model: "", effort: cfg.effort}}}, 0); renderAi(); loadModels(false); };
    ways.append(c);
  }
  const cli = cfg.via === "cli";
  $("aiCli").hidden = !cli; $("aiApi").hidden = cli;
  if (cli) {
    $("aiCliName").textContent = AI_TOOL[p] + " on This PC";
    const st = aiStatus && aiStatus[p];
    $("aiCliState").textContent = !st ? "Checking…" : !st.installed ? "Not found. Check Again picks it up without restarting DeskBudai." : st.signed_in ? ("Signed in" + (st.detail ? " · " + st.detail : "")) : "Found, not signed in yet";
    $("aiSignin").disabled = !st || !st.installed;
  } else {
    $("aiKeyHint").textContent = info.key ? "Saved: " + info.key : info.env_key ? "Using ANTHROPIC_API_KEY from this PC" : "No key saved";
    $("aiKeyDel").disabled = !info.key;
  }
  renderModels();
  const ef = $("aiEffort"); ef.textContent = "";
  for (const e of ["", ...(info.efforts[cfg.via] || [])]) { const o = document.createElement("option"); o.value = e; o.textContent = e ? ({xhigh: "Extra high"}[e] || e[0].toUpperCase() + e.slice(1)) : p === "claude" && cfg.via !== "api" ? "Automatic (quick)" : "Default"; ef.append(o); }
  ef.value = cfg.effort;
  $("aiReadyLine").hidden = p !== "claude" || cfg.via === "api"; $("aiReady").checked = S.ai.keep_ready !== false;
  if (window.askDraw) askDraw();
  if (window.renderHome) renderHome(); // (the banners say whose connection and model these are)
}
async function loadAiStatus() {
  if (!aiList[aiListOf()]) loadModels(false);
  try { aiStatus = await api("/api/ai/status"); } catch (e) { aiStatus = {}; }
  renderAi();
  if (section === "setup") renderGuide();
}
// The models to choose from: Claude Code's own list for the plan it's signed in with, a platform's list for a key, or a name typed in.
const OTHER = "\u0001";
let aiList = {}, aiTyping = false;
const aiListOf = () => aiP() + "/" + S.ai[aiP()].via;
function renderModels() {
  const p = aiP(), cfg = S.ai[p], cli = cfg.via === "cli", r = aiList[aiListOf()], sel = $("aiPick"), list = r ? r.models : [];
  const opt = (v, t) => { const o = document.createElement("option"); o.value = v; o.textContent = t; return o; };
  const all = list.map((m) => typeof m === "string" ? {id: m, name: m} : m);
  if (!all.some((m) => !m.id)) all.unshift({id: "", name: cli ? "Default" : "None Chosen"});
  if (cfg.model && !all.some((m) => m.id === cfg.model)) all.push({id: cfg.model, name: cfg.model});
  sel.replaceChildren(...all.map((m) => opt(m.id, m.name + (m.extra ? " (Costs Extra)" : ""))), opt(OTHER, "Type a Name…"));
  sel.value = aiTyping ? OTHER : cfg.model;
  $("aiModel").hidden = !aiTyping; if (document.activeElement !== $("aiModel")) $("aiModel").value = cfg.model;
  const m = all.find((x) => x.id === cfg.model) || {}, plan = r && r.plan;
  $("aiModelHint").textContent = aiTyping ? "Type the model's full name, then press Enter."
    : m.extra ? "This one isn't included in your " + (plan ? plan + " " : "") + "plan. Every question is charged to your usage credits, if you have them, and Claude Code doesn't ask first."
    : p === "claude" && cli ? (!r ? "Looking for the models on your plan…" : r.plan === "Free" && !list.length ? "The Free plan doesn't include Claude Code. Use an API key instead, or a paid plan."
      : (m.about ? m.about + ". " : "") + (r.checked ? "These are the models for your " + (plan ? plan + " plan." : "sign-in.") : "Claude Code couldn't say which your plan has, so these are the usual ones."))
    : cli ? "Default is Codex's own choice; or type a name." : list.length ? "" : "Press Get List to see your models.";
}
async function loadModels(again) {
  const p = aiP(), via = S.ai[p].via, key = aiListOf();
  $("aiModelsBtn").disabled = true;
  try {
    aiList[key] = await api("/api/ai/models", {platform: p, via, again});
    $("aiErr").textContent = aiList[key].models.length || !again || p === "claude" ? "" : "No list for this one: type the model's name.";
  } catch (e) { if (again) $("aiErr").textContent = e.message; }
  $("aiModelsBtn").disabled = false; renderModels();
}
function setModel(name) { const p = aiP(); S.ai[p].model = name; queueSave({ai: {[p]: {model: name}}}, 0); }
$("aiPick").onchange = (e) => {
  aiTyping = e.target.value === OTHER;
  if (!aiTyping) setModel(e.target.value);
  renderModels(); if (aiTyping) $("aiModel").focus();
};
$("aiCheck").onclick = () => { aiStatus = null; renderAi(); loadAiStatus(); };
$("aiSignin").onclick = async () => { $("aiErr").textContent = "";
  try { await api("/api/ai/signin", {platform: aiP()}); $("aiCliState").textContent = "Finish signing in in the window that opened, then press Check again."; }
  catch (e) { $("aiErr").textContent = e.message; } };
$("aiModelsBtn").onclick = () => loadModels(true);
$("aiModel").onchange = () => { aiTyping = false; setModel($("aiModel").value.trim()); renderModels(); };
$("aiReady").onchange = (e) => { S.ai.keep_ready = e.target.checked; queueSave({ai: {keep_ready: e.target.checked}}, 0); };
$("aiEffort").onchange = () => { const p = aiP(); S.ai[p].effort = $("aiEffort").value; queueSave({ai: {[p]: {effort: S.ai[p].effort}}}, 0); };
$("aiTest").onclick = async () => {
  const p = aiP(), out = $("aiTestOut"); out.style.color = "var(--muted)"; out.textContent = "Asking " + S.ai.info[p].name + "…";
  try { const r = await api("/api/ai/test", {platform: p}); out.style.color = "var(--ok)"; out.textContent = "“" + r.reply + "”  (" + r.by + ", " + (r.ms / 1000).toFixed(1) + " s)"; }
  catch (e) { out.style.color = "var(--bad)"; out.textContent = e.message; }
};


// ------------------------------------------------------------ wake word ---
function renderListen() {
  if (S && S.voice && document.activeElement !== $("wkPhrase")) $("wkPhrase").value = S.voice.wake_phrase;
}
$("wkSave").onclick = async () => { $("wkErr").textContent = "";
  try { await api("/api/config", {voice: {wake_phrase: $("wkPhrase").value}}); setSaved("ok", "Wake word saved"); await load(true); }
  catch (e) { $("wkErr").textContent = e.message; } };
$("wkPhrase").onkeydown = (e) => { if (e.key === "Enter") $("wkSave").click(); };

// ------------------------------------------------------------ setup ---
let SU = null;
async function loadSetup() {
  try { SU = await api("/api/setup"); } catch (e) { return; }
  const st = $("setupState");
  // the Connection settings banner opens by itself when it needs something from you
  const need = !(SU.secrets_exists && SU.token_matches);
  if (need) $("devConn").open = true;
  st.hidden = SU.secrets_exists && SU.token_matches;
  st.textContent = !SU.secrets_exists ? "Not set up yet: fill in steps 1 to 3, then press the button in step 4." :
    !SU.token_matches ? "The bot has an older token: press the button in step 4 to send it the new one." : "";
  if (!$("suSsid").value) $("suSsid").value = SU.ssid || "";
  $("suPass").placeholder = SU.has_password ? "Password: saved, blank keeps it" : "Password";
  const ips = $("suIps"); ips.textContent = "";
  for (const a of SU.pc_addresses) { const o = document.createElement("option"); o.value = a; ips.append(o); }
  if (!$("suIp").value) $("suIp").value = SU.ip || SU.pc_addresses[0] || "";
  $("suPort").textContent = ", port " + SU.bridge_port;
  $("suTok").textContent = "Token " + SU.token_hint;
  $("suTokState").textContent = SU.token_previous ? "New token: the old one keeps working until the bot has the new one."
    : SU.token_matches ? "Saved, and sent with the Wi-Fi details" : "Goes to the bot in step 4";
  $("suTokState").hidden = SU.token_matches && !SU.token_previous;
  suState();
}
// Step 4: what has been changed above, and what the button will do right now.
function suState() {
  if (!SU || !S) return;
  const need = !(SU.secrets_exists && SU.token_matches), pill = $("connPill");
  pill.textContent = need ? "Needs setting up" : S.connected ? "Working" : "Bot not connected";
  pill.className = "pill " + (!need && S.connected ? "on" : "warn");
  const ch = [];
  if ($("suSsid").value.trim() !== (SU.ssid || "")) ch.push("Wi-Fi name");
  if ($("suPass").value) ch.push("Wi-Fi password");
  if ($("suIp").value.trim() !== (SU.ip || "")) ch.push("PC address");
  if ($("suNewTok").checked) ch.push("new token");
  const pending = ch.length || !SU.token_matches;
  $("suWhat").textContent = ch.length ? "Not sent yet: " + ch.join(", ") : pending ? "Not sent yet" : "Nothing reaches the bot until you press this.";
  $("suNewTokBtn").textContent = $("suNewTok").checked ? "Keep the Old One" : "Make a New One"; $("suNewTokBtn").setAttribute("aria-pressed", String($("suNewTok").checked));
  $("suSave").textContent = S.connected ? "Save and Send" : "Save and Send by USB";
  $("suHow").textContent = S.connected
    ? "It goes over Wi-Fi. If the new details don't work, the bot goes back to the old ones by itself."
    : "The bot isn't connected, so plug it in by USB first. Without the cable, it's only saved on this PC.";
}
for (const id of ["suSsid", "suPass", "suIp", "suNewTok"]) $(id).addEventListener("input", () => { $("suMsg").textContent = ""; suState(); });
$("suNewTokBtn").onclick = () => { $("suNewTok").checked = !$("suNewTok").checked; $("suMsg").textContent = ""; suState(); };
$("suScan").onclick = async () => { $("suScanMsg").textContent = "Looking…";
  try { const r = await api("/api/setup/scan", {}); const dl = $("suNets"); dl.textContent = "";
    for (const n of r.networks) { const o = document.createElement("option"); o.value = n; dl.append(o); }
    $("suScanMsg").textContent = r.networks.length + " networks found: pick one from the name box."; $("suSsid").focus(); }
  catch (e) { $("suScanMsg").textContent = e.message; } };
$("suSave").onclick = async () => {
  const m = $("suMsg"); m.style.color = "var(--muted)"; m.textContent = "Saving…";
  try {
    const r = await api("/api/setup/write", {ssid: $("suSsid").value, password: $("suPass").value, ip: $("suIp").value, new_token: $("suNewTok").checked});
    $("suPass").value = ""; $("suNewTok").checked = false; m.style.color = "var(--ok)"; m.textContent = r.msg; loadSetup().then(renderGuide);
  } catch (e) { m.style.color = "var(--bad)"; m.textContent = e.message; }
};
// (one bot: no choice. More: any one of them, or all)
const forgetBots = () => ((S.bots || {}).list || []).filter((b) => !b.blocked);
function renderForget() {
  const l = forgetBots(), s = $("suForgetWho"), was = s.value, opts = [...l.map((b) => [b.id, botLabel(b) + (b.connected ? "" : ", not connected")]), ["all", "All Bots"]], k = JSON.stringify(opts);
  s.hidden = l.length < 2; if (s.dataset.for === k) return; s.dataset.for = k;
  s.replaceChildren(...opts.map(([v, t]) => new Option(t, v))); s.value = opts.some(([v]) => v === was) ? was : opts[0][0];
}
const botLabel = (b) => forgetBots().length > 1 && b.room && b.room !== b.name ? (b.name || "The Bot") + " (" + b.room + ")" : b.name || "The Bot";
$("suForget").onclick = async () => {
  renderForget();
  const l = forgetBots(), on = l.length > 1 ? $("suForgetWho").value : (l[0] || {id: "main"}).id, m = $("suForgetMsg"), picked = on === "all" ? l : l.filter((b) => b.id === on);
  const told = picked.filter((b) => b.connected).map(botLabel), away = picked.filter((b) => !b.connected).map(botLabel), one = told.length === 1;
  if (!told.length) { m.textContent = (away.join(", ") || "The bot") + (away.length > 1 ? " aren't" : " isn't") + " connected, so can't be told. It's sent over Wi-Fi."; return; }
  if (!confirm("Forget the Wi-Fi and PC details on " + (one ? "this bot" : "these " + told.length + " bots") + "?\n\n" + told.join("\n") + (away.length ? "\n\nNot connected, so can't be told:\n" + away.join("\n") : "") + "\n\n" + (one ? "It goes offline and shows" : "They go offline and show") + " \"Not set up yet\" until you plug " + (one ? "it" : "each one") + " in by USB and set it up again.")) return;
  try { const r = await api("/api/setup/forget", {on}); m.textContent = r.msg; } catch (e) { m.textContent = e.message; }
};


// ------------------------------------------------------------ the setup guide (right-hand pane) ---
let guideTab = "bot";
const cmd = (c) => '<div class="cmd"><code>' + esc(c) + '</code><button type="button" data-copy="' + esc(c) + '">Copy</button></div>';
const link = (u, t) => '<a href="' + esc(u) + '" target="_blank" rel="noopener">' + esc(t || u.replace(/^https:\/\//, "")) + '</a>';
const go = (sec, label) => '<button class="btn small goto" type="button" data-go="' + sec + '">' + esc(label) + '</button>';
function have(ok, yes, no) { return ok === undefined ? "" : ok ? ' <span class="have">✓ ' + esc(yes) + '</span>' : ' <span class="need">' + esc(no) + '</span>'; }
function step(done, title, body) { return '<li class="' + (done ? "done" : "") + '"><b class="t">' + esc(title) + '</b>' + body + '</li>'; }
function guideBot() {
  const t = (SU && SU.tools) || {}, sp = t.speech || {};
  const secretsOk = SU && SU.secrets_exists && SU.token_matches;
  const toolsOk = t.cargo && t.esp_toolchain && t.espflash;
  const src = !(S && S.source === false);
  const aiName = S && S.ai ? S.ai.info[S.ai.platform].name : "the AI";
  const fwBehind = S && dev && dev.version && S.fw_target && newerVer(S.fw_target, dev.version);
  return '<h2>Set up a DeskBudai from scratch</h2><p>Everything from an empty PC to a talking bot. <b>No bot yet?</b> The Windows Companion does the same job in a window on this PC: do steps 1, 3 and 7, then switch it on. Steps tick themselves off as they are done. <b>Run the setup wizard</b> (on the left) walks through the same steps and installs things for you.</p><ol>' +
    step(true, "Get DeskBudai running on this PC",
      '<p class="say">Done: you\'re in the app.</p>' +
      '<p>Two ways in, for next time or another PC:</p>' +
      '<p><b>Ready-made download</b> (no programming tools): unzip <b>DeskBudai-windows.zip</b> from the GitHub Releases page somewhere you\'ll keep it, then run <b>DeskBudai.exe</b>. If Windows says it doesn\'t know the app, choose <b>More info → Run anyway</b>.</p>' +
      '<p><b>From source</b>: clone the repository and run the installer, which installs the C++ build tools and Rust, builds the app and opens it:</p>' + cmd("powershell -ExecutionPolicy Bypass -File .\\install.ps1")) +
    (!src ? step(true, "Build tools", '<p class="say">Nothing to install: this download comes with the bot\'s firmware ready-made, and the tool that puts it on the bot.</p>') :
    step(toolsOk, "Install the firmware build tools (once)",
      '<p class="say">The ESP32 version of Rust and the flashing tool. The setup wizard installs both when it sets up your bot; or run these in PowerShell.</p>' +
      '<p>1. Rust:' + have(t.cargo, "installed", "not found yet") + ' (install.ps1 installs it, or ' + link("https://rustup.rs") + ')</p>' +
      '<p>2. The ESP32 toolchain:' + have(t.esp_toolchain, "installed", "not found yet") + '</p>' + cmd("cargo install espup --locked") + cmd("espup install") +
      '<p>3. The flashing tool:' + have(t.espflash, "installed", "not found yet") + '</p>' + cmd("cargo install espflash --locked") +
      '<div class="tip">Tools the wizard installs are found straight away. If you install one yourself, press <b>Disconnect</b>, then open DeskBudai from the desktop shortcut so the bridge can find it.</div>')) +
    step(sp.stt && sp.tts && sp.wake_stt, "Add speech (for talking to the bot)",
      '<p class="say">Speech to text uses whisper.cpp, and the bot\'s voice uses Piper. Both run on this PC: nothing you say leaves it, apart from the words of your question going to the AI.</p>' +
      '<p>In the setup wizard\'s <b>Speech</b> step, one button downloads whisper.cpp with its two models (one for questions, a tiny one for the wake word), Piper and a British English voice, and sets them up.' +
      have(sp.stt, "speech to text ready", "speech to text not set") + have(sp.wake_stt, "wake word ready", "wake word model missing") + have(sp.tts, "voice ready", "voice not set") + '</p>' +
      '<p>Then choose a voice, the wake word and the notification sounds under <b>Sound</b>. More voices download from <b>More voices…</b> there.</p>' + go("sound", "Open Sound")) +
    step(secretsOk, "Tell the bot your Wi-Fi and this PC",
      '<p class="say">Under <b>Connection settings</b> on the left, fill in steps 1 to 3, then press the <b>Save and send</b> button in step 4. (Not needed for the Windows Companion.)</p>' +
      '<p>Use a 2.4 GHz network: the bot can\'t join 5 GHz. If this PC is on Ethernet, Find networks may find nothing: type the name instead. The bot only needs to be on the same home network as the PC.</p>' +
      '<p>The bot keeps these in its own memory. A new bot gets them over USB straight after it\'s flashed. Later changes go over Wi-Fi; if the bot can\'t reach the app with new details within 90 seconds, it goes back to the old ones by itself.</p>' +
      (SU && SU.secrets_exists && !SU.token_matches ? '<div class="warn">The bot has an older token: press the button in step 4 of Connection settings to send it the new one.</div>' : "")) +
    step(S && S.connected, "Flash the bot over USB (first time)",
      '<p class="say">Plug the bot into this PC with a USB-C data cable.</p>' +
      '<p>Under <b>Maintenance</b> on the left: press <b>Find ports</b>, pick the bot\'s port, then <b>' + (src ? 'Build and flash' : 'Flash the bot') + '</b>.' + (src ? ' The first build takes a few minutes.' : '') + ' Your Wi-Fi details go over the same cable straight after.</p>' +
      '<p>A bot that says <b>Not set up yet</b> is waiting for its Wi-Fi details: with it plugged in, open <b>Connection settings</b> and press <b>Save and send</b> in step 4.</p>' +
      '<p>If it says <b>Access is denied</b>, another program has the port: close any serial monitor and try again.</p>' + go("build", "Open Maintenance")) +
    step(S && S.connected, "Check the bot connects",
      '<p class="say">The bot restarts, shows its face, and the top of this window says <b>Connected</b>.' + have(S && S.connected, "connected now", "not connected yet") + '</p>' +
      '<p>If it doesn\'t connect within a minute: check the Wi-Fi name and password, and that the PC address is right (it can change if your router gives out a new one). The first time, Windows may ask whether to allow DeskBudai on networks: choose <b>Private networks</b>.</p>') +
    step(false, "Choose the AI",
      '<p class="say">On <b>AI and usage</b> pick Claude, ChatGPT, Gemini or Grok, connect it (your plan\'s sign-in or an API key), choose the model and effort, then press <b>Ask a test question</b>.</p>' +
      '<p>The Claude, ChatGPT, Gemini and Grok tabs above have full instructions for each. ' + esc(aiName) + ' is in use now.</p>' + go("ai", "Open AI and usage")) +
    step(false, "Make it yours",
      '<p>Arrange the swipe pages (including the bot\'s <b>AI usage</b> page), edit the buttons, and choose the face, brightness and sound. On <b>Bots</b>, <b>Sleep with the PC</b> puts the bot\'s screen to sleep when you leave the PC and wakes it when you\'re back. Changes go to the bot straight away.</p>' +
      '<p><b>AI and usage</b> shows each AI\'s 5-hour and weekly limits, when they reset, and the plan you\'re on. They update each time you ask something; switch on <b>Keep it live</b> to check in between too, which uses a little of your plan.</p>' + go("pages", "Open Pages and buttons")) +
    step(S && S.desktop && S.desktop.on, "Put it on your screen too (optional)",
      '<p>The <b>Windows Companion</b> is the same bot in a small window that stays on top. Click its face to type, hold it to talk, drag its black border to move it. Double-click its face for the <b>conversation box</b>. It works beside the bot or without one.</p>' + go("companion", "Open Windows Companion")) +
    step(false, "Leave it running",
      '<p>DeskBudai runs in the background with an icon by the clock. Closing this window doesn\'t stop it, and it starts again by itself if it ever crashes. <b>Disconnect</b> (top right, or the tray menu) stops it; the desktop shortcut starts it again. Make the shortcut under <b>App settings</b> on Settings and updates. To have it start by itself, use <b>Start with Windows</b>, in the same place.</p>') +
    step(!fwBehind && !(S && S.update && S.update.newer), "Keep it up to date",
      '<p>The <b>Updates</b> card on Settings and updates checks GitHub every day for a new version of the app and of the bot\'s firmware, and shows everything that changed since yours. <b>Install the update</b> ' + (src ? 'pulls the new code and rebuilds the app' : 'downloads the new version and restarts the app') + '; then <b>Update the bot</b> sends the bot its new firmware over Wi-Fi, no cable needed.</p>' +
      (fwBehind ? '<div class="warn">The bot is on firmware ' + esc(dev.version) + ', and ' + esc(S.fw_target) + ' is ready for it.</div>' : '') +
      (src ? '<p>Changing the code yourself? Under <b>Maintenance</b>, <b>Update All</b> rebuilds the app and then updates the bots, and <b>Update Bots</b> does the bots alone. To publish a version, raise both version numbers, add it to CHANGELOG.md, push, and push a tag such as v1.2.3: GitHub builds the download.</p>' : '') +
      '') +
    '</ol>';
}
function guideClaude() {
  const t = (SU && SU.tools) || {};
  const st = aiStatus && aiStatus.claude;
  return '<h2>Claude</h2><p>Two ways in. Use your Claude plan (Pro or Max) to answer within your plan, or an API key to pay per use.</p>' +
    '<h3>With your Claude plan (recommended)</h3><ol>' +
    step(t.claude, "Install Claude Code",
      '<p class="say">Easiest: the setup wizard\'s <b>Choose the AI</b> step installs it (and Node.js) for you. Or open PowerShell (no need to run it as administrator) and run:</p>' + cmd("irm https://claude.ai/install.ps1 | iex") +
      '<p>Close PowerShell and open it again, then check it works:</p>' + cmd("claude --version") +
      '<div class="warn">If it says claude isn\'t recognised, the installer didn\'t add its folder to PATH. Add <b>%USERPROFILE%\\.local\\bin</b> to your user PATH (Start → "Edit environment variables for your account" → Path → New), then open a new PowerShell.</div>' +
      have(t.claude, "installed", "not found yet: the setup wizard\'s AI step can install it; if you installed it yourself, press Check again on AI and usage")) +
    step(st && st.signed_in, "Sign in",
      '<p class="say">On AI and usage choose <b>Claude</b>, then <b>Use my Claude plan</b>, then <b>Sign in…</b></p>' +
      '<p>A window opens and takes you to the sign-in page in your browser. Sign in with your Claude account, then come back and press <b>Check again</b>.' + have(st && st.signed_in, "signed in", st ? "not signed in yet" : undefined) + '</p>') +
    step(false, "Pick a model and effort",
      '<p><b>sonnet</b> is a good everyday choice, <b>opus</b> is stronger on hard questions, and <b>haiku</b> is the fastest. Leave effort on <b>Automatic (quick)</b> for fast answers; higher thinks longer and uses more of your plan. <b>Keep Claude ready</b> has Claude open and waiting, so answers start sooner.</p>') +
    step(false, "Test it",
      '<p>Press <b>Ask a test question</b>. The bot\'s top bar and its AI usage page then show your plan\'s 5-hour and weekly usage. They update each time you ask something.</p>' + go("ai", "Open AI and usage")) + '</ol>' +
    '<h3>With an API key</h3><ol>' +
    step(false, "Create a key", '<p class="say">Sign in at ' + link("https://platform.claude.com") + ', go to ' + link("https://platform.claude.com/settings/keys", "Settings → API keys") + ' and press <b>Create key</b>.</p>' +
      '<p>The key starts with sk-ant- and is shown only once, so copy it straight away. API use is billed separately from Claude plans: add credits on the Billing page first.</p>') +
    step(false, "Add it to DeskBudai", '<p>On AI and usage choose Claude, then <b>Use an API key</b>, paste the key, press <b>Save key</b>, then <b>Get list</b> and pick a model.</p>') + '</ol>' +
    '<h3>Claude Code sessions on the bot</h3><p>The Active sessions page shows Claude Code terminals once it\'s set up: press <b>Set Up</b> beside Claude Code, under Integrations, Claude Code and Codex. The Claude app and claude.ai tabs show up without any setup.</p>';
}
function guideChatgpt() {
  const t = (SU && SU.tools) || {};
  const st = aiStatus && aiStatus.chatgpt;
  return '<h2>ChatGPT</h2><p>Use your ChatGPT plan through OpenAI\'s Codex tool, or an OpenAI API key to pay per use.</p>' +
    '<p class="say">A note on safety: Codex (the ChatGPT plan option) can read files on this PC while it answers. On Windows its read-only mode can\'t be fenced to a single folder, so for the most privacy use <b>Claude</b> (it answers with its tools off) or ChatGPT with an <b>API key</b> (which has no access to your PC).</p>' +
    '<h3>With your ChatGPT plan (recommended)</h3><ol>' +
    step(t.node, "Install Node.js",
      '<p class="say">Codex installs through npm, which comes with Node.js. The setup wizard\'s <b>Choose the AI</b> step installs both for you. Or get the LTS version from ' + link("https://nodejs.org") + ', or in PowerShell run:</p>' + cmd("winget install OpenJS.NodeJS.LTS") +
      '<p>Then open a new PowerShell window.' + have(t.node, "installed", "not found yet") + '</p>') +
    step(t.codex, "Install Codex", cmd("npm i -g @openai/codex") + '<p>Check it works:</p>' + cmd("codex --version") +
      have(t.codex, "installed", "not found yet: the setup wizard\'s AI step can install it; if you installed it yourself, press Check again on AI and usage")) +
    step(st && st.signed_in, "Sign in",
      '<p class="say">On AI and usage choose <b>ChatGPT</b>, then <b>Use my ChatGPT plan</b>, then <b>Sign in…</b></p>' +
      '<p>A window runs Codex\'s sign-in, which opens your browser. Sign in with your ChatGPT account, then press <b>Check again</b>. Codex comes with ChatGPT plans; how much you can use depends on the plan.' + have(st && st.signed_in, "signed in", st ? "not signed in yet" : undefined) + '</p>') +
    step(false, "Pick a model and effort",
      '<p>Leave the model blank for Codex\'s own default, or type a model name. Effort runs from low to extra high.</p>') +
    step(false, "Test it", '<p>Press <b>Ask a test question</b>.</p>' + go("ai", "Open AI and usage")) + '</ol>' +
    '<h3>With an API key</h3><ol>' +
    step(false, "Create a key", '<p class="say">Sign in at ' + link("https://platform.openai.com") + ', open ' + link("https://platform.openai.com/api-keys", "API keys") + ' and press <b>Create new secret key</b>.</p>' +
      '<p>Copy it straight away: it is shown only once. API use is billed separately from ChatGPT plans, so add a payment method under Settings → Billing first.</p>') +
    step(false, "Add it to DeskBudai", '<p>On AI and usage choose ChatGPT, then <b>Use an API key</b>, paste the key, press <b>Save key</b>, then <b>Get list</b> and pick a model.</p>') + '</ol>' +
    '<h3>ChatGPT on the bot</h3><p>Active sessions shows the ChatGPT and Codex desktop apps and chatgpt.com tabs, and Codex at work once it\'s set up under Integrations, Claude Code and Codex. The usage bars fill in when Codex reports your plan\'s limits.</p>';
}
function guideGemini() {
  const k = S && S.ai && S.ai.info.gemini.key;
  return '<h2>Gemini</h2><p>Gemini connects with an API key from Google AI Studio. There is a free allowance, with limits on how much you can ask; above it, use is paid. A Google AI Pro or Ultra plan doesn\'t include API use.</p><p>On the free allowance Google may use what you ask to improve its products, so keep private things for a paid key.</p><ol>' +
    step(!!k, "Create a key", '<p class="say">Sign in at ' + link("https://aistudio.google.com/api-keys", "Google AI Studio") + ' and press <b>Create API key</b>.</p>') +
    step(!!k, "Add it to DeskBudai", '<p>On AI and usage choose <b>Gemini</b>, paste the key and press <b>Save key</b>.' + have(k ? true : undefined, "key saved", "") + '</p>') +
    step(false, "Pick a model and effort", '<p>Press <b>Get list</b> and choose a model (a Flash model is quick, and suits short questions). Effort runs from minimal to high; leave it on Default for the model\'s own setting.</p>') +
    step(false, "Test it", '<p>Press <b>Ask a test question</b>.</p>' + go("ai", "Open AI and usage")) + '</ol>' +
    '<h3>Gemini on the bot</h3><p>Active sessions shows gemini.google.com tabs. The usage bars stay empty: API use has no plan limits to show.</p>';
}
function guideGrok() {
  const k = S && S.ai && S.ai.info.grok.key;
  return '<h2>Grok</h2><p>Grok connects with an xAI API key, paid per use. A Grok or X subscription doesn\'t include API use.</p><ol>' +
    step(false, "Create an xAI account", '<p class="say">Sign up at ' + link("https://console.x.ai") + '. An existing Grok account works.</p>') +
    step(false, "Add credits", '<p>In the console open <b>Billing</b> and buy prepaid credits. The API won\'t answer without them.</p>') +
    step(!!k, "Create a key", '<p class="say">Open <b>API Keys</b> and press <b>Create API Key</b>.</p><p>It starts with xai- and is shown only once, so copy it straight away.</p>') +
    step(!!k, "Add it to DeskBudai", '<p>On AI and usage choose <b>Grok</b>, paste the key and press <b>Save key</b>.' + have(k ? true : undefined, "key saved", "") + '</p>') +
    step(false, "Pick a model and effort", '<p>Press <b>Get list</b> and choose a model (the newest grok-4 model is a good start). Effort runs from low to extra high; leave it on Default for the model\'s own setting.</p>') +
    step(false, "Test it", '<p>Press <b>Ask a test question</b>.</p>' + go("ai", "Open AI and usage")) + '</ol>' +
    '<h3>Grok on the bot</h3><p>Active sessions shows the Grok app and grok.com tabs. The usage bars stay empty: API use has no plan limits to show.</p>';
}
function guideHelp() {
  return '<h2>If something goes wrong</h2>' +
    '<h3>The bot says "Not set up yet"</h3><p>It has no Wi-Fi details. Plug it in by USB and pick its port under <b>Maintenance</b>. Then open <b>Connection settings</b> and press <b>Save and send</b> in step 4.</p>' +
    '<h3>The bot won\'t connect</h3><p>Check the Wi-Fi is 2.4 GHz and the name and password are right, and that the PC address hasn\'t changed (ipconfig shows it). Then plug the bot in by USB and press <b>Save and send</b> under Connection settings. Allow DeskBudai through Windows Firewall on private networks.</p>' +
    '<h3>New Wi-Fi details didn\'t take</h3><p>If the bot can\'t reach the app with the new details within 90 seconds, it goes back to the old ones. Check them and save again, or send them over USB.</p>' +
    '<h3>The bot keeps disconnecting</h3><p>The log (deskbot_bridge.log in the DeskBudai folder) says why each time the bot reconnects, and how often its Wi-Fi has dropped. Frequent Wi-Fi drops usually mean a weak signal where the bot sits.</p>' +
    '<h3>The Windows Companion isn\'t showing</h3><p>Check it\'s switched on in its tab, then press <b>Bring it back</b> under Size and position. If the tab says Starting for more than a few seconds, the end of deskbot_bridge.log says why.</p>' +
    '<h3>The Windows Companion has disappeared</h3><p>If <b>Hide until I say the wake word</b> is on, say the wake word, or press <b>Show it now</b> under Size and position in its tab.</p>' +
    '<h3>Answers take too long</h3><p>On AI and usage, leave <b>Keep Claude ready</b> on, choose haiku or sonnet, and set effort to <b>Automatic (quick)</b>.</p>' +
    '<h3>The Windows Companion can\'t hear me</h3><p>Hold its face for about a second before you speak, and keep holding. In Windows, open Settings → Privacy and security → Microphone and let desktop apps use it. The wake word is off until you switch it on in its tab.</p>' +
    '<h3>The app says it lost the bridge</h3><p>It normally starts again within a few seconds and the window reconnects. If it stays, open DeskBudai from the desktop shortcut; the end of deskbot_bridge.log says what went wrong.</p>' +
    '<h3>Access is denied when flashing</h3><p>Another program has the USB port. Close serial monitors and terminals using it, then try again.</p>' +
    '<h3>Updating the bot fails</h3><p>The bot keeps running its current firmware. Plug it into this PC with a USB-C data cable and press <b>Update the bot</b> again: it uses the cable first, and Wi-Fi only if there isn\'t one.</p>' +
    '<h3>The update check can\'t see GitHub</h3><p>A private repository needs the GitHub CLI signed in on this PC: run <b>gh auth login</b>. From source, commit your own changes before installing an update, as it pulls the new code.</p>' +
    '<h3>Windows warns about DeskBudai.exe</h3><p>The download isn\'t code-signed yet, so Windows doesn\'t know it: choose <b>More info → Run anyway</b>.</p>' +
    '<h3>"isn\'t installed" after installing a tool yourself</h3><p>For Claude Code or Codex, press <b>Check again</b> on AI and usage. The bot\'s build tools are looked for when the bridge starts: press <b>Disconnect</b>, then open DeskBudai from the desktop shortcut. Tools the wizard installs are found straight away.</p>' +
    '<h3>The AI test fails</h3><p>Plan sign-ins expire now and then: press Sign in… again. For API keys, check you have credits, and that the key wasn\'t removed in the provider\'s console.</p>' +
    '<h3>Usage isn\'t updating</h3><p>Plan figures arrive with each question and, if you switch it on, with the live check (Usage → Keep it live). Press <b>Check now</b> for fresh ones. API keys have no 5-hour or weekly limits.</p>' +
    '<h3>Slow or missing wake word</h3><p>Run the wizard\'s <b>Speech</b> step: it adds the small wake-word model if it\'s missing.</p>';
}
function renderGuide() {
  const g = $("guide");
  const tabs = [["bot", "Set up the bot"], ["claude", "Claude"], ["chatgpt", "ChatGPT"], ["gemini", "Gemini"], ["grok", "Grok"], ["help", "Problems"]];
  const body = {bot: guideBot, claude: guideClaude, chatgpt: guideChatgpt, gemini: guideGemini, grok: guideGrok, help: guideHelp}[guideTab]();
  g.innerHTML = '<div class="gtabs" role="tablist">' + tabs.map(([k, n]) => '<button type="button" class="chip" role="tab" data-gtab="' + k + '" aria-pressed="' + (k === guideTab) + '">' + n + '</button>').join("") + '</div>' + body;
}
$("guide").addEventListener("click", (e) => {
  const b = e.target.closest("button"); if (!b) return;
  if (b.dataset.gtab) { guideTab = b.dataset.gtab; renderGuide(); document.querySelector("aside").scrollTop = 0; if (guideTab !== "bot" && !aiStatus) loadAiStatus(); }
  else if (b.dataset.copy) { navigator.clipboard.writeText(b.dataset.copy).then(() => { b.textContent = "Copied"; setTimeout(() => b.textContent = "Copy", 1500); }); }
  else if (b.dataset.go) showSection(b.dataset.go);
});

// ------------------------------------------------------------ state, sections, events ---
// The usual names lead to the tab that holds them (betaTab is the tab that's open).
const BETA_OF = {pages: "pb", buttons: "pb", face: "appearance", display: "appearance", sound: "voice", ai: "aiusage", usage: "aiusage", setup: "device", build: "device"};
// what the rest of the page treats the tabs as (for the preview and loading data)
const BETA_AS = {home: "home", pb: "buttons", appearance: "face", voice: "sound", aiusage: "ai", device: "build", bots: "bots", integrations: "integrations", calendar: "calendar", notes: "notes"};
let betaTab = "home", betaGuide = false;
function setGuide(on) { betaGuide = on; $("devGuide").textContent = on ? "Close the Guide" : "Show the Guide"; }
function showSection(s) {
  s = BETA_OF[s] || s;
  if (betaTab !== s) document.querySelector("main").scrollTop = 0; // each page starts at its top
  betaTab = s;
  document.body.dataset.tab = s;
  if (s !== "pb") setPbFor("bot");
  const as = BETA_AS[s] || s;
  section = as;
  document.querySelectorAll("nav button").forEach((b) => b.dataset.s === s ? b.setAttribute("aria-current", "page") : b.removeAttribute("aria-current"));
  document.querySelectorAll("main section").forEach((e) => e.hidden = e.id !== "s-" + s);
  if (as === "build" && !$("port").options.length) findPorts();
  if (as === "build") renderPosture();
  if (as === "ai") { aiSel = null; renderAi(); loadAiStatus(); }
  if (s === "usage" || s === "aiusage" || s === "home") loadUsage();
  if (s === "device") loadSetup();
  if (s === "companion") { loadPcDevices().then(renderDesk); }
  $("pbSide").hidden = s !== "pb";
  if (s === "home") { renderHome(); if (window.measureHome) measureHome(); }
  if (s === "pb") pbTitle();
  // the setup guide opens from its button under Setup and Connection, and stays beside Settings and Updates until it's closed
  const guide = s === "device" && betaGuide;
  document.querySelector(".wrap").classList.toggle("guide-open", guide);
  $("guide").hidden = !guide;
  document.querySelectorAll("[data-pv]").forEach((e) => e.hidden = guide);
  if (guide) { renderGuide(); loadSetup().then(renderGuide); if (!aiStatus) loadAiStatus(); }
  if (["integrations", "calendar", "connect"].includes(s)) loadIntegrations(); if (s === "calendar") loadCalendar(); if (s === "notes") { loadNotes(); drawNotes(); }
  infoHover = null; renderBtnInfo(); if (s === "buttons") renderPageApps();
  drawPreview();
  if (s === "bots" && window.drawBots) drawBots(true);
}
document.querySelectorAll("nav button").forEach((b) => b.onclick = () => showSection(b.dataset.s));
const PZ_DOT = {ok: "✓", warn: "!", bad: "✕"};
async function renderPosture(force) {
  const box = $("postureList"), sum = $("postureSummary");
  if (force) sum.textContent = "Checking…";
  let s;
  try { s = await api("/api/posture"); } catch (e) { sum.textContent = "Couldn't run the check: " + (e.message || e); return; }
  const pill = $("secPill");
  pill.textContent = s.bad ? s.bad + " To Fix" : s.warn ? s.warn + " To Look At" : "All Good"; pill.className = "pill" + (s.bad || s.warn ? "" : " ok");
  // its sub-tab says so too, when there's something to do
  if (window.subFlag) window.subFlag("device", 2, !!(s.bad || s.warn));
  if (s.overall === "ok") sum.textContent = "All good — every control is in place.";
  else { const bits = []; if (s.bad) bits.push(s.bad + (s.bad === 1 ? " thing to fix" : " things to fix")); if (s.warn) bits.push(s.warn + (s.warn === 1 ? " thing to look at" : " things to look at")); sum.textContent = bits.join(", ") + "."; }
  box.textContent = "";
  for (const it of s.items) {
    const row = document.createElement("div"); row.className = "line pz";
    const tag = document.createElement("span"); tag.className = "pzdot " + it.state; tag.textContent = PZ_DOT[it.state] || "·"; tag.setAttribute("aria-label", it.state === "ok" ? "In place" : it.state === "warn" ? "Look at" : "Fix");
    const w = document.createElement("div"); w.className = "what";
    const b = document.createElement("b"); b.textContent = it.label;
    const sm = document.createElement("small"); sm.textContent = it.note;
    w.append(b, sm); row.append(tag, w); box.append(row);
  }
}
$("postureCheck").onclick = () => renderPosture(true);
function renderConn() {
  renderDesk();
  if (document.activeElement !== $("autoStart")) $("autoStart").value = S.autostart || "off";
  suState();
  const app = S.bridge_version, bot = S.connected && dev && dev.version, apart = !!bot && bot !== app;
  $("conn").querySelector(".dot").className = "dot " + (S.connected ? "on" : "off");
  $("connText").textContent = S.connected ? "Connected" : "Not Connected";
  $("connApp").textContent = app; $("connBot").textContent = bot || "–";
  $("connBotAt").classList.toggle("apart", apart);
  $("conn").title = S.connected && S.peer ? "The bot's address: " + S.peer : "";
  $("connBotAt").title = apart ? "The app and the bot are on different versions: see Settings and Updates, Updates." : bot ? "The app and the bot are on the same version." : "";
  if (window.drawBots) drawBots();
}
function renderName() { const n = S.name || "DeskBudai"; pill("apNamePill", n !== "DeskBudai", n); $("hdName").textContent = n; $("hdName").hidden = n === "DeskBudai"; $("botNameUsual").hidden = n === "DeskBudai"; if (document.activeElement !== $("botName")) $("botName").value = n; }
$("botNameSave").onclick = async () => { queueSave({name: $("botName").value.trim()}, 0); setTimeout(() => load(true).catch(() => {}), 400); };
$("botNameUsual").onclick = () => { $("botName").value = ""; $("botNameSave").onclick(); };
$("botName").onkeydown = (e) => { if (e.key === "Enter") { e.target.blur(); $("botNameSave").onclick(); } };
function renderAll() { renderName(); renderMode(); renderStudio(); renderListen(); renderPages(); renderStart(); renderButtonsTabs(); renderSlots(); renderEditor(); renderFace(); renderDevice(); renderVoice(); renderConn(); setJob(S.job); renderAi(); if (window.renderMay) renderMay(); drawPreview(); if (section === "setup") renderGuide();  if (window.renderHome) renderHome(); }
async function load(keepEdits) {
  S = await api("/api/state");
  // after any restart or update of the bridge, load the page again, so the window always shows
  // the app that is running now
  if (pageId && ((S.page_id && S.page_id !== pageId.page) || (S.boot && S.boot !== pageId.boot))) { location.reload(); return; }
  pageId = pageId || {page: S.page_id, boot: S.boot};
  if (U && S.ai && U.selected !== S.ai.platform) loadUsage();
  dev = S.device && S.device.t === "settings" ? S.device : null;
  if (S.progress && !(S.progress.done && updProg)) updStep(S.progress);
  else if (UPD_JOBS[S.job] && !(updProg && updProg.state === "running")) updJob({name: S.job, state: "running"});
  if (pbOne() && !((S.bots && S.bots.list) || []).some((b) => b.id === pbFor && !b.blocked)) pbFor = "bot";
  if (!keepEdits || !saveTimer) { pages = pbSrc().pages || []; layout = JSON.parse(JSON.stringify(pbSrc().layout || S.layout)); }
  if (btnPage >= pages.length) btnPage = 0;
  $("shortcutCard").hidden = !S.windows;
  if (!$("port").options.length && S.app.serial_port) { const o = document.createElement("option"); o.value = o.textContent = S.app.serial_port; $("port").append(o); }
  renderAll();
  if (window.tgState) tgState();
}
function connectEvents() {
  const es = new EventSource(passed("/api/events"));
  es.onopen = () => { stopped = false; $("down").textContent = DOWN_TEXT; $("down").classList.remove("show"); $("disconnect").disabled = false; loadHistory(); if (window.dlLoad) dlLoad(); saveKept().then(() => load(true)).catch(() => {}); loadNotes(); };
  es.onerror = () => { $("down").classList.add("show"); };
  es.onmessage = (m) => {
    let e; try { e = JSON.parse(m.data); } catch (x) { return; }
    if (window.loHear) loHear(e);
    if (e.k === "log") { logLine(e.line); }
    else if (e.k === "history") loadHistory();
    else if (e.k === "progress") updStep(e.p);
    else if (e.k === "downloads") { if (window.dlHear) dlHear(e.list); }
    else if (e.k === "settings") { dev = e.settings; renderMode(); renderFace(); renderDevice(); renderConn(); setJob(S.job); renderListen(); drawPreview(); if (window.renderHome) renderHome(); }
    else if (e.k === "bot") botEvent(e);
    else if (e.k === "tap") tapSeen(e.n);
    else if (e.k === "all") askSeen(e.m);
    else if (e.k === "intercom") loadIntercom();
    else if (e.k === "faces") loadFaces();
    else if (e.k === "jolt") ttJolt(e);
    else if (e.k === "taptest") { if (S && S.taps) S.taps.testing = e.on; renderTapTest(); }
    else if (e.k === "integrations") { if (["integrations", "calendar", "connect"].includes(betaTab)) loadIntegrations(); }
    else if (e.k === "profiles") loadProfiles();
    else if (e.k === "calendar") { if (betaTab === "calendar") loadCalendar(); }
    else if (e.k === "notes") { loadNotes(); if (betaTab === "calendar") loadCalendar(); }
    else if (e.k === "state") load(true).then(() => { renderFocus(); notesDesk(); }).catch(() => {});
    else if (e.k === "job") { updJob(e); S.job = e.state === "running" ? e.name : null; setJob(S.job); if (window.renderHome) renderHome(); if (e.state !== "running" && window.wzJobDone) wzJobDone(e);
      if (e.state !== "running") setSaved(e.state === "ok" ? "ok" : "err", e.said || (e.state === "ok" ? "Done" : "That didn't work")); }
    else if (e.k === "voice") {
      if (e.error === "stopped") delete vDl[e.key];
      else if (e.error) { vDl[e.key] = {error: e.error}; $("vErr").textContent = e.error; }
      else if (e.pct >= 100) { delete vDl[e.key]; setSaved("ok", "Voice downloaded"); }
      else vDl[e.key] = {pct: e.pct};
      if (vCat) renderCatalogue();
    }
    else if (e.k === "usage") loadUsage();
    else if (e.k === "update") { S.update = e.info; renderUpdate(); }
    else if (e.k === "net") { setSaved(e.ok ? "ok" : "err", e.msg); loadSetup(); }
    else if (e.k === "ota") { const bar = $("otaBar"); bar.hidden = e.pct === null; bar.firstElementChild.style.width = (e.pct || 0) + "%"; botEvent(e); }
  };
}
// ------------------------------------------------------------ usage page ---
async function loadUsage() { try { U = await api("/api/usage"); renderUsage(); drawPreview(); } catch (e) { $("usageCards").textContent = e.message; } }
const fmtN = (n) => n >= 1e6 ? (n / 1e6).toFixed(1) + "M" : n >= 1e4 ? Math.round(n / 1e3) + "k" : n >= 1e3 ? (n / 1e3).toFixed(1) + "k" : String(n);
function fmtLeft(at) {
  const s = Math.max(0, at - Date.now() / 1000);
  if (s < 60) return "under a minute";
  const d = Math.floor(s / 86400), h = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60);
  return d ? d + " d " + h + " h" : h ? h + " h " + m + " min" : m + " min";
}
function fmtAt(at) {
  const t = new Date(at * 1000), today = new Date();
  const hm = t.toLocaleTimeString([], {hour: "2-digit", minute: "2-digit"});
  return t.toDateString() === today.toDateString() ? hm : t.toLocaleDateString([], {weekday: "short"}) + " " + hm;
}
function ago(at) { const s = Date.now() / 1000 - at; return s < 90 ? "just now" : s < 5400 ? Math.round(s / 60) + " min ago" : s < 172800 ? Math.round(s / 3600) + " h ago" : Math.round(s / 86400) + " days ago"; }
function meter(label, pct, resetsAt, sub) {
  const p = Math.round(pct), cls = p >= 90 ? "full" : p >= 70 ? "hi" : "";
  return `<div class="umeter"><div class="row1"><span>${label}</span><b>${p}%</b></div>
    <div class="bar" role="progressbar" aria-label="${label}" aria-valuenow="${p}" aria-valuemin="0" aria-valuemax="100"><div class="${cls}" style="width:${p}%"></div></div>
    <div class="sub">${resetsAt ? "Resets in " + fmtLeft(resetsAt) + " (" + fmtAt(resetsAt) + ")" : "Not started: the window begins with the next question"}${sub ? " · " + sub : ""}</div></div>`;
}
let uChecking = null, uErr = {};
const uOpen = new Set(); // (whose Details are open)
/** One of a line's two figures: a percentage with a bar, or a count. */
function uFigure(label, w, p) {
  if (typeof w === "number") return `<div><div class="row1"><span>${label}</span><b>${w} ${w === 1 ? "ask" : "asks"}</b></div></div>`;
  const pct = w ? Math.round(w.pct) : null;
  return `<div><div class="row1"><span>${label}</span><b>${w && w.full ? "Used up" : w ? (w.about ? "about " : "") + pct + "% used" : "--"}</b></div>
    <div class="bar" role="progressbar" aria-label="${label}" aria-valuemin="0" aria-valuemax="100"${w ? ` aria-valuenow="${pct}"` : ""}><div style="width:${pct || 0}%;background:${AI_MARK[p][1]}"></div></div>
    <small>${!w ? "" : w.resets_at ? "Resets in " + fmtLeft(w.resets_at) + " (" + fmtAt(w.resets_at) + ")" : "Starts with the next question"}</small></div>`;
}
const U_KEY = "Counted by DeskBudai. An API key is paid by use, with no 5-hour or weekly limit.";
const U_NOTE = {gemini: "Counted by DeskBudai. Google has no hourly or weekly limit to show.", grok: "Counted by DeskBudai. Paid credits; your balance is at console.x.ai.", claude: U_KEY, chatgpt: U_KEY};
function renderUsage() {
  if (!U) return;
  if (U.live) {
    const sel = $("uEvery"), m = String(U.live.every_min);
    if (![...sel.options].some((o) => o.value === m)) { const o = document.createElement("option"); o.value = o.textContent = m; sel.append(o); }
    $("uLive").checked = U.live.on; sel.value = m; sel.disabled = !U.live.on;
  }
  const day = U.gemini.day || {}, box = $("usageCards");
  if (document.activeElement !== $("uGemDay")) $("uGemDay").value = day.limit || "";
  if (document.activeElement.tagName === "SELECT" && box.contains(document.activeElement)) return; // (a plan is being picked)
  // (Local AI's line is only there while it's switched on)
  const order = [...new Set([...AIS, "ollama"])].filter((p) => U[p]).sort((a, b) => (b === U.selected) - (a === U.selected));
  box.innerHTML = "";
  for (const p of order) {
    const u = U[p], w = u.windows || {}, cli = u.via === "cli", month = w.month && !w.five_hour && !w.seven_day;
    const row = document.createElement("div"); row.className = "ucard urow" + (p === U.selected ? " on" : ""); row.dataset.p = p;
    let html = `<div class="top"><b>${esc(u.name)}</b>${p === U.selected ? '<span class="tag on">Your Usual AI</span>' : ""}${u.ready ? "" : '<span class="tag warn">Not Set Up</span>'}</div>`, note;
    if (!u.ready) html += `<small>${cli ? AI_TOOL[p] + " isn't installed on this PC." : "No API key added yet."} <a href="#" data-go="ai" data-p="${p}">Set It Up</a></small>`;
    else {
      if (cli) {
        html += '<div class="utwo">' + (month ? uFigure("Monthly Limit", w.month, p) : uFigure("5-Hour Limit", w.five_hour, p) + uFigure("Weekly Limit", w.seven_day, p)) + (u.scopes || []).map((x) => uFigure(esc(x.label), x, p)).join("") + "</div>";
        const at = Math.max(0, ...Object.values(w).map((x) => x.at));
        note = !at ? "No figures yet. " + (p === "claude" ? "They come with the bot's next question, or your next Claude Code reply." : "Open Details and press Check Now.")
          : (p === "claude" ? "Your plan’s own limits, from Claude." : month ? "From Codex. A free account has a monthly limit in place of the 5-hour and weekly ones." : "From Codex.") + " Updated " + ago(at) + ".";
      } else {
        html += '<div class="utwo">' + uFigure("Last Hour", u.asks.hour, p) + uFigure("Last 7 Days", u.asks.week, p) + "</div>";
        if (p === "gemini" && day.limit) html += '<div class="utwo">' + uFigure("Today", {pct: Math.min(100, 100 * day.asks / day.limit), resets_at: day.resets_at, about: true}, p) + `<div><small>${day.asks} of your ${day.limit.toLocaleString("en-GB")} requests. Google starts the day again at midnight US Pacific time. Other apps using this key aren’t counted.</small></div></div>`;
        note = p === "ollama" ? "Runs on this PC. Free, with no limit." : "<b>Estimated.</b> " + U_NOTE[p];
      }
      html += `<small>${note}</small>` + uDetails(p, u, cli);
    }
    row.innerHTML = html; row.firstChild.prepend(aiBadge(p, 24)); box.append(row);
  }
}
/** What's folded away under each one: tokens, an API's own rate limit, and the buttons. */
function uDetails(p, u, cli) {
  let html = "";
  const l = !cli && u.limits, t = u.tokens;
  if (l && (l.tokens_left != null || l.requests_left != null)) {
    html += '<div class="ugrid">';
    if (l.tokens_left != null && l.tokens_limit) html += meter("API Tokens per Minute", 100 * (1 - l.tokens_left / l.tokens_limit), l.tokens_reset, fmtN(l.tokens_left) + " of " + fmtN(l.tokens_limit) + " left");
    if (l.requests_left != null && l.requests_limit) html += meter("API Requests per Minute", 100 * (1 - l.requests_left / l.requests_limit), l.requests_reset, l.requests_left + " of " + l.requests_limit + " left");
    html += `</div><small>From the API's last reply, ${ago(l.at)}.</small>`;
  }
  const cell = (label, x) => `<div>${label}<b>${fmtN(x.in + x.out)}</b>${fmtN(x.in)} in · ${fmtN(x.out)} out</div>`;
  html += `<div class="utok" aria-label="Tokens the bot used">${cell("Tokens, Last Hour", t.hour)}${cell("Tokens, Last 5 Hours", t.five_hour)}${cell("Tokens, Last 7 Days", t.week)}</div>`;
  const plans = p === "chatgpt" ? ["Free", "Go", "Plus", "Pro", "Team", "Business", "Enterprise"] : ["Pro", "Max 5x", "Max 20x", "Ultra", "Team", "Enterprise"];
  const plan = cli ? `<label class="uplan">Plan <select data-plan="${p}" aria-label="${esc(u.name)} plan">
    <option value="auto"${u.plan_set === "auto" ? " selected" : ""}>Detect${u.plan_set !== "auto" ? "" : u.plan_doubt ? " (Not Sure)" : u.plan ? " (" + esc(u.plan) + ")" : ""}</option>${plans.map((n) => `<option${u.plan_set === n ? " selected" : ""}>${n}</option>`).join("")}</select></label>` : "";
  html += `<div class="toolbar">${p === U.selected || p === "ollama" ? "" : `<button class="btn small" data-use="${p}">Use ${esc(u.name)}</button>`}${cli ? `<button class="btn small" data-check="${p}">${uChecking === p ? "Checking…" : "Check Now"}</button>` : ""}<button class="btn small" data-clear="${p}">Reset Figures</button>${plan}</div>`;
  // (Claude Code can go on saying the plan there was when it was signed in)
  if (p === "claude" && cli && u.plan_set === "auto" && u.plan_said) html += `<small class="uplansaid">Claude Code says ${esc(u.plan_said)}${u.plan_doubt ? ", but you have a Fable limit, which Pro doesn’t come with. Pick your plan here, or sign in again." : ". If you’ve changed plan, sign in again or pick it here."}</small>`;
  return `<details class="umore" data-p="${p}"${uOpen.has(p) ? " open" : ""}><summary>Details</summary>${html}</details>${uErr[p] ? `<p class="err">${esc(uErr[p])}</p>` : ""}`;
}
$("usageCards").addEventListener("toggle", (e) => { const p = e.target.dataset.p; if (e.target.open) uOpen.add(p); else if (e.target.isConnected) uOpen.delete(p); }, true);
$("uGemDay").onchange = async (e) => { try { await api("/api/config", {usage: {gemini_daily: Math.max(0, Math.round(+e.target.value) || 0)}}); setSaved("ok", "Limit saved"); } catch (x) { setSaved("err", x.message); } loadUsage(); };
$("usageCards").addEventListener("click", async (ev) => {
  const b = ev.target.closest("button, a[data-go]");
  if (!b) return;
  ev.preventDefault();
  if (b.dataset.go) { showSection(b.dataset.go); if (b.dataset.go === "ai") openAi(b.dataset.p); return; }
  if (b.dataset.clear) {
    if (!confirm("Clear the saved usage figures for " + U[b.dataset.clear].name + "? New figures arrive with the next question.")) return;
    await api("/api/usage/clear", {platform: b.dataset.clear}).catch((e) => setSaved("err", e.message));
    loadUsage();
  }
  if (b.dataset.check) {
    uChecking = b.dataset.check; delete uErr[uChecking]; renderUsage();
    try { await api("/api/usage/check", {platform: uChecking}); } catch (e) { uErr[uChecking] = e.message; }
    uChecking = null; return loadUsage();
  }
  if (b.dataset.use) { S.ai.platform = U.selected = b.dataset.use; queueSave({ai: {platform: b.dataset.use}}, 0); renderUsage(); }
});
setInterval(() => { if (section === "usage" || betaTab === "aiusage") renderUsage(); if (betaTab === "home") renderHome(); }, 30000);
$("usageCards").addEventListener("change", async (ev) => {
  const sel = ev.target.closest("select[data-plan]"); if (!sel) return;
  try { await api("/api/config", {usage: {plans: {[sel.dataset.plan]: sel.value}}}); setSaved("ok", "Plan saved"); } catch (e) { setSaved("err", e.message); }
  loadUsage();
});
$("uLive").onchange = async (e) => { await api("/api/config", {usage: {live: e.target.checked}}).catch((x) => setSaved("err", x.message)); loadUsage(); };
$("uEvery").onchange = async (e) => { await api("/api/config", {usage: {every_min: +e.target.value}}).catch((x) => setSaved("err", x.message)); loadUsage(); };

$("disconnect").onclick = async () => {
  if (!confirm("Disconnect and stop the bridge?\n\nThe bot will show it's offline and won't answer until you open DeskBudai again from the desktop shortcut.")) return;
  try { await api("/api/quit", {}); } catch (e) {}
  stopped = true;
  $("disconnect").disabled = true;
  $("down").textContent = "Disconnected: the bridge is stopped. Open DeskBudai from the desktop shortcut to start it again; this window reconnects by itself.";
  $("down").classList.add("show");
};
load().then(async () => {
  loadUsage(); connectEvents();
  if (window.wzStart) wzStart();
}).catch(() => { $("down").classList.add("show"); connectEvents(); });

