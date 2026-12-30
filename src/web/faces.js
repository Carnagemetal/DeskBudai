// DeskBudai app: Your Faces: pixel faces drawn here or made from pictures, and which bots and Companions have them. The list and
// its editor are under Eye Style in a bot's Look (Bots, My Bots) and in the Companion's Appearance: one of each, moved to whichever is
// showing. The saving and sending are the bridge's (src/faces.rs). Runs after companions.js, before overview.js and subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, on, cls) => { const b = el("button", "btn" + (cls ? " " + cls : ""), text); b.type = "button"; b.onclick = on; b.dataset.k = text; return b; };
  const line = (label, hint, ...at) => el("div", "line", el("div", "what", el("b", "", label), el("small", "", hint)), ...at);
  const MOODS = [["idle", "Idle"], ["blink", "Blink"], ["listening", "Listening"], ["thinking", "Thinking"], ["talking", "Talking"], ["happy", "Happy"], ["sleeping", "Sleeping"]];
  const COLOURS = ["#000000", "#7cf0c0", "#ffffff", "#56d4ff", "#ffb938", "#ff7a5c", "#ff8fc0", "#b9a3ff"], SIZES = [16, 32, 48], FRAMES = 8, MS = 300;
  const blank = (n) => "0".repeat(n * n), copy = (v) => JSON.parse(JSON.stringify(v)), rgb = (c) => [1, 3, 5].map((i) => parseInt(c.substr(i, 2), 16));
  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  let F = {faces: [], screens: [], most: 24}, sel = "", dropOpen = false, E = null, playing = null;

  // ---- Drawing one
  const moodOf = (f, k) => { const m = f.moods[k]; return m && m.frames.length ? m : f.moods.idle; };
  /** A picture of it, `side` across, with its corner at x, y. The background is black already. */
  function paint(x, f, frame, left, top, side) {
    const p = side / f.size;
    for (let i = 0; i < frame.length; i++) { const c = parseInt(frame[i], 16); if (!c) continue;
      const a = Math.round(i % f.size * p), b = Math.round((i / f.size | 0) * p); x.fillStyle = f.colours[c]; x.fillRect(left + a, top + b, Math.round((i % f.size + 1) * p) - a, Math.round(((i / f.size | 0) + 1) * p) - b); }
  }
  // the same size and place as on the bot (pixface.rs)
  const onScreen = (x, f, frame) => { const s = f.size === 48 ? 384 : 416; paint(x, f, frame, 240 - s / 2, 272 - s / 2, s); };
  function thumb(f, frame, label, dim) { const c = el("canvas"); c.width = c.height = 192; const x = c.getContext("2d"); x.fillStyle = "#000"; x.fillRect(0, 0, 192, 192); x.globalAlpha = dim ? .4 : 1; if (frame) paint(x, f, frame, 0, 0, 192); if (label) { c.setAttribute("role", "img"); c.setAttribute("aria-label", label); } else c.setAttribute("aria-hidden", "true"); return c; }

  // ---- Who has which
  const screen = (id) => F.screens.find((s) => s.id === id), byId = (id) => F.faces.find((f) => f.id === id), on = (id) => F.screens.filter((s) => s.face === id);
  const pcOne = () => (window.companionId && companionId()) || (F.screens.find((s) => s.pc && s.main) || {}).id;
  /** The bot or Companion whose look is showing. */
  const here = () => betaTab === "companion" ? pcOne() : ((betaTab === "bots" && window.botLook && botLook()) || {}).id;
  // (a Companion that has the same face as the bot goes with the first bot)
  const withIt = (id) => F.screens.filter((s) => s.id === id || id === "main" && s.pc && s.follows).map((s) => s.id);
  /** Draws a bot or Companion's own face. False if it has the built-in eyes. */
  window.ownFace = (x, id) => {
    const it = id === "pc" ? pcOne() : id;
    if (E && it === here() && edit.offsetParent) { onScreen(x, E.f, now()); return true; }
    if (playing && it === playing.dev) { const f = byId(playing.id), m = f && moodOf(f, MOODS[playing.n][0]); if (f) { onScreen(x, f, m.frames[Math.floor((Date.now() - playing.at) / m.ms) % m.frames.length]); return true; } }
    const s = screen(it), f = s && byId(s.face); if (!f) return false;
    onScreen(x, f, f.moods.idle.frames[0]); return true;
  };
  window.ownFaceName = (id) => { const f = byId((screen(id) || {}).face); return f && f.name; };
  /** A little one for the lists, or null for the built-in eyes. */
  window.ownThumb = (id) => { const f = byId((screen(id) || {}).face); return f ? thumb(f, f.moods.idle.frames[0]) : null; };
  window.facesKey = () => drawn;
  window.faceEditing = () => !!E;
  window.facesOff = (id) => { sel = ""; return act({op: "use", id: "", on: withIt(id)}); };
  window.facesCopy = (id, to) => { const f = (screen(id) || {}).face || "", all = to.flatMap(withIt); return act({op: "use", id: f, on: f ? [...new Set([...on(f).map((s) => s.id), ...all])] : all}); };
  const said = (e) => setSaved("err", e.message);
  const act = async (v) => { try { const r = await api("/api/faces", v); await loadFaces(); return r; } catch (e) { said(e); return null; } };
  let seen = "", drawn = "";
  window.loadFaces = async () => { try { F = await api("/api/faces"); } catch (e) { return; } if (!byId(sel)) sel = (screen(here()) || {}).face || ""; refresh(); };
  function refresh() { draw(); if (!S) return; if (S.desktop) renderDesk(); drawPreview();
    // (the lists and little screens, only when who has what has changed)
    const k = JSON.stringify([F.faces, F.screens.map((s) => s.face)]); if (k === drawn) return; const first = !drawn && !F.faces.length; drawn = k; if (first) return; if (window.drawBots) drawBots(true); if (window.companionsDraw) companionsDraw(true); if (window.drawOverview) { drawOverview(true); drawSound(); } }
  // who's there, asked again when that changes
  { const was = load; load = async (...a) => { const r = await was(...a), k = JSON.stringify([S.connected, S.desktop && S.desktop.connected, S.desktop && (S.desktop.state || {}).own_look, S.bots && (S.bots.list || []).map((b) => [b.id, b.room, b.name, b.connected])]); if (k !== seen) { seen = k; loadFaces(); } return r; }; }

  // the Companion's built-in ones: choosing one takes a face of your own off
  { const was = lookPicker; lookPicker = (st, sw, look, up, set) => {
    const own = st.id === "deskStyles" && ownFaceName(pcOne());
    was(st, sw, look, up, (c) => { set(c); if ("theme" in c && own) facesOff(pcOne()); });
    if (st.id !== "deskStyles") return;
    let note = sw.parentNode.querySelector(".fc-note"); if (!note) { note = el("p", "hint fc-note", "A face of your own keeps its own colours: these are for the built-in eyes."); sw.after(note); } note.hidden = !own;
    if (own) st.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", "false"));
  }; }

  // ---- The list
  const mine = el("div"), edit = el("div"); mine.id = "yourFaces"; edit.id = "faceEdit";
  const names = (l) => { const n = l.map((s) => s.pc && s.name === "Windows Companion" ? "the Companion" : s.room || s.name); return n.length === F.screens.length && n.length > 2 ? "All of Them" : n.length < 2 ? (n[0] || "Not On Anything").replace(/^the /, "The ") : n.slice(0, -1).join(", ") + " and " + n.at(-1); };
  let last = "";
  /** For a bot's Look: the list, or the editor while a face is being drawn. */
  window.facesFor = () => { pick(); return [E ? edit : mine]; };
  function pick() { const d = here(); if (!d || d === last) return; last = d; sel = (screen(d) || {}).face || ""; draw(); }
  /** The same in the Companion's Appearance. */
  function place() {
    if (betaTab !== "companion") return; pick(); const at = $("wcLook").querySelector(".integ-body");
    if (mine.parentNode !== $("deskOwn")) $("deskOwn").append(mine); if (E && edit.parentNode !== at) at.append(edit); at.classList.toggle("fc-editing", !!E);
  }
  { const was = drawPreview; drawPreview = () => { place(); was(); }; }
  // back to the same face as the bot: whichever that is
  $("deskSame").addEventListener("change", (e) => { if (!e.target.checked) return; const id = pcOne(), f = (screen("main") || {}).face || ""; if (id) act({op: "use", id: f, on: f ? [...on(f).map((s) => s.id), id] : [id]}); });
  function draw() {
    if (E) return;
    const had = mine.contains(document.activeElement) ? document.activeElement.dataset.k : "", f = byId(sel);
    const tiles = el("div", "styles");
    for (const g of F.faces) { const b = el("button", "style", thumb(g, g.moods.idle.frames[0]), g.name); b.type = "button"; b.dataset.k = g.id; b.setAttribute("aria-pressed", String(g.id === sel)); b.onclick = () => choose(g.id); tiles.append(b); }
    const add = el("button", "style fc-add", el("span", "", "+"), "Add a Face"); add.type = "button"; add.dataset.k = "add"; add.disabled = F.faces.length >= F.most; add.onclick = () => open(fresh()); tiles.append(add);
    const bar = el("div", "toolbar"), file = el("input"); file.type = "file"; file.accept = ".json,application/json"; file.hidden = true; file.id = "faceFile"; file.onchange = () => file.files[0] && bringIn(file.files[0]);
    if (f) bar.append(btn("Edit", () => open(copy(f)), "small"), btn("Play All Moods", () => play(f), "small"), btn("Export", () => sendOut(f), "small"));
    bar.append(btn("Import", () => file.click(), "small")); if (f) bar.append(btn("Delete", () => { if (confirm("Delete the face " + f.name + "?" + (on(f.id).length ? " What has it goes back to the built-in eyes." : ""))) act({op: "delete", id: f.id}); }, "small danger"));
    mine.replaceChildren(el("p", "fc-h", "Your Faces"), tiles, bar, file);
    if (f) mine.append(line("Use It On", "Each bot and Companion can have its own.", drop(f)));
    if (had) { const b = [...mine.querySelectorAll("[data-k]")].find((b) => b.dataset.k === had); if (b) b.focus(); }
  }
  function drop(f) {
    const d = el("div", "mdrop"), l = on(f.id), h = el("button", "mhead", names(l)), list = el("div", "mlist"); h.type = "button"; h.dataset.k = "useOn"; h.setAttribute("aria-label", "Use It On: " + names(l)); h.setAttribute("aria-expanded", String(dropOpen)); h.onclick = () => { dropOpen = !dropOpen; draw(); };
    list.hidden = !dropOpen; list.setAttribute("role", "group"); list.setAttribute("aria-label", "Use It On");
    for (const s of F.screens) {
      const i = el("input"), o = el("label", "mo", i, el("span", "", s.room || s.name)), other = s.face !== f.id && byId(s.face); i.type = "checkbox"; i.checked = s.face === f.id; i.dataset.k = "on" + s.id;
      const note = s.old ? "Update it first" : !s.here ? "Shows when it connects" : other ? "Has " + other.name : ""; if (note) o.append(el("small", "", note));
      i.onchange = () => act({op: "use", id: f.id, on: F.screens.filter((q) => q.id === s.id ? i.checked : q.face === f.id).map((q) => q.id)}); list.append(o);
    }
    d.append(h, list); return d;
  }
  document.addEventListener("click", (e) => { if (dropOpen && e.target.isConnected && !e.target.closest("#yourFaces .mdrop")) { dropOpen = false; draw(); } });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && dropOpen) { dropOpen = false; draw(); } });
  // like the styles: choosing one puts it on what's showing, beside whatever has it already
  function choose(id) { sel = id; const d = here(); if (!d || (screen(d) || {}).face === id) draw(); else act({op: "use", id, on: [...new Set([...on(id).map((s) => s.id), ...withIt(d)])]}); }
  function play(f) {
    if (on(f.id).length) act({op: "play", id: f.id});
    if (playing) clearInterval(playing.t); const at = Date.now();
    playing = {id: f.id, dev: here(), n: 0, at, t: setInterval(() => { playing.n = Math.floor((Date.now() - at) / 1500); if (playing.n >= MOODS.length) { clearInterval(playing.t); playing = null; } drawPreview(); }, 100)}; drawPreview();
  }
  function sendOut(f) {
    const {name, size, colours, moods} = f, a = el("a"); a.href = URL.createObjectURL(new Blob([JSON.stringify({deskbudai_face: 1, name, size, colours, moods})], {type: "application/json"}));
    a.download = (name.replace(/[^\p{L}\p{N} _-]/gu, "").trim() || "Face") + ".face.json"; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  }
  // (the bridge checks every part of it: here it's only read)
  async function bringIn(file) {
    try {
      if (file.size > 1e6) throw new Error("That file is too big to be a face.");
      let v; try { v = JSON.parse(await file.text()); } catch (e) { v = null; }
      if (!v || !v.moods) throw new Error("That isn't a DeskBudai face.");
      const r = await act({op: "save", face: {name: v.name, size: v.size, colours: v.colours, moods: v.moods}}); if (r) { sel = r.id; draw(); setSaved("ok", "Face added"); }
    } catch (e) { said(e); }
    draw();
  }

  // ---- The editor. E: the face (f), the mood and frame being drawn, the colour, the tool, what Undo goes back to
  const fresh = () => { let n = 1; while (F.faces.some((f) => f.name === "Face " + n)) n++; return {id: "", name: "Face " + n, size: 16, colours: [...COLOURS], moods: {idle: {ms: MS, frames: [blank(16)]}}}; };
  const cur = () => E.f.moods[E.mood], now = () => { const m = moodOf(E.f, E.mood); return m.frames[E.moving && m.frames.length > 1 ? Math.floor(Date.now() / m.ms) % m.frames.length : Math.min(E.n, m.frames.length - 1)]; };
  function open(f) {
    // (room in the palette for the usual colours, if there's any)
    for (const c of COLOURS) if (f.colours.length < COLOURS.length && !f.colours.includes(c)) f.colours.push(c);
    E = {f, mood: "idle", n: 0, c: Math.min(1, f.colours.length - 1), tool: "pencil", undo: [], add: false, at: [0, 0], moving: true, was: JSON.stringify(f), tried: null};
    E.t = setInterval(() => { if (!calm.matches && moodOf(E.f, E.mood).frames.length > 1 && edit.offsetParent) drawPreview(); }, 100);
    editor(); swap(); edit.scrollIntoView({block: "nearest"});
  }
  function close() {
    clearInterval(E.t); if (E.tried) api("/api/faces", {op: "untry", on: E.tried}).catch(() => {});
    E = null; edit.remove(); edit.textContent = ""; swap(); mine.scrollIntoView({block: "nearest"});
  }
  // the list and the editor change places
  function swap() { draw(); if (betaTab === "bots" && window.drawBots) drawBots(true); drawPreview(); }
  const keep = () => { E.undo.push(JSON.stringify([E.f, E.mood, E.n])); if (E.undo.length > 60) E.undo.shift(); };
  function undo() { const u = E.undo.pop(); if (!u) return; const name = E.f.name; [E.f, E.mood, E.n] = JSON.parse(u); E.f.name = name; E.c = Math.min(E.c, E.f.colours.length - 1); editor(); drawPreview(); }
  /** The frame to draw on. A mood that isn't there yet starts as a copy of Idle. */
  function own() { if (!cur()) { E.f.moods[E.mood] = {ms: MS, frames: [E.f.moods.idle.frames[0]]}; E.n = 0; } return cur(); }
  const put = (fr) => { own().frames[E.n] = fr; };
  function dot(a, b) { const s = E.f.size; if (a < 0 || b < 0 || a >= s || b >= s) return; const fr = own().frames[E.n], i = b * s + a; put(fr.slice(0, i) + E.c.toString(16) + fr.slice(i + 1)); }
  function fill(a, b) {
    const s = E.f.size, fr = [...own().frames[E.n]], from = fr[b * s + a], to = E.c.toString(16); if (from === to) return;
    const todo = [[a, b]]; while (todo.length) { const [p, q] = todo.pop(); if (p < 0 || q < 0 || p >= s || q >= s || fr[q * s + p] !== from) continue; fr[q * s + p] = to; todo.push([p + 1, q], [p - 1, q], [p, q + 1], [p, q - 1]); }
    put(fr.join(""));
  }
  // the left half onto the right
  function mirror() { keep(); const s = E.f.size, fr = [...own().frames[E.n]]; for (let b = 0; b < s; b++) for (let a = 0; a < s / 2; a++) fr[b * s + s - 1 - a] = fr[b * s + a]; put(fr.join("")); editor(); drawPreview(); }
  function resize(n) {
    const o = E.f.size; if (n === o) return; keep();
    for (const m of Object.values(E.f.moods)) m.frames = m.frames.map((fr) => { let r = ""; for (let b = 0; b < n; b++) for (let a = 0; a < n; a++) r += fr[Math.floor((b + .5) * o / n) * o + Math.floor((a + .5) * o / n)]; return r; });
    E.f.size = n; E.at = [0, 0]; editor(); drawPreview();
  }
  function grid(cv) {
    const x = cv.getContext("2d"), W = cv.width, s = E.f.size, p = W / s; x.fillStyle = "#000"; x.fillRect(0, 0, W, W); const m = moodOf(E.f, E.mood); if (!cur()) x.globalAlpha = .45; paint(x, E.f, m.frames[Math.min(E.n, m.frames.length - 1)], 0, 0, W); x.globalAlpha = 1;
    x.fillStyle = "rgba(140,140,150,.35)"; for (let i = 1; i < s; i++) { x.fillRect(Math.round(i * p), 0, 1, W); x.fillRect(0, Math.round(i * p), W, 1); }
    if (cv.matches(":focus-visible")) { x.strokeStyle = "#fff"; x.lineWidth = 4; x.strokeRect(E.at[0] * p, E.at[1] * p, p, p); }
  }
  function canvas() {
    const cv = el("canvas", "fc-grid"); cv.width = cv.height = 768; cv.id = "faceGrid"; cv.tabIndex = 0; cv.setAttribute("role", "application"); cv.setAttribute("aria-label", "Drawing grid: arrow keys to move, Space to colour");
    let last = null; const spot = (e) => { const r = cv.getBoundingClientRect(); return [Math.floor((e.clientX - r.left) / r.width * E.f.size), Math.floor((e.clientY - r.top) / r.height * E.f.size)]; };
    cv.onpointerdown = (e) => { if (e.button) return; const [a, b] = spot(e); if (a < 0 || b < 0 || a >= E.f.size || b >= E.f.size) return; keep(); E.at = [a, b]; if (E.tool === "fill") { fill(a, b); editor(); drawPreview(); return; } try { cv.setPointerCapture(e.pointerId); } catch (x) { /* gone already */ } last = [a, b]; dot(a, b); grid(cv); drawPreview(); };
    cv.onpointermove = (e) => { if (!last) return; const [a, b] = spot(e), n = Math.max(Math.abs(a - last[0]), Math.abs(b - last[1])); for (let i = 1; i <= n; i++) dot(Math.round(last[0] + (a - last[0]) * i / n), Math.round(last[1] + (b - last[1]) * i / n)); if (n) { last = [a, b]; grid(cv); drawPreview(); } };
    cv.onpointerup = cv.onpointercancel = () => { if (last) { last = null; editor(); } };
    cv.onkeydown = (e) => { const d = {ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1]}[e.key], s = E.f.size - 1;
      if (d) { e.preventDefault(); E.at = [Math.max(0, Math.min(s, E.at[0] + d[0])), Math.max(0, Math.min(s, E.at[1] + d[1]))]; grid(cv); }
      else if (e.key === " " || e.key === "Enter") { e.preventDefault(); keep(); (E.tool === "fill" ? fill : dot)(...E.at); editor(); drawPreview(); }
      else if (e.key === "z" && (e.ctrlKey || e.metaKey)) { e.preventDefault(); undo(); } };
    cv.onfocus = cv.onblur = () => E && grid(cv); return cv;
  }
  const chip = (text, is, go) => { const b = el("button", "chip", text); b.type = "button"; b.dataset.k = text; b.setAttribute("aria-pressed", String(is)); b.onclick = go; return b; };
  const speed = (ms) => Math.round(100 * Math.log(2000 / ms) / Math.log(40)), msOf = (v) => Math.round(200 / 40 ** (v / 100)) * 10;
  function editor() {
    const had = edit.contains(document.activeElement) ? document.activeElement.dataset.k || document.activeElement.id : "", f = E.f, m = cur(), again = () => editor();
    if (E.n >= moodOf(f, E.mood).frames.length) E.n = 0;
    const name = el("input"); name.type = "text"; name.maxLength = 24; name.value = f.name; name.id = "faceName"; name.setAttribute("aria-label", "Name"); name.oninput = () => { f.name = name.value; title.textContent = f.name || "No Name Yet"; };
    const cv = canvas(), sw = el("div", "fc-sw"); f.colours.forEach((c, i) => { const b = el("button", "fc-c"); b.type = "button"; b.style.background = c; b.dataset.k = "c" + i; b.setAttribute("aria-label", i ? "Colour " + c : "Black, the background"); b.setAttribute("aria-pressed", String(E.c === i)); b.onclick = () => { E.c = i; again(); }; sw.append(b); });
    if (f.colours.length < 16) { const i = el("input"), l = el("label", "fc-c fc-more", "+", i); i.type = "color"; i.value = "#54d6ff"; i.dataset.k = "more"; i.setAttribute("aria-label", "Add Another Colour"); l.title = "Add Another Colour"; i.onchange = () => { let n = f.colours.indexOf(i.value); if (n < 0) { keep(); n = f.colours.push(i.value) - 1; } E.c = n; editor(); }; sw.append(l); }
    const undoB = btn("Undo", undo, "small"); undoB.disabled = !E.undo.length;
    const tool = (t, k) => { const b = btn(t, () => { E.tool = k; editor(); }, "small" + (E.tool === k ? " primary" : "")); b.setAttribute("aria-pressed", String(E.tool === k)); return b; };
    const title = el("span", "pill", f.name || "No Name Yet"), parts = [el("h3", "fc-moodh fc-first", "Edit a Face ", title, el("small", "", "draw it, or add pictures")), el("label", "field", el("span", "l", "Name"), name), el("div", "chips", chip("Draw", !E.add, () => { E.add = false; editor(); }), chip("Add Pictures", E.add, () => { E.add = true; editor(); }))];
    if (E.add) {
      const i = el("input"), z = el("label", "fc-drop", el("b", "", "Choose Pictures"), el("small", "", "Or drop them here. Up to 8: each is a frame of the " + MOODS.find((q) => q[0] === E.mood)[1] + " mood, in place of what's there. They're made small and kept to 16 colours here, on this page."), i);
      i.type = "file"; i.id = "facePics"; i.multiple = true; i.accept = "image/png,image/jpeg,image/webp,image/gif,image/bmp"; i.onchange = () => pictures([...i.files]);
      z.ondragover = (e) => { e.preventDefault(); z.classList.add("hot"); }; z.ondragleave = () => z.classList.remove("hot"); z.ondrop = (e) => { e.preventDefault(); z.classList.remove("hot"); pictures([...e.dataTransfer.files]); }; parts.push(z);
    }
    const drawn = MOODS.filter(([k]) => f.moods[k] && f.moods[k].frames.length).length, moods = el("div", "fc-moods"), frames = el("div", "fc-frames"), have = moodOf(f, E.mood);
    for (const [k, t] of MOODS) { const is = !!(f.moods[k] && f.moods[k].frames.length), b = el("button", "fc-m" + (is ? "" : " none"), thumb(f, moodOf(f, k).frames[0], "", !is), t); b.type = "button"; b.dataset.k = "m" + k; b.setAttribute("aria-pressed", String(E.mood === k)); b.setAttribute("aria-label", t + (is ? "" : ", not drawn: shows Idle")); b.onclick = () => { E.mood = k; E.n = 0; editor(); drawPreview(); }; moods.append(b); }
    if (m) m.frames.forEach((fr, i) => { const b = el("button", "fc-f", thumb(f, fr)); b.type = "button"; b.dataset.k = "f" + i; b.setAttribute("aria-label", "Frame " + (i + 1)); b.setAttribute("aria-pressed", String(E.n === i)); b.onclick = () => { E.n = i; editor(); }; frames.append(b); });
    const more = btn("+ Frame", () => { keep(); const o = own(); o.frames.splice(E.n + 1, 0, o.frames[E.n]); E.n++; editor(); drawPreview(); }, "small"); more.disabled = have.frames.length >= FRAMES && !!m; frames.append(more);
    if (m && m.frames.length > 1) frames.append(btn("Remove Frame", () => { keep(); m.frames.splice(E.n, 1); E.n = Math.max(0, E.n - 1); editor(); drawPreview(); }, "small"));
    if (m && E.mood !== "idle") frames.append(btn("Clear This Mood", () => { keep(); delete f.moods[E.mood]; E.n = 0; editor(); drawPreview(); }, "small"));
    const sp = el("input"); sp.type = "range"; sp.min = 0; sp.max = 100; sp.value = speed(have.ms); sp.id = "faceSpeed"; sp.setAttribute("aria-label", "Speed"); sp.disabled = !m || m.frames.length < 2; sp.oninput = () => { m.ms = Math.max(50, Math.min(2000, msOf(+sp.value))); };
    const n7 = el("span", "pill", drawn + " of 7"), saveB = btn("Save Face", save, "primary"), old = screen(here()) || {};
    parts.push(cv, el("div", "chips", ...SIZES.map((n) => chip(n + " × " + n, f.size === n, () => resize(n)))), sw, el("div", "toolbar", tool("Pencil", "pencil"), tool("Fill", "fill"), btn("Mirror", mirror, "small"), undoB),
      el("h3", "fc-moodh", "Moods ", n7, el("small", "", "only Idle is needed; a missing one shows Idle")), moods, line("Frames in This Mood", "Up to 8, to make it move.", frames), line("Speed", "How fast the frames change.", sp),
      el("div", "toolbar", saveB, btn(betaTab === "companion" ? "Try on the Companion" : "Try on the Bot", tryIt), btn("Cancel", () => { if (JSON.stringify(E.f) === E.was || confirm("Leave without saving this face?")) close(); })), el("p", "hint", "Only use pictures you made or are allowed to use."));
    if (old.old) parts.push(el("p", "hint", "This bot's software is too old to show it: update the bot first."));
    edit.replaceChildren(...parts); grid(cv);
    if (had) { const b = [...edit.querySelectorAll("[data-k], [id]")].find((b) => (b.dataset.k || b.id) === had); if (b && !b.disabled) b.focus({preventScroll: true}); }
  }
  /** As it's saved: without the colours nothing uses. */
  function tidy() {
    const f = copy(E.f), used = new Set([0]); for (const k of Object.keys(f.moods)) if (!f.moods[k].frames.length) delete f.moods[k]; else f.moods[k].frames.forEach((fr) => { for (const c of fr) used.add(parseInt(c, 16)); });
    f.name = f.name.trim(); const l = [...used].sort((a, b) => a - b); if (l.length < 2) l.push(1); const to = {}; l.forEach((c, i) => { to[c.toString(16)] = i.toString(16); });
    f.colours = l.map((c) => f.colours[c]); for (const m of Object.values(f.moods)) m.frames = m.frames.map((fr) => [...fr].map((c) => to[c]).join("")); return f;
  }
  async function save() {
    if (!E.f.name.trim()) { said(new Error("Give the face a name.")); $("faceName").focus(); return; }
    const isNew = !E.f.id; let r; try { r = await api("/api/faces", {op: "save", face: tidy()}); } catch (e) { return said(e); }
    sel = r.id; E.tried = null; close(); await loadFaces(); setSaved("ok", "Face saved"); if (isNew && !on(sel).length) draw();
  }
  async function tryIt() {
    const l = E.f.id ? on(E.f.id).map((s) => s.id) : [], to = l.length ? l : [here() || "main"], f = tidy(); f.name = f.name || "Face";
    try { await api("/api/faces", {op: "try", face: f, on: to}); if (E) E.tried = to; setSaved("ok", "There for 25 seconds"); } catch (e) { said(e); }
  }

  // ---- Pictures: made small and down to the palette here. They never leave this page
  async function small(file, n) {
    if (file.size > 3e7) throw new Error(file.name + " is too big: 30 MB at most.");
    let b; try { b = await createImageBitmap(file); } catch (e) { throw new Error(file.name + " isn't a picture I can read."); }
    // (halved a step at a time, so thin lines aren't lost)
    let w = b.width, h = b.height, from = b; const to = n / Math.max(w, h), cv = (a, c) => { const q = el("canvas"); q.width = a; q.height = c; const x = q.getContext("2d", {willReadFrequently: true}); x.imageSmoothingEnabled = to < 1; x.imageSmoothingQuality = "high"; return [q, x]; };
    while (Math.max(w, h) > n * 2) { const W = Math.max(1, Math.round(w / 2)), H = Math.max(1, Math.round(h / 2)), [q, x] = cv(W, H); x.drawImage(from, 0, 0, w, h, 0, 0, W, H); from = q; w = W; h = H; }
    const [q, x] = cv(n, n), W = Math.max(1, Math.round(b.width * to)), H = Math.max(1, Math.round(b.height * to)); x.fillStyle = "#000"; x.fillRect(0, 0, n, n); x.drawImage(from, 0, 0, w, h, (n - W) >> 1, (n - H) >> 1, W, H); b.close(); void q;
    const d = x.getImageData(0, 0, n, n).data, out = []; for (let i = 0; i < d.length; i += 4) out.push([d[i], d[i + 1], d[i + 2]]); return out;
  }
  const far = (a, b) => 2 * (a[0] - b[0]) ** 2 + 4 * (a[1] - b[1]) ** 2 + 3 * (a[2] - b[2]) ** 2, hex6 = (c) => "#" + c.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
  const nearest = (c, l) => { let n = 0; for (let i = 1; i < l.length; i++) if (far(c, l[i]) < far(c, l[n])) n = i; return n; };
  /** The colours that do best for these pixels, `most` at most: the box with the widest spread is cut in two till there are enough. */
  function few(px, most) {
    const lit = px.filter((c) => Math.max(...c) > 24), dist = [...new Set(lit.map(hex6))]; if (dist.length <= most) return dist.map(rgb); const boxes = [lit];
    while (boxes.length < most) {
      let best = null; boxes.forEach((b, i) => [0, 1, 2].forEach((k) => { let lo = 255, hi = 0; for (const c of b) { lo = Math.min(lo, c[k]); hi = Math.max(hi, c[k]); } const v = (hi - lo) * Math.sqrt(b.length); if (hi > lo && (!best || v > best.v)) best = {v, i, k, cut: (lo + hi) / 2}; }));
      if (!best) break; const b = boxes[best.i]; boxes.splice(best.i, 1, b.filter((c) => c[best.k] <= best.cut), b.filter((c) => c[best.k] > best.cut));
    }
    return boxes.map((b) => [0, 1, 2].map((k) => b.reduce((s, c) => s + c[k], 0) / b.length));
  }
  async function pictures(files) {
    if (!files.length) return;
    const it = E;
    try {
      const pics = []; for (const f of files.slice(0, FRAMES)) pics.push(await small(f, it.f.size)); if (E !== it) return; keep();
      // the other moods keep their colours, as long as there's room for some new ones
      const f = it.f, used = new Set(); for (const [k, m] of Object.entries(f.moods)) if (k !== it.mood) m.frames.forEach((fr) => { for (const c of fr) if (c !== "0") used.add(parseInt(c, 16)); });
      let kept = [...used].map((c) => rgb(f.colours[c])); const before = f.colours.map(rgb); if (kept.length > 10) kept = few([...kept.flatMap((c) => [c, c]), [0, 0, 0]], 8);
      const pal = [[0, 0, 0], ...kept, ...few(pics.flat(), 15 - kept.length)], digit = (c) => nearest(c, pal).toString(16);
      const to = before.map((c, i) => i ? digit(c) : "0"); for (const [k, m] of Object.entries(f.moods)) if (k !== it.mood) m.frames = m.frames.map((fr) => [...fr].map((c) => to[parseInt(c, 16)]).join(""));
      f.colours = [...pal.map((c, i) => i ? hex6(c) : "#000000")]; for (const c of COLOURS) if (f.colours.length < COLOURS.length && !f.colours.includes(c)) f.colours.push(c);
      f.moods[it.mood] = {ms: (f.moods[it.mood] || {}).ms || MS, frames: pics.map((p) => p.map(digit).join(""))}; it.n = 0; it.c = 1; it.add = false; editor(); drawPreview();
      if (files.length > FRAMES) setSaved("err", "Only the first 8 were used");
    } catch (e) { said(e); }
  }
  draw();
})();
