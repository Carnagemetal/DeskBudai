// DeskBudai app: the layout. The usual controls move into its tabs at start-up; then Home,
// pane sizes, text size and light or dark mode. Runs after app.js and uses its globals.

// ---- Title Case ----
(() => {
  const SMALL = new Set("a an and as at but by for from in into nor of on or per the to vs with".split(" "));
  window.titleCase = (t) => { let first = true; return t.replace(/[^\s]+/g, (w, at) => {
    const start = first || /^[(“"‘]/.test(w); first = /[:.?!]$/.test(w);
    const bare = w.replace(/^[(“"‘]+/, "");
    const last = at + w.length >= t.trimEnd().length && t.trim().includes(" ");
    if (!start && !last && SMALL.has(bare.toLowerCase().replace(/[^a-z]/g, ""))) return w;
    if (/[A-Z0-9_\\/]/.test(bare) || /\.\w/.test(bare)) return w; // names, versions, files
    return w.slice(0, w.length - bare.length) + (bare.charAt(0).toUpperCase() + bare.slice(1)).replace(/-([a-z])(?=[a-z]{2})/g, (_, c) => "-" + c.toUpperCase()); }); };
})();

// ---- moving the controls into the tabs ----
// The usual controls move into the new tabs while it's on, and back to exactly where they were when
// it's switched off, so both looks share one set of settings and handlers.
(() => {
  const card = (id) => $(id).closest(".card");
  const line = (id) => $(id).closest(".line");
  let moved = [], renamed = [], made = [];
  function add(tag, text, target, before) { const e = document.createElement(tag); e.textContent = text; target.insertBefore(e, before || null); made.push(e); return e; }
  function move(node, target, before) {
    if (!node) return;
    moved.push({node, parent: node.parentNode, next: node.nextSibling});
    target.insertBefore(node, before || null);
  }
  /** A drop-down banner with a card's controls in it. */
  function banner(id, title, hint, target, from) {
    const d = document.createElement("details"); d.className = "integ"; d.id = id;
    d.innerHTML = '<summary><b></b><span class="pill"></span><span class="sum-hint"></span></summary><div class="integ-body"></div>';
    d.querySelector("b").textContent = title; d.querySelector(".pill").id = id + "Pill"; d.querySelector(".sum-hint").textContent = hint;
    target.append(d); if (from) { from.classList.add("bare"); move(from, d.lastChild); } return d;
  }
  function rename(el, text) { renamed.push({el, text: el.textContent}); el.textContent = text; }
  function enter() {
    // Pages and buttons
    move($("startPage"), $("pbStart")); $("startPage").setAttribute("aria-label", "Page open on start up");
    move($("btnCrumb"), $("pbSlots")); move($("slots"), $("pbSlots"));
    move($("pageApps"), $("pbOpts"));
    move($("edEmpty"), $("ownAt")); move($("editor"), $("ownAt"));
    move($("library"), $("rmAt"));
    move($("libDone"), $("library"), $("libCats")); move($("btnInfo"), $("library"), $("libCats"));
    rename($("library").querySelector("p.hint"), "Click one to use it, or drag it onto any place.");
    // Appearance: the face, then the display
    const [style, eyes] = $("s-face").querySelectorAll(":scope > .card"), scr = $("s-display").querySelector(":scope > .card");
    banner("apStyle", "Face style", "how the eyes look and move", $("s-appearance"), style).open = true;
    banner("apEyes", "Eye colour", "pick one, or keep the style's", $("s-appearance"), eyes);
    const mo = line("motion");
    banner("apScreen", "Screen and sleep", "brightness, and when it goes dark", $("s-appearance"), scr);
    move($("idleBox"), banner("apIdle", "Idle animations", "what it does by itself, and how often", $("s-appearance")).querySelector(".integ-body"));
    move($("partyBox"), banner("apParty", "Celebrations", "confetti for things that go well", $("s-appearance")).querySelector(".integ-body"));
    move(mo, banner("apMotion", "Motion and touch", "when it's moved, tapped or held", $("s-appearance")).querySelector(".integ-body"));
    move($("tapBox"), mo.parentElement); move($("apTapTest"), $("s-appearance"));
    // Sound: the bot and this PC side by side, then a banner for each of the rest
    const hear = card("wkPhrase");
    if (/AI page/.test($("wakeHint").textContent)) rename($("wakeHint"), "Holding the face to talk works either way.");
    rename($("wakeName"), "Listen for the wake word"); move(line("wake"), $("sdBotIn"));
    for (const n of [line("wkPhrase"), $("wkErr")]) move(n, $("vWakeAt"));
    hear.hidden = true;
    for (const id of ["vcmd", "vquiet", "aictl"]) move(line(id), $("vCmdAt"));
    const say = card("speak");
    for (const id of ["speak", "voice", "pace", "langs", "sayText"]) move(line(id), $("vSayAt"));
    move($("mixRows"), $("sdWhere"));
    move($("sndErr"), $("vSayAt")); say.hidden = true;
    for (const id of ["vol", "cues"]) move(line(id), $("sdBotOut"));
    line("vol").classList.add("wide"); rename(line("cues").querySelector("b"), "Beeps"); $("volV").after($("vol"));
    move(card("vList"), $("voicesDlgAt"));
    // AI and usage
    const at = $("s-aiusage");
    banner("auConn", "Connection", "your plan, or an API key", at, $("aiConnect")); // (aisetup.js names it for the AI that's picked)
    banner("auModel", "Model and effort", "how clever, and how quick", at, card("aiModel"));
    banner("auUse", "Usage", "short-term and weekly, for every AI", at, $("aiuUse")); $("auUsePill").textContent = "All Your AIs";
    move($("usageCards"), $("aiuUseAt")); move($("uGemLine"), $("aiuUseAt")); move(card("uLive"), $("aiuUse"));
    // Settings and updates
    move($("updCard"), $("devUpdAt"));
  }
  // the app has one layout: the usual controls move into its tabs once, at start-up
  window.pbTitle = () => { let p = null; try { p = pages && pages[btnPage]; } catch (e) {} $("pbTitle").textContent = p ? p.title + ": " + p.buttons.length + " of 6" : "none yet";
    const {list} = p ? cur() : {}; $("rmHint").textContent = !p ? "Add a button page first" : $("rmBox").open ? "Click one to use it for button " + Math.min(btnSlot + 1, list.length + (list[btnSlot] ? 0 : 1)) : "Open the list: media, Spotify, timers, AI and more"; };
  $("btnPageSel").onchange = (e) => goButtonPage(+e.target.value);
  // the two ways to set up a button: opening one closes the other
  $("rmBox").addEventListener("toggle", () => { if ($("rmBox").open) $("ownBox").open = false; pbTitle(); });
  $("ownBox").addEventListener("toggle", () => { if ($("ownBox").open) $("rmBox").open = false; });
  // choosing an empty place opens the ready-made list
  $("slots").addEventListener("click", (e) => { if (e.target.closest(".slot.empty")) $("rmBox").open = true; pbTitle(); });
  // dialogs
  for (const d of document.querySelectorAll(".bdlg")) d.addEventListener("click", (e) => { if (e.target.closest("[data-close]") || e.target === d) d.close(); });
  $("moreVoices").onclick = () => $("voicesDlg").showModal();
  $("devGuide").onclick = () => { setGuide(!betaGuide); showSection("device"); };
  $("devWizard").onclick = () => $("wzOpen").click();
  document.querySelector("#s-home").addEventListener("click", (e) => { const b = e.target.closest("[data-go]"); if (!b) return; if (b.dataset.go === "device") subTab("device", 0); showSection(b.dataset.go); });
  $("hUpdApp").onclick = () => $("updInstall").click();
  $("hUpdBot").onclick = () => $("updFwBtn").click();

  // ---- Home ----
  // Quick settings are stand-ins for the usual controls (same values, same saving)
  const QUICK = [
    ["vol", "Volume", "wide", "How loud the bot's own speaker is. Its side buttons change this too."],
    ["bright", "Brightness", "wide", "How bright the bot's screen is."],
    ["studioOn", "Studio mode", (on) => on ? "Wake word paused" : "Off", "Keeps DeskBudai out of the way of music and video work: it pauses the wake word and calms the companion."],
    ["wake", "Listen for the wake word", () => (S.voice && S.voice.wake_phrase) || "Hey Desk bot", "Lets the bot listen for its wake word. Off, you can still hold its face to talk."],
  ];
  const proxies = {};
  for (const [id, label, note, tip] of QUICK) {
    const o = $(id), box = document.createElement("div"); let c;
    const send = (ev, k) => { o[k] = c[k]; o.dispatchEvent(new Event(ev)); };
    if (o.type === "checkbox") {
      box.innerHTML = '<div class="hq1"><span></span><label class="switch"><input type="checkbox"><span></span></label></div>'; c = box.querySelector("input");
      box.querySelector("span").append(titleCase(label), document.createElement("small"));
      c.onchange = () => send("change", "checked");
    } else if (o.tagName === "SELECT") {
      box.innerHTML = "<small></small><select></select>"; box.firstChild.textContent = label; c = box.lastChild; c.onchange = () => send("change", "value");
    } else {
      box.className = "wide"; box.innerHTML = '<div class="hq1"><span></span><em></em></div><input type="range">'; box.querySelector("span").textContent = label; c = box.lastChild;
      c.min = o.min; c.max = o.max; c.step = o.step; c.oninput = () => { send("input", "value"); box.querySelector("em").textContent = c.value + "%"; }; c.onchange = () => send("change", "value");
    }
    c.setAttribute("aria-label", label); c.setAttribute("aria-description", tip); box.dataset.tip = tip;
    proxies[id] = c; $("hQ").append(box);
  }
  function renderQuick() {
    for (const [id, , note] of QUICK) {
      const c = proxies[id], o = $(id), box = c.closest("#hQ > div");
      if (c.tagName === "SELECT" && c.innerHTML !== o.innerHTML) c.innerHTML = o.innerHTML;
      if (document.activeElement !== c || c.type === "checkbox") { if (c.type === "checkbox") c.checked = o.checked; else c.value = o.value; }
      c.disabled = o.disabled; box.classList.toggle("off", !!o.disabled);
      if (c.type === "range") box.querySelector("em").textContent = o.disabled ? "–" : c.value + "%";
      else if (c.type === "checkbox") box.querySelector("small").textContent = note(o.checked);
    }
  }
  function renderHero() {
    const d = S.desktop || {}, up = S.connected, comp = !!(d.on && d.connected);
    $("heroT").textContent = up ? "Your Bot Is Awake" : comp ? "Your Companion Is Awake" : "Your Bot Isn't Connected";
    $("heroS").textContent = up ? "Connected, with everything working." : comp ? "It's in its window on this PC. The bot on your desk isn't connected." : "Plug it in, or check it's on the same Wi-Fi as this PC.";
  }
  /** A card's lines: [name, percent or null for no bar, words, how bad high is (false = it isn't)]. */
  function lines(at, list) {
    const box = $(at), all = list.filter(Boolean), key = all.map((r) => r[0] + (r[1] == null)).join();
    if (box.dataset.k !== key) {
      box.dataset.k = key; box.textContent = "";
      for (const [n, p] of all) { const el = document.createElement("div"); el.className = "hl" + (p == null ? " words" : ""); el.innerHTML = "<span></span>" + (p == null ? "" : '<div class="track"><i></i></div>') + "<b></b>"; el.firstChild.textContent = n; box.append(el); }
    }
    all.forEach(([n, p, t, warn], i) => { const el = box.children[i]; el.lastChild.textContent = t; el.title = n + ": " + t;
      if (p != null) { const b = el.querySelector("i"); b.style.width = Math.max(0, Math.min(100, p)) + "%"; b.className = warn === false ? "" : p >= 90 ? "bad" : p >= 75 ? "warn" : ""; } });
  }
  const pillOf = (id, t, ok) => { $(id).textContent = t; $(id).className = "pill" + (ok ? " ok" : ""); };
  const size = (b) => b >= 1073741824 ? (b / 1073741824).toFixed(b >= 10737418240 ? 0 : 1) + " GB" : b >= 1048576 ? (b / 1048576).toFixed(b >= 10485760 ? 0 : 1) + " MB" : Math.round(b / 1024) + " KB";
  const ofSize = (a, b) => { const [y, u] = size(b).split(" "), one = {GB: 1073741824, MB: 1048576, KB: 1024}[u], x = a / one; return (x >= 10 || u === "KB" ? Math.round(x) : x.toFixed(1)) + " of " + y.replace(/\.0$/, "") + " " + u; };
  function renderAiCard() {
    const plat = (S.ai && S.ai.platform) || "claude", u = U && U[plat], me = (S.ai && S.ai[plat]) || {}, w = (u && u.windows) || {}, t = u && u.tokens;
    pillOf("hAiPill", u ? u.name : plat, u && u.ready);
    const tok = (x) => fmtN(x.in + x.out) + " tokens", api_ = me.via === "api";
    const lim = (n, x) => [[n, x ? x.pct : 0, x ? (x.full ? "Used up" : Math.round(x.pct) + "%") : "–"], ["Resets", null, x && x.resets_at ? fmtAt(x.resets_at) : "Not started"]];
    const cap = (s) => s ? s[0].toUpperCase() + s.slice(1) : "";
    lines("hAiAt", [...(api_ ? [["Paid by", null, "API key, by use"]] : [...(w.month && !w.five_hour && !w.seven_day ? lim("Monthly limit", w.month) : [...lim("5-hour limit", w.five_hour), ...lim("Weekly limit", w.seven_day), ...((u && u.scopes) || []).flatMap((x) => lim(x.label.replace(/ Limit$/, " limit"), x))]), ["Plan", null, (u && (u.plan ? u.plan + (plat === "claude" && u.plan_set === "auto" ? ", says Claude Code" : "") : u.plan_doubt && "Pick it under Usage")) || "Not known yet"]]),
      ["Model and effort", null, (cap(me.model) || "Default") + ", " + ({xhigh: "extra high"}[me.effort] || me.effort || "automatic")],
      ...(t ? [api_ && ["Bot, last hour", null, tok(t.hour)], ["Bot, last 5 hours", null, tok(t.five_hour)], ["Bot, this week", null, tok(t.week)]] : [])]);
  }
  let pc = null;
  function renderPcCard() {
    const u = pc; pillOf("hPcPill", u ? Math.round(u.pc_cpu) + "%" : "…");
    if (!u) return;
    const p = u.pc || {}, deg = (t) => t == null ? "" : ", " + Math.round(t) + " °C", net = (k) => k >= 1024 ? (k / 1024).toFixed(1) + " MB/s" : Math.round(k) + " KB/s";
    lines("hPcAt", [["Processor", u.pc_cpu, Math.round(u.pc_cpu) + "%" + deg(p.cpu_temp)], p.gpu != null && ["Graphics", p.gpu, p.gpu + "%" + deg(p.gpu_temp)],
      ["Memory", 100 * u.pc_mem / u.total, ofSize(u.pc_mem, u.total)], p.vram != null && ["Video memory", p.vram, p.vram + "%"], p.disk != null && ["Disk", p.disk, p.disk + "% full"],
      p.down != null && ["Network down", null, net(p.down)], p.up != null && ["Network up", null, net(p.up)],
      ["DeskBudai", null, u.cpu.toFixed(1) + "%, " + size(u.mem)]]);
  }
  // which bot the figures are of
  let hBot = "";
  $("hBotSel").onchange = (e) => { hBot = e.target.value; renderBotCard(); };
  function renderBotCard() {
    const l = ((S.bots && S.bots.list) || []).filter((b) => !b.blocked), b = l.find((x) => x.id === hBot) || l.find((x) => x.main), sel = $("hBotSel"), names = l.map((x) => [x.id, x.name + (l.length > 1 ? ", " + x.room : "")]);
    if (sel.dataset.k !== JSON.stringify(names)) { sel.dataset.k = JSON.stringify(names); sel.replaceChildren(...names.map(([v, t]) => new Option(t, v))); }
    if (b) sel.value = b.id;
    const on = b ? b.connected : S.connected, d = b && !b.main ? (b.live || {}).settings : dev, y = on && d && d.sys;
    $("hBotName").textContent = "The Bot" + (b ? ": " + b.name : "");
    if (!y) { pillOf("hBotPill", on ? "Connected" : "Not connected", on); lines("hBotAt", [["Address", null, (b && b.live && b.live.peer) || (b && !b.main ? "–" : S.peer || "–")], ((d && d.version) || (b && b.version)) && ["Firmware", null, (d && d.version) || b.version], ["Figures", null, on ? "Waiting for the bot" : "When it's connected"]]); return; }
    const sig = y.rssi == null ? 0 : Math.max(0, Math.min(100, Math.round((y.rssi + 90) * 100 / 60)));
    const tight = y.ram_pct >= 90 || y.cpu >= 95 || y.temp >= 80 || (y.rssi != null && y.rssi < -78);
    pillOf("hBotPill", tight ? "Working hard" : "All good", !tight);
    lines("hBotAt", [["Processor", y.cpu, y.cpu + "%"], ["Memory", y.ram_pct, ofSize(y.ram_used, y.ram_size)],
      ["Extra memory", y.psram_pct, ofSize((y.psram_chip || 0) * (y.psram_pct || 0) / 100, y.psram_chip || 0)], ["Storage", y.flash_pct, ofSize(y.image_size, y.slot_size)],
      ["Wi-Fi", sig, y.rssi == null ? "–" : y.rssi + " dBm", false], ["Chip", y.temp == null ? 0 : y.temp * 100 / 85, y.temp == null ? "–" : y.temp + " °C"],
      y.fps && ["Screen", null, y.fps + " frames/s"], ["Firmware, uptime", null, [d.version, y.uptime].filter(Boolean).join(", ")]]);
  }
  $("wcChat2").onclick = () => $("deskChat").click();
  $("wcPop2").onclick = () => $("deskPop").click();
  // each banner says how it's set, so there's no need to open it to look
  function renderVoiceTab() {
    const v = S.voice || {}, set = (id, t, ok) => { $(id).textContent = t; $(id).className = "pill" + (ok ? " ok" : ""); };
    const picked = (id) => $(id).selectedOptions[0] ? $(id).selectedOptions[0].textContent : "";
    const wake = $("wake").checked && !$("wake").disabled;
    set("vWakePill", wake ? "“" + (v.wake_phrase || "Hey Desk bot") + "”" : "Off", wake);
    const c = $("vcmd").checked, a = $("aictl").checked; set("vCmdPill", c && a ? "All on" : c || a ? "Partly on" : "Off", c || a);
    const pk = !!v.parakeet, getting = S.job === "install_parakeet";
    const on = pk && !v.parakeet_ask && v.questions_with !== "whisper";
    set("vSttPill", on ? "Parakeet" : "Whisper", on);
    $("pkAsk").hidden = !v.parakeet_ask || S.job === "speech_firewall";
    $("pkState").textContent = getting ? "Downloading and unpacking. This takes a few minutes." : pk ? "Downloaded and ready. The model is by NVIDIA (CC BY 4.0)." : "Not downloaded yet: about 500 MB, once.";
    $("pkGet").hidden = pk; $("pkGet").disabled = getting || !!S.job && !S.job.startsWith("install_");
    set("vSayPill", $("speak").value === "off" ? "Silent" : picked("voice").replace(/ \(.*/, "") || "On", $("speak").value !== "off");
  }
  function renderBanners() {
    const set = (id, t, ok) => { $(id).textContent = t; $(id).className = "pill" + (ok ? " ok" : ""); }, on = !!dev, pick = (id) => $(id).querySelector('[aria-pressed="true"]');
    const st = pick("styles"), ey = pick("swatches");
    set("apStylePill", on && st ? (st.querySelector("b") || st).textContent.trim() : "Not connected"); set("apEyesPill", !on ? "Not connected" : dev.eye < 0 ? "The style's own" : ey && ey.title || "Your own");
    set("apScreenPill", on ? $("bright").value + "%" : "Not connected"); if (S.party) set("apPartyPill", S.party.on ? "On" : "Off", S.party.on); set("apMotionPill", !on ? "Not connected" : $("motion").checked ? "On" : "Off", on && $("motion").checked);
    const pl = (S.ai && S.ai.platform) || "claude", u = U && U[pl], sel = aiP(), me = S.ai && S.ai[sel];
    set("auModelPill", (me && me.model) || "Default");
  }
  // whose pages and buttons
  function renderPbWho() {
    const d = S.desktop || {}, desk = pbFor === "desk", own = !!d.own_pages, room = pbOne() && pbSrc() === S; // (a bot that has the shared pages: nothing to change here)
    const l = window.botRoomList ? botRoomList() : [], at = $("pbForAt"), sig = JSON.stringify([l, pbFor]);
    $("pbRooms").hidden = desk || l.length < 2; $("pbRoomOwn").hidden = !pbOne(); $("pbRoomSel").value = room ? "" : "1";
    if (at.dataset.k !== sig) {
      const had = at.contains(document.activeElement); at.dataset.k = sig; at.textContent = "";
      for (const [id, t] of [["bot", "All Bots"], ...l]) { const b = document.createElement("button"); b.type = "button"; b.textContent = t; b.setAttribute("aria-pressed", String(pbFor === id)); b.onclick = () => setPbFor(id); at.append(b); if (had && pbFor === id) b.focus(); }
    }
    for (const b of $("pbWho").children) b.setAttribute("aria-pressed", String((b.dataset.v === "desk") === desk));
    $("pbH").textContent = desk ? "The companion's pages and buttons" : "Pages and buttons";
    $("pbLead").textContent = desk ? "What the Windows Companion shows when you drag across its screen." : "Set the pages you swipe through, then the buttons on each.";
    $("pbStartHint").textContent = desk ? "The page the companion shows when it starts." : "The page the bot shows when it switches on.";
    $("pbOwn").hidden = !desk; $("deskOwnPages").checked = $("deskOwnPages2").checked = own;
    $("pbOwnHint").textContent = own ? "Changes here don't touch the bot's pages. Switch it off to share the bot's again; these are kept." : "The companion shows the bot's pages now. Switch this on to give it its own, starting with a copy.";
    for (const id of ["pbStrip", "pbButtons", "pbThumbs"]) if ($(id)) $(id).hidden = desk && !own || room;
    if ((desk && !own || room) && $("pbAbout")) $("pbAbout").hidden = true;
    // only a page of buttons has the picker beside it: showing it for a fixed page made the page jump back up
    $("pbSide").hidden = betaTab !== "pb" || (desk && !own) || room || selRow[0] !== "p" || !pages[+selRow.slice(1)];
    $("wcPagesPill").textContent = own ? "Its own" : "Same as the bot"; $("wcPagesPill").className = "pill" + (own ? " ok" : "");
    $("wcEditPages").disabled = !own; $("wcPop2").disabled = $("deskPop").hidden || $("deskPop").disabled; $("wcChat2").disabled = $("deskChat").disabled; $("wcPop2").hidden = $("deskPop").hidden;
  }
  $("pbWho").onclick = (e) => { const b = e.target.closest("button"); if (b) setPbFor(b.dataset.v); };
  $("deskOwnPages").onchange = $("deskOwnPages2").onchange = async (e) => {
    try { await api("/api/config", {desktop: {own_pages: e.target.checked}}); setSaved("ok", "Saved"); await load(); } catch (er) { setSaved("err", er.message); renderPbWho(); }
  };
  window.ownPages = async (id, on) => {
    try { await api("/api/config", {bot_pages: {[id]: {own_pages: on}}}); setSaved("ok", "Saved"); await load(); return true; } catch (er) { setSaved("err", er.message); renderPbWho(); return false; }
  };
  $("pbRoomSel").onchange = (e) => ownPages(pbFor, !!e.target.value);
  $("wcEditPages").onclick = () => { showSection("pb"); setPbFor("desk"); };
  window.renderHome = () => {
    if (!S) return;
    renderParty(); renderHero(); renderPbWho(); renderVoiceTab(); renderBanners(); renderQuick(); renderForget(); if (window.drawOverview) { drawOverview(); drawSound(); drawConnect(); } renderAiCard(); renderPcCard(); renderBotCard();
    const appUpd = !$("updInstall").hidden, botUpd = !$("updFwBtn").hidden;
    $("hUpd").hidden = !(appUpd || botUpd || updProg);
    $("hUpdApp").disabled = $("hUpdBot").disabled = !!S.job;
    $("hUpdApp").hidden = !appUpd; $("hUpdBot").hidden = !botUpd;
    $("hUpdT").textContent = !appUpd && !botUpd ? "Updates" : appUpd && botUpd ? "Updates are ready for the app and the bot" : appUpd ? "An update for DeskBudai is ready" : "A firmware update for the bot is ready";
    $("hUpdS").textContent = appUpd ? $("updText").textContent : $("updFw").textContent;
  };
  setInterval(() => { if (betaTab === "home") renderHome(); }, 2000);
  let using = false;
  async function measure() {
    if (using || !$("devUse").open || betaTab !== "device" || document.hidden) return;
    using = true;
    try {
      const u = await api("/api/own-use"), gb = (b) => b >= 1073741824 ? (b / 1073741824).toFixed(1) + " GB" : Math.round(b / 1048576) + " MB";
      $("usePill").textContent = u.cpu.toFixed(1) + "% · " + gb(u.mem);
      $("useNow").textContent = "Right now: " + u.cpu.toFixed(1) + "% of this PC's processor (" + u.cores + " threads) and " + gb(u.mem) + " of its " + gb(u.total) + " of memory.";
      const kv = $("useKv"); kv.textContent = "";
      for (const p of u.parts.sort((a, b) => b.mem - a.mem)) for (const [i, t] of [p.name, p.cpu.toFixed(1) + "%", gb(p.mem)].entries()) { const c = document.createElement(i ? "div" : "span"); c.textContent = t; if (i) c.style.textAlign = "right"; kv.append(c); }
    } catch (e) { $("useNow").textContent = e.message; }
    using = false;
  }
  // the same figures on Home, with the whole PC's beside them
  async function measureHome() {
    if (using || betaTab !== "home" || document.hidden) return;
    using = true;
    try { pc = await api("/api/own-use?pc=1"); renderPcCard(); } catch (e) { /* the next look will do */ }
    using = false;
  }
  setInterval(measureHome, 5000); setTimeout(measureHome, 600); window.measureHome = measureHome;
  $("devUse").addEventListener("toggle", measure); setInterval(measure, 4000);
  try { enter(); } catch (e) { console.error(e); }
  showSection("home");
})();

// ---- Integrations: cards that can be searched, each opening its own view ----
(() => {
  const sec = $("s-integrations"), svg = (p) => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + p + "</svg>";
  const IC = {
    cal: '<rect x="3.5" y="5" width="17" height="15.5" rx="3"/><path d="M3.5 10h17M8 3v4M16 3v4"/>', sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2"/>',
    timer: '<circle cx="12" cy="13" r="8"/><path d="M12 9v4M9 2h6"/>', cup: '<path d="M5 9h12v6a5 5 0 01-5 5h-2a5 5 0 01-5-5zM17 10h2a2.5 2.5 0 010 5h-2M9 3v3M13 3v3"/>',
    note: '<path d="M9 18V5l11-2v13"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="17.5" cy="16" r="2.5"/>', rec: '<circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.5" fill="currentColor"/>',
    pic: '<rect x="3.5" y="4.5" width="17" height="15" rx="3"/><circle cx="9" cy="10" r="1.6"/><path d="M5 18l5-5 3 3 3-3 3 3"/>', film: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M8 5v14M16 5v14"/>', code: '<path d="M8 7l-5 5 5 5M16 7l5 5-5 5"/>', chat: '<path d="M4 5h16v11H9l-5 4z"/>',
    people: '<circle cx="9" cy="8" r="3.5"/><path d="M3 20a6 6 0 0112 0M16 5a3.5 3.5 0 010 7M18 14a6 6 0 013 6"/>', mic: '<rect x="9" y="3" width="6" height="11" rx="3"/><path d="M5 11a7 7 0 0014 0M12 18v3"/>',
    branch: '<circle cx="7" cy="6" r="2.5"/><circle cx="7" cy="18" r="2.5"/><circle cx="17" cy="8" r="2.5"/><path d="M7 8.5v7M17 10.5c0 4-6 3-9.5 5.5"/>', home: '<path d="M4 11l8-7 8 7v9H4z"/>',
    server: '<rect x="4" y="4" width="16" height="7" rx="2"/><rect x="4" y="13" width="16" height="7" rx="2"/><path d="M8 7.5h.1M8 16.5h.1"/>', net: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>',
  };
  // icon, what it's for, its own on and off switch (if it has one), the kind of button it gives
  const META = {
    inWeather: ["sun", "Now, the rest of today and the next five days.", null, "day"],
    inMedia: ["note", "Songs and videos from any app, on the bot."], inSpotify: ["note", "Like songs, shuffle, repeat and playlists.", null, "spotify"],
    inObs: ["rec", "Record, change scenes and go live.", null, "obs"], inRender: ["film", "The bot tells you when an export finishes."],
    inComfy: ["pic", "Make pictures on this PC by asking a bot.", "cfOn"],
    inPermit: ["code", "See what they're doing. Allow or Deny from the bot."], inDiscord: ["chat", "Mute, deafen and leave voice.", null, "discord"],
    inTeams: ["people", "Mute, camera, hand up and leave.", null, "teams"], inCalls: ["mic", "A light while any app is using the microphone.", "clOn"],
    inGithub: ["branch", "Reviews, builds and celebrations.", null, "github"], inHa: ["home", "Lights, plugs, scenes and sensors.", null, "home_assistant"],
    inNas: ["server", "Pools, drive temperatures and alerts.", null, "truenas"], inTail: ["net", "Your own private network.", null, "tailscale"],
  };
  const groups = [...sec.querySelectorAll("details.igd")], cards = [...sec.querySelectorAll("details.integ:not(.igd)")];
  let view = null, mode = "all";
  const bar = document.createElement("div"); bar.id = "igBar";
  bar.innerHTML = '<input type="search" id="igFind" placeholder="Find an integration" aria-label="Find an integration"><div class="igchips" role="group" aria-label="Show"></div><p class="hint" id="igNone" hidden>Nothing matches. Try another word.</p>';
  const back = document.createElement("button"); back.id = "igBack"; back.className = "btn"; back.hidden = true; back.textContent = "‹ All Integrations";
  sec.querySelector(".lead").after(back, bar);
  sec.querySelector(".lead").textContent = "Apps and services the bot works with. Keys and sign-ins stay on this PC.";
  const chips = bar.querySelector(".igchips");
  for (const [id, label] of [["all", "All"], ["on", "On"], ...groups.map((g) => [g.id, g.querySelector("summary b").textContent])]) {
    const b = document.createElement("button"); b.type = "button"; b.className = "igchip"; b.dataset.v = id; b.dataset.label = titleCase(label);
    b.onclick = () => { mode = id; filter(); }; chips.append(b);
  }
  // what Basic is hiding (view.js sets the styles)
  const hidden = (d) => getComputedStyle(d).display === "none" && !d.classList.contains("out");
  window.igFilter = () => { for (const d of cards) d.classList.remove("out"); filter(); };
  const isOn = (d) => d.querySelector(":scope > summary > .pill").classList.contains("ok");
  function filter() {
    const q = $("igFind").value.trim().toLowerCase(); let n = 0;
    for (const g of groups) {
      let shown = 0;
      for (const d of g.querySelectorAll(":scope > .integ-body > details.integ")) {
        const text = (d.querySelector("summary b").textContent + " " + META[d.id][1] + " " + d.querySelector(".sum-hint").textContent).toLowerCase();
        const ok = !hidden(d) && (!q || text.includes(q)) && (mode === "all" || (mode === "on" ? isOn(d) : g.id === mode));
        d.classList.toggle("out", !ok); if (ok) shown++;
      }
      g.classList.toggle("out", !shown); if (shown && (q || mode !== "all")) g.open = true; n += shown;
    }
    $("igNone").hidden = !!n;
    for (const b of chips.children) {
      b.setAttribute("aria-pressed", String(b.dataset.v === mode));
      const g = groups.find((x) => x.id === b.dataset.v); b.hidden = !!g && [...g.querySelectorAll(":scope > .integ-body > details.integ")].every(hidden);
      const t = b.dataset.label + (b.dataset.v === "all" ? " " + cards.filter((d) => !hidden(d)).length : b.dataset.v === "on" ? " " + cards.filter((d) => isOn(d) && !hidden(d)).length : "");
      if (b.textContent !== t) b.textContent = t;
    }
  }
  $("igFind").oninput = filter;
  // each card's foot: its switch, or the button that opens it
  function foot() {
    for (const d of cards) {
      const [, , sw] = META[d.id], f = d.querySelector(".cfoot");
      if (sw) { const c = f.querySelector("input"); c.checked = $(sw).checked; continue; }
      const t = isOn(d) || d.querySelector(".pill").textContent === "Ready" ? "Open" : "Set Up";
      if (f.firstChild.textContent !== t) f.firstChild.textContent = t;
    }
    filter();
  }
  for (const d of cards) {
    const [icon, desc, sw] = META[d.id], sum = d.querySelector(":scope > summary");
    const i = document.createElement("span"); i.className = "cic"; i.innerHTML = svg(IC[icon]);
    const p = document.createElement("span"); p.className = "cdesc"; p.textContent = desc;
    const f = document.createElement("span"); f.className = "cfoot";
    if (sw) {
      f.innerHTML = '<label class="switch"><input type="checkbox"><span></span></label>'; const c = f.querySelector("input");
      c.setAttribute("aria-label", sum.querySelector("b").textContent);
      c.onchange = () => { $(sw).checked = c.checked; $(sw).dispatchEvent(new Event("change")); };
      f.onclick = (e) => e.stopPropagation();
    } else {
      f.innerHTML = '<button type="button" class="btn small"></button>';
      f.firstChild.onclick = (e) => { e.preventDefault(); e.stopPropagation(); open(d); };
    }
    sum.append(i, p, f);
    sum.addEventListener("click", (e) => { e.preventDefault(); if (view !== d) open(d); });
    d.addEventListener("toggle", () => { if (d.open && view !== d) open(d); else if (!d.open && view === d) close(); });
    d.open = false;
  }
  /** The ready-made buttons this one gives, to put on a page from here. */
  function buttons(d) {
    d.querySelector(".igbtns")?.remove();
    const type = META[d.id][3]; if (!type) return;
    let list = LIB.flatMap((c) => c[1]).filter((it) => it[2].type === type);
    if (type === "day") list = list.filter((it) => /weather/i.test(it[0] + " " + it[3]) === (d.id === "inWeather"));
    if (!list.length) return;
    const box = document.createElement("div"); box.className = "igbtns"; box.innerHTML = '<h3>Buttons It Gives You</h3><div></div><p class="hint" role="status"></p>';
    for (const [name, icon, action, what] of list) {
      const row = document.createElement("div"); row.className = "igbtn"; const key = document.createElement("span"); key.className = "key"; key.append(iconCanvas(icon, 13, "#ffffff"));
      const t = document.createElement("span"); t.textContent = name; t.title = what;
      const add = document.createElement("button"); add.type = "button"; add.className = "btn small"; add.textContent = "Add"; add.setAttribute("aria-label", "Add " + name);
      add.onclick = () => {
        const page = pages[btnPage] && pages[btnPage].buttons.length < 6 ? pages[btnPage] : pages.find((q) => q.buttons.length < 6);
        const msg = box.querySelector("p");
        if (!page) { msg.textContent = "Every page is full. Add one on Pages and Buttons."; return; }
        const b = {id: newBtnId(), label: name, icon, action: JSON.parse(JSON.stringify(action))}; freshIds(b.action.buttons);
        page.buttons.push(b); queueSave({pages}); renderAll(); msg.textContent = name + " is on your " + page.title + " page.";
      };
      row.append(key, t, add); box.children[1].append(row);
    }
    d.querySelector(":scope > .integ-body").append(box);
  }
  function open(d) {
    if (view && view !== d) close();
    view = d; d.open = true; d.classList.add("view"); const g = d.closest(".igd"); g.open = true; g.classList.add("has-view");
    sec.classList.add("viewing"); back.hidden = false; buttons(d); document.querySelector("main").scrollTop = 0;
  }
  function close() {
    const d = view; if (!d) return; view = null;
    d.classList.remove("view"); d.open = false; d.closest(".igd").classList.remove("has-view"); sec.classList.remove("viewing"); back.hidden = true; foot();
  }
  back.onclick = close;
  document.querySelector('nav button[data-s="integrations"]').addEventListener("click", close);
  for (const d of cards) new MutationObserver(foot).observe(d.querySelector(":scope > summary > .pill"), {childList: true, characterData: true, subtree: true, attributes: true});
  setInterval(() => { if (betaTab === "integrations") foot(); }, 1500);
  foot();
})();

// ---- Pages and buttons: the pages as little bot screens, the picker beside the page ----
(() => {
  const sec = $("s-pb"), strip = document.createElement("div"); strip.id = "pbThumbs"; strip.className = "card";
  strip.innerHTML = '<div class="pbhead"><h2>Your Pages</h2><span class="hint">In swipe order. Drag to move.</span></div><div class="thumbs"></div><div class="hrow" hidden><div class="hh"><b>Hidden Pages</b><small>Not on the bot. Press the eye to bring one back, or a page to look at it.</small><button type="button" class="btn small">Close</button></div><div class="thumbs"></div></div>';
  $("pbCols").before(strip); strip.querySelector(".pbhead").append($("pbStrip"));
  $("libTiles").after($("btnInfo"));
  const rail = document.createElement("div"); rail.className = "librail"; $("libCats").before(rail); rail.append($("libCats"), $("libTiles")); $("library").querySelector("p.hint").hidden = true;
  const row = strip.querySelector(".thumbs"), away = strip.querySelector(".hrow"), awayRow = away.querySelector(".thumbs"); let awayOpen = false;
  away.querySelector(".btn").onclick = () => { awayOpen = false; thumbs(); const b = row.querySelector(".morepages"); if (b) b.focus(); };
  const pic = (p) => '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + p + "</svg>";
  const EYE = pic('<path d="M2 12s3.6-6.5 10-6.5S22 12 22 12s-3.6 6.5-10 6.5S2 12 2 12z"/><circle cx="12" cy="12" r="2.8"/>'), SHUT = pic('<path d="M4 4l16 16M9.5 5.9A10 10 0 0 1 12 5.5c6.4 0 10 6.5 10 6.5a17 17 0 0 1-3 3.6M6 7.6A17 17 0 0 0 2 12s3.6 6.5 10 6.5a10 10 0 0 0 4.4-1"/>'),
    BIN = pic('<path d="M4 7h16M9 7V4.5h6V7M6.5 7l1 12.5h9L17.5 7M10.3 11v5M13.7 11v5"/>'), PEN = pic('<path d="M4 20l1-4L16.5 4.5l3 3L8 19z"/>');
  const pv = document.createElement("canvas"); pv.id = "pbPv"; pv.width = pv.height = 480; pv.setAttribute("role", "img"); pv.setAttribute("aria-label", "The page on the bot"); $("pbSlots").append(pv);
  const shownBox = document.createElement("label"); shownBox.id = "pbShown"; shownBox.innerHTML = '<span>Shown</span><span class="switch"><input type="checkbox" aria-label="Show this page"><span></span></span>';
  $("pbButtons").querySelector("summary").append(shownBox);
  const onBot = document.createElement("button"); onBot.type = "button"; onBot.id = "pbOnBot"; onBot.className = "btn small"; onBot.onclick = () => $("showOnBot").click(); $("pbSlots").append(onBot);
  $("pbButtons").querySelector("summary").addEventListener("click", (e) => { if (!e.target.closest("#pbShown")) e.preventDefault(); });
  $("pbButtons").open = true;
  const tabs = document.createElement("div"); tabs.id = "pbTabs";
  tabs.innerHTML = '<h2></h2><span class="seg"><button type="button" data-t="rmBox">Choose a Button</button><button type="button" data-t="ownBox">Change This One</button></span>';
  $("pbSide").prepend(tabs); $("pbSide").classList.add("card");
  const show = (id) => { $(id).open = true; $(id === "rmBox" ? "ownBox" : "rmBox").open = false; marks(); };
  tabs.querySelector("span").onclick = (e) => { const b = e.target.closest("button"); if (b) show(b.dataset.t); };
  const marks = () => { for (const b of tabs.querySelectorAll("button")) b.setAttribute("aria-pressed", String($(b.dataset.t).open)); };
  for (const id of ["rmBox", "ownBox"]) $(id).addEventListener("toggle", () => { if (!$("rmBox").open && !$("ownBox").open) show("rmBox"); marks(); });
  show("rmBox");
  let picked = false;
  const onButtons = () => selRow[0] === "p" && !!pages[+selRow.slice(1)];
  shownBox.querySelector("input").onchange = (e) => { if (!e.target.checked) awayOpen = true; showPage(selRow, e.target.checked); };
  // your own pages can be renamed: the pencil turns the title into a box
  const pen = document.createElement("button"), named = document.createElement("input"); pen.type = "button"; pen.id = "pbPen"; pen.innerHTML = PEN; pen.setAttribute("aria-label", "Rename This Page"); pen.title = "Rename This Page";
  named.type = "text"; named.id = "pbName"; named.maxLength = 24; named.hidden = true; named.setAttribute("aria-label", "Page name"); $("pbButtons").querySelector("summary b").after(named, pen);
  let naming = null;
  const stopNaming = (keep) => { const i = naming; if (i === null) return; naming = null; if (keep && pages[i]) renamePage(i, named.value); look(); };
  function rename() { if (!onButtons()) return; naming = +selRow.slice(1); named.value = pages[naming].title; look(); named.focus(); named.select(); }
  pen.onclick = rename; named.onblur = () => stopNaming(true);
  named.onkeydown = (e) => { if (e.key === "Enter" || e.key === "Escape") { e.preventDefault(); stopNaming(e.key === "Enter"); pen.focus(); } e.stopPropagation(); }; named.onkeyup = (e) => e.stopPropagation();
  function look() {
    const own = onButtons();
    $("slots").hidden = !own; pv.hidden = own; $("pbSide").hidden = !own || betaTab !== "pb" || $("pbButtons").hidden; $("pbCols").classList.toggle("one", !own);
    $("pbOpts").hidden = !own;
    const fixed = !own && !$("pbButtons").hidden; about.hidden = !fixed; $("pbCols").classList.toggle("fixed", fixed); if (fixed) tell();
    const b = $("pbButtons").querySelector("summary b"), name = selRow === "face" ? "Face" : pageName(selRow);
    if (b.textContent !== name) b.textContent = name;
    if (naming !== null && selRow !== "p" + naming) naming = null;
    b.hidden = naming !== null; named.hidden = naming === null; pen.hidden = !own || naming !== null;
    const sw = shownBox.querySelector("input"); shownBox.hidden = selRow === "face"; sw.checked = layout.order.includes(selRow); sw.disabled = selRow === "settings";
    onBot.textContent = titleCase($("showOnBot").textContent); onBot.disabled = $("showOnBot").disabled;
    if (own) { const list = cur().list; tabs.querySelector("h2").textContent = "Button " + Math.min(btnSlot + 1, list.length + 1, 6); }
    if (!own) { const x = pv.getContext("2d"); x.clearRect(0, 0, 480, 480); x.drawImage($("pv"), 0, 0); }
  }
  /** One page in miniature, with an eye to hide or show it and, if it's one of your own, a bin. */
  function tile(id, shown) {
    const w = document.createElement("div"), t = document.createElement("button"), name = id === "face" ? "Face" : pageName(id), own = id[0] === "p"; w.className = "tw" + (shown ? "" : " off");
    t.type = "button"; t.className = "thumb"; t.dataset.id = id; t.setAttribute("aria-pressed", String(selRow === id));
    const s = document.createElement("span"); s.className = "scr"; const c = document.createElement("canvas"); c.width = c.height = 480; c.setAttribute("aria-hidden", "true"); s.append(c);
    const l = document.createElement("span"); l.textContent = name; t.append(s, l); w.append(t);
    t.onclick = () => { picked = true; if (own) goButtonPage(+id.slice(1)); else { selRow = id; renderPages(); drawPreview(); } };
    if (id !== "face" && shown) {
      const mine = () => [...row.children].filter((x) => x.classList.contains("tw") && x.querySelector(".thumb").dataset.id !== "face");
      t.onpointerdown = (e) => drag.hold(e, w, mine, (from, to) => { const l = mine().map((x) => x.querySelector(".thumb").dataset.id).filter((x) => x !== id); dropPage(id, l[to]); });
      t.onkeydown = (e) => { if (e.altKey && (e.key === "ArrowLeft" || e.key === "ArrowRight")) { e.preventDefault(); const o = layout.order, i = o.indexOf(id), j = i + (e.key === "ArrowLeft" ? -1 : 1); if (j >= 0 && j < o.length) { [o[i], o[j]] = [o[j], o[i]]; queueSave({layout}); renderPages(); renderStart(); row.querySelector('[data-id="' + id + '"]').focus(); } } };
    }
    const corner = (does, icon, says, on) => { const b = document.createElement("button"); b.type = "button"; b.className = "tb " + does; b.dataset.id = id; b.dataset.does = does; b.innerHTML = icon; b.dataset.tip = says; b.setAttribute("aria-label", says); b.onclick = () => on(b); w.append(b); };
    if (id !== "face" && id !== "settings") corner("eye", shown ? EYE : SHUT, (shown ? "Hide " : "Show ") + name, () => { if (shown) awayOpen = true; showPage(id, !shown); });
    // (pressed twice: the first time it only asks)
    if (own) corner("bin", BIN, "Delete " + name, (b) => {
      if (b.classList.contains("armed")) { deletePage(+id.slice(1)); return; }
      const say = (on) => { b.classList.toggle("armed", on); b.dataset.tip = (on ? "Press Again to Delete " : "Delete ") + name; b.setAttribute("aria-label", b.dataset.tip); };
      say(true); setTimeout(() => say(false), 4000);
    });
    return w;
  }
  function thumbs() {
    if (!pages || !layout) return;
    const at = document.activeElement, back = strip.contains(at) && (at.dataset.does || at.dataset.id) ? [at.dataset.id, at.dataset.does || ""] : null;
    row.textContent = awayRow.textContent = "";
    for (const id of ["face", ...layout.order.filter((x) => x[0] !== "p" || pages[+x.slice(1)])]) row.append(tile(id, true));
    const hidden = allIds().filter((x) => !layout.order.includes(x));
    const add = document.createElement("button"); add.type = "button"; add.className = "thumb add"; add.innerHTML = '<span class="scr">+</span><span>Add a Page</span>';
    add.disabled = pages.length >= 12; add.title = add.disabled ? "Twelve pages is the most there can be" : ""; add.onclick = () => { picked = true; newPage(); rename(); }; row.append(add);
    away.hidden = !awayOpen || !hidden.length; for (const id of away.hidden ? [] : hidden) awayRow.append(tile(id, false));
    if (hidden.length && away.hidden) {
      const b = document.createElement("button"); b.type = "button"; b.className = "btn small morepages"; b.textContent = "Show Hidden Pages (" + hidden.length + ")"; b.onclick = () => { awayOpen = true; thumbs(); away.querySelector(".btn").focus({preventScroll: true}); }; row.append(b);
    }
    if (back) { const l = [...strip.querySelectorAll("[data-id]")], f = l.find((x) => x.dataset.id === back[0] && (x.dataset.does || "") === back[1]) || l.find((x) => x.dataset.id === selRow); if (f) f.focus({preventScroll: true}); }
    paint(); look();
  }
  // each tile is its page in miniature
  let asked = false;
  function paint() {
    if (betaTab !== "pb") return;
    for (const t of strip.querySelectorAll(".thumb[data-id]")) drawPage(t.querySelector("canvas").getContext("2d"), t.dataset.id);
    // the PC's figures are otherwise only fetched while their page is the one picked
    if (!asked && !pcNow && layout.order.includes("stats")) { asked = true; api("/api/own-use?pc=1").then((r) => { pcNow = r; paint(); }).catch(() => { asked = false; }); }
  }
  // a fixed page has no buttons to change, so it says what it is instead
  const ABOUT = {
    face: ["The bot's face. Its colours and style are under Bots.", "The bot"],
    settings: ["Volume, brightness and the wake word, changed by touching the screen.", "The bot"],
    stats: ["This PC's processor, graphics, memory, disk and network speeds.", "This PC"],
    system: ["The bot's own processor, memory, frame rate and Wi-Fi.", "The bot"],
    usage: ["How much of your AI plan or API allowance you've used.", "Your AI account"],
    music: ["The song or video that's playing, with buttons to control it.", "This PC, Jellyfin or Plex"],
    code: ["The AI chats and coding sessions that are active.", "Claude Code, Codex and others"],
    day: ["Today's events, tasks and reminders.", "Calendar"],
    notes: ["Your lists, notes and deadlines.", "Notes"],
    weather: ["The weather now and for the days ahead.", "A weather service"],
    groups: ["Your task groups: tap one to start it, or to end it.", "Task Groups"],
    nas: ["Your home server's storage, drives and alerts.", "TrueNAS"],
  };
  const about = document.createElement("div"); about.id = "pbAbout"; about.hidden = true;
  about.innerHTML = '<h2>About This Page</h2><p></p><dl></dl><div class="b"><button type="button" class="btn small">\u2039 Move Earlier</button><button type="button" class="btn small">Move Later \u203a</button><button type="button" class="btn small">Open on Start Up</button></div>';
  $("pbButtons").after(about);
  const [earlier, later, first] = about.querySelectorAll("button");
  const shift = (d) => { const o = [...layout.order], i = o.indexOf(selRow), j = i + d; if (i < 0 || !o[j]) return; [o[i], o[j]] = [o[j], o[i]]; layout.order = o; queueSave({layout}); renderPages(); renderStart(); drawPreview(); };
  earlier.onclick = () => shift(-1); later.onclick = () => shift(1);
  first.onclick = () => { layout.start = selRow; queueSave({layout}); renderStart(); about.dataset.key = ""; look(); };
  function tell() {
    const [what, from] = ABOUT[selRow] || ["", ""], i = layout.order.indexOf(selRow), face = selRow === "face", shown = face || i >= 0;
    const start = layout.order.includes(layout.start) ? layout.start : "face", on = pbFor === "desk" ? "the Companion" : "the Bot";
    const facts = [["Shown on " + on, shown ? "Yes" : "No, it's hidden"], ["Place in the Swipe Order", face ? "Always first" : i < 0 ? "Not in it" : (i + 2) + " of " + (layout.order.length + 1)],
      ["Opens on Start Up", start === selRow ? "Yes" : "No, " + (start === "face" ? "the Face" : pageName(start)) + " does"], ["Comes From", from]];
    const key = JSON.stringify([selRow, what, facts, i]); if (about.dataset.key === key) return; about.dataset.key = key;
    about.querySelector("p").textContent = "A built-in page, so it has no buttons to change. " + what;
    const dl = about.querySelector("dl"); dl.textContent = "";
    for (const [k, v] of facts) { const d = document.createElement("div"), t = document.createElement("dt"), e = document.createElement("dd"); t.textContent = k; e.textContent = v; d.append(t, e); dl.append(d); }
    earlier.disabled = i <= 0; later.disabled = i < 0 || i >= layout.order.length - 1; first.disabled = !shown || start === selRow;
  }
  // follow whatever the rest of the app redraws
  const after = (fn, then) => function (...a) { const r = fn.apply(this, a); then(); return r; };
  renderPages = after(renderPages, thumbs);
  renderSlots = after(renderSlots, () => { if (betaTab === "pb") look(); });
  drawPreview = after(drawPreview, () => { if (betaTab !== "pb") return; paint(); if (!onButtons()) look(); });
  showSection = after(showSection, () => {
    if (betaTab !== "pb") return;
    if (!picked && pages && pages.length) { picked = true; goButtonPage(btnPage); } else thumbs();
  });
  document.querySelectorAll("nav button").forEach((b) => b.onclick = () => showSection(b.dataset.s));
  $("pbWho").addEventListener("click", () => { picked = false; setTimeout(() => showSection("pb"), 0); });
})();

// ---- pane sizes and text size, remembered in this browser ----
(() => {
  const store = {
    get(k) { try { return localStorage.getItem(k); } catch (e) { return null; } },
    set(k, v) { try { v == null ? localStorage.removeItem(k) : localStorage.setItem(k, v); } catch (e) {} },
  };
  const root = document.documentElement, wrap = document.querySelector(".wrap");
  const zoom = () => +getComputedStyle(document.body).zoom || 1;
  // text size: everything in the app scales together
  const z = store.get("ui.zoom") || "1";
  root.style.setProperty("--z", z);
  $("textSize").value = [...$("textSize").options].some((o) => o.value === z) ? z : "1";
  $("textSize").onchange = (e) => { root.style.setProperty("--z", e.target.value); store.set("ui.zoom", e.target.value); };
  // which size a divider sets: the sections list, the preview, or the guide when it's open
  const varFor = (d) => d.dataset.pane === "nav" ? "--navw" : (wrap.classList.contains("guide-open") ? "--guidew" : "--asidew");
  const limits = {"--navw": [140, 320], "--asidew": [260, 640], "--guidew": [320, 900]};
  const apply = (v, px) => {
    if (px == null) { wrap.style.removeProperty(v); store.set("ui" + v, null); return; }
    const [lo, hi] = limits[v];
    const w = Math.round(Math.max(lo, Math.min(hi, px, window.innerWidth / zoom() - 360)));
    wrap.style.setProperty(v, w + "px"); store.set("ui" + v, String(w));
  };
  for (const v of Object.keys(limits)) { const w = store.get("ui" + v); if (w) wrap.style.setProperty(v, w + "px"); }
  for (const d of document.querySelectorAll(".divider")) {
    const pane = () => d.dataset.pane === "nav" ? wrap.querySelector("nav") : wrap.querySelector("aside");
    d.addEventListener("pointerdown", (e) => {
      e.preventDefault(); d.setPointerCapture(e.pointerId);
      const v = varFor(d), x0 = e.clientX, w0 = pane().getBoundingClientRect().width / zoom();
      d.classList.add("drag"); document.body.classList.add("resizing");
      const move = (ev) => { const dx = (ev.clientX - x0) / zoom(); apply(v, d.dataset.pane === "nav" ? w0 + dx : w0 - dx); };
      const up = () => { d.classList.remove("drag"); document.body.classList.remove("resizing"); d.removeEventListener("pointermove", move); d.removeEventListener("pointerup", up); d.removeEventListener("pointercancel", up); };
      d.addEventListener("pointermove", move); d.addEventListener("pointerup", up); d.addEventListener("pointercancel", up);
    });
    d.addEventListener("dblclick", () => apply(varFor(d), null));
    d.addEventListener("keydown", (e) => {
      if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
      e.preventDefault();
      const w = pane().getBoundingClientRect().width / zoom(), step = e.shiftKey ? 40 : 10;
      const grow = (e.key === "ArrowRight") === (d.dataset.pane === "nav");
      apply(varFor(d), w + (grow ? step : -step));
    });
  }
})();

// ---- light or dark, remembered in this browser (until chosen, it follows Windows) ----
(() => {
  const root = document.documentElement;
  let t = null; try { t = localStorage.getItem("ui.theme"); } catch (e) {}
  const dark = () => t ? t === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  const show = () => { if (t) root.dataset.theme = t; else delete root.dataset.theme; root.dataset.mode = dark() ? "dark" : "light"; $("themeSel").value = t || ""; if (typeof drawPreview === "function") drawPreview(); };
  const set = (v) => { t = v || null; try { t ? localStorage.setItem("ui.theme", t) : localStorage.removeItem("ui.theme"); } catch (e) {} show(); };
  $("themeSel").onchange = (e) => set(e.target.value);
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", show);
  show();
})();

// ---- Headings, banners, tabs and buttons in Title Case, wherever their words come from ----
(() => {
  const WHERE = "nav button, main h1, h2, summary > b, .own > summary, .btn, .seg button, .cat > span, .gtabs button, .lib-h, .sub, .grouph, .rm b, #aiWays .chip";
  const fix = (el) => { let lead = true; for (const n of el.childNodes) { if (n.nodeType !== 3 || !n.nodeValue.trim()) continue; const t = titleCase(n.nodeValue); if (t !== n.nodeValue) n.nodeValue = t; lead = false; } };
  // ready-made buttons too: their names go on to the bot
  const names = (it) => { it[0] = titleCase(it[0]); (it[2].buttons || []).forEach((b) => { b.label = titleCase(b.label); }); };
  LIB.forEach((c) => c[1].forEach(names));
  document.querySelectorAll(WHERE).forEach(fix);
  new MutationObserver((list) => { for (const m of list) {
    const el = (m.target.nodeType === 3 ? m.target.parentElement : m.target); if (!el) continue;
    if (el.matches(WHERE)) fix(el);
    for (const n of m.addedNodes) if (n.nodeType === 1) { if (n.matches(WHERE)) fix(n); n.querySelectorAll(WHERE).forEach(fix); }
  } }).observe(document.body, {childList: true, characterData: true, subtree: true});
})();
