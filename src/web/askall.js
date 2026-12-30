// DeskBudai app: Ask All AIs, a sub-tab of AI and Usage, and "Which Bot Uses Which" under Platform and Connection.
// Who is connected and what's asked of them is the bridge's (src/askall.rs). Runs after bots.js, before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const line = (label, hint, ...n) => { const small = el("small", "", hint), r = el("div", "line", el("div", "what", el("b", "", label), small), ...n); r.small = small; return r; };
  const sw = (label, key) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.setAttribute("aria-label", label); i.onchange = () => save({[key]: i.checked}); s.input = i; return s; };
  const name = (p) => p === "ollama" ? "Local AI" : S.ai.info[p].name, A = () => S.ask;
  const save = (x) => { Object.assign(S.ask, x); queueSave({ask: x}, 0); draw(true); };

  // ---- which AIs each bot uses, under Platform
  const which = el("div", "card"), bots = el("div"); which.id = "auWhich"; const note = el("p", "hint");
  which.append(el("h2", "", "Which Bot Uses Which"), note, bots);
  $("auConn").after(which);

  // ---- Ask All AIs
  const box = el("div"); box.id = "auAsk";
  const on = sw("Ask All AIs", "on"), cmp = sw("Compare Notes", "compare"), brief = sw("Keep Answers Brief", "brief");
  const top = line("Ask All AIs", "", on), compare = line("Compare Notes", "", cmp), writer = el("select"), wrote = el("div", "mdrop", writer); writer.setAttribute("aria-label", "Who writes the agreed answer"); writer.onchange = () => save({writer: writer.value});
  const who = line("Who Writes the Agreed Answer", "It reads everyone’s notes and sums them up.", wrote); who.classList.add("wrap");
  const read = el("div", "vw-seg"); read.setAttribute("role", "group"); read.setAttribute("aria-label", "Which answers to read aloud");
  for (const [v, t] of [["all", "Everything"], ["main", "Main Answer"], ["none", "Nothing"]]) { const b = el("button", "", t); b.type = "button"; b.dataset.v = v; b.onclick = () => save({read: v}); read.append(b); }
  const aloud = line("Which Answers to Read Aloud", "The main one is the agreed answer, or the first AI’s. All are written on screen. Sound, “Never” silences these too.", read); aloud.classList.add("wrap");
  const count = el("h2"), list = el("div"), again = btn("Check Again", async () => { again.disabled = true; try { await loadAiStatus(); await load(true); } catch (e) { /* the page says so when the bridge is away */ } again.disabled = false; });
  const q = el("input"), go = btn("Ask All", ask, "primary"), out = el("div"), said = el("p", "err"); q.type = "text"; q.maxLength = 1000; q.placeholder = "Type a question"; q.setAttribute("aria-label", "A question for all of them"); out.setAttribute("aria-live", "polite"); said.setAttribute("role", "alert"); said.hidden = true;
  q.onkeydown = (e) => { if (e.key === "Enter" && !go.disabled) ask(); };
  const c1 = el("div", "card", top), c2 = el("div", "card", compare, who, el("p", "hint", "Takes about three times as long and uses more of each allowance. While comparing, no AI can press buttons or control anything.")),
    c3 = el("div", "card", el("div", "aihead", el("div", "", count, el("p", "hint", "Connected AIs appear by themselves. Switch off any to leave out.")), again), list),
    c4 = el("div", "card", aloud, line("Keep Answers Brief", "Two or three sentences each.", brief), el("p", "hint", "Uses the allowance of every account you switch on. Only the AI that goes first can ever press buttons or control anything.")),
    c5 = el("div", "card", el("h2", "", "Try It"), el("div", "aiask", q, go), said, out);
  box.append(c1, c2, c3, c4, c5); $("auModel").after(box);

  function row(p) {
    const ok = A().connected.includes(p), usual = S.ai.platform === p, m = S.ai[p].model, model = /^[a-z]+$/.test(m) ? m[0].toUpperCase() + m.slice(1) : m, r = el("div", "line");
    const w = el("div", "what", el("b", "", name(p) + (model ? ", " + model : "")), el("small", "", !ok ? aiNoModel(p) ? "Its key is saved. Choose a model for it" : "Not connected" : usual ? "Goes first: your usual AI" : "Connected. Say “Ask " + name(p) + ", …” for one question"));
    r.append(aiBadge(p, 30), w); if (!ok) w.classList.add("off");
    if (!ok && aiNoModel(p)) { r.append(btn("Choose", () => { aiSel = p; subTab("aiusage", 1); renderAi(); loadModels(false); })); return r; }
    if (!ok) { const b = btn("Connect", () => { openAi(p); }); b.setAttribute("aria-label", "Connect " + name(p)); r.append(b); return r; }
    const i = el("input"); i.type = "checkbox"; i.dataset.k = "ask" + p; i.checked = !A().out.includes(p); i.setAttribute("aria-label", "Include " + name(p) + " in Ask All");
    i.onchange = () => { const l = A().out.filter((x) => x !== p); if (!i.checked) l.push(p); const inc = A().connected.filter((x) => !l.includes(x)); save({out: l, included: inc}); };
    r.append(el("label", "switch", i, el("span"))); return r;
  }

  /** The local AI: whether it joins in is its own switch, on its own page too. */
  function mine() {
    const l = S.ai.local, i = el("input"), r = el("div", "line", aiBadge("ollama", 30), el("div", "what", el("b", "", "Local AI" + (l.model ? ", " + l.model : "")), el("small", "", l.ready ? "On this PC. Say “Ask Ollama, …” for one question" : "It has no model yet, or isn’t running")));
    i.type = "checkbox"; i.dataset.k = "askollama"; i.checked = l.join || l.who === "only"; i.disabled = l.who === "only"; i.setAttribute("aria-label", "Include Local AI in Ask All"); i.onchange = async () => { try { await api("/api/local", {op: "set", set: {join: i.checked}}); await load(true); } catch (e) { fail(e); } };
    r.append(el("label", "switch", i, el("span"))); return r;
  }

  let drawn = "";
  function draw(force) {
    if (!S || !S.ask || !S.ai || betaTab !== "aiusage") return;
    const a = A(), all = (S.bots && S.bots.list || []).filter((b) => !b.blocked), two = a.connected.length > 1, some = a.included.length > 1, live = two && a.on;
    const sig = JSON.stringify([a, S.ai, all.map((b) => [b.id, b.room, b.name, b.ais, b.picks]), (((S.desktop || {}).companions || {}).list || []).map((c) => [c.id, c.name, c.ais, c.picks])]); if (!force && sig === drawn) return; drawn = sig;
    const k = box.contains(document.activeElement) || which.contains(document.activeElement) ? document.activeElement.dataset.k : null;
    // (one Companion answers with what the first bot does; with several, each has its own)
    const cs = ((S.desktop || {}).companions || {}).list || [], each = cs.length > 1 ? cs : [];
    const users = [...all.map((b) => ({b, name: b.main && !each.length ? b.room + " and the Companion" : b.room, kind: "Bot"})), ...each.map((c) => ({b: {id: c.id, room: c.name, ais: c.ais, picks: c.picks, main: false}, name: c.name, kind: "Companion",
      save: async (ais) => { try { S.desktop.companions = await api("/api/companions", {op: "set", id: c.id, ais}); } catch (e) { setSaved("err", e.message); } draw(true); }}))];
    note.textContent = "The first one ticked answers first. With two or more, it answers with each." + (S.ai.local && S.ai.local.on ? " Local AI isn’t here: it answers for all of them, as you chose under Who Answers." : "");
    const usual = S.ai.platform, cols = Object.keys(S.ai.info).filter((p) => a.connected.includes(p) || p === usual || users.some((u) => u.b.ais.includes(p))).sort((x, y) => (y === usual) - (x === usual));
    const locks = new Set(), table = el("table", "aiwho", el("tr", "", el("th", ""), ...cols.map((p) => { const h = el("th", "", name(p)); h.scope = "col"; return h; })));
    for (const u of users) {
      const h = el("th", "", el("b", "", u.name), el("small", "", u.kind)), can = aiTicks(u.b, u.save), r = el("tr", "", h, ...cols.map((p) => {
        const t = can.find((x) => x.p === p), i = el("input"); if (!t) return el("td");
        i.type = "checkbox"; i.checked = t.on; i.disabled = t.fixed; i.dataset.k = "who" + u.b.id + p; i.setAttribute("aria-label", u.name + ": " + name(p)); i.onchange = t.press; const c = el("td", "", i, t.first && u.b.ais.length > 1 && el("small", "", "First")); if (t.fixed) { i.className = "locked"; c.title = t.why; i.setAttribute("aria-description", t.why); locks.add(t.why); } return c;
      })); h.scope = "row"; if (!u.b.main) r.dataset.view = "aieach"; table.append(r);
    }
    bots.replaceChildren(table, ...[...locks].map((w) => el("p", "hint", w + ".")));
    on.input.checked = a.on && two; on.input.disabled = !two; top.small.textContent = two ? "Say “Ask all…”, or press Ask All in the Companion. “Ask Gemini…” and bots with several AIs work without it." : "Needs two or more connected AIs.";
    cmp.input.checked = a.compare && two; cmp.input.disabled = !two; compare.small.textContent = two ? "Each AI reads the others’ answers, then you get one agreed answer and where they differ." : "Needs a second AI. Connect one to switch this on.";
    writer.textContent = ""; for (const p of ["", ...a.included]) writer.append(new Option(p ? name(p) : "The AI That Goes First", p)); writer.value = a.included.includes(a.writer) ? a.writer : ""; writer.disabled = !two || !a.compare;
    for (const b of read.children) { b.setAttribute("aria-pressed", String(a.read === b.dataset.v)); b.disabled = !two; } brief.input.checked = a.brief; brief.input.disabled = !two;
    for (const c of [c1, c2, c4]) c.classList.toggle("off", !two); who.classList.toggle("off", two && !a.compare); c5.hidden = !two;
    count.textContent = "Included in Ask All: " + a.included.length; list.textContent = "";
    list.append(...Object.keys(S.ai.info).sort((x, y) => (y === S.ai.platform) - (x === S.ai.platform) || a.connected.includes(y) - a.connected.includes(x)).map(row), ...(S.ai.local && S.ai.local.on ? [mine()] : []));
    go.disabled = busy || !live || !some; go.title = !live ? "Switch Ask All AIs on first" : !some ? "Include two or more AIs first" : "";
    const f = k && [...document.querySelectorAll("#auAsk [data-k], #auWhich [data-k]")].find((x) => x.dataset.k === k); if (f) f.focus();
  }
  window.askDraw = draw;

  // ---- Try It: side by side, as each one answers
  let busy = false, round = null;
  const secs = (ms) => (ms / 1000).toFixed(1) + " s";
  const hear = (t) => { const b = btn("Hear It", async () => { b.disabled = true; try { await api("/api/say", {text: t}); } catch (e) { fail(e); } b.disabled = false; }); return b; };
  const fail = (e) => { said.textContent = String(e.message || e).replace(/^./, (c) => c.toUpperCase()) + "."; said.hidden = false; };
  function show() {
    out.textContent = ""; if (!round) return;
    const g = round.agreed;
    if (g) { const p = el("p", "", el("b", "", "Where They Differ: "), g.differ); out.append(el("div", "aians agreed", el("h3", "", "Agreed Answer", el("small", "", secs(g.ms))), el("p", "", g.text), p, hear(g.text))); }
    else if (round.comparing) out.append(el("p", "hint", "Comparing notes…"));
    out.append(el("div", "aitwo", ...round.ais.map(([p, n]) => { const r = round.got[p], d = el("div", "aians", el("h3", "", aiBadge(p), n, el("small", "", r ? secs(r.ms) : "")), el("p", r && !r.bad ? "" : "hint", r ? r.text : "Thinking…")); if (r && !r.bad) d.append(hear(r.text)); return d; })));
  }
  window.askSeen = (m) => {
    if (!busy) return; // (asked in another window)
    if (m.k === "start") round = {ais: m.ais, got: {}};
    if (!round) return;
    if (m.k === "got") round.got[round.ais[m.i][0]] = m;
    if (m.k === "cmp") round.comparing = true;
    if (m.k === "agreed") round.agreed = m;
    if (m.k === "done") round.comparing = false;
    show();
  };
  async function ask() {
    const t = q.value.trim(); if (!t) { q.focus(); return; }
    busy = true; round = null; said.hidden = true; out.textContent = ""; go.disabled = true; go.textContent = "Asking…";
    try { await api("/api/ai/all", {text: t}); } catch (e) { fail(e); }
    if (round) { round.comparing = false; show(); }
    busy = false; go.textContent = "Ask All"; draw(true);
  }
  draw(true);
})();
