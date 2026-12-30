// DeskBudai app: Downloads, under Settings and Updates: all that is being downloaded, unpacked or installed, what waits and
// what has ended (src/downloads.rs). The same bar shows beside the button that started one: any .dl-here, by its data-dl.
// Runs before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls, label) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; if (label) b.setAttribute("aria-label", label); return b; };
  let D = {now: [], waiting: [], ended: []}, at = Date.now();
  const card = (title) => { const c = el("div", "card", el("h2", "", title)), body = el("div"); c.append(body); c.body = body; return c; };
  const now = card("Now"), waiting = card("Waiting"), ended = card("Finished"), err = el("p", "err"), page = el("div", "", now, waiting, ended, err);
  err.setAttribute("role", "alert"); page.id = "devDown"; $("s-device").append(page);

  // An answer can come after newer news (Cancel's own answer is from before it stopped), so news that came meanwhile wins.
  let news = 0;
  async function ask(...a) { const was = news, l = await api("/api/downloads", ...a); if (was === news) { D = l; at = Date.now(); } draw(); }
  async function act(op, id) { err.textContent = ""; try { await ask({op, id}); } catch (e) { err.textContent = e.message.replace(/^./, (c) => c.toUpperCase()); load(); } }
  async function load() { try { await ask(); } catch (e) { /* the page says so when the bridge is away */ } }

  // ---- how it's said
  const size = (n, of) => of >= 1e9 ? (n / 1e9).toFixed(1) : of >= 1e7 ? String(Math.round(n / 1e6)) : (n / 1e6).toFixed(1);
  const much = (j) => size(j.got, j.total) + " of " + size(j.total, j.total) + (j.total >= 1e9 ? " GB" : " MB");
  const count = (n, what) => n + " " + what + (n === 1 ? "" : "s");
  const time = (s) => s < 60 ? count(s, "second") : count(Math.floor(s / 60), "minute");
  const left = (s) => "About " + (s < 55 ? count(Math.max(5, Math.ceil(s / 5) * 5), "second") : count(Math.max(1, Math.round(s / 60)), "minute")) + " left";
  const when = (t) => { const d = new Date(t * 1000), day = d.toDateString() === new Date().toDateString() ? "today" : "on " + d.toLocaleDateString("en-GB", {day: "numeric", month: "long"}); return day + " at " + d.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"}); };
  const done = (k) => k === "update" ? "Downloaded and installed" : k.startsWith("install_") ? "Installed" : "Downloaded";

  /** One that's going, with its bar. up(j) brings it up to date without drawing it again. */
  function job(j, bare) {
    const name = el("b"), from = el("small"), stop = btn("Cancel", () => act("cancel", j.id)), bar = el("div", "bar", el("div")), says = el("span"), time_ = el("span");
    bar.setAttribute("role", "progressbar"); bar.setAttribute("aria-valuemin", 0); bar.setAttribute("aria-valuemax", 100);
    const e = el("div", "dl-job", el("div", "line", el("div", "what", name, from), !bare && stop), bar, el("div", "dl-under", says, time_)); e.job = j.id;
    e.up = (j) => {
      const known = j.total > 0 && j.line === "Downloading", pct = known ? Math.min(100, j.got * 100 / j.total) : 0, part = j.part ? "Part " + j.part[0] + " of " + j.part[1] : "";
      const set = (n, t) => { if (n.textContent !== t) n.textContent = t; };
      set(name, j.name); set(from, bare !== undefined ? part : "Started from " + j.from + (part ? ". " + part : "")); from.hidden = !from.textContent;
      stop.hidden = !j.stop; stop.setAttribute("aria-label", "Cancel " + j.name); bar.setAttribute("aria-label", j.name);
      bar.classList.toggle("busy", !known); bar.firstElementChild.style.width = known ? pct + "%" : "";
      if (known) bar.setAttribute("aria-valuenow", Math.round(pct)); else bar.removeAttribute("aria-valuenow");
      set(says, known ? "Downloading, " + much(j) : j.line); e.since = known ? null : j.secs;
      set(time_, known ? j.left == null ? "" : left(j.left) : time(j.secs + Math.floor((Date.now() - at) / 1000)) + " so far");
    };
    e.up(j); return e;
  }
  const line = (name, text, ...n) => el("div", "line", el("div", "what", el("b", "", name), el("small", "", text)), ...n);

  let shape = "";
  function draw() {
    // (drawn again only when something comes or goes, so a button isn't lost from under the mouse or the keys)
    const s = JSON.stringify([D.now.map((j) => j.id), D.waiting, D.ended, new Date().toDateString()]);
    if (s !== shape) {
      shape = s;
      now.body.replaceChildren(...(D.now.length ? D.now.map((j) => job(j)) : [el("p", "hint", "Nothing is downloading. When something is, it shows here and beside the button that started it.")]));
      waiting.hidden = !D.waiting.length; waiting.body.replaceChildren(...D.waiting.map((w) => line(w.name, "Starts when the one above finishes. Started from " + w.from, btn("Remove", () => act("remove", w.id), "", "Remove " + w.name))));
      ended.hidden = !D.ended.length; ended.body.replaceChildren(...D.ended.map((e) => e.ok ? line(e.name, done(e.key) + " " + when(e.at), el("span", "pill ok", "Done"))
        : line(e.name, (e.total > e.got ? "Stopped at " + much(e) : "Stopped") + ", " + when(e.at) + ". " + e.note.replace(/^./, (c) => c.toUpperCase()), btn("Try Again", () => act("again", e.id), "primary", "Try " + e.name + " again"))),
        el("div", "toolbar", btn("Clear the List", () => act("clear"))));
    } else now.body.querySelectorAll(".dl-job").forEach((e, i) => e.up(D.now[i]));
    paint();
  }
  /** The bars beside the buttons. */
  function paint() {
    for (const h of document.querySelectorAll(".dl-here")) {
      const keys = h.dataset.dl.split(" "), j = h.dataset.waiting ? null : D.now.find((x) => keys.includes(x.key)), w = D.waiting.find((x) => keys.includes(x.key)), e = h.firstElementChild;
      h.hidden = !j && !w;
      if (j) { if (e && e.job === j.id) e.up(j); else h.replaceChildren(job(j, !!h.dataset.bare)); }
      else if (w) { if (!e || e.wait !== w.id) { const l = line(w.name, "Waiting for the one before it to finish", btn("Remove", () => act("remove", w.id), "", "Remove " + w.name)); l.wait = w.id; h.replaceChildren(l); } }
      else h.textContent = "";
    }
  }
  setInterval(() => { if (D.now.some((j) => j.line !== "Downloading")) draw(); }, 1000);
  window.dlHear = (l) => { news++; D = l; at = Date.now(); draw(); }; window.dlLoad = load; window.dlPaint = paint;
  draw(); load(); // the bridge's first hello can come before this file has
})();
