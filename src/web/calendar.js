// DeskBudai app: the Calendar tab. A month with everything in it (linked calendars, your own events, alarms, reminders,
// special days and deadlines from the Notes tab), the chosen day beside it, and a form to add your own. Runs after programs.js and uses its globals.
(() => {
  const COLOURS = ["#2f7de1", "#12957a", "#d9632b", "#c2408f", "#7a8a14", "#0f93b8", "#b5473f", "#5f6b7a"];
  const OWN = "#7a5cf0", ALARM = "#d08a00", REMIND = "#2f9e44", SPECIAL = "#d6408a", DEADLINE = "#c0392b";
  const REPEATS = [["none", "Doesn't repeat"], ["daily", "Every day"], ["weekdays", "Weekdays"], ["weekends", "Weekends"], ["weekly", "Every week"], ["fortnightly", "Every two weeks"], ["monthly", "Every month"], ["yearly", "Every year"]];
  const pad = (n) => String(n).padStart(2, "0"), iso = (d) => d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate());
  const day = (t) => { const [y, m, d] = t.split("-"); return new Date(+y, m - 1, +d); }, plus = (t, n) => { const d = day(t); d.setDate(d.getDate() + n); return iso(d); };
  const el = elText;
  let at = iso(new Date()), first = at.slice(0, 8) + "01", data = {items: [], own: []}, form = null, asked = 0;
  let off = new Set(); try { off = new Set(JSON.parse(localStorage.getItem("calOff") || "[]")); } catch (e) {}

  const cals = () => (integ && integ.day && integ.day.calendars) || [];
  const calAt = (id) => cals().findIndex((c) => c.id === id);
  const group = (i) => i.kind === "linked" ? "c" + i.cal : i.kind;
  const colour = (i) => i.kind === "linked" ? COLOURS[Math.max(0, calAt(i.cal)) % COLOURS.length] : {alarm: ALARM, reminder: REMIND, special: SPECIAL, deadline: DEADLINE}[i.kind] || OWN;
  const on = (d) => data.items.filter((i) => !off.has(group(i)) && (i.start.slice(0, 10) === d || i.end && i.start.slice(0, 10) < d && i.end > d + "T00:00"));
  // in the month: not the tail of last night, and the alarms after everything else
  const brief = (d) => on(d).filter((i) => i.all_day || i.start.slice(0, 10) === d || i.end > d + "T06:00").sort((a, b) => (a.kind === "alarm") - (b.kind === "alarm"));
  const range = () => { const d = day(first), back = (d.getDay() + 6) % 7, a = plus(first, -back), days = new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate(); return [a, plus(a, Math.ceil((back + days) / 7) * 7)]; };

  window.loadCalendar = async () => {
    const n = ++asked, [a, b] = range();
    try { const r = await api("/api/calendar?from=" + a + "&to=" + b); if (n !== asked) return; data = r; say("calMsg", ""); } catch (e) { if (n === asked) say("calMsg", String(e.message || e)); }
    draw();
  };
  function draw() {
    if (betaTab !== "calendar") return;
    const today = iso(new Date()), month = first.slice(0, 7), [a, b] = range(), g = $("calGrid");
    $("calTitle").textContent = day(first).toLocaleDateString("en-GB", {month: "long", year: "numeric"});
    g.textContent = "";
    for (const n of ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]) g.append(el("div", "cal-h", n));
    for (let d = a; d < b; d = plus(d, 1)) {
      const l = brief(d), c = el("button", "cal-d" + (d.slice(0, 7) !== month ? " other" : "") + (d === today ? " today" : ""));
      c.dataset.d = d; c.setAttribute("aria-pressed", String(d === at)); c.tabIndex = d === at ? 0 : -1;
      c.setAttribute("aria-label", day(d).toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"}) + (l.length ? ", " + l.length + (l.length === 1 ? " thing" : " things") : ""));
      c.append(el("span", "cal-n", +d.slice(8)));
      const show = l.length > 3 ? 2 : 3;
      for (const i of l.slice(0, show)) { const p = el("span", "cal-i" + (i.off ? " no" : ""), i.title); p.title = (i.all_day || i.start.slice(0, 10) !== d ? "" : i.start.slice(11) + " ") + i.title; p.style.setProperty("--c", colour(i)); c.append(p); }
      if (l.length > show) c.append(el("span", "cal-more", "+" + (l.length - show) + " more"));
      const dots = el("span", "cal-dots"); for (const i of l.slice(0, 3)) { const o = el("i"); o.style.background = colour(i); dots.append(o); } c.append(dots);
      g.append(c);
    }
    legend(); agenda(); alarms();
  }
  function legend() {
    const b = $("calLegend"); b.textContent = "";
    const l = [...cals().map((c, i) => ["c" + c.id, c.name, COLOURS[i % COLOURS.length]]), ["event", "Your Events", OWN], ["alarm", "Alarms", ALARM], ["reminder", "Reminders", REMIND], ["special", "Special Days", SPECIAL], ["deadline", "Deadlines", DEADLINE]];
    for (const [k, n, c] of l) { const x = el("button", "chip", n), o = el("i"); o.style.background = c; x.prepend(o); x.setAttribute("aria-pressed", String(!off.has(k))); x.title = off.has(k) ? "Show it" : "Hide it";
      x.onclick = () => { off.has(k) ? off.delete(k) : off.add(k); try { localStorage.setItem("calOff", JSON.stringify([...off])); } catch (e) {} draw(); }; b.append(x); }
  }
  // ---- the chosen day
  function agenda() {
    const b = $("calList"), l = on(at); $("calDay").textContent = day(at).toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"}); b.textContent = "";
    if (!l.length) b.append(el("p", "hint", "Nothing on this day."));
    for (const i of l) {
      const r = el("div", "cal-row" + (i.off ? " no" : "")), t = el("span", "t"), w = el("div", "w"); r.style.setProperty("--c", colour(i));
      const from = i.start.slice(0, 10), until = i.end && i.end.slice(0, 10);
      t.textContent = i.all_day ? "All day" : from < at ? (until > at ? "All day" : "Until " + i.end.slice(11)) : i.start.slice(11);
      if (!i.all_day && i.end && i.end !== i.start && from === at) t.append(el("small", "", (until > at ? "to " + day(until).toLocaleDateString("en-GB", {weekday: "short"}) + " " : "to ") + i.end.slice(11)));
      const c = i.kind === "linked" && cals()[calAt(i.cal)], again = i.repeat && i.repeat !== "none" ? REPEATS.find((x) => x[0] === i.repeat)[1].toLowerCase() : "";
      w.append(el("b", "", i.title), el("small", "", [i.kind === "linked" ? (c ? c.name : "") : {event: "Your event", alarm: i.off ? "Alarm, switched off" : "Alarm", reminder: "Reminder", special: "Special day, every year", deadline: i.off ? "Deadline, done" : "Deadline"}[i.kind], again, i.place, i.party ? "celebrated" : "", window.botRooms ? botRooms(i.bots) : ""].filter(Boolean).join(" · ")));
      r.append(t, w);
      const act = (text, label, f) => { const x = el("button", "btn small", text); x.setAttribute("aria-label", label + ": " + i.title); x.title = label; x.onclick = f; r.append(x); };
      if (i.kind === "event" || i.kind === "alarm") act("Edit", "Edit", () => { const o = data.own.find((x) => x.id === i.id); if (o) open(o.kind, o, i.start.slice(0, 10)); });
      if (i.kind === "reminder") { act("✓", "Done", async () => { await send("/api/day/remind", {done: i.id}); loadIntegrations(); }); if (manyBots()) act("Bots", "Which bots", () => { const o = r.nextElementSibling; if (o && o.classList.contains("cal-bots")) return o.remove(); const n = el("div", "cal-bots"); n.append(chooseBots("Which bots", i.bots || [], async (bots) => { await send("/api/day/remind", {put: i.id, bots}); i.bots = bots; })); r.after(n); }); act("×", "Remove", async () => { await send("/api/day/remind", {forget: i.id}); loadIntegrations(); }); }
      if (i.kind === "deadline") { if (i.task && !i.off) act("✓", "Done", async () => { await send("/api/notes", {op: "tick", id: i.id, task: i.task, done: true}); loadCalendar(); }); act("›", "Open in Notes", () => openNote(i.id, i.task)); }
      b.append(r);
    }
  }
  async function send(path, body) { try { const r = await api(path, body); say("calMsg", (r && r.text) || ""); return true; } catch (e) { say(form ? "cfMsg" : "calMsg", String(e.message || e)); return false; } }
  function alarms() {
    const l = data.own.filter((o) => o.kind === "alarm").sort((a, b) => a.start.slice(11) < b.start.slice(11) ? -1 : 1), b = $("calAlarms"), live = l.filter((o) => !o.off).length; b.textContent = "";
    pill("calAlarmsPill", live > 0, l.length ? live + " on" : "None");
    for (const o of l) {
      const e = el("div", "line"), w = el("div", "what"), one = o.repeat === "none", s = el("label", "switch"), box = el("input"), x = el("button", "btn small", "Edit"), side = el("div", "toolbar"); side.style.flex = "none";
      w.append(el("b", "", o.start.slice(11, 16) + "  " + o.title), el("small", "", one ? day(o.start.slice(0, 10)).toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"}) : REPEATS.find((r) => r[0] === o.repeat)[1] + (["weekly", "fortnightly"].includes(o.repeat) ? ", " + day(o.start.slice(0, 10)).toLocaleDateString("en-GB", {weekday: "long"}) : "")));
      box.type = "checkbox"; box.checked = !o.off; box.setAttribute("aria-label", o.title + " on"); box.onchange = async () => { await send("/api/calendar", {...o, off: !box.checked}); loadCalendar(); }; s.append(box, el("span"));
      x.setAttribute("aria-label", "Edit " + o.title); x.onclick = () => { open("alarm", o, o.start.slice(0, 10)); $("calForm").scrollIntoView({block: "nearest"}); }; side.append(x, s); e.append(w, side); b.append(e);
    }
    if (!l.length) b.append(el("p", "hint", "No alarms yet."));
  }

  // ---- adding and changing
  function open(kind, o, on) {
    form = {kind, id: o ? o.id : 0, own: o || null, day: on}; $("calForm").hidden = false; say("cfMsg", ""); say("calMsg", "");
    const next = new Date(Date.now() + 3600e3), t = o ? o.start.slice(11, 16) : pad(next.getHours()) + ":00";
    $("cfTitle").value = o ? o.title : ""; $("cfDate").value = o ? o.start.slice(0, 10) : on; $("cfFrom").value = t;
    const mins = o && !o.all_day ? o.mins : 60, e = new Date(day($("cfDate").value).getTime()); e.setHours(+t.slice(0, 2), +t.slice(3) + mins);
    $("cfTo").value = pad(e.getHours()) + ":" + pad(e.getMinutes()); $("cfLast").value = o ? (o.all_day ? plus($("cfDate").value, Math.max(1, o.mins) - 1) : iso(e)) : $("cfDate").value;
    $("cfAll").checked = !!(o && o.all_day); $("cfRepeat").value = o ? o.repeat : "none"; $("cfBefore").value = o ? (o.before == null ? "" : String(o.before)) : "10";
    if (o && $("cfBefore").selectedIndex < 0) { $("cfBefore").append(new Option(o.before + " minutes before", o.before)); $("cfBefore").value = String(o.before); }
    $("cfParty").checked = !!(o && S.party && S.party.events.some((x) => x.toLowerCase() === o.title.toLowerCase()));
    show(); $("cfTitle").focus({preventScroll: true}); $("calForm").scrollIntoView({block: "nearest"});
  }
  function show() {
    const k = form.kind, ev = k === "event", all = ev && $("cfAll").checked, edit = !!form.id;
    for (const b of $("cfKind").children) { b.setAttribute("aria-pressed", String(b.dataset.k === k)); b.hidden = edit; } $("cfKind").hidden = edit;
    $("cfHead").textContent = titleCase((edit ? "Change this " : "Add an event, alarm or reminder").replace("Change this ", "Change this " + k));
    $("cfTitle").placeholder = {event: "Dentist", alarm: "Wake up (optional)", reminder: "Call Mum"}[k];
    $("cfDateL").textContent = ev ? "Starts" : k === "alarm" ? "Date (the first one, if it repeats)" : "Date (empty: keep it until it's done)";
    $("cfFrom").hidden = all; $("cfEnd").hidden = !ev; $("cfTo").hidden = all;
    $("cfAllAt").hidden = $("cfBeforeAt").hidden = $("cfPartyAt").hidden = !ev; $("cfRepeatAt").hidden = k === "reminder";
    const kind = k === "alarm" ? "alarm" : "remind"; $("cfBotsAt").hidden = !manyBots(); if (form.was !== kind) { form.was = kind; if (!edit || !form.bots) form.bots = edit ? form.own.bots || [] : (S.bots.usual || {})[kind] || []; $("cfBots").replaceChildren(chooseBots("Which bots", form.bots, (l) => { form.bots = l; })); }
    $("cfHint").textContent = {event: all ? "\"At the start\" and the rest count from nine in the morning." : "", alarm: "The bot lights up, rings three times and says what it's for. This PC has to be on for it.", reminder: "The bot tells you when it's time. Without a date, it's in your morning summary until it's done."}[k];
    const rep = edit && form.own.repeat !== "none"; $("cfGone").hidden = !edit; $("cfGone").textContent = rep ? "Remove All of Them" : "Remove"; $("cfSkip").hidden = !rep || form.day === undefined;
    if (rep) $("cfSkip").textContent = "Remove Only " + day(form.day).toLocaleDateString("en-GB", {weekday: "short", day: "numeric", month: "short"});
  }
  function close() { form = null; $("calForm").hidden = true; }
  for (const b of $("cfKind").children) b.onclick = () => { form.kind = b.dataset.k; show(); };
  $("cfAll").onchange = show; $("cfCancel").onclick = close; $("calAdd").onclick = () => form && !form.id ? close() : open("event", null, at);
  $("cfRepeat").append(...REPEATS.map(([v, n]) => new Option(n, v)));
  // moving the start moves the end with it
  $("cfDate").onchange = () => { if ($("cfLast").value < $("cfDate").value || !$("cfAll").checked) $("cfLast").value = $("cfDate").value; };
  $("cfFrom").dataset.was = ""; $("cfFrom").onfocus = () => { $("cfFrom").dataset.was = $("cfFrom").value; };
  const mm = (t) => +t.slice(0, 2) * 60 + +t.slice(3, 5);
  $("cfFrom").onchange = () => { const w = $("cfFrom").dataset.was, n = $("cfFrom").value; if (!w || !n || !$("cfTo").value) return; const e = (mm(n) + (mm($("cfTo").value) - mm(w) + 1440) % 1440); $("cfTo").value = pad(Math.floor(e / 60) % 24) + ":" + pad(e % 60); $("cfLast").value = plus($("cfDate").value, Math.floor(e / 1440)); $("cfFrom").dataset.was = n; };
  $("cfSave").onclick = async () => {
    const k = form.kind, title = $("cfTitle").value.trim(), d = $("cfDate").value, t = $("cfFrom").value, all = k === "event" && $("cfAll").checked; let ok;
    if (k === "reminder") {
      if (!title) return say("cfMsg", "Say what to remember.");
      ok = await send("/api/day/remind", {text: title, bots: form.bots, at: d ? d + "T" + (t || "09:00") : ""});
    } else {
      if (!d || !all && !t) return say("cfMsg", "It needs a date and a time.");
      if (k === "event" && !title) return say("cfMsg", "Give it a name.");
      const last = $("cfLast").value || d; let mins = 0;
      if (all) mins = Math.round((day(last) - day(d)) / 864e5) + 1; else if (k === "event") mins = Math.round((day(last) - day(d)) / 864e5) * 1440 + mm($("cfTo").value || t) - mm(t);
      if (mins < 0 || all && mins < 1) return say("cfMsg", "It ends before it starts.");
      ok = await send("/api/calendar", {id: form.id, kind: k, title, bots: form.bots, start: d + "T" + (all ? "00:00" : t) + ":00", mins, all_day: all, repeat: $("cfRepeat").value, before: $("cfBefore").value === "" ? null : +$("cfBefore").value, off: !!(form.own && form.own.off)});
      if (ok && k === "event") {
        const p = S.party, old = form.own && form.own.title.toLowerCase(), l = p.events.filter((x) => x.toLowerCase() !== title.toLowerCase() && x.toLowerCase() !== old); if ($("cfParty").checked) l.push(title);
        if (l.join("\n") !== p.events.join("\n")) { p.events = l; queueSave({party: {events: l}}, 0); setTimeout(loadCalendar, 600); }
      }
    }
    if (!ok) return;
    close(); if (d) go(d); setTimeout(loadIntegrations, 300);
  };
  $("cfTitle").onkeydown = (e) => { if (e.key === "Enter") $("cfSave").onclick(); };
  $("cfGone").onclick = async () => { if (await send("/api/calendar", {remove: form.id})) { close(); loadCalendar(); } };
  $("cfSkip").onclick = async () => { if (await send("/api/calendar", {remove: form.id, day: form.day})) { close(); loadCalendar(); } };

  // ---- getting about
  function go(d) { at = d; const m = d.slice(0, 8) + "01"; first = m; loadCalendar(); }
  const turn = (n) => { const d = day(first); d.setMonth(d.getMonth() + n); const m = iso(d); go(iso(new Date()).slice(0, 7) === m.slice(0, 7) ? iso(new Date()) : m); };
  $("calPrev").onclick = () => turn(-1); $("calNext").onclick = () => turn(1); $("calToday").onclick = () => go(iso(new Date()));
  const pick = (d) => { if (d.slice(0, 7) !== first.slice(0, 7)) go(d); else { at = d; draw(); } };
  $("calGrid").onclick = (e) => { const c = e.target.closest(".cal-d"); if (!c) return; pick(c.dataset.d); if (form && !form.id) { $("cfDate").value = $("cfLast").value = c.dataset.d; } };
  $("calGrid").ondblclick = (e) => { const c = e.target.closest(".cal-d"); if (c) open("event", null, c.dataset.d); };
  $("calGrid").onkeydown = (e) => { const n = {ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7}[e.key]; if (!n) return; e.preventDefault(); const d = plus(at, n); pick(d); setTimeout(() => { const c = $("calGrid").querySelector('[data-d="' + d + '"]'); if (c) c.focus(); }, 60); };
  $("dyOpenCal").onclick = () => subTab("calendar", 0); $("ptOpenCal").onclick = () => { subTab("calendar", 6); showSection("calendar"); };
  window.drawCalendar = draw;
  setInterval(() => { if (betaTab === "calendar" && !document.hidden && !form) loadCalendar(); }, 60000);
})();

// ---- birthdays out of a contacts file: vCard (Google, iCloud) or CSV (Google, Outlook). Read here; only what's chosen is kept.
window.birthdaysIn = (text) => {
  const out = [], add = (name, d) => { name = (name || "").replace(/\s+/g, " ").trim(); if (name && d && d[1] <= new Date(2028, d[0], 0).getDate()) out.push({name, month: d[0], day: d[1]}); };
  // 1990-07-14, 19900714, --07-14, --0714, 1990-07-14T00:00:00Z
  const iso = (v) => { const m = /^\s*(?:\d{4}|-)-?-?(\d\d)-?(\d\d)(?:T.*)?\s*$/.exec(v); return m && +m[1] >= 1 && +m[1] <= 12 && +m[2] >= 1 ? [+m[1], +m[2]] : null; };
  if (/BEGIN:VCARD/i.test(text)) {
    for (const card of text.replace(/\r\n?/g, "\n").replace(/=\n(?=[^\n]*)/g, (x, i, s) => /QUOTED-PRINTABLE[^\n]*$/i.test(s.slice(s.lastIndexOf("\n", i - 1) + 1, i)) ? "" : x).replace(/\n[ \t]/g, "").split(/BEGIN:VCARD/i).slice(1)) {
      let fn = "", n = "", b = null;
      for (const l of card.split("\n")) {
        const m = /^(?:[\w-]+\.)?([\w-]+)((?:;[^:"]*(?:"[^"]*")?)*):(.*)$/.exec(l); if (!m) continue; let v = m[3];
        if (/QUOTED-PRINTABLE/i.test(m[2])) try { v = decodeURIComponent(v.replace(/%/g, "%25").replace(/=([0-9A-F]{2})/gi, "%$1")); } catch (e) {}
        const plain = v.replace(/\\n/gi, " ").replace(/\\([,;\\])/g, "$1"), k = m[1].toUpperCase();
        if (k === "FN") fn = plain; else if (k === "N") { const p = v.split(/(?<!\\);/); n = [p[1], p[0]].filter(Boolean).join(" "); } else if (k === "BDAY") b = iso(v);
      }
      if (b) add(fn || n, b);
    }
    return out;
  }
  // CSV, quotes and all
  const rows = [[]]; let cell = "", q = false; text = text.replace(/^\ufeff/, "").replace(/\r\n?/g, "\n");
  for (let i = 0; i < text.length; i++) { const c = text[i];
    if (q) { if (c === '"') { if (text[i + 1] === '"') { cell += '"'; i++; } else q = false; } else cell += c; }
    else if (c === '"') q = true; else if (c === ",") { rows[rows.length - 1].push(cell); cell = ""; } else if (c === "\n") { rows[rows.length - 1].push(cell); cell = ""; rows.push([]); } else cell += c; }
  rows[rows.length - 1].push(cell);
  const head = rows.shift().map((h) => h.trim().toLowerCase()), at = (...n) => head.findIndex((h) => n.includes(h)), b = at("birthday");
  if (b < 0) return null;
  const whole = at("name", "display name"), first = at("first name", "given name"), mid = at("middle name", "additional name"), last = at("last name", "family name"), l = rows.filter((r) => (r[b] || "").trim());
  // 14/07/1990 or 7/14/1990: whichever way round fits every one of them; British if it can't be told
  const sl = l.map((r) => /^(\d{1,2})[\/.](\d{1,2})(?:[\/.]\d{2,4})?/.exec(r[b].trim())), us = sl.some((m) => m && +m[2] > 12) && !sl.some((m) => m && +m[1] > 12);
  l.forEach((r, i) => { const m = sl[i], d = m ? (us ? [+m[1], +m[2]] : [+m[2], +m[1]]) : iso(r[b]); if (/^0?0[\/-]0?0/.test(r[b].trim()) || d && (d[0] < 1 || d[0] > 12 || d[1] < 1)) return;
    add((whole >= 0 && r[whole]) || [first, mid, last].map((x) => x >= 0 ? r[x] : "").join(" "), d); });
  return out;
};
(() => {
  let found = [];
  const title = (n) => (n + "'s birthday").slice(0, 60), key = (d) => d.name.toLowerCase() + d.month + "-" + d.day;
  const show = () => {
    const b = $("bdList"), n = found.filter((f) => f.on).length; b.textContent = "";
    for (const f of found) { const c = document.createElement("button"); c.className = "chip"; c.textContent = f.who + " · " + new Date(2028, f.month - 1, f.day).toLocaleDateString("en-GB", {day: "numeric", month: "short"}); c.setAttribute("aria-pressed", String(f.on)); c.onclick = () => { f.on = !f.on; show(); }; b.append(c); }
    $("bdAdd").textContent = "Add " + n; $("bdAdd").disabled = !n; $("bdAdd").hidden = $("bdAll").hidden = !found.length; $("bdAll").textContent = n ? "Choose None" : "Choose All";
  };
  $("bdPick").onclick = () => $("bdFile").click();
  $("bdFile").onchange = async () => {
    const f = $("bdFile").files[0]; $("bdFile").value = ""; if (!f) return; $("bdFound").hidden = false; found = [];
    const all = f.size > 60e6 ? null : birthdaysIn(await f.text()), have = new Set(((S.party && S.party.days) || []).map(key));
    if (!all) say("bdMsg", "That isn't a contacts file DeskBudai can read. Export it as vCard (.vcf) or CSV.");
    else {
      const seen = new Set(); for (const b of all) { const d = {who: b.name, name: title(b.name), month: b.month, day: b.day, on: true}; if (!have.has(key(d)) && !seen.has(key(d))) { seen.add(key(d)); found.push(d); } }
      found.sort((a, b) => a.month - b.month || a.day - b.day);
      say("bdMsg", !all.length ? "No birthdays in that file. They have to be filled in on the contacts themselves." : found.length ? found.length + (found.length === 1 ? " birthday" : " birthdays") + " found. Press any you don't want." : "You have all of those already.");
    }
    show();
  };
  $("bdAll").onclick = () => { const on = !found.some((f) => f.on); found.forEach((f) => { f.on = on; }); show(); };
  $("bdCancel").onclick = () => { found = []; $("bdFound").hidden = true; };
  $("bdAdd").onclick = () => {
    const l = found.filter((f) => f.on).map(({name, month, day}) => ({name, month, day}));
    S.party.days = [...(S.party.days || []), ...l].sort((a, b) => a.month - b.month || a.day - b.day);
    queueSave({party: {days: S.party.days}}, 0); $("bdFound").hidden = true; found = []; renderDays(); setTimeout(loadCalendar, 600);
  };
})();
