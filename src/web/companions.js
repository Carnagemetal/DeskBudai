// DeskBudai app: several Windows Companions. The Companions sub-tab, and the "Change Settings For" picker over the other
// ones. Who there is and what they use is the bridge's (src/companions.rs). Runs after askall.js, before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const line = (label, hint, ...n) => el("div", "line", el("div", "what", el("b", "", label), el("small", "", hint)), ...n);
  const all = () => ((S.desktop || {}).companions || {}).list || [], many = () => all().length > 1;
  const hex = (n) => "#" + (n < 0 ? 0xF6F6F8 : n).toString(16).padStart(6, "0");
  const face = (c) => { const own = window.ownThumb && ownThumb(c.id), f = el("i", "wcface", ...(own ? [own] : [el("i"), el("i")])); f.style.setProperty("--eye", hex(c.eye)); f.classList.toggle("up", !!c.upright); f.setAttribute("aria-hidden", "true"); return f; };
  const sw = (label, on, f, off) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = on; i.disabled = !!off; i.dataset.k = label; i.setAttribute("aria-label", label); i.onchange = () => f(i.checked); return s; };
  // which one the other sub-tabs are about: the main one until another is chosen
  let cur = "", open = false, said = "";
  // the drop-down that's open on a card ("eye" or "tilt" and whose), and the colour being mixed under Pick My Own
  let down = "", mix = null;
  const mine = () => all().find((c) => c.id === cur) || all().find((c) => c.main) || all()[0];

  async function act(b) {
    said = "";
    try { S.desktop.companions = await api("/api/companions", b); delete S.desktop.of; renderDesk(); draw(true); return true; }
    catch (e) { said = e.message.replace(/^./, (c) => c.toUpperCase()) + "."; draw(true); return false; }
  }
  /** The settings on the page are the chosen one's: called before they're shown. */
  window.companionNow = () => {
    const d = S.desktop, c = d && mine(); if (!c || !many()) return;
    if (d.of !== c.id) { d.of = c.id; d.all = d.all ?? d.on; d.state = c.state; d.connected = c.connected; d.on = !!(d.all && c.on); }
    else c.state = d.state; // (as it's being changed here)
  };
  window.companionUse = (id) => { cur = id; delete S.desktop.of; renderDesk(); };
  window.companionId = () => many() ? mine().id : "";

  const lead = el("div"), box = el("div"), picker = el("div", "card"); lead.id = "wcLead"; box.id = "wcMany"; picker.id = "wcFor"; box.setAttribute("aria-live", "off");
  lead.append(el("h1", "", "Companions"), el("p", "lead", "Run more than one on your desktop, each with its own name, look and AIs."));
  const top = $("deskOn").closest(".card"); top.id = "wcTop"; top.before(lead, box, picker);

  // ---- eye colour and tilt
  const rgb = (n) => [n >> 16 & 255, n >> 8 & 255, n & 255], num = (p) => p.reduce((a, v) => a << 8 | Math.round(v), 0);
  /** A very dark colour gets as much white as it takes to show on black (as companions.rs does). */
  const seen = (n) => { const p = rgb(n), l = Math.floor((p[0] * 299 + p[1] * 587 + p[2] * 114) / 1000); return l >= 110 ? n : num(p.map((v) => v + Math.floor(((255 - v) * (110 - l) + Math.floor((255 - l) / 2)) / (255 - l)))); };
  const fromHsv = ({h, s, v}) => num([5, 3, 1].map((n) => { const k = (n + h / 60) % 6; return 255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1))); }));
  const toHsv = (n) => { const [r, g, b] = rgb(n).map((v) => v / 255), v = Math.max(r, g, b), d = v - Math.min(r, g, b), h = !d ? 0 : v === r ? (g - b) / d : v === g ? 2 + (b - r) / d : 4 + (r - g) / d; return {h: (h * 60 + 360) % 360, s: v ? d / v : 0, v}; };
  const swatch = (bg) => { const i = el("i", "wcdot"); i.style.background = bg; return i; };
  const show = (r, n) => r.querySelector(".wcface").style.setProperty("--eye", hex(n));
  function dropDown(id, label, c, head, fill) {
    const h = el("button", "mhead", ...head), l = el("div", "mlist wceyes"), key = id + c.id;
    h.type = "button"; h.dataset.k = key; h.setAttribute("aria-label", label + " of " + c.name + ": " + head[head.length - 1]); h.setAttribute("aria-expanded", String(down === key));
    h.onclick = () => { down = down === key ? "" : key; mix = null; draw(true); }; l.hidden = down !== key; if (down === key) fill(l);
    return el("div", "wcf", el("span", "", label), el("div", "mdrop", h, l));
  }
  const pickOne = (b) => { down = ""; mix = null; return act(b); };
  function eyeDrop(c, r) {
    const l = (S.desktop.companions.eyes || []), now = c.eye < 0 ? (l[0] || [])[1] : c.eye, own = !l.some((e) => e[1] === now);
    return dropDown("eye", "Eye Colour", c, [swatch(hex(now)), own ? "My Own" : l.find((e) => e[1] === now)[0]], (list) => {
      const grid = el("div", "wcgrid14");
      for (const [n, e] of l) { const b = el("button", "wcopt", swatch(hex(e)), n); b.type = "button"; b.dataset.k = "eye" + c.id + n; b.setAttribute("aria-pressed", String(e === now)); b.onmouseenter = b.onfocus = () => show(r, e); b.onmouseleave = b.onblur = () => show(r, mix ? seen(fromHsv(mix)) : now); b.onclick = () => pickOne({op: "set", id: c.id, eye: e}); grid.append(b); }
      const more = el("button", "wcopt wcall", swatch("conic-gradient(red,#ff0,#0f0,#0ff,#00f,#f0f,red)"), "Pick My Own…"); more.type = "button"; more.dataset.k = "own" + c.id; more.setAttribute("aria-expanded", String(!!mix)); more.onclick = () => { mix = mix ? null : toHsv(now); draw(true); };
      list.append(grid, more); if (mix) list.append(mixer(c, r));
    });
  }
  function mixer(c, r) {
    const sq = el("div", "wcsq", el("i")), hue = el("input", "wchue"), field = el("input"), use = btn("Use It", () => pickOne({op: "set", id: c.id, eye: seen(fromHsv(mix))}), "primary"), box = el("div", "wcmix");
    hue.type = "range"; hue.max = 359; hue.setAttribute("aria-label", "Hue"); field.type = "text"; field.maxLength = 7; field.spellcheck = false; field.setAttribute("aria-label", "Colour code"); sq.tabIndex = 0; sq.setAttribute("role", "slider"); sq.setAttribute("aria-label", "Strength and brightness: use the arrow keys");
    const put = (typed) => { const n = fromHsv(mix); hue.value = mix.h; sq.style.background = `linear-gradient(transparent,#000),linear-gradient(90deg,#fff,transparent),${hex(fromHsv({h: mix.h, s: 1, v: 1}))}`; sq.firstChild.style.left = mix.s * 100 + "%"; sq.firstChild.style.top = (1 - mix.v) * 100 + "%"; sq.setAttribute("aria-valuetext", hex(n)); if (!typed) field.value = hex(n).toUpperCase(); show(r, seen(n)); };
    const at = (e) => { const b = sq.getBoundingClientRect(), f = (x) => Math.max(0, Math.min(1, x)); mix.s = f((e.clientX - b.left) / b.width); mix.v = 1 - f((e.clientY - b.top) / b.height); put(); };
    sq.onpointerdown = (e) => { sq.setPointerCapture(e.pointerId); at(e); }; sq.onpointermove = (e) => { if (sq.hasPointerCapture(e.pointerId)) at(e); };
    sq.onkeydown = (e) => { const d = {ArrowLeft: [-.02, 0], ArrowRight: [.02, 0], ArrowUp: [0, .02], ArrowDown: [0, -.02]}[e.key]; if (!d) return; e.preventDefault(); mix.s = Math.max(0, Math.min(1, mix.s + d[0])); mix.v = Math.max(0, Math.min(1, mix.v + d[1])); put(); };
    hue.oninput = () => { mix.h = +hue.value; put(); }; field.oninput = () => { const m = /^#?([0-9a-f]{6})$/i.exec(field.value.trim()); use.disabled = !m; if (m) { mix = toHsv(parseInt(m[1], 16)); put(true); } }; field.onkeydown = (e) => { if (e.key === "Enter" && !use.disabled) use.click(); };
    box.append(sq, hue, el("div", "wchex", field, use)); setTimeout(put); return box;
  }
  const tiltDrop = (c) => dropDown("tilt", "Eye Tilt", c, [c.upright ? "Upright" : "Tilted"], (list) => {
    for (const [n, up, hint] of [["Tilted", false, "Leaning a little"], ["Upright", true, "Straight up and down"]]) { const b = el("button", "wcopt", face({eye: c.eye, upright: up}), n, el("small", "", hint)); b.type = "button"; b.dataset.k = "tilt" + c.id + n; b.setAttribute("aria-pressed", String(!!c.upright === up)); b.onclick = () => pickOne({op: "set", id: c.id, upright: up}); list.append(b); }
  });

  function card(c) {
    const on = many(), r = el("div", "card wccard" + (c.main && on ? " main" : "")), d = S.desktop, name = el("input");
    r.setAttribute("role", "group"); r.setAttribute("aria-label", c.name);
    r.append(c.main ? el("span", "wcpill", "★ Main Companion") : Object.assign(btn("Make Main", () => act({op: "main", id: c.id})), {ariaLabel: "Make " + c.name + " the Main Companion"}));
    r.append(face(c));
    name.type = "text"; name.maxLength = 20; name.value = c.name; name.dataset.k = "name" + c.id; name.onchange = () => act({op: "set", id: c.id, name: name.value}); name.onkeydown = (e) => { if (e.key === "Enter") name.blur(); };
    r.append(el("label", "wcf", el("span", "", "Name"), name));
    // where it is, for Intercom: any room a bot has can be picked, or typed
    const place = el("input"), spots = el("datalist"); place.type = "text"; place.maxLength = 24; place.value = (c.own || {}).place || ""; place.placeholder = "Study"; place.dataset.k = "place" + c.id; spots.id = "wcPlaces" + c.id; place.setAttribute("list", spots.id);
    for (const t of new Set([...((S.bots || {}).list || []).filter((b) => !b.blocked).map((b) => b.room), ...all().map((x) => (x.own || {}).place)].filter(Boolean))) spots.append(new Option(t, t));
    place.onchange = () => act({op: "set", id: c.id, place: place.value}); place.onkeydown = (e) => { if (e.key === "Enter") place.blur(); };
    r.append(el("label", "wcf", el("span", "", "Location"), place, spots));
    // (the only one answers with whatever the first bot does)
    const first = !on && S.bots && (S.bots.list || []).find((b) => b.main), b = first || {id: c.id, room: c.name, ais: c.ais, picks: c.picks, main: false};
    r.append(el("div", "wcf", el("span", "", "AIs It Uses"), aiDrop(b, "wc", first ? null : (ais) => act({op: "set", id: c.id, ais}))));
    r.append(eyeDrop(c, r), tiltDrop(c));
    const s = sw(c.name + " on the desktop", !!((d.all ?? d.on) && (c.on || !on)), (yes) => { if (yes && d.all != null) d.all = true; act({op: "set", id: c.id, on: yes}).then((ok) => { if (ok && !many()) d.on = yes; draw(true); }); }, !d.supported);
    r.append(el("div", "wcon", el("b", "", "On Desktop"), s));
    r.append(el("div", "wcon", el("b", "", "Now Playing Banner"), sw(c.name + "'s Now Playing Banner", c.banner !== false, (on) => act({op: "set", id: c.id, banner: on}))));
    if (c.id !== "desk") r.append(btn("Remove", () => { if (confirm("Remove " + c.name + "?\n\nIts settings go. Its chats stay in this PC's DeskBudai folder.")) act({op: "remove", id: c.id}); }, "danger wcrm"));
    return r;
  }

  let drawn = "";
  function draw(force) {
    if (!S || !S.desktop || !S.ai || !S.ask || betaTab !== "companion") return;
    const l = all(), d = S.desktop, o = d.companions || {}, m = l.find((c) => c.main) || {};
    const sig = JSON.stringify([l.map(({state, ...c}) => c), o.by_name, o.separate, d.all ?? d.on, d.supported, S.autostart, S.ask.connected, S.ai.platform, cur, said, down, !!mix]);
    const a = document.activeElement;
    if (!force && (sig === drawn || box.contains(a) && a.type === "text")) return; drawn = sig;
    const k = box.contains(a) || picker.contains(a) ? a.dataset.k : null;
    const head = el("div", "line", el("div", "what", el("b", "", l.length + (many() ? " Companions" : " Companion")), el("small", "", "No set limit. Each one uses a little more of your PC.")), btn("Add a Companion", () => act({op: "add"}), "primary"));
    const err = el("p", "err", said); err.setAttribute("role", "alert"); err.hidden = !said;
    const main = el("select"), wrap = el("div", "mdrop", main); main.dataset.k = "main"; main.setAttribute("aria-label", "The Main Companion"); for (const c of l) main.append(new Option(c.name, c.id)); main.value = m.id; main.disabled = !many(); main.onchange = () => act({op: "main", id: main.value});
    const other = l.find((c) => !c.main) || {name: "Sprout"}, start = sw("Start With Windows", !!S.autostart && S.autostart !== "off", (on) => { const s = $("autoStart"); s.value = on ? "background" : "off"; s.dispatchEvent(new Event("change", {bubbles: true})); }, $("autoStart").disabled);
    box.replaceChildren(el("div", "card", head, err), el("div", "wcgrid", ...l.map(card)), el("div", "card",
      line("The Main Companion", "Answers when you say no name, shows your reminders and alerts, and opens first.", wrap),
      line("Talk to One by Name", "“" + other.name + ", what's the weather?” Say no name and the main one answers.", sw("Talk to One by Name", o.by_name !== false, (on) => act({op: "options", by_name: on}), !many())),
      line("Separate Chats", "Each keeps its own conversation and history.", sw("Separate Chats", o.separate !== false, (on) => act({op: "options", separate: on}), !many())),
      line("Start With Windows", "They come back by themselves when you sign in to this PC.", start)),
      el("p", "hint", "Drag one against another and they join, with one chat window between them. Drag it away to split them again. They only join on this PC's screen. Joined, only the main one shows the Now Playing banner."));
    pick();
    const f = k && [...box.querySelectorAll("[data-k]"), ...picker.querySelectorAll("[data-k]")].find((x) => x.dataset.k === k); if (f) f.focus();
  }
  window.companionsDraw = draw;

  // ---- whose settings the other sub-tabs change, and copying them to the rest
  const PARTS = {wcWindow: "window", wcLook: "look", anAll: "anim"};
  const part = () => { for (const id in PARTS) if (!$(id).classList.contains("sub-off")) return PARTS[id]; return ""; };
  function pick() {
    picker.hidden = !many(); if (!many()) return;
    const c = mine(), h = el("button", "mhead", face(c), c.name + (c.main ? " ★" : "")), list = el("div", "mlist"), p = part(); h.type = "button"; h.dataset.k = "for"; h.setAttribute("aria-label", "Change settings for: " + c.name); h.setAttribute("aria-expanded", String(open)); h.onclick = () => { open = !open; pick(); picker.querySelector(".mhead").focus(); }; list.hidden = !open;
    for (const x of all()) { const b = el("button", "wcopt", face(x), el("span", "", x.name), el("small", "", x.main ? "★ Main" : "")); b.type = "button"; b.setAttribute("aria-pressed", String(x.id === c.id)); b.onclick = () => { cur = x.id; open = false; delete S.desktop.of; renderDesk(); draw(true); picker.querySelector(".mhead").focus(); }; list.append(b); }
    if (p) { const b = el("button", "wcopt wcall", "Copy These to All Companions"); b.type = "button"; b.onclick = async () => { open = false; if (await act({op: "copy", id: c.id, part: p}) && (p !== "anim" || await act({op: "copy", id: c.id, part: "show"}))) { const s = el("span", "hint", "Copied to all of them."); s.setAttribute("role", "status"); picker.firstChild.append(s); setTimeout(() => s.remove(), 4000); } }; list.append(b); }
    picker.replaceChildren(el("div", "wcforl", el("b", "", "Change Settings For:"), el("div", "mdrop", h, list)));
  }
  window.companionPick = pick;
  document.addEventListener("click", (e) => { if (open && e.target.isConnected && !e.target.closest("#wcFor .mdrop")) { open = false; pick(); } });
  document.addEventListener("click", (e) => { if (down && e.target.isConnected && !e.target.closest(".wceyes") && !e.target.closest("[aria-expanded=true]")) { down = ""; mix = null; draw(true); } });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && down) { const k = down; down = ""; mix = null; draw(true); const h = [...box.querySelectorAll(".mhead")].find((x) => x.dataset.k === k); if (h) h.focus(); } });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && open) { open = false; pick(); picker.querySelector(".mhead").focus(); } });
})();
