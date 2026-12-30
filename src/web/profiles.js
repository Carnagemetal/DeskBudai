// DeskBudai app: who's using it. The menu at the top right, and Settings and Updates, Profiles. Kept by the bridge
// (profiles.rs); the sign-in screen is login.js. Runs before subtabs.js.
(() => {
  const el = elText;
  const COLOURS = {p: ["#8f7df2", "Violet"], g: ["#4cc38a", "Green"], o: ["#e0a13a", "Orange"], r: ["#ee7a9b", "Pink"], b: ["#4aa8e8", "Blue"], y: ["#e6cf4a", "Yellow"]};
  const LOCK = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" role="img" aria-label="Has a PIN"><rect x="5" y="11" width="14" height="10" rx="3"/><path d="M8 11V8a4 4 0 018 0v3"/></svg>';
  let P = null, cur = "", adding = false, asking = "";
  const at = (id) => P.list.find((p) => p.id === id), mine = () => at(P.active);
  function face(p, size) { const f = el("span", "pface"); f.style.setProperty("--c", (COLOURS[p.colour] || COLOURS.p)[0]); f.style.setProperty("--s", size + "px"); f.append(el("i"), el("i")); return f; }
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const botOf = (p) => p.id !== P.active ? p.bot || "" : (S && S.name || p.bot || "Desk Budai") + (S && S.connected ? ", connected" : ", not connected");
  const say = (t) => { $("prErr").textContent = t || ""; };
  async function act(b) { say(); try { P = await api("/api/profiles", b); draw(); return true; } catch (e) { say(e.message.replace(/^./, (c) => c.toUpperCase()) + "."); return false; } }

  // ---- leaving: what's been typed is saved first
  async function settle() { if (saveTimer) { clearTimeout(saveTimer); saveTimer = null; await saveKept(); } if (window.saveNotes) await saveNotes(); }
  async function signOut() { await settle(); try { await api("/api/login/out", {}); } catch (e) { say(e.message); return; } try { sessionStorage.clear(); } catch (e) {} signInAgain(); }
  /** To another profile: one with a PIN is chosen on the sign-in screen. */
  async function go(p) {
    if (p.asks) return signOut();
    await settle();
    try { await api("/api/login/as", {id: p.id}); try { sessionStorage.clear(); } catch (e) {} setSaved("busy", "Switching to " + p.name + "…"); }
    catch (e) { setSaved("err", e.message); }
  }

  // ---- the menu
  function menu(on) { $("whoMenu").hidden = !on; $("whoBtn").setAttribute("aria-expanded", String(on)); }
  $("whoBtn").onclick = () => menu($("whoMenu").hidden);
  document.addEventListener("click", (e) => { if (!$("whoMenu").hidden && !e.target.closest(".whobox")) menu(false); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && !$("whoMenu").hidden) { menu(false); $("whoBtn").focus(); } });
  function row(p, press) {
    const b = el("button", "prow"), w = el("span", "pn"); b.type = "button"; w.append(el("b", "", p.name)); const s = botOf(p); if (s) w.append(el("small", "", s));
    b.append(face(p, 42), w); if (p.id === P.active) b.append(el("em", "pill ok", "In Use")); else if (p.asks) { const l = el("span", "plock"); l.innerHTML = LOCK; b.append(l); }
    b.onclick = press; return b;
  }
  function draw() {
    const me = mine(); if (!me) return;
    if (!at(cur)) cur = P.active;
    const b = $("whoBtn"); b.hidden = false; b.textContent = ""; b.append(face(me, 30), el("span", "", me.name));
    const m = $("whoMenu"); m.textContent = "";
    for (const p of P.list) m.append(row(p, () => { menu(false); if (p.id !== P.active) go(p); }));
    const line = (t, f) => { const x = el("button", "pline", t); x.type = "button"; x.onclick = () => { menu(false); f(); }; m.append(x); };
    m.append(el("hr")); line("Manage Profiles", () => { showSection("device"); subTab("device", 5); }); line("Sign Out", signOut);

    const l = $("prList"); l.textContent = "";
    for (const p of P.list) { const r = row(p, () => { cur = p.id; adding = false; asking = ""; say(); draw(); }); r.setAttribute("aria-current", String(!adding && p.id === cur)); l.append(r); }
    l.append(el("hr"), btn("+ Add a Profile", () => { adding = true; asking = ""; say(); draw(); $("prCard").querySelector("input").focus(); }, "wide"));
    const c = $("prCard"), typing = c.contains(document.activeElement) && document.activeElement.tagName === "INPUT" && document.activeElement.type !== "checkbox";
    if (typing && c.dataset.for === cur + adding + asking) return;
    c.dataset.for = cur + adding + asking; c.textContent = ""; c.append(...(adding ? fresh() : details(at(cur))));
  }

  // ---- one profile
  const line = (label, hint, ...n) => { const r = el("div", "line"), w = el("div", "what"); w.append(el("b", "", label)); if (hint) w.append(el("small", "", hint)); r.append(w, ...n); return r; };
  const both = (...n) => { const b = el("div", "pboth"); b.append(...n); return b; };
  const sw = (label, on, f) => { const s = el("label", "switch"), i = el("input"); i.type = "checkbox"; i.checked = on; i.setAttribute("aria-label", label); i.onchange = () => f(i.checked, i); s.append(i, el("span")); return s; };
  const text = (label, v, f) => { const i = el("input"); i.type = "text"; i.maxLength = 30; i.value = v; i.setAttribute("aria-label", label); if (f) i.onchange = () => f(i.value); return i; };
  const pinBox = (label) => { const i = el("input", "ppin"); i.type = "password"; i.inputMode = "numeric"; i.maxLength = 4; i.autocomplete = "off"; i.placeholder = "••••"; i.setAttribute("aria-label", label); i.oninput = () => { i.value = i.value.replace(/\D/g, ""); }; return i; };
  const OPEN = "Anyone who uses this computer can open your profile and use your bot.";
  const field = (t, i) => { const l = el("label", "field"); l.append(el("span", "l", t), i); return l; };
  /** Choose a PIN, change it, or stop asking for it. */
  function pinForm(p) {
    const f = el("form", "pask"), off = asking === "off", on = asking === "on", old = p.pin && (off || on || !P.forgot) && pinBox("Your PIN now"), one = !off && !on && pinBox("New PIN"), two = one && pinBox("New PIN again");
    if (off) f.append(el("p", "pwarn", OPEN + " Your notes, chats and settings are in it."));
    if (P.forgot && one) f.append(el("p", "hint", "You signed in with a code from your bot, so the old PIN isn't needed for the next few minutes."));
    if (old) f.append(field("Your PIN Now", old)); if (one) f.append(field("New PIN", one), field("New PIN Again", two));
    const save = btn(off ? "Stop Asking" : on ? "Ask for It" : "Save the PIN", null, "primary"); save.type = "submit"; f.append(save, btn("Cancel", () => { asking = ""; say(); draw(); }));
    f.onsubmit = async (e) => {
      e.preventDefault(); if (one && one.value !== two.value) return say("Those two PINs aren't the same.");
      const was = asking; asking = "";
      if (!await act(off || on ? {op: "asks", id: p.id, on, old: old ? old.value : ""} : {op: "pin", id: p.id, old: old ? old.value : "", pin: one.value})) asking = was;
    };
    return f;
  }
  /** Everyone has a PIN: a profile from before that chooses one now. The page waits until it has; the bridge itself doesn't insist. */
  function mustChoose() {
    let g = $("pinGate");
    if (!P.choose) { if (g) { g.remove(); for (const n of document.body.children) n.inert = false; } return; }
    if (g) return;
    g = el("div"); g.id = "pinGate"; g.setAttribute("role", "dialog"); g.setAttribute("aria-modal", "true"); g.setAttribute("aria-label", "Choose a PIN");
    const f = el("form"), one = pinBox("PIN"), two = pinBox("PIN again"), err = el("p", "err"), warn = el("p", "pwarn", OPEN), row = el("div", "pins"), foot = el("div", "toolbar");
    const ask = sw("Ask for it when signing in", true, (on) => { warn.hidden = on; }), save = btn("Save the PIN", null, "primary"); save.type = "submit"; warn.hidden = true; err.setAttribute("role", "alert");
    row.append(field("PIN", one), field("PIN Again", two)); foot.append(btn("Sign Out", signOut), save);
    f.append(face(mine(), 72), el("h2", "", "Choose a PIN"), el("p", "hint", "Every profile now has one: four figures. If you forget it, your bot can show you a code instead."), row, line("Ask for It When Signing In", "", ask), warn, err, foot);
    f.onsubmit = async (e) => {
      e.preventDefault(); err.textContent = ""; if (one.value !== two.value) { err.textContent = "Those two PINs aren't the same."; return; }
      try { P = await api("/api/profiles", {op: "pin", id: P.active, old: "", pin: one.value, asks: ask.firstChild.checked}); draw(); mustChoose(); } catch (x) { err.textContent = x.message.replace(/^./, (c) => c.toUpperCase()) + "."; }
    };
    g.append(f); document.body.append(g); for (const n of document.body.children) if (n !== g) n.inert = true; one.focus();
  }
  function details(p) {
    const me = p.id === P.active, shut = p.pin && !me, out = [];
    const h = el("div", "ptop"), w = el("div", "pn"); w.append(el("h2", "", p.name), el("small", "", botOf(p) || "No bot yet")); h.append(face(p, 72), w);
    h.append(me ? btn("Sign Out", signOut) : btn("Switch to " + p.name, () => go(p), "primary")); out.push(h);
    if (shut) out.push(el("p", "hint", p.name + " has a PIN, so only they can change this profile. Switching takes you to the sign-in screen."));
    else {
      out.push(line("Name", "", text("Name", p.name, (v) => act({op: "set", id: p.id, name: v}))));
      const d = el("div", "pdots"); d.setAttribute("role", "group"); d.setAttribute("aria-label", "Colour");
      for (const [k, [c, n]] of Object.entries(COLOURS)) { const b = el("button"); b.type = "button"; b.style.background = c; b.title = n; b.setAttribute("aria-label", n); b.setAttribute("aria-pressed", String(p.colour === k)); b.onclick = () => act({op: "set", id: p.id, colour: k}); d.append(b); }
      out.push(line("Colour", "", d));
    }
    if (me) {
      const open = (what) => { asking = what; draw(); const i = $("prCard").querySelector(".ppin"); if (i) i.focus(); };
      out.push(line("PIN", "Four figures. It keeps people who share this PC out of your profile, but not someone who can open its files.",
        ...(asking === "change" || asking === "new" ? [] : [btn(!p.pin ? "Choose a PIN" : P.forgot ? "Choose a New PIN" : "Change", () => open(p.pin ? "change" : "new"))])));
      if (asking === "change" || asking === "new") out.push(pinForm(p));
      const ask = sw("Ask for the PIN when signing in", p.asks, (on) => open(on ? "on" : "off")); ask.firstChild.disabled = !p.pin;
      out.push(line("Ask for the PIN When Signing In", p.asks ? "Anyone choosing this profile has to type it." : "", ask));
      if (asking === "off" || asking === "on") out.push(pinForm(p)); else if (p.pin && !p.asks) out.push(el("p", "pwarn", OPEN));
      const lock = sw("Sign out when the PC locks", p.lock, (on) => act({op: "set", id: p.id, lock: on})); lock.firstChild.disabled = !P.hears_lock && !p.lock;
      out.push(line("Sign Out When the PC Locks", P.hears_lock ? "So the next person starts at the sign-in screen." : "This needs DeskBudai's icon by the clock, which isn't running, so it won't happen just now.", lock));
      out.push(line("Bot", (S && S.name || "Your bot") + (S && S.connected ? ". It only answers to this profile." : " isn't connected. A bot answers to the profile it was paired with."), btn(S && S.connected ? "Pair a Different Bot" : "Pair a Bot", () => { if (window.openWizard) openWizard("bot"); })));
    }
    if (!p.main && !me) {
      const old = p.pin ? pinBox("Their PIN") : null, r = btn("Remove", async () => { if (confirm("Remove " + p.name + "'s profile?\n\nIts settings, keys, notes, calendar and chats are deleted from this PC. This can't be undone.")) act({op: "remove", id: p.id, old: old ? old.value : ""}); }, "danger");
      out.push(line("Remove This Profile", "Its settings, notes and chats go too." + (p.pin ? " It takes their PIN." : ""), ...(old ? [old] : []), r));
    }
    return out;
  }
  function fresh() {
    const f = el("form", "pnew"), name = text("Name", ""), pin = pinBox("PIN"), two = pinBox("PIN again"), g = el("div", "seg"); let copy = false;
    name.placeholder = "Their name"; g.setAttribute("role", "group"); g.setAttribute("aria-label", "Settings to start with");
    for (const [t, v] of [["Start Fresh", false], ["Copy My Settings", true]]) { const b = el("button", "", t); b.type = "button"; b.setAttribute("aria-pressed", String(v === copy)); b.onclick = () => { copy = v; for (const x of g.children) x.setAttribute("aria-pressed", String(x === b)); }; g.append(b); }
    const add = btn("Add Profile", null, "primary"), foot = el("div", "toolbar"); add.type = "submit"; add.onclick = null; foot.append(add, btn("Cancel", () => { adding = false; say(); draw(); }));
    f.append(el("h2", "", "Add a Profile"), line("Name", "", name), line("Settings", "Notes, chats, keys and sign-ins are never copied.", g), line("PIN", "Four figures. They can change it once they're signed in, or choose not to be asked for it.", both(pin, two)), foot);
    f.onsubmit = async (e) => { e.preventDefault(); if (pin.value !== two.value) return say("Those two PINs aren't the same."); const was = new Set(P.list.map((p) => p.id)); adding = false; if (await act({op: "add", name: name.value, copy, pin: pin.value})) { cur = (P.list.find((p) => !was.has(p.id)) || {id: P.active}).id; draw(); } else adding = true; };
    return [f];
  }
  window.loadProfiles = async () => { try { P = await api("/api/profiles"); draw(); } catch (e) { return; } mustChoose(); if (P.forgot) newPin(); };
  // in by a code from the bot, as the PIN was forgotten: straight to choosing another, once
  function newPin() {
    try { if (sessionStorage.getItem("newPin")) return; sessionStorage.setItem("newPin", "1"); } catch (e) { return; }
    showSection("device"); subTab("device", 5); cur = P.active; adding = false; asking = "change"; draw(); const i = $("prCard").querySelector(".ppin"); if (i) i.focus();
  }
  loadProfiles();
  // the bot came or went, or has another name
  let k = ""; setInterval(() => { const n = !!(S && S.connected) + (S && S.name || ""); if (P && n !== k) { k = n; draw(); } }, 1500);
})();
