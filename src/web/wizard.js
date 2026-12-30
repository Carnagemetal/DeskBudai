// The setup wizard: one question (Desk Bot, This PC or Both), then only the steps that needs.
(() => {
const KINDS = {
  bot: {name: "Desk Bot", text: "The bot on your desk. Needs the board and a USB-C cable.", steps: ["speech", "ai", "connect"], time: "The first time takes a while, mostly waiting"},
  pc: {name: "This PC", text: "The Windows Companion. No board needed.", steps: ["speech", "ai", "sound"], time: "A few minutes"},
  both: {name: "Both", text: "The bot, and the Companion on this PC too.", steps: ["speech", "ai", "connect", "sound"], time: "The Companion turns on by itself"},
};
const STEPS = {speech: "Speech", ai: "Choose the AI", connect: "Connect Your Bot", sound: "Sound"};
const get = async (url) => { const r = await fetch(url); if (!r.ok) throw new Error(await r.text()); return r.json(); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let kind = "bot", at = "start", look = {usb: [], nets: []}, run = null, msg = {}, err = "", lines = [], showLog = false;
let typed = {}, plat = null, via = null, outs = [], later = false, soundOk = false, meter = null, lookTimer = 0;

const open = () => $("wizard").open;
const sp = () => ((SU && SU.tools) || {}).speech || {};
const tools = () => (SU && SU.tools) || {};
const needTools = () => S.source && !(tools().cargo && tools().esp_toolchain && tools().espflash);
function done(id) {
  if (id === "speech") return !!(sp().stt && sp().tts && sp().wake_stt);
  if (id === "ai") { const p = S.ai.platform, c = S.ai[p]; return c.via === "api" || keyOnly(p) ? !!S.ai.info[p].key || S.ai.info[p].env_key : !!(aiStatus && aiStatus[p] && aiStatus[p].signed_in); }
  if (id === "connect") return !!S.connected;
  return soundOk || (!!S.app.setup_done && !S.app.setup_for);
}
const row = (cls, mark, title, sub, right = "") => `<div class="wz-row${cls === "bad" ? " bad" : ""}"><span class="wz-n ${cls}">${mark}</span><div class="what"><b>${title}</b><small>${sub}</small></div>${right}</div>`;
const tick = (ok, title, sub, right) => row(ok ? "ok" : "now", ok ? "✓" : "!", title, sub, ok ? "" : right);
const btn = (id, label, main, off) => `<button class="btn ${main ? "primary" : "small"}" id="${id}"${off ? " disabled" : ""}>${label}</button>`;
const job = (what, label) => S.job === what ? `<span>Working…</span>${btn("wzStop", "Stop")}` : `<button class="btn primary" data-job="${what}"${S.job ? " disabled" : ""}>${label}</button>`;
// where the bar of one of these goes (downloads.js). It has its own Stop
const here = (what) => `<div class="dl-here" data-dl="${what}" data-bare="1" hidden></div>`;

function screen() {
  if (at === "start") {
    return `<h1 id="wzTitle">What Are You Setting Up?</h1><p class="lead">You can add the other one later.</p><div class="wz-picks">` +
      Object.entries(KINDS).map(([k, v]) => `<button class="wz-pick" data-kind="${k}" aria-pressed="${k === kind}"><b>${v.name}</b><p>${v.text}</p><ol>${v.steps.map((x) => `<li>${STEPS[x]}</li>`).join("")}</ol><small>${v.time}</small></button>`).join("") +
      `</div><div class="wz-foot">${btn("wzLater", "Finish Later")}<span class="sp"></span>${btn("wzGo", "Start", true)}</div>`;
  }
  let h = "";
  if (at === "speech") {
    h = `<h1 id="wzTitle">Speech</h1><p class="lead">So you can talk to it and hear it answer. Everything runs on this PC.</p>` +
      row(done("speech") ? "ok" : "now", done("speech") ? "✓" : "!", "Speech and Voice", done("speech") ? "Ready" : "About 600 MB to download", done("speech") ? "" : job("install_speech", "Install Speech")) + here("install_speech");
  } else if (at === "ai") {
    const p = plat || S.ai.platform, c = S.ai[p], how = keyOnly(p) ? "api" : (via || c.via), info = S.ai.info[p], cs = aiStatus && aiStatus[p], tool = p === "chatgpt" ? "codex" : "claude";
    h = `<h1 id="wzTitle">Choose the AI</h1><p class="lead">Pick who it asks. You can change it later on AI and Usage.</p><div class="chips" role="group" aria-label="AI platform">${AIS.map((x) => `<button class="chip" data-plat="${x}" aria-pressed="${x === p}">${S.ai.info[x].name}</button>`).join("")}</div>`;
    if (!keyOnly(p)) h += `<div class="chips" role="group" aria-label="How to connect"><button class="chip" data-via="cli" aria-pressed="${how === "cli"}">Sign In With My Plan</button><button class="chip" data-via="api" aria-pressed="${how === "api"}">Use an API Key</button></div>`;
    if (how === "cli") {
      h += tick(!!(tools().node || (cs && cs.installed)), "Node.js", "Needed to install the sign-in tool", job("install_node", "Install")) + here("install_node");
      h += tick(!!(cs && cs.installed), p === "claude" ? "Claude Code" : "Codex", "Signs in with your plan", job("install_" + tool, "Install")) + here("install_" + tool);
      h += tick(!!(cs && cs.signed_in), "Signed In", cs && cs.detail ? esc(cs.detail) : "Opens a browser window", btn("wzSignin", "Sign In", false, !(cs && cs.installed)) + btn("wzCheck", "Check Again"));
    } else {
      h += tick(!!(info.key || info.env_key), "API Key", info.key ? "Saved: " + esc(info.key) : "Paste it here", `<input type="password" id="wzKey" autocomplete="off" aria-label="API key">${btn("wzSaveKey", "Save Key")}`);
    }
    h += `<div class="wz-foot">${btn("wzTest", "Ask a Test Question")}<span>${msg.ai || ""}</span></div>`;
  } else if (at === "connect") {
    h = run ? progress() : connect();
  } else if (at === "sound") h = sound();
  const i = KINDS[kind].steps.indexOf(at), last = i === KINDS[kind].steps.length - 1;
  const next = at === "connect" && !done("connect") ? (run ? "" : btn("wzSetUp", "Set Up My Bot", true, !look.usb.length || !!S.job)) :
    btn("wzNext", at === "sound" ? "Sounds Good" : last ? "Finish" : "Next", true, !done(at) && at !== "sound");
  return h + `<p class="err" role="alert">${esc(err)}</p><div id="wzLog" aria-label="Details"${showLog ? "" : " hidden"}></div><div class="wz-foot">${btn("wzBack", "Back")}${btn("wzLater", "Finish Later")}${lines.length ? btn("wzDetails", showLog ? "Hide Details" : "Show Details") : ""}<span class="sp"></span>${done(at) || at === "sound" || last && !run ? "" : btn("wzSkip", "Skip for Now")}${next}</div>`;
}

const addresses = () => [...new Set([...(SU && SU.ip ? [SU.ip] : []), ...((SU && SU.pc_addresses) || [])])];
const usualIp = () => typed.wzIp || ((SU && SU.pc_addresses) || [])[0] || (SU && SU.ip) || "";
const ssidNow = () => typed.wzSsid ?? ((SU && SU.ssid) || look.ssid || "");
function connect() {
  const usb = look.usb, ssid = ssidNow(), saved = SU && SU.has_password && ssid === SU.ssid;
  const fiveOnly = look.here && look.nets.length && !look.nets.includes(look.here);
  return `<h1 id="wzTitle">Connect Your Bot</h1><p class="lead">Plug it in, type your Wi-Fi password, press one button.</p>` +
    (S.connected ? row("ok", "✓", "Your Bot Is Connected", "Nothing else to do here") : "") +
    row(usb.length ? "ok" : "now", usb.length ? "✓" : "!", usb.length ? "Bot Found on USB" : "Plug In the Bot", usb.length ? "Ready" : "Use a USB-C data cable. It’s found by itself.",
      usb.length > 1 ? `<select id="wzPort" aria-label="Which board">${usb.map((p) => `<option${p === (typed.wzPort || S.app.serial_port) ? " selected" : ""}>${esc(p)}</option>`).join("")}</select>` : "") +
    row(ssid ? "ok" : "now", ssid ? "✓" : "!", "Wi-Fi Name", fiveOnly ? "This PC is on 5 GHz, which the bot can’t use: pick a 2.4 GHz network" : "The bot needs a 2.4 GHz network",
      `<input type="text" id="wzSsid" list="wzNets" maxlength="32" spellcheck="false" aria-label="Wi-Fi name" value="${esc(ssid)}"><datalist id="wzNets">${look.nets.map((n) => `<option value="${esc(n)}">`).join("")}</datalist>`) +
    row("now", "!", "Wi-Fi Password", saved ? "Saved: leave blank to keep it" : "The bot checks it before you move on",
      `<input type="${typed.show ? "text" : "password"}" id="wzPass" maxlength="63" autocomplete="off" aria-label="Wi-Fi password">${btn("wzShow", typed.show ? "Hide" : "Show")}`) +
    row(usualIp() ? "ok" : "now", usualIp() ? "✓" : "!", "This PC", "Address found. The bot looks again if your router changes it.",
      typed.change ? `<select id="wzIp" aria-label="This PC's address">${addresses().map((a) => `<option${a === usualIp() ? " selected" : ""}>${esc(a)}</option>`).join("")}</select>` : btn("wzChange", "Change"));
}

function progress() {
  const list = [...(S.source ? [["tools", "Get the Tools", "The first time takes 10 to 20 minutes"]] : []), ["flash", "Put DeskBudai on the Bot", "A few minutes"], ["wifi", "Join Wi-Fi", "Up to a minute"], ["pc", "Find This PC", "A few seconds"]];
  const now = list.findIndex((x) => x[0] === run.step);
  return `<h1 id="wzTitle">${run.step === "done" ? "Your Bot Is Ready" : "Setting Up Your Bot"}</h1><p class="lead">${run.step === "done" ? "It’s connected to this PC." : "You can close this window: it carries on while the app is open."}</p>` +
    list.map(([id, title, wait], i) => {
      if (run.step === "done" || i < now) return row("ok", "✓", title, "Done");
      if (i > now) return row("", i + 1, title, "Waiting");
      if (run.bad) return row("bad", "!", esc(run.bad.title), esc(run.bad.text),
        (run.bad.password ? `<input type="password" id="wzPass" maxlength="63" autocomplete="off" aria-label="Wi-Fi password">` : "") + btn("wzAgain", "Try Again", true) + btn("wzChangeNet", "Change Details"));
      return row("now", i + 1, title, wait, run.step === "tools" && S.job ? btn("wzStop", "Stop") : "") + (id === "tools" ? here("install_esp install_espflash") : "");
    }).join("");
}

function sound() {
  const d = S.desktop || {}, st = d.state || {}, up = !!(d.on && d.connected), out = (S.voice && S.voice.output) || "bot";
  const mics = [["", "This PC’s usual microphone"], ...(kind === "both" ? [["bot", "The Bot’s Microphone"]] : []), ...(st.mics || []).map((m) => [m, m])];
  const sel = (id, list, val, label) => `<select id="${id}" aria-label="${label}">${list.map(([v, t]) => `<option value="${esc(v)}"${v === val ? " selected" : ""}>${esc(t)}</option>`).join("")}</select>`;
  let h = `<h1 id="wzTitle">Set Up Your Sound</h1><p class="lead">Pick what you hear it on and what it hears you with, then try both.</p>`;
  if (kind === "both") h += `<div class="chips" role="group" aria-label="Where sounds play">${[["bot", "The Bot"], ["pc", "This PC"], ["mixed", "Mixed"]].map(([k, n]) => `<button class="chip" data-out="${k}" aria-pressed="${out === k}">${n}</button>`).join("")}</div>`;
  if (kind === "pc" || out !== "bot") h += row("ok", "✓", "Output", "Which speakers or headset", sel("wzOut", [["", "Windows’ default output"], ...outs.map((o) => [o, o])], S.voice.pc_device || "", "Output") + btn("wzPlay", "Play Test"));
  if (!d.supported) return h + row("now", "!", "Windows Companion", "It works on Windows only");
  if (!up) return h + row("now", "!", "Starting the Companion", "Its microphone and volume appear here in a moment");
  h += row("ok", "✓", "Input", st.mic === "bot" ? "Talk to the bot" : "Press Try It and say something: the bars should move",
    (st.mic === "bot" ? "" : `<span class="wz-meter" id="wzMeter">${"<i></i>".repeat(14)}</span>` + btn("wzMic", "Try It")) + sel("wzIn", mics, st.mic || "", "Input"));
  h += row("", "♪", "Volume", "The Companion’s answers and sounds", `<input type="range" id="wzVol" min="0" max="100" value="${+(st.volume ?? 60)}" aria-label="Volume">`);
  h += row("", "?", "Wake Word", "Listen for “" + esc((S.voice && S.voice.wake_phrase) || "Hey Desk bot") + "” on this PC. Keeps the microphone on.", `<label class="switch"><input type="checkbox" id="wzWake"${st.wake ? " checked" : ""} aria-label="Wake word"><span></span></label>`);
  return h;
}

function render() {
  if (!open()) return remind();
  const f = document.activeElement, id = f && f.closest("#wzBody") ? f.id : "", pos = id && f.selectionStart;
  for (const k of ["wzPass", "wzKey"]) if ($(k)) typed[k] = $(k).value;
  $("wzBody").innerHTML = screen(); dlPaint();
  for (const k of ["wzPass", "wzKey"]) if ($(k)) $(k).value = typed[k] || "";
  const log = $("wzLog"); if (log) { for (const [t, c] of lines) { const d = document.createElement("div"); d.textContent = t; d.className = c; log.append(d); } log.scrollTop = log.scrollHeight; }
  if (id && $(id)) { $(id).focus(); if (typeof pos === "number") $(id).setSelectionRange(pos, pos); }
  remind();
}

// Home says what's left, until it's done or put away for now
function remind() {
  const k = KINDS[S && S.app && S.app.setup_for], box = $("wzRemind");
  if (!box) return;
  const left = k && SU ? k.steps.filter((x) => !done(x)) : [];
  box.hidden = later || !left.length || open();
  $("wzLeft").textContent = left.map((x) => STEPS[x]).join(", ") + (left.length === 1 ? " is left." : " are left.");
}

async function save(body) { await api("/api/config", body); await load(true); }
async function tryIt(fn) { err = ""; try { await fn(); } catch (e) { err = e.message; } render(); }
async function refreshLook() {
  try { look = await get("/api/setup/look"); } catch (e) {}
}
// while waiting for a cable or for the Companion, look again every few seconds
function watch() {
  clearInterval(lookTimer);
  lookTimer = setInterval(async () => {
    if (!open()) return clearInterval(lookTimer);
    if (at === "connect" && !run) { const was = JSON.stringify(look); await refreshLook(); if (was !== JSON.stringify(look) && !/^(INPUT|SELECT)$/.test(document.activeElement.tagName)) render(); }
    if (at === "sound" && $("wzBody").textContent.includes("Starting the Companion")) { await load(true); render(); }
  }, 2500);
}

async function go(step) {
  at = step; err = ""; msg = {}; stopMeter();
  render(); watch();
  if (step === "connect") { await refreshLook(); render(); }
  if (step === "sound") tryIt(async () => {
    if (S.desktop && S.desktop.supported && !S.desktop.on) await api("/api/desktop", {on: true});
    outs = (await get("/api/audio-devices")).devices || [];
    await load(true);
  });
}
const firstLeft = () => KINDS[kind].steps.find((x) => !done(x)) || KINDS[kind].steps[0];

async function openIt(k) {
  kind = k || S.app.setup_for || "bot"; typed = {}; plat = via = null; err = ""; msg = {}; showLog = false; soundOk = false;
  if (!(run && run.step !== "done")) { run = null; lines = []; }
  if (!open()) $("wizard").showModal();
  at = "start"; render();
  await loadSetup(); if (!aiStatus) await loadAiStatus();
  if (k) go(run ? "connect" : firstLeft()); else render();
}
function close(finished) {
  $("wizard").close(); stopMeter();
  const body = {setup_done: true};
  if (finished) body.setup_for = "";
  Object.assign(S.app, body);
  api("/api/config", {app: body}).catch(() => {});
  if (finished) setSaved("ok", "Setup finished");
  remind();
}

// ------------------------------------------------------------ one button for the bot ---
const fail = (title, text, password) => { run.bad = {title, text, password}; render(); };
async function startJob(what) { await api("/api/build", {what}); S.job = what; render(); }
async function writeNet() {
  const r = await api("/api/setup/write", {ssid: run.ssid, password: run.password, ip: run.ip, new_token: !(SU && SU.secrets_exists)});
  await loadSetup(); return r;
}
async function step(name) {
  run.step = name; run.bad = null; render();
  try {
    if (name === "tools") {
      await loadSetup();
      if (!needTools()) return step("flash");
      return await startJob(!tools().esp_toolchain ? "install_esp" : "install_espflash");
    }
    if (name === "flash") return await startJob("flash");
    if (name === "wifi") return await waitForBot();
  } catch (e) { fail("That Didn’t Start", e.message); }
}
async function waitForBot() {
  const me = run; let joined = 0;
  for (let i = 0; i < 40 && run === me; i++) {
    await load(true);
    if (S.connected) return finishBot();
    try {
      const s = await api("/api/setup/status", {port: me.port});
      if (run !== me) return;
      if (s.wifi === "password") return fail("The Bot Couldn’t Join " + me.ssid, "The password was turned down. Check it and try again. Nothing else needs redoing.", true);
      if (s.wifi === "missing" && i > 6) return fail("The Bot Can’t Find " + me.ssid, "Check the name, and that it’s a 2.4 GHz network within reach.");
      if (s.wifi === "ok") { joined++; if (me.step !== "pc") { me.step = "pc"; render(); } }
    } catch (e) {}
    if (joined > 12) return fail("The Bot Can’t Reach This PC", "It joined your Wi-Fi. If Windows asks about DeskBudai, allow it on Private networks, and check this PC’s address.");
    await sleep(2500);
  }
  if (run === me) fail("The Bot Hasn’t Connected", "Unplug it, plug it back in, then try again.");
}
function finishBot() {
  run.step = "done"; run.bad = null; render();
  if (!open()) toastDone();
}
const toastDone = () => setSaved("ok", "Your bot is set up and connected");

async function setUp() {
  const port = ($("wzPort") && $("wzPort").value) || look.usb[0], ssid = $("wzSsid").value.trim(), password = $("wzPass").value;
  if (!ssid) throw new Error("Type your Wi-Fi name.");
  if (!password && !(SU && SU.has_password && ssid === SU.ssid)) throw new Error("Type your Wi-Fi password.");
  if (password && (password.length < 8 || password.length > 63)) throw new Error("Wi-Fi passwords are 8 to 63 characters.");
  await save({app: {serial_port: port}});
  run = {step: "", port, ssid, password, ip: usualIp()};
  await writeNet();
  typed.wzPass = ""; lines = [];
  step(needTools() ? "tools" : "flash");
}

window.wzJobDone = async (e) => {
  await Promise.all([loadSetup(), loadAiStatus()]);
  if (run && ((run.step === "tools" && e.name.startsWith("install_")) || (run.step === "flash" && e.name === "flash"))) {
    if (e.state !== "ok") return fail(e.name === "flash" ? "The Bot Didn’t Get DeskBudai" : "The Tools Didn’t Install", e.plain || e.msg);
    return step(run.step === "flash" ? "wifi" : "tools");
  }
  if (e.state !== "ok") err = e.plain || e.msg || "That didn’t work.";
  render();
};
window.wzLog = (line, cls) => {
  lines.push([line, cls]); if (lines.length > 400) lines.shift();
  const w = $("wzLog");
  if (w) { const d = document.createElement("div"); d.textContent = line; d.className = cls; w.append(d); w.scrollTop = w.scrollHeight; }
};

// ------------------------------------------------------------ the microphone's bars ---
function stopMeter() { if (meter) { clearInterval(meter.timer); meter.stream.getTracks().forEach((t) => t.stop()); meter.ctx.close(); meter = null; } }
async function tryMic() {
  stopMeter();
  const want = $("wzIn").value;
  let stream = await navigator.mediaDevices.getUserMedia({audio: true});
  if (want) {
    // the browser names microphones much as Windows does
    const d = (await navigator.mediaDevices.enumerateDevices()).find((x) => x.kind === "audioinput" && x.label.includes(want));
    if (d) { stream.getTracks().forEach((t) => t.stop()); stream = await navigator.mediaDevices.getUserMedia({audio: {deviceId: {exact: d.deviceId}}}); }
  }
  const ctx = new AudioContext(), an = ctx.createAnalyser(), buf = new Float32Array(1024);
  ctx.createMediaStreamSource(stream).connect(an);
  const until = Date.now() + 10000;
  meter = {stream, ctx, timer: setInterval(() => {
    an.getFloatTimeDomainData(buf);
    const loud = Math.sqrt(buf.reduce((a, x) => a + x * x, 0) / buf.length), n = Math.min(14, Math.round(loud * 90));
    document.querySelectorAll("#wzMeter i").forEach((b, i) => b.classList.toggle("on", i < n));
    if (Date.now() > until) stopMeter();
  }, 60)};
}

// ------------------------------------------------------------ clicks ---
$("wzOpen").onclick = () => openIt(); window.openWizard = openIt;
$("wzCarry").onclick = () => openIt(S.app.setup_for);
$("wzNotNow").onclick = () => { later = true; remind(); };
$("wizard").addEventListener("cancel", (e) => { e.preventDefault(); close(false); });
$("wizard").addEventListener("input", (e) => {
  if (["wzSsid", "wzPort", "wzIp"].includes(e.target.id)) typed[e.target.id] = e.target.value;
});
$("wizard").addEventListener("change", (e) => {
  const t = e.target;
  if (t.id === "wzOut") return tryIt(() => save({voice: {pc_device: t.value}}));
  if (t.id === "wzIn") { stopMeter(); return tryIt(async () => { await deskPost({mic: t.value}); }); }
  if (t.id === "wzVol") return deskPost({volume: +t.value});
  if (t.id === "wzWake") return deskPost({wake: t.checked});
});
$("wizard").addEventListener("click", (ev) => {
  const b = ev.target.closest("button"); if (!b) return;
  const d = b.dataset, steps = KINDS[kind].steps, i = steps.indexOf(at);
  if (d.kind) { kind = d.kind; return render(); }
  if (d.job) return tryIt(() => startJob(d.job));
  if (d.plat) { plat = d.plat; via = null; return tryIt(() => save({ai: {platform: plat}})); }
  if (d.via) { via = d.via; return tryIt(() => save({ai: {[plat || S.ai.platform]: {via}}})); }
  if (d.out) return tryIt(() => save({voice: {output: d.out}}));
  switch (b.id) {
    case "wzGo": return tryIt(async () => { await save({app: {setup_for: kind}}); go(firstLeft()); });
    case "wzLater": return close(false);
    case "wzBack": return i > 0 && !(run && run.step === "done") ? go(steps[i - 1]) : go("start");
    case "wzNext": case "wzSkip":
      if (b.id === "wzNext" && at === "sound") soundOk = true;
      return i < steps.length - 1 ? go(steps[i + 1]) : close(steps.every(done));
    case "wzStop": return tryIt(() => api("/api/build/cancel", {}));
    case "wzDetails": showLog = !showLog; return render();
    case "wzShow": typed.show = !typed.show; return render();
    case "wzChange": typed.change = true; return render();
    case "wzSetUp": return tryIt(setUp);
    case "wzChangeNet": run = null; return render();
    case "wzAgain": return tryIt(async () => {
      if (run.bad.password) { const p = $("wzPass").value; if (p.length < 8) throw new Error("Wi-Fi passwords are 8 to 63 characters."); run.password = p; typed.wzPass = ""; await writeNet(); return step("wifi"); }
      if (run.step === "wifi" || run.step === "pc") return step("wifi");
      return step(run.step);
    });
    case "wzSignin": return tryIt(async () => { await api("/api/ai/signin", {platform: plat || S.ai.platform}); msg.ai = "Finish signing in in the browser, then press Check Again."; });
    case "wzCheck": return tryIt(loadAiStatus);
    case "wzSaveKey": return tryIt(async () => { const k = $("wzKey").value.trim(); if (!k) throw new Error("Paste the key first."); await api("/api/ai/key", {platform: plat || S.ai.platform, key: k}); typed.wzKey = ""; await load(true); });
    case "wzTest": return tryIt(async () => { msg.ai = "Asking…"; render(); const r = await api("/api/ai/test", {platform: plat || S.ai.platform}); msg.ai = "✓ “" + esc(r.reply) + "”"; });
    case "wzPlay": return tryIt(() => api("/api/audio-test", {}));
    case "wzMic": return tryIt(tryMic);
  }
});

// a fresh setup opens the wizard once; an unfinished one is offered on Home
window.wzStart = async () => {
  await loadSetup();
  if (!S.app.setup_done && !(SU && SU.secrets_exists)) { if (window.viewFirstRun) await viewFirstRun(); return openIt(); }
  if (S.app.setup_for) { await loadAiStatus(); remind(); }
};
})();
