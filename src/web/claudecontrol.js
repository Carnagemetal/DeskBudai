// DeskBudai app: Claude Control, under AI and Usage: Claude Code and the Claude app each added with one press or by hand, tested,
// and taken out again (src/mcp_add.rs). Runs before subtabs.js.
(() => {
  const el = elKids;
  const btn = (text, f, cls) => { const b = el("button", "btn small " + (cls || ""), text); b.type = "button"; b.onclick = f; return b; };
  const b = (t) => el("b", "", t), at = $("inMcp"), code = el("div", "card"), app = el("div", "card"), both = el("div", "card"), said = {code: null, app: null, both: null}, own = {}, busy = {};
  at.append(code, app, both);
  const steps = (l) => el("ol", "aisteps", ...l.map((x) => { const i = el("li"); i.append(el("div", "", ...x)); return i; }));
  const cmd = (text, name) => { const c = btn("Copy", async () => { try { await navigator.clipboard.writeText(text); c.textContent = "Copied"; } catch { c.textContent = "Press Ctrl+C"; getSelection().selectAllChildren(c.previousElementSibling); } setTimeout(() => (c.textContent = "Copy"), 1500); }); c.setAttribute("aria-label", "Copy " + name); return el("div", "cmd", el("code", "", text), c); };
  const when = (t) => { const d = new Date(t * 1000), day = d.toDateString() === new Date().toDateString() ? "today" : "on " + d.toLocaleDateString("en-GB", {day: "numeric", month: "long"}); return "Last used " + day + " at " + d.toLocaleTimeString("en-GB", {hour: "2-digit", minute: "2-digit"}) + ". "; };
  async function press(op, who, box, words) {
    if (busy[box]) return; busy[box] = op; said[box] = null; draw();
    try { const r = await api("/api/mcp/set", {op, who}); said[box] = [true, r.said ? "It Works" : words[0], r.said ? r.said.replace(/([^.!?])$/, "$1.") : words[1]]; if (op !== "test") own[box] = false; }
    catch (e) { said[box] = [false, "That Didn’t Work", e.message.replace(/^./, (c) => c.toUpperCase()).replace(/([^.!?])$/, "$1.")]; }
    busy[box] = ""; await load(true); draw();
  }
  const note = (k) => { if (!said[k]) return null; const n = el("div", "ainote " + (said[k][0] ? "ok" : "warn"), b(said[k][1]), el("div", "", said[k][2])); n.setAttribute("role", "status"); return n; };
  const lead = (name, st, hint) => [el("div", "mch", el("h2", "", name), el("span", "pill" + (st === "yes" ? " ok" : ""), st === "yes" ? "Added" : st === "old" ? "Needs Adding Again" : "Not Added")), el("p", "hint", hint)];
  function one(card, k, name, hint, m) {
    const x = m.in[k], add = btn(busy[k] === "add" ? "Adding…" : x.added === "old" ? "Add It Again" : "Add It for Me", () => press("add", k, k, k === "code" ? ["Added", "Any Claude Code window that’s open now needs opening again."] : ["Added", "Now quit Claude from its icon by the clock, open it again and ask: “Say hello on my bot.”"]), "primary");
    const mine = btn(own[k] ? "Hide the Steps" : "I’ll Do It Myself", () => { own[k] = !own[k]; draw(); }), out = btn(busy[k] === "remove" ? "Removing…" : "Remove from " + name, () => press("remove", k, k, ["Removed", k === "code" ? "Start Claude Code again for it to notice." : "Quit Claude from its icon by the clock and open it again for it to notice."]), "danger"), test = btn(busy[k] === "test" ? "Testing…" : "Test It", () => press("test", k, k, []));
    mine.setAttribute("aria-expanded", String(!!own[k])); add.disabled = !m.on || !x.here || !!busy[k]; test.disabled = !m.on || !!busy[k]; out.disabled = !!busy[k];
    const all = [...lead(name, x.added, hint)];
    if (x.added === "yes" && !said[k]) all.push(el("div", "ainote " + (m.on ? "ok" : "warn"), b(m.on ? "It’s Ready" : "Switched Off"), el("div", "", !m.on ? "Claude can’t reach the bot until you switch it on above." : (x.used ? when(x.used) : "Not used since DeskBudai started. ") + (k === "code" ? "Any Claude Code window that was open before needs opening again." : "If Claude was open when you added it, quit it from its icon by the clock and open it again."))));
    if (x.added === "old") all.push(el("div", "ainote warn", b("It Points Somewhere Else"), el("div", "", "It was added for a DeskBudai in another folder, or in only one of Claude’s settings files. Add It Again puts that right.")));
    if (x.added === "no" && !x.here) all.push(el("p", "hint", k === "code" ? "Claude Code isn’t on this PC, or DeskBudai can’t find it." : "The Claude app isn’t on this PC, or hasn’t been opened yet."));
    if (x.added === "no" && x.here && !own[k]) all.push(steps(k === "code" ? [["Press ", b("Add It for Me"), ". DeskBudai uses Claude Code’s own command to add itself to its list."], ["Open Claude Code again and ask: ", b("“Say hello on my bot.”")]]
      : [["Press ", b("Add It for Me"), ". DeskBudai adds one entry to the Claude app’s settings file, and keeps a copy of the file as it was."], ["Quit Claude: right-click its icon by the clock and choose ", b("Quit"), ". Closing the window isn’t enough."], ["Open Claude again and ask: ", b("“Say hello on my bot.”")]]));
    if (own[k]) all.push(...(k === "code" ? [steps([["Open a terminal: press Start, type ", b("PowerShell"), " and press Enter."], ["Paste this and press Enter. It says “Added”.", cmd(m.claude_code, "the command")], ["Start Claude Code again and type ", b("/mcp"), ". “deskbudai” should be in the list."]]), b("To Take It Out Again"), steps([["Paste this and press Enter.", cmd("claude mcp remove deskbudai --scope user", "the command that removes it")], ["Start Claude Code again."]])]
      : [steps([["In Claude, open ", b("Settings"), ", ", b("Developer"), ", then press ", b("Edit Config"), ". It shows a file called claude_desktop_config.json: open it in Notepad. (On some PCs Claude reads another copy of it. If this doesn’t work, Add It for Me looks in all the places.)"], ["If the file is empty, paste all of this. If it has other servers in it, add only the “deskbudai” part, with a comma after the one before it.", cmd(m.claude_app, "the settings")], ["Save it, ", b("Quit"), " Claude from its icon by the clock, and open it again."]]), b("To Take It Out Again"), steps([["Open the same file, delete the “deskbudai” part and the comma that joined it on, and save."], ["Quit Claude and open it again."]])]));
    all.push(note(k)); if (!m.on && x.added === "no") all.push(el("p", "hint", "Switch on Let Claude Use the Bot first."));
    all.push(el("div", "toolbar", ...(x.added === "yes" ? [test, out] : x.added === "old" ? [add, out] : [add, mine])));
    if (x.added !== "no") all.push(el("details", "mcwhat", el("summary", "", "What Remove Does"), el("p", "hint", "Takes “deskbudai” out of " + (k === "code" ? "Claude Code’s list" : "the Claude app’s settings file") + " and nothing else. You can add it again at any time." + (k === "code" ? "" : " The copy kept from the last change is deleted. The first copy, claude_desktop_config.json.before-deskbudai, stays beside the file. It can hold keys for your other tools, so delete it once you don’t need it."))));
    card.replaceChildren(...all.filter(Boolean));
  }
  let shape = "";
  function draw() {
    const m = S && S.mcp; if (!m || !m.in) return;
    $("mcOn").checked = m.on;
    // (only when something has changed, so nothing is lost from under the mouse or the keys)
    const s = JSON.stringify([m, said, own, busy]); if (s === shape) return; shape = s;
    const had = at.contains(document.activeElement) ? document.activeElement.textContent : "", open = [...at.querySelectorAll(".mcwhat")].map((d) => d.open);
    one(code, "code", "Claude Code", "For Claude in a terminal, or in your code editor.", m); one(app, "app", "Claude App", "For the Claude app on this PC.", m);
    const any = m.on || m.in.code.added !== "no" || m.in.app.added !== "no", all = btn(busy.both ? "Removing…" : "Remove from Both", () => press("remove", "both", "both", ["All Undone", "Claude can’t reach the bot any more. Start Claude Code and the Claude app again for them to notice."]), "danger"); all.disabled = !any || !!busy.both;
    const l = el("div", "line", el("div", "what", b("Undo Everything"), el("small", "", "Takes DeskBudai out of both, throws away its key and switches this off.")), all); l.style.cssText = "border-top:0;padding:0"; both.replaceChildren(...[l, note("both")].filter(Boolean));
    [...at.querySelectorAll(".mcwhat")].forEach((d, i) => { d.open = !!open[i]; });
    const same = had && [...at.querySelectorAll("button")].find((x) => x.textContent === had); if (same) same.focus();
  }
  $("mcOn").onchange = async (e) => { const on = e.target.checked; for (const k in said) said[k] = null; try { await api("/api/mcp/on", {on}); } catch (x) { said.both = [false, "That Didn’t Work", x.message]; } finally { await load(true); draw(); } };
  window.renderMcp = draw; draw();
})();
