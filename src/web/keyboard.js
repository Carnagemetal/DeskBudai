// DeskBudai app: Keyboard Mode, a sub-tab of Pages and Buttons (first part), and what the page editor shows for it (second). The switch only allows it: changing over is done on the
// bot. Which buttons work is worked out by the bridge (src/keyboard.rs).
(() => {
  const el = elKids;
  const b = (text) => el("b", "", text);

  const box = el("div"); box.id = "kbBox";
  const on = el("input"); on.type = "checkbox"; on.id = "kbOn"; on.setAttribute("aria-label", "Keyboard Mode");
  const line = el("div", "line", el("div", "what", b("Keyboard Mode"), el("small", "", "Take the bot away from home. Plugged into any computer it acts as a USB keyboard and media controller, with no Wi-Fi or DeskBudai app.")), el("label", "switch", on, el("span")));
  const steps = el("ol", "kb-steps",
    el("li", "", "Turn this on while at home. The bot then keeps your buttons."),
    el("li", "", "On the bot, open ", b("Settings"), " and tap ", b("Switch to Keyboard Mode"), "."),
    el("li", "", "Plug it into the computer with a USB cable."),
    el("li", "", "To come back, tap ", b("Back to Full Mode"), " on the bot."));
  const msg = el("p", "note"); msg.hidden = true; msg.setAttribute("role", "status");
  const list = el("div", "kb-pages");
  box.append(el("h1", "", "Keyboard Mode"), el("div", "card", line, steps, msg),
    el("div", "card", el("h2", "", "What Works Away From Home"), el("p", "hint", "Your own pages, as the bot will show them. Greyed buttons need your PC."), list,
      el("p", "hint kb-full", b("Full Mode"), " is everything as normal: Wi-Fi, voice, AI and every button. Updates over USB are paused in Keyboard Mode.")));
  $("s-pb").prepend(box);

  async function save(want) {
    msg.hidden = true;
    try { await api("/api/config", {keyboard: {on: want}}); setSaved("ok", "Saved"); await load(true); }
    catch (e) { msg.textContent = String(e.message || e); msg.hidden = false; draw(); }
  }
  on.onchange = () => {
    const want = on.checked;
    if (!want || S.view.warned.includes("keyboard")) return save(want);
    on.checked = false;
    viewWarn("keyboard", () => save(true));
  };

  function draw() {
    if (!S || !S.keyboard) return;
    on.checked = S.keyboard.on;
    const works = new Set(S.keyboard.works), shown = S.layout.order.filter((id) => id[0] === "p" && S.pages[+id.slice(1)]).map((id) => S.pages[+id.slice(1)]).filter((p) => p.buttons.length && p.show_in !== "full");
    list.textContent = "";
    if (!shown.length) list.append(el("p", "hint", "No pages with buttons yet. Add some under The Bot."));
    // (not <section>: showSection hides every one that isn't a tab)
    for (const p of shown) {
      const btns = p.buttons.slice(0, 6), n = btns.filter((x) => works.has(x.id)).length, bot = el("div", "kb-bot");
      for (const x of btns) {
        const ok = works.has(x.id), d = el("div", ok ? "" : "no", x.label), folder = x.action.type === "folder";
        if (!ok) d.append(el("small", "", "Needs your PC")); else if (folder) d.append(el("small", "", "Folder"));
        bot.append(d);
      }
      list.append(el("div", "kb-page", el("h3", "", p.title, el("small", "", (n === btns.length ? "All " + n : n + " of " + btns.length) + " Work")), bot));
    }
  }
  const all = renderAll;
  window.renderAll = () => { all(); draw(); };
  draw();
})();

// ---- The page editor: buttons for Full Mode or Keyboard Mode, and which of them a page shows in ----
(() => {
  const el = elKids, b = (text) => el("b", "", text);
  const MARK = '<svg class="km-mark" viewBox="0 0 19 13" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><rect x=".8" y=".8" width="17.4" height="11.4" rx="2.4"/><path d="M4 4.4h1M7 4.4h1M10 4.4h1M13.5 4.4h1.2M5.5 8.6h8"/></svg>';
  let keys = false, all = false; // looking at Keyboard Mode; the picker shows everything all the same

  // Why each action does nothing in Keyboard Mode, "" for one that works. The bridge says (src/keyboard.rs), for all of them
  // in one go; until it has, there's nothing here for that action and it's drawn as usual.
  const known = new Map(), about = (action) => known.get(JSON.stringify(action));
  let asking = false, due = 0;
  function ask() {
    if (asking || due) return;
    due = setTimeout(async () => {
      due = 0;
      const want = new Map(), add = (a) => { const k = JSON.stringify(a); if (k && !known.has(k)) want.set(k, a); }, walk = (l) => { for (const x of l) if (x.action) { add(x.action); walk(x.action.buttons || []); } };
      for (const [, items] of LIB) for (const it of items) add(it[2]);
      for (const p of pages) walk(p.buttons);
      if (!want.size) return;
      asking = true;
      try {
        const said = await api("/api/keyboard/works", {actions: [...want.values()]});
        [...want.keys()].forEach((k, i) => known.set(k, said[i]));
        asking = false; renderSlots();
      } catch { asking = false; } // (asked again the next time the page is drawn)
    }, 60);
  }

  const seg = (name, of, pick) => {
    const s = el("div", "seg km-seg"); s.setAttribute("role", "group"); s.setAttribute("aria-label", name);
    for (const [v, t] of of) { const x = el("button", "", t); x.type = "button"; x.dataset.v = v; x.onclick = () => pick(v); s.append(x); }
    s.set = (v) => { for (const x of s.children) x.setAttribute("aria-pressed", String(x.dataset.v === v)); };
    return s;
  };
  // the card above the pages
  const say = el("small"), which = seg("Show Buttons For", [["full", "Full Mode"], ["keyboard", "Keyboard Mode"]], (v) => { keys = v === "keyboard"; all = false; renderSlots(); });
  const card = el("div", "card km-card", el("div", "what", b("Show Buttons For"), say), which); card.id = "kmCard";
  $("pbRooms").before(card);
  // which mode the page shows in
  const showIn = seg("Show Page In", [["both", "Both"], ["full", "Full Mode Only"], ["keyboard", "Keyboard Mode Only"]], (v) => {
    const p = pages[btnPage]; if (!p) return;
    if (v === "both") delete p.show_in; else p.show_in = v;
    queueSave({pages}); renderPages(); renderSlots();
  });
  const inRow = el("div", "km-in", el("span", "", "Show Page In"), showIn); inRow.id = "kmIn"; $("pbSlots").before(inRow);
  const count = el("p", "km-count"); count.id = "kmCount"; count.setAttribute("role", "status"); $("pbSlots").append(count);
  // the bot's screen beside it
  const bot = el("canvas"); bot.width = bot.height = 552; bot.setAttribute("role", "img");
  const under = el("p", "km-count"), side = el("div", "card", el("h2", "", "On the Bot"), el("p", "hint", "How this page looks in Keyboard Mode."), bot, under); side.id = "kmBot"; $("pbSide").before(side);
  // the picker's note
  const picks = el("span"), more = el("button", "btn small"); more.type = "button"; more.onclick = () => { all = !all; renderLibrary(); draw(); };
  const note = el("div", "km-pick", picks, more); note.id = "kmPick"; $("libFind").parentElement.after(note);

  const here = () => pbFor !== "desk"; // (the Companion is never in Keyboard Mode)
  window.kbPicks = {
    only: () => keys && !all && here(),
    works: (it) => !about(it[2]), // (one that isn't known about yet stays)
    mark: (t, it) => { const why = keys && here() && about(it[2]); if (why) { t.classList.add("km-no"); t.title += " " + why + "."; } },
  };

  /** Keyboard Mode's own swipe order, as the bot has it: the face, the pages of buttons that show in it, Settings. */
  const order = () => ["face", ...layout.order.filter((id) => id[0] === "p" && pages[+id.slice(1)] && pages[+id.slice(1)].show_in !== "full"), "settings"];
  function screen(p, id) {
    const g = bot.getContext("2d"), box = (x, y, w, h, r, f) => { g.fillStyle = f; g.beginPath(); g.roundRect(x, y, w, h, r); g.fill(); };
    const text = (t, x, y, size, f, weight, most) => {
      g.fillStyle = f; g.font = weight + " " + size + "px Inter, sans-serif"; g.textAlign = "center"; g.textBaseline = "middle";
      if (g.measureText(t).width > most) { while (t && g.measureText(t + "…").width > most) t = t.slice(0, -1); t = t.trimEnd() + "…"; }
      g.fillText(t, x, y);
    };
    g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, bot.width, bot.height); g.scale(bot.width / 480, bot.height / 480);
    box(0, 0, 480, 480, 86, "#000"); text("Keyboard Mode", 240, 44, 20, "#5aa0ff", 500, 300); text(p.title, 240, 88, 32, "#fff", 700, 380);
    p.buttons.slice(0, 6).forEach((x, i) => {
      const on = !about(x.action), l = 80 + (i % 2) * 164, y = 130 + (i / 2 | 0) * 90;
      box(l, y, 156, 78, 20, on ? "#2b2e38" : "#120f13");
      if (x.icon) g.drawImage(iconCanvas(x.icon, 26, on ? "#ffffff" : "#4c4e5c"), l + 63, y + 12, 30, 30);
      text(x.label, l + 78, y + 58, 18, on ? "#fff" : "#5d5f6e", 500, 142);
    });
    const o = order(), at = o.indexOf(id), gap = Math.min(22, 330 / o.length);
    o.forEach((_, i) => { g.fillStyle = i === at ? "#fff" : "#3d3f4c"; g.beginPath(); g.arc(240 + (i - (o.length - 1) / 2) * gap, 450, 5, 0, 7); g.fill(); });
  }

  function draw() {
    if (!S || !pages || !layout || betaTab !== "pb") return;
    ask();
    const p = pages[btnPage], on = selRow[0] === "p" && !!p, bots = here(), away = keys && bots, not = p && p.show_in, off = !(S.keyboard && S.keyboard.on);
    card.hidden = !bots || $("pbThumbs").hidden; which.set(keys ? "keyboard" : "full");
    say.textContent = (keys ? "Plugged in as a USB keyboard, with no DeskBudai app. Greyed buttons won’t do anything." : "Everything works. A small keyboard marks the buttons that work in Keyboard Mode too.") + " This only changes what you see here: change the bot over in its own Settings.";
    // the pages' tags
    for (const t of $("pbThumbs").querySelectorAll(".thumb[data-id]")) {
      const its = t.dataset.id[0] === "p" && pages[+t.dataset.id.slice(1)], m = its && its.show_in; t.querySelector(".km-tag")?.remove();
      if (its && (bots || m)) t.append(el("span", "km-tag" + (m ? " only" : ""), m === "keyboard" ? "Keyboard Only" : m === "full" ? "Full Only" : "Both"));
    }
    // this page's buttons
    const list = on ? cur().list : [];
    [...$("slots").children].forEach((s, i) => {
      const x = list[i]; s.querySelectorAll(".km-mark, .km-why").forEach((e) => e.remove()); s.classList.remove("km-no");
      const why = x && bots ? about(x.action) : undefined; if (why === undefined) return;
      const name = "Button " + (i + 1) + ": " + x.label;
      if (!keys && !why) { s.insertAdjacentHTML("beforeend", MARK); s.setAttribute("aria-label", name + ", works in Keyboard Mode too"); }
      if (keys && why) { s.classList.add("km-no"); s.append(el("small", "km-why", why)); s.setAttribute("aria-label", name + ", greyed: " + why); }
    });
    inRow.hidden = !on || !bots && !not; showIn.set(not || "both");
    const n = list.filter((x) => about(x.action) === "").length, rest = n < list.length;
    count.textContent = "";
    if (on && !bots && not === "keyboard") count.append("This page doesn’t show on the Windows Companion.");
    else if (on && not === "full" && away) count.append("This page doesn’t show in Keyboard Mode.");
    else if (on && away && list.length) count.append(b((rest ? n + " of " + list.length : "All " + n) + " Work"), " in Keyboard Mode." + (not ? " You won’t see this page in Full Mode." : rest ? " The rest stay for Full Mode." : ""));
    else if (on && bots && not === "keyboard") count.append("This page shows only in Keyboard Mode.");
    if (on && bots && off && (keys || not === "keyboard")) count.append(" Keyboard Mode is off: turn it on under Pages and Buttons, Keyboard Mode.");
    count.hidden = !count.textContent;
    // a page that's only for Keyboard Mode can't be shown on a bot that's connected
    if (on && not === "keyboard") $("pbOnBot").disabled = true;
    // the bot's screen
    side.hidden = !on || !away || card.hidden; $("pbCols").classList.toggle("km3", !side.hidden);
    if (!side.hidden) {
      const id = "p" + btnPage, there = not !== "full" && layout.order.includes(id), names = order().slice(1, -1).map(pageName); bot.hidden = !there;
      if (there) { screen(p, id); bot.setAttribute("aria-label", p.title + " on the bot in Keyboard Mode: " + p.buttons.map((x) => x.label + (about(x.action) ? " (greyed)" : "")).join(", ")); }
      under.textContent = !there ? (not === "full" ? "It isn’t there: this page is for Full Mode only." : "It isn’t there: this page is hidden.")
        : p.buttons.some((x) => about(x.action)) ? "Tapping a greyed one says “Needs Your PC”." : names.length > 1 ? "Swipe between " + names.slice(0, -1).join(", ") + " and " + names.at(-1) + "." : "";
    }
    // how much of the picker works
    const lib = LIB.flatMap((c) => c[1]); note.hidden = !away || !lib.some((it) => about(it[2]) !== undefined);
    picks.textContent = ""; picks.append(b(lib.filter((it) => about(it[2]) === "").length + " of " + lib.length), " ready-made buttons work in Keyboard Mode." + (all ? " The rest are greyed." : " Only those are listed."));
    more.textContent = all ? "Show Only Those" : "Show All";
  }
  // once for however many parts of the page have just been drawn again, and before any of it is seen
  let soon = false;
  const later = () => { if (!soon) { soon = true; queueMicrotask(() => { soon = false; draw(); }); } };
  const after = (fn) => function (...a) { const r = fn.apply(this, a); later(); return r; };
  renderPages = after(renderPages); renderSlots = after(renderSlots); renderAll = after(renderAll); showSection = after(showSection); drawPreview = after(drawPreview);
  later();
})();
