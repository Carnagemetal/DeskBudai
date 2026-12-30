// DeskBudai app: Search Settings, at the top of the side menu. It looks through what is on the pages themselves, so a new
// setting is found without being listed here. Nothing typed leaves the page. Runs last.
(() => {
  const el = elKids;
  // other words people use for what a setting is called
  const ALSO = {mute: "volume sound quiet", loud: "volume", silent: "quiet", night: "quiet dark", dnd: "quiet meeting", "do not disturb": "quiet meeting", password: "backup pin wi-fi", save: "backup", export: "backup", import: "restore", brightness: "screen dim", colour: "eye look theme", color: "eye look theme",
    font: "text size", language: "voice", mic: "microphone", speaker: "sound", wifi: "wi-fi connection", keyboard: "keyboard mode", key: "api keyboard", morning: "briefing", summary: "briefing", birthday: "special days", todo: "lists notes", "little sounds": "notification", "daily briefing": "briefing", upgrade: "update", theme: "light dark", sleep: "screen idle", hotkey: "buttons", shortcut: "buttons shortcut"};
  const nav = document.querySelector("nav"), box = el("input", "ss-box"), wrap = el("div", "ss", box), pop = el("div", "ss-pop"), {SUBS, MENU} = window.subMap;
  box.type = "search"; box.placeholder = "Search Settings"; box.autocomplete = "off"; box.spellcheck = false; box.id = "settingsSearch";
  for (const [k, v] of [["role", "combobox"], ["aria-label", "Search settings"], ["aria-expanded", "false"], ["aria-controls", "ssPop"], ["aria-autocomplete", "list"]]) box.setAttribute(k, v);
  pop.id = "ssPop"; pop.hidden = true; pop.setAttribute("role", "listbox"); pop.setAttribute("aria-label", "Settings found");
  nav.prepend(wrap); document.body.append(pop);

  const clean = (t) => t.replace(/\s+/g, " ").trim(), low = (t) => clean(t).toLowerCase().replace(/[’']/g, "");
  /** What Basic hides isn't found: the same rules as on the page itself. */
  const HIDES = [...document.styleSheets].flatMap((s) => { try { return [...s.cssRules]; } catch (e) { return []; } }).filter((r) => r.selectorText && r.selectorText.includes("body.no-") && r.style.display === "none").map((r) => r.selectorText).join(", ");
  const seen = (e) => !(HIDES && e.closest(HIDES)) && !(e.parentElement && e.parentElement.closest("[hidden]:not(section)"));
  const tabs = () => [...nav.querySelectorAll("button[data-s]")].filter((b) => seen(b) && !b.hidden);

  /** Everything there is to find: its title and small print, where it is, and how to get there ([page, view], and the place on it). */
  function index() {
    const out = [], had = new Set();
    const add = (title, hint, where, go) => { title = clean(title); const k = where.join() + "|" + title.toLowerCase(); if (!title || title.length > 70 || had.has(k)) return; had.add(k); out.push({title: titleCase(title), hint, where, go, t: low(title), all: low([title, hint, ...where].join(" "))}); };
    for (const b of tabs()) {
      const id = b.dataset.s, name = clean([...b.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(" ")), menu = MENU[id];
      add(name, "", [], menu ? {id: menu[0][1], n: menu[0][2]} : {id});
      if (!menu) { for (const e of $("s-" + id).querySelectorAll(FIND)) one(e, [name], {id, e}); continue; }
      for (const [entry, page, first, views] of menu) {
        const its = document.querySelector('#subs-' + id + ' [data-e="' + page + ":" + first + '"]');
        if (its && !seen(its)) continue;
        add(entry, "", [name], {id: page, n: first});
        for (const n of views || [first]) {
          const [view, pick] = (SUBS[page] || [])[n] || [], cards = ((pick || {}).cards || []).map((c) => $(c)).filter((c) => c && seen(c));
          if (n < 0 || pick.cards && !cards.length) continue;
          const where = menu.length === 1 ? [name] : [name, entry];
          if (views && view !== entry) { add(view, "", where, {id: page, n}); where.push(view); }
          for (const c of cards) for (const e of c.querySelectorAll(FIND)) one(e, where, {id: page, n, e});
          if (!pick.cards && n === first) for (const e of $("s-" + page).querySelectorAll(FIND)) one(e, where, {id: page, n, e});
        }
      }
    }
    function one(e, where, go) {
      if (!seen(e)) return;
      const w = e.closest(".what, .sl, .ev-tk, .ev-w, summary, .card, .phead"), s = w && w.querySelector("small, .sum-hint");
      add(e.childNodes.length > 1 ? [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(" ") || e.textContent : e.textContent, s ? s.textContent.slice(0, 200) : "", where, go);
    }
    return out;
  }
  const FIND = ".line .what > b, .crow .what > b, summary > b, h2, h3, .sl > b, .slh > b, .ev-tk b, .ev-w > b, label.field > .l";

  function find(q) {
    const words = low(q).split(" ").filter(Boolean), other = ALSO[low(q)] || "";
    if (!words.length) return [];
    const score = (x) => {
      const starts = (t, w) => t.startsWith(w) || t.includes(" " + w);
      if (x.t.startsWith(low(q))) return 5; if (words.every((w) => starts(x.t, w))) return 4; if (words.every((w) => x.t.includes(w))) return 3;
      if (words.every((w) => starts(x.all, w))) return 2; if (other && other.split(" ").some((w) => starts(x.t, w))) return 1; return 0;
    };
    // (an animation for Quiet Hours comes after Quiet Hours itself)
    const film = (x) => x.go.e && x.go.e.closest("#anAll details[data-part]") ? 0.5 : 0;
    return index().map((x, i) => [score(x) && score(x) - film(x), i, x]).filter((r) => r[0]).sort((a, b) => b[0] - a[0] || a[1] - b[1]).map((r) => r[2]);
  }

  let found = [], at = 0;
  const shut = () => { pop.hidden = true; box.setAttribute("aria-expanded", "false"); box.removeAttribute("aria-activedescendant"); };
  function go(x) {
    shut(); box.value = ""; box.blur();
    const {id, n, e} = x.go;
    if (n != null) subTab(id, n);
    showSection(id);
    if (!e || !e.isConnected) { if (e) setTimeout(() => light([...$("s-" + id).querySelectorAll(FIND)].find((y) => low(y.textContent) === x.t)), 700); return; }
    light(e);
  }
  function light(e) {
    if (!e) return;
    for (let d = e.closest("details"); d; d = d.parentElement.closest("details")) d.open = true;
    const row = e.closest(".line, .sl, .crow, .ev-tk, .ev-row, summary, .card, .phead") || e;
    setTimeout(() => {
      row.scrollIntoView({block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth"});
      row.classList.add("ss-lit"); setTimeout(() => row.classList.remove("ss-lit"), 2200);
      const c = row.querySelector("input, select, button, textarea"); if (c && !row.matches(".card, .phead")) c.focus({preventScroll: true});
    }, 60);
  }
  function draw() {
    const q = clean(box.value); found = find(q); at = 0;
    if (!q) return shut();
    const r = box.getBoundingClientRect(); pop.style.left = r.left + "px"; pop.style.top = r.bottom + 6 + "px";
    pop.textContent = "";
    found.slice(0, 8).forEach((x, i) => {
      const row = el("div", "ss-r", el("div", "ss-w", el("b", "", x.title), el("small", "", x.where.length ? x.where.map(titleCase).join(" ▸ ") : "Tab")), el("span", "btn small" + (i ? "" : " primary"), "Go"));
      row.id = "ss" + i; row.setAttribute("role", "option"); row.onpointerdown = (e) => e.preventDefault(); row.onclick = () => go(x); pop.append(row);
    });
    pop.append(el("small", "ss-n", found.length ? found.length + (found.length === 1 ? " setting matches “" : " settings match “") + q + "”. Press Enter for the first." : "Nothing matches “" + q + "”. Try another word."));
    pop.hidden = false; box.setAttribute("aria-expanded", "true"); mark();
  }
  function mark() { [...pop.querySelectorAll(".ss-r")].forEach((r, i) => { r.setAttribute("aria-selected", String(i === at)); r.lastChild.classList.toggle("primary", i === at); if (i === at) r.scrollIntoView({block: "nearest"}); }); if (found.length) box.setAttribute("aria-activedescendant", "ss" + at); }
  box.oninput = draw; box.onfocus = () => { if (box.value) draw(); }; box.onblur = shut;
  box.onkeydown = (e) => {
    const n = Math.min(found.length, 8);
    if (e.key === "Escape") { if (box.value) { e.preventDefault(); e.stopPropagation(); } box.value = ""; shut(); }
    else if (e.key === "Enter" && found[at]) { e.preventDefault(); go(found[at]); }
    else if (n && (e.key === "ArrowDown" || e.key === "ArrowUp")) { e.preventDefault(); at = (at + (e.key === "ArrowDown" ? 1 : n - 1)) % n; mark(); }
  };
  addEventListener("resize", () => { if (!pop.hidden) draw(); });
})();
