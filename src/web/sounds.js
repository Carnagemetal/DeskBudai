// DeskBudai app: Notification Sounds, a sub-tab of Sound. A sound for each thing that happens, for one device or all of them, and
// the sounds of your own. What's chosen and played is the bridge's (src/sounds.rs). Runs after layout.js, before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const line = (label, hint, ...n) => el("div", "line", el("div", "what", el("b", "", label), ...(hint ? [el("small", "", hint)] : [])), ...n);
  const big = (e) => e.message.replace(/^./, (c) => c.toUpperCase()).replace(/[^.?!”"]$/, "$&.");
  const secs = (ms) => (ms / 1000).toFixed(1) + " s", hex = (n) => "#" + (n == null || n < 0 ? 0xF6F6F8 : n).toString(16).padStart(6, "0");
  const TALK = [["listening", "Listening", "It has started to hear you."], ["followup", "Follow-up", "It is waiting for another question."], ["sent", "Sent", "Your words are on their way."],
    ["wrong", "Something Went Wrong", "It could not do what you asked."], ["hello", "Hello", "It has connected."]];
  const ALERTS = [["timers", "Timers and Alarms", "When one goes off."], ["notices", "Reminders and Notices", "A nudge to look at it."], ["knock", "Knock on the Screen", "For a list or a reminder."],
    ["party", "Celebrations", "When the confetti pops."], ["goodbye", "Goodbye", "It is switching off, or the PC is going to sleep."]];
  const NAMES = {usual: "Usual", beep: "Beep", chime: "Chime", bell: "Soft Bell", marimba: "Marimba", bubble: "Bubble", applause: "Applause", success: "Success Chime", cheer: "Crowd Cheer", none: "No Sound"};
  const MADE = ["usual", "beep", "chime", "bell", "marimba", "bubble"], PARTY = ["applause", "success", "cheer"];
  const COLOURS = {p: "#8f7df2", g: "#4cc38a", o: "#e0a13a", r: "#ee7a9b", b: "#4aa8e8", y: "#e6cf4a"};
  const D = () => S.sounds || {devices: [], own: []}, own = (s) => D().own.find((o) => "own:" + o.id === s);
  const nameOf = (s) => (own(s) || {}).name || NAMES[s] || NAMES.usual;
  let cur = "", said = "", open = "";
  const chosen = () => D().devices.find((d) => d.id === cur);

  // ---- hearing one here, in this window
  let ac = null, playing = null, turn = 0;
  const quiet = () => { turn++; if (playing) { try { playing.stop(); } catch (e) {} playing = null; } };
  async function here(q) {
    quiet(); const mine = turn;
    ac = ac || new (window.AudioContext || window.webkitAudioContext)(); ac.resume().catch(() => {});
    const r = await fetch("/api/sounds/hear?" + new URLSearchParams(q));
    if (!r.ok) throw new Error((await r.json().catch(() => ({}))).error || "HTTP " + r.status);
    const b = await r.arrayBuffer(); if (!b.byteLength || b.byteLength <= 44) return;
    const buf = await ac.decodeAudioData(b); if (mine !== turn) return;
    playing = ac.createBufferSource(); playing.buffer = buf; playing.connect(ac.destination); playing.start();
  }
  const tell = (e) => { said = e ? big(e) : ""; err.textContent = said; };
  const hear = (q) => here(q).then(() => tell(), tell);
  async function act(b) {
    try { await api("/api/sounds", b); said = ""; setSaved("ok", "Saved"); await load(true); draw(true); return true; }
    catch (e) { tell(e); draw(true); return false; }
  }

  const play = (label, f, off) => { const b = el("button", "ls-play"); b.type = "button"; b.setAttribute("aria-label", label); b.title = label; b.dataset.k = label; b.disabled = !!off; b.onclick = f; return b; };
  const box = el("div"); box.id = "lsBox";
  const err = el("p", "err"); err.setAttribute("role", "alert");
  const devs = el("div", "card ls-dev"), pair = el("div", "ls-pair"), yours = el("details", "integ ls-yours");
  yours.open = true;
  box.append(devs, err, pair, yours);
  $("s-voice").append(box);

  // ---- which device
  const face = (c) => { const f = el("span", "pface", el("i"), el("i")); f.style.setProperty("--c", c); f.style.setProperty("--s", "42px"); f.setAttribute("aria-hidden", "true"); return f; };
  function drawDevices() {
    const l = D().devices, row = el("div", "ls-tiles"), one = chosen();
    row.setAttribute("role", "group"); row.setAttribute("aria-label", "Device");
    const tile = (id, name, what, pic) => {
      const b = el("button", "ls-tile", pic, el("b", "", name), el("small", "", what)); b.type = "button"; b.dataset.k = "dev" + id;
      b.setAttribute("aria-pressed", String(cur === id)); b.onclick = () => { cur = id; open = ""; tell(); draw(true); }; row.append(b);
    };
    const four = el("span", "ls-four", el("i"), el("i"), el("i"), el("i")); four.setAttribute("aria-hidden", "true");
    if (l.length > 1) tile("all", "All Devices", "Change everything", four);
    for (const d of l) tile(d.id, d.name, d.here ? d.what : d.what + ", not connected", face(d.bot ? COLOURS[d.colour] || COLOURS.p : hex(d.eye)));
    const n = l.length - 1, note = el("p", "ls-note", !one ? "Changing every device." : n ? "Changing " + one.name + " only. The other " + (n > 1 ? n + " devices stay as they are." : "device stays as it is.") : "Changing " + one.name + ".");
    const list = (f) => l.filter((d) => (!one || d === one) && f(d)).map((d) => d.name), are = (x, a, b) => x.join(" and ") + (x.length > 1 ? b : a);
    const old = list((d) => d.old && d.bot), off = list((d) => d.off);
    devs.replaceChildren(el("h2", "", "Choose a Device First"), el("p", "hint", "The sounds below are for what you pick here."), row, note);
    if (old.length) devs.append(el("p", "ls-note ls-warn", are(old, " needs its", " need their") + " new firmware first. Until then only Listening and Follow-up can be changed there."));
    if (off.length) devs.append(el("p", "ls-note ls-warn", "Beeps are switched off for " + off.join(" and ") + ", so only urgent messages are heard. You can switch them on in Sound Desk."));
  }

  // ---- a sound for each thing
  const pickOf = (e) => { const one = chosen(); if (one) return one.picks[e]; const l = [...new Set(D().devices.map((d) => d.picks[e]))]; return l.length === 1 ? l[0] : null; };
  const pick = (e, sound) => { open = ""; act({op: "pick", device: cur, event: e, sound}); };
  function choice([e, name, hint]) {
    const now = pickOf(e), one = chosen(), away = !one || !one.here, b = el("button", "ls-pick", el("span", "", now == null ? "Mixed" : nameOf(now)));
    b.type = "button"; b.dataset.k = "pick" + e; b.setAttribute("aria-haspopup", "true"); b.setAttribute("aria-expanded", String(open === e)); b.setAttribute("aria-label", name + ": " + (now == null ? "mixed" : nameOf(now)));
    b.onclick = () => { open = open === e ? "" : e; draw(true); if (open) (pair.querySelector(".ls-menu [aria-checked=true]") || pair.querySelector(".ls-menu [role]")).focus(); };
    const where = away ? "Play " + name + " here" : "Play " + name + " on " + one.name;
    const go = () => away ? hear({event: e, sound: now}) : api("/api/sounds", {op: "play", device: one.id, event: e}).then(() => tell(), tell);
    const r = line(name, hint, el("div", "ls-at", b, ...(open === e ? [menu(e, now)] : [])), play(where, go, now == null || now === "none")); r.classList.add("ls-row"); return r;
  }
  function menu(e, now) {
    const m = el("div", "ls-menu"), one = (s, label, off) => {
      const b = el("button", "", label); b.type = "button"; b.setAttribute("role", "menuitemradio"); b.setAttribute("aria-checked", String(s === now)); b.onclick = () => pick(e, s);
      if (off) { b.disabled = true; b.append(el("small", "", off)); }
      return el("div", s === now ? "on" : "", b, ...(s === "none" ? [] : [play("Hear " + label + " here", () => hear({event: e, sound: s}))]));
    };
    m.setAttribute("role", "menu"); m.append(el("small", "ls-head", "Built In"));
    for (const s of MADE) m.append(one(s, s === "usual" && e === "party" ? "Usual, as Set in Celebrations" : NAMES[s]));
    if (e === "party") for (const s of PARTY) m.append(one(s, NAMES[s]));
    if (D().own.length) m.append(el("small", "ls-head", "Your Sounds"));
    for (const o of D().own) m.append(one("own:" + o.id, o.name, o.ms > D().short && e !== "timers" ? "Timers and Alarms only" : ""));
    m.append(one("none", NAMES.none));
    const add = el("button", "ls-add", "+ Add a Sound…"); add.type = "button"; add.setAttribute("role", "menuitem"); add.onclick = () => { open = ""; draw(true); addFile(e); }; m.append(add);
    m.onkeydown = (ev) => {
      const l = [...m.querySelectorAll("[role]:not(:disabled)")], at = l.indexOf(document.activeElement), to = {ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: l.length - 1}[ev.key];
      if (to != null) { ev.preventDefault(); l[(to + l.length) % l.length].focus(); }
    };
    return m;
  }
  const shut = () => { const e = open; open = ""; draw(true); const b = pair.querySelector('[data-k="pick' + e + '"]'); if (b) b.focus(); };
  box.addEventListener("keydown", (e) => { if (e.key === "Escape" && open) { e.stopPropagation(); shut(); } });
  document.addEventListener("pointerdown", (e) => { if (open && !e.target.closest(".ls-at")) { open = ""; draw(true); } });

  function drawEvents() {
    // (a group that's been folded away stays so)
    const shown = [...pair.children].map((d) => d.open), group = (n, title, list) => { const d = el("details", "integ", el("summary", "", el("b", "", title)), el("div", "integ-body", ...list.map(choice))); d.open = shown[n] !== false; return d; };
    pair.replaceChildren(group(0, "Talking to It", TALK), group(1, "Alerts and Notices", ALERTS));
    // no room below: it opens upwards
    const m = pair.querySelector(".ls-menu"); if (m && m.getBoundingClientRect().bottom > innerHeight - 8 && m.parentElement.getBoundingClientRect().top > m.offsetHeight) m.classList.add("up");
  }

  // ---- your own
  const and = (l) => l.length < 2 ? l.join("") : l.slice(0, -1).join(", ") + " and " + l[l.length - 1];
  function used(o) {
    const s = "own:" + o.id, l = D().devices, out = [];
    for (const [e, name] of [...TALK, ...ALERTS]) { const on = l.filter((d) => d.picks[e] === s); if (on.length) out.push(name + " on " + (on.length === l.length && l.length > 1 ? "every device" : and(on.map((d) => d.name)))); }
    return out.join(". ") || "Not used yet";
  }
  let renaming = "";
  function drawOwn() {
    const body = el("div", "integ-body", el("p", "hint", "Kept on your PC and shared by every bot and Companion."));
    for (const o of D().own) {
      const r = el("div", "ls-own"); r.append(play("Hear " + o.name + " here", () => hear({sound: "own:" + o.id})));
      if (renaming === o.id) {
        const i = el("input"); i.type = "text"; i.maxLength = 30; i.value = o.name; i.dataset.k = "name" + o.id; i.setAttribute("aria-label", "New name for " + o.name);
        const save = async () => { if (await act({op: "rename", id: o.id, name: i.value})) { renaming = ""; draw(true); } };
        i.onkeydown = (e) => { if (e.key === "Enter") save(); if (e.key === "Escape") { renaming = ""; draw(true); } };
        r.append(i, btn("Save", save, "primary"), btn("Cancel", () => { renaming = ""; tell(); draw(true); }));
      } else {
        const what = used(o);
        r.append(el("b", "", o.name), el("span", "ls-ms", secs(o.ms)), el("small", "", what),
          Object.assign(btn("Rename", () => { renaming = o.id; draw(true); const i = yours.querySelector("input"); i.focus(); i.select(); }), {ariaLabel: "Rename " + o.name}),
          Object.assign(btn("Delete", () => { if (confirm("Delete " + o.name + "?" + (what === "Not used yet" ? "" : "\n\nIt's used for: " + what + ". That goes back to the usual sound."))) act({op: "delete", id: o.id}); }), {ariaLabel: "Delete " + o.name}));
      }
      body.append(r);
    }
    body.append(line("Add Your Own", "A sound file from this PC, or words said in a voice.", btn("Add a Sound File", () => addFile(""), "primary"), btn("Make From Words", words)));
    yours.replaceChildren(el("summary", "", el("b", "", "Your Sounds")), body);
  }

  // ---- adding one
  function dialog(title) {
    const d = el("dialog", "vw ls-dlg"), inner = el("div", "vw-in"), h = el("h2", "", title); h.id = "lsDlgT"; d.setAttribute("aria-labelledby", "lsDlgT"); inner.append(h); d.append(inner); document.body.append(d);
    d.addEventListener("close", () => { quiet(); d.remove(); }); return [d, inner];
  }
  const file = el("input"); file.type = "file"; file.hidden = true; file.id = "lsFile"; file.accept = "audio/*,.wav,.mp3,.m4a,.ogg,.flac"; file.setAttribute("aria-label", "Sound file"); box.append(file);
  let forEvent = "";
  function addFile(e) { forEvent = e; file.value = ""; file.click(); }
  file.onchange = async () => {
    const f = file.files[0]; if (!f) return;
    err.textContent = "Reading " + f.name + "…";
    try {
      const r = await fetch("/api/sounds/file?name=" + encodeURIComponent(f.name), {method: "POST", headers: {"X-Deskbot": "1", "Content-Type": "application/octet-stream"}, body: f}), j = await r.json().catch(() => ({}));
      if (!r.ok) throw new Error(j.error || (r.status === 413 ? "that file is too big (up to 30 MB)" : "HTTP " + r.status));
      tell(); trim(j, f.name + ".", forEvent, "WAV, MP3, M4A, OGG or FLAC, and the first 30 s of it.");
    } catch (e) { tell(e); }
  };
  function words() {
    forEvent = "";
    const [d, inner] = dialog("Make From Words"), t = el("input"), v = el("select"), msg = el("p", "err"), go = btn("Make It", make, "primary");
    t.type = "text"; t.maxLength = 80; t.placeholder = "Anything else?"; t.setAttribute("aria-label", "Words to say"); v.setAttribute("aria-label", "Voice"); msg.setAttribute("role", "alert");
    v.append(new Option("The Usual Voice", "")); for (const x of S.voice.voices || []) v.append(new Option(x.name + " (" + x.language + (x.quality ? ", " + x.quality : "") + ")", x.file));
    async function make() {
      go.disabled = true; msg.textContent = ""; go.textContent = "Making…";
      try { const j = await api("/api/sounds", {op: "words", text: t.value, voice: v.value}); if (!d.open) return; d.close(); trim(j, "“" + t.value.trim() + "”.", "", "Made on this PC."); }
      catch (e) { msg.textContent = big(e); go.disabled = false; go.textContent = "Make It"; }
    }
    t.onkeydown = (e) => { if (e.key === "Enter" && !go.disabled) make(); };
    const foot = el("div", "toolbar", btn("Cancel", () => d.close()), go);
    inner.append(el("p", "", "Type what it should say. It's made on this PC, and nothing is sent anywhere."), line("Words", "", t), line("Voice", "More voices are under Sound, Voice.", v), msg, foot);
    d.showModal(); t.focus();
  }

  /** Choose the part to keep, name it, hear it, save it. */
  function trim(j, from, event, kinds) {
    const [d, inner] = dialog("Add a Sound"), one = chosen(), MOST = D().long, LEAST = Math.min(100, j.ms);
    let a = j.from, b = Math.max(j.to, Math.min(j.ms, j.from + LEAST)), done = false;
    const wave = el("div", "ls-wave"), bars = j.bars.map((n) => { const i = el("i"); i.style.height = Math.max(6, n * .84) + "%"; return i; }), start = el("span"), keep = el("b"), end = el("span"), long = el("p", "ls-long");
    const handle = (name) => { const h = el("button", "ls-handle"); h.type = "button"; h.setAttribute("role", "slider"); h.setAttribute("aria-label", name); h.setAttribute("aria-valuemin", "0"); h.setAttribute("aria-valuemax", String(j.ms)); return h; };
    const ha = handle("Start"), hb = handle("End"); wave.append(...bars, ha, hb);
    const show = () => {
      bars.forEach((i, n) => { const at = (n + .5) * j.ms / bars.length; i.classList.toggle("in", at >= a && at <= b); });
      ha.style.left = a * 100 / j.ms + "%"; hb.style.left = b * 100 / j.ms + "%";
      for (const [h, x] of [[ha, a], [hb, b]]) { h.setAttribute("aria-valuenow", String(Math.round(x))); h.setAttribute("aria-valuetext", secs(x)); }
      start.textContent = "Start " + secs(a); end.textContent = "End " + secs(b); keep.textContent = "Keeping " + secs(b - a) + " of up to " + MOST / 1000 + " s";
      const over = b - a > D().short; long.textContent = kinds + " Over " + D().short / 1000 + " s it can only be used for Timers and Alarms."; long.classList.toggle("over", over);
    };
    // one handle pushes the other along when they'd be too close or too far apart
    const move = (first, x) => {
      x = Math.round(Math.max(0, Math.min(j.ms, x)));
      if (first) { a = Math.min(x, j.ms - LEAST); b = Math.min(Math.max(b, a + LEAST), a + MOST); }
      else { b = Math.max(x, LEAST); a = Math.max(Math.min(a, b - LEAST), b - MOST); }
      show();
    };
    for (const [h, first] of [[ha, true], [hb, false]]) {
      h.onpointerdown = (e) => { e.preventDefault(); h.focus(); h.setPointerCapture(e.pointerId); };
      h.onpointermove = (e) => { if (!h.hasPointerCapture(e.pointerId)) return; const r = wave.getBoundingClientRect(); move(first, (e.clientX - r.left) * j.ms / r.width); };
      h.onkeydown = (e) => { const by = {ArrowLeft: -50, ArrowDown: -50, ArrowRight: 50, ArrowUp: 50, PageDown: -500, PageUp: 500}[e.key]; if (by) { e.preventDefault(); move(first, (first ? a : b) + by); } };
    }
    const name = el("input"); name.type = "text"; name.maxLength = 30; name.value = j.name; name.setAttribute("aria-label", "Name");
    const even = el("input"); even.type = "checkbox"; even.checked = true; even.setAttribute("aria-label", "Even out the loudness");
    const msg = el("p", "err"); msg.setAttribute("role", "alert");
    const part = () => ({draft: j.draft, from: Math.round(a), to: Math.round(b)}), oops = (e) => { msg.textContent = big(e); }, fine = () => { msg.textContent = ""; };
    const tries = [btn("Play Here", () => here({...part(), even: even.checked ? 1 : 0}).then(fine, oops))];
    if (one && one.here) tries.push(btn("Play on " + one.name, () => api("/api/sounds", {op: "try", device: one.id, ...part(), even: even.checked}).then(fine, oops)));
    const save = btn("Save Sound", async () => {
      save.disabled = true; let id = "";
      try { id = (await api("/api/sounds", {op: "save", name: name.value, ...part(), even: even.checked})).id; } catch (e) { oops(e); save.disabled = false; return; }
      done = true; const short = b - a <= D().short; d.close(); setSaved("ok", "Sound saved");
      // (asked for from one thing's list: that's what it's for)
      if (event && (short || event === "timers")) await act({op: "pick", device: cur, event, sound: "own:" + id}); else { await load(true); draw(true); }
    }, "primary");
    d.addEventListener("close", () => { if (!done) api("/api/sounds", {op: "drop"}).catch(() => {}); });
    inner.append(el("p", "", from + " Drag the two handles to keep the part you want."), wave, el("div", "ls-ends", start, keep, end), line("Name", "", name),
      line("Loudness", "Evened out to match the built-in sounds.", el("label", "switch", even, el("span"))), line("Hear It First", "", ...tries), long, msg, el("div", "toolbar", btn("Cancel", () => d.close()), save));
    show(); d.showModal(); name.focus();
  }

  // ---- drawing it, when something on it has changed
  let drawn = "";
  function draw(force) {
    if (!S || !S.sounds) return;
    const l = D().devices; if (!(cur === "all" && l.length > 1) && !chosen()) cur = (l[0] || {id: ""}).id;
    const sig = JSON.stringify([D(), cur, open, renaming]);
    if (!force && (sig === drawn || box.contains(document.activeElement) && document.activeElement.type === "text")) return;
    drawn = sig;
    const at = box.contains(document.activeElement) ? document.activeElement.dataset.k : null;
    drawDevices(); drawEvents(); drawOwn(); err.textContent = said;
    if (at) { const b = [...box.querySelectorAll("[data-k]")].find((x) => x.dataset.k === at); if (b) b.focus({preventScroll: true}); }
  }
  const before = renderAll;
  window.renderAll = () => { before(); draw(); };
  draw();
})();
