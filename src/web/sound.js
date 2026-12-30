// DeskBudai app: the Sound Desk (pick a device, or all of them, then set how it sounds and hears), and Names and Voices
// (a wake word, how it sounds and a voice for each). Runs after overview.js, whose list and builders it uses.
(() => {
  const {el, btn, line, sw, pick, cap, all, face, keep, tell, hey, voices, voiceName, hear} = DV;
  const HELLO = "Hello, how can I help?";
  let cur = "all", err = "", busy = 0;
  const err$ = el("p", "err"); err$.setAttribute("role", "alert");
  const say = (t) => { err = t || ""; err$.textContent = err; };
  const go = (f) => { say(); return f.catch((e) => { say(cap(e)); drawSound(true); }); };
  const mine = () => { const l = all(), d = l.find((x) => x.id === cur); return d ? [d] : l; };

  // ---- the page's parts are made once, and drawn again as things change, so nothing moves under the mouse
  const tiles = el("div", "sdt"), note = el("p", "sdnote"), hold = (title, hint, ...n) => { const b = el("b"), d = el("details", "integ sdc", el("summary", "", b), el("div", "integ-body", hint ? el("p", "hint", hint) : null, ...n)); d.open = true; b.textContent = title; d.name1 = (t) => { b.textContent = t; }; return d; };
  tiles.setAttribute("role", "group"); tiles.setAttribute("aria-label", "Device"); note.setAttribute("aria-live", "polite");
  /** A slider with a word at each end. `can` says which devices have it. */
  function slide(label, hint, ends, key, can) {
    const i = el("input"), v = el("b"), l = line(label, hint, el("div", "sds", i, el("div", "ends", el("span", "", ends[0]), v, el("span", "", ends[1]))));
    i.type = "range"; i.min = 0; i.max = 100; i.step = 1; i.setAttribute("aria-label", label); i.dataset.k = key;
    let wait; i.oninput = () => { busy = Date.now(); v.textContent = i.value + "%"; clearTimeout(wait); wait = setTimeout(() => set({[key]: +i.value}, can), 200); };
    l.draw = () => {
      const l1 = mine().filter(can), l2 = l1.filter((d) => d.on && d.v && d.v[key] != null); l.hidden = !l1.length; i.disabled = !l2.length;
      if (Date.now() - busy < 1500) return;
      const n = l2.map((d) => d.v[key]), same = n.every((x) => x === n[0]);
      if (n.length) i.value = Math.round(n.reduce((a, b) => a + b, 0) / n.length);
      v.textContent = !n.length ? "–" : same ? n[0] + "%" : "Mixed"; i.setAttribute("aria-valuetext", v.textContent);
    };
    return l;
  }
  function flick(label, hint, key, botKey, can) {
    const s = sw(label, false, (on) => { for (const d of mine().filter(can)) if (d.on) go(tell(d, {[d.bot ? botKey : key]: on})); }), i = s.firstChild, m = el("span", "sdm", ""), l = line(label, hint, m, s); i.dataset.k = key;
    l.draw = () => { const l1 = mine().filter(can), l2 = l1.filter((d) => d.on && d.v), n = l2.map((d) => !!d.v[d.bot ? botKey : key]); l.hidden = !l1.length; i.disabled = !l2.length; i.checked = n.some(Boolean); m.textContent = n.length && n.some((x) => x !== n[0]) ? "Mixed" : ""; };
    return l;
  }
  function set(change, can) { for (const d of mine().filter(can)) if (d.on && d.v) go(tell(d, change)); }
  const talks = (d) => !d.bot || d.parts.speaker.has, hears = (d) => !d.bot || d.parts.mic.has, desk = (d) => !d.bot;
  const small = (l) => l.querySelector("small");

  const volume = slide("Volume", "How loud it talks and plays.", ["Quiet", "Loud"], "volume", talks);
  // (every Companion plays through the one output chosen for this PC)
  const speakers = line("Speakers", "Where its sound comes out."), test = btn("Test", async () => { test.disabled = true; for (const [n, d] of mine().filter((d) => talks(d) && d.on).entries()) { if (n) await new Promise((r) => setTimeout(r, 2500)); await go(hear(d)); } test.disabled = false; }), spOut = el("span", "sdown", "Its Own Speaker"); speakers.append($("pcDev"), spOut, test);
  speakers.draw = () => {
    const l = mine(), one = cur !== "all" && l[0]; speakers.hidden = !l.some(talks);
    small(speakers).textContent = !one ? "Where its sound comes out. Each device keeps its own." : one.bot ? "Where its sound comes out." : "Where its sound comes out. Every Companion on this PC shares it.";
    $("pcDev").hidden = !one || one.bot; spOut.hidden = !one || !one.bot; test.textContent = one ? "Test" : "Test All"; test.disabled = !S.voice.tts || !l.some((d) => talks(d) && d.on);
  };
  const beeps = flick("Beeps", "Short sounds when it starts listening or a timer ends.", "cues", "cues", talks);
  const wake = flick("Listen for the Wake Word", "Off means it only listens when you press or hold.", "wake", "wake_word", hears), wake1 = wake.draw;
  wake.draw = () => { wake1(); const none = !(S.voice && S.voice.wake_available), d = mine()[0], via = cur !== "all" && d && !d.bot && d.v && d.v.mic === "bot" && S.connected; if (none || via) wake.querySelector("input").disabled = true; small(wake).textContent = none ? "Needs speech to text, from the setup wizard." : via ? "It uses the bot's microphone, so the bot does the listening." : "Off means it only listens when you press or hold."; };
  const mic = line("Microphone", " "), micSel = el("select"), micNo = el("span", "sdown", "Pick one device to change"); micSel.setAttribute("aria-label", "Microphone"); micSel.dataset.k = "mic"; mic.append(micSel, micNo);
  micSel.onchange = () => { const d = mine()[0]; go(tell(d, {mic: d.bot ? +micSel.value : micSel.value})); };
  mic.draw = () => {
    const l = mine(), d = cur !== "all" && l[0], v = (d && d.v) || {}; mic.hidden = !l.some(hears); micSel.hidden = true; micNo.hidden = false;
    small(mic).textContent = "The microphone that picks up your voice." + (d ? "" : " Each device keeps its own.");
    if (!d) { micNo.textContent = "Pick one device to change"; return; }
    if (d.bot && !(v.mic >= 0)) { micNo.textContent = !d.on ? "When it's connected" : v.mic === -1 ? "Its Own Microphone" : "Needs the new firmware"; return; }
    if (!d.on) { micNo.textContent = "When it's showing"; return; }
    const opts = d.bot ? [[0, "Both Microphones"], [1, "Left Microphone"], [2, "Right Microphone"]] : [["", "This PC's Usual Microphone"], ["bot", "The Bot's Microphone"], ...(v.mics || []).map((m) => [m, m])];
    if (!d.bot && v.mic && !opts.some((o) => o[0] === v.mic)) opts.push([v.mic, v.mic + " (Not Connected)"]);
    const k = JSON.stringify(opts); if (micSel.dataset.list !== k) { micSel.dataset.list = k; micSel.replaceChildren(...opts.map(([x, t]) => new Option(t, x))); }
    micSel.hidden = false; micNo.hidden = true; if (document.activeElement !== micSel) micSel.value = String(v.mic || (d.bot ? 0 : ""));
    if (d.v.mic === "bot" && !S.connected) small(mic).textContent = "The bot isn't connected, so this PC's microphone is used for now.";
  };
  const sens = slide("Sensitivity", "Higher hears you further away, but more background too.", ["Near", "Far"], "sens", hears), sens1 = sens.draw;
  sens.draw = () => { sens1(); const old = mine().filter((d) => hears(d) && d.on && d.v && d.v.sens == null); small(sens).textContent = "Higher hears you further away, but more background too." + (old.length ? " " + old.map((d) => d.name).join(", ") + (old.length === 1 ? " needs" : " need") + " updating first." : ""); };
  const noise = flick("Cancel Background Noise", "Takes out fans, hiss and hum. No sound leaves the PC. Companions only.", "noise", "noise", desk);
  const strong = slide("Noise Cancelling Strength", "Lower it if words get clipped. Companions only.", ["Gentle", "Strong"], "noise_strength", desk), strong1 = strong.draw;
  strong.draw = () => { strong1(); if (!mine().some((d) => desk(d) && d.v && d.v.noise)) strong.querySelector("input").disabled = true; };
  const mt = line("Microphone Test", " "), mtB = [["Record", 1], ["Cancelled", 2], ["As Heard", 3]].map(([t, n]) => { const b = btn(t, () => { const d = mine()[0]; go(api("/api/desktop", {id: d.id, mic_test: n})); }); b.dataset.mt = n; return b; }); mt.append(el("span", "toolbar", ...mtB));
  mt.draw = () => {
    const d = cur !== "all" && mine()[0]; mt.hidden = !d || d.bot; if (mt.hidden) return;
    const v = d.v || {}, t = v.mic_test || 0, off = !d.on || v.mic === "bot" && S.connected;
    mtB[0].disabled = off || t === 1 || t === 3; mtB[1].disabled = mtB[2].disabled = off || t !== 2;
    small(mt).textContent = !d.on ? "Show this Companion first." : off ? "It's using the bot's microphone, so there's nothing here to test." : t === 1 ? "Recording… talk as you normally would." : t === 3 ? "Playing…" : t === 2 ? "Recorded. Play it both ways and compare." : "Record 5 seconds, then compare. It stays on this PC and is never saved.";
  };
  const out = hold("What You Hear", "", volume, speakers, beeps), inp = hold("What It Hears", "", wake, mic, sens, noise, strong, mt);
  // for every device: the usual controls, moved here
  const where = $("mixRows"), rows = where.children, DOES = ["What the AI says back to you.", "What you hear while it waits for you.", "Sent, errors, hello, goodbye and timers."];
  [...rows].forEach((r, i) => { const w = r.querySelector(".what"), s = w.querySelector("small") || w.appendChild(el("small")); s.textContent = DOES[i]; w.querySelector("b").textContent = ["Spoken Answers", "Listening and Follow-up Sounds", "Beeps and Alerts"][i]; });
  const pcv = $("pcVolRow"), pcSlide = el("div", "sds"); pcv.classList.remove("wide"); pcv.querySelector("b").textContent = "Bot's Sounds on the PC";
  const pcVol0 = $("pcVol"); pcVol0.replaceWith(pcSlide); pcSlide.append(pcVol0, el("div", "ends", el("span", "", "Quiet"), $("pcVolV"), el("span", "", "Loud")));
  const pace = $("pace"), paceL = line("How Fast It Talks", "Finer steps, and further on the fast side.", el("div", "sds", pace, el("div", "ends", el("span", "", "Faster"), $("paceV"), el("span", "", "Slower"))));
  const old = $("vSayAt"), gone = [...old.children].find((x) => x.classList.contains("line") && x.textContent.includes("Speaking pace")); if (gone) gone.remove();
  const tryL = $("sayText").closest(".line"); tryL.querySelector("b").textContent = "Try It"; $("sayText").value = HELLO; $("sayBtn").textContent = "Say It";
  const wh = hold("Where Sounds Play", "Always for every device. On the PC, the bot's face still talks along.", where, pcv), pc = hold("Speaking Pace", "Always for every device.", paceL, tryL, $("sndErr"));
  $("soundDesk").append(el("div", "card sdpick", el("h2", "", "Choose a Device First"), el("p", "hint", "The settings below change what you pick here."), tiles, note), err$, out, inp, wh, pc);

  let tk = "";
  function drawDesk() {
    const l = all(); if (cur !== "all" && !l.some((d) => d.id === cur)) cur = "all";
    const k = JSON.stringify([cur, l.map((d) => [d.id, d.name, d.kind, d.on, d.bot ? d.b.colour : d.c.eye]), window.facesKey && facesKey()]);
    if (k !== tk) {
      tk = k; const had = tiles.contains(document.activeElement);
      const tile = (id, pic, name, sub) => { const b = el("button", "", pic, el("b", "", name), el("small", "", sub)); b.type = "button"; b.dataset.d = id; b.setAttribute("aria-pressed", String(cur === id)); b.onclick = () => { cur = id; busy = 0; say(); drawSound(); }; return b; };
      const four = el("span", "sd4", el("i"), el("i"), el("i"), el("i"));
      tiles.replaceChildren(tile("all", four, "All Devices", "Change everything"), ...l.map((d) => tile(d.id, face(d, 40), d.name, d.kind + (d.on ? "" : ", offline")))); if (had) tiles.querySelector('[aria-pressed="true"]').focus();
    }
    const d = l.find((x) => x.id === cur), n = l.length - 1, name = d ? d.name : "All Devices", off = l.filter((x) => !x.on);
    note.textContent = d ? (d.on ? "Changing " + d.name + " only." : d.name + " isn't connected, so it can't be changed now.") + (n ? " The other " + (n === 1 ? "device stays as it is." : n + " devices stay as they are.") : "")
      : "Changing all " + (l.length - off.length) + " devices" + (off.length ? " that are connected (not " + off.map((x) => x.name).join(", ") + ")" : "") + ". “Mixed” means they differ now; move it to set them all the same.";
    out.name1("What You Hear: " + name); inp.name1("What It Hears: " + name);
    for (const x of [volume, speakers, beeps, wake, mic, sens, noise, strong, mt]) x.draw();
  }

  // ---- Names and Voices
  let nk = "", nerr = {};
  function names(force) {
    const box = $("nvAt"), l = all(), a = document.activeElement, k = JSON.stringify([l.map((d) => [d.id, d.name, d.kind, d.on, d.own, d.v && (d.bot ? d.v.wake_word : d.v.wake)]), voices().length, S.voice.voice, S.voice.wake_phrase, S.voice.wake_available, nerr]);
    if (!force && (k === nk || box.contains(a) && (a.type === "text" || a.tagName === "SELECT"))) return; nk = k;
    const f = box.contains(a) && a.dataset.k;
    box.replaceChildren(...l.map((d) => {
      const save = (c) => { delete nerr[d.id]; return keep(d, c).then(() => names(true)).catch((e) => { nerr[d.id] = cap(e); names(true); }); };
      const field = (key, label, now, none) => { const i = el("input"); i.type = "text"; i.maxLength = 32; i.value = now || ""; i.placeholder = none; i.spellcheck = false; i.dataset.k = key + d.id; i.setAttribute("aria-label", label + ", " + d.name); i.onkeydown = (e) => { if (e.key === "Enter") i.blur(); }; i.onchange = () => save({[key]: i.value}); return i; };
      const groups = {}; for (const x of voices()) (groups[x.language] = groups[x.language] || []).push(x);
      const v = pick("Voice, " + d.name, [["", "The Usual (" + (voiceName(S.voice.voice) || "None") + ")"]], "", (x) => save({voice: x})); v.dataset.k = "voice" + d.id;
      for (const g of Object.keys(groups).sort()) { const o = document.createElement("optgroup"); o.label = g; for (const x of groups[g]) o.append(new Option(vLabel(x), x.file)); v.append(o); } v.value = d.own.voice || ""; v.disabled = !S.voice.tts;
      const h = btn("Hear It", () => { delete nerr[d.id]; hear(d).catch((e) => { nerr[d.id] = cap(e); names(true); }); }); h.disabled = !d.on || !talks(d) || !S.voice.tts; h.dataset.k = "hear" + d.id; if (!d.on) h.title = "When it's connected";
      const listen = sw("Listening, " + d.name, hears(d) && d.v && (d.bot ? d.v.wake_word : d.v.wake), (on) => go(tell(d, {[d.bot ? "wake_word" : "wake"]: on})), !d.on || !hears(d) || !S.voice.wake_available); listen.firstChild.dataset.k = "listen" + d.id;
      const e = el("p", "err", nerr[d.id] || ""); e.setAttribute("role", "alert");
      return el("div", "card nvc", el("h2", "", d.name + " ", el("span", "ovk", d.kind)), line("Wake Word", "What you say", field("phrase", "Wake Word", d.own.phrase, hey({own: {}}))), line("Sounds Like", "Spell it how it is said", field("like", "Sounds Like", d.own.like, "Optional")),
        line("Voice", talks(d) ? "" : "It has no speaker.", v, h), line("Listening", hears(d) ? d.on ? "" : "When it's connected" : "It has no microphone.", listen), e);
    }));
    const x = f && [...box.querySelectorAll("[data-k]")].find((x) => x.dataset.k === f); if (x) x.focus({preventScroll: true});
  }
  window.drawSound = (force) => { if (!S || !S.voice || !S.bots || !S.desktop || betaTab !== "voice") return; drawDesk(); names(force); };
  /** A setting for one device, from a link elsewhere. */
  window.soundFor = (id) => { cur = id; };
})();
