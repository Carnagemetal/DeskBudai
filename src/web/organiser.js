// DeskBudai app: under the Daily Planner, the rest of the day at a glance: the newest notes and lists, focus and breaks,
// and the way to the calendar. The planner itself is in view.js. Runs before subtabs.js.
(() => {
  const {el, btn, line, sw} = DV, box = $("orgMore"), WORD = {"": "Everything", list: "Lists", note: "Notes", sticky: "Stickies"};
  let kind = "", drawn = "";
  const notes = el("div", "card"), focus = el("div", "card"), cal = el("div", "card", el("h2", "", "Calendar"), line("Month, Linked Calendars, Alarms, Reminders, Special Days", "Everything on a date, one level down.", btn("Open", () => subTab("calendar", 0))));
  box.append(el("div", "ov2", notes, focus), cal);
  const what = (i) => { const left = i.tasks.filter((t) => !t.done).length; return i.kind === "note" ? "Note" : (i.kind === "list" ? "List" : "Sticky") + (i.tasks.length ? ", " + left + (left === 1 ? " item left" : " items left") : ""); };
  function draw() {
    if (!S || betaTab !== "calendar") return;
    const l = notesAll(), f = S.focus || {}, b = S.breaks || {}, k = JSON.stringify([kind, l, f.on, f.work, f.part, b.on, b.every]); if (k === drawn) return; drawn = k;
    const had = notes.contains(document.activeElement) && document.activeElement.dataset.k;
    const chips = el("div", "chips"); chips.setAttribute("role", "group"); chips.setAttribute("aria-label", "Show");
    for (const v in WORD) { const c = el("button", "chip", WORD[v]); c.type = "button"; c.dataset.k = "k" + v; c.setAttribute("aria-pressed", String(v === kind)); c.onclick = () => { kind = v; draw(); }; chips.append(c); }
    const rows = l.filter((i) => !kind || i.kind === kind).slice(0, 4).map((i) => { const o = btn("Open", () => openNote(i.id)); o.setAttribute("aria-label", "Open " + notesName(i)); return line(notesName(i), what(i), o); });
    notes.replaceChildren(el("h2", "", "Notes, Lists and Stickies"), chips, ...(rows.length ? rows : [el("p", "hint", kind ? "None yet." : "Nothing here yet.")]), el("div", "toolbar", btn("+ New", () => { subTab("notes", {"": -1, list: 0, note: 1, sticky: 2}[kind]); showSection("notes"); if (kind) $({list: "nL", note: "nN", sticky: "nS"}[kind]).click(); })));
    const x = had && [...notes.querySelectorAll("[data-k]")].find((n) => n.dataset.k === had); if (x) x.focus();
    focus.replaceChildren(el("h2", "", "Focus and Breaks"), line("Focus Timer", f.on ? f.part + ", round " + f.round : f.work + " minutes", btn(f.on ? "Stop" : "Start", () => $("fcGo").click(), f.on ? "" : "primary")),
      line("Break Reminders", b.on ? "Every " + b.every + " minutes" : "Off", sw("Break reminders", b.on, (on) => { $("brOn").checked = on; $("brOn").onchange({target: $("brOn")}); draw(); })), line("Meeting Mode", S.meeting && S.meeting.on ? "On" : "Quiet while you're on a call", btn("Open", () => subTab("calendar", 2))));
  }
  window.drawOrg = draw;
  const was = renderFocus; window.renderFocus = () => { was(); draw(); };
  const got = loadNotes; window.loadNotes = () => got().then(draw);
})();
