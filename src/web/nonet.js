// DeskBudai app: the No Internet animations. Their choices are kept by the bridge (src/nonet.rs). The panel made here goes
// into the Animations page (animations.js), which works its controls along with all the others: so it runs before that.
(() => {
  const el = elKids;
  const D = {on: true, bots: true, desk: true, chat: true, sounds: true, speed: 100, stay: 20, pick: 0, repeat: true, full: true, windows: true, off: 0, like: 0, dislike: 0};
  // their numbers go by their places: add new ones at the end
  const FILMS = [["Desert Island", "Washed up with one bar of signal and a message in a bottle"], ["The Lighthouse", "The lamp goes out in a storm, so it keeps watch with a lantern"], ["Deep Dive", "Something bites through the cable on the sea bed"],
    ["The Jungle", "A monkey pulls the plug, and won't give it back"], ["The Arcade", "The game stops, so it's noughts and crosses in the dark"]];

  const what = (name, does) => el("div", "what", el("b", "", name), el("small", "", does));
  const button = (cls, label, text, act, id) => { const b = el("button", cls, text); b.type = "button"; b.dataset.net = id; b.setAttribute("aria-label", label); b.onclick = act; return b; };
  const check = (id, label) => { const i = el("input"); i.type = "checkbox"; i.id = id; i.setAttribute("aria-label", label); return i; };
  const SW = [["netOn", "on", "Play No Internet Animations", "Off means only the words \"No Internet\" show under the face."], ["netBots", "bots", "On Bots", "Every bot of yours with a screen."], ["netDesk", "desk", "On Windows Companions", "Over the face, or in the chat box if that's open."],
    ["netChat", "chat", "In The Chat Box", "Off means the top of the chat box says No Internet, and that's all."], ["netSounds", "sounds", "Play Their Sounds", "Follows your volume and Quiet Hours."],
    ["netRepeat", "repeat", "Never The Same One Twice In A Row", "Unless it's the only one."], ["netFull", "full", "Stay Still In Full-Screen Apps", "For Companions."], ["netWindows", "windows", "Follow The Windows Animation Setting", "For Companions."]];
  const lines = SW.map(([id, , name, does]) => el("div", "line", what(name, does), el("label", "switch", check(id, name), el("span"))));
  const slider = (id, name, does, min, max, step, ends, now) => {
    const i = el("input"); i.type = "range"; i.id = id; i.min = min; i.max = max; i.step = step; i.setAttribute("aria-label", name + ", No Internet");
    const b = el("b"); b.id = now; return el("div", "sl", el("b", "", name), el("small", "", does), i, el("div", "ends", el("span", "", ends[0]), b, el("span", "", ends[1])));
  };
  const pick = el("span", "seg", ...["Surprise Me", "Take Turns", "Favourites More Often"].map((t, v) => { const b = el("button", "", t); b.type = "button"; b.dataset.v = v; return b; })); pick.id = "netPick"; pick.setAttribute("role", "group"); pick.setAttribute("aria-label", "How To Pick, No Internet");
  const list = el("div", "group"), err = el("p", "err"), reset = el("button", "btn small", "Reset To Defaults"); list.id = "netList"; err.id = "netErr"; err.hidden = true; err.setAttribute("role", "alert"); reset.type = "button"; reset.id = "netReset";
  const panel = el("details", "integ", el("summary", "", el("b", "", "No Internet")), el("div", "integ-body", ...lines, slider("netSpeed", "Animation Speed", "How fast they move.", 50, 200, 5, ["Half", "Double"], "netFast"),
    slider("netStay", "How Long It Stays", "Then the usual face is back, with No Internet under it. A tap or a click does the same at once.", 5, 120, 5, ["5 seconds", "2 minutes"], "netSecs"), pick, err, list, reset));
  panel.id = "netAnim"; $("pstAnim").after(panel);

  // what's chosen here goes before what the bridge last said, till it has all been saved
  let state = null, mine = null, saving = 0, wait = 0, queue = Promise.resolve();
  const now = () => mine || {...D, ...state};
  function set(change) {
    mine = {...now(), ...change}; saving++; draw();
    queue = queue.then(async () => {
      let bad = "";
      try { state = await api("/api/nonet", {change}); } catch (e) { bad = e.message; }
      if (!--saving && !wait) mine = null;
      err.textContent = bad && "That couldn't be saved: " + bad; err.hidden = !bad; draw();
    });
  }
  const slide = (k, v) => { mine = {...now(), [k]: v}; clearTimeout(wait); const all = {speed: mine.speed, stay: mine.stay}; wait = setTimeout(() => { wait = 0; set(all); }, 250); draw(); };
  let told = null;
  async function play(n, at) {
    if (told) told.remove();
    told = null;
    try { await api("/api/nonet", {play: n}); } catch (e) {
      if (told) told.remove();
      told = el("small", "err", e.message.replace(/^./, (c) => c.toUpperCase()).replace(/\.?$/, ".")); told.setAttribute("role", "alert"); at.append(told);
    }
  }
  const seen = FILMS.map(([name, does], i) => {
    const bit = 1 << i, w = what(name, does), p = button("play", "Play " + name, "", () => play(i + 1, w), "play-" + i), on = check("", name); p.title = "Play it now"; on.removeAttribute("id"); on.dataset.net = "on-" + i;
    const mark = (key, other) => () => { const a = now(); set({[key]: a[key] ^ bit, [other]: a[other] & ~bit}); };
    const like = button("btn small", "Like " + name, "Like", mark("like", "dislike"), "like-" + i), not = button("btn small", "Dislike " + name, "Dislike", mark("dislike", "like"), "dislike-" + i);
    on.onchange = () => { const o = now().off; set({off: on.checked ? o & ~bit : o | bit}); };
    const line = el("div", "line", p, w, el("span", "toolbar", like, not), el("label", "switch", on, el("span"))); list.append(line);
    return (a) => { for (const [b, k] of [[like, "like"], [not, "dislike"]]) { const y = !!(a[k] & bit); b.setAttribute("aria-pressed", String(y)); b.classList.toggle("primary", y); } on.checked = !(a.off & bit); line.classList.toggle("not", !!((a.dislike | a.off) & bit)); };
  });
  function draw() {
    const a = now();
    for (const [id, k] of SW) $(id).checked = !!a[k];
    $("netSpeed").value = a.speed; $("netStay").value = a.stay;
    $("netFast").textContent = a.speed + "%" + (a.speed === D.speed ? ", as it comes" : "");
    $("netSecs").textContent = a.stay < 120 ? a.stay + " seconds" : "2 minutes";
    pick.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(+b.dataset.v === a.pick)));
    for (const f of seen) f(a);
  }
  for (const [id, k] of SW) $(id).onchange = (e) => set({[k]: e.target.checked});
  $("netSpeed").oninput = (e) => slide("speed", +e.target.value);
  $("netStay").oninput = (e) => slide("stay", +e.target.value);
  pick.querySelectorAll("button").forEach((b) => b.onclick = () => set({pick: +b.dataset.v}));
  reset.onclick = () => { clearTimeout(wait); wait = 0; set({...D}); };
  draw();
  const load = () => api("/api/nonet").then((s) => { state = s; draw(); window.animationsDraw && animationsDraw(); }).catch(() => setTimeout(load, 5000));
  load();
})();
