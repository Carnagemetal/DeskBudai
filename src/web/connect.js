// DeskBudai app: Connectivity (the bots and their Wi-Fi, which devices may connect and which were turned away), the warning
// when an unknown device tries, and the Listening button low in the side menu. The bridge's side is doors.rs.
(() => {
  const {el, btn, line, cap, all, face} = DV;
  const say = (t) => { $("cnErr").textContent = t || ""; };
  const doors = () => (S && S.doors) || {blocked: []};
  async function act(b) { say(); try { S.doors = await api("/api/doors", b); } catch (e) { say(cap(e)); } drawConnect(true); listening(); }
  const time = (t) => new Date(t * 1000).toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"});
  const day = (t) => new Date(t * 1000).toLocaleDateString("en-GB", {day: "numeric", month: "short"});
  const when = (t) => new Date(t * 1000).toDateString() === new Date().toDateString() ? "at " + time(t) : "on " + day(t) + " at " + time(t);
  const tag = (t, c) => el("span", "tag2 " + (c || ""), t);
  const who = (d) => el("span", "pn", el("b", "", d.bot ? d.place : d.name), null);
  function row(d, sub, ...n) { const w = who(d); w.append(el("small", "", sub)); return el("div", "cnrow", face(d, 42), w, ...n); }
  const go = (page, view) => () => { subTab(page, view); showSection(page); };

  const cutOff = () => { if (confirm("Disconnect everything?\n\nEvery bot, and every other PC on Intercom, is dropped now and stays out until you let them back in. The Companions on this PC keep working.")) return act({op: "shut", on: true}); };
  function bots() {
    const l = all().filter((d) => d.bot), wait = ((S.bots && S.bots.list) || []).filter((b) => b.blocked).length;
    const mine = el("div", "card", el("h2", "", "Your Bots"), ...l.map((d) => {
      const live = d.b.live || {}, bits = d.on ? [d.name, live.peer, live.sealed ? "encrypted link" : "not encrypted"] : [d.name, d.b.seen ? "last seen " + when(d.b.seen) : "not set up yet"];
      return row(d, bits.filter(Boolean).join(", "), tag(d.on ? "Connected" : "Offline", d.on ? "good" : "bad"), btn("Wi-Fi and Link", () => { if (d.main) return go("device", 4)(); botOpen(d.id, "sec"); }));
    }));
    if (doors().shut) mine.append(el("p", "pwarn", "Disconnect Everything is on, so no bot can connect. Let them back in under Allowed Devices."));
    if (wait) mine.append(el("p", "hint", wait + (wait === 1 ? " bot is" : " bots are") + " blocked: see Bots."));
    const step = (n, t) => el("div", "line", el("div", "what", el("b", "", n + ". " + t)), tag("Step " + n));
    const add = el("div", "card", el("h2", "", "Add a Bot"), step(1, "Give it a room, a name and its board"), step(2, "Plug it into this PC with a USB cable"), step(3, "It gets your Wi-Fi details and its own key, and appears above"), el("div", "toolbar", btn("Start", () => botAdd(), "primary")));
    return [mine, add];
  }
  function allowed() {
    const d = doors(), out = [];
    const list = d.blocked.map((x) => {
      const w = el("span", "pn", el("b", "", x.was ? "Perhaps Your " + x.was + " Bot" : "Unknown Device"), el("small", "", x.ip + ", tried to connect " + when(x.at) + (x.tries > 1 ? " (" + x.tries + " times)" : "") + ". " + x.why.replace(/^./, (c) => c.toUpperCase()).replace(/[^.]$/, "$&.") + " Nothing was shared."));
      const allow = btn("Allow", () => { if (confirm("Is this a bot of yours?\n\nA device can only connect with a key that this PC gave it over USB, so it's set up like a new bot. Carry on?")) act({op: "forget", ip: x.ip}).then(() => botAdd()); }), keep = btn(x.quiet ? "Blocked for Good" : "Keep Blocked", () => act({op: "keep", ip: x.ip}), "primary"); keep.disabled = x.quiet; keep.title = x.quiet ? "It stays out, and you aren't told about it again" : "It stays out, with no more warnings about it";
      return el("div", "cnrow", tag("Blocked", "bad"), w, allow, keep);
    });
    out.push(el("div", "card", el("h2", "", "Blocked"), ...(list.length ? list : [el("p", "hint", "Nothing has been turned away since DeskBudai started.")])));
    const l = all();
    out.push(el("div", "card", el("h2", "", "Allowed"), ...l.map((x) => {
      const only = !x.bot && l.filter((y) => !y.bot).length < 2, sub = !x.bot ? "On this PC, part of DeskBudai" : x.b.added ? "Set up " + day(x.b.added) : x.b.seen ? "Last connected " + day(x.b.seen) : "Not connected yet";
      const b = x.main && x.bot ? btn("Wi-Fi and Link", go("device", 4)) : x.main || only ? null : btn("Remove", async () => {
        if (!confirm("Remove " + (x.bot ? "the " + x.place + " bot" : x.name) + "?\n\n" + (x.bot ? "Its key stops working at once." : "Its settings go. Its chats stay in this PC's DeskBudai folder."))) return;
        try { if (x.bot) S.bots = await api("/api/bots", {op: "remove", id: x.id}); else S.desktop.companions = await api("/api/companions", {op: "remove", id: x.id}); say(); } catch (e) { say(cap(e)); } DV.redraw(); drawConnect(true); });
      return row(x, sub, b);
    })));
    out.push(el("div", "card", el("h2", "", "Outside Connections"), line("Home Network Only", d.outside ? d.outside + (d.outside === 1 ? " connection" : " connections") + " from outside your home network turned away since DeskBudai started." : "No connection from outside your home network seen since DeskBudai started.", tag(d.outside ? "Turned Away" : "All Clear", d.outside ? "bad" : "good"))));
    out.push(el("div", "card", el("h2", "", "Disconnect Everything"), d.shut ? line("Every Bot and Device Is Disconnected", "Nothing can connect until you let them back in. The Companions on this PC keep working.", btn("Let Them Back In", () => act({op: "shut", on: false}), "primary")) : line("Drop Every Bot and Device Now", "They stay out until you let them back in. The Companions on this PC keep working.", btn("Disconnect Everything", cutOff, "danger"))));
    return out;
  }
  let drawn = "";
  window.drawConnect = (force) => {
    if (!S || !S.bots || !S.desktop) return; listening(); risk(); if (window.subFlag) subFlag("connect", 1, !!doors().shut || doors().blocked.some((x) => !x.quiet));
    if (betaTab !== "connect") return;
    const k = JSON.stringify([doors(), all().map((d) => [d.id, d.name, d.place, d.on, d.bot && [d.b.colour, d.b.seen, d.b.added, d.b.live && [d.b.live.peer, d.b.live.sealed]]])]);
    if (!force && k === drawn) return; drawn = k; $("cnBots").replaceChildren(...bots()); $("cnAllow").replaceChildren(...allowed());
  };

  // ---- the warning
  let box = null;
  function risk() {
    const x = doors().blocked.find((b) => b.new && !b.quiet); if (!x) { if (box) box.close(); return; } if (box || document.querySelector("dialog[open]")) return;
    const d = box = el("dialog", "vw vw-warn riskbox"), shut = async (f) => { await act({op: "seen"}); if (f) await f(); };
    const p = el("p", "", el("b", "", "What to do now: "), x.was ? "if you haven't set your " + x.was + " bot up again, keep it blocked. If you have, it needs its new key over USB." : "if it isn't yours, keep it blocked and change your Wi-Fi password.");
    d.setAttribute("aria-labelledby", "riskT"); const h = el("h2", "", "⚠ Possible Risk: Unknown Device Blocked"); h.id = "riskT";
    d.append(el("div", "vw-in", h, el("p", "", "A device tried to connect to DeskBudai " + when(x.at) + " from " + x.ip + ". It was blocked and nothing was shared."), p, el("div", "toolbar", btn("Disconnect Everything", () => shut(() => act({op: "shut", on: true})), "danger"), btn("Show Me", () => shut(go("connect", 1)), "primary"))));
    d.addEventListener("close", () => { d.remove(); box = null; }); d.addEventListener("cancel", () => act({op: "seen"}));
    document.body.append(d); d.showModal();
  }

  // ---- Listening, and stopping it, on every device at once
  function listening() {
    const b = $("navListen"), l = all(), can = S.voice && S.voice.wake_available, stopped = !!doors().stopped, on = can && l.some((d) => d.on && d.v && (d.bot ? d.v.wake_word : d.v.wake));
    b.hidden = !can || !stopped && !on; b.classList.toggle("off", stopped); b.lastChild.textContent = stopped ? "Not Listening · Start" : "Listening · Stop";
    b.title = stopped ? "Nothing is listening for its wake word. Press to start again." : "Stops every bot and Companion listening for its wake word. You can still press or hold to talk.";
  }
  $("navListen").onclick = () => act({op: "listen", on: !!doors().stopped});
})();
