// DeskBudai app: Message Animations, under Intercom: what plays when something is sent or comes in. The choices are kept by
// the bridge (src/intercom/films.rs) and come with the Intercom's state. Runs before intercom.js, which shows it.
(() => {
  const el = elKids;
  const D = {on: true, bots: true, desk: true, speed: 100, often: 100, pick: 0, repeat: true, skip: true, full: true, windows: true, parts: 63};
  // [name, hint, its name on the bridge, the animations]. An animation's place in its list is its number: add new ones at the end.
  const PARTS = [
    ["Messages", "sent and received", "message", [
      ["Stamp And Send", "A stomp puts the stamp on, and it opens into the message"],
      ["Pigeon Post", "A pigeon collects the letter and drops it off"]]],
    ["Voice Notes", "sent and received", "note", [
      ["Bubble Mail", "Your voice in a bubble. A poke pops it open"],
      ["Message In A Bottle", "Corked, out to sea, and washed up"]]],
    ["Urgent Messages", "sent and received", "alert", [
      ["Big Red Button", "Slam the button. The siren turns above the words"]]],
    ["Announcements", "sent and received", "announce", [
      ["Town Crier", "Hat, bell and scroll"],
      ["Megaphone", "A great big shout that blows them back"],
      ["On Air", "Read out in the studio, and shown as the news"]]],
    ["Joined Companions", "played by the whole group", "joined", [
      ["Pass The Letter", "Sending a message: batted along the row"],
      ["Air Drop", "Getting a message: down by parachute"],
      ["Sing-Along", "Playing a voice note: they nod in time"],
      ["All Hands", "Getting an urgent message: the light sweeps every window"],
      ["Louder Each Time", "Announcing: from a whisper to a shout"],
      ["Big Banner", "Getting an announcement: a plane tows the words in"]]],
    ["Open Chat Box", "sent and received", "box", [
      ["Chat Box Post", "They bat your message out, and the next one in"]]]];
  for (const [, , part] of PARTS) D["like_" + part] = D["dislike_" + part] = 0;

  // what's chosen here goes before what the bridge last said, till it has all been saved
  let state = null, mine = null, saving = 0, wait = 0, queue = Promise.resolve();
  const now = () => mine || {...D, ...(state && state.anim)};
  function set(change) {
    mine = {...now(), ...change}; saving++; draw();
    queue = queue.then(async () => {
      let bad = "";
      try { intercomTook(await api("/api/intercom", {op: "anim", change})); } catch (e) { bad = e.message; }
      if (!--saving && !wait) mine = null;
      err.textContent = bad && "That couldn't be saved: " + bad; err.hidden = !bad; draw();
    });
  }
  const slide = (k, v) => { mine = {...now(), [k]: v}; clearTimeout(wait); const all = {speed: mine.speed, often: mine.often}; wait = setTimeout(() => { wait = 0; set(all); }, 250); draw(); };

  let told = null;
  async function play(part, n, at) {
    if (told) told.remove();
    told = null;
    try { await api("/api/intercom", {op: "anim_play", part, n}); } catch (e) {
      if (told) told.remove();
      told = el("small", "err", e.message.replace(/^./, (c) => c.toUpperCase()).replace(/\.?$/, ".")); told.setAttribute("role", "alert"); at.append(told);
    }
  }

  const seen = [], err = el("p", "err"); err.id = "pstErr"; err.hidden = true; err.setAttribute("role", "alert"); $("pstReset").parentElement.before(err);
  const button = (cls, label, text, act, id) => { const b = el("button", cls, text); b.type = "button"; b.dataset.pst = id; b.setAttribute("aria-label", label); b.onclick = act; return b; };
  function row(part, n, [name, does]) {
    const bit = 1 << n, w = el("div", "what", el("b", "", name), el("small", "", does)), p = button("play", "Play " + name, "", () => play(part, n, w), "play-" + part + n); p.title = "Play it now";
    const mark = (key, other) => () => { const a = now(); set({[key + "_" + part]: a[key + "_" + part] ^ bit, [other + "_" + part]: a[other + "_" + part] & ~bit}); };
    const like = button("btn small", "Like " + name, "Like", mark("like", "dislike"), "like-" + part + n), not = button("btn small", "Dislike " + name, "Dislike", mark("dislike", "like"), "dislike-" + part + n);
    const line = el("div", "line", p, w, el("span", "toolbar", like, not));
    seen.push((a) => { for (const [b, k] of [[like, "like"], [not, "dislike"]]) { const on = !!(a[k + "_" + part] & bit); b.setAttribute("aria-pressed", String(on)); b.classList.toggle("primary", on); } line.classList.toggle("not", !!(a["dislike_" + part] & bit)); });
    return line;
  }
  PARTS.forEach(([name, hint, part, list], i) => {
    const all = el("input"), pill = el("span", "pill"), body = el("div", "integ-body", ...list.map((it, n) => row(part, n, it)));
    all.type = "checkbox"; all.setAttribute("aria-label", name); all.dataset.pst = "part-" + part; all.onchange = () => { const p = now().parts; set({parts: all.checked ? p | 1 << i : p & ~(1 << i)}); };
    const d = el("details", "integ", el("summary", "", el("b", "", name), el("span", "sum-hint", hint), pill, el("label", "switch", all, el("span"))), body); d.dataset.part = part; $("pstParts").append(d);
    seen.push((a) => { const on = !!(a.parts & 1 << i), n = list.length, left = list.filter((_, x) => !(a["dislike_" + part] & 1 << x)).length; all.checked = on; pill.textContent = !on || n === 1 && !left ? "Off" : n === 1 ? "On" : left === n ? "All " + n + " On" : left + " of " + n + " On"; });
  });

  const SW = [["pstOn", "on"], ["pstBots", "bots"], ["pstDesk", "desk"], ["pstRepeat", "repeat"], ["pstSkip", "skip"], ["pstFull", "full"], ["pstWindows", "windows"]];
  function draw() {
    const a = now();
    for (const [id, k] of SW) $(id).checked = !!a[k];
    $("pstSpeed").value = a.speed; $("pstOften").value = a.often;
    $("pstFast").textContent = a.speed + "%" + (a.speed === D.speed ? ", as it comes" : "");
    $("pstTimes").textContent = a.often >= 100 ? "Every time" : "About " + a.often / 10 + (a.often === 10 ? " time" : " times") + " in 10";
    $("pstPick").querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(+b.dataset.v === a.pick)));
    for (const f of seen) f(a);
  }
  /** The Intercom's page has been drawn: the panel shows with it, and is greyed out with the rest when Intercom is off. */
  window.pstDraw = (I) => {
    state = I; const d = $("pstAnim"); d.hidden = false; d.inert = !I.on; d.classList.toggle("ic-rest", !I.on); d.classList.toggle("off", !I.on); draw();
  };
  for (const [id, k] of SW) $(id).onchange = (e) => set({[k]: e.target.checked});
  $("pstSpeed").oninput = (e) => slide("speed", +e.target.value);
  $("pstOften").oninput = (e) => slide("often", +e.target.value);
  $("pstPick").querySelectorAll("button").forEach((b) => b.onclick = () => set({pick: +b.dataset.v}));
  $("pstSpeedReset").onclick = () => { clearTimeout(wait); wait = 0; set({speed: D.speed, often: now().often}); };
  $("pstReset").onclick = () => { clearTimeout(wait); wait = 0; set({...D}); };
  draw();
})();
