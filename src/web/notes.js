// DeskBudai app: the Notes tab. Lists, notes and stickies on the left; the chosen one opens as a coloured card you edit
// directly, with its details (or the chosen task's) underneath. Kept by the bridge (notes.rs). Runs after programs.js.
(() => {
  const el = elText;
  const pad = (n) => String(n).padStart(2, "0"), iso = (d) => d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate()), today = () => iso(new Date());
  const COLOURS = {p: "Violet", y: "Yellow", g: "Green", r: "Pink", b: "Blue", o: "Orange"}, KIND = {list: "List", note: "Note", sticky: "Sticky"};
  const FROM = [["", "Don't remind me"], [0, "When it's due"], [15, "From 15 minutes before"], [120, "From 2 hours before"], [1440, "From the day before"], [10080, "From a week before"]];
  const EVERY = [["", "Once"], [10, "Every 10 minutes"], [30, "Every 30 minutes"], [60, "Every hour"], [1440, "Every day"]];
  const HOW = [["", "Knock on the glass"], ["say", "Knock, and say it out loud"], ["quiet", "Message only"]];
  let items = [], cur = 0, sel = 0, fresh = true, stale = false, loaded = false, ahead = 0;
  const at = (id) => items.find((i) => i.id === id), item = () => at(cur), isList = (i) => i.kind === "list", now = () => Math.floor(Date.now() / 1000 + ahead); // by the PC's clock
  const doneIn = (i) => i.tasks.filter((t) => t.done).length, name = (i) => i.name || "Untitled";
  const late = (w) => !!w.due && (w.at ? new Date(w.due + "T" + w.at) < new Date() : w.due < today());
  const secs = (t) => t.ends != null ? Math.max(0, t.ends - now()) : t.left, clock = (s) => (s >= 3600 ? Math.floor(s / 3600) + ":" + pad(Math.floor(s / 60) % 60) : Math.floor(s / 60)) + ":" + pad(s % 60);
  function when(w) {
    const n = Math.round((new Date(w.due + "T00:00") - new Date(today() + "T00:00")) / 864e5), t = w.at ? " " + w.at.slice(0, 5) : "";
    const d = new Date(w.due + "T00:00").toLocaleDateString("en-GB", {weekday: "short", day: "numeric", month: "short"});
    return (late(w) ? "Overdue: " + (n === 0 ? "today" : n === -1 ? "yesterday" : d) : n === 0 ? "Due today" : n === 1 ? "Due tomorrow" : "Due " + d) + t;
  }

  // ---- saving: one change at a time, in order. What's being typed goes a moment after the last key, and is kept in `drafts`
  // until the bridge has it: it's tried again if that fails, and outlives the page starting again
  const drafts = new Map(), KEEP = "notesDrafts", key = (id, task) => id + "/" + (task || 0);
  let queue = Promise.resolve(), wait = 0, unsaved = false;
  try { for (const d of JSON.parse(sessionStorage.getItem(KEEP) || "[]")) drafts.set(key(d.id, d.task), d); } catch (e) {}
  const keep = () => { try { if (drafts.size) sessionStorage.setItem(KEEP, JSON.stringify([...drafts.values()])); else sessionStorage.removeItem(KEEP); } catch (e) {} };
  const of = (d) => { const i = at(d.id); return i && d.task ? i.tasks.find((t) => t.id === d.task) : i; };
  const body = (d, set) => d.task ? {op: "edit", id: d.id, task: d.task, ...set} : {op: "set", id: d.id, ...set};
  function take(r) {
    const off = r.now - Date.now() / 1000; ahead = Math.abs(off) > 3 ? off : 0;
    const was = item(); items = r.items; loaded = true;
    for (const d of drafts.values()) { const o = of(d); if (o) Object.assign(o, d.set); }
    if (!item()) { cur = items.length ? items[0].id : 0; sel = 0; fresh = true; if (was) draw(); }
  }
  function send(b) {
    return queue = queue.then(async () => {
      try { const r = await api("/api/notes", b); take(r); if (b.op !== "set") note(""); return r; } catch (e) { note(String(e.message || e)); return null; }
    });
  }
  function save(k) {
    return queue = queue.then(async () => {
      const d = drafts.get(k); if (!d) return; const sent = {...d.set}, old = JSON.stringify(items);
      if (sent.body != null && !d.base.includes(sent.body)) d.base.push(sent.body);
      try {
        const r = await api("/api/notes", body(d, sent.body != null ? {...sent, base: d.base} : sent));
        for (const n in sent) if (d.set[n] === sent[n]) delete d.set[n]; // unless there's been more typing meanwhile
        if (sent.body != null) d.base = [sent.body]; if (!Object.keys(d.set).length) drafts.delete(k);
        keep(); take(r); if (JSON.stringify(items) !== old) draw(); if (unsaved && !drafts.size) { unsaved = false; note(""); }
      } catch (e) {
        // it may have been deleted in another window: what was typed becomes a note of its own
        let r = null; try { r = await api("/api/notes"); } catch (x) {}
        if (r && !(items = r.items, of(d))) return rescue(k, d, r);
        unsaved = true; note("Not saved yet: " + (e.message || e) + ". It's tried again every few seconds."); clearTimeout(wait); wait = setTimeout(flush, 3000);
      }
    });
  }
  async function rescue(k, d, r) {
    const text = d.set.body || d.set.note || "";
    try {
      if (text.trim()) { const n = await api("/api/notes", {op: "add", kind: "note"}); r = await api("/api/notes", {op: "set", id: n.id, name: d.set.name || "Rescued text", body: text}); }
      drafts.delete(k); keep(); take(r); draw(); note("That was deleted somewhere else." + (text.trim() ? " What you typed is in a new note." : ""));
    } catch (e) { clearTimeout(wait); wait = setTimeout(flush, 3000); }
  }
  function flush() { clearTimeout(wait); for (const k of drafts.keys()) save(k); return queue; }
  /** Something typed: `id` and `task` are what the box belongs to, whatever has been chosen since. */
  function type(set, id, task) {
    const k = key(id, task), d = drafts.get(k) || {id, task: task || 0, set: {}, base: []}, o = of(d);
    if (set.body != null && !d.base.length) d.base.push(o ? o.body : "");
    Object.assign(d.set, set); if (o) Object.assign(o, set); drafts.set(k, d); keep(); clearTimeout(wait); wait = setTimeout(flush, 500);
  }
  async function act(b) {
    await flush(); if ([...drafts.values()].some((d) => d.id === b.id)) return null; // it isn't saved yet, and says so
    const r = await send(b); if (r) draw(); return r;
  }
  addEventListener("pagehide", () => { for (const d of drafts.values()) fetch("/api/notes", {method: "POST", keepalive: true, headers: {"Content-Type": "application/json", "X-Deskbot": "1"}, body: JSON.stringify(body(d, d.set))}); });
  // deleting brings something else under the mouse: a second click straight after isn't meant for that
  let gone = 0;
  async function once(f) { if (Date.now() - gone < 800) return; gone = Date.now() + 1e5; try { await f(); } finally { gone = Date.now(); } }
  function note(text, undo) {
    const m = $("nMsg"); m.textContent = text; m.hidden = !text; if (!undo) return;
    const b = el("button", "btn small", "Undo"); b.onclick = async () => { const was = onBot(), r = await act({op: "undo"}); if (r) { choose(r.id); page(was); } }; m.append(b);
  }

  // ---- the page on the bot: there while a list or note is chosen for it
  const paged = () => layout.order.includes("notes"), onBot = () => items.some((i) => i.bot);
  function showPage(on) {
    layout.order = layout.order.filter((x) => x !== "notes"); if (on) layout.order.unshift("notes");
    queueSave({layout}, 0); renderPages(); renderStart();
  }
  /** Only when that has changed: a page that was hidden in Pages and Buttons stays hidden. */
  function page(was) { const want = onBot(); if (want !== was && want !== paged()) showPage(want); }
  window.notesRows = () => {
    const i = items.find((x) => x.bot); if (!i) return ["Notes", [["", "Nothing here yet", ""]]];
    if (!isList(i)) return [name(i), i.body.split("\n").filter((x) => x.trim()).slice(0, 5).map((x) => ["", x, ""])];
    const l = i.tasks.filter((t) => !t.done), n = l.length > 5 ? 4 : 5; if (!l.length) return [name(i), i.tasks.length ? [["Finished", "All done", i.tasks.length + " of " + i.tasks.length, null, C.green]] : []];
    const rows = l.slice(0, n).map((t) => [t.due ? when(t) : "To do", t.text, secs(t) != null ? Math.ceil(secs(t) / 60) + " min" : "", null, late(t) ? C.red : null]);
    if (l.length > n) rows.push(["", "and " + (l.length - n) + " more", ""]); return [name(i), rows];
  };

  // ---- drawing
  function choose(id, task) { flush(); cur = id; sel = task || 0; fresh = true; draw(); }
  // leaving a field saves it, often by pressing a button: nothing is redrawn under the mouse until that click is over
  let held = false, later = null;
  addEventListener("pointerdown", () => { held = true; }, true);
  for (const e of ["pointerup", "pointercancel"]) addEventListener(e, () => { held = false; setTimeout(() => { if (later && !held) { const f = later; later = null; f(); } }, 0); }, true);
  // the same while letters are being put together (accents, Japanese)
  let joining = false;
  addEventListener("compositionstart", () => { joining = true; }, true); addEventListener("compositionend", () => { joining = false; if (stale) setTimeout(draw, 0); }, true);
  let drawn = "", only = "";   // the one kind a sub-tab is showing, or all of them
  function draw() {
    if (betaTab !== "notes" || !loaded) return;
    if (only && !(item() && item().kind === only)) { cur = (items.find((i) => i.kind === only) || {id: 0}).id; sel = 0; }
    if (held) { later = draw; return; }
    if (joining) { stale = true; return; }
    if (sel && !(item() && item().tasks.some((t) => t.id === sel))) sel = 0;
    const a = document.activeElement, box = a && a.closest("#s-notes") ? a : null, k = box && box.dataset.k, i = item();
    const what = [cur, sel, i && i.kind].join(), same = what === drawn, text = box && (box.tagName === "TEXTAREA" || box.type === "text"); drawn = what; stale = false;
    list();
    // whoever is typing in a note keeps the box, with its own undo: only what's in it changes
    if (same && k === "body") { if (box.value !== i.body) put(box, i.body); $("nCard").querySelector(".ti").value = i.name; $("nCard").style.setProperty("--c", "var(--" + i.colour + ")"); under(); return; }
    const was = text && {v: box.value, a: box.selectionStart, b: box.selectionEnd, top: box.scrollTop};
    card();
    // a date may be only half typed, and a list may be open: those details wait until they're left
    if (same && box && box.closest("#nUnder") && (box.tagName === "SELECT" || ["date", "time", "number"].includes(box.type))) { stale = true; return; }
    under(); if (!k) return;
    const find = (n) => $("s-notes").querySelector('[data-k="' + n + '"]'), e = find(k);
    if (same && e) { e.focus({preventScroll: true}); if (was) { if (was.v.trim() === e.value.trim()) e.value = was.v; e.setSelectionRange(was.a, was.b); e.scrollTop = was.top; } }
    // something else is open now: the keyboard never lands in its text, or on its Delete
    else if (!same) { const f = /^[ltc]\d+$/.test(k) && e || find("l" + cur); if (f) f.focus({preventScroll: true}); }
  }
  function put(box, v) { const a = box.selectionStart, b = box.selectionEnd, top = box.scrollTop; box.value = v; box.setSelectionRange(a, b); box.scrollTop = top; }
  function list() {
    const b = $("nList"); b.textContent = "";
    for (const [kind, title] of [["sticky", "Stickies"], ["note", "Notes"], ["list", "Lists"]]) {
      const some = only && only !== kind ? [] : items.filter((i) => i.kind === kind); if (!some.length) continue;
      const h = el("h3", "", title), g = el("div", "ng"); h.id = "nh-" + kind; g.setAttribute("role", "group"); g.setAttribute("aria-labelledby", h.id); b.append(h, g);
      for (const i of some) g.append(row(i));
    }
  }
  /** Its second line: the deadline, how far a list is, or when it was last changed. */
  function under2(i) {
    if (isList(i)) return i.tasks.length ? doneIn(i) + " of " + i.tasks.length + " done" : "Nothing on it yet";
    if (i.due) return when(i);
    if (!i.edited) return KIND[i.kind];
    const d = new Date(i.edited * 1000), n = Math.round((new Date(today() + "T00:00") - new Date(iso(d) + "T00:00")) / 864e5);
    return "Edited " + (n <= 0 ? "today" : n === 1 ? "yesterday" : d.toLocaleDateString("en-GB", {day: "numeric", month: "short", ...(d.getFullYear() !== new Date().getFullYear() && {year: "numeric"})}));
  }
  function row(i) {
      const e = el("button", "ls"), due = [i, ...i.tasks].some((t) => !t.done && t.due && t.due <= today()) && !(isList(i) && i.tasks.length && doneIn(i) === i.tasks.length);
      e.dataset.k = "l" + i.id; e.style.setProperty("--c", "var(--" + i.colour + ")"); e.setAttribute("aria-current", String(i.id === cur));
      e.append(el("u")); const w = el("span"); w.append(el("b", "", name(i)), el("s", due ? "due" : "", under2(i) + (due && isList(i) ? ", something's due" : "") + (window.botRooms && botRooms(i.bots) ? " · " + botRooms(i.bots) : ""))); e.append(w); e.onclick = () => choose(i.id); return e;
  }
  const adding = new Map();
  function card() {
    const s = $("nCard"), i = item(); s.textContent = ""; s.hidden = !i; $("nNone").hidden = !!i; if (!i) return;
    s.className = "sticky" + (fresh ? " in" : ""); fresh = false; s.style.setProperty("--c", "var(--" + i.colour + ")");
    const h = el("div", "sh"), ti = el("input", "ti"); ti.type = "text"; ti.value = i.name; ti.maxLength = 60; ti.placeholder = "Give it a name"; ti.dataset.k = "name"; ti.setAttribute("aria-label", "Name"); ti.oninput = () => { type({name: ti.value}, i.id); list(); }; h.append(ti); s.append(h);
    if (!isList(i)) { const a = el("textarea"); a.value = i.body; a.maxLength = 20000; a.placeholder = "Write anything"; a.dataset.k = "body"; a.setAttribute("aria-label", "Text"); a.oninput = () => type({body: a.value}, i.id); s.append(a); return; }
    const done = doneIn(i); h.append(el("small", "", done + " of " + i.tasks.length));
    for (const t of i.tasks) {
      const r = el("div", "tk" + (t.done ? " d" : "") + (t.id === sel ? " sel" : "")), c = el("button", "ck", "✓"), x = el("div", "tx"), m = el("div");
      c.dataset.k = "c" + t.id; c.setAttribute("aria-label", "Done: " + t.text); c.setAttribute("aria-pressed", String(t.done));
      x.dataset.k = "t" + t.id; x.tabIndex = 0; x.setAttribute("role", "button"); x.setAttribute("aria-expanded", String(t.id === sel)); x.append(el("b", "", t.text));
      if (t.due) m.append(el("em", !t.done && t.due <= today() ? "due" : "", when(t)));
      if (t.due && t.from != null && !t.done) m.append(el("em", "", t.every ? "Reminds " + (EVERY.find((e) => e[0] === t.every) || ["", "every " + t.every + " minutes"])[1].toLowerCase() : "Reminder on"));
      if (secs(t) != null) { const q = el("em", "run", (t.ends != null ? "Timer " : "Paused ") + clock(secs(t))); q.dataset.timer = t.id; m.append(q); }
      if (t.note) m.append(el("em", "", "Has a note")); if (m.children.length) x.append(m);
      c.onclick = (e) => { e.stopPropagation(); act({op: "tick", id: i.id, task: t.id, done: !t.done}); };
      r.onclick = () => { flush(); sel = sel === t.id ? 0 : t.id; draw(); }; x.onkeydown = (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); r.onclick(); } };
      r.append(c, x); s.append(r);
    }
    const a = el("div", "addt"), n = el("input"); n.type = "text"; n.maxLength = 200; n.id = "nAdd"; n.dataset.k = "add"; n.placeholder = "Add a task, and press Enter"; n.setAttribute("aria-label", "Add a task");
    // what's in it is kept through everything that's drawn again, and in each list
    n.value = adding.get(i.id) || ""; n.oninput = () => adding.set(i.id, n.value);
    n.onkeydown = async (e) => {
      const text = n.value.trim(); if (e.key !== "Enter" || !text || e.isComposing) return; n.value = ""; adding.delete(i.id);
      if (await act({op: "task", id: i.id, text})) return;
      const why = $("nMsg").textContent; if (!adding.get(i.id)) { adding.set(i.id, text); draw(); } else note("“" + text + "” wasn't added: " + why);
    };
    a.append(el("i", "", "+"), n); s.append(a);
    const p = el("div", "pg"), b = el("b"); b.style.width = (i.tasks.length ? done / i.tasks.length * 100 : 0) + "%"; p.append(b); s.append(p);
  }

  const field = (label, ...n) => { const f = el("label", "field"); f.append(el("span", "l", label), ...n); return f; };
  const input = (kind, k, v, f) => { const i = el("input"); i.type = kind; i.dataset.k = k; i.value = v == null ? "" : v; i.onchange = () => f(i.value); return i; };
  const pick = (k, opts, v, f) => { const s = el("select"); s.dataset.k = k; for (const [o, n] of opts) s.append(new Option(n, o)); s.value = v == null ? "" : String(v); s.onchange = () => f(s.value); return s; };
  // the browser says "" for a date that's only half typed, too
  const half = (e) => e.validity.badInput;
  const btn = (text, k, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.dataset.k = k; b.onclick = f; return b; };
  /** Deadline, reminders and how it's told, for a task or for the whole of it. */
  function reminding(o) {
    const p = el("div", "pair"), num = (v) => v === "" ? null : +v;
    const id = cur, task = sel, save = async (set) => { able(); await act(body({id, task}, set)); able(); };
    const d = input("date", "due", o.due, (v) => { if (half(d) || v && (v < "2000" || v > "2200")) return; save(v ? {due: v} : {due: "", at: ""}); if (!v) t.value = ""; });
    const t = input("time", "at", o.at && o.at.slice(0, 5), (v) => { if (half(t) || half(d)) return; if (v && !d.value) d.value = today(); save({at: v, due: d.value}); });
    for (const x of [d, t]) x.onblur = () => { if (half(x)) { stale = true; } };
    d.setAttribute("aria-label", "Deadline"); t.setAttribute("aria-label", "Time (optional)"); p.append(d, t);
    const from = pick("from", FROM, o.from, (v) => save({from: num(v)})), every = pick("every", EVERY, o.every, (v) => save({every: num(v)})), how = pick("how", HOW, o.how, (v) => save({how: v}));
    const able = () => { from.disabled = !d.value; every.disabled = !d.value || from.value === ""; }; able();
    return [field("Deadline", p), field("Remind me", from), field("Then again", every), field("How it tells you", how)];
  }
  const sw = (label, hint, k, on, f) => { const l = el("div", "line"), w = el("div", "what"), s = el("label", "switch"), i = el("input"); w.append(el("b", "", label), el("small", "", hint)); i.type = "checkbox"; i.checked = on; i.dataset.k = k; i.setAttribute("aria-label", label); i.onchange = () => f(i.checked); s.append(i, el("span")); l.append(w, s); return l; };
  /** How the ones on the desktop look: one choice for all of them. */
  function looks() {
    const l = el("div", "line"), w = el("div", "what"), g = el("div", "seg"), dark = !!(S.desktop || {}).dark_stickies; w.append(el("b", "", "How They Look on the Desktop"), el("small", "", "The same for all of them. Dark matches the companion, with the names in colour."));
    g.setAttribute("role", "group"); g.setAttribute("aria-label", "How they look on the desktop");
    for (const [t, v] of [["Coloured", false], ["Dark", true]]) { const b = el("button", "", t); b.dataset.k = "look" + t; b.setAttribute("aria-pressed", String(v === dark)); b.onclick = () => { S.desktop = {...S.desktop, dark_stickies: v}; queueSave({desktop: {dark_stickies: v}}, 0); draw(); }; g.append(b); }
    l.append(w, g); return l;
  }
  function under() {
    const u = $("nUnder"), i = item(); u.textContent = ""; u.hidden = !i; if (!i) return;
    const t = sel && i.tasks.find((x) => x.id === sel), g = el("div", "gr"), f = el("div", "foot");
    if (t) {
      const h = el("h3", "", "This Task"), op = (b) => act({id: i.id, task: t.id, ...b}); h.append(btn("Back to the List", "back", () => { flush(); sel = 0; draw(); })); u.append(h);
      const n = input("text", "text", t.text, () => {}); n.maxLength = 200; n.oninput = () => { if (n.value.trim()) { type({text: n.value}, i.id, t.id); card(); } }; n.onblur = () => { if (!n.value.trim()) n.value = t.text; }; const nf = field("Task", n); nf.classList.add("wide"); g.append(nf, ...reminding(t));
      const p = el("div", "pair"), run = secs(t) != null, timer = (what, more) => op({op: "timer", do: what, ...more});
      if (!run) { const m = input("number", "mins", t.mins || 25, () => {}); m.min = 1; m.max = 600; m.setAttribute("aria-label", "Minutes"); p.append(m, btn("Start", "run", () => timer("start", {mins: Math.max(1, Math.min(600, Math.round(+m.value) || 25))}), "primary")); }
      else p.append(btn(t.ends != null ? "Pause" : "Carry On", "run", () => timer(t.ends != null ? "pause" : "resume")), btn("Stop", "stop", () => timer("stop")));
      const lists = items.filter(isList).map((x) => [x.id, name(x)]), to = pick("to", lists, cur, async (v) => { if (await op({op: "send", to: +v})) note("Moved to " + name(at(+v)) + "."); });
      const a = el("textarea"); a.rows = 2; a.maxLength = 2000; a.value = t.note; a.dataset.k = "note"; a.placeholder = "Anything to remember about it"; a.oninput = () => type({note: a.value}, i.id, t.id); const af = field("Note", a); af.classList.add("wide");
      const tf = el("div", "field"); tf.append(el("span", "l", run ? "Timer" : "Timer (minutes)"), p); if (t.done) tf.hidden = true;
      g.append(tf, field("Move to", to), af); u.append(g); const n1 = i.tasks.indexOf(t), up = btn("Move Up", "up", () => op({op: "move", up: true})), down = btn("Move Down", "down", () => op({op: "move", up: false})); up.disabled = n1 === 0; down.disabled = n1 === i.tasks.length - 1;
      f.append(up, down, btn("Remove This Task", "remove", () => once(async () => { if (await op({op: "remove"})) note("Removed “" + t.text + "”.", true); }), "danger")); u.append(f); return;
    }
    u.append(el("h3", "", "This " + KIND[i.kind]));
    const c = el("div", "nsw"); for (const k in COLOURS) { const b = el("button", "sw"); b.dataset.k = "col" + k; b.style.setProperty("--c", "var(--" + k + ")"); b.setAttribute("aria-label", COLOURS[k]); b.title = COLOURS[k]; b.setAttribute("aria-pressed", String(i.colour === k)); b.onclick = () => act({op: "set", id: i.id, colour: k}); c.append(b); }
    const cf = el("div", "field"); cf.append(el("span", "l", "Colour"), c); g.append(cf, ...reminding(i)); u.append(g);
    const o = el("div", "opts"); o.append(sw("Show It on the Bot", isList(i) ? "A page of its own, one swipe from the face, with what's still to do. One list or note at a time." : "A page of its own, one swipe from the face. One list or note at a time.", "bot", i.bot && paged(), async (v) => { if (await act({op: "set", id: i.id, bot: v})) { if (paged() !== v) showPage(v); draw(); } }));
    if (window.manyBots && manyBots()) { const l = el("div", "line"), w = el("div", "what"); w.append(el("b", "", "Which Bots"), el("small", "", "For its page, reminders and timers. Choose one, several, or every bot.")); l.append(w, chooseBots("Which bots", i.bots || [], (bots) => act({op: "set", id: i.id, bots}))); o.append(l); }
    const de = S.desktop || {}, off = !de.supported ? " It needs the Windows Companion, which works on Windows only." : !de.on ? " The Windows Companion is off: switch it on in its tab, and this shows up with it." : !de.connected ? " The Windows Companion is starting: it shows up with it." : "";
    o.append(sw("Show It on the Desktop", (isList(i) ? "A window of its own that you can drag anywhere, and tick things off on." : "A window of its own that you can drag anywhere.") + " As many as you like." + off, "desk", !!i.desk, (v) => act({op: "set", id: i.id, desk: v})), looks()); u.append(o);
    if (isList(i)) u.append(el("p", "hint", "Click a task above for its own deadline, reminders, timer and note."));
    f.append(btn(isList(i) ? "Turn into a Note" : "Turn into a List", "turn", () => once(async () => { const was = KIND[i.kind].toLowerCase(), more = i.tasks.some((t) => t.due || t.note); if (only) everything(); if (await act({op: "turn", id: i.id})) note("It was a " + was + "." + (more ? " Its tasks' deadlines and notes have gone." : ""), true); })),
      btn("Make a Copy", "copy", async () => { const r = await act({op: "copy", id: i.id}); if (r) choose(r.id); }),
      btn("Delete", "delete", () => once(async () => { const was = onBot(), r = await act({op: "delete", id: i.id}); if (r) { choose(r.id); note("Deleted “" + name(i) + "”.", true); page(was); } }), "danger")); u.append(f);
  }

  for (const [id, kind] of [["nL", "list"], ["nN", "note"], ["nS", "sticky"]]) $(id).onclick = async () => { if (only && only !== kind) everything(); const r = await act({op: "add", kind}); if (r) { choose(r.id); $("nCard").querySelector(".ti").focus(); } };
  // changed somewhere else: show it. draw() leaves alone whatever is being typed
  window.loadNotes = () => queue = queue.then(async () => {
    try {
      const old = JSON.stringify(items), first = !loaded; take(await api("/api/notes")); if (!first && JSON.stringify(items) === old) return;
      draw(); if (S && betaTab !== "notes") drawPreview(); if (first && drafts.size) wait = setTimeout(flush, 0);
    } catch (e) { note(String(e.message || e)); }
  });
  $("s-notes").addEventListener("focusout", () => setTimeout(() => { if (stale) draw(); }, 200));
  window.openNote = async (id, task) => { showSection("notes"); everything(); await loadNotes(); cur = id; sel = task || 0; fresh = true; if (!item()) { cur = items.length ? items[0].id : 0; sel = 0; } draw(); };
  window.notesAll = () => items; window.notesName = name; window.drawNotes = draw; window.saveNotes = flush;
  // each kind has a page of its own; the Notes tab itself shows everything
  const PAGE = {"": ["Notes and Lists", "Choose one to open it, and change anything about it underneath."], list: ["Lists", "Things to tick off."], note: ["Notes", "Longer writing to keep."], sticky: ["Stickies", "Quick thoughts, on your desktop."]}, NONE = $("nNone").querySelector("p").textContent;
  function show(k) {
    only = k; const [h, lead] = PAGE[k], s = $("s-notes"), kind = k && KIND[k]; s.querySelector("h1").textContent = h; s.querySelector(".lead").textContent = lead;
    for (const [id, x] of [["nL", "list"], ["nN", "note"], ["nS", "sticky"]]) $(id).hidden = !!k && x !== k;
    $("nNone").querySelector("p").textContent = k ? "Press + New " + kind + " to start one." : NONE;
  }
  const everything = () => { show(""); window.subTab("notes", -1); };
  window.notesKind = (k) => { if (only !== k) { show(k); draw(); } };
  // the companion was switched on or off, or the look was changed somewhere else
  let desk = ""; window.notesDesk = () => { const d = S.desktop || {}, k = [d.on, d.connected, d.dark_stickies].join(); if (k === desk) return; desk = k; if (typing()) stale = true; else draw(); };
  setInterval(() => { if (betaTab !== "notes" || document.hidden || !item()) return; for (const e of $("nCard").querySelectorAll("[data-timer]")) { const t = item().tasks.find((x) => x.id === +e.dataset.timer); if (t && t.ends != null) e.textContent = "Timer " + clock(secs(t)); } }, 1000);
  setInterval(() => { if (!document.hidden) draw(); }, 60000);
})();
