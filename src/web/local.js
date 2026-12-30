// DeskBudai app: Local AI (Ollama), the last row of Platform and Connection (platform.js puts its cards there): switching it on, installing it, its models, who answers first, and
// the documents it may work on. All of it is the bridge's to do and check (src/ollama.rs, src/docs.rs). Runs before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls, label) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; if (label) b.setAttribute("aria-label", label); return b; };
  const line = (label, hint, ...n) => { const small = el("small", "", hint), r = el("div", "line", el("div", "what", el("b", "", label), small), ...n); r.small = small; return r; };
  const sw = (label, key) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.setAttribute("aria-label", label); i.onchange = () => set({[key]: i.checked}); s.input = i; return s; };
  const pill = (t, ok) => el("span", "pill" + (ok ? " ok" : ""), t);
  function card(id, title, hint, ...body) {
    const p = pill(""), d = el("details", "integ"); d.id = id; d.open = true; p.hidden = true;
    d.append(el("summary", "", el("b", "", title), p, el("span", "sum-hint", hint)), el("div", "integ-body", ...body)); $("auUse").before(d);
    d.pill = (t, ok) => { p.textContent = t; p.hidden = !t; p.className = "pill" + (ok ? " ok" : ""); };
    d.show = (on) => d.classList.toggle("lo-off", !on);
    d.hint = d.querySelector(".sum-hint");
    return d;
  }
  // sizes and what they're good for, from ollama.com's own pages (December 2026)
  const GET = [["qwen3.5:4b", "4.0 GB · quickest, good for short requests"], ["qwen3.5:9b", "6.6 GB · recommended for 16 GB cards"], ["deepseek-r1:8b", "5.2 GB · reasoning"]];
  const gb = (n) => (n / 1e9).toFixed(1) + " GB";
  let L = null, installing = 0, testing = "", tested = {};

  const err = el("p", "err"); err.id = "loErr"; err.setAttribute("role", "alert");
  const use = sw("Use a Local AI", "on"), main = card("loMain", "Local AI (Ollama)", "optional: an AI that runs on this PC", line("Use a Local AI", "Free to use, works without internet and keeps your words on this PC. Off until you turn it on.", use), err);

  const put = btn("Install Ollama", install, "primary"), prog = line("Ollama", "", put), gpu = line("Your Graphics Card", ""), where = line("Where Models Go", "", btn("Change", () => op({op: "folder"}), "", "Change where models go"));
  const bar = el("div", "bar", el("div")), barLine = el("p", "hint"), stop = btn("Cancel", async () => { try { await api("/api/build/cancel", {}); } catch (e) { fail(e); } }), going = el("div", "lo-prog", bar, el("div", "lo-under", barLine, stop));
  bar.setAttribute("role", "progressbar"); bar.setAttribute("aria-label", "Installing Ollama");
  const queued = el("div", "dl-here"); queued.dataset.dl = "install_ollama"; queued.dataset.waiting = "1"; queued.hidden = true; const inst = card("loGet", "Install Ollama", "one press, no admin rights", prog, gpu, where, going, queued);

  const have = el("div"), models = card("loModels", "Models", "every model in Ollama, including your own", have);
  const offer = el("div"), other = el("input"), pbar = el("div", "bar", el("div")), pline = el("p", "hint"), pull = el("div", "lo-prog", pbar, el("div", "lo-under", pline, btn("Cancel", () => op({op: "stop"}), "", "Cancel the download"))), ended = el("p", "hint");
  other.type = "text"; other.maxLength = 120; other.placeholder = "Another model’s name"; other.setAttribute("aria-label", "Another model’s name"); other.spellcheck = false; pbar.setAttribute("role", "progressbar"); pbar.setAttribute("aria-label", "Downloading a model"); ended.setAttribute("aria-live", "polite");
  const more = btn("Download", () => { const m = other.value.trim(); if (m) get(m); else other.focus(); }, "", "Download the model named here"); other.onkeydown = (e) => { if (e.key === "Enter") more.click(); };
  const fetch_ = card("loFetch", "Get a Model", "pick one, or type any name from ollama.com", offer, el("div", "aiask", other, more), pull, ended);

  const picks = {}, job = (key, label, hint) => { const s = el("select"); s.setAttribute("aria-label", "Model for " + label); s.onchange = () => set({[key]: s.value}); picks[key] = s; const r = line(label, hint, el("div", "mdrop", s)); r.classList.add("wrap"); return r; };
  const join = sw("Join Ask All and Compare Notes", "join");
  const jobs = card("loJobs", "A Model for Each Job", "change any of them", job("model", "Everyday Requests", "Loose wording, short questions"), job("think", "Harder Thinking", "Only when you ask it to think, such as “think hard about…”"), job("docs_model", "Documents", "Summaries and edits"),
    line("Join Ask All and Compare Notes", "The local model answers alongside the others.", join));

  const WHO = [["first", "Local First", "cloud only when it has to"], ["ask", "Always Ask Me Before the Cloud", "Allow or Deny each time"], ["only", "Local Only", "nothing goes to a cloud AI"]];
  const seg = el("div", "chips"), steps = el("div", "lo-steps"), label = sw("Show Which One Answered", "label"), slow = sw("If the Local Model Is Slow or Off", "slow"); seg.setAttribute("role", "group"); seg.setAttribute("aria-label", "Who answers");
  for (const [v, t] of WHO) { const b = el("button", "chip", t); b.type = "button"; b.dataset.v = v; b.onclick = () => set({who: v}); seg.append(b); }
  const slowLine = line("If the Local Model Is Slow or Off", "", slow);
  const who = card("loWho", "Who Answers", "", seg, steps, line("Show Which One Answered", "A small label under each reply in the Companion’s chat box.", label), slowLine);

  const always = () => pill("Always On", true);
  const safe = card("loSafe", "Safety", "what a local model may do",
    line("Ask Before Risky Actions", "Closing apps, saving over files, pressing your buttons and Home Assistant need Allow, on the bot or the Companion. No answer in 30 seconds means Deny.", always()),
    line("Local Models Only", "Ollama’s own cloud models and DeepSeek’s online service are not offered.", always())); safe.pill("On", true);

  const work = sw("Let the Local AI Work on Documents", "docs"), dirs = el("div"), add = btn("Add a Folder", () => op({op: "add"})), keep = sw("Keep the Old Version", "keep_old"), in_ = el("div", "", dirs, el("div", "toolbar", add), line("Kinds of File", "Text and Markdown can be edited. Word files can be read; changes save as a new copy."), line("Keep the Old Version", "The document as it was goes in a folder called Old Versions, before every save.", keep));
  const docs = card("loDocs", "Documents", "read, edit and save with your local AI", line("Let the Local AI Work on Documents", "Only in the folders below. Nothing in them goes to the cloud.", work), in_);
  const ask = el("input"), go = btn("Ask", tryIt, "primary"), sheet = el("div"), out = el("p", "hint"); ask.type = "text"; ask.maxLength = 1000; ask.placeholder = "Add a budget line to my holiday plan"; ask.setAttribute("aria-label", "Something about one of your documents"); ask.onkeydown = (e) => { if (e.key === "Enter" && !go.disabled) tryIt(); }; out.setAttribute("aria-live", "polite"); sheet.setAttribute("aria-live", "polite");
  const tryCard = card("loTry", "Try It", "name the document, and say what you’d like done", el("div", "aiask", ask, go), sheet, out);

  // ---- doing things
  const fail = (e) => { err.textContent = String(e.message || e).replace(/^./, (c) => c.toUpperCase()); if (document.body.dataset.tab === "aiusage" && err.textContent) err.scrollIntoView({block: "nearest"}); };
  async function op(v) { err.textContent = ""; try { L = await api("/api/local", v); draw(); return L.said; } catch (e) { fail(e); load(); } }
  function set(x) { return op({op: "set", set: x}); }
  async function get(m) { await op({op: "get", model: m}); if (!err.textContent) other.value = ""; }
  async function install() { err.textContent = ""; installing = 1; draw(); try { if ((await api("/api/build", {what: "install_ollama"})).waiting) { installing = 0; draw(); } } catch (e) { installing = 0; fail(e); draw(); } }
  async function test(m) { testing = m; delete tested[m]; draw(); const t = await op({op: "test", model: m}); testing = ""; tested[m] = t || err.textContent; if (!t) err.textContent = ""; draw(); }
  async function tryIt() {
    const t = ask.value.trim(); if (!t) return ask.focus();
    go.disabled = true; go.textContent = "Working…"; out.textContent = ""; err.textContent = "";
    try { const r = await api("/api/local", {op: "doc", text: t}); L = r; out.textContent = r.said; } catch (e) { out.textContent = String(e.message || e).replace(/^./, (c) => c.toUpperCase()); }
    go.disabled = false; go.textContent = "Ask"; draw();
  }
  async function load() { try { L = await api("/api/local"); draw(); } catch (e) { /* the page says so when the bridge is away */ } }
  window.loLoad = load; window.loState = () => L;
  /** What the bridge says as it goes: a model's download, the installer's, and that it's over. */
  window.loHear = (e) => {
    if (e.k === "local") { if (document.body.dataset.tab === "aiusage") load(); }
    else if (e.k === "pull") { if (L && L.pull) { L.pull.pct = e.pct; if (e.pct) L.pull.line = e.pct > 99 ? "Finishing" : "Downloading"; drawPull(); } else load(); }
    else if (e.k === "log") { const m = /^\s*Ollama: (\d+)%/.exec(e.line || ""); if (m) { installing = +m[1]; drawBar(); } else if (/installing Ollama/.test(e.line || "")) { installing = 100; drawBar(); } }
    else if (e.k === "job" && e.name === "install_ollama") { installing = e.state === "running" ? installing || 1 : 0; if (e.state !== "running" && e.state !== "ok") fail(e.said || e.msg || "Ollama wasn’t installed"); load(); }
  };

  // ---- showing it
  function drawBar() {
    going.hidden = !installing; if (!installing) return;
    bar.firstElementChild.style.width = Math.min(installing, 100) + "%"; bar.setAttribute("aria-valuenow", Math.min(installing, 100));
    barLine.textContent = installing >= 100 ? "Installing Ollama. This takes a minute or two." : "Downloading Ollama" + (installing > 1 ? ", " + installing + "%" : "") + ".";
  }
  function drawPull() {
    const p = L.pull; pull.hidden = !p; if (!p) return;
    pbar.firstElementChild.style.width = p.pct + "%"; pbar.setAttribute("aria-valuenow", p.pct); pline.textContent = p.line + " " + p.model + ", " + p.pct + "%.";
  }
  const CAN = [["vision", "sees pictures"], ["thinking", "thinks longer"], ["tools", "can use tools"]];
  let drawnWait = 0, tick = 0;
  function drawSheet() {
    const w = L.waiting, now = w ? w.id : 0; clearInterval(tick);
    if (now !== drawnWait) {
      drawnWait = now; sheet.textContent = "";
      if (w) {
        const say = (what) => { for (const b of sheet.querySelectorAll("button")) b.disabled = true; op({op: "answer", id: w.id, what}); };
        const l = w.lines.map(([m, t]) => el("div", m === "+" ? "new" : m === "-" ? "gone" : m ? "gap" : "", m === ".." ? "…" : (m === "+" ? "+ " : m === "-" ? "− " : "  ") + t));
        if (w.more) l.push(el("div", "gap", "And " + w.more + " more lines."));
        const left = el("p", "hint lo-left"), b = el("div", "toolbar");
        if (!w.word) b.append(btn("Allow and Save", () => say("allow"), "primary"));
        b.append(btn("Save as a Copy", () => say("copy"), w.word ? "primary" : ""), btn("Deny", () => say("deny"), "danger"));
        sheet.append(el("div", "lo-sheet", el("b", "", w.file), el("pre", "", ...l)), ...(w.said ? [el("p", "hint", w.said)] : []), b, left);
      }
    }
    if (w) { const left = sheet.querySelector(".lo-left"), f = () => { left.textContent = "No answer means Deny. " + Math.max(0, Math.round(w.until - Date.now() / 1000)) + " seconds left."; }; f(); tick = setInterval(f, 1000); }
  }
  function draw() {
    if (!L) return;
    const on = L.on, up = L.installed, any = L.models.length > 0, live = on && up;
    use.input.checked = on; main.pill(!on ? "Off" : !up ? "Not Installed" : !any ? "No Model Yet" : L.running ? "On" : "Not Running", on && any && L.running);
    inst.pill(up ? "Installed" : "Not Installed", up); inst.hint.textContent = up ? L.running ? "running" : "not running" : "one press, no admin rights";
    prog.small.textContent = up ? L.running ? "It’s running, for this PC only." : on ? "It isn’t running just now." : "It starts when you turn Local AI on." : "About 4 GB of disk for the program, plus each model. Downloaded from Ollama’s own page on GitHub.";
    put.textContent = up ? "Start It" : "Install Ollama"; put.hidden = up && (L.running || !on); put.disabled = !!installing || !up && !!S.job && !S.job.startsWith("install_"); put.onclick = up ? () => op({op: "start"}) : install; drawBar();
    gpu.hidden = !L.card; if (L.card) gpu.small.textContent = L.card.name + ", " + L.card.gb + " GB. " + L.card.says; where.small.textContent = L.folder;
    for (const c of [models, fetch_, jobs, who, safe, docs]) c.show(live); tryCard.show(live && L.docs);
    models.pill(L.models.length + " Installed", any);
    have.replaceChildren(...L.models.map((m) => {
      const can = CAN.filter(([k]) => m.can.includes(k)).map((c) => c[1]);
      const t = btn(testing === m.name ? "Testing…" : "Test", () => test(m.name), "", "Test " + m.name), x = btn("Remove", () => { if (confirm("Remove " + m.name + " from this PC? You can download it again.")) op({op: "remove", model: m.name}); }, "danger", "Remove " + m.name); t.disabled = !!testing;
      const r = line(m.name + (m.own ? " (your own)" : ""), [gb(m.size), ...(can.length ? can : ["found in Ollama"])].join(" · "), t, x);
      if (tested[m.name]) r.querySelector(".what").append(el("small", "lo-test", tested[m.name])); return r;
    }), ...(any ? [] : [el("p", "hint", L.running ? "None yet. Download one below." : "Start Ollama to see them.")]));
    offer.replaceChildren(...GET.map(([m, t]) => { const got = L.models.some((x) => x.name === m), b = got ? pill("Installed", true) : btn("Download", () => get(m), "", "Download " + m); if (!got) b.disabled = !!L.pull; return line(m, t, b); }));
    more.disabled = !!L.pull; drawPull(); ended.textContent = L.ended ? L.ended.msg.replace(/^[a-z]/, (c) => L.ended.ok ? c : c.toUpperCase()) + "." : ""; ended.hidden = !L.ended;
    for (const k in picks) { const s = picks[k]; s.replaceChildren(...L.models.map((m) => new Option(m.name, m.name))); s.value = L.jobs[k]; s.disabled = !any; }
    join.input.checked = L.join || L.who === "only"; join.input.disabled = L.who === "only";
    const w = WHO.find((x) => x[0] === L.who) || WHO[0]; who.pill(w[1], true); who.hint.textContent = w[2];
    for (const b of seg.children) b.setAttribute("aria-pressed", String(b.dataset.v === L.who));
    const cloud = L.who === "only" ? ["3", "Cloud: Never", "Questions it can’t answer aren’t passed on.", "off"] : ["3", "Cloud: " + L.cloud, (L.who === "ask" ? "Only when you press Allow. " : "") + "Live facts and hard questions. Uses your main Companion’s AI.", "cloud"];
    steps.replaceChildren(...[["1", "Set Phrases on This PC", "“Set a timer”, “add milk”. No AI at all.", ""], ["2", "Local Model", "Loose wording and short questions.", "local"], cloud].map(([n, t, s, c]) => el("div", "lo-step " + c, el("i", "", n), el("div", "", el("b", "", t), el("small", "", s)))));
    label.input.checked = L.label; slow.input.checked = L.slow && L.who !== "only"; slow.input.disabled = L.who === "only"; slowLine.small.textContent = L.who === "only" ? "Not with Local Only." : "Go to the cloud after 20 seconds" + (L.who === "ask" ? ", if you allow it." : ".");
    work.input.checked = L.docs; docs.pill(L.docs ? "On" : "Off", L.docs); in_.hidden = !L.docs; keep.input.checked = L.keep_old;
    dirs.replaceChildren(...L.folders.map((f) => line(f.split(/[\\/]/).filter(Boolean).slice(-2).join("\\"), f, btn("Remove", () => set({folders: L.folders.filter((x) => x !== f)}), "danger", "Stop using " + f))), ...(L.folders.length ? [] : [el("p", "hint", "No folder yet, so it can’t open anything.")]));
    drawSheet(); if (window.localRow) localRow();
  }
  if (window.showSection) { const was = window.showSection; window.showSection = (s) => { const r = was(s); if (document.body.dataset.tab === "aiusage") load(); return r; }; }
})();
