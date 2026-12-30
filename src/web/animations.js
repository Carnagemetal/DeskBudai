// DeskBudai app: the one Animations page. It puts every animation list into six groups, with one set of controls above them.
// The older panels (chat box, group, themed, start-up, messages and No Internet) stay on the page, out of sight: they keep the
// settings and save them, and this page works their controls. So it runs after their scripts, and before subtabs.js.
(() => {
  const el = elKids;
  const old = el("div", "", $("wcAnim"), $("wcGroup"), $("wcBig"), $("wcShow")); old.id = "anOld"; old.hidden = true;
  const page = el("div"); page.id = "anAll"; $("wcBot").before(page, old);
  old.append($("pstAnim"), $("netAnim"));
  const fire = (e, type) => e.dispatchEvent(new Event(type));
  // a control that can't be used just now (the Companion is off) is left as it is
  const flip = (id, on) => { const e = $(id); if (!e.disabled && e.checked !== on) { e.checked = on; fire(e, "change"); } };
  const slide = (id, v) => { const e = $(id); if (!e.disabled && +e.value !== v) { e.value = v; fire(e, "input"); } };
  const press = (id, v) => { const b = $(id).querySelector(`[data-v="${v}"]`); if (b && !b.disabled && b.getAttribute("aria-pressed") !== "true") b.click(); };
  const pressed = (id) => { const b = $(id).querySelector('[aria-pressed="true"]'); return b ? b.dataset.v : ""; };
  const block = (id) => $(id).closest(".sl, .line");
  const deskOnly = (id) => { const b = block(id); b.dataset.deskonly = ""; return b; };
  const MASTER = ["animOn", "grpOn", "bigOn", "showOn", "pstOn", "netOn"], SOUNDS = ["animSounds", "bigSound", "netSounds"], SPEEDS = ["animSpeed", "grpSpeed", "bigSpeed", "showSpeed", "pstSpeed", "netSpeed"];
  const PICKS = ["animPick", "grpPick", "bigPick", "showPick", "pstPick", "netPick"];
  const ALL = {anRepeat: ["animRepeat", "grpRepeat", "showRepeat", "pstRepeat", "netRepeat"], anSkip: ["animSkip", "grpSkip", "showSkip", "pstSkip", "animFull", "grpFull", "showFull", "pstFull", "netFull"], anWindows: ["animWindows", "grpWindows", "showWindows", "pstWindows", "netWindows"]};
  // How Lively: every "how often" at once. (The two timed ones are a slider's step: 12, 5 or 2 minutes, and 45, 20 or 10.)
  const HOW = ["animChance", "animNews", "grpEvery", "bigEvery", "showChance", "pstOften"];
  const LIVELY = {Calm: [10, 50, 2, 2, 30, 50], Normal: [25, 100, 4, 4, 100, 100], Lively: [60, 100, 6, 6, 100, 100]};

  const what = (name, does) => el("div", "what", el("b", "", name), el("small", "", does));
  const sw = (id, name) => { const i = el("input"); i.type = "checkbox"; i.id = id; i.setAttribute("aria-label", name); return i; };
  const line = (id, name, does) => el("div", "line", what(name, does), el("label", "switch", sw(id, name), el("span")));
  const seg = (id, name, opts) => { const s = el("span", "seg", ...opts.map(([v, text]) => { const b = el("button", "", text); b.type = "button"; b.dataset.v = v; return b; })); s.id = id; s.setAttribute("role", "group"); s.setAttribute("aria-label", name); return s; };
  const sl = (name, does, ...rest) => el("div", "sl", el("b", "", name), el("small", "", does), ...rest);
  const range = el("input"); range.type = "range"; range.id = "anSpeed"; range.min = 50; range.max = 200; range.step = 10; range.setAttribute("aria-label", "Speed");
  const fast = el("b"); fast.id = "anFast";
  const off = el("p", "hint", "The Windows Companion is off, so its chat box and start-up settings can't be changed just now."); off.id = "anNoDesk"; off.hidden = true;
  const top = el("div", "card",
    el("div", "group", line("anOn", "Play Animations", "Every animation below, on every Companion."), line("anSounds", "Play Their Sounds", "Follows your volume and Quiet Hours. Update sounds are under Bots, Celebrations.")),
    el("div", "group", sl("How Lively", "How often they play by themselves.", seg("anLively", "How Lively", Object.keys(LIVELY).map((k) => [k, k]))),
      sl("Speed", "How fast everything moves.", range, el("div", "ends", el("span", "", "Half"), fast, el("span", "", "Double")))), off);
  const reset = el("button", "btn small", "Reset To Defaults"); reset.type = "button"; reset.id = "anReset";
  const sizes = ["bigTake", "bigSize", "bigIdle"].map(block), words = $("animRepeat").closest(".group").querySelector(".always").closest(".line");
  const more = el("details", "integ", el("summary", "", el("b", "", "More Options"), el("span", "sum-hint", "usually best left as they are")),
    el("div", "integ-body",
      el("div", "group", sl("How To Pick", "When more than one could play. Press Like on your favourites below.", seg("anPick", "How To Pick", [["0", "Surprise Me"], ["1", "Take Turns"], ["2", "Favourites More Often"]])),
        line("anRepeat", "Never The Same One Twice In A Row", "Unless it's the only one that fits."),
        line("anSkip", "Stay Out Of The Way", "Skip with a click or typing, and stay still in full-screen apps."),
        line("anWindows", "Follow The Windows Animation Setting", "Stay still when Windows has animations turned off."), words),
      el("div", "group", ...["bigUpdates", "bigFun", "bigBox", "bigMove"].map(block), ...sizes, deskOnly("showBot"), block("pstBots"), block("pstDesk")),
      el("div", "group", line("anEach", "Set Each Group Separately", "Gives each group below its own speed and how often. The controls above then set them all at once.")),
      el("div", "reset", reset)));
  more.id = "anMore";
  page.append(top, more, el("h3", "", "The Animations"));

  // ---- the six groups. A group's switch is the switches of the sections in it.
  const parts = [...$("animParts").querySelectorAll(":scope > details")], at = (p) => parts.findIndex((d) => d.dataset.part === p);
  const house = at("house"), moves = at("moves");
  const chat = [...parts.slice(0, house), ...parts.slice(moves)], news = [...parts.slice(house, moves), ...$("pstParts").children];
  const together = [...$("grpParts").children], themed = [...$("bigParts").children];
  // [its name, hint, what's in it, the switches that are its own, what must be on for it, its sliders when set separately]
  const GROUPS = [
    ["chat", "In The Chat", "clearing, replies and thinking", chat, null, ["animOn"], ["animSpeed", "animChance"]],
    ["news", "Announcements", "calls, timers, reminders and messages", news, null, ["animOn", "pstOn"], ["animNews", "pstSpeed", "pstOften"]],
    ["together", "Together", "when Companions are joined", together, null, ["grpOn"], ["grpSpeed", "grpEvery"]],
    ["themed", "Themed", "Wild West, Samurai, games and films", themed, null, ["bigOn"], ["bigSpeed", "bigEvery"]],
    ["start", "Start-Up And Shutdown", "how it comes and goes", [deskOnly("showStart"), deskOnly("showStop"), $("showList")], ["showStart", "showStop"], ["showOn"], ["showSpeed", "showChance"]],
    ["net", "No Internet", "while the internet is away, on every screen", [el("div", "group", ...["netBots", "netDesk", "netChat", "netStay"].map(block)), $("netList")], ["netOn"], ["netOn"], ["netSpeed"]]];
  const NAMES = {animSpeed: "Chat Box Speed", animNews: "How Often, For Announcements", pstSpeed: "Message Speed", pstOften: "How Often, For Messages", showChance: "How Often"};
  const groups = GROUPS.map(([id, name, hint, list, own, need, sliders]) => {
    const all = sw("anG-" + id, name), pill = el("span", "pill"), each = el("div", "group an-each");
    for (const s of sliders) { const b = /^(anim|show)/.test(s) ? deskOnly(s) : block(s); if (NAMES[s]) b.querySelector("b").textContent = NAMES[s]; each.append(b); }
    const body = el("div", "integ-body", each, ...list);
    const d = el("details", "integ", el("summary", "", el("b", "", name), el("span", "sum-hint", hint), pill, el("label", "switch", all, el("span"))), body);
    d.id = "an-" + id; page.append(d);
    // the sections' own switches (a start-up one has two of its own)
    const switches = own || list.map((s) => s.querySelector(":scope > summary input").dataset);
    const input = (s) => typeof s === "string" ? $(s) : page.querySelector(s.anim ? `[data-anim="${s.anim}"]` : s.grp ? `[data-grp="${s.grp}"]` : `[data-pst="${s.pst}"]`);
    all.onchange = () => {
      const on = all.checked;
      if (on) for (const n of need) flip(n, true);
      for (const s of switches) { const i = input(s); if (!i.disabled && i.checked !== on) { i.checked = on; fire(i, "change"); } }
      sync();
    };
    return {d, all, pill, each, need, inputs: () => switches.map(input)};
  });
  // (where a panel says why something couldn't be saved, or that nobody is joined)
  $("an-together").querySelector(".integ-body").prepend($("grpAlone"), $("grpErr"));
  $("an-themed").querySelector(".integ-body").prepend($("bigErr"));
  $("an-news").querySelector(".integ-body").prepend($("pstErr"));
  $("an-net").querySelector(".integ-body").prepend($("netErr"));
  let each = localStorage.getItem("anEach") === "1", held = 0;
  const same = (l) => l.every((x) => x === l[0]) ? l[0] : null;
  function sync() {
    const on = (ids) => ids.some((i) => $(i).checked);
    $("anOn").checked = on(MASTER); $("anSounds").checked = on(SOUNDS);
    for (const [id, ids] of Object.entries(ALL)) $(id).checked = ids.every((i) => $(i).checked);
    const speed = same(SPEEDS.map((i) => +$(i).value));
    if (Date.now() - held > 1500) range.value = speed ?? $("animSpeed").value;
    fast.textContent = Date.now() - held > 1500 && speed == null ? "Different In Each Group" : range.value + "%" + (+range.value === 100 ? ", as it comes" : "");
    const now = HOW.map((i) => +$(i).value);
    $("anLively").querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(LIVELY[b.dataset.v].every((v, i) => v === now[i]))));
    const pick = same(PICKS.map(pressed));
    $("anPick").querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.v === pick)));
    $("anEach").checked = each;
    off.hidden = !$("animOn").disabled;
    // a message's animations wait for Intercom, as its own panel did
    const post = !(window.intercomOn && intercomOn() === false);
    for (const g of groups) {
      g.each.hidden = !each;
      let n = 0, left = 0;
      for (const row of g.d.querySelectorAll(".line")) {
        if (!row.querySelector(".play")) continue;
        const section = row.closest("details.integ"), dislike = row.querySelector('[aria-label^="Dislike "]');
        const own = row.querySelector(".switch input"); // (a No Internet one has a switch of its own)
        n++; if ((!own || own.checked) && (section === g.d || section.querySelector(":scope > summary input").checked) && dislike.getAttribute("aria-pressed") !== "true") left++;
      }
      const inputs = g.inputs();
      g.all.checked = g.need.some((i) => $(i).checked) && inputs.some((i) => i.checked);
      g.pill.textContent = !g.all.checked || !left ? "Off" : left === n ? "All " + n + " On" : left + " of " + n + " On";
    }
    for (const s of $("an-news").querySelectorAll("details[data-part]")) if (s.querySelector("[data-pst]")) { s.inert = !post; s.classList.toggle("an-rest", !post); }
  }
  $("anOn").onchange = (e) => { for (const i of MASTER) flip(i, e.target.checked); sync(); };
  $("anSounds").onchange = (e) => { for (const i of SOUNDS) flip(i, e.target.checked); sync(); };
  for (const [id, ids] of Object.entries(ALL)) $(id).onchange = (e) => { for (const i of ids) flip(i, e.target.checked); sync(); };
  range.oninput = () => { held = Date.now(); for (const i of SPEEDS) slide(i, +range.value); sync(); };
  $("anLively").querySelectorAll("button").forEach((b) => b.onclick = () => { LIVELY[b.dataset.v].forEach((v, i) => slide(HOW[i], v)); sync(); });
  $("anPick").querySelectorAll("button").forEach((b) => b.onclick = () => { for (const i of PICKS) press(i, b.dataset.v); sync(); });
  $("anEach").onchange = (e) => { each = e.target.checked; localStorage.setItem("anEach", each ? "1" : "0"); sync(); };
  reset.onclick = () => { held = 0; for (const i of ["animReset", "grpReset", "bigReset", "showReset", "pstReset", "netReset"]) if (!$(i).disabled) $(i).click(); sync(); };
  // the panels behind draw themselves when the bridge says something: this page looks again while it's showing
  page.addEventListener("click", () => setTimeout(sync));
  page.addEventListener("change", () => setTimeout(sync));
  setInterval(() => { if (page.offsetParent) sync(); }, 400);
  window.animationsDraw = sync;
  sync();
})();
