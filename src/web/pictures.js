// DeskBudai app: "Pictures in Chat", under Windows Companion, Pages and Appearance: the Companion's chat box may take pictures,
// what happens before one goes to a cloud AI, and who can see them. The rules are the bridge's (src/pics.rs).
// Runs after aisetup.js, before subtabs.js.
(() => {
  const el = elKids;
  const line = (label, hint, ...n) => { const small = el("small", "", hint), r = el("div", "line", el("div", "what", el("b", "", label), small), ...n); r.small = small; return r; };
  const sw = (label, key) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.setAttribute("aria-label", label); i.onchange = () => save({[key]: i.checked}); s.input = i; return s; };
  const save = (x) => { Object.assign(S.pictures, x); queueSave({pictures: x}, 0); draw(true); };

  const box = el("details", "integ"), pill = el("span", "pill"), body = el("div", "integ-body"); box.id = "auPics";
  box.append(el("summary", "", el("b", "", "Pictures in Chat"), pill, el("span", "sum-hint", "show your bots a photo or a screenshot")), body);
  $("deskOn").closest(".card").after(box); // (under Conversation Box, where pictures are added)

  const on = sw("Let Me Add Pictures", "on"), keep = sw("Keep Pictures in Chat History", "keep");
  const before = line("Before a Picture Goes to a Cloud AI", "With Local Only on, pictures never leave this PC, whatever you choose here."), chips = el("div", "chips"), who = el("div");
  before.classList.add("pc-tall"); chips.setAttribute("role", "group"); chips.setAttribute("aria-label", "Before a picture goes to a cloud AI"); before.append(chips);
  for (const [v, t] of [["first", "Ask the First Time"], ["every", "Ask Every Time"], ["never", "Don’t Ask"]]) { const b = el("button", "chip", t); b.type = "button"; b.dataset.v = v; b.onclick = () => save({ask: v}); chips.append(b); }
  body.append(el("p", "hint", "Paste a picture or press + in the Companion’s chat box, and ask about it."), line("Let Me Add Pictures", "Shows the + button and lets you paste.", on), before,
    line("Keep Pictures in Chat History", "On this PC only. When it’s off, they go when the chat closes. Clear deletes them either way.", keep), line("Who Can See Pictures", ""), who,
    el("p", "hint pc-end", "Pictures are made smaller, and their location and camera details are removed, before they’re sent. The AI is told not to follow words inside a picture, and an answer about a picture can’t control your PC."));

  const and = (l) => l.length > 3 ? l.slice(0, 3).join(", ") + " and " + (l.length - 3) + " more" : l.length > 1 ? l.slice(0, -1).join(", ") + " and " + l[l.length - 1] : l[0];
  const row = (name, hint, say, cls) => line(name, hint, el("span", "pill" + (cls ? " " + cls : ""), say));
  function cloud(p) {
    const a = S.pictures, name = S.ai.info[p].name;
    if (!S.ask.connected.includes(p)) return row(name, aiNoModel(p) ? "Its key is saved. Choose a model for it." : "Not connected.", "Not Set Up");
    if (S.ai.local && S.ai.local.on && S.ai.local.who === "only") return row(name, "Local Only is on.", "No");
    if (a.ask !== "first") return row(name, a.ask === "every" ? "Asks every time." : "Goes without asking.", "Yes", "ok");
    if (!a.ok.includes(p)) return row(name, "Asks the first time.", "Yes", "ok");
    const r = row(name, "You said yes. ", "Yes", "ok"), b = el("button", "pc-again", "Ask Me Again"); b.type = "button"; b.setAttribute("aria-label", "Ask me again before a picture goes to " + name);
    b.onclick = () => save({ok: S.pictures.ok.filter((x) => x !== p)}); r.small.append(b); return r;
  }
  function local() {
    const l = S.ai.local, {sees, blind} = S.pictures.local;
    if (!l || !l.on) return row("Local AI", "It’s off. See Local AI (Ollama).", "Not Set Up");
    if (!sees.length && !blind.length) return row("Local AI", "It has no model yet, or isn’t running.", "Not Set Up");
    const t = [sees.length && and(sees) + (sees.length > 1 ? " see pictures." : " sees pictures."), blind.length && and(blind) + (blind.length > 1 ? " don’t." : sees.length ? " doesn’t." : " doesn’t see pictures."), "Stays on this PC."];
    return row("Local AI", t.filter(Boolean).join(" "), !sees.length ? "No" : blind.length ? "Some Models" : "Yes", !sees.length ? "" : blind.length ? "warn" : "ok");
  }

  let drawn = "";
  function draw(force) {
    if (!S || !S.pictures || !S.ask || !S.ai) return;
    const a = S.pictures, sig = JSON.stringify([a, S.ask.connected, S.ai]); if (force !== true && sig === drawn) return; drawn = sig;
    on.input.checked = a.on; keep.input.checked = a.keep; pill.textContent = a.on ? "On" : "Off"; pill.className = "pill" + (a.on ? " ok" : "");
    for (const b of chips.children) b.setAttribute("aria-pressed", String(b.dataset.v === a.ask));
    who.replaceChildren(...Object.keys(S.ai.info).map(cloud), local());
  }
  const was = window.renderAi; window.renderAi = () => { was(); draw(); };
  const ask = window.askDraw; window.askDraw = (f) => { ask(f); draw(); }; // (it's called whenever the state comes)
  draw(true);
})();
