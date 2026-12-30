// Ready-made buttons for well-known programs, from the keys each one comes with. They're added to LIB (app.js) as
// a drop-down each. The first six of each make its page. "name|icon|keys|what it does"

const PROGRAMS = [
  ["Photoshop", "photoshop", `
Undo|restart|ctrl+z|Takes back the last step.
Smaller Brush|vol-|[|Makes the brush smaller.
Bigger Brush|vol+|]|Makes the brush bigger.
New Layer|new|ctrl+shift+n|Adds a layer, and asks for its name.
Free Transform|swap|ctrl+t|Resize, turn or stretch the layer.
Save|clip|ctrl+s|Saves the file.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Brush|look|b|The brush tool.
Eraser|look|e|The eraser.
Move|right|v|The move tool.
Healing Brush|fix|j|The spot healing brush.
Clone Stamp|clip|s|The clone stamp.
Crop|snip|c|The crop tool.
Swap Colours|swap|x|Swaps the front and back colours.
Duplicate Layer|new|ctrl+j|Copies the layer, or what's selected, to a new one.
Merge Down|folder|ctrl+e|Joins the layer to the one below.
Deselect|stop|ctrl+d|Lets go of the selection.
Invert|dark|ctrl+i|Turns the layer, or a mask, inside out.
Levels|sum|ctrl+l|Opens Levels.
Curves|sum|ctrl+m|Opens Curves.
Hue and Saturation|look|ctrl+u|Opens Hue/Saturation.
Camera Raw|look|ctrl+shift+a|Opens the Camera Raw filter.
Fit on Screen|screen|ctrl+0|Shows the whole picture.
Export As|web|ctrl+alt+shift+w|Opens Export As.`],
  ["Lightroom Classic", "lightroom.exe", `
Previous Photo|prev|left|The photo before.
Next Photo|next|right|The photo after.
Pick|heart|p|Flags the photo as a pick.
Reject|stop|x|Flags the photo as rejected.
Copy Settings|clip|ctrl+shift+c|Copies the photo's edits.
Paste Settings|clip|ctrl+shift+v|Puts the copied edits on this photo.
Library Grid|desk|g|All the photos at once.
Develop|look|d|The Develop module.
Loupe|search|e|One photo, large.
Compare|swap|c|Two photos side by side.
Remove Flag|info|u|Takes the flag off.
5 Stars|heart|5|Gives the photo five stars.
3 Stars|heart|3|Gives the photo three stars.
No Stars|info|0|Takes the stars off.
Before and After|swap|\\|The photo without your edits, and back (in Develop).
Auto Tone|fix|ctrl+u|Lightroom's own idea of the right tone.
Crop|snip|r|Crop and straighten.
Black and White|dark|v|Black and white on or off.
Undo|restart|ctrl+z|Takes back the last step.
Reset|restart|ctrl+shift+r|Takes off all the photo's edits.
Edit in Photoshop|web|ctrl+e|Opens the photo in Photoshop.
Export|web|ctrl+shift+e|Opens Export.
Full Screen|screen|f|The photo alone on the screen.`],
  ["Premiere Pro", "adobe premiere", `
Play / Pause|play|space|Plays or stops.
Cut|snip|ctrl+k|Cuts the clips on the chosen tracks at the playhead.
Ripple Delete|power|shift+delete|Deletes the clip and closes the gap.
Mark In|left|i|Sets the in point.
Mark Out|right|o|Sets the out point.
Undo|restart|ctrl+z|Takes back the last step.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Cut All Tracks|snip|ctrl+shift+k|Cuts every track at the playhead.
Trim Start|left|q|Cuts off the clip before the playhead and closes the gap.
Trim End|right|w|Cuts off the clip after the playhead and closes the gap.
Clear In and Out|stop|ctrl+shift+x|Takes the in and out points off.
Add Marker|info|m|A marker at the playhead.
Video Transition|swap|ctrl+d|Adds your usual video transition.
Audio Transition|audio|ctrl+shift+d|Adds your usual audio transition.
Snap|clip|s|Snapping on or off.
Selection Tool|look|v|The ordinary pointer.
Razor Tool|snip|c|The razor.
Fit Sequence|screen|\\|Shows the whole sequence, and back.
Render Preview|play|enter|Renders the in to out range for smooth playback.
Import|folder|ctrl+i|Opens Import.
Export|web|ctrl+m|Goes to Export.
Save|clip|ctrl+s|Saves the project.`],
  ["After Effects", "afterfx", `
Preview|play|space|Plays the composition.
Split Layer|snip|ctrl+shift+d|Cuts the layer in two at the time you're at.
Easy Ease|fix|f9|Smooths the chosen keyframes.
Pre-compose|folder|ctrl+shift+c|Puts the chosen layers in a composition of their own.
Show Keyframes|info|u|Shows what's animated on the layer.
Undo|restart|ctrl+z|Takes back the last step.
Redo|swap|ctrl+shift+z|Puts back what you undid.
New Composition|new|ctrl+n|Makes a composition.
New Solid|new|ctrl+y|Makes a solid layer.
Duplicate|clip|ctrl+d|Copies the layer.
Work Area Start|left|b|Starts the work area here.
Work Area End|right|n|Ends the work area here.
Position|right|p|Shows the layer's position.
Scale|swap|s|Shows its scale.
Rotation|restart|r|Shows its rotation.
Opacity|dark|t|Shows its opacity.
Render Queue|web|ctrl+m|Adds the composition to the render queue.
Save|clip|ctrl+s|Saves the project.`],
  ["DaVinci Resolve", "resolve.exe", `
Play / Pause|play|space|Plays or stops.
Cut|snip|ctrl+b|Cuts the clips at the playhead.
Ripple Delete|power|shift+backspace|Deletes the clip and closes the gap.
Mark In|left|i|Sets the in point.
Mark Out|right|o|Sets the out point.
Undo|restart|ctrl+z|Takes back the last step.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Add Marker|info|m|A marker at the playhead.
Transition|swap|ctrl+t|Adds your usual transition.
Snap|clip|n|Snapping on or off.
Clip Off / On|dark|d|Switches the clip off, or on again.
Selection Tool|look|a|The ordinary pointer.
Blade Tool|snip|b|The blade.
Trim Tool|swap|t|Trim edit mode.
Media Page|folder|shift+2|The Media page.
Cut Page|snip|shift+3|The Cut page.
Edit Page|desk|shift+4|The Edit page.
Fusion Page|ai|shift+5|The Fusion page.
Colour Page|look|shift+6|The Color page.
Fairlight Page|audio|shift+7|The Fairlight page.
Deliver Page|web|shift+8|The Deliver page, for rendering.
Save|clip|ctrl+s|Saves the project.`],
  ["Cubase", "cubase", `
Play / Stop|play|space|Plays or stops.
Record|mic|num*|Starts or stops recording.
Loop|repeat|num/|The cycle between the locators, on or off.
Back to Start|prev|num.|Goes to the start of the project.
Add Marker|info|insert|A marker where the cursor is.
Undo|restart|ctrl+z|Takes back the last step.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Stop|stop|num0|Stops; again goes back to where you started.
Previous Marker|left|shift+b|Goes to the marker before.
Next Marker|right|shift+n|Goes to the marker after.
Metronome|timer|c|The click, on or off.
Locators to Selection|swap|p|Puts the locators around what's selected.
Mute|mute|m|Mutes the chosen track.
Solo|audio|s|Solos the chosen track.
Quantise|fix|q|Lines the chosen notes up with the beat.
Split at Cursor|snip|alt+x|Cuts the chosen events at the cursor.
Duplicate|clip|ctrl+d|Copies the event and puts it straight after.
Mixer|sum|f3|Opens the MixConsole.
Instruments|music|f11|Opens the VST Instruments window.
Zoom In|vol+|h|A closer look.
Zoom Out|vol-|g|A wider look.
Save|clip|ctrl+s|Saves the project.
Save New Version|new|ctrl+alt+s|Saves as the next numbered version.`],
  ["Ableton Live", "ableton live", `
Play / Stop|play|space|Plays or stops.
Record|mic|f9|Starts recording.
Loop|repeat|ctrl+l|Loops what's selected.
Undo|restart|ctrl+z|Takes back the last step.
Duplicate|clip|ctrl+d|Copies what's selected.
Session / Arrangement|swap|tab|Switches between the two views.
Redo|swap|ctrl+y|Puts back what you undid.
Split|snip|ctrl+e|Cuts the clip.
Consolidate|folder|ctrl+j|Joins what's selected into one clip.
Quantise|fix|ctrl+u|Lines the notes up with the beat.
New Audio Track|audio|ctrl+t|Adds an audio track.
New MIDI Track|music|ctrl+shift+t|Adds a MIDI track.
New MIDI Clip|new|ctrl+shift+m|Adds an empty MIDI clip.
Export|web|ctrl+shift+r|Opens Export Audio/Video.
Save|clip|ctrl+s|Saves the set.`],
  ["FL Studio", "fl64", `
Play / Stop|play|space|Plays or stops.
Record|mic|r|Gets recording ready, or not.
Pattern / Song|swap|l|Switches between playing the pattern and the song.
Playlist|desk|f5|The playlist.
Piano Roll|music|f7|The piano roll.
Mixer|sum|f9|The mixer.
Channel Rack|tasks|f6|The channel rack.
Plugin Picker|search|f8|The plugin picker.
Undo|restart|ctrl+z|Takes back the last step, or puts it back.
Export WAV|web|ctrl+r|Renders the song to a WAV file.
Save New Version|new|ctrl+n|Saves as the next numbered version.
Save|clip|ctrl+s|Saves the project.`],
  ["Illustrator", "illustrator", `
Undo|restart|ctrl+z|Takes back the last step.
Selection Tool|look|v|The ordinary pointer.
Pen|fix|p|The pen.
Group|folder|ctrl+g|Groups what's selected.
Bring to Front|screen|ctrl+shift+]|Puts it in front of everything.
Save|clip|ctrl+s|Saves the file.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Send to Back|desk|ctrl+shift+[|Puts it behind everything.
Ungroup|folder|ctrl+shift+g|Takes the group apart.
Type|lang|t|The type tool.
Join|clip|ctrl+j|Joins two ends of a path.
Clipping Mask|dark|ctrl+7|Makes a clipping mask.
Create Outlines|lang|ctrl+shift+o|Turns text into shapes.
Outline View|look|ctrl+y|Shows only the outlines, and back.
Lock|lock|ctrl+2|Locks what's selected.
Fit Artboard|screen|ctrl+0|Shows the whole artboard.
Export for Screens|web|ctrl+alt+e|Opens Export for Screens.`],
  ["Blender", "blender", `
Play Animation|play|space|Plays or stops the animation.
Edit Mode|swap|tab|Switches between Object and Edit mode.
Camera View|look|num0|Looks through the camera.
Undo|restart|ctrl+z|Takes back the last step.
Render Image|screen|f12|Renders this frame.
Save|clip|ctrl+s|Saves the file.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Front View|desk|num1|Looks from the front.
Right View|right|num3|Looks from the right.
Top View|desk|num7|Looks from above.
Frame Selected|search|num.|Brings what's selected into view.
Extrude|new|e|Extrudes (in Edit mode).
Duplicate|clip|shift+d|Copies what's selected.
Search|search|f3|Finds any command.
Render Animation|web|ctrl+f12|Renders the whole animation.`, "Most of these act on the view under the mouse, so leave it over the 3D view."],
  ["Figma", "figma.exe", `
Undo|restart|ctrl+z|Takes back the last step.
Frame|screen|f|The frame tool.
Text|lang|t|The text tool.
Auto Layout|tasks|shift+a|Adds auto layout to what's selected.
Create Component|ai|ctrl+alt+k|Makes a component.
Present|play|ctrl+alt+enter|Plays the prototype.
Redo|swap|ctrl+shift+z|Puts back what you undid.
Rectangle|stop|r|The rectangle tool.
Comment|info|c|Leave a comment.
Group|folder|ctrl+g|Groups what's selected.
Zoom to Fit|search|shift+1|Shows everything.
Copy as PNG|clip|ctrl+shift+c|Copies what's selected as a picture.
Export|web|ctrl+shift+e|Opens Export.
Hide Interface|dark|ctrl+\\|Hides the panels, and shows them again.`],
  ["VS Code", "code.exe", `
Command Palette|search|ctrl+shift+p|Finds any command.
Open File|folder|ctrl+p|Finds a file by name.
Run|play|f5|Starts, or goes on, debugging.
Stop|stop|shift+f5|Stops debugging.
Panel|tasks|ctrl+j|Shows or hides the terminal and problems.
Format|fix|shift+alt+f|Tidies the file.
Breakpoint|bug|f9|A breakpoint on this line, on or off.
Step Over|next|f10|Goes on to the next line.
Comment|info|ctrl+/|Turns the lines into a comment, and back.
Find in Files|search|ctrl+shift+f|Searches the whole project.
Side Bar|left|ctrl+b|Shows or hides the side bar.
Source Control|swap|ctrl+shift+g|Shows your changes.
Rename|fix|f2|Renames it everywhere.
Go to Definition|right|f12|Goes to where it's defined.
Undo|restart|ctrl+z|Takes back the last step.
Save|clip|ctrl+s|Saves the file.`],
  ["Word", "winword", `
Bold|lang|ctrl+b|Bold on or off.
Heading 1|sum|ctrl+alt+1|Makes the line a heading.
Bullets|tasks|ctrl+shift+l|Makes the line a bullet point.
Comment|info|ctrl+alt+m|Adds a comment.
Spelling|fix|f7|Checks the spelling.
Save|clip|ctrl+s|Saves the document.
Italic|lang|ctrl+i|Italic on or off.
Heading 2|sum|ctrl+alt+2|Makes the line a smaller heading.
Track Changes|look|ctrl+shift+e|Track changes on or off.
Find|search|ctrl+f|Finds a word.
Replace|swap|ctrl+h|Finds and replaces.
Link|web|ctrl+k|Adds a link.
Word Count|info|ctrl+shift+g|Shows the word count.
Undo|restart|ctrl+z|Takes back the last step.
Save As|new|f12|Saves under another name.
Print|web|ctrl+p|Opens Print.`],
  ["Excel", "excel", `
Sum|sum|alt+=|Adds up the numbers above.
Filter|look|ctrl+shift+l|Filter buttons on or off.
Make a Table|tasks|ctrl+t|Turns the cells into a table.
Flash Fill|fix|ctrl+e|Fills the column from your example.
Format Cells|gear|ctrl+1|Opens Format Cells.
Save|clip|ctrl+s|Saves the workbook.
Edit Cell|fix|f2|Edits the cell.
Lock Reference|lock|f4|Adds the $ signs to a reference, or repeats the last step.
Fill Down|clip|ctrl+d|Copies the cell above down.
Insert|new|ctrl+numplus|Adds cells, rows or columns.
Delete|power|ctrl+numminus|Takes cells, rows or columns out.
Today's Date|timer|ctrl+;|Puts in today's date.
Chart|sum|alt+f1|Makes a chart from what's selected.
Recalculate|restart|f9|Works everything out again.
Find|search|ctrl+f|Finds something.
Undo|restart|ctrl+z|Takes back the last step.`],
  ["PowerPoint", "powerpnt", `
Next Slide|next|right|The slide after.
Previous Slide|prev|left|The slide before.
Black Screen|dark|b|Blanks the screen while you present, and back.
Start|play|f5|Starts the show from the first slide.
Start Here|play|shift+f5|Starts the show from this slide.
End Show|stop|esc|Ends the show.
Laser Pointer|look|ctrl+l|The laser pointer while you present.
New Slide|new|ctrl+m|Adds a slide.
Duplicate|clip|ctrl+d|Copies the slide or shape.
Group|folder|ctrl+g|Groups what's selected.
Undo|restart|ctrl+z|Takes back the last step.
Save|clip|ctrl+s|Saves the presentation.`],
  ["Outlook", "outlook,olk", `
New Email|new|ctrl+n|Starts an email.
Reply|left|ctrl+r|Replies.
Reply All|swap|ctrl+shift+r|Replies to everyone.
Send|right|ctrl+enter|Sends the email you're writing.
Mail|clip|ctrl+1|Your mail.
Calendar|timer|ctrl+2|Your calendar.
Forward|next|ctrl+f|Forwards the email.
Search|search|ctrl+e|Finds an email.`],
  ["Zoom", "zoom.exe", `
Mute|mic|alt+a|Mutes or unmutes you.
Video|look|alt+v|Your camera on or off.
Share Screen|screen|alt+s|Starts or stops sharing.
Raise Hand|info|alt+y|Raises or lowers your hand.
Chat|emoji|alt+h|Shows or hides the chat.
Leave|power|alt+q|Leaves, or ends, the meeting.
People|ai|alt+u|Shows or hides who's there.
Record|mic|alt+r|Starts or stops recording on this PC.
Gallery View|desk|alt+f2|Everyone at once.
Speaker View|audio|alt+f1|Whoever is speaking, large.
Full Screen|screen|alt+f|Full screen on or off.`],
  ["Web Browser", "chrome.exe,msedge.exe,firefox.exe,brave.exe,opera.exe,vivaldi.exe", `
Back|left|alt+left|The page before.
Forward|right|alt+right|The page after.
Refresh|restart|f5|Loads the page again.
New Tab|new|ctrl+t|Opens a tab.
Close Tab|stop|ctrl+w|Closes the tab.
Reopen Tab|swap|ctrl+shift+t|Brings back the last tab you closed.
Next Tab|next|ctrl+tab|The tab to the right.
Previous Tab|prev|ctrl+shift+tab|The tab to the left.
Address Bar|search|ctrl+l|Ready for you to type an address.
Bookmark|heart|ctrl+d|Bookmarks the page.
Downloads|folder|ctrl+j|Your downloads.
History|timer|ctrl+h|Where you've been.
Zoom In|vol+|ctrl+numplus|Makes the page bigger.
Zoom Out|vol-|ctrl+numminus|Makes the page smaller.
Full Screen|screen|f11|Full screen on or off.`, "Works in Chrome, Edge, Firefox, Brave, Opera and Vivaldi."],
];

const OBS_CMDS = [["record", "Start or stop recording"], ["pause", "Pause or go on recording"], ["stream", "Go live, or end the stream"], ["scene", "Switch to a scene"], ["mic", "Mute or unmute the microphone in OBS"],
  ["camera", "Virtual camera on or off"], ["replay", "Save the replay buffer"], ["status", "Show whether it's recording or live"]];
const NAS_CMDS = [["status", "Show pools, drives and alerts"], ["open", "Open TrueNAS in the browser"]];
const DAY_CMDS = [["summary", "Sum up my day"], ["next", "What's next in my calendar"], ["weather", "The weather"], ["reminders", "My reminders"], ["done", "Tick off the next reminder"]];
const OBS_SETUP = "Needs OBS connected on the Integrations page.", NAS_SETUP = "Needs TrueNAS set up on the Integrations page.", DAY_SETUP = "Set up under Organiser, Daily Planner.";
const OBS_BTN = (cmd, more) => ({type: "obs", cmd, ...more}), DAY_BTN = (cmd) => ({type: "day", cmd});

(() => {
  // the features of DeskBudai's own go before the timers
  LIB.splice(LIB.findIndex((x) => x[0] === "Timers"), 0,
    ["Daily Planner", [
      ["My day", "sum", DAY_BTN("summary"), "The weather, what's in your calendar and your reminders, in a few sentences. " + DAY_SETUP],
      ["What's next", "timer", DAY_BTN("next"), "The next thing in your calendar. " + DAY_SETUP],
      ["Weather", "info", DAY_BTN("weather"), "The weather now and today's high, low and chance of rain. Choose your town under Weather on the Integrations page."],
      ["Reminders", "tasks", DAY_BTN("reminders"), "Your reminders. Add them by voice: \"remind me to call Mum at five\"."],
      ["Tick off a reminder", "tasks", DAY_BTN("done"), "Ticks off your next reminder, and celebrates if that's on under Celebrations."],
      ["Celebrate", "heart", {type: "celebrate", sound: "cheer"}, "Confetti, with the sound you choose. For good news, or for finishing anything DeskBudai can't see for itself."],
      ["Focus session", "timer", {type: "focus"}, "Work, a short break, and work again, with the face joining in. Press again to stop. Set the lengths under Organiser, Focus and Breaks."],
    ]],
    ["TrueNAS", [
      ["Server", "info", {type: "truenas", cmd: "status"}, "Whether the pools are healthy, how full they are, the hottest drive, and any alerts. " + NAS_SETUP],
      ["Open TrueNAS", "web", {type: "truenas", cmd: "open"}, "Opens your server's own page in the browser. " + NAS_SETUP],
    ]]);
  const list = PROGRAMS.map(([name, app, text, note]) => [name, text.trim().split("\n").map((l) => {
    const [n, icon, keys, what] = l.split("|");
    return [n, icon, {type: "key", keys, app}, what];
  }), {app, note}]);
  list.splice(6, 0, ["OBS Studio", [
    ["Record", "mic", OBS_BTN("record"), "Starts or stops recording, wherever OBS is. " + OBS_SETUP],
    ["Pause", "stop", OBS_BTN("pause"), "Pauses the recording, or goes on with it. " + OBS_SETUP],
    ["Mic", "mute", OBS_BTN("mic"), "Mutes or unmutes your microphone in OBS. " + OBS_SETUP],
    ["Scene", "screen", OBS_BTN("scene", {scene: ""}), "Switches to a scene: choose it in the button. " + OBS_SETUP],
    ["Save Replay", "restart", OBS_BTN("replay"), "Saves the last moments, when the replay buffer is on in OBS. " + OBS_SETUP],
    ["Go Live", "web", OBS_BTN("stream"), "Starts or ends your stream. Always asks for a second tap. " + OBS_SETUP],
    ["Virtual Camera", "look", OBS_BTN("camera"), "OBS as a webcam for calls, on or off. " + OBS_SETUP],
    ["Status", "info", OBS_BTN("status"), "Whether OBS is recording or live, and for how long. " + OBS_SETUP],
  ], {app: "obs64.exe"}]);
  LIB.push(...list);
})();

/** A page of a program's most used buttons, which comes up by itself while that program is in front. */
function addProgramPage(ci) {
  const [name, items, meta] = LIB[ci];
  if (pages.length >= 12) { alert("There's room for 12 button pages. Delete one first."); return; }
  const have = pages.findIndex((p) => p.title === name);
  if (have >= 0) { btnPage = have; btnSlot = 0; btnPath = []; renderAll(); return; }
  pages.push({title: name, apps: meta.app.split(","), buttons: items.slice(0, 6).map(([label, icon, action]) => ({id: newBtnId(), label, icon, action: JSON.parse(JSON.stringify(action))}))});
  const id = "p" + (pages.length - 1), si = layout.order.indexOf("settings");
  layout.order.splice(si < 0 ? layout.order.length : si, 0, id);
  selRow = id; btnPage = pages.length - 1; btnSlot = 0; btnPath = []; libUndo = null;
  queueSave({pages, layout}, 0); renderAll();
  $("libDone").hidden = false; $("libUndo").hidden = true;
  $("libDoneText").textContent = "Added the " + name + " page. It comes up on the bot by itself while " + name + " is in front.";
}

// ------------------------------------------------------------ the newer integrations ---
const say = (id, text) => { $(id).textContent = text; };
/** Save and say how it went. */
async function saveInto(msg, change, then) {
  say(msg, "Saving…");
  try { await change(); say(msg, ""); await (then ? then() : loadIntegrations()); } catch (e) { say(msg, String(e.message || e)); }
}
/** "Show on the bot" switches for the list pages. */
const BOARD_SW = [["dyPage", "day"], ["wxPage", "weather"], ["nsPage", "nas"]];
function renderBoardSwitches() { for (const [box, id] of BOARD_SW) $(box).checked = layout.order.includes(id); }
for (const [box, id] of BOARD_SW) $(box).onchange = (e) => {
  layout.order = layout.order.filter((x) => x !== id); if (e.target.checked) layout.order.unshift(id);
  queueSave({layout}, 0); renderPages(); renderStart(); drawPreview();
};
function chip(text, title, off) {
  const c = document.createElement("button"); c.className = "chip"; c.title = title; c.textContent = text;
  const x = document.createElement("span"); x.className = "x"; x.textContent = "×"; c.append(x); c.onclick = off; return c;
}
function renderMore() {
  if (!integ) return;
  renderBoardSwitches(); renderFocus();
  const busy = (id) => document.activeElement === $(id);
  // My Day
  const d = integ.day || {}, ev = d.events || [];
  const cals = d.calendars || [], cal = cals.length > 0, bits = [cal && "calendar", (d.reminders || []).length && "reminders"].filter(Boolean);
  pill("dyState", !d.cal_error && bits.length > 0, d.cal_error ? "Check the calendar" : bits.length ? "On: " + bits.join(", ") : "Not set up");
  renderCals(cals); renderDays(); if (window.drawCalendar) loadCalendar();
  pill("calLinksPill", cals.length > 0 && !d.cal_error, d.cal_error ? "Check one" : cals.length ? cals.length + " linked" : "None yet");
  const rn = (d.reminders || []).length; pill("calRemPill", rn > 0, rn ? rn + " to do" : "None");
  $("dyEvents").textContent = d.cal_error ? d.cal_error : cal || ev.length ? (ev.length ? "Coming up: " + ev.slice(0, 3).map((e) => e.title + " (" + e.when + ")").join(", ") + "." : "Nothing in the next week.") : "";
  if (!busy("dyPlace") && !$("dyPlaces").children.length) $("dyPlace").value = d.place || "";
  // Weather
  const wx = d.wx;
  pill("wxState", !!wx, wx ? wx.now + "°, " + wx.text.split(",")[0].toLowerCase() : d.weather_error ? "No answer" : d.place ? "Fetching…" : "Not set up");
  $("dyWeather").textContent = d.weather_error || "";
  $("wxNow").innerHTML = wx ? wxIcon(wx.k, 64) + "<div><b></b><span></span><small></small></div>" : "";
  if (wx) { const w = $("wxNow").querySelector("div"); w.children[0].textContent = wx.now + "° in " + wx.place; w.children[1].textContent = wx.text; w.children[2].textContent = wx.line; }
  $("wxDays").textContent = "";
  for (const y of wx ? wx.days : []) { const c = document.createElement("div"); c.innerHTML = "<span></span>" + wxIcon(y.k, 34) + "<b></b><small></small>"; c.firstChild.textContent = y.n; c.querySelector("b").textContent = y.t + "° / " + y.low + "°"; c.lastChild.textContent = y.rain + "% rain"; $("wxDays").append(c); }
  $("wxRain").checked = d.rain !== false; $("wxFace").checked = !!d.face;
  if (!busy("dyNudge")) $("dyNudge").value = String(d.nudge ?? 10);
  $("dySay").checked = d.say !== false;
  const r = $("dyRem"); r.textContent = "";
  for (const m of d.reminders || []) { const w = document.createElement("span"); w.style.cssText = "display:inline-flex;gap:4px"; const ok = document.createElement("button"); ok.className = "chip"; ok.textContent = "✓"; ok.title = "Done"; ok.setAttribute("aria-label", "Done: " + m.text);
    ok.onclick = async () => { try { say("dyRemMsg", (await api("/api/day/remind", {done: m.id})).text); } catch (e) { say("dyRemMsg", String(e.message || e)); } loadIntegrations(); };
    w.append(ok, chip(m.text + (m.when ? " · " + m.when : ""), "Take it off", async () => { await api("/api/day/remind", {forget: m.id}).catch(() => {}); loadIntegrations(); })); r.append(w); }
  setTimeout(renderGroups, 0);
  // OBS
  const o = integ.obs || {};
  $("obOn").checked = !!o.on; if (!busy("obAddr")) $("obAddr").value = o.addr || "";
  secretState("obPwState", o.has_password);
  pill("obState", o.connected, o.connected ? (o.streaming ? "Live" : o.recording ? "Recording" : "Connected") : o.error ? "Can't connect" : "Off");
  $("obNote").textContent = o.error || (o.connected ? "OBS " + (o.version || "") + ". Scenes: " + (o.scenes || []).join(", ") + "." : "");
  // TrueNAS
  const n = integ.truenas || {};
  if (!busy("nsAddr")) $("nsAddr").value = n.addr || ""; if (!busy("nsUser")) $("nsUser").value = n.user || "";
  secretState("nsKeyState", n.has_key); $("nsTrust").hidden = !n.cert; $("nsOff").hidden = !n.has_key;
  const bad = (n.pools || []).filter((p) => !p.ok).length;
  pill("nsState", n.connected && !bad, n.connected ? (bad ? "A pool needs you" : (n.name || "Connected")) : n.has_key && n.addr ? (n.error ? "Can't connect" : "Connecting…") : "Not set up");
  $("nsNote").textContent = n.error || "";
  const k = $("nsPools"); k.textContent = "";
  const cell = (tag, t) => { const c = document.createElement(tag); c.textContent = t; k.append(c); };
  for (const p of n.pools || []) { cell("span", p.name); cell("div", p.busy || (p.ok ? "Healthy" : p.status)); cell("div", p.used + "% used"); cell("div", p.free + " free"); }
  if (n.hot != null) { cell("span", "Drives"); cell("div", "Hottest " + n.hot + " °C"); cell("div", n.drives + " drives"); cell("div", n.hot_drive || ""); }
  for (const a of n.alerts || []) { cell("span", "Alert"); cell("div", a.text); cell("div", ""); cell("div", ""); }
  // renders
  const w = (integ.render || {}).folders || []; const f = $("rnList"); f.textContent = "";
  pill("rnState", w.length > 0, w.length ? "Watching " + w.length + (w.length === 1 ? " folder" : " folders") : "Off");
  for (const x of w) f.append(chip(x.path + (x.ok ? "" : " (can't be found)"), "Stop watching it", async () => {
    await api("/api/config", {render: {folders: w.filter((y) => y !== x).map((y) => y.path)}}).catch(() => {}); loadIntegrations(); }));
}
const PARTY_SOUNDS = [["applause", "Applause"], ["chime", "Success Chime"], ["cheer", "Crowd Cheer"], ["none", "No Sound"]];
const PARTY_KINDS = [["renders", "Finished renders and exports", "In the folders chosen under Integrations, Render Alerts."],
  ["ai", "Long AI answers and tasks", "Questions asked through DeskBudai, and Claude Code and Codex sessions."],
  ["special", "Birthdays and special days", "From your calendars and your own list. Once each, when you sit down that day."],
  ["done", "Reminders ticked off", "Under Organiser, Calendar, with a button, or \"tick off…\" out loud."],
  ["focus", "Finished focus sessions", "When every round is done."],
  ["timers", "Timers that finish", "After the alarm."],
  ["builds", "GitHub builds that pass", "With Tell Me When Builds Finish on, under GitHub."],
  ["pushed", "Work pushed to GitHub", "To your repository, by you or a Claude thread. At most every 10 minutes."],
  ["merged", "Pull requests merged", "In the same repository."],
  ["released", "Versions released", "In the same repository."]];
function renderParty() {
  const p = S && S.party; if (!p) return;
  $("ptOn").checked = p.on;
  const box = $("ptKinds");
  if (!box.children.length) for (const [k, name, hint] of PARTY_KINDS) {
    const l = document.createElement("div"); l.className = "line"; l.innerHTML = "<div class='what'><b></b><small></small></div><div class='toolbar' style='flex:none'></div>";
    l.querySelector("b").textContent = name; l.querySelector("small").textContent = hint; const at = l.lastChild;
    if (k === "ai") { const t = document.createElement("select"); t.id = "ptSecs"; t.setAttribute("aria-label", "How long the AI worked on it"); for (const [v, n] of [[15, "15 seconds or more"], [30, "30 seconds or more"], [60, "1 minute or more"], [120, "2 minutes or more"], [300, "5 minutes or more"]]) t.append(new Option(n, v));
      t.onchange = () => { S.party.secs = +t.value; queueSave({party: {secs: +t.value}}, 0); }; at.append(t); }
    const s = document.createElement("select"); s.id = "pt_" + k; s.setAttribute("aria-label", name); for (const [v, n] of [...PARTY_SOUNDS, ["off", "Off"]]) s.append(new Option(n, v));
    s.onchange = () => { S.party.choices[k] = s.value; queueSave({party: {choices: {[k]: s.value}}}, 0); renderParty(); if (s.value !== "off") tryParty(s.value); };
    const b = document.createElement("button"); b.className = "btn small"; b.id = "ptTry_" + k; b.textContent = titleCase("Try it"); b.onclick = () => tryParty(s.value); at.append(s, b); box.append(l);
  }
  for (const [k] of PARTY_KINDS) { const s = $("pt_" + k), v = p.choices[k]; if (document.activeElement !== s) s.value = v; s.disabled = !p.on; $("ptTry_" + k).disabled = !p.on || v === "off"; }
  $("ptSecs").disabled = !p.on || p.choices.ai === "off";
  if (document.activeElement !== $("ptSecs")) $("ptSecs").value = String([15, 30, 60, 120, 300].reduce((a, b) => Math.abs(b - p.secs) < Math.abs(a - p.secs) ? b : a));
  if (document.activeElement !== $("ptWords")) $("ptWords").value = p.words; $("ptWords").disabled = !p.on || p.choices.special === "off";
  // what's coming up, to choose from
  const d = (integ && integ.day) || {}, ev = [...new Map((d.events || []).map((e) => [e.title, e])).values()], c = $("ptEvents"); c.textContent = "";
  $("ptEvHint").textContent = ev.length ? "Coming up. Press one to celebrate it whenever it comes round:" : (d.calendars || []).length ? "Nothing coming up in your calendars this week." : "Link a calendar or add an event under Organiser, Calendar, to choose from what's coming up.";
  for (const e of ev) { const named = p.events.some((x) => x.toLowerCase() === e.title.toLowerCase()), b = document.createElement("button"); b.className = "chip"; b.textContent = e.title + " · " + e.when; b.setAttribute("aria-pressed", String(named || e.party));
    b.disabled = !p.on || e.party && !named; b.title = e.party && !named ? "Special already: one of the words, or its whole calendar" : named ? "Stop celebrating it" : "Celebrate it";
    b.onclick = () => { p.events = named ? p.events.filter((x) => x.toLowerCase() !== e.title.toLowerCase()) : [...p.events, e.title]; e.party = !named; queueSave({party: {events: p.events}}, 0); renderParty(); }; c.append(b); }
}
async function tryParty(sound) { try { await api("/api/party", {sound}); $("ptMsg").textContent = ""; } catch (e) { $("ptMsg").textContent = String(e.message || e); } }
$("ptOn").onchange = (e) => { S.party.on = e.target.checked; queueSave({party: {on: e.target.checked}}, 0); renderParty(); if (window.renderHome) renderHome(); };
$("ptWords").onchange = (e) => { S.party.words = e.target.value; queueSave({party: {words: e.target.value}}, 0); setTimeout(loadIntegrations, 800); };
function renderFocus() {
  renderParty();
  renderBreaks();
  renderMcp();
  const f = S && S.focus; if (!f) return;
  pill("fcState", !!f.on, f.on ? f.part + ", round " + f.round : "Ready");
  $("fcGo").textContent = f.on ? "Stop" : "Start a Session";
  $("fcPause").hidden = $("fcSkip").hidden = !f.on; $("fcPause").textContent = f.paused ? "Resume" : "Pause";
  $("fcQuiet").checked = !!f.quiet; $("fcAlarms").checked = !!f.alarms; $("fcAlarms").disabled = !f.quiet; tickFocus(); renderMeeting();
  for (const [id, k] of [["fcWork", "work"], ["fcRest", "rest"], ["fcLong", "long"], ["fcRounds", "rounds"]]) if (document.activeElement !== $(id)) $(id).value = f[k];
}
function tickFocus() {
  const f = S && S.focus, on = !!(f && f.on);
  $("fcTime").hidden = $("fcPart").hidden = !on; if (!on) return;
  const left = Math.max(0, f.paused ? f.left : Math.round(f.ends - Date.now() / 1000));
  $("fcTime").textContent = Math.floor(left / 60) + ":" + String(left % 60).padStart(2, "0");
  $("fcPart").textContent = (f.paused ? "Paused: " : "") + f.part + ", round " + f.round + " of " + f.rounds;
}
setInterval(tickFocus, 1000);
function renderMeeting() {
  const m = S && S.meeting; if (!m) return;
  pill("mtState", m.on, m.on ? "On" + (m.held ? ", " + m.held + " held" : "") : m.auto ? "Ready" : "Off");
  $("mtAuto").checked = m.auto; $("mtHold").checked = m.hold; $("mtWake").checked = m.pause_wake;
  $("mtGo").textContent = m.on ? "Switch It Off" : "Switch It On";
}
for (const [id, k] of [["mtAuto", "auto"], ["mtHold", "hold"], ["mtWake", "pause_wake"]]) $(id).onchange = (e) => { S.meeting[k] = e.target.checked; queueSave({meeting: {[k]: e.target.checked}}, 0); };
$("mtGo").onclick = () => api("/api/meeting", {on: !(S.meeting && S.meeting.on)}).catch(() => {});
$("fcQuiet").onchange = (e) => { S.focus.quiet = e.target.checked; $("fcAlarms").disabled = !e.target.checked; queueSave({focus: {quiet: e.target.checked}}, 0); };
$("fcAlarms").onchange = (e) => { S.focus.alarms = e.target.checked; queueSave({focus: {alarms: e.target.checked}}, 0); };
for (const [id, what] of [["fcPause", "pause"], ["fcSkip", "skip"]]) $(id).onclick = () => api("/api/focus", {do: what}).catch(() => {});
// ---- Tap gestures and holding the screen (Bots, Motion and Touch). A new thing for a tap to do goes here and in src/taps.rs
const TAP_DOES = [["none", "Nothing"], ["next_page", "Next Page"], ["prev_page", "Previous Page"], ["face", "Back to the Face"], ["profile", "Next Profile"], ["nfc", "NFC On (Coming Later)"]];
// (what asks first can't be done by a tap)
const tapCan = (a) => !a.confirm && !["folder", "restart", "shutdown", "screen_ask"].includes(a.type) && !(a.type === "obs" && a.cmd === "stream");
function tapButtons(list, out = []) {
  for (const b of list || []) if (b && b.action) { if (b.action.type === "folder") tapButtons(b.action.buttons, out); else if (tapCan(b.action)) out.push(["button:" + b.id, b.label || "Button"]); }
  return out;
}
function renderTaps() {
  const t = S && S.taps; if (!t) return;
  renderTapTest();
  $("tapOn").checked = t.on; $("tapFirm").value = String(t.firm); $("tapFirm").disabled = !t.on;
  for (const k of ["double", "triple", "hold"]) {
    const sel = $("tap_" + k), groups = [["The Bot", k === "hold" ? [["talk", "Talk to the Bot"], ...TAP_DOES] : TAP_DOES], ...(S.pages || []).map((p) => ["Your Buttons: " + (p.title || "Page"), tapButtons(p.buttons)])];
    sel.disabled = !t.on && k !== "hold";
    if (document.activeElement !== sel) {
      sel.textContent = "";
      for (const [name, list] of groups) if (list.length) { const g = document.createElement("optgroup"); g.label = name; for (const [v, n] of list) { const o = new Option(n, v); o.disabled = v === "nfc"; g.append(o); } sel.append(g); }
      if (![...sel.options].some((o) => o.value === t[k])) sel.append(new Option("Choose Another: That Button Has Gone or Asks First", t[k]));
      sel.value = t[k];
    }
    $("tapWhy_" + k).textContent = k === "hold" && S.links && S.links.on && S.links.send ? "Linked Screens is on, so holding a page opens Send To instead. Change that under Linked Screens." : t[k] === "profile" ? "Skips any profile that asks for its PIN. Each bot belongs to one profile, so this bot disconnects until you change back in the app." : t[k].startsWith("button:") ? "The same as pressing that button." : "";
  }
}
for (const k of ["double", "triple", "hold"]) $("tap_" + k).onchange = (e) => { S.taps[k] = e.target.value; e.target.blur(); queueSave({taps: {[k]: S.taps[k]}}, 0); renderTaps(); };
$("tapOn").onchange = (e) => { S.taps.on = e.target.checked; queueSave({taps: {on: S.taps.on}}, 0); renderTaps(); };
$("tapFirm").onchange = (e) => { S.taps.firm = +e.target.value; queueSave({taps: {firm: S.taps.firm}}, 0); renderTapTest(); };
function tapSeen(n) { $("tapSeen").textContent = "Just felt: " + (n === 3 ? "a triple tap" : "a double tap") + ", at " + new Date().toLocaleTimeString([], {hour: "2-digit", minute: "2-digit", second: "2-digit"}) + "."; }
// the live test: the lines are where FIRM in the firmware's taps.rs has them, on a bar up to 2.5 g
const TT_LINES = {1: 400, 2: 800, 3: 1500}, TT_MOST = 2500;
const TT_ENDS = {double: ["Double tap", "Felt: Double Tap"], triple: ["Triple tap", "Felt: Triple Tap"], soft: ["Soft knock", "Ignored: Too Soft"], one: ["One firm knock", "Ignored: Only One"],
  many: ["Lots of knocks", "Ignored: Too Many"], rough: ["Uneven knocks or movement", "Ignored: Not Clean Taps"], touch: ["Knock with a touch or sound", "Ignored: Screen, Button or Speaker"]};
let ttFall = 0;
function renderTapTest() {
  const t = S && S.taps; if (!t) return;
  $("ttGo").textContent = t.testing ? "Stop Test" : "Start Test"; $("ttGo").classList.toggle("primary", !t.testing); $("ttGo").disabled = !dev && !t.testing;
  $("apTapTest").classList.toggle("on", !!t.testing);
  for (const s of document.querySelectorAll(".tt-bar span")) { s.style.left = TT_LINES[s.dataset.f] / TT_MOST * 100 + "%"; s.classList.toggle("now", +s.dataset.f === t.firm); }
  if (!$("ttList").querySelector(".tt-row")) $("ttList").textContent = !dev ? "Connect the bot to use this." : t.testing ? "Waiting for a tap…" : "";
}
function ttJolt(e) {
  const f = $("ttFill"); clearTimeout(ttFall); f.style.width = Math.min(100, e.mg / TT_MOST * 100) + "%"; ttFall = setTimeout(() => { f.style.width = "0"; }, 1500);
  const [what, how] = TT_ENDS[e.end] || []; if (!what) return;
  const l = $("ttList"), r = document.createElement("div"), a = document.createElement("span"), b = document.createElement("b");
  if (!l.querySelector(".tt-row")) l.textContent = "";
  r.className = "tt-row" + (how.startsWith("Felt") ? " ok" : ""); a.textContent = what + (((S.bots && S.bots.list) || []).length > 1 ? ", on " + e.bot : ""); b.textContent = how; r.append(a, b);
  l.prepend(r); while (l.children.length > 3) l.lastChild.remove();
}
$("ttGo").onclick = async () => {
  const on = !(S.taps && S.taps.testing); if (on) $("ttList").textContent = "";
  try { await api("/api/taps/test", {on}); S.taps.testing = on; renderTapTest(); } catch (e) { $("ttList").textContent = "Couldn't start the test: " + e.message; }
};
// ---- Break reminders, and what Claude Code and Codex are doing
function renderBreaks() {
  const b = (S && S.breaks) || {}, p = (S && S.permit) || {};
  $("brOn").checked = !!b.on; pill("brState", !!b.on, b.on ? "Every " + b.every + " minutes" : "Off");
  for (const [id, k] of [["brEvery", "every"], ["brAway", "away"]]) if (document.activeElement !== $(id)) $(id).value = b[k];
  const t = p.tools || {}, on = [["claude", "Claude Code"], ["codex", "Codex"]].filter(([k]) => t[k] && t[k].set);
  $("pmApp").checked = !!p.app_alert;
  $("pmAppHow").textContent = p.app_access === "refused" ? "Windows won't let DeskBudai see notifications. Allow it in Windows Settings, under Privacy and security, Notifications."
    : p.app_access === "none" ? "This needs Windows." : "The bot says so when the Claude app posts a Windows notification. Only which program posted it is looked at, never what it says.";
  $("pmOn").checked = !!p.on; pill("pmState", on.length > 0, on.length ? on.map((x) => x[1]).join(" and ") : "Not set up");
  for (const [k, name] of [["claude", "Claude Code"], ["codex", "Codex"]]) {
    const x = t[k] || {}, b = $("pm_" + k);
    b.textContent = x.set ? "Remove" : "Set Up"; b.classList.toggle("primary", !x.set); b.disabled = !x.here && !x.set;
    $("pmHow_" + k).textContent = !x.here && !x.set ? name + " isn't on this PC." : x.seen ? "Connected." : !x.set ? "The bot can't see what it's doing yet."
      : k === "codex" ? "Added. Open Codex, type /hooks and trust the new ones: it won't run them until you do." : "Added. It starts with your next " + name + " session.";
  }
}
$("brOn").onchange = (e) => { S.breaks.on = e.target.checked; queueSave({breaks: {on: e.target.checked}}, 0); renderBreaks(); };
for (const [id, k, least, most] of [["brEvery", "every", 10, 240], ["brAway", "away", 1, 60]]) $(id).onchange = (e) => {
  const n = Math.min(most, Math.max(least, Math.round(+e.target.value) || S.breaks[k])); e.target.value = n; S.breaks[k] = n; queueSave({breaks: {[k]: n}}, 0); renderBreaks(); };
$("pmApp").onchange = (e) => { S.permit.app_alert = e.target.checked; queueSave({permit: {app_alert: e.target.checked}}, 0); renderBreaks(); };
$("pmOn").onchange = (e) => { S.permit.on = e.target.checked; queueSave({permit: {on: e.target.checked}}, 0); renderBreaks(); };
async function setHooks(k, on, mend) {
  $("pmBad").hidden = true;
  try { await api("/api/ai/hooks", {tool: k, on, mend}); await load(true); renderBreaks(); }
  catch (e) {
    // (a mark at the end says it can be put right)
    const can = e.message.endsWith(" [mend]"); $("pmMsg").textContent = e.message.replace(/ \[mend\]$/, ""); $("pmBad").hidden = false;
    $("pmMend").hidden = !can; $("pmMend").textContent = on ? "Fix It and Set Up" : "Fix It and Remove"; $("pmMend").onclick = () => setHooks(k, on, true);
  }
}
for (const k of ["claude", "codex"]) $("pm_" + k).onclick = () => setHooks(k, !S.permit.tools[k].set, false);
// ---- Now Playing
function renderMedia() {
  const m = integ && integ.media; if (!m) return;
  const sel = $("npSource"), opt = (v, t) => { const o = document.createElement("option"); o.value = v; o.textContent = t; return o; };
  sel.replaceChildren(opt("auto", "Auto Detect"), ...m.apps.map((a) => opt(a.id, a.name + (a.open ? " (open now)" : "")))); sel.value = m.source;
  const one = (m.apps.find((a) => a.id === m.source) || {}).name;
  $("npHow").textContent = one ? "Only " + one + " is shown. Anything else that plays is left out." : "Whatever is playing is shown. If two things play at once, it stays with the first.";
  pill("npState", !!m.now, m.now ? m.now.app : one || "Auto Detect");
  $("npNow").textContent = m.now ? "On the bot now: " + m.now.song + (m.now.artist ? " - " + m.now.artist : "") : "";
  secretState("vlPwState", m.vlc_password);
  for (const [i, id] of TVS) {
    const t = (m.tv || {})[id] || {}, u = $(i + "User"), names = [...new Set([...(tvUsers[id] || []), t.user].filter(Boolean))];
    fill(i + "Url", t.url);
    secretState(i + "KeyState", t.key); $(i + "Off").hidden = !t.key; $(i + "Who").hidden = !(t.key && t.url);
    if (document.activeElement !== u) { u.replaceChildren(opt("", "Everyone"), ...names.map((n) => opt(n, n))); u.value = t.user || ""; }
    if (t.key && t.url && t.down && !$(i + "Msg").textContent) $(i + "Msg").textContent = "It isn't answering at the moment.";
  }
}
const TVS = [["jf", "jellyfin", "jellyfin_key"], ["px", "plex", "plex_token"]], tvUsers = {};
const tvTest = async (i, id) => { const r = await api("/api/integrations/test", {app: id}); tvUsers[id] = r.users || []; $(i + "Msg").textContent = r.text; };
for (const [i, id, key] of TVS) {
  $(i + "Save").onclick = async () => {
    $(i + "Msg").textContent = "Testing…";
    try { await api("/api/config", {media: {[id + "_url"]: $(i + "Url").value}}); typing.delete(i + "Url"); await saveKey(key, i + "Key"); await tvTest(i, id); } catch (e) { $(i + "Msg").textContent = String(e.message || e); }
    loadIntegrations();
  };
  $(i + "Off").onclick = async () => { try { await api("/api/integrations/key", {id: key, value: ""}); $(i + "Msg").textContent = "Disconnected."; } catch (e) { $(i + "Msg").textContent = String(e.message || e); } loadIntegrations(); };
  // the names are asked for when the list is first opened
  $(i + "User").onfocus = async () => { if (!tvUsers[id]) { tvUsers[id] = []; try { await tvTest(i, id); } catch { delete tvUsers[id]; } const u = $(i + "User"), v = u.value; for (const n of tvUsers[id] || []) if (![...u.options].some((o) => o.value === n)) { const o = document.createElement("option"); o.value = o.textContent = n; u.append(o); } u.value = v; } };
  $(i + "User").onchange = (e) => { integ.media.tv[id].user = e.target.value; queueSave({media: {[id + "_user"]: e.target.value}}, 0); };
}
$("npSource").onchange = (e) => { integ.media.source = e.target.value; queueSave({media: {source: e.target.value}}, 0); renderMedia(); setTimeout(loadIntegrations, 2500); };
$("vlSave").onclick = async () => {
  $("vlMsg").textContent = "Testing…";
  try { await saveKey("vlc_password", "vlPw"); $("vlMsg").textContent = (await api("/api/integrations/test", {app: "vlc", cmd: "test"})).text; } catch (e) { $("vlMsg").textContent = String(e.message || e); }
  loadIntegrations();
};
// ---- My Day
const CAL_FROM = {
  google: ["Google Calendar", "https://calendar.google.com/calendar/r/settings", ["In Google Calendar on a computer, open <b>Settings</b>.", "On the left, under <b>Settings for my calendars</b>, choose the calendar, then <b>Integrate calendar</b>.", "Copy <b>Secret address in iCal format</b>, and paste it below."], "A work or school account may have this switched off. Google's administrators can turn it on."],
  outlook: ["Outlook", "https://outlook.live.com/calendar/", ["In Outlook on the web, open <b>Settings</b>, <b>Calendar</b>, <b>Shared calendars</b>.", "Under <b>Publish a calendar</b>, choose the calendar and <b>Can view all details</b>, and press <b>Publish</b>.", "Copy the <b>ICS</b> link (not the HTML one), and paste it below."], "For Outlook.com, Hotmail and Live, and for Microsoft 365 at work or school if your organisation allows publishing. For a work account, start from outlook.office.com instead."],
  icloud: ["iCloud", "https://www.icloud.com/calendar", ["On an iPhone or iPad: Calendar app, <b>Calendars</b>, the <b>ⓘ</b> beside the calendar. On iCloud.com: the button beside its name.", "Turn on <b>Public Calendar</b>.", "Choose <b>Share Link</b>, <b>Copy</b>, and paste it below. It starts with webcal://."], "Public means anyone with the link can read it. Nobody can find it without the link, and you can turn it off again there."],
  proton: ["Proton Calendar", "https://calendar.proton.me", ["In Proton Calendar on the web, open <b>Settings</b>, <b>All settings</b>, <b>Calendars</b>, and choose the calendar.", "Under <b>Share with anyone</b>, press <b>Create link</b> and choose <b>Full view</b>.", "Copy the link, and paste it below."], "Proton includes this in its paid plans."],
  fastmail: ["Fastmail", "https://app.fastmail.com/", ["In Fastmail, open <b>Settings</b>, <b>Calendars</b>.", "Find the calendar, press <b>Edit & share</b>, and turn on its public link.", "Copy the link, and paste it below."], ""],
  other: ["Another calendar", "", ["In your calendar's settings, look for a link called <b>iCal</b>, <b>ICS</b> or <b>subscribe</b>.", "Copy it, and paste it below."], "Works with any calendar that gives out one of these links: Yahoo, Zoho, Nextcloud, sports fixtures, school terms, bank holidays."],
};
let calKind = "";
function calPick(k) {
  calKind = calKind === k ? "" : k; const c = CAL_FROM[calKind]; $("dyNew").hidden = !c; $("dyCalMsg").textContent = ""; drawCalKinds(); if (!c) return;
  // (the words are ours, from the table above)
  $("dySteps").innerHTML = c[2].map((s, i) => "<li>" + s + (i === 0 && c[1] ? ' <a class="btn small go" href="' + c[1] + '" target="_blank" rel="noopener">Open It</a>' : "") + "</li>").join("");
  $("dyNote").textContent = c[3]; $("dyCal").value = $("dyName").value = "";
}
function drawCalKinds() { const b = $("dyKinds"); b.textContent = ""; for (const [k, c] of Object.entries(CAL_FROM)) { const x = document.createElement("button"); x.className = "chip"; x.textContent = "+ " + c[0]; x.setAttribute("aria-pressed", String(calKind === k)); x.onclick = () => calPick(k); b.append(x); } }
drawCalKinds();
function renderCals(l) {
  const box = $("dyCals"); box.textContent = "";
  for (const c of l) { const e = document.createElement("div"); e.className = "line"; e.innerHTML = "<div class='what'><b></b><small></small></div><div class='toolbar' style='flex:none'><button class='chip'></button><button class='btn small'></button></div>";
    e.querySelector("b").textContent = c.name; const from = (CAL_FROM[c.kind] || CAL_FROM.other)[0];
    e.querySelector("small").textContent = (c.name === from || c.kind === "other" ? "" : from + ": ") + (c.error || (c.events == null ? "reading it…" : c.events + (c.events === 1 ? " event" : " events") + " this week")); if (c.error) e.querySelector("small").style.color = "var(--bad, #b3261e)";
    const [p, x] = e.querySelectorAll("button"); p.textContent = "Celebrate Everything"; p.title = "Confetti for every event in this calendar"; p.setAttribute("aria-pressed", String(!!c.party));
    p.onclick = async () => { await api("/api/day/calendar", {id: c.id, party: !c.party}).catch(() => {}); c.party = !c.party; renderCals(l); setTimeout(loadIntegrations, 2500); };
    x.textContent = "Remove"; x.setAttribute("aria-label", "Remove " + c.name); x.onclick = async () => { await api("/api/day/calendar", {id: c.id}).catch(() => {}); loadIntegrations(); }; box.append(e); }
}
$("dyCancel").onclick = () => calPick(calKind);
$("dySave").onclick = async () => {
  const b = $("dySave"); if (!$("dyCal").value.trim()) { say("dyCalMsg", "Paste the calendar's link first."); return; }
  b.disabled = true; say("dyCalMsg", "Reading it…");
  try { const r = await api("/api/day/calendar", {kind: calKind, name: $("dyName").value, url: $("dyCal").value}); calPick(calKind); say("dyCalMsg", r.text); loadIntegrations(); setTimeout(loadIntegrations, 3000); }
  catch (e) { say("dyCalMsg", String(e.message || e)); } b.disabled = false;
};
function renderDays() {
  const l = (S.party && S.party.days) || [], box = $("spDays"); box.textContent = ""; pill("calDaysPill", l.length > 0, l.length ? l.length + " saved" : "None");
  for (const d of l) box.append(chip(d.name + " · " + new Date(2028, d.month - 1, d.day).toLocaleDateString("en-GB", {day: "numeric", month: "long"}), "Take it off", () => { S.party.days = l.filter((x) => x !== d); queueSave({party: {days: S.party.days}}, 0); renderDays(); setTimeout(loadCalendar, 600); }));
}
$("spAdd").onclick = () => {
  const n = $("spWhat").value.trim(), w = $("spWhen").value.split("-"); if (!n || w.length !== 3) { say("sdMsg", "Give it a name and a date."); return; }
  S.party.days = [...(S.party.days || []), {name: n, month: +w[1], day: +w[2]}].sort((a, b) => a.month - b.month || a.day - b.day);
  queueSave({party: {days: S.party.days}}, 0); $("spWhat").value = $("spWhen").value = ""; say("sdMsg", ""); renderDays(); setTimeout(loadCalendar, 600);
};
$("dyFind").onclick = async () => {
  const box = $("dyPlaces"); box.textContent = "";
  try {
    const r = await api("/api/day/places", {name: $("dyPlace").value});
    if (!r.places.length) $("dyWeather").textContent = "No place by that name. Try the nearest town.";
    for (const p of r.places) { const b = document.createElement("button"); b.className = "chip"; b.textContent = p.label;
      b.onclick = async () => { box.textContent = ""; $("dyPlace").value = p.name; await api("/api/config", {day: {place: p.name, lat: p.lat, lon: p.lon}}); setTimeout(loadIntegrations, 1500); }; box.append(b); }
  } catch (e) { $("dyWeather").textContent = String(e.message || e); }
};
$("dyPlace").onkeydown = (e) => { if (e.key === "Enter") $("dyFind").onclick(); };
$("dyNudge").onchange = (e) => queueSave({day: {nudge: +e.target.value}}, 0);
for (const [id, k] of [["wxRain", "rain"], ["wxFace", "face"]]) $(id).onchange = (e) => queueSave({day: {[k]: e.target.checked}}, 0);
$("dySay").onchange = (e) => queueSave({day: {say: e.target.checked}}, 0);
$("dyAdd").onclick = async () => {
  try { const r = await api("/api/day/remind", {text: $("dyWhat").value, at: $("dyWhen").value}); $("dyWhat").value = $("dyWhen").value = ""; say("dyRemMsg", r.text); loadIntegrations(); }
  catch (e) { say("dyRemMsg", String(e.message || e)); }
};
$("dyWhat").onkeydown = (e) => { if (e.key === "Enter") $("dyAdd").onclick(); };
$("dyBrief").onclick = () => { subTab("calendar", 7); $("s-calendar").closest("main").scrollTop = 0; };
// ---- focus
$("fcGo").onclick = () => api("/api/focus", {do: S && S.focus && S.focus.on ? "stop" : "start"}).catch(() => {});
for (const [id, k] of [["fcWork", "work"], ["fcRest", "rest"], ["fcLong", "long"], ["fcRounds", "rounds"]]) $(id).onchange = (e) => queueSave({focus: {[k]: Math.max(1, Math.round(+e.target.value || 1))}}, 0);
// ---- OBS
$("obOn").onchange = (e) => saveInto("obMsg", () => api("/api/config", {obs: {on: e.target.checked}}));
$("obSave").onclick = () => saveInto("obMsg", async () => { await saveKey("obs_password", "obPw"); await api("/api/config", {obs: {on: true, addr: $("obAddr").value}}); });
// ---- TrueNAS
const nasLater = async () => { say("nsMsg", "Connecting…"); await new Promise((r) => setTimeout(r, 3000)); await loadIntegrations(); say("nsMsg", ""); };
$("nsSave").onclick = () => saveInto("nsMsg", async () => { await api("/api/config", {truenas: {addr: $("nsAddr").value, user: $("nsUser").value}}); await saveKey("truenas_key", "nsKey"); }, nasLater);
$("nsTrust").onclick = () => saveInto("nsMsg", () => api("/api/config", {truenas: {cert: ""}}), nasLater);
$("nsOff").onclick = () => saveInto("nsMsg", () => api("/api/integrations/key", {id: "truenas_key", value: ""}), nasLater);
// ---- renders
$("rnAdd").onclick = () => saveInto("rnMsg", async () => { say("rnMsg", "Choose the folder in the window that opened."); await api("/api/render/pick", {}); });

/** The weather as a picture: 0 sun, 1 sun and cloud, 2 cloud, 3 rain, 4 snow, 5 thunder, 6 fog, 7 a clear night. */
function wxIcon(k, size) {
  const sun = (x, y, r) => `<g stroke="#e8a50c" stroke-width="${r / 3.2}" stroke-linecap="round">` + [0, 1, 2, 3, 4, 5, 6, 7].map((i) => { const a = i * Math.PI / 4, c = Math.cos(a), s = Math.sin(a); return `<path d="M${(x + c * r * 1.5).toFixed(1)} ${(y + s * r * 1.5).toFixed(1)}L${(x + c * r * 1.95).toFixed(1)} ${(y + s * r * 1.95).toFixed(1)}"/>`; }).join("") + `</g><circle cx="${x}" cy="${y}" r="${r}" fill="#ffb629"/>`;
  const cloud = (dy) => `<path transform="translate(0 ${dy})" fill="var(--wx, #b9bdca)" d="M10 26a6 6 0 0 1-.6-12A8.6 8.6 0 0 1 26 13.4 6.4 6.4 0 0 1 25.6 26z"/>`;
  const drops = '<g stroke="#4f93e6" stroke-width="2.6" stroke-linecap="round"><path d="M12 25.5l-1.6 5M18.5 25.5l-1.6 5M25 25.5l-1.6 5"/></g>';
  const art = {0: sun(18, 18, 7.5), 1: sun(24, 12, 5.2) + cloud(3), 2: cloud(0), 3: cloud(-4) + drops, 4: cloud(-4) + '<g fill="var(--wx, #b9bdca)"><circle cx="11" cy="27" r="1.9"/><circle cx="18" cy="31" r="1.9"/><circle cx="25" cy="27" r="1.9"/></g>',
    5: cloud(-4) + '<path fill="#ffb629" d="M19.5 21l-6 7.6h4L16 35l7-8.4h-4.2z"/>', 6: '<g stroke="var(--wx, #b9bdca)" stroke-width="3" stroke-linecap="round"><path d="M9 11h18M6 17h22M9 23h21M12 29h12"/></g>',
    7: '<path fill="#e9d9a0" d="M22 7a11.5 11.5 0 1 0 7.5 17A10 10 0 0 1 22 7z"/>'}[k] || cloud(0);
  return `<svg width="${size}" height="${size}" viewBox="0 0 36 36" aria-hidden="true">${art}</svg>`;
}
const WX_IMG = {};
function drawWeatherPv(x) {
  const w = (integ && integ.day && integ.day.wx) || {place: "Weather", now: 6, k: 3, text: "Light rain, dry by 14:00", line: "9° / 2° today, 60% chance of rain", days: [["Wed", 3, 8], ["Thu", 1, 7], ["Fri", 0, 5], ["Sat", 4, 2], ["Sun", 2, 6]].map(([n, k, t]) => ({n, k, t}))};
  const icon = (k, cx, cy, s) => { let i = WX_IMG[k]; if (!i) { i = WX_IMG[k] = new Image(); i.onload = () => drawPreview(); i.src = "data:image/svg+xml," + encodeURIComponent(wxIcon(k, 200).replace("<svg", '<svg xmlns="http://www.w3.org/2000/svg"').replaceAll("var(--wx, #b9bdca)", "#c5c9d6")); } if (i.complete && i.naturalWidth) x.drawImage(i, cx - s / 2, cy - s / 2, s, s); };
  txt(x, w.place, 240, 88, TITLE, C.fg); icon(w.k, 170, 168, 108);
  x.font = F(700, 74); x.fillStyle = C.fg; x.textAlign = "left"; x.textBaseline = "middle"; x.fillText(w.now + "°", 236, 170); x.textAlign = "center";
  txt(x, w.text, 240, 246, F(400, 23), C.fg); txt(x, w.line, 240, 278, SMALL, C.dim);
  w.days.forEach((d, i) => { const cx = 240 + (2 * i - (w.days.length - 1)) * 33; txt(x, d.n, cx, 326, SMALL, C.dim); icon(d.k, cx, 360, 40); txt(x, d.t + "°", cx + 2, 398, SMALL, C.fg); });
}
/** Each group of integrations says how many in it are on. */
function renderGroups() {
  for (const g of document.querySelectorAll("details.igd")) {
    const all = [...g.querySelectorAll(".integ-body > details.integ > summary > .pill")], on = all.filter((p) => p.classList.contains("ok")).length, p = g.querySelector(":scope > summary > .pill");
    if (!p) continue; // Maintenance has no count
    p.textContent = on + " of " + all.length + " on"; p.className = "pill" + (on ? " ok" : "");
  }
}

/** The bot's Task Groups page: what they're called there. */
function drawGroupsPv(x) {
  txt(x, "Task Groups", 240, 84, TITLE, C.fg);
  [["Coding", "3 and this bot"], ["Writing", "2"], ["Cooking", "1 and this bot"]].forEach(([n, of], i) => {
    const y = 119 + i * 76; x.fillStyle = C.btn; x.beginPath(); x.roundRect(46, y, 388, 66, 24); x.fill();
    x.textBaseline = "middle"; x.textAlign = "left"; x.font = F(700, 25); x.fillStyle = C.fg; x.fillText(n, 70, y + 34); x.textAlign = "right"; x.font = SMALL; x.fillStyle = C.dim; x.fillText(of, 410, y + 34);
  });
}
/** The bot's list pages in the preview, with what they really say when there's something. */
function drawBoardPv(x, id) {
  const nas = id === "nas", n = (integ && integ.truenas) || {}, d = (integ && integ.day) || {}, ev = d.events || [];
  let rows, title = nas ? (n.name || "Server") : "Daily Planner";
  if (id === "notes") [title, rows] = notesRows();
  else if (nas) {
    rows = (n.pools || []).slice(0, 3).map((p) => [p.name, p.busy || (p.ok ? "Healthy" : p.status), p.free + " free", p.used, p.ok ? C.green : C.red]);
    if (!rows.length) rows = [["tank", "Healthy", "6.1 TB free", 62, C.green]];
    rows.push(["Drives", "Hottest " + (n.hot ?? 41) + " °C", (n.drives ?? 5) + " drives"], ["Alerts", (n.alerts || [])[0] ? n.alerts[0].text : "None", ""]);
  } else {
    rows = [[new Date().toLocaleDateString("en-GB", {weekday: "long", day: "numeric", month: "long"}), d.weather || "6°, cloudy", ""]];
    rows.push(...(ev.length ? ev.slice(0, 2).map((e, i) => [i ? "Then" : "Next", e.title, e.when]) : [["Next", "Team stand-up", "in 12 min"], ["Then", "Design review", "14:00"]]));
    rows.push(["Reminder", (d.reminders || [])[0] ? d.reminders[0].text : "Post the parcel", ""]);
  }
  txt(x, title, 240, 84, TITLE, C.fg);
  const cutTo = (t, w) => { t = String(t); while (t.length > 1 && x.measureText(t).width > w) t = t.slice(0, -2) + "…"; return t; };
  rows.slice(0, 5).forEach(([name, v, side, pct, col], i) => {
    const y = 146 + i * (rows.length > 4 ? 62 : 68); x.fillStyle = col || C.accent; x.fillRect(58, y - 20, 4, 40);
    x.textBaseline = "middle"; x.font = SMALL; x.fillStyle = C.dim; x.textAlign = "right"; x.fillText(side, 406, y - 12);
    const room = 320 - x.measureText(side).width; x.textAlign = "left"; x.fillText(cutTo(name, room), 74, y - 12);
    x.font = F(400, 23); x.fillStyle = C.fg; x.fillText(cutTo(v, pct == null ? 332 : 190), 74, y + 13);
    if (pct != null) { x.fillStyle = C.faint; x.beginPath(); x.roundRect(280, y + 9, 126, 8, 4); x.fill(); x.fillStyle = col; x.beginPath(); x.roundRect(280, y + 9, Math.max(8, 1.26 * pct), 8, 4); x.fill(); }
  });
}
