// DeskBudai app: dragging. What is held follows the mouse, the others slide out of its way, and a dashed place shows where it
// will land. Every list that can be put in order uses it: pages, buttons, ready-made buttons, Morning Briefing, Task Groups.
"use strict";
(() => {
  const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  const GO = "transform .2s cubic-bezier(.2, .7, .3, 1)";
  /** Where they are on the page itself, so scrolling doesn't matter. */
  const place = (e) => { const b = e.getBoundingClientRect(); return {left: b.left + scrollX, top: b.top + scrollY, width: b.width, height: b.height}; };
  /** Text Size zooms the whole page: what is measured on screen has to be shrunk again before it goes into a style. */
  const zoom = () => +getComputedStyle(document.body).zoom || 1;
  const mid = (r) => [r.left + r.width / 2, r.top + r.height / 2];

  /** Follows the mouse from a press: begin() at the first real move, move(x, y) on the page, then drop(true) or drop(false). */
  function track(ev, begin, move, drop) {
    if (ev.button || ev.isPrimary === false) return;
    const x0 = ev.clientX, y0 = ev.clientY; let on = false, x = x0, y = y0, turn = 0;
    const tell = () => move(x + scrollX, y + scrollY);
    // (held near the top or bottom of the window, the page goes with it)
    const scroll = () => { const by = y < 50 ? y - 50 : y > innerHeight - 50 ? y - innerHeight + 50 : 0; if (by) { const was = scrollY; scrollBy(0, by / 4); if (scrollY !== was) tell(); } turn = requestAnimationFrame(scroll); };
    const mv = (e) => {
      if (e.pointerId !== ev.pointerId) return;
      x = e.clientX; y = e.clientY;
      if (!on) { if (Math.hypot(x - x0, y - y0) < 6) return; on = true; getSelection().removeAllRanges(); document.body.classList.add("dragging"); begin(); turn = requestAnimationFrame(scroll); }
      tell();
    };
    const end = (ok) => {
      for (const [t, f] of all) removeEventListener(t, f, true);
      if (!on) return;
      cancelAnimationFrame(turn); document.body.classList.remove("dragging");
      // the click that comes with letting go isn't one
      const no = (e) => { e.stopPropagation(); e.preventDefault(); }; addEventListener("click", no, true); setTimeout(() => removeEventListener("click", no, true), 0);
      drop(ok);
    };
    const all = [["pointermove", mv], ["pointerup", (e) => { if (e.pointerId === ev.pointerId) end(true); }], ["pointercancel", () => end(false)], ["keydown", (e) => { if (e.key === "Escape" && on) { e.preventDefault(); e.stopPropagation(); end(false); } }]];
    for (const [t, f] of all) addEventListener(t, f, true);
  }
  /** The dashed place it would land in. */
  function hole() { const h = document.createElement("div"); h.className = "dr-hole"; h.setAttribute("aria-hidden", "true"); document.body.append(h); h.at = (r) => { const z = zoom(); Object.assign(h.style, {left: r.left / z + "px", top: r.top / z + "px", width: r.width / z + "px", height: r.height / z + "px"}); h.hidden = false; }; h.hidden = true; return h; }
  const slide = (e, from, to) => { e.style.transition = still() ? "none" : GO; e.style.transform = to.left === from.left && to.top === from.top ? "" : `translate(${(to.left - from.left) / zoom()}px, ${(to.top - from.top) / zoom()}px)`; };
  const clear = (l) => l.forEach((e) => { e.style.transform = e.style.transition = ""; e.classList.remove("dr-held"); });

  /** Hold `item`, one of `list`, from a pointerdown. done(from, to) if it lands somewhere else, over() whatever happens. */
  function hold(ev, item, list, done, over) {
    const sx = ev.clientX + scrollX, sy = ev.clientY + scrollY; let all, was, from, to, h, col;
    track(ev, () => {
      all = list(); from = to = all.indexOf(item); was = all.map(place); h = hole();
      col = was.every((r) => Math.abs(r.left - was[0].left) < 2); // (in one column they may be of different heights)
      item.classList.add("dr-held"); item.style.transition = "none"; h.at(was[from]);
    }, (x, y) => {
      const at = mid(was[from]), dx = x - sx, dy = y - sy; item.style.transform = `translate(${dx / zoom()}px, ${dy / zoom()}px)`;
      const [cx, cy] = [at[0] + dx, at[1] + dy];
      if (col) to = was.filter((r, n) => n !== from && mid(r)[1] < cy).length;
      else { let best = Infinity; was.forEach((r, n) => { const m = mid(r), d = Math.hypot(m[0] - cx, m[1] - cy); if (d < best) { best = d; to = n; } }); }
      const order = all.map((_, n) => n).filter((n) => n !== from); order.splice(to, 0, from);
      let top = was[0].top; const gap = was.length > 1 ? was[1].top - was[0].top - was[0].height : 0;
      order.forEach((n, p) => { const r = col ? {...was[n], top} : {...was[n], left: was[p].left, top: was[p].top}; top += was[n].height + gap; if (n === from) h.at(r); else slide(all[n], was[n], r); });
    }, (ok) => { h.remove(); clear(all); const there = item.isConnected && ok && to !== from; if (over) over(); if (there) done(from, to); });
  }

  /** Hold something that isn't in the list yet: a copy of `item` follows, and the first `n` of the places in `list` make room.
      With no place free, the one under it is what it takes the place of. done(at, room) */
  function bring(ev, item, list, n, done) {
    let ghost, h, all, was, at = null, room, w;
    track(ev, () => {
      ghost = item.cloneNode(true); const a = item.querySelectorAll("canvas"); ghost.querySelectorAll("canvas").forEach((c, i) => c.getContext("2d").drawImage(a[i], 0, 0));
      ghost.removeAttribute("id"); ghost.classList.add("dr-ghost"); w = item.getBoundingClientRect(); ghost.style.width = w.width / zoom() + "px"; ghost.style.height = w.height / zoom() + "px"; document.body.append(ghost);
      all = list(); was = all.map(place); room = n() < all.length; h = hole();
    }, (x, y) => {
      ghost.style.left = (x - scrollX - w.width / 2) / zoom() + "px"; ghost.style.top = (y - scrollY - w.height / 2) / zoom() + "px";
      const i = was.findIndex((r) => x > r.left - 8 && x < r.left + r.width + 8 && y > r.top - 8 && y < r.top + r.height + 8);
      at = i < 0 ? null : room ? Math.min(i, n()) : i;
      if (at === null) h.hidden = true; else h.at(was[at]);
      all.forEach((e, k) => { const go = room && at !== null && k >= at; e.style.opacity = go && k === all.length - 1 ? 0 : ""; slide(e, was[k], go && k < all.length - 1 ? was[k + 1] : was[k]); });
    }, (ok) => { ghost.remove(); h.remove(); clear(all); all.forEach((e) => { e.style.opacity = ""; }); if (ok && at !== null && all[0].isConnected) done(at, room); });
  }

  /** Run `change`, and have `list` slide to wherever that put them. */
  function glide(list, change) {
    const was = list.map((e) => e.getBoundingClientRect()); change(); if (still()) return;
    list.forEach((e, i) => {
      for (const a of e.getAnimations()) if (a.id === "glide") a.cancel();
      const b = e.getBoundingClientRect(), dx = was[i].left - b.left, dy = was[i].top - b.top;
      if (dx || dy) e.animate([{transform: `translate(${dx / zoom()}px, ${dy / zoom()}px)`}, {transform: "none"}], {id: "glide", duration: 200, easing: "cubic-bezier(.2, .7, .3, 1)"});
    });
  }
  window.drag = {hold, bring, glide, track};
})();
