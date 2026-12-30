// DeskBudai app: setting an AI up, under Platform and Connection: the steps for the one that's picked, saving a key (and noticing
// one that's another company's), and Test Connection. The checks are the bridge's (src/ai.rs: key_of, test, trouble).
// Runs after askall.js, before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };

  // checked against each company's own pages on 27 December 2026
  const STEPS = {
    claude: {
      cli: ["Your Plan", "sign in with your Claude account", [
        "Open PowerShell and install Claude Code. It shows nothing while it downloads." + cmd("irm https://claude.ai/install.ps1 | iex"),
        "Press <b>Check Again</b> below, then <b>Sign In</b>. It opens your browser. You need a Pro, Max, Ultra, Team or Enterprise plan: the free one doesn’t include Claude Code.",
        "Come back and press <b>Check Again</b>, then <b>Test Connection</b>."]],
      api: ["API Key", "paid by use, apart from your plan", [
        "Sign in at " + link("https://platform.claude.com/settings/keys") + " and add credits under Billing.",
        "Press <b>Create Key</b> and copy it. It’s shown once, and starts with <b>sk-ant-</b>.",
        "Paste it below and press <b>Save Key</b>."]]},
    chatgpt: {
      cli: ["Your Plan", "sign in with your ChatGPT account", [
        "Install <b>Node.js LTS</b> from " + link("https://nodejs.org") + ", then open a new PowerShell. “npm not recognized” means this step was missed.",
        "Install Codex." + cmd("npm install -g @openai/codex") + "<small>If it says “running scripts is disabled”, use npm.cmd in place of npm.</small>",
        "Start it and choose <b>Sign in with ChatGPT</b>. Or press <b>Check Again</b> and <b>Sign In</b> below." + cmd("codex.cmd"),
        "At the sandbox question choose <b>1</b> (default, admin), then <b>Yes</b>."]],
      api: ["API Key", "paid by use, apart from your plan", [
        "Sign in at " + link("https://platform.openai.com/api-keys") + " and add credits under Billing.",
        "Press <b>Create new secret key</b> and copy it. It’s shown once, and starts with <b>sk-</b>.",
        "Paste it below and press <b>Save Key</b>."]]},
    gemini: {api: ["Free", "about two minutes, nothing to install", [
      "Open " + link("https://aistudio.google.com/api-keys") + " and sign in with Google.",
      "Press <b>Create API key</b> and copy it. It starts with <b>AQ.</b> or <b>AIza</b>.",
      "Paste it below and press <b>Save Key</b>.",
      "Don’t turn on billing, so it stays free. Limits apply, and on the free allowance Google may use what you send to improve its products."]]},
    grok: {api: ["Paid Credits", "a Grok or X account alone isn’t enough", [
      "Sign up or sign in at " + link("https://console.x.ai") + " and add credits.",
      "Open " + link("https://console.x.ai/team/default/api-keys", "API Keys") + ", make a key and copy it. It starts with <b>xai-</b>.",
      "Paste it below and press <b>Save Key</b>."]]},
  };
  const START = [["sk-ant-", "claude"], ["xai-", "grok"], ["AIza", "gemini"], ["AQ.", "gemini"], ["sk-", "chatgpt"]];
  const MAKER = {claude: "Anthropic", chatgpt: "OpenAI", gemini: "Google", grok: "xAI", ollama: "Ollama"}, STARTS = {claude: "sk-ant-", chatgpt: "sk-", gemini: "AQ. or AIza", grok: "xai-"};
  const name = (p) => S.ai.info[p].name, wayOf = (p) => (STEPS[p] || {})[S.ai[p].via] || null;

  const open = new Set(), notes = {}; // (whose steps were asked for; what the last press said, for each)
  let busy = "";
  function draw() {
    if (!S || !S.ai || !S.ask) return;
    const p = aiP(), way = wayOf(p), ready = S.ask.connected.includes(p), show = !!way && (!ready || open.has(p));
    $("auConn").querySelector("summary > b").textContent = "Set Up " + name(p);
    const pill = $("auConnPill"); pill.textContent = way ? way[0] : ""; pill.hidden = !way; pill.className = "pill" + (ready ? " ok" : "");
    $("auConn").querySelector(".sum-hint").textContent = ready ? "connected" : way ? way[1] : "";
    $("aiStepsBtn").hidden = !way || !ready; $("aiStepsBtn").textContent = show ? "Hide Steps" : "Show Steps";
    const at = $("aiSteps"), k = p + S.ai[p].via; at.hidden = !show;
    if (way && at.dataset.k !== k) { at.dataset.k = k; at.innerHTML = way[2].map((t) => "<li><div>" + t + "</div></li>").join(""); }
    const st = aiStatus && aiStatus[p];
    for (const b of document.querySelectorAll(".ai-test")) { b.disabled = !!busy; b.textContent = busy === p ? "Testing…" : "Test Connection"; }
    if (S.ai[p].via === "cli" && st && !st.installed) for (const b of document.querySelectorAll("#aiCli .ai-test")) b.disabled = true;
    const n = $("aiNote"); if (n.firstChild !== (notes[p] || null)) n.replaceChildren(...(notes[p] ? [notes[p]] : []));
  }
  const was = window.renderAi; window.renderAi = () => { was(); draw(); };

  const say = (p, kind, title, text, ...buttons) => { const d = el("div", "ainote " + kind, el("b", "", title), el("div", "", text)); if (buttons.length) d.append(el("div", "toolbar", ...buttons)); notes[p] = d; draw(); };
  const hush = (p) => { delete notes[p]; draw(); };

  // ---- the key. One that starts like another company's is held here: not saved, and not sent anywhere
  async function save(p, key, anyway) {
    $("aiErr").textContent = "";
    const of = (START.find(([s]) => key.startsWith(s)) || [])[1];
    if (of && of !== p && !anyway) return wrong(p, of);
    try {
      const r = await api("/api/ai/key", {platform: p, key, ...(anyway && {anyway: true})});
      $("aiKey").value = ""; hush(p); setSaved("ok", "Key saved"); open.add(p); await load(true); loadModels(false);
      if (r.why) $("aiErr").textContent = "The key is saved, but no model could be chosen: " + r.why;
    } catch (e) { if (e.info && e.info.looks && S.ai.info[e.info.looks]) wrong(p, e.info.looks); else $("aiErr").textContent = e.message; }
  }
  function wrong(p, of) {
    const key = () => $("aiKey").value.trim();
    say(p, "warn", "This Looks Like " + (/^[AEIOUx]/.test(MAKER[of]) ? "an " : "a ") + MAKER[of] + " Key, Not a " + name(p) + " One",
      name(p) + " keys start with " + STARTS[p] + ". Nothing has been saved or sent." + (S.ai.info[of].key ? " Moving it replaces the key " + name(of) + " has now." : ""),
      btn("Move It to " + name(of), async () => {
        const k = key(); if (!k) return hush(p);
        try { if (S.ai[of].via !== "api") { await api("/api/config", {ai: {[of]: {via: "api", model: "", effort: ""}}}); await load(true); } } catch (e) { $("aiErr").textContent = e.message; return; }
        hush(p); openAi(of); await save(of, k);
      }, "primary"),
      btn("Save It Here Anyway", () => { const k = key(); if (k) save(p, k, true); else hush(p); }),
      btn("Cancel", () => { $("aiKey").value = ""; hush(p); }));
  }
  $("aiKeySave").onclick = () => { const k = $("aiKey").value.trim(); if (!k) { $("aiErr").textContent = "Paste the key first"; return; } save(aiP(), k); };
  $("aiKey").onkeydown = (e) => { if (e.key === "Enter") $("aiKeySave").click(); };
  $("aiKey").oninput = () => { $("aiErr").textContent = ""; hush(aiP()); };
  $("aiKeyDel").onclick = async () => { const p = aiP(); try { await api("/api/ai/key", {platform: p, key: ""}); hush(p); await load(true); } catch (e) { $("aiErr").textContent = e.message; } };
  $("aiStepsBtn").onclick = () => { const p = aiP(); if (!open.delete(p)) open.add(p); draw(); };
  $("aiSteps").onclick = async (e) => {
    const b = e.target.closest("[data-copy]"); if (!b) return;
    try { await navigator.clipboard.writeText(b.dataset.copy); b.textContent = "Copied"; } catch (x) { b.textContent = "Press Ctrl+C"; getSelection().selectAllChildren(b.previousSibling); }
    setTimeout(() => { b.textContent = "Copy"; }, 1500);
  };

  // ---- does it answer
  async function test() {
    const p = aiP(); if (busy) return;
    if ($("aiKey").value.trim() && S.ai[p].via === "api") { $("aiErr").textContent = "Save the key first, then test it"; return; }
    busy = p; $("aiErr").textContent = ""; hush(p);
    try {
      const r = await api("/api/ai/test", {platform: p});
      say(p, "ok", "✓ " + name(p) + " Answered in " + (r.ms / 1000).toFixed(1) + " s", r.service + "’s service replied, using " + (r.model || "its own choice of model") + ". Checked " + new Date().toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"}) + ".");
    } catch (e) { const i = e.info || {}; say(p, "warn", "✕ " + (i.title || "The Test Couldn’t Run"), i.what || e.message); }
    busy = ""; draw(); load(true).catch(() => {});
  }
  for (const b of document.querySelectorAll(".ai-test")) { b.type = "button"; b.onclick = test; }
  window.aiTest = test;
  draw();
})();
