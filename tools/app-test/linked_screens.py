# Linked Screens: pages that go from one screen to another, with stand-in bots and a Companion (SHOTS=dir saves pictures, MODE=dark for dark ones)
import asyncio, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'
def ok(what, x): print('ok  ' if x else 'FAIL', what, flush=True); return x
def get(path, body=None):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
class Screen:
    """A bot, or the Companion (no key of its own)."""
    def __init__(s, token=None, links=True, who=None):
        s.who = who
        s.token, s.got, s.up, s.stop, s.links = token, [], False, False, links
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); wait(lambda: s.up)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        while not s.stop:
            try:
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                    s.w = w; more = {'links': True} if s.links else {}
                    await w.send(json.dumps({'t': 'hello', 'name': 'deskbot' if s.token else 'desktop', 'token': s.token or 'test-token-123', 'bin': 2, 'more': True, **more, **({'companion': s.who} if s.who else {})}))
                    async for m in w:
                        if not isinstance(m, str): continue
                        m = json.loads(m); s.got.append(m)
                        if m['t'] == 'hello_ok':
                            s.up = True
                            await w.send(json.dumps({'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 2, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': '0.9.32', 'saved': True, 'ota': True, 'board': WS, 'parts': {'screen': True, 'touch': True, 'mic': True, 'speaker': True, 'motion': True, 'power': True}} if s.token else {'t': 'desk_state', 'size': 280, 'edge': True, 'on_top': True, 'eye': -1, 'theme': 2, 'volume': 70, 'anim': {'on': True, 'speed': 100}}))
            except Exception: pass
            s.up = False; await asyncio.sleep(.3)
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
    def last(s, t): return (s.of(t) or [{}])[-1]
    def ask(s, q): s.got.clear(); s.say(t='ask', text=q); wait(lambda: any(not m['on'] for m in s.of('busy')), 25); return s.last('reply').get('text', '') or s.last('error').get('text', '')
    def move(s, page, to, **m): [x.got.clear() for x in every]; s.say(t='move', page=page, to=to, **m)
    def drop(s): asyncio.run_coroutine_threadsafe(s.w.close(), s.loop)
WS = 'waveshare-s3-amoled-2.16'; bots = lambda **m: get('/api/bots', m); save = lambda **c: get('/api/config', c); links = lambda **m: save(links=m)
every = []; desk = Screen('test-token-123')
kit = bots(op='add', board=WS, room='Kitchen', name='Pebble')[1]['list'][1]['id']; lr = bots(op='add', board=WS, room='Living Room', name='Dot')[1]['list'][2]['id']
key = lambda i: next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == i)
bots(op='set', id='main', room='Desk'); kitchen, living, pc = Screen(key(kit)), Screen(key(lr)), Screen(); every += [desk, kitchen, living, pc]
timer = lambda n, l: {'id': n, 'label': l, 'icon': 'timer', 'action': {'type': 'timer', 'minutes': 5}}
save(pages=[{'title': 'Work', 'buttons': [timer('w1', 'Focus')]}], bot_pages={kit: {'own_pages': True}}); r = save(bot_pages={kit: {'pages': [{'title': 'Cooking', 'buttons': [timer('m1', 'Eggs')]}]}}); assert r[0] == 200, r
way = lambda s: (s.last('links').get('left'), s.last('links').get('right'), s.last('links').get('hold'), [t[0] for t in s.last('links').get('to', [])])
# ---- off, then who is beside whom
ok('off to start with', get('/api/state')[1]['links']['on'] is False and all(way(s) == (False, False, False, []) for s in every) or print([way(s) for s in every]))
desk.move('stats', kit); time.sleep(.5); ok('and nothing goes', not kitchen.of('guest'))
ok('only screens there are', links(row=['nobody'])[0] == 400)
links(on=True, row=['main', kit, 'desk'])
ok('each is told what is beside it', wait(lambda: way(desk)[:2] == (False, True) and way(kitchen)[:2] == (True, True) and way(living)[:2] == (False, False) and way(pc)[:2] == (True, False)))
ok('and where it can send to', set(way(desk)[3]) == {kit, lr, 'desk'} and ['desk', 'This PC', 'Companion'] in desk.last('links')['to'] and [kit, 'Kitchen', 'On your right'] in desk.last('links')['to'] and [lr, 'Living Room', 'Dot'] in desk.last('links')['to'] or print(desk.last('links')))
# ---- by a swipe, with the timer
desk.move('stats', 'right', timer={'left': 200, 'total': 300, 'label': 'Pasta'})
ok('swiped to the right', wait(lambda: kitchen.of('guest')) and kitchen.last('guest') == {'t': 'guest', 'page': 'stats', 'from': '', 'left': True, 'ctl': True, 'timer': {'left': 200, 'total': 300, 'label': 'Pasta'}} or print(kitchen.last('guest'))); time.sleep(.2); ok('without a sound', not kitchen.of('beep'))
desk.move('stats', 'left'); ok('nobody on the left: it stays', wait(lambda: desk.of('error')) and wait(lambda: desk.last('show').get('page') == 'stats') and not any(s.of('guest') for s in every))
kitchen.move('stats', 'back'); ok('back where it belongs', wait(lambda: desk.last('guest').get('page') == 'stats') and desk.last('guest')['from'] == 'Kitchen')
links(timers=False); desk.move('stats', 'right', timer={'left': 200, 'total': 300, 'label': 'Pasta'}); ok('without the timer', wait(lambda: kitchen.of('guest')) and 'timer' not in kitchen.last('guest')); links(timers=True); kitchen.say(t='left')
# ---- by the list: another room, and a bot's own buttons
kitchen.move('p0', lr); ok('its own buttons', wait(lambda: living.of('guest')) and living.last('guest')['own'] == {'title': 'Cooking', 'buttons': living.last('guest')['own']['buttons']} and living.last('guest')['own']['buttons'][0]['id'] == 'guest:m1' and living.last('guest')['from'] == 'Kitchen'); ok('with a chime', wait(lambda: living.last('beep').get('kind') == 'chime'))
def press(s, i): s.got.clear(); s.say(t='press', id=i); wait(lambda: s.of('toast') or s.of('error') or s.of('timer'), 3); return json.dumps(s.got)
ok('they work there', 'unknown' not in press(living, 'guest:m1')); ok('no others do', 'unknown button' in press(living, 'guest:w1') and 'unknown button' in press(living, 'm1') and 'unknown button' in press(desk, 'guest:m1'))
living.got.clear(); living.drop(); ok('there again after it joins again', wait(lambda: living.last('guest').get('page') == 'guest') and wait(lambda: way(living)[3]))
living.move('guest', 'desk'); ok('on to the PC', wait(lambda: pc.of('guest')) and pc.last('guest')['own']['title'] == 'Cooking' and wait(lambda: pc.last('desk_set').get('chat') is True)); ok('and gone from there', 'unknown button' in press(living, 'guest:m1'))
pc.move('guest', 'back'); ok('sent back', wait(lambda: living.last('guest').get('page') == 'guest')); living.move('guest', kit); ok('home: its own page again', wait(lambda: kitchen.last('guest').get('page') == 'p0' and 'own' not in kitchen.last('guest')) or print(kitchen.last('guest')))
desk.move('p0', lr); ok('a shared page is that page', wait(lambda: living.last('guest').get('page') == 'p0')); living.say(t='left')
# ---- what may not go
# (a bot joins again when what it may show changes)
back = lambda: (living.got.clear(), time.sleep(.3), wait(lambda: living.up and lr in way(desk)[3]))
bots(op='set', id=lr, private=False, playing=False); back()
for p in ('music', 'day', 'notes', 'usage', 'code'): desk.move(p, lr); ok(p + ': not allowed there', wait(lambda: 'allowed' in desk.last('error').get('text', '')) and not living.of('guest') or print(desk.got))
bots(op='set', id=lr, private=True, playing=True); back(); desk.move('music', lr); ok('allowed again', wait(lambda: living.last('guest').get('page') == 'music') or print(desk.got, living.got)); living.say(t='left')
for p in ('settings', 'system', 'face', 'p9', 'nonsense'): desk.move(p, kit); ok(p + ' stays', wait(lambda: desk.of('error')) and not kitchen.of('guest'))
desk.move('stats', 'main'); ok('not to itself', wait(lambda: desk.of('error')))
# ---- the note that was open
n = lambda **k: get('/api/notes', k)[1]
a = n(op='add', kind='note')['id']; b = n(op='add', kind='note')['id']; n(op='set', id=a, name='Recipe', body='Fennel', bot=True, bots=['main']); n(op='set', id=b, name='Shopping', body='Lemons', bot=True, bots=[kit]); time.sleep(.4)
note = lambda s: next((json.dumps(m) for m in reversed(s.got) if m.get('id') == 'notes'), ''); ok('a note each', wait(lambda: 'Recipe' in note(desk) and 'Shopping' in note(kitchen)) or print(set(m['t'] for m in desk.got), note(desk)))
desk.move('notes', kit); ok('the one you were reading opens there', wait(lambda: 'Recipe' in note(kitchen))); kitchen.got.clear(); kitchen.say(t='left'); ok('then its own again', wait(lambda: 'Shopping' in note(kitchen)))
links(note=False); desk.move('notes', kit); time.sleep(.6); ok('switched off: its own', kitchen.last('guest').get('page') == 'notes' and 'Recipe' not in note(kitchen)); links(note=True); kitchen.say(t='left')
# ---- the conversation
said = desk.ask('Hello there'); ok('an answer', 'Hello there' in said or print(said)); desk.move('chat', 'desk'); ok('the chat opens on the PC', wait(lambda: pc.of('chat_in')) and pc.last('chat_in')['turns'][-1][0] == 'Hello there' and pc.last('desk_set').get('chat') is True or print(pc.got))
desk.move('chat', kit); ok('its last answer on a bot', wait(lambda: kitchen.of('reply')) and 'Yr Wyddfa' in kitchen.last('reply')['text'] and '[[' not in kitchen.last('reply')['text'])
# ---- by voice
[s.got.clear() for s in every]; r = desk.ask('Move this to the kitchen'); ok('asked for by voice', wait(lambda: desk.last('give').get('to') == kit) and any('Kitchen' in m['text'] for m in desk.of('toast')) or print(desk.got))
desk.move('stats', kit); wait(lambda: kitchen.of('guest')); r = desk.ask('Bring it here'); ok('bring it here', wait(lambda: kitchen.last('give').get('to') == 'main') or print(r)); kitchen.move('stats', 'main'); wait(lambda: desk.of('guest'))
r = desk.ask('Send it back'); ok('send it back', wait(lambda: desk.last('give').get('to') == kit) or print(r)); links(voice=False); desk.ask('Move this to the kitchen'); ok('not when that is off', not desk.of('give')); links(voice=True)
# ---- one goes, one is too old
desk.got.clear(); living.stop = True; living.drop(); ok('one that has gone is not on the list', wait(lambda: desk.of('links') and lr not in way(desk)[3])); every.remove(living); desk.move('stats', lr); ok('nor can be sent to', wait(lambda: "isn't on" in desk.last('error').get('text', '')))
old = Screen(key(lr), links=False); time.sleep(.5); ok('nor one that does not know how', lr not in way(desk)[3] and not old.of('links')); old.stop = True; old.drop(); living = Screen(key(lr)); every.append(living); wait(lambda: lr in way(desk)[3])
kitchen.got.clear(); desk.move('stats', kit); wait(lambda: kitchen.of('guest')); links(on=True, row=['main', kit, 'desk'], apart=[])
# ---- two Companions, each a screen of its own
get('/api/companions', {'op': 'add'}); pc2 = Screen(links=True, who='desk2'); every.append(pc2)
ok('a new one sits beside the first', wait(lambda: way(pc2)[:2] == (True, False) and way(pc)[:2] == (True, True)) or print(way(pc), way(pc2), get('/api/state')[1]['links']['row']))
ok('each is on the list by name', ['desk2', 'Sprout', 'Companion'] not in pc2.last('links')['to'] and any(t[0] == 'desk2' and t[1] == 'Sprout' and t[2] == 'On your right' for t in pc.last('links')['to']) or print(pc.last('links')))
timer2 = {'left': 100, 'total': 300, 'label': 'Pasta'}
pc.move('stats', 'right', timer=timer2); ok('swiped from one Companion to the other', wait(lambda: pc2.of('guest')) and pc2.last('guest')['page'] == 'stats' and pc2.last('guest')['left'] is True and not desk.of('guest') or print(pc2.got))
pc2.move('stats', 'back'); ok('and back', wait(lambda: pc.last('guest').get('page') == 'stats'))
pc.say(t='at', x=1500); pc2.say(t='at', x=200); ok('they change places as their windows do', wait(lambda: get('/api/state')[1]['links']['row'] == ['main', kit, 'desk2', 'desk']) and wait(lambda: way(pc2)[:2] == (True, True) and way(pc)[:2] == (True, False)))
links(follow=False); ok('not when that is off', get('/api/state')[1]['links']['row'] == ['main', kit, 'desk', 'desk2']); links(follow=True)
links(apart=['desk2']); ok('one that keeps to itself is nowhere to go', wait(lambda: way(pc2) == (False, False, False, []) and 'desk2' not in way(pc)[3]) or print(way(pc2), way(pc)))
pc.move('stats', 'desk2'); ok('and nothing is sent to it', wait(lambda: "isn't on" in pc.last('error').get('text', '')) and not pc2.of('guest'))
pc2.move('stats', 'main'); time.sleep(.5); ok('nor from it', not desk.of('guest'))
links(apart=[])
# (a note that is deleted while it visits a Companion; and joined ones, whose chat box is on one that keeps to itself)
c = n(op='add', kind='note')['id']; n(op='set', id=c, name='Secret plan', body='Saffron', bot=True, bots=['main']); n(op='set', id=a, bot=False); wait(lambda: 'Saffron' in note(desk))
desk.move('notes', 'desk2'); ok('a note opens on the second Companion', wait(lambda: 'Saffron' in note(pc2)) or print(note(pc2)))
n(op='delete', id=c); ok('deleted: its words go from there', wait(lambda: note(pc2) and 'Saffron' not in note(pc2) and 'Secret plan' not in note(pc2)) or print(note(pc2)))
pc2.say(t='left'); n(op='set', id=a, bot=True); wait(lambda: 'Recipe' in note(desk))
pc2.say(t='group', do='join', to='desk', col=1, row=0); wait(lambda: get('/api/state')[1]['desktop']['companions'].get('groups')); time.sleep(.5)
desk.move('chat', 'desk2'); ok('joined: the chat opens on the one with the box', wait(lambda: pc.of('chat_in')) or print(desk.got, pc2.got))
links(apart=['desk']); desk.move('chat', 'desk2'); ok('but not if that keeps to itself', wait(lambda: 'keeps to itself' in desk.last('error').get('text', '')) and not pc.of('chat_in') and not pc2.of('chat_in') or print(desk.got))
pc2.move('chat', 'main'); time.sleep(1); ok('nor can one joined to it send their chat on', not desk.of('reply') and not desk.of('chat_in') or print(desk.got))
links(apart=[]); pc2.say(t='group', do='leave'); time.sleep(.5)
pc2.stop = True; pc2.drop(); every.remove(pc2); get('/api/companions', {'op': 'remove', 'id': 'desk2'})
links(on=False); ok('switched off: visitors go', wait(lambda: kitchen.last('guest').get('page') == '') and wait(lambda: all(way(s) == (False, False, False, []) for s in every)))
links(row=['main', 'desk'], apart=[]); bots(op='idle', each=True); [bots(op='idle', id=i, page=p) for i, p in (('main', 'p0'), (kit, 'music'), (lr, 'face'))]; links(row=['main', 'desk'])
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []; pg = br.new_context(viewport={'width': 1211, 'height': 940}, locale='en-GB', color_scheme=os.environ.get('MODE', 'light')).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout
    shot = lambda n, **k: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png', **k)
    row = lambda: get('/api/state')[1]['links']['row']; at = lambda i: pg.locator('.lk-d[data-id="' + i + '"]').bounding_box(); mid = lambda b, f=.5: (b['x'] + b['width'] * f, b['y'] + b['height'] / 2)
    def drag(i, x, y, name=None): a = mid(at(i)); pg.mouse.move(*a); pg.mouse.down(); pg.mouse.move(a[0] + 9, a[1]); pg.mouse.move(x, y, steps=6); w(150); t = pg.locator('.lk-drop').inner_text() if pg.locator('.lk-drop').count() else ''; name and shot(name); pg.mouse.up(); w(700); return t
    pg.goto(A); w(2000); pg.click('nav [data-s=links]'); w(700)
    ok('the tab', pg.is_visible('#btLinks') and not pg.is_visible('#btList') and not pg.is_visible('#btAlerts')); ok('off', pg.locator('.lk-rest.off').count() == 1); shot('1 Off')
    pg.click('#btLinks .card >> nth=0 >> .switch'); ok('switched on', wait(lambda: get('/api/state')[1]['links']['on'])); w(500); ok('two on the desk, two elsewhere', pg.locator('.lk-desk .lk-d').count() == 2 and pg.locator('.lk-else .lk-d').count() == 2); pg.set_viewport_size({'width': 1211, 'height': 1720}); w(400); shot('2 Linked Screens'); pg.set_viewport_size({'width': 1211, 'height': 940}); w(300)
    # lifted, it is the screen itself: the same size, its grip where it was taken, with a dashed place left its size
    a = at(kit); m = mid(a); pg.mouse.move(*m); pg.mouse.down(); pg.mouse.move(m[0] + 8, m[1]); w(300)
    h = at(kit); g = pg.locator('.lk-drop').bounding_box(); ok('lifted as itself', pg.locator('.lk-held').count() == 1 and pg.locator('.lk-held canvas').count() == 1 and abs(mid(h)[0] - m[0] - 8) < 3 and abs(mid(h)[1] - m[1]) < 3 or print(a, h, g))
    pg.mouse.move(m[0] + 200, m[1] - 120, steps=8); w(300); h = at(kit); ok('and follows the mouse', abs(mid(h)[0] - m[0] - 200) < 3 and abs(mid(h)[1] - m[1] + 120) < 3 or print(h))
    pg.keyboard.press('Escape'); pg.mouse.up(); w(600); ok('Escape puts it back', pg.locator('.lk-held, .lk-drop, .lk-home').count() == 0 and row() == ['main', 'desk'])
    pc_at = at('desk'); t = drag(kit, pc_at['x'] + pc_at['width'] + 120, pc_at['y'] + 60, '3 Dragging'); ok('dragged beside the PC', t == 'Drop to Put It Beside the PC' and row() == ['main', 'desk', kit] or print(t, row()))
    a = at('main'); drag(kit, a['x'] + 5, a['y'] + 60); ok('to the front', row() == [kit, 'main', 'desk'] or print(row()))
    e = pg.locator('.lk-else').bounding_box(); drag('main', e['x'] + e['width'] / 2, e['y'] + 20); ok('and down to another room', row() == [kit, 'desk'] or print(row()))
    a = at('desk'); drag('desk', 20, 5); ok('dropped nowhere: as it was', row() == [kit, 'desk'])
    k = lambda i, *l: [(pg.locator('.lk-d[data-id="' + i + '"]').focus() if n == 0 else None, pg.keyboard.press(x), w(500)) for n, x in enumerate(l)]
    k('main', 'ArrowUp', 'ArrowLeft', 'ArrowLeft'); ok('with the arrow keys', row() == ['main', kit, 'desk'] or print(row())); k('desk', 'ArrowDown'); ok('and down', row() == ['main', kit] or print(row()))
    pg.locator('#btLinks [data-k=chat]').locator('..').click(); ok('a switch is saved', wait(lambda: get('/api/state')[1]['links']['chat'] is False))
    pg.set_viewport_size({'width': 700, 'height': 900}); w(400); ok('fits a narrow window', pg.evaluate('document.documentElement.scrollWidth <= innerWidth')); shot('4 Narrow'); pg.set_viewport_size({'width': 1211, 'height': 940}); w(300)
    pg.click('.vw-seg [data-m=basic]'); w(500); ok('not in Basic', not pg.is_visible('#btLinks')); pg.click('nav [data-s=home]'); w(400); ok('Home says it is still on', 'Linked Screens' in pg.inner_text('.vw-note')); pg.click('.vw-seg [data-m=advanced]'); w(300)
    ok('no script errors', not errs or print(errs)); bots(op='remove', id=kit); ok('one that is removed is out of the row', wait(lambda: way(desk)[:2] == (False, False)) and kit not in way(desk)[3]); br.close()
