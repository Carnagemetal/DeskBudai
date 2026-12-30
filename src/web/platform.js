// DeskBudai app: Platform and Connection, under AI and Usage: every AI as a row that opens. In it: what it costs, Test, Make
// Usual and its connection. The connection card is one card (aisetup.js) that moves to the row that's open; Local AI's cards
// (local.js) are in the last row. Runs after pictures.js and local.js, before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  // checked against each company's own pages on 29 December 2026
  const COST = {
    claude: ["Connects with your plan, or an API key", ["Nothing. The free plan doesn’t include Claude Code, which DeskBudai uses."], [["Pro or Max work here"], ", through Claude Code. No key needed. It counts towards your plan’s limits."], ["An API key. Max includes $100 of API credit a month to put towards it; Pro includes none."]],
    gemini: ["Connects with an API key from Google AI Studio", [["A free key works here"], ", for Flash models, with limits. Google may use what you send to improve its products."], ["Google AI Pro gives ", ["$10 of API credit a month"], ". You claim it in AI Studio and set up billing with a top-up, usually $5. AI Plus gives none."], ["With billing on, the key is charged at paid prices, against your top-up and credit."]],
    chatgpt: ["Connects with your plan, or an API key", ["Some use through Codex, with a small monthly limit."], [["Plus or Pro work here"], ", through Codex. No key needed."], ["An API key. No ChatGPT plan covers it: you pay for what you use."]],
    grok: ["Connects with an xAI API key", ["Nothing."], ["SuperGrok and X Premium+ ", ["don’t work here yet"], "."], ["An xAI API key with paid credits."]],
    ollama: ["Runs on this PC, and works without internet", [["All of it."]], ["Nothing to buy."], ["Nothing."]],
  };
  const costs = (p) => el("div", "aicost", ...["Free", "With a Paid Plan", "Billed Separately"].map((h, i) => el("div", "", el("span", "", h), ...COST[p][i + 1].map((t) => Array.isArray(t) ? el("b", "", t[0]) : t))));

  const conn = $("auConn"), said = el("div", "", $("aiNote"), $("aiErr")), rows = {}, page = el("div"); page.id = "auPlat";
  let panel = ""; // (whose connection is showing)
  function row(p, name) {
    const usual = el("span", "pill ok", "Your Usual AI"), dot = el("i", "aidot"), state = el("small"), about = el("small", "what"), tools = el("span", "toolbar"), body = el("div", "aiin", el("div", "aitop", about, tools)), d = el("details", "card airow", el("summary", "", aiBadge(p, 34), el("b", "", name), usual, el("span", "gap"), dot, state), body);
    d.name = "ai"; d.dataset.p = p; dot.setAttribute("aria-hidden", "true");
    const r = {d, body, about, tools, sig: "", show: (is, on, text, bs, sig) => {
      usual.hidden = !is; d.classList.toggle("usual", is); dot.classList.toggle("on", on); state.textContent = text;
      if (r.sig !== sig) { r.sig = sig; const k = tools.contains(document.activeElement) ? document.activeElement.textContent : ""; tools.replaceChildren(...bs().filter(Boolean)); const same = k && [...tools.children].find((b) => b.textContent === k); if (same) same.focus(); }
    }};
    return rows[p] = r;
  }
  for (const p of ["claude", "gemini", "chatgpt", "grok"]) {
    const r = row(p, {claude: "Claude", gemini: "Gemini", chatgpt: "ChatGPT", grok: "Grok"}[p]); r.body.append(costs(p));
    r.d.addEventListener("toggle", () => { if (r.d.open && aiSel !== p) pick(p); });
    page.append(r.d);
  }

  // ---- Local AI: its cards, in four parts that open
  const lo = row("ollama", "Local AI (Ollama)"), tried = el("p", "hint"), parts = {}; lo.about.textContent = COST.ollama[0]; tried.setAttribute("aria-live", "polite"); tried.hidden = true; $("loErr").before(el("span")); lo.body.append($("loErr"), tried, costs("ollama"));
  for (const [k, hint, ids] of [["Setup", "Ollama itself, and switching it on", ["loMain", "loGet"]], ["Models", "what is installed, more to download, and which does which job", ["loModels", "loFetch", "loJobs"]], ["Who Answers", "this PC first, or the cloud, and what may leave", ["loWho", "loSafe"]], ["Documents", "folders it may read and change, and trying it", ["loDocs", "loTry"]]])
    lo.body.append(parts[k] = el("details", "aisub", el("summary", "", el("b", "", k), el("small", "", hint)), ...ids.map((i) => $(i))));
  page.append(lo.d, el("p", "hint", "Plans and prices as of December 2026. Each company can change them."));
  $("auConn").before(page);

  /** Choose which one the connection card is about, and open its row. */
  function pick(p) { aiSel = p; aiTyping = false; $("aiKey").value = ""; $("aiErr").textContent = ""; renderAi(); if (!aiList[aiListOf()]) loadModels(false); }
  function show(p) {
    panel = p;
    // (with nothing connected yet, the first one that's set up is the usual one)
    if (!S.ask.connected.length && S.ai.platform !== p) { S.ai.platform = p; queueSave({ai: {platform: p}}, 0); }
  }
  /** From anywhere else in the app: this one's row, with its connection showing. */
  window.openAi = (p) => { subTab("aiusage", 0); if (betaTab !== "aiusage") showSection("aiusage"); if (p === "ollama") { lo.d.open = true; parts.Setup.open = true; return lo.d.scrollIntoView({block: "start"}); } show(p); rows[p].d.open = true; pick(p); rows[p].d.scrollIntoView({block: "start", behavior: "smooth"}); };

  function draw() {
    if (!S || !S.ai || !S.ask) return;
    const sel = aiP(), open = AIS.find((p) => rows[p].d.open);
    if (open && open !== sel) rows[open].d.open = false;
    const at = rows[sel]; if (conn.parentElement !== at.body) at.body.append(conn); if (said.parentElement !== at.body) at.body.firstChild.after(said);
    conn.open = true; conn.hidden = panel !== sel;
    for (const p of AIS) {
      const ready = S.ask.connected.includes(p), usual = S.ai.platform === p, half = !ready && !!aiNoModel(p), shown = panel === p, r = rows[p];
      r.about.textContent = COST[p][0] + ". " + aiSummary(p) + (ready ? ". " + aiWhere(p) : "") + ".";
      r.show(usual, ready, ready ? "Connected" : half ? "Needs a Model" : "Not Set Up", () => [
        ready && !usual && btn("Make Usual", () => { S.ai.platform = p; queueSave({ai: {platform: p}}, 0); renderAi(); }),
        ready && btn("Test", async (e) => { const b = e.target; b.disabled = true; b.textContent = "Testing…"; await aiTest(); b.disabled = false; b.textContent = "Test"; }),
        half && btn("Choose a Model", () => aiModelFor(p), "primary"),
        Object.assign(btn(shown ? "Hide Setup" : ready || half ? "Change" : "Set Up", () => { if (shown) panel = ""; else show(p); renderAi(); }, ready || half || shown ? "" : "primary"), {ariaExpanded: String(shown)}),
      ], JSON.stringify([ready, usual, half, shown]));
    }
    local();
  }
  function local() {
    const L = window.loState && loState(), me = S && S.ai && S.ai.local; if (!L && !me) return;
    const on = L ? L.on : me.on, ready = L ? on && L.installed && L.models.length > 0 : me.ready;
    lo.show(false, ready, ready ? "Connected" : !on ? "Off" : L && !L.installed ? "Not Installed" : "No Model Yet", () => ready ? [
      btn("Test", async (e) => { const b = e.target, m = (loState() || {jobs: {}}).jobs.model; b.disabled = true; b.textContent = "Testing…"; tried.hidden = false; tried.textContent = "Asking " + m + "…"; try { tried.textContent = m + ": " + (await api("/api/local", {op: "test", model: m})).said; } catch (x) { tried.textContent = x.message.replace(/^./, (c) => c.toUpperCase()); } b.disabled = false; b.textContent = "Test"; })] : [btn("Set Up", () => { parts.Setup.open = true; parts.Setup.scrollIntoView({block: "nearest", behavior: "smooth"}); }, "primary")], String(ready));
  }
  window.localRow = local;
  // (coming to the page afresh, every row is closed)
  const was = window.renderAi; window.renderAi = () => { if (aiSel === null) { panel = ""; for (const p of AIS) rows[p].d.open = false; } was(); draw(); };
  draw();
})();
