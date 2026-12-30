// DeskBudai app: Chat Box Animations. What the eyes get up to in the open chat box: in the chat, for announcements, and when
// the box itself moves. The Companion keeps these choices (`anim` in what it says of itself). Runs after companions.js, before subtabs.js.

// Every animation, by when it plays: [the part's name on the bridge, its heading, a hint, the animations]. An animation is
// [its id, its name, what it does]; ids and names are those in desktop/src/film (a test in src/news.rs holds the two together).
const FILMS = [
  ["clear", "Clearing The Chat", "when you press Clear", [
    ["K3", "Hop Down", "Stamps the words flat"],
    ["K4", "Big Breath", "Blows the words away"],
    ["K5", "Lights Out", "Presses the light switch"],
    ["T1", "High Noon", "The quick draw at sunset"],
    ["T2", "One Clean Cut", "One slash, in black and white"],
    ["T8", "Block Jump", "Your messages become platforms"],
    ["T9", "High Tide", "The words float away on rafts"],
    ["T12", "Coast Road", "A sunset drive past your messages"],
    ["T13", "Vault Heist", "Everything goes in the swag sack"]]],
  ["reply", "After A Reply", "when an answer has come", [
    ["K0", "Peekaboo", "Ducks behind the text box"],
    ["K1", "Paper Plane", "Throws one across the chat"],
    ["K2", "Hearts", "When you say thank you"],
    ["T5", "Treasure Room", "A chest under the last answer"],
    ["T7", "Your Turn", "Your question is a grumpy monster"],
    ["T15", "The Big Gig", "Sings you the answer"]]],
  ["think", "While It Thinks", "for longer answers", [
    ["T3", "Suit Up", "Living armour round the box"],
    ["T6", "Night Watch", "Night goggles and a searchlight"],
    ["T11", "Mad Lab", "Your question bubbles till it pops"],
    ["T14", "Deep Dive", "Down to the sea bed for the answer"]]],
  ["new", "Starting A New Chat", "a clean page", [
    ["T10", "Lift-Off", "By rocket"],
    ["T17", "Fresh Page", "In a sketchbook"],
    ["T18", "Magic Beans", "Up a beanstalk"],
    ["T19", "Tablecloth Trick", "One sharp tug"]]],
  ["old", "Opening An Old Chat", "from your history", [
    ["T4", "Titan Lift", "A giant puts your messages in place"],
    ["T16", "Rewind", "Off the tape"],
    ["T20", "The Big Dig", "Out of the sand"],
    ["T21", "Attic Box", "Out of a dusty trunk"]]],
  ["house", "Calls To The House", "someone calls everyone", [
    ["A1", "Dinner Gong", "Three good bongs from the chef"],
    ["A1B", "Tin Can Telephone", "Two tins and a bit of string"],
    ["A1C", "Sky Banner", "A little plane tows the news"],
    ["A1D", "Camp Triangle", "Nobody is watching the marshmallow"]]],
  ["urgent", "Urgent Messages", "words first, always", [
    ["A2", "Red Alert", "Shutters, beacons and a hard hat"],
    ["A2B", "Breaking News", "We interrupt this chat"],
    ["A2C", "Lighthouse", "The beam comes back to the words"],
    ["A2D", "Down The Pole", "Boots, helmet, hose"]]],
  ["event", "Meetings And Events", "about to start", [
    ["A3", "Departures Board", "A station board spells it out"],
    ["A3B", "Five-Minute Call", "Curtain up on your meeting"],
    ["A3C", "On The Grid", "One red light for every minute"],
    ["A3D", "Cuckoo Clock", "The cuckoo is running late as well"]]],
  ["timer", "Timers And Alarms", "time's up", [
    ["A4", "Runaway Alarm", "The alarm clock makes a run for it"],
    ["A4B", "Popcorn", "To the top of the chat"],
    ["A4C", "Last Round", "Saved by the bell"],
    ["A4D", "Pop-Up Toast", "The message, nicely burnt"]]],
  ["reminder", "Reminders", "one is due", [
    ["A5", "Pinned Up", "A note, slapped on and pinned"],
    ["A5B", "Elephants Never Forget", "Very careful, in a china shop"],
    ["A5C", "Fridge Magnets", "All the letters but one"],
    ["A5D", "Message On A Kite", "Hold on tight"]]],
  ["weather", "Bad Weather", "on its way", [
    ["A6", "Rain On The Way", "Umbrella up, just in time"],
    ["A6B", "Steamed-Up Window", "The forecast, drawn with a finger"],
    ["A6C", "The Frog Forecast", "One frog is delighted"],
    ["A6D", "Weather Desk", "Suns that won't stay stuck"]]],
  ["party", "Birthdays And Good News", "something to celebrate", [
    ["A7", "Surprise Party", "Somebody finds the light switch"],
    ["A7B", "Jack In The Box", "Wait. Wait. Boing"],
    ["A7C", "Firework Night", "Two rockets that can spell"],
    ["A7D", "Pass The Parcel", "Layer after layer after layer"]]],
  ["allow", "Allow Or Deny", "Claude Code asks", [
    ["A8", "Passport Control", "A border desk checks the papers"],
    ["A8B", "Castle Gate", "A goose waits at the drawbridge"],
    ["A8C", "Two Big Levers", "And nobody may touch either"],
    ["A8D", "Order In Court", "The gavel waits for your verdict"]]],
  ["briefing", "Morning Briefing", "your day ahead", [
    ["A9", "Front Page", "Your own morning paper"],
    ["A9B", "The Milk Round", "Your day, one bottle at a time"],
    ["A9C", "Breakfast Tray", "Today's specials"],
    ["A9D", "Cock-A-Doodle News", "Live from the farmyard"]]],
  ["break", "Breaks", "time for one", [
    ["A10", "Tea Break", "The kettle steams up the chat"],
    ["A10B", "Deck Chair", "The tide is coming in"],
    ["A10C", "Big Stretch", "A keep-fit class for the messages"],
    ["A10D", "Ice Cream Van", "The fifth scoop was a mistake"]]],
  ["offline", "A Bot Goes Offline", "and comes back", [
    ["A11", "Who Pulled The Plug?", "Follow the loose cable"],
    ["A11B", "Lost At Sea", "Fog, a tugboat and a loud horn"],
    ["A11C", "The Missing Poster", "A detective follows the eye-prints"],
    ["A11D", "Wrong Socket", "Not the duck, not the moon"]]],
  ["done", "A Long Job Is Done", "renders and the like", [
    ["A12", "That's A Wrap", "In the can, says the clapperboard"],
    ["A12B", "Fresh From The Oven", "Risen, iced and still warm"],
    ["A12C", "Gallery Night", "Velvet off, slightly crooked"],
    ["A12D", "End Of The Line", "Stamped Done, with a bow"]]],
  ["limit", "AI Limit", "nearly used up", [
    ["A13", "Running On Empty", "The little car runs dry"],
    ["A13B", "Hamster Power", "The hamster is tired"],
    ["A13C", "Last Biscuit", "The whole kitchen is looking"],
    ["A13D", "Desert Water Hole", "One drop left in the flask"]]],
  ["door", "Someone At The Door", "an announcement says so", [
    ["A14", "Ding Dong", "A look through the peephole"],
    ["A14B", "Letterbox Spy", "A home-made periscope"],
    ["A14C", "The Butler", "It is a very long corridor"],
    ["A14D", "Guard Dog", "It is not a big dog"]]],
  ["failed", "A Build Has Failed", "better luck next time", [
    ["A15", "Wobbly Tower", "One block too many"],
    ["A15B", "Burst Pipe", "A drip, then all of it at once"],
    ["A15C", "Damp Squib", "Three, two, one, pfft"],
    ["A15D", "Bug Hunt", "It has seen the net"]]],
  ["bedtime", "Quiet Hours", "starting now", [
    ["A16", "Bedtime", "Tucked in under a patchwork blanket"],
    ["A16B", "The Lamplighter", "One puff for every message"],
    ["A16C", "Shut Up Shop", "One late customer"],
    ["A16D", "The Night Owl", "Wide awake, for two seconds"]]],
  ["battery", "A Bot’s Battery Is Low", "a bot with a battery, not charging", [
    ["N1", "Pedal Power", "Pedalling to hold the charge"],
    ["N1B", "Space Breakdown", "The nearest socket is a planet away"],
    ["N1C", "One Heart Left", "Down to the last heart"],
    ["N1D", "Potato Power", "No plug? Then potatoes"]]],
  ["checks", "Ready To Merge", "a pull request on GitHub", [
    ["N2", "Strike", "One ball, three pins"],
    ["N2B", "The Dragon Approves", "A fussy inspector with a flame"],
    ["N2C", "Perfect Steps", "Three perfect dance steps"],
    ["N2D", "Signals Green", "Three signals go green"]]],
  ["focus", "Focus Time Starts", "a focus session begins", [
    ["N3", "Library Hush", "The chat is put away as books"],
    ["N3B", "Slow Motion", "Everything flies in, and time slows"],
    ["N3C", "Cushion Cannons", "Cushions for the noisy bells"],
    ["N3D", "Noise Off", "Headphones on"]]],
  ["focusdone", "A Focus Session Ends", "time for a break", [
    ["N4", "Ring The Bell", "One swing and the bell rings"],
    ["N4B", "Extra Ball", "Headed home on the pinball table"],
    ["N4C", "Thawed Out", "Thawed out in the ice bay"],
    ["N4D", "Gold Star", "A gold star on the blackboard"]]],
  ["deadline", "Due Today", "a deadline in your notes", [
    ["N5", "Running Sand", "A great hourglass turns over"],
    ["N5B", "Let Sleeping Dragons Lie", "A dragon asleep on the job"],
    ["N5C", "Last Page Standing", "The calendar invades"],
    ["N5D", "Cut The Red Tape", "Scissors to a bundle of forms"]]],
  ["newbot", "A New Bot Or Companion", "one has been added", [
    ["N6", "Special Delivery", "A parcel bursts open"],
    ["N6B", "What A Big Shadow", "A saucer and a huge shadow"],
    ["N6C", "New Character Unlocked", "The padlock comes off"],
    ["N6D", "New Neighbour", "A sofa goes in at the window"]]],
  ["backup", "Backup Saved", "by hand or the weekly one", [
    ["N7", "Photo Booth", "A strip of snapshots"],
    ["N7B", "A Beat Behind", "Into the glass pod"],
    ["N7C", "Blow The Dust Off", "Blow in the cartridge"],
    ["N7D", "Stores For The Winter", "Stored in the old oak"]]],
  ["security", "Security Check", "something needs fixing", [
    ["N8", "Raise The Drawbridge", "Walls up, gate down"],
    ["N8B", "One Loose Scale", "One scale is loose"],
    ["N8C", "Down The Middle", "A gap between the flippers"],
    ["N8D", "Under The Mat", "The key was under the mat"]]],
  ["routine", "A Routine Has Run", "all its steps done", [
    ["N9", "Domino Run", "A run of dominoes"],
    ["N9B", "Three Boards", "One chop for each step"],
    ["N9C", "Full Combo", "A note for each step"],
    ["N9D", "Echo Valley", "The goats pass it on"]]],
  ["internet", "Back Online", "the internet or the AI can be reached again", [
    ["N10", "Gone Fishing", "Fishing for the signal"],
    ["N10B", "Give It A Wallop", "A wallop for the moon dish"],
    ["N10C", "One More Coin", "Game over? One more coin"],
    ["N10D", "The Web Is Down", "The web is mended"]]],
  ["moves", "Opening, Closing And Side Bar", "how the box moves", [
    ["M0", "Shoulder Barge", "Opens the side bar"],
    ["M1", "Heavy Stomp", "Opens the side bar"],
    ["M2", "Wall Barge", "Shuts the side bar"],
    ["M3", "Lasso", "Shuts the side bar"],
    ["M4", "Magnet", "Shuts the side bar"],
    ["M5", "Box Opening", "Face to chat box"],
    ["M6", "Box Closing", "Chat box to face"],
    ["M7", "Typing Bar Up", "A click on the face"],
    ["M8", "Typing Bar Away", "When you finish typing"]]]];
(() => {
  const el = elKids;
  const HEADS = {clear: "In The Chat", house: "Announcements", moves: "The Box Itself"};
  const USUAL = {on: true, sounds: true, chance: 25, news: 100, pick: 0, repeat: true, skip: true, full: true, windows: true, speed: 100, likes: [], dislikes: [], off: []};
  const SWITCHES = [["animOn", "on"], ["animSounds", "sounds"], ["animRepeat", "repeat"], ["animSkip", "skip"], ["animFull", "full"], ["animWindows", "windows"]];
  const SLIDERS = [["animSpeed", "speed"], ["animChance", "chance"], ["animNews", "news"]];
  const anim = () => ({...USUAL, ...((((S || {}).desktop || {}).state || {}).anim || {})});
  const keep = (change) => { if (S && S.desktop) S.desktop.state = {...(S.desktop.state || {}), anim: {...anim(), ...change}}; };
  function set(change) {
    keep(change);
    deskPost(Object.fromEntries(Object.entries(change).map(([k, v]) => ["anim_" + k, v])));
    draw();
  }
  const seen = [];
  const button = (cls, label, text, act, id) => { const b = el("button", cls, text); b.type = "button"; b.dataset.anim = id; b.setAttribute("aria-label", label); b.onclick = act; return b; };
  function row([id, name, does]) {
    const play = button("play", "Play " + name, "", () => deskPost(id[0] === "M" ? {move_play: +id.slice(1)} : {anim_play: id}), "play-" + id); play.title = "Play it now";
    // liked and disliked rule each other out; a second press takes it back
    const mark = (key, other) => () => { const a = anim(), had = a[key].includes(id); set({[key]: had ? a[key].filter((x) => x !== id) : [...a[key], id], [other]: a[other].filter((x) => x !== id)}); };
    const like = button("btn small", "Like " + name, "Like", mark("likes", "dislikes"), "like-" + id), not = button("btn small", "Dislike " + name, "Dislike", mark("dislikes", "likes"), "dislike-" + id);
    const line = el("div", "line", play, el("div", "what", el("b", "", name), el("small", "", does)), el("span", "toolbar", like, not));
    seen.push((a) => {
      for (const [b, k] of [[like, "likes"], [not, "dislikes"]]) { const on = a[k].includes(id); b.setAttribute("aria-pressed", String(on)); b.classList.toggle("primary", on); }
      line.classList.toggle("not", a.dislikes.includes(id));
    });
    return line;
  }
  for (const [part, name, hint, films] of FILMS) {
    if (HEADS[part]) $("animParts").append(el("h3", "", HEADS[part]));
    const all = el("input"), pill = el("span", "pill"), n = films.length;
    all.type = "checkbox"; all.setAttribute("aria-label", name); all.dataset.anim = "part-" + part;
    all.onchange = () => { const off = anim().off.filter((x) => x !== part); set({off: all.checked ? off : [...off, part]}); };
    const d = el("details", "integ", el("summary", "", el("b", "", name), el("span", "sum-hint", hint), pill, el("label", "switch", all, el("span"))), el("div", "integ-body", ...films.map(row)));
    d.dataset.part = part; $("animParts").append(d);
    seen.push((a) => { const on = !a.off.includes(part), left = films.filter((f) => !a.dislikes.includes(f[0])).length; all.checked = on; pill.textContent = !on ? "Off" : left === n ? "All " + n + " On" : left + " Of " + n + " On"; });
  }
  const often = (n) => n === 0 ? "Never" : n === 100 ? "Every time" : n > 50 ? "About " + Math.min(9, Math.round(n / 10)) + " in 10" : "About 1 in " + Math.round(100 / n);
  let last = 0;
  function draw() {
    const a = anim();
    for (const [id, k] of SWITCHES) $(id).checked = !!a[k];
    if (Date.now() - last > 1500) for (const [id, k] of SLIDERS) $(id).value = a[k];
    const f = +$("animSpeed").value;
    $("animFast").textContent = f + "%" + (f === 100 ? ", as it comes" : "");
    $("animOften").textContent = often(+$("animChance").value); $("animNewsOften").textContent = often(+$("animNews").value);
    $("animPick").querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(+b.dataset.v === a.pick)));
    for (const x of seen) x(a);
  }
  window.renderAnim = draw;
  for (const [id, k] of SWITCHES) $(id).onchange = (e) => set({[k]: e.target.checked});
  const waits = {};
  for (const [id, k] of SLIDERS) $(id).oninput = (e) => { const v = +e.target.value; last = Date.now(); keep({[k]: v}); clearTimeout(waits[k]); waits[k] = setTimeout(() => set({[k]: v}), 250); draw(); };
  // (a slider that was only just let go of doesn't come back over it)
  const reset = (change) => { for (const [, k] of SLIDERS) if (k in change) clearTimeout(waits[k]); last = 0; set(change); };
  $("animPick").querySelectorAll("button").forEach((b) => b.onclick = () => set({pick: +b.dataset.v}));
  $("animSpeedReset").onclick = () => reset({speed: 100});
  $("animReset").onclick = () => reset({...USUAL});
  draw();
})();
