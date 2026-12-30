// DeskBudai app: Linked Screens, under Bots. Which screens sit side by side (dragged into place, or moved with the arrow
// keys), how a page moves between them and what comes with it. The moving is the bridge's (src/links.rs). Runs after
// companions.js, before subtabs.js.
(() => {
  const el = elKids;
  const L = () => S.links, box = $("btLinks");
  const sw = (label, k) => { const i = el("input"), s = el("label", "switch", i, el("span")); i.type = "checkbox"; i.checked = L()[k]; i.dataset.k = k; i.setAttribute("aria-label", label); i.onchange = () => set({[k]: i.checked}); return s; };
  function set(ch) { Object.assign(S.links, ch); queueSave({links: ch}, 0); draw(true); }

  /** Every screen there is: the bots that have one, and this PC. */
  function screens() {
    const l = S.bots.list.filter((b) => !b.blocked && b.parts.screen.has).map((b) => ({id: b.id, room: b.room, name: b.name, on: b.connected, bot: b}));
    if (S.desktop && (S.desktop.supported !== false || S.desktop.connected)) {
      // each Companion on the desktop is a screen of its own
      const all = ((S.desktop.companions || {}).list || []).filter((c) => c.on || (S.desktop.companions.list.length === 1)), many = S.desktop.companions && S.desktop.companions.list.length > 1;
      for (const c of all) l.push({id: c.id, pc: true, room: many ? c.name : "This PC", name: many ? "Companion" : "Windows Companion", on: c.connected, eye: c.eye, theme: (c.state || {}).theme});
    }
    return l;
  }
  // a bot's own settings, once it has said what they are
  const its = (b) => { const v = b.live && b.live.settings; return v && v.t === "settings" ? v : dev; };
  const near = (s) => s.pc ? (s.room === "This PC" ? "the PC" : s.room) : s.room;
  function look(s) {
    if (s.pc) {
      // its face: the black square, with eyes in its own colour
      const cv = el("canvas"), g = cv.getContext("2d"), own = ["#F6F6F8", "#FFBA38", "#F6F6F8"][s.theme ?? 2] || "#F6F6F8";
      cv.width = cv.height = 480; cv.setAttribute("aria-hidden", "true");
      g.fillStyle = "#000"; g.fillRect(0, 0, 480, 480); g.fillStyle = s.eye >= 0 ? "#" + s.eye.toString(16).padStart(6, "0") : own;
      for (const x of [118, 278]) { g.beginPath(); g.roundRect(x, 150, 84, 180, 42); g.fill(); }
      return cv;
    }
    const cv = el("canvas"), src = pagesOf(s.id), page = (s.bot.idle || {}).page, set = its(s.bot);
    cv.width = cv.height = 480; cv.setAttribute("aria-hidden", "true");
    drawPageOf(cv.getContext("2d"), src.layout.order.includes(page) ? page : "face", src, set, s.id);
    return cv;
  }
  function screen(s, place) {
    const e = el("div", "lk-d" + (s.on ? "" : " away"), look(s), el("div", "lk-n", el("b", "", s.room), el("small", "", s.on ? s.name : "Not connected")));
    e.tabIndex = 0; e.dataset.k = "s" + s.id; e.dataset.id = s.id; e.setAttribute("role", "button"); e.setAttribute("aria-roledescription", "screen you can move");
    e.setAttribute("aria-label", s.room + ", " + place + ". Move it with the arrow keys.");
    e.onpointerdown = (ev) => { if (ev.button === 0) hold(ev, e, s); };
    e.onkeydown = (ev) => {
      const row = rowNow(), at = row.indexOf(s.id), kept = L().apart.includes(s.id);
      // up and down go between: beside the others, another room (bots only), and keeps to itself
      const way = {ArrowLeft: at > 0 && at - 1, ArrowRight: at >= 0 && at < row.length - 1 && at + 1}[ev.key];
      let where = null;
      if (typeof way === "number") where = way;
      else if (ev.key === "ArrowDown") where = at >= 0 ? (s.pc ? "apart" : "else") : kept ? null : "apart";
      else if (ev.key === "ArrowUp" && at < 0) where = kept && !s.pc ? "else" : row.length;
      if (where == null) return;
      ev.preventDefault(); putAt(s.id, where);
    };
    return e;
  }
  /** Put a screen at a place in the row, in another room ("else") or where it keeps to itself ("apart"). */
  function putAt(id, where) {
    const row = rowNow().filter((x) => x !== id), apart = L().apart.filter((x) => x !== id);
    if (typeof where === "number") row.splice(where, 0, id); else if (where === "apart") apart.push(id);
    if (row.join() === L().row.join() && apart.join() === L().apart.join()) draw(true); else set({row, apart});
  }
  const rowNow = () => { const all = screens(); return L().row.filter((id) => all.some((s) => s.id === id)); };

  // ---- dragging: the screen itself is lifted and follows the mouse, a dashed place its size shows where it would go,
  // the others slide out of its way, and it settles into place when let go (tracking and scrolling are drag.js's)
  const GO = "cubic-bezier(.2, .7, .3, 1)", still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  const zoom = () => +getComputedStyle(document.body).zoom || 1;
  let drag = null;
  function hold(ev, e, s) {
    let gap, at, home, hand, others, spots, big, small;
    const cx = ev.clientX, cy = ev.clientY, q = (c) => box.querySelector(c), desk = () => q(".lk-desk");
    const tiles = () => [...box.querySelectorAll(".lk-d")].filter((x) => x !== e);
    /** Open the dashed place somewhere (put does it), with the others sliding to where that leaves them. */
    function open(put, where) {
      at = where;
      window.drag.glide(others, () => {
        put();
        const size = gap.closest(".lk-else") ? small : big;
        gap.style.width = size[0] / zoom() + "px"; gap.style.height = size[1] / zoom() + "px";
        // (where the row's screens now are, before any of them starts to slide)
        for (const x of others) for (const a of x.getAnimations()) a.cancel();
        spots = [...desk().querySelectorAll(".lk-d")].filter((x) => x !== e).map((x) => { const r = x.getBoundingClientRect(); return {id: x.dataset.id, x: r.left + r.width / 2 + scrollX, top: r.top + scrollY, bottom: r.bottom + scrollY}; });
      });
    }
    window.drag.track(ev, () => {
      drag = e; others = tiles();
      const r = e.getBoundingClientRect(), z = zoom(), size = [r.width, r.height];
      const like = (c, or) => { const o = others.find((x) => x.closest(c)); if (!o) return or; const b = o.getBoundingClientRect(); return [b.width, b.height]; };
      const low = !!e.closest(".lk-else");
      big = low ? like(".lk-desk, .lk-apart", [162 * z, 200 * z]) : size;
      small = low ? size : like(".lk-else", [200 * z, 64 * z]);
      const row = rowNow(), from = row.includes(s.id) ? row.indexOf(s.id) : low ? "else" : "apart";
      gap = el("div", "lk-drop"); home = el("i", "lk-home");
      // (in a holder of its own on the page: it keeps its look, and no card round it can move it or cut it off)
      hand = el("div", "lk-hand " + e.closest(".lk-row").className); e.before(home, gap); hand.append(e); document.body.append(hand);
      Object.assign(e.style, {left: r.left / z + "px", top: r.top / z + "px", width: r.width / z + "px", height: r.height / z + "px"});
      e.classList.add("lk-held"); void e.offsetWidth; e.classList.add("up");
      // it starts where it was: nothing else moves until it does
      open(() => {}, from);
      say();
    }, (x, y) => {
      const vx = x - scrollX, vy = y - scrollY, z = zoom();
      e.style.translate = `${(vx - cx) / z}px ${(vy - cy) / z}px`;
      const inside = (n) => { const r = n.closest(".card").getBoundingClientRect(); return vx > r.left && vx < r.right && vy > r.top && vy < r.bottom; };
      // the middle of what is held says where in the row it goes
      const h = e.getBoundingClientRect(), mx = h.left + h.width / 2 + scrollX, my = h.top + h.height / 2 + scrollY;
      let where = null;
      if (inside(desk())) where = spots.filter((p) => p.bottom < my || (p.top < my && p.x < mx)).length;
      else if (!s.pc && inside(q(".lk-else"))) where = "else";
      else if (inside(q(".lk-apart"))) where = "apart";
      if (where !== at) {
        const next = typeof where === "number" && tiles().filter((t) => t.closest(".lk-desk"))[where];
        if (where === null) open(() => home.after(gap), null);
        else open(() => next ? next.before(gap) : q(typeof where === "number" ? ".lk-desk" : ".lk-" + where).append(gap), where);
        say();
      }
    }, (ok) => {
      const was = e.getBoundingClientRect(), w = e.offsetWidth, h = e.offsetHeight;
      drag = null; hand.remove();
      if (!ok || at === null) draw(true); else putAt(s.id, at);
      settle(s.id, was, w, h);
    });
    function say() {
      const row = at !== null && typeof at === "number";
      const by = row ? spots[at - 1] || spots[at] : null;
      gap.textContent = at === null ? "" : at === "else" ? "Drop to Put It in Another Room" : at === "apart" ? "Drop to Keep It to Itself" : by ? "Drop to Put It Beside " + near(screens().find((x) => x.id === by.id)) : "Drop to Put It on Your Desk";
      gap.classList.toggle("hot", at !== null);
    }
  }
  /** Let go: the screen, drawn in its new place, travels there from where it was being held. */
  function settle(id, was, w, h) {
    const e = [...box.querySelectorAll(".lk-d")].find((x) => x.dataset.id === id); if (!e || still()) return;
    const b = e.getBoundingClientRect(), z = zoom(), dx = (was.left + was.width / 2 - b.left - b.width / 2) / z, dy = (was.top + was.height / 2 - b.top - b.height / 2) / z;
    e.classList.add("lk-settling");
    e.animate([{transform: `translate(${dx}px, ${dy}px) rotate(1.5deg) scale(${1.05 * w / e.offsetWidth}, ${1.05 * h / e.offsetHeight})`, filter: "drop-shadow(0 14px 18px #0007)"}, {transform: "none", filter: "drop-shadow(0 0 0 #0000)"}], {duration: 240, easing: GO}).onfinish = () => e.classList.remove("lk-settling");
  }

  // ---- the page
  const head = (n, t, s) => el("div", "lk-h", el("b", "", el("i", "", String(n)), t), el("small", "", s));
  const row = (t, k, you, then) => { const w = el("div", "what", el("b", "", t)); if (then) w.append(el("small", "", el("em", "", "You: "), you), el("small", "", el("em", "", "Then: "), then)); else w.append(el("small", "", you)); return el("div", "line", w, sw(t, k)); };
  function draw(force) {
    if (!S || !S.links || !S.bots || drag) return;
    const all = screens(), on = rowNow(), sig = JSON.stringify([L(), all.map((s) => [s.id, s.room, s.name, s.on, s.eye, s.theme, s.bot && [s.bot.idle, (its(s.bot) || {}).theme, (its(s.bot) || {}).eye]]), S.pages, S.layout, S.bot_pages]);
    if (!force && box.dataset.for === sig) return;
    const k = box.contains(document.activeElement) && document.activeElement.dataset.k; box.dataset.for = sig; box.textContent = "";
    const top = el("div", "card", el("div", "line", el("div", "what", el("b", "", "Link Your Screens"), el("small", "", "Off: every bot and the Companion keeps to itself.")), sw("Link your screens", "on")));
    const desk = el("div", "lk-row lk-desk"), kept = L().apart, many = all.filter((s) => s.pc).length > 1;
    let group = null;
    on.forEach((id, i) => {
      const s = all.find((x) => x.id === id), e = screen(s, "side by side, " + (i + 1) + " of " + on.length);
      // the Companions that sit together are marked as this PC's
      if (s.pc && many) { if (!group) desk.append(group = el("div", "lk-this", el("span", "", "This PC"))); group.append(e); } else { group = null; desk.append(e); }
    });
    const other = el("div", "lk-row lk-else", ...all.filter((s) => !s.pc && !on.includes(s.id) && !kept.includes(s.id)).map((s) => screen(s, "in another room")));
    const own = el("div", "lk-row lk-apart", ...all.filter((s) => kept.includes(s.id)).map((s) => screen(s, "keeps to itself")));
    if (!on.length) desk.append(el("div", "lk-gap", "Drag a screen up here"));
    if (!own.children.length) own.append(el("div", "lk-gap", "Drag one here to leave it out"));
    const rest = el("div", "lk-rest" + (L().on ? "" : " off")); rest.inert = !L().on;
    rest.append(el("div", "card", head(1, "Which Screens Sit Side by Side?", (many ? "Each Windows Companion is a screen of its own. " : "") + "Drag them into the same left-to-right order as on your desk. You can swipe a page between neighbours. Drag a bot down to 2 if you move it away."), desk,
        many ? row("Follow Where Companions Are on the Desktop", "follow", "Drag a Companion’s window to the other side and the order here changes with it.") : ""),
      el("div", "card", head(2, "Screens in Other Rooms", "Not next to anything, so you cannot swipe to them. You can still send pages to them or ask by voice. Drag one up to 1 if it moves to your desk."), other),
      el("div", "card", head(3, "Keeps to Itself", "Nothing is swiped or sent to or from these. Drag one up to link it."), own),
      el("div", "card", head(4, "How Can You Move a Page?", "Switch on the ways you want."),
        row("Swipe It Across", "swipe", "swipe a page off the side of a bot.", "it jumps to the screen beside it. Side by side only."),
        row("Choose Where to Send", "send", "hold a bot’s screen, or press Send To in the Companion.", "a list of your screens opens. Tap one and the page goes there."),
        row("Ask by Voice", "voice", "say “Move this to the kitchen” or “Bring it here”.", "the page goes there, or comes to you.")),
      el("div", "card", head(5, "What Comes With the Page?", "So you can carry on where you left off."),
        row("Music Controls", "music", "Play, pause and skip work on the new screen."), row("Running Timers", "timers", "The countdown shows on the new screen too."),
        row("Your Chat", "chat", "Carry on the same conversation there."), row("Open Note or List", "note", "The one you were reading opens there.")));
    box.append(top, rest, el("p", "hint", "Alerts are set separately, under Bots, Alerts."));
    const f = k && [...box.querySelectorAll("[data-k]")].find((x) => x.dataset.k === k); if (f) f.focus({preventScroll: true});
  }
  const before = window.companionsDraw;
  window.companionsDraw = (force) => { if (before) before(force); draw(); };
})();
