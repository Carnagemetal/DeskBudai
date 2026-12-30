// DeskBudai app: the Overview (every bot and Windows Companion in one list, and the one that's picked), and what the
// Overview, Sound and Connectivity share: the list itself, and small builders. Runs after companions.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const line = (label, hint, ...n) => el("div", "line", el("div", "what", el("b", "", label), hint ? el("small", "", hint) : null), ...n);
  const sw = (label, on, f, off) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = !!on; i.disabled = !!off; i.setAttribute("aria-label", label); i.onchange = () => f(i.checked, i); return s; };
  const pick = (label, opts, now, f) => { const s = el("select"); s.setAttribute("aria-label", label); for (const [v, t] of opts) s.append(new Option(t, v)); s.value = now; s.onchange = () => f(s.value); return s; };
  const cap = (e) => (e.message || String(e)).replace(/^./, (c) => c.toUpperCase()).replace(/[^.!?]$/, "$&.");
  const EYE = (n) => "#" + (n == null || n < 0 ? 0x8f7df2 : n).toString(16).padStart(6, "0");

  /** Every bot and Companion, as one list. `v` is how it's set now, or null when that isn't known. */
  function devices() {
    if (!S) return [];
    const bots = ((S.bots && S.bots.list) || []).filter((b) => !b.blocked).map((b) => {
      const v = b.main && dev ? dev : b.live && b.live.settings && b.live.settings.version ? b.live.settings : null;
      return {id: b.id, bot: true, main: b.main, name: b.name, place: b.room, kind: b.room + " bot", on: b.connected, v: b.connected ? v : null, own: b.own || {}, b, parts: b.parts};
    });
    const d = S.desktop || {}, l = (d.companions && d.companions.list) || [];
    return bots.concat(l.map((c) => {
      const now = l.length < 2 || d.of === c.id;
      return {id: c.id, bot: false, main: c.main, name: c.name, place: (c.own && c.own.place) || "This PC", kind: c.main && l.length > 1 ? "Main Companion" : "Companion", on: l.length < 2 ? !!(d.on && d.connected) : c.connected, v: (now ? d.state : c.state) || {}, own: c.own || {}, c, parts: {}};
    }));
  }
  function face(d, size) {
    if (d.bot) return botFace(d.b, size);
    const own = window.ownThumb && ownThumb(d.id), f = el("span", "pface", ...(own ? [own] : [el("i"), el("i")])); f.style.setProperty("--c", EYE(d.c.eye)); f.style.setProperty("--s", size + "px"); return f;
  }
  /** Change something the bridge keeps about it. */
  async function keep(d, change) {
    if (d.bot) S.bots = await api("/api/bots", {op: "set", id: d.id, ...change});
    else S.desktop.companions = await api("/api/companions", {op: "set", id: d.id, ...change});
    redraw();
  }
  /** Change something it keeps itself. */
  async function tell(d, change) {
    if (d.v) Object.assign(d.v, change);
    if (d.bot) await api("/api/device", {bot: d.id, ...change}); else await api("/api/desktop", {id: d.id, ...change});
    redraw();
  }
  function redraw() { drawOverview(true); drawSound(); drawConnect(); if (window.drawBots) drawBots(); if (S.desktop && S.desktop.state) renderDesk(); }
  const heyOf = (d) => d.own.phrase || (S.voice && S.voice.wake_phrase) || "Hey Desk bot";
  const voices = () => (S.voice && S.voice.voices) || [];
  const voiceName = (file) => { const x = voices().find((v) => v.file === file); return x ? vLabel(x).replace(/ \(.*/, "") : ""; };
  const hear = (d) => api("/api/say", {on: d.id, text: "Hello, I'm " + d.name + ". How can I help?"});
  window.DV = {el, btn, line, sw, pick, cap, all: devices, face, keep, tell, redraw, hey: heyOf, voices, voiceName, hear};

  // ---- the page
  let cur = "", only = "", adding = "";
  const say = (t) => { $("ovErr").textContent = t || ""; };
  const go = (f) => { say(); return f.catch((e) => { say(cap(e)); drawOverview(true); }); };
  const at = () => { const l = devices(); return l.find((d) => d.id === cur) || l.find((d) => d.main) || l[0]; };
  /** A name for it from the ones in use, or a new one typed in. */
  function named(key, label, now, all, none, f) {
    if (adding === key) {
      const i = el("input"); i.type = "text"; i.maxLength = 24; i.placeholder = "New " + label; i.setAttribute("aria-label", "New " + label); i.dataset.k = key;
      let sent = false; // (Enter also takes the cursor away)
      const done = () => { if (sent) return; sent = true; adding = ""; i.value.trim() ? f(i.value.trim()) : drawOverview(true); };
      i.onkeydown = (e) => { if (e.key === "Enter") done(); if (e.key === "Escape") { sent = true; adding = ""; drawOverview(true); } }; i.onblur = done; return i;
    }
    const l = [...new Set(all.concat(now).filter(Boolean))].sort(), s = pick(label, [...(none ? [["", none]] : []), ...l.map((x) => [x, x]), ["\u0001", "New " + label + "…"]], now, (v) => {
      if (v !== "\u0001") return f(v);
      adding = key; drawOverview(true); const i = document.querySelector('#ovCard [data-k="' + key + '"]'); if (i) i.focus();
    });
    s.dataset.k = key; return s;
  }
  async function getModels(p) {
    const key = p + "/" + S.ai[p].via; if (aiList[key]) return;
    aiList[key] = {models: []}; // (asked once)
    try { aiList[key] = await api("/api/ai/models", {platform: p, via: S.ai[p].via}); } catch (e) { delete aiList[key]; }
    drawOverview();
  }
  function card(d) {
    const l = devices(), out = [el("h2", "", d.name + " ", el("span", "ovk", d.kind))], one = l.filter((x) => !x.bot).length < 2;
    const name = el("input"); name.type = "text"; name.maxLength = d.bot ? 24 : 20; name.value = d.name; name.dataset.k = "name"; name.setAttribute("aria-label", "Name"); name.onkeydown = (e) => { if (e.key === "Enter") name.blur(); };
    // (the first bot's name is the app's own, and an only Companion goes by it too)
    const first = d.bot ? d.main : one;
    name.onchange = () => first ? (queueSave({name: name.value.trim()}, 0), setTimeout(() => load(true).catch(() => {}), 500)) : go(keep(d, {name: name.value}));
    out.push(line("Name", "", name));
    out.push(line("Group", "", named("group", "Group", d.own.group || "", l.map((x) => x.own.group), "No Group", (v) => go(keep(d, {group: v})))));
    out.push(line("Location", "", named("place", "Location", d.place, l.map((x) => x.place), "", (v) => go(keep(d, d.bot ? {room: v} : {place: v === "This PC" ? "" : v})))));
    // the only Companion answers with whatever the first bot does
    const main = S.bots.list.find((b) => b.main), b = d.bot ? d.b : one ? main : {id: d.id, room: d.name, ais: d.c.ais, picks: d.c.picks, main: false};
    const p = b.ais[0], me = S.ai[p] || {}, info = (S.ai.info[p] || {}).name || p;
    const plat = line("Platform", "", aiDrop(b, "ov", d.bot || one ? null : (ais) => go(keep(d, {ais})))); plat.dataset.view = "aieach"; out.push(plat);
    getModels(p);
    const r = aiList[p + "/" + me.via], models = ((r && r.models) || []).map((m) => typeof m === "string" ? {id: m, name: m} : m);
    if (!models.some((m) => !m.id)) models.unshift({id: "", name: me.via === "cli" ? "Default" : "None Chosen"});
    if (me.model && !models.some((m) => m.id === me.model)) models.push({id: me.model, name: me.model});
    const model = pick("Model", models.map((m) => [m.id, m.name + (m.extra ? " (Costs Extra)" : "")]), me.model || "", (v) => { S.ai[p].model = v; queueSave({ai: {[p]: {model: v}}}, 0); drawOverview(true); }); model.dataset.k = "model";
    out.push(line("Model", "Shared by everything that uses " + info, model));
    out.push(line("Wake Word", "“" + heyOf(d) + "”", btn("Change", () => { subTab("voice", 1); showSection("voice"); const i = document.querySelector('#nvAt [data-k="phrase' + d.id + '"]'); if (i) i.focus(); })));
    const say1 = btn("Hear It", () => go(hear(d))); say1.disabled = !d.on || !S.voice.tts || d.bot && !d.parts.speaker.has; say1.title = d.on ? "" : "When it's connected";
    out.push(line("Voice", d.own.voice ? voiceName(d.own.voice) : voiceName(S.voice.voice) ? voiceName(S.voice.voice) + ", the usual one" : "None chosen yet", say1));
    out.push(line("Look", d.bot ? "Name, eyes and colour" : "Size, eyes and brightness", btn(d.bot ? "Open in Bots" : "Open in Companion", () => { if (d.bot) return botOpen(d.id, "look"); if (window.companionUse) companionUse(d.id); subTab("companion", 2); showSection("companion"); })));
    if (d.bot) {
      const find = btn("Find It", () => go(api("/api/bots", {op: "find", id: d.id}))), re = btn("Restart", () => { if (confirm("Restart the " + d.place + " bot?\n\nIt keeps all its settings, and is back in under a minute.")) go(api("/api/bots", {op: "restart", id: d.id}).then((s) => { S.bots = s; redraw(); })); });
      find.disabled = !d.on; find.title = "It makes a sound, winks and says its room"; re.disabled = !d.on || !(d.v && d.v.uid) || !!S.job;
      const n = botHow(d.b), rssi = d.v && d.v.sys && d.v.sys.rssi; out.push(line("Connection", n[1] + (n[0] === "ok" && rssi != null ? ", " + (n[2] === 3 ? "strong" : "good") + " Wi-Fi" : ""), find, re));
    } else out.push(line("Connection", d.on ? "Showing on this PC" : "Not showing on this PC", el("b", "ovs", "On Desktop"), sw(d.name + " on the desktop", d.on, (on) => {
      if (one) { deskPost({on}); return; }
      if (on) S.desktop.all = true; go(keep(d, {on}));
    }, !S.desktop.supported)));
    return out;
  }
  let drawn = "";
  window.drawOverview = (force) => {
    if (!S || !S.bots || !S.desktop || !S.ai || betaTab !== "overview") return;
    const l = devices(), d = at(), a = document.activeElement, c = $("ovCard"), li = $("ovList"); if (!d) return;
    const sig = JSON.stringify([cur, only, adding, l.map((x) => [x.id, x.name, x.place, x.kind, x.on, x.own, x.bot ? [x.b.ais, x.b.colour, botHow(x.b)] : [x.c.ais, x.c.eye]]), S.ai, aiList, S.voice.wake_phrase, S.voice.voice, !!S.job, window.facesKey && facesKey()]);
    if (!force && (sig === drawn || c.contains(a) && (a.type === "text" || a.tagName === "SELECT"))) return; drawn = sig;
    const k = (c.contains(a) || li.contains(a)) && a.dataset.k;
    const chips = el("div", "chips"); chips.setAttribute("role", "group"); chips.setAttribute("aria-label", "Show");
    for (const [v, t] of [["", "All"], ["bot", "Bots"], ["desk", "Companions"]]) { const b = el("button", "chip", t); b.type = "button"; b.dataset.k = "only" + v; b.setAttribute("aria-pressed", String(only === v)); b.onclick = () => { only = v; drawOverview(true); }; chips.append(b); }
    const rows = el("div", "ovrows");
    for (const x of l.filter((x) => !only || x.bot === (only === "bot"))) {
      const ai = x.bot ? x.b.ais : x.c.ais, r = el("button", "ovrow", face(x, 42), el("span", "pn", el("b", "", x.name), el("small", "", [x.own.group, x.place, (S.ai.info[ai[0]] || {}).name + (ai.length > 1 ? " +" + (ai.length - 1) : "")].filter(Boolean).join(" · "))), x.on ? null : el("small", "ovoff", "Offline"), el("span", "tag2", x.bot ? "Bot" : "Companion"));
      r.type = "button"; r.dataset.k = "row" + x.id; r.setAttribute("aria-current", String(x.id === d.id)); r.onclick = () => { cur = x.id; adding = ""; say(); drawOverview(true); }; rows.append(r);
    }
    li.replaceChildren(el("h2", "", "Bots and Companions"), chips, rows, el("div", "toolbar", btn("+ Add a Bot", () => botAdd()), btn("+ Add a Companion", async () => { const was = new Set(l.map((x) => x.id)); await go(api("/api/companions", {op: "add"}).then((s) => { S.desktop.companions = s; cur = (s.list.find((x) => !was.has(x.id)) || {}).id || cur; redraw(); })); })));
    c.replaceChildren(...card(d));
    const f = k && [...c.querySelectorAll("[data-k]"), ...li.querySelectorAll("[data-k]")].find((x) => x.dataset.k === k); if (f) f.focus({preventScroll: true});
  };
})();
