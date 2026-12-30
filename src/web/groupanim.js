// DeskBudai app: Group Animations, what joined Companions do together, and Themed and Update Animations, which one on its own
// or a shared chat box plays too. One set of choices for them all, kept by the bridge (src/companions.rs) and passed on to every Companion. Runs after companions.js, before subtabs.js.
(() => {
  const el = elKids;
  const BIG_EVERY = [120, 60, 45, 30, 20, 15, 10, 5];
  const BEST = 255, UPDATES = 16, FUN = 32, CALLS = 64;
  // the usual choices: this page's, and those on Themed and Update Animations
  const D = {on: true, speed: 100, every: 5, pick: 0, repeat: true, skip: true, full: true, windows: true};
  const BIG_D = {big_on: true, big_box: true, big_sound: false, big_every: 20, big_speed: 100, big_pick: 0, take: BEST, box_size: 1, box_idle: 5, move: true, off: 0, like_updates: 0, dislike_updates: 0, like_calls: 0, dislike_calls: 0};
  // Themed and Update Animations, in sections. A section's place is its bit in `off`, and the first of each three is the
  // animation's number (desktop/src/grp/update/gather.rs: `section`).
  const THEMES = [
    ["Update Classics", "the ones you know, and the big group shows", [
      [0, "Level Up", "Experience hops from window to window"],
      [1, "Evolution", "Into the egg, and out as something new"],
      [2, "Power Up", "They all blaze and flash together"],
      [3, "Boss Battle", "A bug swallows one of them, and the others fight to free it"],
      [4, "Space Launch", "They count down, and up goes the rocket"],
      [5, "Mad Lab", "One is the experiment, and the others charge it up"],
      [6, "Vault Heist", "Each cracks a number, and the big door swings open"],
      [7, "Potion Brew", "They throw things in the pot until it boils over"],
      [8, "Big Gig", "A band joins in, one by one"],
      [9, "Giant Robot", "They all climb in and become one"],
      [10, "Storm Voyage", "Pirate hats on, and one ship through a storm to land"]]],
    ["Wild West", "showdowns, and a town to guard", [
      [15, "Wild West", "Hats on, and tumbleweed goes by: who draws first?"],
      [16, "Sunset Showdown", "A coin goes up, and they draw as it lands"],
      [17, "Guard The Town", "Raiders ride in, and the lawman stands in their way"]]],
    ["Samurai", "quick blades, in colour or black and white", [
      [13, "Samurai", "Mist, moonlight and one clean cut"],
      [14, "Samurai Two", "Like an old black and white film, with one splash of red"]]],
    ["Machines", "armour, giants and a lift-off", [
      [18, "Space Mech", "They climb in, power up and take off"],
      [12, "Alert Titan", "An alarm goes, the gates open, and a giant gets up"],
      [11, "Living Armour", "Armour grows over them piece by piece, and they wake up in it"]]],
    ["Games", "quests, crystals, blocks and an open road", [
      [19, "The Quest", "A hero in a green hood finds the treasure"],
      [20, "Soldiers", "Helmets on, eyes up, and hold the line"],
      [21, "The Crystals", "A party takes turns against a big beetle"],
      [22, "Crystals, Wandering", "The same party on its way, seen from above"],
      [23, "Coast Road", "A drive along the sea as the sun goes down"],
      [24, "Block Jump", "Run, jump and ring the bell"]]],
    ["The Hive Ship", "something is moving in the vents", [
      [25, "The Tracker", "Beep, beep: something's coming closer along the ceiling"],
      [26, "Do Not Touch The Egg", "Somebody touches the egg, and gets a slimy new hat"],
      [27, "Out Of The Airlock", "The queen is aboard. Hold on tight, and press the button"]]],
    ["Machine From Tomorrow", "a visitor in a ball of lightning", [
      [28, "Arrival", "Lightning, a crater, and somebody who needs those glasses"],
      [29, "Machine Vision", "All that it sees, down to the biscuit"]]],
    ["The Long Road", "a company, a ring and a mountain", [
      [30, "The Cursed Ring", "It goes from hand to hand, then into the fire"],
      [31, "Hold The Bridge", "A beast of smoke and flame, and nobody lets it by"],
      [32, "Light The Beacons", "One fire answers another, from peak to peak"],
      [33, "The Walking Company", "Over the hills, through snow and mine to the mountain"]]],
    ["The Winter Crown", "ice, plugs and a small dragon", [
      [34, "The Throne Of Plugs", "One more plug, and somebody gets the crown"],
      [35, "Baby Dragon", "It sneezes, and it's never the same thing twice"],
      [36, "The Ice Wall", "The horn sounds, and a dragon comes out of the snow"],
      [37, "The Clockwork Map", "Turn the crank, and whole lands rise up"]]],
    ["Longship", "horns, hammers and a sea serpent", [
      [38, "Dragon Prow", "Out into the northern lights, and a whale comes up to look"],
      [39, "The Forge", "Bellows, hammer and lightning make an axe"],
      [40, "The Feast Hall", "A roast, a drum and a very long song"],
      [41, "Shield Wall", "Shields up, one over the next, and here come the arrows"],
      [42, "All Row", "Pull together, or the serpent has the boat"]]]];
  // Calling Guests In: a guest's way there and back. Its place here is its number (desktop/src/grp/update/calls/)
  const CALLED = [
    ["The Whistle", "A deep breath, two sharp blasts, and they swoop in"],
    ["The Telephone", "One rings the system tray, and up they come, still talking"],
    ["The Megaphone", "OVER HERE! And they pop up from behind the taskbar"],
    ["The Searchlight", "Eyes shine in the sky, and help floats down. Balloons take them home"],
    ["The Dinner Bell", "Ding ding! Nobody has ever arrived faster, or in a bib"],
    ["The Fishing Rod", "A cast across to the system tray, a bite, and up they come"],
    ["The Paper Plane", "An invitation goes out by plane, and the answer flies back with two aboard"],
    ["The Airstrike", "Targets, three jets, and in they drop. Only the confetti goes off"],
    ["The Parachute Drop", "They jump from a small aeroplane. The wind or a helicopter takes them home"],
    ["The Elevator", "One press of the button, and up it comes from below the taskbar"]];
  // [name, hint, its name on the bridge, the animations]. An animation's place in its list is its number: add new ones at the
  // end. A string is a heading, and {} a row that's only there to be read: neither is counted.
  const PARTS = [
    ["Idle Together", "little games when nothing is going on", "idle", [
      ["Catching Yawns", "One yawns, and it spreads to the rest"],
      ["Bubble Keep-Up", "Everyone keeps a wandering bubble in the air until it pops"],
      ["Pass It On", "A whisper goes round, then they all giggle"],
      ["Mexican Wave", "Up and down, one after another, along the group"],
      ["Staring Contest", "For two Companions: who blinks first?"],
      ["Hide And Seek", "One hides at another's place, and the rest look for it"],
      ["Nodding Off", "One falls asleep, and a neighbour knocks on its box to wake it"],
      ["Big Sneeze", "One sneezes, and it blows the others about"]]],
    ["Joining And Moving", "when you drag, join or unclip them", "moves", [
      ["Warm Welcome", "A Companion joins the group"],
      ["See You Soon", "A Companion leaves the group"],
      ["Pass It Along", "The others watch whoever is answering"],
      ["Copycat", "They copy each other's moves, when nothing is going on"],
      ["Upsy Daisy", "You pick one up and put it down"],
      ["Budge Up", "One comes close, and the others make room"],
      ["Piggyback", "One lands on top of another"],
      ["Round The Other Side", "You carry one over to the far end"],
      ["All Aboard", "You move the whole group. Shake it and they all go dizzy"],
      ["Just Teasing", "You bring one close, then take it away again"],
      ["Mind The Drop", "You unclip the one below, and the one on top drops down"]]],
    ["Chat Box", "in the chat box they share", "chat", [
      {name: "Reading Along", does: "Everyone's eyes follow your words while you type"},
      ["All Eyes On It", "The others watch the one that's working out an answer"],
      ["You're On", "You choose who answers, and it takes its place"],
      ["Round Of Applause", "You say thank you, or a job goes well"],
      ["Heave Ho", "New Chat or Clear: they push the old words away"],
      ["Catching Yawns", "When it's quiet: one yawns, and it spreads"],
      ["Bubble Keep-Up", "When it's quiet: a bubble is kept in the air"],
      ["Pass It On", "When it's quiet: a whisper runs down the line"],
      ["Hop Down", "New Chat or Clear: they hop and stamp together, and the words drop off"],
      ["Big Breath", "New Chat or Clear: a deep breath, then they blow the words away"],
      ["Lights Out", "New Chat or Clear: they stamp on a switch, and it's all clear"]]],
    ["Side Bar", "how it opens and closes for a group", "side", [
      "Opens",
      ["Stack Stomp", "They pile up, and the top one's stomp shakes down to the button"],
      ["Relay Barge", "A push is passed along the row and out through the wall"],
      ["Follow The Look", "They all look left, and it slides out to where they're looking"],
      ["Rolling Wave", "A wave rolls along the row and carries it out"],
      "Closes",
      ["Tug Of War", "All on one rope, they lean back and pull it shut"],
      ["Chain Magnet", "They close up into a chain, and the magnet draws it in"],
      ["Haul It Home", "They line up at the far edge and slide it shut like a door"],
      ["Deep Breath In", "They breathe in together, and it's drawn shut"],
      ["Wind It In", "Each pair turns like the handle on a winch"]]]];
  // the order the rows are shown in, where that isn't by number
  const ORDER = {chat: [0, 1, 2, 3, 7, 8, 9, 4, 5, 6]};
  for (const [, , part] of PARTS) D["like_" + part] = D["dislike_" + part] = 0;

  // what's chosen here goes before what the bridge last said, till it has all been saved
  let mine = null, saving = 0, wait = 0, queue = Promise.resolve();
  const many = () => (S && S.desktop && S.desktop.companions) || {};
  const now = () => mine || {...D, ...BIG_D, parts: 127, ...many().group_anim};
  function set(change) {
    // (`take_each` is sent as what's different: null for none of them)
    const a = now(); mine = {...a, ...change}; if (change.take_each) mine.take_each = {...a.take_each, ...change.take_each}; saving++; draw();
    queue = queue.then(async () => {
      let bad = "";
      try { const c = await api("/api/companions", {op: "group_anim", change}); if (S.desktop) S.desktop.companions = c; } catch (e) { bad = e.message; }
      if (!--saving && !wait) mine = null;
      for (const e of errs) { e.textContent = bad && "That couldn't be saved: " + bad; e.hidden = !bad; }
      draw();
    });
  }
  // a mask of an animation's own bit, and whether a list has it (JavaScript's own << stops at 31, and there are more of them)
  const bitOf = (n) => 2 ** n, has = (list, n) => Math.floor(list / bitOf(n)) % 2 === 1;
  const put = (list, n, on) => list + (on ? 1 : -1) * (has(list, n) === on ? 0 : bitOf(n));
  const slide = (k, v) => { mine = {...now(), [k]: v}; clearTimeout(wait); const all = {speed: mine.speed, every: mine.every, big_speed: mine.big_speed, big_every: mine.big_every}; wait = setTimeout(() => { wait = 0; set(all); }, 250); draw(); };

  let told = null;
  async function play(part, n, at) {
    if (told) told.remove();
    told = null;
    try { await api("/api/companions", {op: "group_play", part, n}); } catch (e) {
      if (told) told.remove();
      told = el("small", "err", e.message.replace(/^./, (c) => c.toUpperCase()) + "."); told.setAttribute("role", "alert"); at.append(told);
    }
  }

  const seen = [], errs = ["grp", "big"].map((id) => { const e = el("p", "err"); e.id = id + "Err"; e.hidden = true; e.setAttribute("role", "alert"); $(id + "Reset").parentElement.before(e); return e; });
  const what = (name, does) => el("div", "what", el("b", "", name), el("small", "", does));
  const button = (cls, label, text, act, id) => { const b = el("button", cls, text); b.type = "button"; b.dataset.grp = id; b.setAttribute("aria-label", label); b.onclick = act; return b; };
  function row(part, n, [name, does], how, more) {
    const w = what(name, does), p = button("play", "Play " + name, "", () => play(how ? how() : part, n, w), "play-" + part + n); p.title = "Play it now";
    const mark = (key, other) => () => { const a = now(); set({[key + "_" + part]: put(a[key + "_" + part], n, !has(a[key + "_" + part], n)), [other + "_" + part]: put(a[other + "_" + part], n, false)}); };
    const like = button("btn small", "Like " + name, "Like", mark("like", "dislike"), "like-" + part + n), not = button("btn small", "Dislike " + name, "Dislike", mark("dislike", "like"), "dislike-" + part + n);
    const line = el("div", "line", p, w, el("span", "toolbar", ...(more ? [more] : []), like, not));
    seen.push((a) => { for (const [b, k] of [[like, "like"], [not, "dislike"]]) { const on = has(a[k + "_" + part], n); b.setAttribute("aria-pressed", String(on)); b.classList.toggle("primary", on); } line.classList.toggle("not", has(a["dislike_" + part], n)); });
    return line;
  }
  /** A section that opens, with a switch of its own, and how many of its animations (`nums`) aren't disliked in `list`. */
  function section(at, id, name, hint, nums, list, is, turn) {
    const all = el("input"), pill = el("span", "pill"), body = el("div", "integ-body"), n = nums.length;
    all.type = "checkbox"; all.setAttribute("aria-label", name); all.dataset.grp = "part-" + id; all.onchange = () => turn(all.checked);
    const d = el("details", "integ", el("summary", "", el("b", "", name), el("span", "sum-hint", hint), pill, el("label", "switch", all, el("span"))), body); d.dataset.part = id; $(at).append(d);
    seen.push((a) => { const on = is(a), left = nums.filter((x) => !has(a["dislike_" + list], x)).length; all.checked = on; pill.textContent = !on ? "Off" : left === n ? "All " + n + " On" : left + " of " + n + " On"; });
    return body;
  }
  PARTS.forEach(([name, hint, part, list], i) => {
    const body = section("grpParts", part, name, hint, list.filter(Array.isArray).map((_, x) => x), part, (a) => !!(a.parts & 1 << i), (on) => { const p = now().parts; set({parts: on ? p | 1 << i : p & ~(1 << i)}); });
    const rows = [];
    for (const it of list) {
      if (typeof it === "string") body.append(el("h4", "", it));
      else if (!Array.isArray(it)) body.append(el("div", "line", what(it.name, it.does), el("span", "pill always", "Always On")));
      else { const r = row(part, rows.length, it); rows.push(r); body.append(r); }
    }
    for (const x of ORDER[part] || []) body.append(rows[x]);
  });
  // how many take part in this one: a number of its own, or 0 for what's chosen above
  function number(n, name) {
    const s = el("select", "gnum"); s.setAttribute("aria-label", "How Many Take Part in " + name); s.title = "How many take part. Auto: as chosen above"; s.dataset.grp = "take" + n;
    for (let i = 0; i <= 8; i++) { const o = el("option", "", i ? String(i) : "Auto"); o.value = i; s.append(o); }
    s.onchange = () => set({take_each: {[n]: +s.value}});
    seen.push((a) => { s.value = (a.take_each || {})[n] || 0; });
    return s;
  }
  // (with only updates switched on, Play shows it as it is for one)
  const how = () => ((now().parts & (UPDATES | FUN)) === UPDATES ? "updates" : "big");
  // (how guests come and go is above the animations themselves)
  const calls = section("bigParts", "calls", "Calling Guests In", "how extra Companions arrive and leave", CALLED.map((_, n) => n), "calls", (a) => !!(a.parts & CALLS), (on) => { const p = now().parts; set({parts: on ? p | CALLS : p & ~CALLS}); });
  calls.append(el("p", "hint", "When an animation needs more Companions than you have, one of yours calls them in. With this off they come out of the system tray by themselves, and with Move Windows Into Place off they just appear."), ...CALLED.map((r, n) => row("calls", n, r)));
  THEMES.forEach(([name, hint, list], i) => {
    const body = section("bigParts", "theme" + i, name, hint, list.map((r) => r[0]), "updates", (a) => !(a.off & 1 << i), (on) => { const o = now().off; set({off: on ? o & ~(1 << i) : o | 1 << i}); });
    for (const [n, called, does] of list) body.append(row("updates", n, [called, does], how, number(n, called)));
  });

  const SW = [["grpOn", "on"], ["grpRepeat", "repeat"], ["grpSkip", "skip"], ["grpFull", "full"], ["grpWindows", "windows"], ["bigOn", "big_on"], ["bigBox", "big_box"], ["bigSound", "big_sound"], ["bigMove", "move"]];
  const often = (n) => "About every " + (n === 1 ? "minute" : n === 60 ? "hour" : n === 120 ? "2 hours" : n + " minutes");
  const fast = (n) => n + "%" + (n === 100 ? ", as it comes" : "");
  const chosen = (id, v) => $(id).querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(+b.dataset.v === v)));
  let last = 4;
  function draw() {
    const a = now(), joined = !!many().joined;
    // (what it said about not being joined goes as they join)
    if (joined && !$("grpAlone").hidden && told) { told.remove(); told = null; }
    $("grpAlone").hidden = joined;
    for (const [id, k] of SW) $(id).checked = !!a[k];
    $("grpSpeed").value = a.speed; $("grpEvery").value = idNear(ID_PLAY, a.every); $("bigSpeed").value = a.big_speed; $("bigEvery").value = idNear(BIG_EVERY, a.big_every);
    $("grpFast").textContent = fast(a.speed); $("grpOften").textContent = often(a.every); $("bigFast").textContent = fast(a.big_speed); $("bigOften").textContent = often(a.big_every);
    $("bigUpdates").checked = !!(a.parts & UPDATES); $("bigFun").checked = !!(a.parts & FUN);
    const own = a.take > 0 && a.take !== BEST; if (own) last = a.take;
    chosen("grpPick", a.pick); chosen("bigPick", a.big_pick); chosen("bigTake", own ? -1 : a.take); chosen("bigNumber", a.take); chosen("bigSize", a.box_size); chosen("bigIdle", a.box_idle); $("bigIdle").parentElement.hidden = a.box_size !== 1; $("bigNumber").hidden = !own;
    for (const f of seen) f(a);
  }
  window.groupAnimDraw = draw;
  for (const [id, k] of SW) $(id).onchange = (e) => set({[k]: e.target.checked});
  $("grpSpeed").oninput = (e) => slide("speed", +e.target.value);
  $("grpEvery").oninput = (e) => slide("every", ID_PLAY[+e.target.value]);
  $("bigSpeed").oninput = (e) => slide("big_speed", +e.target.value);
  $("bigEvery").oninput = (e) => slide("big_every", BIG_EVERY[+e.target.value]);
  for (const [id, bit] of [["bigUpdates", UPDATES], ["bigFun", FUN]]) $(id).onchange = (e) => { const p = now().parts; set({parts: e.target.checked ? p | bit : p & ~bit}); };
  for (let i = 1; i <= 8; i++) { const b = el("button", "", String(i)); b.type = "button"; b.dataset.v = i; b.setAttribute("aria-label", i + (i === 1 ? " takes part" : " take part")); $("bigNumber").append(b); }
  for (const [id, k] of [["grpPick", "pick"], ["bigPick", "big_pick"], ["bigTake", "take"], ["bigNumber", "take"], ["bigSize", "box_size"], ["bigIdle", "box_idle"]]) $(id).querySelectorAll("button").forEach((b) => b.onclick = () => set({[k]: +b.dataset.v < 0 ? last : +b.dataset.v}));
  // (a slider that was only just let go of is saved with it)
  const reset = (change) => { const {speed, every, big_speed, big_every} = now(); clearTimeout(wait); wait = 0; set({speed, every, big_speed, big_every, ...change}); };
  $("grpSpeedReset").onclick = () => reset({speed: 100});
  $("bigSpeedReset").onclick = () => reset({big_speed: 100});
  $("grpReset").onclick = () => reset({...D, parts: now().parts | 15});
  $("bigReset").onclick = () => reset({...BIG_D, take_each: null, parts: now().parts | UPDATES | FUN | CALLS});
  draw();
})();
