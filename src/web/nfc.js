// DeskBudai app: NFC tags. My Tags is what's saved; Read and Write is where a tag on the reader shows up.
// Everything written on a tag, and every name, goes in as text, never as HTML.
(() => {
  let N = null, view = 0, by = "all", edit = null, ask = false, drawn = "", timer = null, busy = false;
  const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids.filter((k) => k != null && k !== false)); return e; };
  const btn = (text, run, primary) => el("button", {type: "button", className: "btn small" + (primary ? " primary" : ""), textContent: text, onclick: run});
  const line = (name, small, ...right) => el("div", {className: "line"}, el("div", {className: "what"}, el("b", {textContent: name}), small && el("small", {textContent: small})), ...right);
  const text = (value) => el("span", {textContent: value});
  const pill = (value) => el("span", {className: "pill", textContent: value});
  const card = (title, tagline, hint, ...body) => el("details", {className: "integ", open: true}, el("summary", {}, el("b", {textContent: title}), pill(tagline), el("span", {className: "sum-hint", textContent: hint})), el("div", {className: "integ-body"}, ...body));
  const select = (label, options, value) => { const s = el("select", {ariaLabel: label}); for (const [v, t, off] of options) s.append(el("option", {value: v, textContent: t, disabled: !!off})); s.value = value; return s; };
  const input = (label, value, list) => { const i = el("input", {type: "text", ariaLabel: label, value: value || "", maxLength: 40}); if (list) i.setAttribute("list", list); return i; };
  const names = (key) => [...new Set(N.tags.map((t) => t[key]).filter(Boolean))].sort((a, b) => a.localeCompare(b));
  const say = (words) => { $("nfcSay").textContent = words ? words.replace(/^./, (c) => c.toUpperCase()) + "." : ""; $("nfcSay").hidden = !words; };
  const svg = (size) => { const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"); for (const [k, v] of Object.entries({viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", "stroke-width": "1.8", "stroke-linecap": "round"})) s.setAttribute(k, v); s.innerHTML = '<path d="M7 9a5 5 0 010 6M11 6.5a9.5 9.5 0 010 11M15 4a14 14 0 010 16"/>'; s.setAttribute("width", size); s.setAttribute("height", size); return s; };

  async function send(body) {
    if (busy) return null;
    busy = true;
    try { const r = await api("/api/nfc", body); if (!r.ask) N = r; say(""); return r; } catch (e) { say(e.message); return null; } finally { busy = false; }
  }
  async function load(body) {
    try { N = await api("/api/nfc", body); } catch (e) { say(e.message); return; }
    draw();
  }

  function tile(t) {
    return el("div", {className: "nfc-tile"}, svg(30), el("b", {textContent: t.name}), el("small", {textContent: t.what}),
      el("div", {className: "acts"}, t.location && by !== "location" && pill(t.location), btn("Edit", () => openTag(t.uid)),
        btn("Forget", async (e) => { if (e.target.textContent === "Forget") { e.target.textContent = "Sure?"; return; } if (await send({op: "forget", uid: t.uid})) draw(); })));
  }
  function mine() {
    const chip = (label, v) => btn(label, () => { by = v; draw(); }, by === v);
    $("nfcBar").replaceChildren(el("b", {textContent: "Arrange By"}), chip("All Tags", "all"), chip("Group", "group"), chip("Location", "location"),
      el("span", {className: "last"}, btn("Groups And Locations", () => { $("nfcNames").hidden = !$("nfcNames").hidden; })));
    const grid = (list) => el("div", {className: "nfc-grid"}, ...list.map(tile));
    const at = $("nfcTiles");
    if (!N.tags.length) at.replaceChildren(el("div", {className: "card"}, el("b", {textContent: "No tags yet"}), el("p", {textContent: "Open Read And Write and put one on the reader."})));
    else if (by === "all") at.replaceChildren(grid(N.tags));
    else {
      const heads = [...names(by), ""].filter((n) => N.tags.some((t) => t[by] === n));
      at.replaceChildren(...heads.flatMap((n) => { const list = N.tags.filter((t) => t[by] === n); return [el("h2", {}, (n || (by === "group" ? "No Group" : "No Location")) + " ", pill(list.length + (list.length === 1 ? " Tag" : " Tags"))), grid(list)]; }));
    }
    const rows = ["group", "location"].flatMap((what) => names(what).map((from) => {
      const i = input("New name", from);
      return line(from, what === "group" ? "Group" : "Location", i,
        btn("Rename", async () => { if (await send({op: "rename", what, from, to: i.value})) draw(); }),
        btn("Remove", async () => { if (await send({op: "rename", what, from, to: ""})) draw(); }));
    }));
    $("nfcNames").replaceChildren(el("b", {textContent: "Groups And Locations"}), ...(rows.length ? rows : [el("p", {textContent: "Type a group or location when you set up or edit a tag."})]));
  }

  function form(tag, saved) {
    const d = saved ? saved.does : {type: "profile"};
    const kind = select("When it is put on the reader", [["profile", "Change Profile"], ["ai", "Change AI Model"], ["setup", "Set Up The Bot"], ["button", "Press One Of Your Buttons"], ["routine", "Run Routine"], ["taskgroup", "Start Or End A Task Group"], ["none", "Nothing"]], d.type);
    const profile = select("Profile", N.profiles.map((p) => [p.id, p.name]), d.id || (N.profiles[0] || {}).id);
    const platform = select("AI", N.ai.map((a) => [a.id, a.name]), d.platform || "claude");
    const model = input("Model", d.model); model.placeholder = "as it is";
    const button = select("Button", N.buttons.map((b) => [b.id, b.label]), d.id || (N.buttons[0] || {}).id);
    const routine = select("Routine", N.routines.map((r) => [r.id, r.name]), d.id || (N.routines[0] || {}).id);
    const task = select("Task group", N.taskgroups.map((g) => [g.id, g.name]), d.id || (N.taskgroups[0] || {}).id);
    const again = select("Which look", [["", "Keep The Saved One"], ["1", "Save It As It Is Now"]], "");
    const rows = {
      profile: [line("Profile", "Only profiles that open without a PIN.", profile)],
      ai: [line("AI", null, platform), line("Model", "Leave empty to keep the model it has.", model)],
      setup: [d.type === "setup" ? line("Bot setup", "Colours, eyes, brightness and volume.", again) : line("Bot setup", "Colours, eyes, brightness and volume are saved as they are now.")],
      button: [line("Button", "Buttons that ask first are not offered.", button)],
      routine: [line("Routine", N.routines.length ? "Set them up under Routines." : "Set one up under Routines first.", routine)],
      taskgroup: [line("Task Group", N.taskgroups.length ? "Once to start it, and again to end it." : "Set one up under Task Groups first.", task)],
      none: [],
    };
    const extra = el("div", {}, ...rows[kind.value]);
    kind.onchange = () => extra.replaceChildren(...rows[kind.value]);
    const name = input("Name", saved && saved.name), group = input("Group", saved && saved.group, "nfcGroups"), place = input("Location", saved && saved.location, "nfcPlaces");
    const list = (id, key) => el("datalist", {id}, ...names(key).map((v) => el("option", {value: v})));
    const here = N.tag && N.tag.uid === tag;
    const writable = here && N.tag.writable;
    const what = select("Write a link or text on it", [["", "Nothing"], ["link", "Web Link"], ["text", "Text"]], "");
    const value = el("input", {type: "text", ariaLabel: "What to write", maxLength: 250, placeholder: "https://"});
    const valueLine = line("To write", null, value); valueLine.hidden = true;
    what.onchange = () => { valueLine.hidden = !what.value; value.placeholder = what.value === "link" ? "https://" : ""; ask = false; };
    what.disabled = !writable;
    const hint = !here ? "Put this tag on the reader to write to it." : !N.tag.writable ? "This tag can't be written." : "Optional, for phones. You are asked before anything on it is replaced.";
    const buttons = el("div", {className: "line"}, el("div", {className: "what"}), saved && btn("Cancel", () => { edit = null; draw(true); }));
    const save = btn(saved ? "Save Changes" : "Save Tag", async () => {
      const does = {type: kind.value};
      if (does.type === "profile") does.id = profile.value;
      if (does.type === "ai") Object.assign(does, {platform: platform.value, model: model.value});
      if (does.type === "setup") does.again = !!again.value;
      if (does.type === "button") does.id = button.value;
      if (does.type === "routine") does.id = routine.value;
      if (does.type === "taskgroup") does.id = task.value;
      const body = {op: "save", uid: tag, name: name.value, group: group.value, location: place.value, does};
      if (what.value) Object.assign(body, {write: {kind: what.value, value: value.value}, replace: ask});
      save.disabled = true;
      const r = await send(body);
      save.disabled = false;
      if (!r) return;
      if (r.ask) { ask = true; say("there is something on this tag already, which will be lost: press the button again to replace it"); save.textContent = "Replace And Save"; return; }
      edit = null; ask = false; draw(true);
    }, true);
    buttons.append(save);
    return [line("Name", null, name), line("When it is put on the reader", null, kind), extra, line("Group", null, group, list("nfcGroups", "group")),
      line("Location", "Where the tag lives. A name you choose.", place, list("nfcPlaces", "location")), line("Write a link or text on it", hint, what), valueLine, buttons];
  }

  function readWrite(force) {
    $("nfcOn").checked = N.on;
    $("nfcReader").textContent = !N.on ? "Off. Nothing is looked for until you switch it on." : N.port ? "Connected on " + N.port + ". While Read and Write is open, tags show here and do not run." : (N.error || "Looking for the reader.").replace(/^./, (c) => c.toUpperCase()) + ".";
    $("nfcPortLine").hidden = !N.on || (!!N.port && !N.chosen) || !N.ports.length;
    if (document.activeElement !== $("nfcPort")) $("nfcPort").replaceChildren(...[["", "Find It For Me"], ...N.ports.map((p) => [p, p])].map(([v, t]) => el("option", {value: v, textContent: t}))), $("nfcPort").value = N.chosen;
    // the card is only drawn again when something about the tag changes, so that typing isn't lost
    const tag = N.tag, uid = edit || (tag && tag.uid) || "";
    const saved = N.tags.find((t) => t.uid === uid);
    const key = JSON.stringify([N.on, uid, edit, tag && tag.uid, tag && tag.holds, saved && [saved.name, saved.what, saved.group, saved.location], N.profiles, N.buttons]);
    if (key === drawn && !force) return;
    // a half-filled form stays when its tag is lifted
    if (!force && !tag && !edit && drawn && $("nfcCard").querySelector("input")) return;
    if (tag && JSON.parse(drawn || "[]")[1] !== uid) say("");
    drawn = key; ask = false;
    const at = $("nfcCard"), holds = tag && tag.uid === uid && tag.holds ? (tag.holds.kind === "link" ? "Web link: " : tag.holds.kind === "text" ? "Text: " : "") + tag.holds.value : "Nothing";
    if (saved && edit) at.replaceChildren(card("Edit " + saved.name, "Known Tag", tag && tag.uid === uid ? tag.kind : "", ...form(uid, saved)));
    else if (saved) at.replaceChildren(card(saved.name, "Known Tag", tag.kind, line("What it does", null, text(saved.what)), line("Group", null, text(saved.group || "None")),
      line("Location", null, text(saved.location || "None")), line("Written on it", null, text(holds)), line("Number", null, text(tag.uid.match(/../g).join(":"))),
      line("", null, btn("Edit Tag", () => { edit = uid; draw(true); }, true))));
    else if (tag && tag.holds && edit !== "new:" + uid) at.replaceChildren(card("New Tag", "Not Set Up", tag.kind, line("Written on it", null, text(holds)),
      line("", null, btn("Set Up This Tag", () => { drawn = ""; tag.setup = true; at.replaceChildren(card("Set Up New Tag", "New", tag.kind, ...form(uid))); drawn = key; }, true))));
    else if (tag) at.replaceChildren(card("Set Up New Tag", "New, Blank", tag.kind, ...form(uid)));
    else at.replaceChildren(el("div", {className: "card nfc-wait"}, svg(56), el("h2", {textContent: "Tap A Tag On The Reader"}), el("small", {textContent: "New blank tags will initiate tag set up. Known tags will display their details."})));
  }

  function draw(force) {
    if (!N) return;
    $("nfcMine").hidden = view !== 0; $("nfcRw").hidden = view !== 1;
    if (view) readWrite(force); else mine();
  }
  // while Read and Write shows, keep asking (which also stops tags from running)
  const showing = () => !$("s-nfc").hidden && view === 1 && !document.hidden;
  async function tick() {
    if (!showing()) { clearInterval(timer); timer = null; api("/api/nfc", {op: "close"}).catch(() => {}); return; }
    if (!busy) await load({op: "open"});
  }
  function openTag(uid) { edit = uid; drawn = ""; subTab("nfc", 1); view = 1; draw(true); watch(); }
  function watch() { if (!timer && showing()) { timer = setInterval(tick, 900); tick(); } }
  window.nfcShow = (n) => {
    if (view !== n) { view = n; if (!n) { edit = null; drawn = ""; } }
    say("");
    load().then(watch);
  };
  document.addEventListener("visibilitychange", watch);
  $("nfcOn").onchange = async (e) => { if (await send({op: "reader", on: e.target.checked})) draw(true); };
  $("nfcPort").onchange = async (e) => { if (await send({op: "reader", port: e.target.value})) draw(true); };
})();
