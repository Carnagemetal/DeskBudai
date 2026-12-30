# Notification Sounds: a sound for each thing on each device, and sounds of your own, with a stand-in bot that knows about them, one
# with older firmware and a Companion: tools/app-test/run.sh little_sounds.py   (SHOTS=dir saves pictures, MODE=dark for dark ones)
import asyncio, io, json, math, os, struct, threading, time, urllib.error, urllib.request, wave
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; SHOTS = os.environ.get('SHOTS')
def ok(what, x, more=''): print('ok  ' if x else 'FAIL', what, '' if x else more, flush=True)
def get(path, body=None, raw=False):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=body if isinstance(body, bytes) else json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=20); b = r.read(); return r.status, b if raw else json.loads(b or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
def tone(secs, f=600, loud=6000, quiet=0):
    b = io.BytesIO(); w = wave.open(b, 'wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(16000); n = int(16000 * secs)
    w.writeframes(b'\0\0' * int(16000 * quiet) + b''.join(struct.pack('<h', int(loud * math.sin(i * f * 2 * math.pi / 16000))) for i in range(n))); w.close(); return b.getvalue()
def ms(b): w = wave.open(io.BytesIO(b)); return w.getnframes() * 1000 // w.getframerate()
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
class Dev:
    """Like the firmware: it asks for the sounds of your own that it hasn't got, and puts the pieces together."""
    def __init__(s, token, desk=None, new=True):
        s.token, s.desk, s.new, s.got, s.bins, s.clips, s.part, s.up, s.stop = token, desk, new, [], [], {}, {}, False, False
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start()
    async def run(s):
        s.loop = asyncio.get_running_loop()
        while not s.stop:
            try:
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                    s.w = w; await w.send(json.dumps({'t': 'hello', 'name': 'desktop' if s.desk else 'deskbot', 'token': s.token, 'bin': 2, 'more': True, 'all': True, **({'companion': s.desk} if s.desk else {}), **({'snd': True} if s.new else {})}))
                    async for m in w:
                        if not isinstance(m, str): s.bins.append(m); s.piece(m); continue
                        m = json.loads(m); s.got.append(m)
                        if m['t'] == 'hello_ok':
                            await w.send(json.dumps({'t': 'desk_state', 'size': 280, 'on_top': True, 'eye': -1, 'theme': 2, 'volume': 70, 'cues': True} if s.desk else {'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 0, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': '0.10.0' if s.new else '0.9.32', 'saved': True, 'ota': True})); s.up = True
                        need = [m['id']] if m['t'] == 'sound_play' and m['how'] == 20 else [i for h, i in zip(m['how'], m['id']) if h == 20] if m['t'] == 'sounds' else []
                        need = [i for i in dict.fromkeys(need) if i not in s.clips]
                        if need and not s.desk: await w.send(json.dumps({'t': 'sounds_need', 'ids': need}))
            except Exception: pass
            s.up = False; await asyncio.sleep(.3)
    def piece(s, m):
        if m[0] != 9: return
        id, n, at = struct.unpack('<III', m[1:13]); p = s.part.setdefault(id, b'') if at else b''
        assert len(p) == at; p += m[13:]; s.part[id] = p
        if len(p) == n: s.clips[id] = p
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def last(s, t): return ([m for m in s.got if m['t'] == t] or [{}])[-1]
    def how(s, n): m = s.last('sounds'); return m['how'][n] if m else None
    def drop(s): s.up = False; asyncio.run_coroutine_threadsafe(s.w.close(), s.loop)
act = lambda **m: get('/api/sounds', m)
snd = lambda: get('/api/state')[1]['sounds']
dev = lambda id: next(d for d in snd()['devices'] if d['id'] == id)
# as 0.9.33 left it: "Yes?" for listening, "Anything else?" for follow-ups, and a file that isn't in use
for f, s in [('speech', .5), ('followup', 1.1), ('file', 2)]: open(E + 'deskbot_cue_' + f + '.wav', 'wb').write(tone(s))
bot = Dev('test-token-123'); ok('the bot is in', wait(lambda: bot.up and bot.last('sounds')))
ok('what was chosen before is brought over', sorted(o['name'] for o in snd()['own']) == ['My listening sound', '“Anything else?”', '“Yes?”'] and dev('main')['picks']['listening'] == 'own:spoken' and dev('main')['picks']['followup'] == 'own:followup', snd())
ok('and the bot has both', wait(lambda: sorted(len(c) for c in bot.clips.values()) == [16000, 35200]), {k: len(v) for k, v in bot.clips.items()})
ok('the rest as it always was', bot.last('sounds')['how'] == [20, 20, 1, 0, 0, 0, 0, 0, 0, 0], bot.last('sounds'))
r = get('/api/bots', {'op': 'add', 'board': 'waveshare-s3-amoled-2.16', 'room': 'Kitchen', 'name': 'Misato'}); kit = r[1]['list'][1]['id']
old = Dev(next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == kit), new=False); desk = Dev('test-token-123', 'desk'); ray = Dev('test-token-123', 'desk2')
ok('an older bot gets them the way it knows', wait(lambda: old.last('cue').get('sound') == 'custom' and [b for b in old.bins if b[0] == 4 and len(b) == 16001] and [b for b in old.bins if b[0] == 5 and len(b) == 35201]) and not old.last('sounds'), old.last('cue'))
ok('a Companion is told, with how long they are', wait(lambda: desk.last('sounds').get('ms', [0])[:2] == [500, 1100]) and desk.how(4) == 1 and desk.how(9) == 1, desk.last('sounds'))
# one for one device, then for all
act(op='pick', device='main', event='notices', sound='bell'); ok('one device', wait(lambda: bot.how(6) == 4) and desk.how(6) == 0)
act(op='pick', device='all', event='notices', sound='bubble'); ok('all of them', wait(lambda: bot.how(6) == 6 and desk.how(6) == 6))
act(op='pick', device='all', event='listening', sound='marimba'); ok('one the older bot has not got is sent to it', wait(lambda: old.last('cue').get('sound') == 'custom' and len([b for b in old.bins if b[0] == 4][-1]) == 28801), [len(b) for b in old.bins if b[0] == 4])
for bad in [dict(device='nobody', event='sent', sound='beep'), dict(device='main', event='nothing', sound='beep'), dict(device='main', event='sent', sound='applause'), dict(device='main', event='sent', sound='own:../../x'), dict(device='main', event='sent', sound='moo')]: ok('refused ' + bad['sound'], act(op='pick', **bad)[0] == 400)
# a file
d = get('/api/sounds/file?name=kitchen_bell.wav', tone(8, quiet=.5))[1]; ok('a file is read', d.get('ms') == 8500 and d['name'] == 'Kitchen bell' and 480 <= d['from'] <= 500 and d['to'] - d['from'] == 6000 and len(d['bars']) == 120 and d['bars'][0] == 0, d)
ok('not one that is not a sound', get('/api/sounds/file?name=x.mp3', b'hello')[0] == 400 and get('/api/sounds/file?name=x.wav', tone(1, loud=0))[0] == 400)
q = 'draft=%d&from=800&to=6000' % d['draft']; ok('heard first', ms(get('/api/sounds/hear?' + q, raw=True)[1]) == 5200)
peak = lambda b: max(abs(x[0]) for x in struct.iter_unpack('<h', b[44:])); ok('as loud as the others, or as it is', peak(get('/api/sounds/hear?' + q, raw=True)[1]) > 19000 and peak(get('/api/sounds/hear?' + q + '&even=0', raw=True)[1]) <= 6000)
n = len(bot.clips); act(op='try', device='main', draft=d['draft'], **{'from': 800, 'to': 6000}); ok('played on the bot before it is saved', wait(lambda: len(bot.clips) == n + 1 and bot.last('sound_play').get('id') in bot.clips) and len(bot.clips[bot.last('sound_play')['id']]) == 5200 * 32)
r = act(op='try', device=kit, draft=d['draft'], **{'from': 800, 'to': 6000}); ok('an older bot says why it cannot', r[0] == 400 and 'firmware' in r[1]['error'], r)
ok('not longer than 6 s', act(op='save', name='Long', draft=d['draft'], **{'from': 0, 'to': 7000})[0] == 400)
bell = act(op='save', name='Kitchen bell', draft=d['draft'], **{'from': 800, 'to': 6000})[1]['id']; ok('saved', any(o == {'id': bell, 'name': 'Kitchen bell', 'ms': 5200} for o in snd()['own']) and os.path.exists(E + 'deskbot_sounds/' + bell + '.wav'))
ok('a long one is for alarms only', act(op='pick', device='main', event='hello', sound='own:' + bell)[0] == 400 and act(op='pick', device='main', event='timers', sound='own:' + bell)[0] == 200)
ok('the bot has it already: it tried it', wait(lambda: bot.how(5) == 20) and bot.last('sounds')['id'][5] in bot.clips)
w = act(op='words', text='Dinner is ready')[1]; ok('made from words', w.get('ms') == 1500 and w['name'] == '“Dinner is ready”', w); ok('not in a voice that is not here', act(op='words', text='Hi', voice='../x.onnx')[0] == 400)
get('/api/bots', {'op': 'find', 'id': 'main'}); ok('a notice is not an alarm', wait(lambda: bot.last('beep') == {'t': 'beep', 'kind': 'done'}))
act(op='play', device='main', event='timers'); ok('what is chosen, on the bot', wait(lambda: bot.last('sound_play').get('how') == 20 and bot.last('sound_play')['slot'] == 5))
bot.drop(); bot.clips.clear(); bot.got.clear(); ok('it all comes again after a restart', wait(lambda: len(bot.clips) == 2 and bot.up), len(bot.clips))
ok('only what it was given is sent', (bot.say(t='sounds_need', ids=[1, 2, 'x', -4]), time.sleep(.5), len(bot.clips))[2] == 2)
with sync_playwright() as p:
    b = p.chromium.launch(); c = b.new_context(viewport={'width': 1500, 'height': 1150}, device_scale_factor=1, color_scheme=os.environ.get('MODE', 'light')); g = c.new_page(); errs = []
    g.on('pageerror', lambda e: errs.append(str(e))); g.on('dialog', lambda d: d.accept()); g.goto(A); g.wait_for_function('window.S && S.sounds || typeof S !== "undefined" && S'); time.sleep(.8)
    shot = lambda n: SHOTS and g.screenshot(path=f'{SHOTS}/{n} ({os.environ.get("MODE", "light")}).png')
    tab = lambda: g.evaluate('() => { showSection("voice"); subTab("voice", 3); }')
    g.evaluate("() => { const s = AudioBufferSourceNode.prototype.start; AudioBufferSourceNode.prototype.start = function (...a) { window.__secs = this.buffer.duration; return s.apply(this, a); }; }")
    tab(); time.sleep(.6); tiles = g.locator('.ls-tile'); ok('a tile for each device, and all', tiles.count() == 5, tiles.all_inner_texts()); ok('ten things', g.locator('.ls-row').count() == 10)
    ok('one heading', g.locator('#s-voice h1:visible').count() == 1); shot('1 Notification Sounds')
    row = lambda t: g.locator('.ls-row', has_text=t); says = lambda t: row(t).locator('.ls-pick span').inner_text()
    ok('the first bot to begin with', says('Timers and Alarms') == 'Kitchen bell' and says('Hello') == 'Usual' and says('Sent') == 'No Sound')
    tiles.nth(0).click(); ok('where they differ', says('Timers and Alarms') == 'Mixed' and says('Follow-up') == '“Anything else?”' and row('Timers').locator('.ls-play').last.is_disabled()); tiles.nth(1).click()
    row('Timers').locator('.ls-pick').click(); time.sleep(.3); shot('2 Choosing a Sound'); m = g.locator('.ls-menu'); ok('the list', [m.locator('[role=menuitemradio]').nth(i).inner_text() for i in range(6)] == ['Usual', 'Beep', 'Chime', 'Soft Bell', 'Marimba', 'Bubble'] and m.locator('[aria-checked=true]').inner_text() == 'Kitchen bell')
    m.get_by_label('Hear Soft Bell here').click(); ok('heard here, three times over for an alarm', wait(lambda: g.evaluate('window.__secs') == 3.5, 4) or g.evaluate('window.__secs'), g.evaluate('window.__secs'))
    ok('it stays open for another', m.is_visible()); g.keyboard.press('Escape'); ok('Escape closes it', m.count() == 0 and g.evaluate('document.activeElement.dataset.k') == 'picktimers')
    row('Reminders').locator('.ls-pick').click(); ok('too long for this one', m.locator('[role=menuitemradio]', has_text='Kitchen bell').is_disabled()); g.keyboard.press('Home'); g.keyboard.press('ArrowDown'); g.keyboard.press('Enter'); ok('by keyboard', wait(lambda: bot.how(6) == 2) and wait(lambda: says('Reminders') == 'Beep'))
    row('Celebrations').locator('.ls-pick').click(); m.get_by_text('Applause', exact=True).click(); ok('applause', wait(lambda: bot.how(8) == 10))
    g.set_input_files('#lsFile', {'name': 'robot-whistle.wav', 'mimeType': 'audio/wav', 'buffer': tone(4, 900)}); dlg = g.locator('.ls-dlg'); dlg.wait_for(); time.sleep(.3); shot('3 Add a Sound'); ok('its name', dlg.get_by_label('Name').input_value() == 'Robot whistle')
    h = dlg.get_by_label('End', exact=True); x, y = h.bounding_box()['x'] + 12, h.bounding_box()['y'] + 30; wv = dlg.locator('.ls-wave').bounding_box(); g.mouse.move(x, y); g.mouse.down(); g.mouse.move(wv['x'] + wv['width'] * .35, y, steps=6); g.mouse.up(); ok('dragged', 'Keeping 1.4 s' in dlg.inner_text(), dlg.inner_text()); h.press('ArrowRight'); ok('nudged', h.get_attribute('aria-valuenow') in ('1449', '1450', '1451'), h.get_attribute('aria-valuenow'))
    dlg.get_by_text('Play Here').click(); ok('hear it first', wait(lambda: 1.4 < g.evaluate('window.__secs') < 1.5, 4)); dlg.get_by_text('Play on').click(); wait(lambda: len(bot.last('sound_play')) and any(len(c) // 32 in (1449, 1450, 1451) for c in bot.clips.values())); ok('and on the bot', any(len(c) // 32 in (1449, 1450, 1451) for c in bot.clips.values()))
    dlg.get_by_label('Name').fill('Kitchen Bell'); dlg.get_by_text('Save Sound').click(); ok('not the same name twice', wait(lambda: 'already' in dlg.locator('.err').inner_text())); dlg.get_by_label('Name').fill('Robot whistle'); dlg.get_by_text('Save Sound').click(); ok('it is in the list', wait(lambda: g.locator('.ls-own', has_text='Robot whistle').count() == 1))
    row('Hello').locator('.ls-pick').click(); m.get_by_role('menuitemradio', name='Robot whistle').click(); ok('chosen', wait(lambda: bot.how(4) == 20)); time.sleep(.4); ok('where it is used', 'Hello on ' in g.locator('.ls-own', has_text='Robot whistle').inner_text()); g.locator('.ls-yours').scroll_into_view_if_needed(); shot('4 Your Sounds')
    g.get_by_text('Make From Words').click(); dlg = g.locator('.ls-dlg'); dlg.get_by_label('Words to say').fill('Tea time'); shot('5 Make From Words'); dlg.get_by_text('Make It').click(); ok('words', wait(lambda: g.locator('.ls-dlg .ls-wave').count() == 1)); dlg = g.locator('.ls-dlg').last; dlg.get_by_text('Save Sound').click(); ok('saved with its words', wait(lambda: g.locator('.ls-own', has_text='“Tea time”').count() == 1))
    r2 = g.locator('.ls-own', has_text='Robot whistle'); r2.get_by_text('Rename').click(); g.locator('.ls-own input').fill('Droid'); g.keyboard.press('Enter'); ok('renamed', wait(lambda: says('Hello') == 'Droid')); g.locator('.ls-own', has_text='Droid').get_by_text('Delete').click(); ok('deleted: back to the usual one', wait(lambda: says('Hello') == 'Usual' and bot.how(4) == 0))
    ok('fits a narrow window', (g.set_viewport_size({'width': 760, 'height': 900}), time.sleep(.5), g.evaluate('() => { const b = document.getElementById("lsBox"); const r = b.getBoundingClientRect().right + 1; return [...b.querySelectorAll("*")].filter(e => e.getClientRects().length && e.getBoundingClientRect().right > r).map(e => e.tagName + "." + e.className + " " + e.textContent.slice(0, 30)); }'))[2] == [], g.evaluate('() => { const b = document.getElementById("lsBox"), r = b.getBoundingClientRect().right + 1; return [...b.querySelectorAll("*")].filter(e => e.getClientRects().length && e.getBoundingClientRect().right > r).map(e => e.tagName + "." + e.className + " " + e.textContent.slice(0, 30)); }')); shot('6 Narrow')
    ok('no errors on the page', not errs, errs); b.close()
