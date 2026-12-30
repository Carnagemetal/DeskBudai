// DeskBudai app: routines. One phrase (or an NFC tag) does several things. Set up by voice or by hand.
// Every name and everything said goes in as text, never as HTML.
(() => {
  let R = null, C = {ha: [], apps: [], buttons: []}, T = null, view = "list", draft = null, adding = null, tagFor = "", tagPick = "", drawn = "", timer = null, busy = false, ticks = 0;
  const el = elKids;
  const btn = (text, run, cls) => { const b = el("button", "btn small" + (cls ? " " + cls : ""), text); b.type = "button"; b.onclick = run; return b; };
  const line = (name, small, ...right) => el("div", "line", el("div", "what", el("b", "", name), small && el("small", "", small)), ...right);
  const select = (label, options, value) => { const s = el("select"); s.setAttribute("aria-label", label); for (const [v, t] of options) { const o = el("option", "", t); o.value = v; s.append(o); } if (value != null) s.value = value; return s; };
  const field = (label, value, type = "text") => { const i = el("input"); i.type = type; i.setAttribute("aria-label", label); i.value = value == null ? "" : value; return i; };
  const toggle = (label, on, change) => { const l = el("label", "switch"), i = el("input"); i.type = "checkbox"; i.checked = on; i.setAttribute("aria-label", label); i.onchange = () => change(i.checked, i); l.append(i, el("span")); return l; };
  const say = (words) => { $("rtSay").textContent = words ? words.replace(/^./, (c) => c.toUpperCase()).replace(/\.?$/, ".") : ""; $("rtSay").hidden = !words; };
  const risk = () => el("div", "card nfc-risk", el("b", "", "Use At Your Own Risk"), el("br"), el("small", "", "A routine can close apps, shut down this PC and switch things in your home. A misheard word, a guest, a video or a moved tag could set one off. DeskBudai comes as it is, with no warranty."));

  async function send(body) {
    if (busy) return null;
    busy = true;
    try { const r = await api("/api/routines", body); R = r; say(""); return r; } catch (e) { say(e.message); return null; } finally { busy = false; }
  }
  const tags = async () => { try { T = await api("/api/nfc"); } catch (e) { T = null; } };
  async function load() {
    try { [R, C] = await Promise.all([api("/api/routines"), api("/api/routines?choices=1")]); } catch (e) { say(e.message); return; }
    await tags(); draw(true);
  }
  function go(v) { view = v; adding = null; say(""); draw(true); $("s-routines").closest("main").scrollTop = 0; }

  // nothing runs till its warning has been accepted
  function gate(then) {
    if (R.on) return then();
    window.viewWarn("routines", async () => { if (await send({op: "on"})) then(); }, () => draw(true));
  }

  // ---- the list
  const tagOf = (id) => ((T && T.tags) || []).find((t) => t.does.type === "routine" && t.does.id === id);
  function card(r) {
    const tag = tagOf(r.id), chips = el("div", "rt-chips", ...r.steps.map((s) => el("span", "rt-chip", s.label)));
    return el("div", "card",
      el("div", "rt-top", el("h3", "", r.name), toggle("Use " + r.name, r.on && R.on, (on) => { if (!on) send({op: "toggle", id: r.id, on}).then(() => draw(true)); else gate(async () => { await send({op: "toggle", id: r.id, on}); draw(true); }); })),
      el("div", "rt-say", r.phrases.map((p) => "“" + p + "”").join(" · ")), chips,
      el("div", "rt-foot", el("span", "", tag ? "NFC tag: " + tag.name : "No NFC tag"), el("span", "toolbar",
        btn("Test", () => gate(() => { if (!r.power || confirm(r.name + " shuts down or restarts this PC. Run it now?")) send({op: "run", id: r.id}); })),
        btn("Edit", () => { draft = JSON.parse(JSON.stringify(r)); tagPick = tag ? tag.uid : ""; go("hand"); }))));
  }
  function fresh() { draft = {id: "", name: "", phrases: [], steps: [], ask: false}; tagPick = ""; }
  async function byVoice() { if (await send({op: "listen"})) go("voice"); }
  function list() {
    return [el("div", "rt-head", el("span", "", "Say “new routine” to your bot, or press a button here."), el("span", "toolbar",
      btn("New Routine", () => gate(() => { fresh(); go("hand"); })), btn("Set Up by Voice", () => gate(byVoice), "primary"))),
      R.setup && el("div", "card rt-ctl", el("span", "what", el("b", "", "A Routine Is Being Set Up"), el("small", "", R.setup.name || "Not named yet")), btn("Carry On", () => go("voice"))),
      R.list.length ? el("div", "rt-grid", ...R.list.map(card)) : el("div", "card", el("b", "", "No routines yet"), el("p", "", "A routine is one phrase that does several things, such as “close all” or “film night”.")),
      risk()];
  }

  // ---- both ways of setting one up
  const head = (by, save) => el("div", "rt-head", btn("← All Routines", () => go("list")),
    el("div", "rt-seg", ...[["voice", "By Voice"], ["hand", "By Hand"]].map(([v, t]) => { const b = el("button", v === by ? "on" : "", t); b.type = "button"; b.setAttribute("aria-pressed", String(v === by)); b.onclick = () => switchTo(v); return b; })),
    save);
  async function switchTo(v) {
    if (v === view) return;
    if (v === "voice") { if (!draft.id && !draft.steps.length) byVoice(); else say("Set up by voice starts a new routine: save this one first"); return; }
    const s = R.setup;
    fresh();
    if (s) Object.assign(draft, {name: s.name, phrases: s.name ? [s.name.toLowerCase()] : [], steps: s.steps});
    await send({op: "stop"}); await send({op: "cancel"});
    go("hand");
  }
  function steps(list, change, waiting) {
    const rows = list.map((s, i) => {
      const move = (d) => { const l = list.slice(), j = i + d; [l[i], l[j]] = [l[j], l[i]]; change(l); };
      const up = btn("↑", () => move(-1)), down = btn("↓", () => move(1));
      up.disabled = !i; down.disabled = i === list.length - 1; up.setAttribute("aria-label", "Move up"); down.setAttribute("aria-label", "Move down");
      return el("div", "rt-step", el("span", "rt-n", String(i + 1)), el("span", "rt-what", el("b", "", s.label), s.note && el("small", "", s.note)), up, down, btn("Remove", () => change(list.filter((_, j) => j !== i))));
    });
    if (waiting) rows.push(el("div", "rt-step rt-waiting", el("span", "rt-n", String(list.length + 1)), el("span", "rt-what", el("b", "", "Waiting for the Next Step…"))));
    return rows;
  }

  // ---- by voice
  function voice() {
    const s = R.setup || {name: "", listening: false, steps: [], log: []};
    const ctl = el("div", "card rt-ctl", el("span", "rt-dot" + (s.listening ? " on" : ""), "🎙"),
      el("span", "what", el("b", "", s.listening ? "Listening" : "Not Listening"), el("small", "", !s.listening ? "Press Start Listening to carry on." : !s.name ? "Say what to call it." : "Say one step at a time. Say “that’s it” when you’ve finished.")),
      s.listening ? btn("■ Stop Listening", async () => { await send({op: "stop"}); draw(true); }) : btn("● Start Listening", async () => { await send({op: "listen"}); draw(true); }, "primary"));
    const made = el("div", "card", el("h3", "", "Your Routine" + (s.name ? ": " + s.name : "")), ...steps(s.steps, async (l) => { await send({op: "edit", steps: l}); draw(true); }, s.listening && s.name),
      !s.steps.length && !(s.listening && s.name) && el("p", "rt-muted", "Steps appear here as you say them."));
    const t = el("table", "rt-said"), hr = el("tr", "", ...["DeskBudai Asked", "You Said", "Added"].map((x) => el("th", "", x)));
    t.append(hr, ...s.log.map((l) => el("tr", "", el("td", "", l.asked), el("td", "", el("b", "", l.said)), el("td", "", l.added))));
    const said = el("details", "card", el("summary", "", el("b", "", "What Was Said")), s.log.length ? t : el("p", "rt-muted", "Nothing yet."));
    said.open = true;
    const save = btn("Save Routine", async () => { const r = await send({op: "finish"}); if (r) saved(r.saved); }, "primary");
    save.disabled = !s.name || !s.steps.length;
    return [head("voice", save), ctl, made, said];
  }
  async function saved(id) {
    await tags();
    if (T && T.tags.length) { tagFor = id; tagPick = ""; go("tag"); } else go("list");
  }

  // ---- by hand
  const KINDS = [["open", "Open an App"], ["close", "Close an App"], ["close_all", "Close All Apps"], ["save_all", "Save Where Possible"], ["desktop", "Show Desktop"], ["power", "PC Power"], ["ha", "Home Assistant"], ["button", "One of Your Buttons"], ["bot", "Bot Setting"], ["say", "Say Something"], ["wait", "Wait"]];
  const POWER = [["lock", "Lock This PC"], ["screens_off", "Screens Off"], ["restart", "Restart This PC"], ["shutdown", "Shut Down This PC"]];
  const cap = (t) => t.replace(/(^|\s)\S/g, (c) => c.toUpperCase());
  /** What a step made here is called (the bridge words them the same way once it's saved). */
  function words(s) {
    const n = {open: "Open " + cap(s.what || ""), close: "Close " + cap(s.what || ""), close_all: "Close All Apps", save_all: "Save Where Possible", desktop: "Show Desktop", ha: "Home Assistant: " + s.name, button: "Press " + s.name,
      bot: "Bot " + cap(s.how || "") + " " + s.n + "%", say: "Say “" + s.what + "”", wait: "Wait " + s.n + " Seconds"}[s.do];
    return Object.assign(s, {label: s.do === "power" ? (POWER.find((p) => p[0] === s.what) || ["", ""])[1] : n, note: ""});
  }
  function add(s) {
    draft.steps.push(words(Object.assign({what: "", name: "", how: "", n: 0}, s)));
    if (s.do === "power" && ["restart", "shutdown"].includes(s.what) && !draft.id) draft.ask = true;
    adding = null; draw(true);
  }
  function adder() {
    if (!adding) return null;
    let body, get;
    if (adding === "open" || adding === "close") {
      const i = field("App", ""), dl = el("datalist"); dl.id = "rtApps"; i.setAttribute("list", "rtApps"); dl.append(...C.apps.map((a) => { const o = el("option"); o.value = a; return o; }));
      body = [i, dl]; get = () => i.value.trim() && {what: i.value.trim()};
    } else if (adding === "power") {
      const p = select("What", POWER); body = [p]; get = () => ({what: p.value});
    } else if (adding === "ha") {
      if (!C.ha.length) return el("p", "rt-muted", "Connect Home Assistant on the Integrations page first.");
      const e = select("Which", C.ha.map((x) => [x.id, x.name])), h = select("On or off", [["on", "Switch On or Run"], ["off", "Switch Off"]]);
      body = [e, h]; get = () => ({what: e.value, name: C.ha.find((x) => x.id === e.value).name, how: h.value});
    } else if (adding === "button") {
      if (!C.buttons.length) return el("p", "rt-muted", "You have no buttons a routine can press.");
      const b = select("Button", C.buttons.map((x) => [x.id, x.label])); body = [b]; get = () => ({what: b.value, name: C.buttons.find((x) => x.id === b.value).label});
    } else if (adding === "bot") {
      const h = select("Setting", [["volume", "Volume"], ["brightness", "Brightness"]]), n = field("Percent", 20, "number"); n.min = 0; n.max = 100;
      body = [h, n]; get = () => ({how: h.value, n: Math.max(0, Math.min(100, Number(n.value) || 0))});
    } else if (adding === "say") {
      const i = field("What to say", ""); i.maxLength = 200; body = [i]; get = () => i.value.trim() && {what: i.value.trim()};
    } else {
      const n = field("Seconds", 5, "number"); n.min = 1; n.max = 60; body = [n]; get = () => ({n: Math.max(1, Math.min(60, Number(n.value) || 1))});
    }
    return el("div", "rt-adder", el("b", "", KINDS.find((k) => k[0] === adding)[1]), ...body, btn("Add", () => { const v = get(); if (v) add(Object.assign({do: adding}, v)); }, "primary"), btn("Cancel", () => { adding = null; draw(true); }));
  }
  function hand() {
    const name = field("Name", draft.name); name.maxLength = 40; name.oninput = () => { draft.name = name.value; made.querySelector("h3").textContent = "Your Routine" + (name.value ? ": " + name.value : ""); };
    const phrase = field("Add a phrase", ""); phrase.placeholder = "add a phrase"; phrase.maxLength = 60;
    const addPhrase = () => { const p = phrase.value.trim().toLowerCase(); if (p) { draft.phrases.push(p); draw(true); } };
    phrase.onkeydown = (e) => { if (e.key === "Enter") { e.preventDefault(); addPhrase(); } };
    const phrases = el("div", "rt-chips", ...draft.phrases.map((p, i) => { const b = el("button", "rt-chip", p + " ✕"); b.type = "button"; b.setAttribute("aria-label", "Remove " + p); b.onclick = () => { draft.phrases.splice(i, 1); draw(true); }; return b; }), phrase, btn("+ Add", addPhrase));
    const top = el("div", "card", line("Name", "", name), line("What You Say to Run It", "Leave empty to use the name.", phrases));
    const made = el("div", "card", el("h3", "", "Your Routine" + (draft.name ? ": " + draft.name : "")), ...steps(draft.steps, (l) => { draft.steps = l; draw(true); }),
      el("p", "", el("b", "", "Add a Step")),
      el("div", "rt-add", ...KINDS.map(([k, t]) => btn("+ " + t, () => { if (["close_all", "save_all", "desktop"].includes(k)) add({do: k}); else { adding = k; draw(true); } }))), adder());
    const known = (T && T.tags) || [];
    const tag = select("NFC tag", [["", "None"], ...known.map((t) => [t.uid, t.name])], tagPick); tag.onchange = () => { tagPick = tag.value; };
    const extra = el("div", "card", line("NFC Tag", known.length ? "Optional. Putting it on the reader runs the routine." : "Set up a tag under NFC Tags first.", tag),
      line("Ask Before It Runs", "The bot shows Run or Cancel first. A tag that shuts down or restarts the PC always asks.", toggle("Ask before it runs", draft.ask, (on) => { draft.ask = on; })));
    const save = btn("Save Routine", () => gate(async () => {
      const phrases = draft.phrases.length ? draft.phrases : [draft.name];
      const routine = {id: draft.id, name: draft.name, phrases, steps: draft.steps, ask: draft.ask, on: draft.id ? draft.on : true};
      const r = await send({op: "save", routine});
      if (!r) return;
      const was = tagOf(r.saved);
      if ((was ? was.uid : "") !== tagPick) await send({op: "tag", id: r.saved, uid: tagPick});
      await tags(); go("list");
    }), "primary");
    const gone = draft.id && el("div", "toolbar", btn("Delete Routine", async (e) => { if (e.target.textContent === "Delete Routine") { e.target.textContent = "Sure?"; return; } if (await send({op: "forget", id: draft.id})) { await tags(); go("list"); } }));
    return [head("hand", save), top, made, extra, gone];
  }

  // ---- after saving by voice: a tag for it
  function tagStep() {
    const known = (T && T.tags) || [];
    const tiles = el("div", "rt-tags", ...known.map((t) => { const b = el("button", "rt-tag" + (t.uid === tagPick ? " on" : ""), el("b", "", t.name), el("small", "", t.what)); b.type = "button"; b.setAttribute("aria-pressed", String(t.uid === tagPick)); b.onclick = () => { tagPick = t.uid; draw(true); }; return b; }));
    const chosen = known.find((t) => t.uid === tagPick);
    const use = btn(chosen ? "Use " + chosen.name : "Use This Tag", async () => { if (await send({op: "tag", id: tagFor, uid: tagPick})) { await tags(); go("list"); } }, "primary");
    use.disabled = !chosen;
    return [el("div", "card", el("h3", "", "Add an NFC Tag? (Optional)"), el("p", "", "Pick a tag you have already set up, or tap it on the reader now."), tiles,
      el("p", "rt-muted", "A tag does one thing. Picking one that is already in use replaces what it did."), el("div", "toolbar", btn("Skip", () => go("list")), use)), risk()];
  }

  function draw(force) {
    const at = $("rtBody");
    if (!R || $("s-routines").hidden) return;
    if (!force && view === "voice" && drawn === JSON.stringify(R.setup)) return;
    drawn = JSON.stringify(R.setup);
    at.replaceChildren(...({list, voice, hand, tag: tagStep}[view]()).filter(Boolean));
  }

  // while it's listening, or a tag is being picked, keep looking
  async function tick() {
    const open = !$("s-routines").hidden && !document.hidden;
    if (!open) { if ($("s-routines").hidden) { clearInterval(timer); timer = null; if (T && view === "tag") api("/api/nfc", {op: "close"}).catch(() => {}); } return; }
    if (view === "voice" && !busy) {
      const had = R.setup;
      try { R = await api("/api/routines"); } catch (e) { return; }
      // saved by saying "that's it"
      if (had && !R.setup && had.name && had.steps.length) { const r = R.list.find((x) => x.name === had.name); if (r) return saved(r.id); return go("list"); }
      draw();
    } else if (view === "tag") {
      // held, so putting a tag down here doesn't run it
      if (ticks++ % 3 === 0) api("/api/nfc", {op: "open"}).catch(() => {});
      await tags();
      const on = T && T.tag && T.tags.find((t) => t.uid === T.tag.uid);
      if (on && on.uid !== tagPick) { tagPick = on.uid; draw(true); }
    }
  }
  document.querySelector('nav [data-s="routines"]').addEventListener("click", () => {
    setTimeout(() => { view = "list"; load(); if (!timer) timer = setInterval(tick, 1200); }, 0);
  });
})();
