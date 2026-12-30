// DeskBudai app: several bots on one profile. The drop-down under Bots at the top, the Bots tab, who answers
// (Sound), and choosing which bots something is for. Kept by the bridge (bots.rs). Runs after layout.js, before subtabs.js.
(() => {
  const el = elText;
  const COLOURS = {p: ["#8f7df2", "Violet"], g: ["#4cc38a", "Green"], o: ["#e0a13a", "Orange"], r: ["#ee7a9b", "Pink"], b: ["#4aa8e8", "Blue"], y: ["#e6cf4a", "Yellow"]};
  // plain letters in a colour of their own: not anybody's logo
  const AIS = {claude: ["Cl", "#b5532f"], chatgpt: ["Ch", "#0b7f63"], gemini: ["Ge", "#3f6fd6"], grok: ["Gr", "#5f6b7a"]};
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const line = (label, hint, ...n) => { const r = el("div", "line"), w = el("div", "what"); w.append(el("b", "", label)); if (hint) w.append(el("small", "", hint)); r.append(w, ...n); return r; };
  const sw = (label, on, f, off) => { const s = el("label", "switch"), i = el("input"); i.type = "checkbox"; i.checked = on; i.disabled = !!off; i.setAttribute("aria-label", label); i.onchange = () => f(i.checked); s.append(i, el("span")); return s; };
  const text = (label, v, f) => { const i = el("input"); i.type = "text"; i.maxLength = 24; i.value = v; i.setAttribute("aria-label", label); if (f) i.onchange = () => f(i.value); return i; };
  const seg = (label, opts, now, f) => { const g = el("div", "seg"); g.setAttribute("role", "group"); g.setAttribute("aria-label", label); for (const [v, t] of opts) { const b = el("button", "", t); b.type = "button"; b.setAttribute("aria-pressed", String(v === now)); b.onclick = () => f(v); g.append(b); } return g; };
  const pick = (label, opts, now, f) => { const s = el("select"); s.setAttribute("aria-label", label); for (const [v, t, off] of opts) { const o = new Option(t, v); o.disabled = !!off; s.append(o); } s.value = now; s.onchange = () => f(s.value); return s; };
  const face = (b, size) => { const f = el("span", "pface"); f.style.setProperty("--c", (COLOURS[b.colour] || COLOURS.p)[0]); f.style.setProperty("--s", size + "px"); const own = window.ownThumb && ownThumb(b.id); f.append(...(own ? [own] : [el("i"), el("i")])); return f; };
  const B = () => (S && S.bots) || {list: []}, all = () => B().list, open = () => all().filter((b) => !b.blocked), at = (id) => all().find((b) => b.id === id);
  const many = () => open().length > 1, sys = (b) => (b.live && b.live.settings && b.live.settings.sys) || {}, set = (b) => (b.live && b.live.settings) || {};
  const isNew = (b) => !b.main && !b.seen && !b.connected, say = (t) => { $("btErr").textContent = t || ""; };
  const going = {}, opened = new Set();
  let copied = "", menuSays = "", down = false;
  let cur = "main", tab = "look", adding = false, pct = null, busy = false;
  window.manyBots = many; window.botFace = face; window.botHow = (b) => how(b);
  /** Open one of them, at one of its tabs; or start adding one. */
  window.botOpen = (id, t) => { cur = id; adding = false; tab = t; if (window.subTab) subTab("bots", 0); showSection("bots"); draw(true); };
  window.botAdd = () => { if (window.subTab) subTab("bots", 0); showSection("bots"); adding = true; say(); draw(true); const r = $("btCard").querySelector("input"); if (r) r.focus(); };
  /** The bot whose look is being changed, or null when that isn't what's showing. */
  window.botLook = () => { const b = at(cur); return tab === "look" && !adding && b && !b.blocked && !isNew(b) ? b : null; };

  async function act(b) {
    say(); try { S.bots = await api("/api/bots", b); draw(); return true; } catch (e) { say(e.message.replace(/^./, (c) => c.toUpperCase()) + "."); draw(true); return false; }
  }
  const when = (t) => { const d = new Date(t * 1000), day = d.toDateString() === new Date().toDateString(); return (day ? "" : d.toLocaleDateString("en-GB", {day: "numeric", month: "short"}) + ", ") + d.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"}); };

  // ---- how it is: [state, words, bars of Wi-Fi]
  function how(b) {
    const r = sys(b).rssi, bars = !b.connected ? -1 : r == null ? 3 : r >= -60 ? 3 : r >= -72 ? 2 : r >= -80 ? 1 : 0;
    if (b.blocked) return ["off", "Blocked", -1];
    if (b.updating) return ["up", "Updating" + (pct ? ", " + pct + "%" : ""), Math.max(bars, 0)];
    if (isNew(b)) return ["off", "Not set up yet", -1];
    const g = going[b.id];
    if (g) { // asked to restart or switch off a moment ago: until its link ends, or it's back
      if (Date.now() - g.t > (g.off ? 15000 : 60000) || b.connected && b.live.link !== g.link || g.off && !b.connected) delete going[b.id];
      else return ["up", g.off ? "Switching off" : "Restarting", bars];
    }
    if (!b.connected) return ["off", b.seen ? "Away since " + when(b.seen) : "Not connected", -1];
    return bars < 2 ? ["weak", "Connected, weak signal", bars] : ["ok", "Connected", bars];
  }
  function wifi(n) {
    const arc = ["M8.5 15.6a5 5 0 017 0", "M5.3 12.2a9.6 9.6 0 0113.4 0", "M2.2 8.8a14 14 0 0119.6 0"].map((p, i) => '<path d="' + p + '" opacity="' + (i < n ? 1 : .25) + '"/>').join("");
    const s = el("span", "bwf"); s.innerHTML = '<svg viewBox="1 3.6 22 17.3" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" role="img" aria-label="' + (n < 0 ? "No Wi-Fi" : ["Very weak", "Weak", "Good", "Strong"][n] + " Wi-Fi") + '">' + arc + '<circle cx="12" cy="19.2" r="1.7" fill="currentColor" stroke="none" opacity="' + (n < 0 ? .25 : 1) + '"/>' + (n < 0 ? '<path d="M5 4.8l13.5 14.9"/>' : "") + "</svg>"; return s.firstChild;
  }
  // the battery stands up beside the Wi-Fi: how full it is, and a plug when it's on USB
  const svg = (cls, box, body, label) => { const s = el("span"); s.innerHTML = '<svg class="' + cls + '" viewBox="' + box + '" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" role="img" aria-label="' + label + '">' + body + "</svg>"; return s.firstChild; };
  const level = (b) => { const n = b.connected ? sys(b).battery : null; return typeof n === "number" ? Math.max(0, Math.min(100, Math.round(n))) : null; };
  function battery(n) { const h = 12 * n / 100; return svg("bbt" + (n <= 20 ? " low" : ""), "0 0 12 20", '<path d="M4.5 1.2h3" stroke-width="2.4"/><rect x="1" y="3.6" width="10" height="15.4" rx="2.4" stroke-width="1.8"/><rect x="3.2" y="' + (17 - h).toFixed(1) + '" width="5.6" height="' + h.toFixed(1) + '" rx=".8" fill="currentColor" stroke="none"/>', "Battery " + n + "%"); }
  const plug = () => svg("bpl", "0 0 18 20", '<path d="M6 1.5v5M12 1.5v5M3 6.5h12v3.2a6 6 0 01-12 0zM9 15.7v3"/>', "On USB power");
  const IC = {restart: '<path d="M4 4.5v5h5M4.6 9.5A8 8 0 1112 20a8 8 0 01-7.4-5"/>', off: '<path d="M12 3v8M6.6 6.6a7.6 7.6 0 1010.8 0"/>', copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 00-1-1H5a1 1 0 00-1 1v10a1 1 0 001 1h3"/>', done: '<path d="M5 12.5l4.5 4.5L19 7.5"/>'};
  const icon = (k) => { const s = svg("bic", "0 0 24 24", IC[k], ""); s.setAttribute("aria-hidden", "true"); return s; };
  function ai(b) { const p = b.ais[0], [l, c] = AIS[p] || AIS.claude, s = el("span", "bai", b.ai_name + (b.ais.length > 1 ? " +" + (b.ais.length - 1) : "")), k = el("i", "", l); k.style.background = c; k.setAttribute("aria-hidden", "true"); s.append(k); return s; }
  function title(b) { const t = el("b", "bnm"); t.append(el("span", "", b.room), el("i"), el("span", "bn", b.name)); return t; }

  // ---- the drop-down
  const box = $("conn").parentElement, menu = el("div"); menu.id = "botMenu"; menu.hidden = true; menu.setAttribute("role", "region"); menu.setAttribute("aria-label", "Bots");
  $("conn").after(menu);
  const show = (on) => { menu.hidden = !on; $("conn").setAttribute("aria-expanded", String(on)); if (on) drawMenu(); };
  $("conn").onclick = () => show(menu.hidden);
  document.addEventListener("click", (e) => { if (!menu.hidden && !e.target.closest("#conn, #botMenu") && e.target.isConnected) show(false); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !menu.hidden) { show(false); $("conn").focus(); } });
  const to = (id) => { show(false); if (id) (cur = id, adding = false, tab = "look"); showSection("bots"); if (window.subTab) subTab("bots", 0); draw(); };
  menu.addEventListener("pointerdown", () => { down = true; });
  for (const e of ["pointerup", "pointercancel"]) addEventListener(e, () => { if (down) setTimeout(() => { down = false; drawMenu(); }, 0); });
  /** What a row opens to: how it's doing, its addresses, and Restart and Power Down. */
  function more2(b) {
    const y = sys(b), here = b.connected, n = how(b)[2], out = el("div", "bmore"), tiles = el("div", "btl"), ids = el("div", "bids"), acts = el("div", "bfoot"), pc = level(b), off = !here || !set(b).uid || !!S.job || !!going[b.id];
    const tile = (name, v, more) => { const t = el("div"); t.append(el("small", "", name), el("b", "", v)); if (more) t.append(more); tiles.append(t); };
    const bars = el("span", "bbars"); for (let i = 0; i < 4; i++) bars.append(el("i", i <= n ? "on" : ""));
    tile("Wi-Fi", !here || y.rssi == null ? "–" : ["Very Weak", "Weak", "Good", "Strong"][n] || "–", here && y.rssi != null ? bars : null);
    const track = el("span", "btr" + (pc != null && pc <= 20 ? " low" : "")); track.append(el("i")); track.firstChild.style.width = (pc || 0) + "%";
    tile("Battery", pc != null ? pc + "%" : here && y.usb != null ? "None" : "–", pc != null ? track : here && y.usb ? el("small", "", "On USB power") : null);
    tile("On For", here && y.uptime ? String(y.uptime).replace(/^0h /, "") : "–");
    const id = (name, v, none) => { const r = el("div"); r.append(el("small", "", name), el("b", v ? "" : "no", v || none)); if (v) { const c = el("button"), k = b.id + name; c.type = "button"; c.dataset.k = "copy" + k; c.title = "Copy"; c.setAttribute("aria-label", copied === k ? "Copied" : "Copy the " + name); c.append(icon(copied === k ? "done" : "copy"));
      c.onclick = () => navigator.clipboard.writeText(v).then(() => { copied = k; drawMenu(); setTimeout(() => { if (copied === k) { copied = ""; drawMenu(); } }, 1500); }).catch(() => { menuSays = "Windows didn't let it be copied."; drawMenu(); }); r.append(c); } ids.append(r); };
    id("IP Address", here && b.live.peer, "Not on the network"); id("Unique ID", b.uid, here ? "Needs the new firmware" : "Not known yet");
    const act2 = (label, op, ask, cls, no) => { const x = btn(label, async () => {
      if (!confirm(ask)) return;
      const g = {off: op === "off", t: Date.now(), link: b.live && b.live.link}; menuSays = "";
      try { S.bots = await api("/api/bots", {op, id: b.id}); going[b.id] = g; setTimeout(draw, g.off ? 15500 : 60500); } catch (e) { menuSays = e.message.replace(/^./, (c) => c.toUpperCase()) + "."; }
      draw(); }, cls); x.dataset.k = op + b.id; x.prepend(icon(op)); x.disabled = off || !!no; x.title = no || (!here ? "It isn't connected" : !set(b).uid ? "It needs the new firmware first" : ""); acts.append(x); };
    act2("Restart", "restart", "Restart the " + b.room + " bot?\n\nIt keeps all its settings, and is back in under a minute.", "");
    act2("Power Down", "off", "Power down the " + b.room + " bot?\n\nTo switch it on again, press the power button on the bot. While it's on a USB cable it may stay on.", "danger", here && set(b).parts && set(b).parts.power !== true ? "This board can't switch itself off" : "");
    out.append(tiles, ids, acts); return out;
  }
  function drawMenu() {
    if (menu.hidden || down) return; // (not under a finger: the press would be lost)
    const at0 = menu.contains(document.activeElement) && document.activeElement.dataset.k, top = menu.scrollTop;
    menu.textContent = "";
    for (const b of all()) {
      const box = el("div", "brow"), r = el("button", "bgo"), more = el("button", "bdn"), w = el("span", "pn"), [k, t, n] = how(b), st = el("small", "bst " + k, t), right = el("span", "brt"), marks = el("span", "bmk"), is = opened.has(b.id); r.type = more.type = "button"; r.dataset.k = "go" + b.id;
      more.dataset.k = "more" + b.id; more.setAttribute("aria-expanded", String(is)); more.setAttribute("aria-label", "More about the " + b.room + " bot"); more.onclick = () => { is ? opened.delete(b.id) : opened.add(b.id); menuSays = ""; drawMenu(); };
      marks.append(wifi(n)); if (level(b) != null) marks.append(battery(level(b))); if (b.connected && sys(b).usb === true) marks.append(plug()); st.append(marks); w.append(title(b), st); right.append(ai(b), el("small", b.behind ? "old" : "", b.version || "–")); r.append(face(b, 42), w, right); r.onclick = () => to(b.id); box.append(r, more); menu.append(box); if (is) menu.append(more2(b));
    }
    const f = el("div", "bfoot"), u = btn("Update All", () => act({op: "update"})); u.disabled = !!S.job || !all().some((b) => b.behind && b.connected); u.title = u.disabled ? "Nothing that's connected needs an update" : "One at a time"; f.append(btn("Manage Bots", () => to()), u); if (menuSays) { const e = el("p", "err", menuSays); e.setAttribute("role", "alert"); menu.append(e); } menu.append(f);
    menu.scrollTop = top; if (at0) { const e = [...menu.querySelectorAll("[data-k]")].find((x) => x.dataset.k === at0); if (e) e.focus({preventScroll: true}); }
  }
  function bar() {
    const l = open(), n = l.filter((b) => b.connected).length, more = l.length > 1;
    $("conn").firstElementChild.textContent = more ? "Bots" : "Bot Status";
    if (more) { $("connText").textContent = n + " of " + l.length + " Connected"; $("conn").querySelector(".dot").className = "dot " + (n ? "on" : "off"); }
    const old = l.filter((b) => b.connected && b.behind);
    if (more && n) { $("connBot").textContent = old.length ? old.length + " Behind" : B().want || $("connBot").textContent; $("connBotAt").firstElementChild.textContent = "All Bots"; $("connBotAt").classList.toggle("apart", !!old.length); $("connBotAt").title = old.length ? old.map((b) => b.room).join(", ") + ": see Bots." : ""; }
    else $("connBotAt").firstElementChild.textContent = "Bot";
    $("conn").title = "Your bots, and how each one is";
  }

  // ---- the page
  function head() {
    const h = $("btHead"), l = open(), away = l.filter((b) => !b.connected), old = l.filter((b) => b.behind), bad = l.filter((b) => b.connected && !b.live.sealed);
    h.textContent = ""; h.hidden = l.length < 2; if (h.hidden) return;
    const part = (t, s, cls) => { const p = el("div"); p.append(el("b", cls || "", t), el("small", "", s)); return p; }, rooms = (x) => x.map((b) => b.room).join(", ");
    h.append(part(l.length - away.length + " of " + l.length + " Connected", away.length ? "Not here: " + rooms(away) : "Every bot is here"),
      part(old.length ? old.length + (old.length === 1 ? " Update Waiting" : " Updates Waiting") : "All Up to Date", old.length ? rooms(old) : "On " + (B().want || "the same version")),
      bad.length ? part("Not Encrypted", rooms(bad), "bad") : part("All Secure", "Encrypted, each with its own key", "good"));
    const u = btn("Update All", () => act({op: "update"})); u.disabled = !!S.job || !old.some((b) => b.connected); h.append(u);
  }
  function details(b) {
    const out = [], top = el("div", "ptop"), w = el("div", "pn"), s = how(b); w.append(el("h2", "", b.room), el("small", "", [b.name, s[1].toLowerCase(), b.version && "version " + b.version].filter(Boolean).join(", ")));
    top.append(face(b, 72), w); if (b.connected) { const f = btn("Find It", () => act({op: "find", id: b.id})); f.title = "It makes a sound, winks and says its room"; top.append(f); } out.push(top);
    if (b.blocked || isNew(b)) return out.concat(setup(b));
    const tabs = el("div", "chips btabs"); for (const [k, t] of [["look", "Look"], ["set", "Settings"], ["health", "Health"], ["sec", "Security"]]) { const x = el("button", "chip", t); x.type = "button"; x.setAttribute("aria-pressed", String(tab === k)); x.onclick = () => { tab = k; draw(true); }; tabs.append(x); } out.push(tabs);
    return out.concat(tab === "health" ? health(b) : tab === "sec" ? security(b) : tab === "look" ? looks(b) : settings(b));
  }
  const no = {screen: "It has no screen.", touch: "It needs a touch screen.", mic: "It has no microphone.", speaker: "It has no speaker."};
  /** What it's called and how its face looks. */
  function looks(b) {
    if (window.faceEditing && faceEditing()) return facesFor();
    const v = set(b), change = (k) => (x) => act({op: "set", id: b.id, [k]: x}), screen = b.parts.screen.has, tag = (k, l) => { l.dataset.view = k; return l; }, off = !b.connected || !screen, why = !screen ? no.screen : b.connected ? "" : "When it's connected";
    const put = (x) => api("/api/device", {bot: b.id, ...x}).then(() => { Object.assign(v, x); if (b.main && dev) Object.assign(dev, x); draw(true); drawPreview(); }).catch((e) => say(e.message));
    const eyes = el("div", "swatches"), now = v.eye == null ? -1 : v.eye; eyes.setAttribute("role", "group"); eyes.setAttribute("aria-label", "Eye colour");
    for (const [rgb, name] of EYES) { const x = el("button", "swatch" + (rgb < 0 ? " def" : "")); x.type = "button"; x.disabled = off; if (rgb >= 0) x.style.background = hex(rgb); x.title = name; x.setAttribute("aria-label", name); x.setAttribute("aria-pressed", String(!off && nearEye(now, rgb))); x.onclick = () => put({eye: rgb}); eyes.append(x); }
    const mine = window.ownFaceName && ownFaceName(b.id), style = pick("Eye Style", [...STYLES.map(([t, n]) => [n, t]), ...(mine ? [["own", mine + " (Yours)"]] : [])], mine ? "own" : v.theme == null ? 2 : v.theme, (n) => { if (n !== "own") put({theme: +n}).then(() => mine && facesOff(b.id)); }); style.disabled = off;
    const out = [tag("rooms", line("Room", "", text("Room", b.room, change("room")))),
      tag("rooms", line("Nickname", b.main ? "What it calls itself, here and on the Companion" : "What it calls itself, and answers to", text("Nickname", b.name, b.main ? (n) => { queueSave({name: n.trim()}, 0); setTimeout(() => load(true).catch(() => {}), 500); } : change("name")))),
      line("Eye Colour", why || (mine ? "For the built-in eyes: a face of your own keeps its colours" : ""), eyes), line("Eye Style", why, style), ...(screen && window.facesFor ? facesFor() : [])];
    const rest = open().filter((x) => x.id !== b.id && x.connected && x.parts.screen.has), away = open().filter((x) => x.id !== b.id && !x.connected);
    if (many()) { const all1 = btn("Copy to All", async () => { say(); all1.disabled = true; try { for (const x of rest) { await api("/api/device", {bot: x.id, theme: v.theme, eye: now}); Object.assign(set(x), {theme: v.theme, eye: now}); if (x.main && dev) Object.assign(dev, {theme: v.theme, eye: now}); } if (window.facesCopy) await facesCopy(b.id, rest.map((x) => x.id)); setSaved("ok", "Copied"); } catch (e) { say(e.message); } draw(true); }); all1.disabled = off || !rest.length;
      out.push(line("Use This Look on Every Bot", "Its eye colour and style" + (mine ? ", and " + mine : "") + (away.length ? ". Not " + away.map((x) => x.room).join(", ") + ", which can't be reached now." : ""), all1)); }
    out.push(el("h3", "", "Also in This Tab"));
    for (const [t, hint, page, n] of [["Screen and Sleep", "Brightness and when it sleeps", "appearance", 1], ["Idle Animations", "What it does by itself", "appearance", 2], ["Celebrations", "Confetti for things that go well", "appearance", 3], ["Motion and Touch", "When it's moved, tapped or held", "appearance", 4]]) { const x = btn("Open", () => { subTab(page, n); showSection(page); }); x.setAttribute("aria-label", "Open " + t); out.push(line(t, hint, x)); }
    return out;
  }
  function settings(b) {
    const v = set(b), has = (p) => b.parts[p].has, change = (k) => (x) => act({op: "set", id: b.id, [k]: x});
    const dev1 = (x) => api("/api/device", {bot: b.id, ...x}).then(() => { Object.assign(v, x); if (b.main && dev) Object.assign(dev, x); }).catch((e) => say(e.message));
    const range = (label, k, need) => { const i = el("input"); i.type = "range"; i.min = k === "brightness" ? 5 : 0; i.max = 100; i.value = v[k] == null ? 50 : v[k]; i.disabled = !b.connected || !has(need); i.setAttribute("aria-label", label); i.onchange = () => dev1({[k]: +i.value}); return line(label, !has(need) ? no[need] : b.connected ? "" : "When it's connected", i); };
    const dots = el("div", "pdots"); dots.setAttribute("role", "group"); dots.setAttribute("aria-label", "Colour"); for (const [k, [c, n]] of Object.entries(COLOURS)) { const x = el("button"); x.type = "button"; x.style.background = c; x.title = n; x.setAttribute("aria-label", n); x.setAttribute("aria-pressed", String(b.colour === k)); x.onclick = () => act({op: "set", id: b.id, colour: k}); dots.append(x); }
    const tag = (k, l) => { l.dataset.view = k; return l; };
    const out = [line("Colour", "", dots), tag("aieach", line(b.ais.length > 1 ? "AIs" : "AI", b.main ? "What answers on this bot and the Companion. With two or more, each answers." : "What answers on this bot. With two or more, each answers. It has a conversation of its own.", aiDrop(b, "set"))),
      range("Volume", "volume", "speaker"), range("Brightness", "brightness", "screen"),
      line("Listen for the Wake Word", has("mic") ? many() ? "When several hear you, one answers" + (document.body.classList.contains("no-who") ? "." : ": see Sound, Names and Voices.") : "" : no.mic, sw("Listen for the wake word", !!v.wake_word && has("mic"), (on) => dev1({wake_word: on}), !b.connected || !has("mic")))];
    if (many()) out.push(line("Timers and Alarms", "Ones set in another room", seg("Timers and alarms from another room", [[false, "Not Here"], [true, "Ring Here Too"]], b.ring, change("ring"))));
    out.push(line("Now Playing", has("screen") ? "What's on, with buttons to change it" : no.screen, sw("Now Playing", b.playing && has("screen"), change("playing"), !has("screen"))));
    if (!b.main) out.push(line("Remove This Bot", "It stops answering to this profile.", btn("Remove", () => { if (confirm("Remove the " + b.room + " bot?\n\nIts key stops working at once. What was only for it shows on every bot instead.")) { act({op: "remove", id: b.id}); cur = "main"; } }, "danger")));
    return out;
  }
  /** What it can do, by the parts it has. Only a part that couldn't be found is a question. */
  function able(b) {
    const p = b.parts, has = (...l) => l.every((x) => p[x].has), out = [el("h3", "", "What It Can Do")], g = el("ul", "bcan");
    for (const [t, on] of [["Hear you, and its wake word", has("mic")], ["Talk, and play sounds", has("speaker")], ["Eyes, pages and animations", has("screen")], ["Buttons, and Allow or Deny", has("screen", "touch")], ["Notice being picked up or shaken", has("motion")], ["Say how its battery is", has("power")]]) { const l = el("li", on ? "" : "no", t); l.prepend(el("i", "", on ? "✓" : "×")); l.append(el("small", "", on ? "Available" : "Not Available")); g.append(l); }
    out.push(g); if (!b.connected || !set(b).parts) return out;
    const NAMES = {screen: "a Screen", touch: "a Touch Screen", mic: "a Microphone", speaker: "a Speaker", motion: "a Motion Sensor", power: "a Power Chip"};
    for (const k in NAMES) if (!p[k].found && !p[k].never) out.push(line("Does It Have " + NAMES[k] + "?", set(b).parts[k] === "maybe" ? "This board can't tell whether one is wired up." : "It couldn't be found when the bot started.", seg("Does it have " + NAMES[k].toLowerCase(), [[true, "Yes"], [false, "No"]], p[k].has, (on) => act({op: "has", id: b.id, part: k, on}))));
    return out;
  }
  function health(b) {
    const y = sys(b), g = el("div", "btiles"), t = (n, v) => { const d = el("div"); d.append(el("small", "", n), el("b", "", v)); g.append(d); }, pc = (n) => n == null ? "–" : n + "%", q = B().quiet;
    t("Wi-Fi", b.connected ? y.rssi == null ? "–" : ["Very Weak", "Weak", "Good", "Strong"][how(b)[2]] : "–"); t("Processor", b.connected ? pc(y.cpu) : "–"); t("Memory", b.connected ? pc(y.ram_pct) : "–"); t("Screen", !b.parts.screen.has ? "None" : b.connected && y.fps ? y.fps + " fps" : "–");
    const time = (i) => { const e = el("input"); e.type = "time"; e.value = (q || ["22:00", "07:00"])[i]; e.disabled = !q || !B().auto; e.setAttribute("aria-label", i ? "Until" : "From"); e.onchange = () => { if (e.value) act({op: "updates", quiet: i ? [q[0], e.value] : [e.value, q[1]]}); }; return e; };
    const all = S.quiet && S.quiet.on && S.quiet.updates; // (one timetable for everything is used instead)
    const hours = all ? el("div", "bhours", "Not in Quiet Hours, " + S.quiet.from + " to " + S.quiet.until + " (set under Organiser)") : el("div", "bhours"); if (!all) hours.append(time(0), el("span", "", "and"), time(1), sw("Quiet hours", !!q, (on) => act({op: "updates", quiet: on && ["22:00", "07:00"]}), !B().auto));
    const out = [g, line("Dropped Connections", "In the last 7 days", el("b", "", String(b.drops))), line(b.connected ? "Connected Since" : "Last Seen", "", el("b", "", b.connected ? when(Date.now() / 1000 - b.live.for) : b.seen ? when(b.seen) : "–"))];
    if (b.failed) out.push(el("p", "pwarn", "The last update didn't take on this bot, so it isn't tried again by itself. Update All tries once more."));
    out.push(line("Update by Itself", "Every bot, one at a time. The next waits until this one is back and working.", sw("Update by itself", B().auto, (on) => act({op: "updates", auto: on}))), line("Not Between", "So nothing restarts while you're asleep", hours),
      line("Tell Me if It Goes Missing", "After 10 minutes, on the PC and your other bots", sw("Tell me if it goes missing", b.missing, (on) => act({op: "set", id: b.id, missing: on}))));
    return out.concat(able(b));
  }
  function security(b) {
    const ok = b.connected && b.live.sealed, tick = (label, hint, k, off) => line(label, off || hint, sw(label, b[k] && !off, (on) => act({op: "set", id: b.id, [k]: on}), !!off));
    const out = [line("Link", ok ? "Nobody else on your network can read it." : b.connected ? "This one isn't encrypted." : "It's encrypted whenever the bot is connected.", el("b", ok ? "good" : b.connected ? "bad" : "", ok ? "Encrypted" : b.connected ? "Not Encrypted" : "Not Connected")),
      line("Its Own Key", b.main ? "The first bot's is with the Wi-Fi details." : "Changing it leaves the others alone. If somebody may have copied it, block this bot instead, then set it up again over USB.", b.main ? btn("Open Setup and Connection", () => { showSection("device"); subTab("device", 4); }) : btn("Make a New Key", () => { if (b.connected || confirm("The " + b.room + " bot isn't connected, so it will need the USB cable to get its new key. Carry on?")) act({op: "key", id: b.id}); })),
      tick("Buttons That Change the PC", "Such as Lock, or opening apps, by touch or by voice", "pc"), tick("Answer Allow or Deny", "For Claude Code and Codex. Best left to the bot on your desk.", "permit", b.parts.screen.has && b.parts.touch.has ? "" : no.touch), tick("Show Private Things", "Notes, calendar, reminders and your conversation", "private")];
    if (!b.main) out.push(line("Lost or Given Away?", "Its key stops working at once.", btn("Block This Bot", () => { if (confirm("Block the " + b.room + " bot?\n\nIt can't connect again until you give it a new key over USB.")) act({op: "block", id: b.id}); }, "danger")));
    return out;
  }
  const kind = (id) => (B().boards.find((x) => x.id === id) || {name: id}).name;
  // a new one, or one that was blocked: over the cable, with a key of its own
  function setup(b) {
    const doing = S.job === "addbot", go = btn(doing ? "Setting It Up…" : "Set It Up Over USB", async () => { if (b.blocked && !await act({op: "key", id: b.id})) return; act({op: "usb", id: b.id}); }, "primary"), steps = el("ol", "bsteps"); go.disabled = !!S.job;
    for (const t of ["Unplug any other bot from this PC, so there's only one on a cable.", "Plug the " + (b.blocked ? "" : "new ") + "bot into this PC with a USB cable that carries data.", "Press Set It Up. It gets its firmware, your Wi-Fi details and a key of its own, in a few minutes."]) steps.append(el("li", "", t));
    if (b.differs && !doing) {
      // it says it's something else: which is right?
      const is = B().boards.find((x) => x.name === b.differs), box = el("div", "toolbar"), use = async (more) => { if (b.blocked && !await act({op: "key", id: b.id})) return; act({op: "usb", id: b.id, ...more}); };
      if (is) box.append(btn("Use " + is.name, () => use({board: is.id}), "primary"));
      box.append(btn("It's Really " + kind(b.board), () => { if (confirm("Put the firmware for " + kind(b.board) + " on it?\n\nOnly do this if you can see that's the board you have: the wrong firmware won't work on it.")) use({sure: b.differs}); }, "danger"), btn("Remove", () => { act({op: "remove", id: b.id}); cur = "main"; }));
      return [el("p", "pwarn", "You chose " + kind(b.board) + ", but the bot on the cable says it's " + b.differs + ". Nothing was changed. Look at the board, then choose which it is."), box];
    }
    const foot = el("div", "toolbar"); foot.append(go, btn("Remove", () => { act({op: "remove", id: b.id}); cur = "main"; }));
    return [el("p", b.blocked ? "pwarn" : "hint", b.blocked ? "This bot is blocked: its old key doesn't work. Setting it up again gives it a new one." : "It gets the firmware for this board: " + kind(b.board) + ". If that's not what you're plugging in, remove it here and add it again."), steps, foot];
  }
  function fresh() {
    const f = el("form", "pnew"), room = text("Room", ""), name = text("Nickname", ""), foot = el("div", "toolbar"), add = btn("Add Bot", null, "primary"), board = el("select"); board.setAttribute("aria-label", "Board"); board.required = true; board.append(new Option("Choose One", "")); for (const x of B().boards) board.append(new Option(x.name, x.id)); room.placeholder = "Kitchen"; name.placeholder = "Pebble"; add.type = "submit";
    foot.append(add, btn("Cancel", () => { adding = false; say(); draw(true); })); f.append(el("h2", "", "Add a Bot"), line("Room", "Where it lives", room), line("Nickname", "What it calls itself. You can say \"Hey\" and this name.", name), line("Board", "The kind of board it's made with. The app can't tell, so choose the right one.", board), el("p", "hint", "It gets its own settings and its own key. It can't answer Allow or Deny unless you say so."), foot);
    f.onsubmit = async (e) => { e.preventDefault(); const was = new Set(all().map((b) => b.id)); if (await act({op: "add", room: room.value, name: name.value, board: board.value})) { adding = false; cur = (all().find((b) => !was.has(b.id)) || {id: "main"}).id; draw(true); } };
    return [f];
  }
  // ---- drop-downs with tick boxes (one is open at a time, and stays open while the page redraws)
  let dropOpen = "";
  function drop(key, label, shown, opts) {
    const d = el("div", "mdrop"), h = el("button", "mhead", shown), list = el("div", "mlist"); h.type = "button"; h.setAttribute("aria-label", label + ": " + shown); h.setAttribute("aria-expanded", String(dropOpen === key)); h.dataset.k = key; list.hidden = dropOpen !== key; list.setAttribute("role", "group"); list.setAttribute("aria-label", label);
    h.onclick = () => { dropOpen = dropOpen === key ? "" : key; draw(true); };
    for (const [t, on, press, cls, badge, note, fixed] of opts) { const l = el("label", "mo " + (cls || "")), i = el("input"); i.type = "checkbox"; i.checked = on; i.disabled = !!fixed; if (fixed) { i.className = "locked"; l.title = fixed; i.setAttribute("aria-description", fixed); } i.dataset.k = key + t; i.onchange = press; l.append(i); if (badge) l.append(badge); l.append(el("span", "", t)); if (note) l.append(el("small", "", note)); list.append(l); }
    d.append(h, list); return d;
  }
  /** Which AIs answer on this bot: each that could be, whether it's ticked, and whether that can change. */
  function aiTicks(b, save) {
    const usual = S.ai.platform, own = b.picks.includes("") || b.main;
    const can = Object.keys(S.ai.info).filter((p) => S.ask.connected.includes(p) || b.ais.includes(p) || p === usual).sort((x, y) => (y === usual) - (x === usual));
    const send = (l) => { const ais = l.map((p) => p === usual && (own || !b.ais.includes(p)) ? "" : p); return save ? save(ais) : act({op: "set", id: b.id, ais}); };
    return can.map((p) => ({p, on: b.ais.includes(p), press: () => send(toggled(b.ais, p)), first: p === b.ais[0], fixed: b.main && p === usual || b.ais.length === 1 && b.ais[0] === p, why: b.main && p === usual ? "Locked: your usual AI always answers on the main bot" : "Locked: at least one AI has to answer. Tick another first", all: () => send(b.ais.length === can.length ? [b.ais[0]] : b.ais.concat(can.filter((x) => !b.ais.includes(x))))}));
  }
  window.aiTicks = aiTicks;
  /** The same as a drop-down. */
  function aiDrop(b, where, save) {
    const usual = S.ai.platform, name = (p) => S.ai.info[p].name, key = "ai" + where + b.id, own = b.picks.includes("") || b.main, can = aiTicks(b, save);
    const opts = can.length < 2 ? [] : [["Select All", b.ais.length === can.length, can[0].all, "all"]];
    for (const {p, on, press, first, fixed, why} of can) opts.push([p === usual && !b.main ? "The Usual (" + name(p) + ")" : name(p), on, press, "", aiBadge(p, 22), first ? "Goes first" : "", fixed && why]);
    const d = drop(key, save ? "AIs " + b.room + " uses" : "AIs on the " + b.room + " bot", b.ais.map(name).join(", ") + (b.ais.length === 1 && own ? " (The Usual)" : ""), opts), h = d.firstChild, marks = el("span", "aim");
    marks.append(...b.ais.map((p) => aiBadge(p, 22)));
    // a Companion's card is narrow, so it has the one's name, or how many there are beside their marks
    const short = where === "wc" ? b.ais.length > 1 ? b.ais.length + " AIs" : name(b.ais[0] || usual) : h.textContent;
    h.textContent = ""; h.append(marks, el("span", "mname", short));
    const done = btn("Done", () => { dropOpen = ""; draw(true); }, "primary"), f = el("div", "aidone"); f.append(done); d.lastChild.append(f);
    return d;
  }
  window.aiDrop = aiDrop;
  document.addEventListener("click", (e) => { if (dropOpen && e.target.isConnected && !e.target.closest(".mdrop")) { dropOpen = ""; draw(true); } });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && dropOpen) { const k = dropOpen; dropOpen = ""; draw(true); const h = document.querySelector('.mhead[data-k="' + k + '"]'); if (h) h.focus(); } });
  const DESK = ["desk", "Windows Companion"];
  const named = (ids, among) => { const n = among.filter(([id]) => ids.includes(id)).map((x) => x[1]); return n.length > 2 ? n.length + " Chosen: " + n.slice(0, 3).join(", ") + (n.length > 3 ? "\u2026" : "") : n.join(", "); };
  const toggled = (l, id) => l.includes(id) ? l.filter((x) => x !== id) : l.concat(id);
  /** Rebuild a card only when what it shows has changed, and keep the keyboard where it was. */
  function redraw(c, sig, force, build) {
    if (!force && c.dataset.for === sig) return;
    const k = c.contains(document.activeElement) ? document.activeElement.dataset.k : null;
    c.dataset.for = sig; c.textContent = ""; build();
    const at2 = k && [...c.querySelectorAll("[data-k]")].find((x) => x.dataset.k === k); if (at2) at2.focus();
  }
  const row = (label, hint, n) => { if (n.tagName === "SELECT") { const d = el("div", "mdrop"); d.append(n); n = d; } const r = line(label, hint, n); r.classList.add("mr"); return r; };

  /** Where new lists and notes go. */
  function usual(force) {
    const c = $("btUsual"); c.hidden = !many(); if (c.hidden) return;
    const rooms = open().map((b) => [b.id, b.label || b.room]), u = B().usual || {};
    redraw(c, JSON.stringify([rooms, u, dropOpen]), force, () => {
      c.append(el("h2", "", "Where New Ones Go"), el("p", "hint", "Each list and note can be moved to other bots where you made it.", el("span", "ifalerts", " Reminders and alarms are on the Alerts page.")));
      for (const [k, t] of [["list", "Lists"], ["note", "Notes"]]) {
        const now = (u[k] || []).filter((id) => rooms.some((r) => r[0] === id)), set = (l) => act({op: "usual", kind: k, bots: l.length === rooms.length ? [] : l});
        c.append(row(t, "", drop("u" + k, t, named(now, rooms) || "Every Bot", [["Every Bot", !now.length, () => set([]), "all"], ...rooms.map(([id, room]) => [room, now.includes(id), () => set(toggled(now, id))])])));
      }
    });
  }

  // ---- Alerts: which bot tells you
  const KINDS = [["remind", "Reminders", "Where reminders and events go."], ["alarm", "Alarms and Timers", "A timer you ask a bot for also rings on that bot."], ["task", "Finished Tasks", "When a task you were waiting for is done."], ["deadline", "Deadlines", "Lists, notes and stickies with a time set."]];
  function alerts(force) {
    const c = $("btAlertsAt"), a = B().alerts; if (!a) return;
    const rooms = open().map((b) => [b.id, b.label || b.room]), where = [...rooms, DESK], main = (where.find((r) => r[0] === a.main) || ["", "Every Bot"])[1];
    $("btAlertsPill").textContent = !many() ? "One Bot" : a.follow ? "Follow Me" : "Default: " + main;
    if (c.contains(document.activeElement) && document.activeElement.tagName === "SELECT") return;
    redraw(c, JSON.stringify([rooms, a, dropOpen]), force, () => {
      if (!many()) { c.append(el("p", "hint", "Add a second bot and you can choose which one tells you things.")); return; }
      const send = (x) => act({op: "alerts", ...x}), one = pick("Default Bot", [["", "Every Bot"], ...where], where.some((r) => r[0] === a.main) ? a.main : "", (m) => send({main: m})); one.dataset.k = "main";
      c.append(row("Default Bot", "Every alert goes here, unless you send it somewhere else below.", one));
      for (const [k, t, hint] of KINDS) {
        const own = a.kinds[k], now = (own || []).filter((id) => where.some((r) => r[0] === id)), set = (l) => send({kind: k, bots: l});
        const shown = !own ? "Default Bot (" + main + ")" : named(now, where) || "Every Bot";
        c.append(row(t, hint, drop("a" + k, t, shown, [["Default Bot (" + main + ")", !own, () => set(null), "all"], ["Every Bot", !!own && !now.length, () => set([]), "all"], ...where.map(([id, room]) => [room, now.includes(id), () => { const l = toggled(now, id); set(l.length ? l : null); }])])));
      }
      c.append(row("Follow Me", "Send alerts to the bot you used last (spoke to, touched or tapped), instead of the choices above.", sw("Follow me", a.follow, (on) => send({follow: on}))));
      if (a.follow) {
        const names = KINDS.map((x) => [x[0], x[1]]);
        c.append(row("Which Alerts Follow You", "Tick as many as you like.", drop("follows", "Which alerts follow you", a.follows.length === names.length ? "All of Them" : named(a.follows, names) || "None", names.map(([k, t]) => [t, a.follows.includes(k), () => send({follows: toggled(a.follows, k)})]))));
        const q = pick("If you have not used a bot for", [[30, "30 Minutes"], [120, "2 Hours"], [480, "8 Hours"], [0, "Never"]].map(([v, t]) => [String(v), t]), String(a.quiet), (v) => send({quiet: +v})); q.dataset.k = "quiet";
        c.append(row("If You Have Not Used a Bot For", "After this long, alerts go back to the choices above.", q));
      }
      c.append(el("p", "hint", "If you give one reminder or alarm its own rooms, it only goes to those rooms."));
    });
  }
  // ---- Idle Screens: what each bot goes back to
  const AFTER = [[30, "30 Seconds"], [60, "1 Minute"], [120, "2 Minutes"], [300, "5 Minutes"], [600, "10 Minutes"], [1800, "30 Minutes"]];
  window.botRoomList = () => many() ? open().map((b) => [b.id, b.label || b.room]) : [];
  window.idleSet = () => many() && (B().idle.each || B().idle.page !== "face" || open().some((b) => S.bot_pages[b.id] && S.bot_pages[b.id].own_pages));
  /** The same as `pick`, with its choices in groups: [label, choices], and no label for the first few. */
  const picks = (label, groups, now, f) => { const s = pick(label, [], "", f); for (const [g, opts] of groups) { let to = s; if (g) { to = document.createElement("optgroup"); to.label = g; s.append(to); } for (const [v, t] of opts) to.append(new Option(t, v)); } s.value = now; if (!s.value) s.value = "face"; return s; };
  let asked = false;
  function idle(force) {
    const each = B().idle.each, at2 = $("btIdleAt"), l = open(), a = document.activeElement;
    document.body.classList.toggle("one-bot", !many());
    if (!many() && document.body.dataset.tab === "bots" && window.subTab && subNow("bots") === 1) subTab("bots", 0);
    if (betaTab !== "bots" || !many() || !force && at2.contains(a) && a.tagName === "SELECT") return;
    const send = (x) => act({op: "idle", ...x});
    redraw($("btIdleEach"), String(each), force, () => { for (const [v, t] of [[false, "All the Same"], [true, "Each Its Own"]]) { const b = el("button", "", t); b.type = "button"; b.dataset.k = "each" + v; b.setAttribute("aria-pressed", String(v === each)); b.onclick = () => send({each: v}); $("btIdleEach").append(b); } });
    // (the PC's figures are otherwise only fetched on Home and Pages and Buttons)
    if (!asked && !pcNow) { asked = true; api("/api/own-use?pc=1").then((r) => { pcNow = r; idle(); }).catch(() => { asked = false; }); }
    redraw(at2, JSON.stringify([each, !!pcNow, B().idle, l.map((b) => [b.id, b.room, b.name, b.colour, b.idle, b.parts.screen.has, set(b).theme, set(b).eye]), S.pages, S.layout, S.bot_pages]), force, () => {
      for (const b of l) {
        const c = el("div", "card"), n = el("div", "idn"), dot = el("i"); dot.style.setProperty("--c", (COLOURS[b.colour] || COLOURS.p)[0]); n.append(dot, el("b", "", b.room), el("small", "", b.name)); c.append(n); at2.append(c);
        if (!b.parts.screen.has) { c.append(el("p", "hint", no.screen)); continue; }
        // all the same: chosen among the pages they share, on whichever card it's done
        const src = each ? pagesOf(b.id) : S, now = each ? b.idle : B().idle, name = (id) => { const p = id[0] === "p" && src.pages[+id.slice(1)]; return !p ? pageName(id) : / buttons$/i.test(p.title) ? p.title : p.title + " Buttons"; };
        const ids = src.layout.order.filter((id) => id !== "settings" && !(id[0] === "p" && (src.pages[+id.slice(1)] || {}).show_in === "keyboard")), cv = el("canvas"), shown = ids.includes(now.page) ? now.page : "face"; cv.width = cv.height = 480;
        cv.setAttribute("role", "img"); cv.setAttribute("aria-label", "The " + b.room + " bot's idle screen: " + (now.page === "turns" ? "every page in turn" : shown === "face" ? "the face" : name(shown))); drawPageOf(cv.getContext("2d"), shown, src, b.live && set(b).t === "settings" ? set(b) : dev, b.id);
        const field = (label, s, k) => { const w = el("label"), d = el("div", "mdrop"); s.setAttribute("aria-label", label + ", " + b.room); s.dataset.k = k + b.id; d.append(s); w.append(el("span", "", label), d); c.append(w); };
        const page = picks("Idle Screen", [["", [["face", "The Face"]]], ["Pages", ids.map((id) => [id, name(id)])], ["Changes by Itself", [["turns", "Take Turns (Every Page)"]]]], now.page, (v) => send({id: b.id, page: v}));
        const times = AFTER.some((x) => x[0] === now.after) || !now.after ? AFTER : AFTER.concat([[now.after, now.after + " Seconds"]]).sort((x, y) => x[0] - y[0]);
        const after = pick("Return to Idle Screen After", [...times.map(([v, t]) => [v, t + " Without a Touch"]), [0, "Never"]], now.after, (v) => send({id: b.id, after: +v}));
        c.append(cv); field("Idle Screen", page, "ip"); field("Return to Idle Screen After", after, "ia");
        const own = pagesOf(b.id) !== S, go = el("button", "idl", own ? "Change Its Own Pages" : "Give It Its Own Pages"); go.type = "button"; go.dataset.k = "own" + b.id;
        go.onclick = async () => { if (!own && !await ownPages(b.id, true)) return; showSection("pb"); setPbFor("bot"); setPbFor(b.id); }; c.append(go);
      }
    });
  }
  /** Which bots: every one of them, or any of the rooms. */
  function choose(label, now, f) {
    const g = el("div", "chips bpick"), l = open(), on = new Set(now.filter((id) => l.some((b) => b.id === id))); g.setAttribute("role", "group"); g.setAttribute("aria-label", label);
    const chip = (t, id, is, press) => { const x = el("button", "chip", t); x.type = "button"; x.dataset.k = "bot" + id; x.setAttribute("aria-pressed", String(is)); x.onclick = press; g.append(x); };
    const done = () => { const v = on.size === l.length ? [] : l.map((b) => b.id).filter((id) => on.has(id)); g.replaceWith(choose(label, v, f)); f(v); };
    chip("Every Bot", "", !on.size, () => { on.clear(); done(); }); for (const b of l) chip(b.room, b.id, on.has(b.id), () => { on.has(b.id) ? on.delete(b.id) : on.add(b.id); done(); });
    return g;
  }
  window.chooseBots = choose;
  /** The rooms something is for, or "" when it's for all of them. */
  window.botRooms = (l) => many() ? open().filter((b) => (l || []).includes(b.id)).map((b) => b.room).join(", ") : "";

  // ---- Sound: who answers
  function who() {
    const d = $("vWho"), s = B(), v = (x) => act({op: "voice", ...x}), at2 = $("vWhoAt"); if (at2.contains(document.activeElement) && document.activeElement.tagName === "SELECT") return;
    pill("vWhoPill", true, s.answers && at(s.answers) ? at(s.answers).room : "The Clearest"); at2.textContent = "";
    if (many()) at2.append(line("When Several Bots Hear You", "Only one answers. The clearest is the one you're nearest to, or facing.", pick("When several bots hear you", [["", "The One That Heard Best"], ...open().map((b) => [b.id, "Always " + b.room])], s.answers || "", (id) => v({answers: id}))));
    at2.append(line("Companion First at the PC", "While you're using this PC, the Windows Companion answers instead of a bot, if it listens too.", sw("Companion first at the PC", s.desk_first, (on) => v({desk_first: on}))),
      line("Answer to Their Own Names", many() ? "Say \"Hey " + (open().find((b) => b.name) || {name: "Pebble"}).name + "\", and that bot answers, whichever is nearest." : "\"Hey\" and your bot's name works as well as the wake word.", sw("Answer to their own names", s.names, (on) => v({names: on}))));
    d.classList.toggle("one", !many());
  }

  function draw(force) {
    if (!S || !S.bots) return;
    if (!at(cur)) cur = "main";
    bar(); drawMenu(); who(); alerts(force); idle(force); if (window.toolsReady) toolsReady();
    const l = $("btList"), c = $("btCard"), a = document.activeElement;
    if (window.askDraw) askDraw(force);
    if (window.companionsDraw) companionsDraw(force);
    if (window.drawOverview) { drawOverview(force); drawSound(); drawConnect(); }
    if (betaTab !== "bots") return;
    head(); usual(force); l.textContent = "";
    for (const b of all()) { const r = el("button", "prow"), w = el("span", "pn"), s = how(b); r.type = "button"; w.append(el("b", "", b.room), el("small", "", [b.name, s[1].toLowerCase()].filter(Boolean).join(", "))); r.append(face(b, 42), w); r.setAttribute("aria-current", String(!adding && b.id === cur)); r.onclick = () => { cur = b.id; adding = false; say(); draw(true); }; l.append(r); }
    l.append(el("hr"), btn("+ Add a Bot", () => { adding = true; say(); draw(true); c.querySelector("input").focus(); }, "wide"));
    const key = cur + tab + adding; // what's being typed or dragged isn't drawn again under the mouse
    if (!force && c.dataset.for === key && (busy || c.contains(a) && (a.tagName === "SELECT" || ["text", "range", "time", "color"].includes(a.type)))) { const t = c.querySelector(".ptop"); if (t && !adding) t.replaceWith(details(at(cur))[0]); return; }
    c.dataset.for = key; c.textContent = ""; c.append(...(adding ? fresh() : details(at(cur))));
    // (Your Faces and its editor are the same ones, put back)
    if (a && a !== document.activeElement && a.isConnected && a.closest("#yourFaces, #faceEdit")) a.focus({preventScroll: true});
    if (window.pvShow) pvShow();
  }
  $("btCard").addEventListener("pointerdown", () => { busy = true; }); addEventListener("pointerup", () => setTimeout(() => { busy = false; }, 0)); addEventListener("pointercancel", () => { busy = false; });
  window.drawBots = draw;
  /** One bot's settings or stats changed, or an update moved on. */
  window.botEvent = (e) => { if (e.k === "ota") { pct = e.pct; drawMenu(); return; } const b = at(e.id); if (b && b.live) { b.live.settings = e.settings; draw(); } };
  draw();
})();
