// DeskBudai app: Intercom, under Bots. Announce to the house, pair with people, and say what each may send. The work is the
// bridge's (src/intercom.rs). Runs after links.js, before subtabs.js.
(() => {
  const el = elKids;
  const box = $("btIntercom"), MAY = [["announce", "Announcements"], ["messages", "Messages"], ["notes", "Voice Notes"], ["alerts", "Urgent Messages"]];
  let I = null, open = "", found = null, looking = false, typed = "", said = "", bad = false, busy = false, asked = false;
  const btn = (text, on, cls, k) => { const b = el("button", "btn" + (cls ? " " + cls : ""), text); b.type = "button"; b.onclick = on; b.dataset.k = k || text; return b; };
  const line = (label, hint, ...at) => el("div", "line mr", el("div", "what", el("b", "", label), el("small", "", hint)), ...at);
  function sw(label, k) { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = I[k]; i.dataset.k = k; i.setAttribute("aria-label", label); i.onchange = () => act({op: "set", [k]: i.checked}); return s; }
  function pick(label, k, opts) { const s = el("select"); for (const [v, t] of opts) s.append(new Option(t, v)); s.value = I[k]; s.dataset.k = k; s.setAttribute("aria-label", label); s.onchange = () => act({op: "set", [k]: s.value}); return el("div", "mdrop", s); }

  /** Ask the bridge for something; what it says back is how things are now. */
  async function act(v) {
    said = ""; bad = false;
    try { const r = await api("/api/intercom", v); I = r; if (r.found) found = r.found; if (r.said) said = r.said; draw(true); return true; }
    catch (e) { said = e.message; bad = true; await load(); draw(true); return false; }
  }
  async function load() { try { I = await api("/api/intercom"); } catch (e) { return; } draw(); }

  // ---- Announce
  async function announce() { const t = typed.trim(); if (!t || busy) return; busy = true; draw(true); const ok = await act({op: "announce", text: t}); busy = false; if (ok) typed = ""; draw(true); }
  let mic = null;
  /** Hold to Speak: the bridge works the words out on this PC and they go in the box, to look over before announcing. */
  async function listen(b) {
    if (mic) return;
    const m = mic = {on: true, got: []};
    try {
      m.stream = await navigator.mediaDevices.getUserMedia({audio: true}); m.ctx = new AudioContext({sampleRate: 16000});
      const from = m.ctx.createMediaStreamSource(m.stream), tap = m.ctx.createScriptProcessor(2048, 1, 1);
      tap.onaudioprocess = (e) => { if (m.on && m.got.length < 235) m.got.push(e.inputBuffer.getChannelData(0).slice()); };
      from.connect(tap); tap.connect(m.ctx.destination); b.textContent = "Listening…"; b.classList.add("primary");
      if (!m.on) heard(m);
    } catch (e) { mic = null; said = "The microphone can't be used here. Type it instead."; bad = true; draw(true); }
  }
  function letGo() { const m = mic; if (!m || !m.on) return; m.on = false; if (m.ctx) heard(m); }
  async function heard(m) {
    m.stream.getTracks().forEach((t) => t.stop()); m.ctx.close(); mic = null;
    const n = m.got.reduce((a, x) => a + x.length, 0), pcm = new Int16Array(n); let at = 0;
    for (const x of m.got) for (const v of x) pcm[at++] = Math.max(-1, Math.min(1, v)) * 32767;
    said = ""; bad = false; draw(true);
    try {
      const r = await fetch("/api/intercom/hear", {method: "POST", headers: {"Content-Type": "application/octet-stream", "X-Deskbot": "1"}, body: pcm.buffer}), j = await r.json();
      if (!r.ok) throw new Error(j.error); if (j.text) typed = j.text; else { said = "I didn't catch that."; bad = true; }
    } catch (e) { said = e.message; bad = true; }
    draw(true); const f = box.querySelector("input[type=text]"); if (f) f.focus();
  }
  function announcer() {
    const f = el("form", "ic-say"), i = el("input"), speak = btn("Hold to Speak", null), go = btn(busy ? "Announcing…" : "Announce", null, "primary");
    i.type = "text"; i.maxLength = 200; i.placeholder = "Dinner’s ready…"; i.value = typed; i.dataset.k = "say"; i.setAttribute("aria-label", "What to announce"); i.oninput = () => { typed = i.value; };
    go.type = "submit"; go.onclick = null; go.disabled = busy; f.onsubmit = (e) => { e.preventDefault(); announce(); };
    speak.onpointerdown = (e) => { if (e.button === 0) listen(speak); }; speak.onkeydown = (e) => { if ((e.key === " " || e.key === "Enter") && !e.repeat) { e.preventDefault(); listen(speak); } }; speak.onkeyup = speak.onblur = letGo;
    f.append(i, speak, go); return el("div", "card", el("h2", "", "Announce"), el("p", "hint", "Says it out loud, and shows it for a minute."), ...sendTo(), f);
  }

  // ---- Send To: the choice is kept by the bridge, which also works out who comes with what
  let choosing = false, group = null; // (group: the one being changed, {id, name, members})
  /** One to tick. `state`: 1 ticked, 2 comes with another tick, 0 neither. */
  function tick(name, sub, state, k, on) {
    const l = el("label", "ic-tk"), i = el("input"); i.type = "checkbox"; i.checked = state === 1; i.indeterminate = state === 2; i.dataset.k = k; i.onchange = on;
    l.append(i, el("span", "", el("b", "", name), ...(sub ? [el("small", "", sub)] : []))); return l;
  }
  const col = (title, l, none) => el("div", "", el("h3", "", title), ...(l.length ? l : [el("p", "hint", none)]));
  const each = (x) => x.k.startsWith("bot:") ? "Bot" : "Companion";
  function sendTo() {
    const s = I.send, one = (x, sub) => tick(x.name, sub ?? x.sub, x.state, "to" + x.k, () => act({op: "tick", k: x.k}));
    const head = el("div", "ic-sth"), more = el("button", "ic-stb"), box = el("div", "ic-st" + (choosing ? " open" : ""));
    more.type = "button"; more.dataset.k = "sendto"; more.setAttribute("aria-expanded", String(choosing)); more.setAttribute("aria-label", "Send To: " + s.chips.map((c) => c[1]).join(", ")); more.onclick = () => { choosing = !choosing; draw(true); };
    head.append(more, el("b", "", "Send To"));
    for (const [k, name] of s.chips) {
      if (k === "house") { head.append(el("span", "ic-chip", name)); continue; }
      const c = el("button", "ic-chip", name, el("span", "", "×")); c.type = "button"; c.dataset.k = "chip" + k; c.setAttribute("aria-label", "Take " + name + " off Send To"); c.onclick = () => act({op: "tick", k}); head.append(c);
    }
    box.append(head);
    const who = [el("b", "", "Who Will Get It: "), (s.who || "Nobody just now") + ". "];
    if (!choosing) return [box, el("p", "ic-who", ...who, el("span", "ic-dim", s.missed))];
    const ones = [...s.bots, ...s.companions].map((x) => one(x, each(x) + (x.sub ? ", " + x.sub.replace(/^In/, "in").replace(/^Not/, "not") : "")));
    box.append(el("div", "ic-top", ...s.top.map((x) => one(x))),
      el("div", "ic-cols", col("Locations", s.places.map((x) => one(x)), "Give a bot a room, or a Companion a location."), col("Groups", s.groups.map((x) => one(x)), "Make one under Groups, below."), col("Bots and Companions", ones, "")),
      el("div", "ic-foot", el("div", "", ...who, el("small", "", (s.missed ? s.missed + " " : "") + "Each bot or Companion gets it once.")), btn("Clear", () => act({op: "clear"}), "small"), btn("Done", () => { choosing = false; draw(true); }, "small primary")));
    return [box];
  }
  function groups() {
    const s = I.send, g = group, top = el("div", "ic-ghd", el("div", "", el("h2", "", "Groups"), el("p", "hint", "Name a set of places, bots and Companions, then pick it under Send To or say “Announce to " + (s.groups[0] ? s.groups[0].name : "Downstairs") + "”.")));
    if (!g || g.id) top.append(btn("+ New Group", () => { group = {id: "", name: "", members: []}; draw(true); const n = box.querySelector('[data-k="gname"]'); if (n) n.focus(); }, "primary"));
    const row = (x) => { const b = btn("Edit", () => { group = {id: x.id, name: x.name, members: [...x.members]}; draw(true); }, "small", "edit" + x.id); b.setAttribute("aria-label", "Edit " + x.name); return el("div", "ic-gr", el("div", "", el("b", "", x.name), el("small", "", [x.sub, x.count].filter(Boolean).join(" · "))), b); };
    const l = s.groups.map((x) => g && g.id === x.id ? editor() : row(x)); if (g && !g.id) l.unshift(editor());
    return el("div", "card", top, ...l);
  }
  function editor() {
    const s = I.send, g = group, name = el("input"), same = (a, b) => a.toLowerCase() === b.toLowerCase(), has = (k) => g.members.some((x) => same(x, k));
    const flip = (k) => () => { g.members = has(k) ? g.members.filter((x) => !same(x, k)) : [...g.members, k]; draw(true); };
    const withPlace = (x) => g.members.some((m) => m.startsWith("loc:") && x.place && same(m.slice(4), x.place));
    const one = (x) => tick(x.name, withPlace(x) && !has(x.k) ? "With " + x.place : x.place, has(x.k) ? 1 : withPlace(x) ? 2 : 0, "in" + x.k, flip(x.k));
    name.type = "text"; name.maxLength = 24; name.value = g.name; name.placeholder = "Downstairs"; name.dataset.k = "gname"; name.setAttribute("aria-label", "Group name"); name.oninput = () => { g.name = name.value; };
    const save = async () => { if (await act({op: "group", id: g.id, name: g.name, members: g.members})) { group = null; draw(true); } }; name.onkeydown = (e) => { if (e.key === "Enter") save(); };
    const foot = el("div", "ic-foot"); if (g.id) foot.append(btn("Delete Group", () => { if (confirm("Delete the group " + g.name + "?\n\nIts bots and Companions stay as they are.")) { group = null; act({op: "ungroup", id: g.id}); } }, "danger"));
    foot.append(el("small", "", "A whole location includes any bot you put there later."), btn("Cancel", () => { group = null; said = ""; draw(true); }, "", "gcancel"), btn("Save", save, "primary", "gsave"));
    return el("div", "ic-ged", el("div", "ic-gn", el("b", "", "Group Name"), name), el("div", "ic-cols", col("Whole Locations", s.places.map((x) => tick(x.name, "", has(x.k) ? 1 : 0, "in" + x.k, flip(x.k))), "None yet."), col("Bots", s.bots.map(one), "None yet."), col("Companions", s.companions.map(one), "None on this PC.")), foot);
  }
  addEventListener("pointerup", letGo); addEventListener("pointercancel", letGo);

  // ---- People
  function may(p) {
    const on = MAY.filter(([k]) => p.allow[k]), shown = on.length === MAY.length ? "Everything" : on.length ? on.map((x) => x[1]).join(", ") : "Nothing", key = "may" + p.id;
    const d = el("div", "mdrop"), h = el("button", "mhead", shown), list = el("div", "mlist"); h.type = "button"; h.dataset.k = key; h.setAttribute("aria-label", p.name + " may send you: " + shown); h.setAttribute("aria-expanded", String(open === key)); h.onclick = () => { open = open === key ? "" : key; draw(true); };
    list.hidden = open !== key; list.setAttribute("role", "group"); list.setAttribute("aria-label", "What " + p.name + " may send you"); list.append(el("p", "ic-may", p.name + " May Send You"));
    for (const [k, t] of MAY) { const l = el("label", "mo"), i = el("input"); i.type = "checkbox"; i.checked = p.allow[k]; i.dataset.k = key + k; i.onchange = () => act({op: "allow", id: p.id, allow: {...p.allow, [k]: i.checked}}); l.append(i, el("span", "", t)); list.append(l); }
    list.append(btn("Unpair", () => { if (confirm("Unpair from " + p.name + "?\n\nNeither of you can send the other anything, and your messages with " + p.name + " are deleted here.")) { open = ""; act({op: "unpair", id: p.id}); } }, "small danger", "un" + p.id));
    d.append(h, list); return d;
  }
  const face = (n) => { const a = el("i", "ic-face", n.slice(0, 1).toUpperCase()); a.setAttribute("aria-hidden", "true"); return a; };
  const bots = (p) => !p.bots ? "" : " · " + p.bots + (p.bots === 1 ? " bot" : " bots") + (p.rooms.length ? " (" + p.rooms.join(", ") + ")" : "");
  function person(p) {
    const you = p.state === "you", who = el("div", "what", el("b", "", p.name)), row = el("div", "line mr ic-p", face(p.name), who);
    if (p.state === "ready") { who.append(el("small", "", (p.home ? "Another PC at home" : "On this PC") + bots(p))); row.append(may(p)); return row; }
    who.firstChild.append(el("span", "pill" + (you ? " ok" : ""), you ? "Waiting for You" : "Waiting for " + p.name));
    who.append(el("small", "", (you ? p.asked ? "Said OK. Is it the same number on their screen?" : "Wants to pair with you" : "They have to say OK on their bot or in their app") + " · code " + p.code));
    row.append(btn(you ? "No Thanks" : "Cancel", () => act(you ? {op: "answer", id: p.id, ok: false} : {op: "unpair", id: p.id}), "", "no" + p.id));
    if (you) row.append(btn("OK, Pair", () => act({op: "answer", id: p.id, ok: true}), "primary", "ok" + p.id));
    return row;
  }
  async function find() { looking = true; found = null; draw(true); await act({op: "find"}); looking = false; draw(true); }
  function add() {
    if (!looking && !found) return [el("div", "line mr", el("div", "what", el("small", "", "Find people on this PC or on your home Wi-Fi.")), btn("+ Add Someone", find, "primary"))];
    if (looking) return [el("div", "line mr", el("div", "what", el("small", "", "Looking on this PC and your home Wi-Fi…")))];
    const l = found.map((f) => { const r = el("div", "line mr ic-p", face(f.name), el("div", "what", el("b", "", f.name), el("small", "", (f.pc ? "Another PC at home" : "On this PC") + (f.on ? "" : " · Intercom is off in their profile")))), b = btn("Ask to Pair", async () => { if (await act({op: "ask", pc: f.pc, id: f.id})) { found = null; draw(true); } }, "", "ask" + f.pc + f.id); b.disabled = !f.on; r.append(b); return r; });
    l.push(el("div", "line mr", el("div", "what", el("small", "", found.length ? "Someone missing? Intercom has to be on in their own profile or on their own PC." : "Nobody new was found. Intercom has to be on in their own profile or on their own PC.")), btn("Look Again", find), btn("Close", () => { found = null; draw(true); })));
    return l;
  }

  // ---- the page
  function places() { const l = [["", "My Default Bot"], ["all", "All My Bots"]]; for (const b of (S.bots || {list: []}).list) if (!b.blocked) l.push([b.id, b.label || b.room]); l.push(["desk", "Windows Companion"]); return l; }
  function draw(force) {
    if (!S || !I || mic && mic.on) return;
    const sig = JSON.stringify([I, S.bots && S.bots.list.map((b) => [b.id, b.room, b.blocked])]); if (!force && box.dataset.for === sig) return;
    const was = box.contains(document.activeElement) && document.activeElement, k = was && was.dataset.k, at = was && was.type === "text" ? was.selectionStart : null; box.dataset.for = sig;
    // (the Message Animations panel is never taken out, so it stays open and a slider being dragged is left alone)
    for (const c of [...box.childNodes]) if (c.id !== "pstAnim") c.remove();
    const rest = el("div", "ic-rest" + (I.on ? "" : " off")); rest.inert = !I.on;
    rest.append(announcer(), groups(), el("div", "card", el("h2", "", "People"), el("p", "hint", "Each of you chooses what the other may send. You can stop it at any time."), ...I.people.map(person), ...add()),
      el("div", "card", el("h2", "", "Your Settings"), line("Show Messages On", "Where yours appear.", pick("Show messages on", "show", places())), line("Urgent Messages and Alarms Break Through", "Lets an urgent message through meetings, focus time and Studio Mode, and your own alarms through a meeting. Other messages always wait.", sw("Urgent messages and alarms break through", "through")),
        line("Reach Me While Someone Else Is Signed In", "Your bots stay connected for Intercom only. Nothing else of yours is open.", sw("Reach me while someone else is signed in", "reach")), line("Keep Voice Notes", "Then they are deleted for good.", pick("Keep voice notes", "keep", [["", "Until Played"], ["day", "For a Day"], ["week", "For a Week"]]))));
    const say = el("p", bad ? "err" : "ic-said", said); say.setAttribute("role", bad ? "alert" : "status");
    box.prepend(el("div", "card", line("Intercom", "When this is off, nobody can send you anything, and you can send nothing.", sw("Intercom", "on"))), say, rest, el("p", "hint", "Stays on your home network. Never sent to the AI or written to the log."));
    if (window.pstDraw) pstDraw(I);
    const f = k && [...box.querySelectorAll("[data-k]")].find((x) => x.dataset.k === k); if (f) { f.focus({preventScroll: true}); if (at != null) f.setSelectionRange(at, at); }
  }
  document.addEventListener("click", (e) => { if (open && e.target.isConnected && !e.target.closest("#btIntercom .mdrop")) { open = ""; draw(true); } });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && open) { const k = open; open = ""; draw(true); const h = box.querySelector('[data-k="' + k + '"]'); if (h) h.focus(); } });
  window.intercomTook = (r) => { I = r; draw(); }; // (what a save from Message Animations got back)
  window.loadIntercom = load; window.intercomOn = () => I && I.on;
  const before = window.companionsDraw;
  window.companionsDraw = (force) => { if (before) before(force); if (!asked) { asked = true; load(); } else draw(); };
})();
