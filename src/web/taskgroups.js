// DeskBudai app: Task Groups. Companions and bots put together for a job, under a name: the list, and the page where one is set
// up. Starting, ending and putting things back are the bridge's (src/taskgroups.rs). Names and jobs go in as text, never as HTML.
(() => {
  const el = elKids, page = $("s-taskgroups"), at = $("tgBody"), h1 = page.querySelector("h1"), lead = page.querySelector(".lead");
  const HEAD = [h1.textContent, lead.textContent];
  let G = null, d = null, busy = false, picking = "", tag = "", said = "", fresh = null, J = null; // (fresh: a new Companion being made for this group; J: coding jobs' projects)
  const btn = (text, run, cls) => { const b = el("button", "btn small" + (cls ? " " + cls : ""), text); b.type = "button"; b.onclick = run; return b; };
  const line = (name, small, ...right) => el("div", "line", el("div", "what", el("b", "", name), small && el("small", "", small)), ...right);
  const select = (label, options, value, run) => { const s = el("select"); s.setAttribute("aria-label", label); for (const [v, t] of options) { const o = el("option", "", t); o.value = v; s.append(o); } s.value = value; s.onchange = () => run(s.value); return s; };
  const toggle = (label, k) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = d[k]; i.setAttribute("aria-label", label); i.onchange = () => { d[k] = i.checked; }; return s; };
  const face = (p) => { const f = el("i", "wcface", el("i"), el("i")); f.style.setProperty("--eye", "#" + (p.eye < 0 ? 0xF6F6F8 : p.eye).toString(16).padStart(6, "0")); f.classList.toggle("up", !!p.upright || p.bot); f.setAttribute("aria-hidden", "true"); return f; };
  const who = (id) => G.people.find((p) => p.id === id);
  const aiName = (id) => (G.ais.find((a) => a.id === id) || {name: id}).name;
  const and = (l) => l.length < 2 ? l.join("") : l.slice(0, -1).join(", ") + " and " + l[l.length - 1];
  const say = (words, bad) => { said = words || ""; const p = $("tgSay"); p.classList.toggle("ok", !bad); p.textContent = said ? said.replace(/^./, (c) => c.toUpperCase()).replace(/([^.!?])$/, "$1.") : ""; p.hidden = !said; };

  async function send(body) {
    if (busy) return null;
    busy = true;
    try { const r = await api("/api/taskgroups", body); G = r; say(r.said); return r; } catch (e) { say(e.message, true); return null; } finally { busy = false; }
  }
  function go(group) { d = group; picking = ""; fresh = null; J = null; tag = group && group.tag ? group.tag[0] : ""; say(""); draw(); document.querySelector("main").scrollTop = 0; if (group && group.id) jobs(); }
  const copy = (g) => JSON.parse(JSON.stringify(g));

  // ---- the list
  function when(g) {
    if (g.on) return "Started " + new Date(g.since * 1000).toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"});
    if (!g.last) return "";
    const day = (t) => new Date(t).setHours(0, 0, 0, 0), days = Math.round((day(Date.now()) - day(g.last * 1000)) / 864e5);
    return "Last used " + (days < 1 ? "today" : days === 1 ? "yesterday" : days < 7 ? days + " days ago" : "on " + new Date(g.last * 1000).toLocaleDateString("en-GB", {day: "numeric", month: "long"}));
  }
  const DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
  const every = (l) => l.length === 7 ? "every day" : l.join() === "0,1,2,3,4" ? "on weekdays" : l.join() === "5,6" ? "at weekends" : "on " + and(l.map((n) => DAYS[n]));
  function tile(g, m, n) {
    const p = who(m.id); if (!p) return null;
    // (the one that leads now, if the first one isn't here)
    const leads = g.on ? g.lead === m.id : n === 0, out = g.on && !g.came.includes(m.id);
    const part = m.part.replace(/^[A-Z](?=[a-z\s])/, (c) => c.toLowerCase()), about = [p.bot && "Bot", m.ai ? aiName(m.ai) : p.ai, part].filter(Boolean).join(" · ");
    return el("div", "tg-who" + (out ? " out" : ""), face(p), el("div", "", el("b", "", p.name, leads && g.who.length > 1 && el("span", "pill", "Leads")), el("small", "", !out ? about : p.here ? "Joins next time" : "Not here")));
  }
  function card(g) {
    const flip = btn(g.on ? "End Group" : "Start", async () => { flip.disabled = true; await send({op: g.on ? "end" : "start", id: g.id}); draw(); }, g.on ? "" : "primary");
    const foot = [g.voice && (g.on ? "Say “Start " + g.name + "” or “End " + g.name + "”" : "Say “Start " + g.name + "”"), g.at && "Starts " + every(g.days) + " at " + g.at, when(g)].filter(Boolean).join(" · ");
    const e = el("div", "card tg-card", el("div", "tg-top", el("h2", "", g.name, g.on && el("span", "pill ok", "On Now")), el("span", "toolbar", btn("Edit", () => go(copy(g))), flip)),
      g.job && el("p", "tg-job", g.job), el("div", "tg-tiles", ...g.who.map((m, n) => tile(g, m, n))),
      el("div", "tg-foot", foot && el("p", "", foot), ...g.taken.map((t) => el("p", "tg-warn", t.who + (t.many > 1 ? " are" : " is") + " in " + t.in + " now. Starting this moves " + (t.many > 1 ? "them" : "it") + " over."))));
    const i = el("input"), sw = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = g.calm; i.setAttribute("aria-label", "Only Project Animations in " + g.name); i.onchange = async () => { await send({op: "calm", id: g.id, on: i.checked}); draw(); };
    e.append(line("Only Project Animations", !g.calm ? "Off: your animations play as usual." : g.on ? "On: only the animations that tell you something, until this group ends." : "On: only the animations that tell you something, while this group is on.", sw));
    e.append(line("Group Colour", "Its border on their faces.", swatches("Colour of " + g.name, g.colour, async (n) => { await send({op: "colour", id: g.id, colour: n}); draw(); })));
    e.dataset.id = g.id; return e;
  }
  // ---- its colour, and what the faces show
  const hex = (n) => "#" + n.toString(16).padStart(6, "0");
  function swatches(label, value, run) {
    return el("div", "tg-cols", ...G.colours.map((c, n) => { const b = el("button"); b.type = "button"; b.style.setProperty("--col", hex(c.rgb)); b.title = c.name; b.setAttribute("aria-label", label + ": " + c.name); b.setAttribute("aria-pressed", String(value === n)); b.onclick = () => run(n); return b; }));
  }
  const flick = (label, on, run) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = on; i.setAttribute("aria-label", label); i.onchange = () => run(i.checked); return s; };
  function faces() {
    const F = G.faces, set = (on, key) => async (value) => { await send({op: "faces", on, key, value}); draw(); };
    // (a row for each choice, with the bots' and the Companions' side by side: they can't all do the same)
    const row = (name, small, key, only) => el("div", "tg-two", el("div", "what", el("b", "", name), el("small", "", small)), ...["bot", "desk"].map((on) => {
      const label = name + (on === "bot" ? " on Desk Bots" : " on Companions"); let c;
      if (only && only !== on) { c = el("span", "tg-na", "\u2013"); c.title = on === "bot" ? "Desk Bots can\u2019t do this" : "Companions can\u2019t do this"; }
      else c = key === "words" ? select(label, [["always", "Always"], ["now", "Now and Then"], ["off", "Never"]], F[on].words, set(on, key)) : flick(label, F[on][key], set(on, key));
      return el("div", "tg-cell", el("span", "tg-on", on === "bot" ? "Desk Bots" : "Companions"), c);
    }));
    const c = el("div", "card tg-faces", el("h2", "", "Show on Faces"), el("p", "hint", "While a group is on, so you can see who is in it and how its job is going. A meeting sign, a focus ring or a timer takes the top until it has gone."),
      el("div", "tg-two tg-th", el("span"), el("span", "", "Desk Bots"), el("span", "", "Companions")),
      row("Coloured Border", "A thin line round the screen in the group\u2019s colour.", "border"),
      row("Name at the Top", "Now and Then: as the group starts, when you tap the face, and every ten minutes. A job\u2019s progress stays up while there is one.", "words"),
      el("b", "tg-lab", "When a Job Needs You"),
      row("Pulse", "The border and the dot slowly pulse in amber.", "pulse"),
      row("Sound", "One short sound, also when a job is done. Silent in Quiet Hours and meetings. Allow or Deny keeps its own.", "chime"),
      row("Glance Up", "The eyes look up at it now and then.", "glance"),
      row("Shake", "The window gives one small shake.", "shake", "desk"));
    return c;
  }
  // a motor somebody has added to a bot themselves: there's no telling whether one is there
  function motor() {
    if (!G.motors.length) return null;
    const M = G.faces.motor, set = (key) => async (value) => { await send({op: "faces", on: "motor", key, value}); draw(); }, any = G.motors.some((m) => m.on);
    return el("div", "card tg-motor", el("h2", "", "Vibration Motor"), el("p", "hint", "A small motor module you can add to a Desk Bot yourself, so that you feel an alert or a tap. The boards guide in docs/BOARDS.md says how to wire it. Leave this off if there isn\u2019t one. Use at your own risk."),
      ...G.motors.map((m) => line(m.name, !m.here ? "Not here now, or its firmware is too old." : m.on ? "On." : "Off. Switch it on only once the motor is wired up.", m.on && m.here && btn("Test It", () => send({op: "buzz", bot: m.id})), flick("Vibration motor on " + m.name, m.on, async (on) => { await send({op: "motor", bot: m.id, on}); draw(); }))),
      any && line("Buzz for Alerts", "Needs You, alarms, timers and messages, whenever their sound would play.", flick("Buzz for Alerts", M.alerts, set("alerts"))),
      any && line("Buzz for Taps", "A short tick when you press something on the screen.", flick("Buzz for Taps", M.taps, set("taps"))),
      any && line("Strength", "", select("Strength", [["45", "Soft"], ["70", "Medium"], ["100", "Strong"]], String(M.power), (v) => set("power")(+v))));
  }
  function list() {
    return [el("div", "tg-head", el("span", "", "Any number can join in, and one can belong to several groups."), btn("+ New Group", () => go(copy(G.blank)), "primary")),
      ...G.list.map(card),
      !G.list.length && el("div", "card", el("b", "", "No groups yet"), el("p", "hint", "Try one for coding, with one Companion that writes and another that looks for mistakes. Say its name to call it up.")),
      faces(), motor()];
  }

  // ---- setting one up
  const field = (label, value, most, run) => { const i = el("input"); i.type = "text"; i.maxLength = most; i.value = value; i.setAttribute("aria-label", label); i.oninput = () => run(i.value); return i; };
  function move(i, to) { if (to < 0 || to >= d.who.length || to === i) return; d.who.splice(to, 0, d.who.splice(i, 1)[0]); draw(); at.querySelectorAll(".tg-grip")[to].focus(); }
  // what each does: picked from the list, or in your own words. Its AI is told exactly this
  const JOBS = ["Plans the work", "Does the work", "Looks for mistakes", "Checks the facts", "Looks things up", "Gives ideas", "Takes notes", "Sums it up"];
  function does(label, value, run) {
    const known = JOBS.find((j) => j.toLowerCase() === value.trim().toLowerCase()), own = field(label + ", in your own words", known ? "" : value, 80, run); own.placeholder = "Such as: writes the tests"; own.hidden = !value || !!known;
    const s = select(label, [["", "No Set Job"], ...JOBS.map((j) => [j, titleCase(j)]), ["own", "Something Else…"]], known || (value ? "own" : ""), (v) => { own.hidden = v !== "own"; run(v === "own" ? own.value : v); if (v === "own") own.focus(); });
    return el("div", "tg-does", s, own);
  }
  function row(m, i) {
    const p = who(m.id) || {name: "Gone", eye: -1, bot: false}, grip = el("div", "tg-grip", face(p), el("div", "", el("b", "", p.name, !i && el("span", "pill", "Leads")), el("small", "", p.bot ? "Bot" : "Companion")));
    grip.tabIndex = 0; grip.setAttribute("role", "button"); grip.setAttribute("aria-roledescription", "one you can move"); grip.setAttribute("aria-label", p.name + (i ? ", number " + (i + 1) : ", leads") + ". Move it with the arrow keys.");
    grip.onkeydown = (e) => { const by = {ArrowUp: -1, ArrowDown: 1}[e.key]; if (by) { e.preventDefault(); move(i, i + by); } };
    const part = does("What " + p.name + " does", m.part, (v) => { m.part = v; });
    const ais = [["", "Its Own" + (p.ai ? " (" + p.ai + ")" : "")], ...G.ais.map((a) => [a.id, a.name])]; if (m.ai && !G.ais.some((a) => a.id === m.ai)) ais.push([m.ai, aiName(m.ai) + " (not set up)"]);
    const r = el("div", "tg-row", grip, part, select("AI for " + p.name, ais, m.ai, (v) => { m.ai = v; }), btn("Remove", () => { d.who.splice(i, 1); draw(); }));
    grip.onpointerdown = (e) => drag.hold(e, r, () => [...at.querySelectorAll(".tg-row:not(.tg-th)")], move);
    return r;
  }
  // who can be put in: your Desk Bots and your Windows Companions, each with a box at the end for a new one
  function add() {
    const left = G.people.filter((p) => !d.who.some((m) => m.id === p.id));
    const tile = (p) => { const b = el("button", "tg-who", face(p), el("div", "", el("b", "", p.name), el("small", "", p.here ? "Press to add" : "Press to add · not here now"))); b.type = "button"; b.setAttribute("aria-label", "Add " + p.name); b.onclick = () => { d.who.push({id: p.id, part: "", ai: ""}); draw(); }; return b; };
    const more = (name, hint, run, on) => { const plus = el("i", "tg-plus", "+"), b = el("button", "tg-who tg-new", plus, el("div", "", el("b", "", name), el("small", "", hint))); plus.setAttribute("aria-hidden", "true"); b.type = "button"; b.onclick = run; if (on != null) b.setAttribute("aria-expanded", String(on)); return b; };
    const make = () => { fresh = {name: "", part: "", ai: ""}; open("new")(); const i = at.querySelector(".tg-make input"); if (i) i.focus(); };
    return el("div", "tg-from", el("b", "tg-lab", "Desk Bots"), el("div", "tg-add", ...left.filter((p) => p.bot).map(tile), more("New Desk Bot", "Set one up with its USB cable", () => botAdd())),
      el("b", "tg-lab", "Windows Companions"), el("div", "tg-add", ...left.filter((p) => !p.bot).map(tile), more("New Companion", "Make your own", make, picking === "new")), picking === "new" && maker());
  }
  async function create(e) {
    e.target.disabled = true;
    const into = d, had = new Set(G.people.map((p) => p.id));
    let l;
    try { l = await api("/api/companions", {op: "add", name: fresh.name.trim()}); } catch (x) { say(x.message, true); e.target.disabled = false; return; }
    if (S.desktop) S.desktop.companions = l;
    const c = l.list.find((x) => !had.has(x.id)); await load();
    // (still the same group that's open, and it's in the list of who there is now)
    if (d !== into || !c || !who(c.id)) return draw();
    d.who.push({id: c.id, part: fresh.part, ai: fresh.ai}); picking = "";
    say(who(c.id).name + " is here and in the group" + (d.id ? "" : ". Save the group to keep it")); draw();
  }
  function maker() {
    const name = field("Its name", fresh.name, 20, (v) => { fresh.name = v; }), part = does("What it does", fresh.part, (v) => { fresh.part = v; }); name.placeholder = "Left empty, it gets one";
    return el("div", "tg-make", el("b", "", "New Companion"),
      el("div", "tg-make3", el("label", "tg-l", "Name", name), el("div", "tg-l", "What It Does", part), el("label", "tg-l", "AI in This Group", select("AI in this group", [["", "Its Own"], ...G.ais.map((a) => [a.id, a.name])], fresh.ai, (v) => { fresh.ai = v; }))),
      el("div", "tg-foot2", el("p", "hint", "It appears on your desktop and joins this group. It stays afterwards: change its look, or remove it, under Windows Companion."), el("span", "toolbar", btn("Cancel", () => { picking = ""; draw(); }), btn("Create and Add", create, "primary"))));
  }
  const PLACES = [["row", "In a Row", [[0, 0], [1, 0], [2, 0]]], ["two", "Two High", [[0, 0], [0, 1], [1, 1]]], ["apart", "Apart", [[0, .5], [2, .5]]]];
  function places() {
    return el("div", "tg-places", ...PLACES.map(([k, name, cells]) => {
      const b = el("button", "", el("span", "tg-pic", ...cells.map(([x, y]) => { const i = el("i"); i.style.left = x * 17 + "px"; i.style.top = (k === "row" ? 7 : y * 14) + "px"; return i; })), name);
      b.type = "button"; b.setAttribute("aria-pressed", String(d.place === k)); b.onclick = () => { d.place = k; draw(); }; return b;
    }));
  }
  const CALLS = [["whistle", "Whistle"], ["phone", "Telephone"], ["megaphone", "Megaphone"], ["surprise", "Surprise Me"], ["", "None"]];
  const CALL_ICONS = {whistle: "M8 4 7 2M12 4V2M16 4l1-2M3 9h18v3h-6.2a5.4 5.4 0 1 1-9.5 0H3zM10 12.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4", phone: "M3 10a9 5 0 0 1 18 0v2h-4v-2a10 6 0 0 0-10 0v2H3zM8 12h8l3 8H5zM12 14a2 2 0 1 0 0 4 2 2 0 0 0 0-4", megaphone: "M3 10v4h4l9 5V5L7 10zM19 9a4 4 0 0 1 0 6M8 14l1 6h3l-1-4.5", surprise: "M3 7h4l9 10h5M18 14l3 3-3 3M3 17h4l2.5-3M13.5 10 16 7h5M18 4l3 3-3 3", "": "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M5.8 5.8l12.4 12.4"};
  function calls() {
    return el("div", "tg-calls", ...CALLS.map(([k, name]) => {
      const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"), p = document.createElementNS("http://www.w3.org/2000/svg", "path");
      s.setAttribute("viewBox", "0 0 24 24"); s.setAttribute("aria-hidden", "true"); p.setAttribute("d", CALL_ICONS[k]); s.append(p);
      const b = el("button", "", s, name); b.type = "button"; b.setAttribute("aria-pressed", String((d.call || "") === k)); b.onclick = () => { d.call = k; draw(); }; return b;
    }));
  }
  const open = (k) => () => { picking = picking === k ? "" : k; draw(); };
  const has = () => pages.filter((p) => JSON.stringify(p.buttons).includes('"id":"' + d.id + '"') && d.id);
  function button() {
    const room = pages.map((p, n) => [String(n), p.title, p.buttons.length]).filter((p) => p[2] < 6);
    if (!room.length) return el("p", "hint", "Every page is full. Add one on Pages and Buttons.");
    const s = select("Which page", room, room[0][0], () => {});
    return el("div", "tg-pick", s, btn("Add It", async () => { if (!d.id && !await save()) return; const p = pages[+s.value]; p.buttons.push({id: newBtnId(), label: d.name.slice(0, 40), icon: "tasks", action: {type: "task_group", id: d.id}}); queueSave({pages}); renderAll(); picking = ""; draw(); say(d.name + " is on your " + p.title + " page"); }, "primary"));
  }
  function time() {
    const i = el("input"); i.type = "time"; i.value = d.at; i.setAttribute("aria-label", "Time"); i.onchange = () => { d.at = i.value; };
    return el("div", "tg-pick", i, el("div", "chips", ...DAYS.map((t, n) => { const b = el("button", "chip", t); b.type = "button"; b.setAttribute("aria-pressed", String(d.days.includes(n))); b.onclick = () => { d.days = d.days.includes(n) ? d.days.filter((x) => x !== n) : [...d.days, n].sort(); d.at = i.value; draw(); }; return b; })),
      btn("Switch Off", () => { d.at = ""; d.days = []; picking = ""; draw(); }), btn("Done", () => { d.at = i.value; picking = ""; draw(); }, "primary"));
  }
  async function save() {
    const was = d.tag ? d.tag[0] : "", r = await send({op: "save", group: d});
    if (!r) return false;
    const id = d.id = r.saved; // (a new one has been saved now, whatever becomes of its tag)
    if (tag !== was && !await send({op: "tag", id, uid: tag})) return false;
    d = copy(G.list.find((g) => g.id === id)); return true;
  }
  // Coding jobs: the folder is chosen in Windows' own window, never sent from here. What's set is saved at once.
  async function jobs(body) {
    try { J = await api("/api/jobs", body); } catch (e) { say(e.message, true); }
    // (only its own card is filled again: the rest of the page stays as it is, with the keyboard where it was)
    const box = at.querySelector(".tg-jobs");
    if (box) box.replaceWith(project());
  }
  function project() {
    const p = J && J.groups.find((g) => g.id === d.id);
    const card = (...kids) => el("div", "card tg-ed tg-jobs", el("h2", "", "Coding Jobs"), ...kids);
    if (!d.id) return card(el("p", "hint", "Save the group first, then choose a folder for it to work in."));
    if (!p) return card(el("p", "hint", "Looking\u2026"));
    const notes = el("textarea"); notes.maxLength = 4000; notes.rows = 4; notes.value = p.notes; notes.setAttribute("aria-label", "Project Notes"); notes.placeholder = "Read before every job, such as: keep it simple.";
    notes.onchange = () => jobs({op: "set", group: d.id, notes: notes.value});
    const own = el("input"); own.type = "checkbox"; own.checked = p.own; own.setAttribute("aria-label", "Work on Its Own"); own.onchange = () => jobs({op: "set", group: d.id, own: own.checked});
    return card(el("p", "hint", "Give this group jobs from a Companion's chat box: open the side bar and press Jobs. It reads and changes files in one folder, runs no commands, and uses your Claude plan."),
      line("Project Folder", p.folder || "None chosen yet.", btn(p.folder ? "Change Folder" : "Choose Folder", async (e) => { e.target.disabled = true; await jobs({op: "folder", group: d.id}); })),
      line("Work on Its Own", "For new jobs. After you press Go on the plan it carries on, and still asks before files that can run code.", el("label", "switch", own, el("span"))),
      el("label", "tg-l", "Project Notes", notes));
  }

  function editor() {
    const on = d.id && (G.list.find((g) => g.id === d.id) || {}).on, card = (name, ...kids) => el("div", "card tg-ed", name && el("h2", "", name), ...kids);
    const gone = d.id && btn("Delete Group", async () => { if (confirm("Delete " + d.name + "? Its chats go too. The Companions and bots in it stay.") && await send({op: "delete", id: d.id})) go(null); }, "danger");
    const job = el("textarea"); job.maxLength = 600; job.rows = 3; job.value = d.job; job.setAttribute("aria-label", "The Job"); job.oninput = () => { d.job = job.value; }; job.placeholder = "What they are here to help with, and how you like it done.";
    const named = G.tags.find((t) => t.uid === tag), pagesOn = has().map((p) => p.title);
    return [el("div", "tg-head", btn("‹ All Groups", () => go(null)), el("span", "toolbar", gone,
        btn(on ? "End Group" : "Try It", async (e) => { e.target.disabled = true; if (on) await send({op: "end", id: d.id}); else if (await save()) await send({op: "start", id: d.id}); draw(); }),
        btn("Save", async () => { const name = d.name; if (await save()) { go(null); say(name + " is saved"); } }, "primary"))),
      card("", el("label", "tg-l", "Name", field("Name", d.name, 24, (v) => { d.name = v; })), el("label", "tg-l", "The Job", job), el("p", "hint", "Sent to each one's AI with your questions, only while the group is on."),
        line("Group Colour", "The thin border on their faces while it's on.", swatches("Group colour", d.colour, (n) => { d.colour = n; draw(); }))),
      card("", el("h2", "", "Who's in It"), el("p", "hint", "Drag to change the order. The one that leads answers first, and only its AI can control this PC. Your own buttons and spoken commands work as always."),
        !d.who.length && el("p", "tg-none", "Nobody is in it yet. Press one below to add it."), d.who.length > 0 && el("div", "tg-row tg-th", ...["Who", "What It Does", "AI in This Group", ""].map((t) => el("span", "", t))), ...d.who.map(row), add(),
        on && el("p", "hint", "It's on now: a change to who's in it, or where they go, counts from the next time it starts.")),
      project(),
      card("When It Starts", line("Only Project Animations", "While this group is on, keeps the screens calm. Your own animation settings come back when it ends.", toggle("Only Project Animations", "calm")),
        el("div", "tg-keep", el("div", "", el("span", "", "Stay On"), "Thinking and replies in the chat box, Allow or Deny, timers, alarms and reminders, Intercom messages and announcements, and joining up when the group starts."), el("div", "", el("span", "", "Switched Off Until It Ends"), "Themed, just for fun, idle and Together animations, chat box films, and the start-up, shutdown and update shows.")),
        el("b", "tg-lab", "Call Them In"), el("p", "hint", "The Companion that leads calls, and the others set off when they hear it."), calls(), line("Where They Go", "Companions join up like this. Bots stay where they are.", places()), line("Open the Chat Box", "Carries on from this group's last chat.", toggle("Open the Chat Box", "chat")),
        line("Run a Routine", G.routines.length ? "Opens your apps, changes the lights, and so on. One that shuts down or restarts this PC always asks first." : "Set one up under Routines first.", select("Run a Routine", [["", "None"], ...G.routines.map((r) => [r.id, r.name]), ...(d.routine && !G.routines.some((r) => r.id === d.routine) ? [[d.routine, (d.routine_name || "One that has gone") + " (switched off)"]] : [])], d.routine, (v) => { d.routine = v; })),
        line("Start a Focus Session", "Holds back other alerts until it ends.", toggle("Start a Focus Session", "focus"))),
      card("Ways to Start It", line("By Voice", "Say “Start” or “End” and the group's name to any bot or Companion.", toggle("By Voice", "voice")),
        line("A Button", (pagesOn.length ? "On " + and(pagesOn) + ". " : "") + "Tap to start, tap again to end.", btn("Add to a Page", open("button"))), picking === "button" && button(),
        line("An NFC Tag", named ? named.name + "." : "No tag yet.", btn("Choose a Tag", open("tag"))), picking === "tag" && (G.tags.length ? el("div", "tg-pick", select("NFC tag", [["", "None"], ...G.tags.map((t) => [t.uid, t.name])], tag, (v) => { tag = v; draw(); }), el("small", "hint", "A tag does one thing: this takes the place of what it did.")) : el("p", "hint", "Set up a tag under NFC Tags first.")),
        line("At a Set Time", d.at ? every(d.days).replace(/^./, (c) => c.toUpperCase()) + " at " + d.at + "." : "Off.", btn("Set a Time", () => { if (!d.at) { d.at = "09:00"; d.days = d.days.length ? d.days : [0, 1, 2, 3, 4]; } open("time")(); })), picking === "time" && time()),
      card("When It Ends", line("Put Everything Back", "Places, AIs and who was joined go back to how they were before.", toggle("Put Everything Back", "back")),
        line("End by Itself", "When nobody has used it for a while.", select("End by Itself", [[0, "Never"], [30, "After 30 Minutes"], [60, "After 1 Hour"], [120, "After 2 Hours"], [240, "After 4 Hours"]], d.idle, (v) => { d.idle = +v; })))];
  }

  function draw() {
    if (!G || page.hidden) return;
    h1.textContent = d ? (d.id ? "Edit " + (G.list.find((g) => g.id === d.id) || d).name : "New Group") : HEAD[0];
    lead.textContent = d ? "What it's called, what it's for, who's in it and how it starts." : HEAD[1];
    at.replaceChildren(...(d ? editor() : list()).filter(Boolean));
  }
  async function load() {
    try { G = await api("/api/taskgroups"); } catch (e) { return say(e.message, true); }
    // from a Companion's menu: a new one of those that are joined, or one to change
    const x = G.draft;
    if (x) { send({op: "seen"}); return go(x.new ? Object.assign(copy(G.blank), x.new) : copy(G.list.find((g) => g.id === x.open) || G.blank)); }
    if (!d) draw();
  }
  window.tgState = () => {
    if (!S.tasks) return;
    if (S.tasks.open && page.hidden) return showSection("taskgroups"), load();
    if (!page.hidden) load();
  };
  document.querySelector('nav [data-s="taskgroups"]').addEventListener("click", () => setTimeout(() => { d = null; say(""); load(); }, 0));
})();
