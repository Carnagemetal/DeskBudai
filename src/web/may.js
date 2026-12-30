// DeskBudai app: What Bots May Do (under AI and Usage), and ComfyUI's card under Integrations. Runs before subtabs.js.
(() => {
  const el = elKids;
  const WHEN = [["ask", "Ask First"], ["always", "Always"], ["never", "Never"]], SHAPES = [["square", "Square"], ["wide", "Wide"], ["tall", "Tall"]];
  const CAN = [["bot", "Control the Bot", "Volume, brightness, pages and timers."], ["pc", "Control This PC", "Media, volume, lock, your buttons and switches."], ["web", "Open Web Pages", "In your browser."],
    ["apps", "Open and Close Apps", "Unsaved work is never thrown away."], ["pictures", "Make Pictures", "With ComfyUI, on this PC."], ["documents", "Save New Documents", "Word or text files, on your Desktop or in Documents. Never over an old file."]];
  const CANT = [["Type or Click Inside Other Apps", "A bot can open Word, but it can’t type in it. It saves the document itself instead.", "Not Built"], ["Send Email or Messages", "Outside the household Intercom.", "Not Built"], ["Delete Your Files", "Left out on purpose.", "Never"]];
  const fail = (e) => setSaved("err", e.message);
  const save = (body) => api("/api/config", body).then(() => load(true)).catch(fail);
  function chips(at, list, now, set) {
    if (!at.children.length) for (const [v, t] of list) { const b = el("button", "chip", t); b.type = "button"; b.dataset.v = v; at.append(b); }
    for (const b of at.children) { b.setAttribute("aria-pressed", String(b.dataset.v === now)); b.onclick = () => set(b.dataset.v); }
  }
  const line = (title, hint, side) => el("div", "line", el("div", "what", el("b", "", title), el("small", "", hint)), side);
  const rows = {};
  for (const [k, title, hint] of CAN) { rows[k] = el("div", "chips"); rows[k].setAttribute("role", "group"); rows[k].setAttribute("aria-label", title); rows[k].dataset.may = k; $("mayAt").append(line(title, hint, rows[k])); }
  for (const [title, hint, tag] of CANT) $("cantAt").append(line(title, hint, el("span", "pill", tag)));
  let found = null;
  async function find() {
    $("cfMsg").textContent = "Looking…";
    try { found = await api("/api/comfy", {}); } catch (e) { found = {ok: false, error: e.message}; }
    $("cfMsg").textContent = found.ok ? (found.models.length ? "Found. Graphics card: " + found.card : "Found, but it has no picture model DeskBudai can use.") : found.error;
    draw();
  }
  $("cfFind").onclick = () => api("/api/config", {comfy: {addr: $("cfAddr").value}}).then(() => load(true)).then(find).catch((e) => ($("cfMsg").textContent = e.message));
  $("cfOn").onchange = (e) => save({comfy: {on: e.target.checked}});
  $("cfModel").onchange = (e) => save({comfy: {model: e.target.value}});
  function draw() {
    const may = S && S.may, c = S && S.comfy; if (!may || !c) return;
    for (const [k] of CAN) chips(rows[k], WHEN, may[k], (v) => save({may: {[k]: v}}));
    chips($("cfMay"), WHEN, may.pictures, (v) => save({may: {pictures: v}}));
    chips($("cfShape"), SHAPES, c.shape, (v) => save({comfy: {shape: v}}));
    $("cfOn").checked = c.on;
    if (document.activeElement !== $("cfAddr")) $("cfAddr").value = c.addr;
    const list = found && found.ok ? found.models : c.model ? [[c.model, c.model]] : [];
    $("cfModel").replaceChildren(el("option", "", "Best One Found"), ...list.map(([v, t]) => { const o = el("option", "", t); o.value = v; return o; }));
    $("cfModel").options[0].value = ""; $("cfModel").value = c.model;
    $("cfState").textContent = !c.on ? "Off" : found && !found.ok ? "Can't connect" : "On";
    $("cfState").className = "pill" + (c.on && !(found && !found.ok) ? " ok" : "");
  }
  window.renderMay = draw;
  // (asked for from a card in the chat: "Change the Setting")
  if (location.hash === "#may") addEventListener("load", () => setTimeout(() => { history.replaceState(null, "", location.pathname); showSection("aiusage"); const b = [...document.querySelectorAll("nav button, nav a")].find((x) => x.textContent.trim().toLowerCase() === "what bots may do"); if (b) b.click(); }, 600));
})();
