// The sign-in screen (login.rs): first this browser shows it's yours (a ticket from the icon, or a code from the bot), then
// who you are, with a PIN if that profile has one.
"use strict";
const $ = (id) => document.getElementById(id), KEEP = "deskbudaiPass";
const COLOURS = {p: "#8f7df2", g: "#4cc38a", o: "#e0a13a", r: "#ee7a9b", b: "#4aa8e8", y: "#e6cf4a"};
let theme = ""; try { theme = localStorage.getItem("ui.theme") || ""; } catch (e) {}
const dark = matchMedia("(prefers-color-scheme: dark)"), paint = () => { document.documentElement.dataset.mode = theme || (dark.matches ? "dark" : "light"); };
paint(); dark.onchange = paint;
const say = (t) => { $("err").textContent = t || ""; };
let pass = localStorage.getItem(KEEP) || "", me = null, coding = "";   // coding: "door" or "pin", what the code is for
const show = (id) => { for (const x of ["door", "pick", "pin", "new", "wait"]) $(x).hidden = x !== id; if (id !== "door" && id !== "pin") $("form").hidden = true; };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function ask(path, body) {
  let r;
  try { r = await fetch(path, {method: body ? "POST" : "GET", headers: {...(body && {"Content-Type": "application/json", "X-Deskbot": "1"}), ...(pass && {"X-Deskbot-Pass": pass})}, body: body && JSON.stringify(body)}); }
  catch (e) { throw Object.assign(new Error("DeskBudai isn't answering: try again in a few seconds"), {away: true}); }
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw Object.assign(new Error((j.error || "That didn't work").replace(/^./, (c) => c.toUpperCase()) + "."), {status: r.status});
  return j;
}
const app = () => location.replace("/");
function take(j) { pass = j.pass; localStorage.setItem(KEEP, pass); }

/** The door if this browser isn't known, or else the faces. */
async function start() {
  if (!pass) { show("door"); return; }
  let v;
  try { v = await ask("/api/login/who"); }
  catch (e) { if (e.status === 401) { pass = ""; localStorage.removeItem(KEEP); show("door"); } else { say(e.message); setTimeout(() => { say(); start(); }, 2000); } return; }
  if (v.in) return app();
  const box = $("faces"); box.textContent = "";
  for (const p of v.list) {
    const b = document.createElement("button"), f = document.createElement("span"), n = document.createElement("b"), s = document.createElement("small");
    b.type = "button"; f.className = "face"; f.style.setProperty("--c", COLOURS[p.colour] || COLOURS.p); f.append(document.createElement("i"), document.createElement("i"));
    n.textContent = p.name; s.textContent = p.pin ? "PIN" : "No PIN"; b.append(f, n, s); b.onclick = () => choose(p); box.append(b);
  }
  if (v.lost) say("The profiles file was damaged, so any PINs are gone. Choose who you are, then set yours again under Profiles.");
  show("pick");
}
function choose(p) {
  me = p; say(); if (!p.pin) return enter({});
  $("pinFace").style.setProperty("--c", COLOURS[p.colour] || COLOURS.p); $("pinFace").classList.add("shut"); $("hello").textContent = "Hello, " + p.name;
  $("pinIn").value = ""; dots(); $("form").hidden = true; $("boxes").hidden = false; $("pinSay").textContent = "Type your PIN. The eyes open when it's right."; $("forgot").textContent = "Forgotten? Show a Code on My Bot"; $("forgot").disabled = false; show("pin"); $("pinIn").focus();
}
function dots() { const n = $("pinIn").value.length; [...$("boxes").querySelectorAll("span")].forEach((s, i) => { s.className = i < n ? "on" : i === n ? "next" : ""; }); }
async function enter(how) {
  say();
  try {
    const r = await ask("/api/login/as", {id: me.id, ...how});
    $("pinFace").classList.remove("shut");
    // what's half typed belongs to whoever typed it
    try { sessionStorage.clear(); } catch (e) {}
    await sleep(how.pin || how.code ? 450 : 0);
    if (r.again) { waiting("Hello, " + me.name); await back(r.boot); }
    app();
  } catch (e) {
    say(e.message); $("pinIn").value = ""; dots();
    if (e.status === 401) { pass = ""; return start(); }
    $("boxes").classList.remove("no"); void $("boxes").offsetWidth; $("boxes").classList.add("no"); if (!$("boxes").hidden) $("pinIn").focus(); else $("code").select();
  }
}
function waiting(t) { $("waitFace").style.setProperty("--c", COLOURS[me.colour] || COLOURS.p); $("waitSay").textContent = t; show("wait"); }
/** Wait for the bridge to be back on the other profile. */
async function back(was, bot) {
  for (let n = 0; n < 90; n++) {
    await sleep(700);
    try { const v = await ask("/api/login/who"); if (v.boot !== was && (!bot || v.bot)) return true; } catch (e) { if (!e.away) throw e; }
  }
  return false;
}

$("pinIn").oninput = () => { const i = $("pinIn"); i.value = i.value.replace(/\D/g, ""); dots(); if (i.value.length === 4) enter({pin: i.value}); };
$("add").onclick = () => { say(); for (const i of ["newName", "newPin", "newPin2"]) $(i).value = ""; show("new"); $("newName").focus(); };
$("newBack").onclick = () => { say(); start(); };
$("new").onsubmit = async (e) => {
  e.preventDefault(); say(); const pin = $("newPin").value;
  if (pin !== $("newPin2").value) return say("Those two PINs aren't the same.");
  $("newGo").disabled = true;
  try { const name = $("newName").value.trim(), r = await ask("/api/login/add", {name, pin}); me = {id: r.id, name, colour: "g"}; await enter({pin}); }
  catch (x) { say(x.message); }
  $("newGo").disabled = false;
};
$("back").onclick = () => { say(); start(); };
$("forgot").onclick = async () => {
  say(); $("forgot").disabled = true;
  try {
    const r = await ask("/api/login/bot", {id: me.id});
    waiting("Waking " + me.name + "'s Bot");
    const here = await back(r.again ? r.boot : "", true);
    show("pin"); $("forgot").disabled = false;
    if (!here) throw new Error("That bot isn't connected, so there's nowhere to show a code.");
    await ask("/api/login/ask", {pin_of: me.id}); coding = "pin"; code();
    $("boxes").hidden = true; $("pinSay").textContent = "Type the six figures your bot is showing. They stay there for 2 minutes."; $("forgot").textContent = "Show a New Code";
  } catch (e) { show("pin"); $("forgot").disabled = false; say(e.message); }
};
function code() { $("form").hidden = false; $("code").value = ""; $("code").focus(); }
$("open").onclick = async () => { say(); try { await ask("/api/login/open", {}); } catch (e) { say(e.message); } };
$("ask").onclick = async () => { say(); try { await ask("/api/login/ask", {}); coding = "door"; code(); $("ask").textContent = "Show a New Code"; } catch (e) { say(e.message); } };
$("form").onsubmit = async (e) => {
  e.preventDefault(); say();
  if (coding === "pin") return enter({code: $("code").value});
  try { const j = await ask("/api/login", {code: $("code").value, old: pass}); take(j); if (j.in) app(); else start(); }
  catch (x) { say(x.message); $("code").select(); }
};

(async () => {
  // opened from the icon: the address has a ticket in it
  const t = new URLSearchParams(location.search).get("in");
  if (t) {
    history.replaceState(null, "", "/sign-in");
    try { const j = await ask("/api/login", {ticket: t, old: pass}); take(j); if (j.in) return app(); } catch (e) { say(e.message); }
  }
  start();
})();
