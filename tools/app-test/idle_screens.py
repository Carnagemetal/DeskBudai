# An idle screen for each bot, and pages of its own, with stand-in bots (SHOTS=dir saves pictures, MODE=dark for dark ones)
from helpers import ok
import asyncio, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'
def get(path, body=None):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
class Bot:
    def __init__(s, token, version='0.9.29', **more):
        s.token, s.got, s.up, s.w, s.stop, s.tries = token, [], False, None, False, 0
        s.set = {'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 0, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': version, 'saved': True, 'ota': True, 'board': 'waveshare-s3-amoled-2.16', 'parts': {'screen': True, 'touch': True, 'mic': True, 'speaker': True, 'motion': True, 'power': True}, **more}
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start()
    async def run(s):
        s.loop = asyncio.get_running_loop()
        while not s.stop:
            try:
                s.tries += 1
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                    await w.send(json.dumps({'t': 'hello', 'name': 'deskbot', 'token': s.token, 'bin': 2})); s.w = w
                    async for m in w:
                        if not isinstance(m, str): s.got.append({'t': 'bin', 'n': len(m)}); continue
                        m = json.loads(m); s.got.append(m)
                        if m['t'] == 'hello_ok': s.up = True; await w.send(json.dumps(s.set)); await w.send(json.dumps({'t': 'sys', 'rssi': s.set.get('rssi', -55), 'cpu': 43, 'ram_pct': 61, 'fps': 59}))
                        if m['t'] == 'set': s.set.update({k: v for k, v in m.items() if k != 't'}); await w.send(json.dumps(s.set))
                        if m['t'] == 'net_set': s.token = m['token']
            except Exception: pass
            s.up = False; await asyncio.sleep(.4)
    def say(s, m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
    def end(s): s.stop = True; asyncio.run_coroutine_threadsafe(s.w.close(), s.loop)
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.1)
    return False
def by(id): return next(b for b in get('/api/bots')[1]['list'] if b['id'] == id)
WS = 'waveshare-s3-amoled-2.16'; desk = Bot('test-token-123'); wait(lambda: desk.up)
last = lambda b, t: (b.of(t) or [{}])[-1]
screen = lambda b: (last(b, 'idle_page').get('page'), last(b, 'idle_page').get('after'))
titles = lambda b: [p['title'] for p in last(b, 'pages').get('pages', [])]
bots = lambda **m: get('/api/bots', m)
ok('one bot stays where it was left', wait(lambda: screen(desk) == ('face', 0)))
kit = bots(op='add', board=WS, room='Kitchen', name='Pebble')[1]['list'][1]['id']; bed = bots(op='add', board=WS, room='Bedroom', name='Nook')[1]['list'][2]['id']
key = lambda i: next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == i)
kitchen, bedroom = Bot(key(kit)), Bot(key(bed)); all3 = [desk, kitchen, bedroom]
ok('with more, the face after a minute', wait(lambda: all(screen(b) == ('face', 60) for b in all3)))
work = lambda n, l='Lock': {'id': n, 'label': l, 'icon': 'lock', 'action': {'type': 'lock'}}
timer = lambda n, l: {'id': n, 'label': l, 'icon': 'timer', 'action': {'type': 'timer', 'minutes': 5}}
save = lambda **c: get('/api/config', c)
r = save(pages=[{'title': 'Media', 'buttons': [timer('m1', 'Tea')]}, {'title': 'Work', 'buttons': [timer('w1', 'Focus')]}], layout={'order': ['stats', 'music', 'p0', 'p1', 'settings'], 'start': 'face'}); ok('two pages', r[0] == 200 or print(r))
bots(op='idle', id=kit, page='p1'); ok('all the same: every bot', wait(lambda: all(screen(b) == ('p1', 60) for b in all3)))
bots(op='idle', each=True); bots(op='idle', id=kit, page='music'); bots(op='idle', id=bed, page='turns', after=300)
ok('each its own', wait(lambda: [screen(b) for b in all3] == [('p1', 60), ('music', 60), ('turns', 300)]))
ok('not one that is not there', bots(op='idle', id=kit, page='p9')[0] == 400 and bots(op='idle', id=kit, page='settings')[0] == 400 and bots(op='idle', id='nobody', page='face')[0] == 400)
bots(op='idle', id='main', page='p1'); save(pages=[{'title': 'Work', 'buttons': [timer('w1', 'Focus')]}, {'title': 'Media', 'buttons': [timer('m1', 'Tea')]}]); ok('it stays with its page when that moves', wait(lambda: screen(desk) == ('p0', 60)))
# pages of its own
save(bot_pages={kit: {'own_pages': True}}); st = get('/api/state')[1]
ok('they start as a copy', st['bot_pages'][kit]['own_pages'] and st['bot_pages'][kit]['pages'] == st['pages'] and st['bot_pages'][kit]['layout'] == st['layout'])
save(bot_pages={kit: {'pages': [{'title': 'Cooking', 'buttons': [timer('m1', 'Eggs')]}], 'layout': {'order': ['p0', 'music', 'settings'], 'start': 'p0'}}})
ok('only that bot has them', wait(lambda: titles(kitchen) == ['Cooking']) and titles(desk) == titles(bedroom) == ['Work', 'Media'] and last(kitchen, 'layout')['order'] == ['p0', 'music', 'settings'] and 'p1' in last(desk, 'layout')['order'])
def press(b, i): b.got.clear(); b.say({'t': 'press', 'id': i}); wait(lambda: b.of('toast') or b.of('error') or b.of('timer'), 3); return json.dumps(b.got)
ok("its own button, not another's", 'unknown' not in press(kitchen, 'm1') and 'unknown button' in press(kitchen, 'w1') and 'unknown' not in press(desk, 'w1'))
ok('not for a bot that is not there, or a bad page', save(bot_pages={'nobody': {'own_pages': True}})[0] == 400 and save(bot_pages={kit: {'pages': [{'title': '', 'buttons': []}]}})[0] == 400)
bots(op='idle', id=kit, page='p0'); ok('one of its own as its idle screen', wait(lambda: screen(kitchen) == ('p0', 60)))
bots(op='idle', each=False); ok('a shared page it has not got: the face', wait(lambda: screen(kitchen)[0] == 'face') and screen(desk)[0] == 'p0'); bots(op='idle', each=True)
save(bot_pages={kit: {'own_pages': False}}); ok('switched off: the shared ones', wait(lambda: titles(kitchen) == ['Work', 'Media']) and screen(kitchen)[0] == 'face')
save(bot_pages={kit: {'own_pages': True}}); ok('and kept', wait(lambda: titles(kitchen) == ['Cooking']))
kitchen.got.clear(); asyncio.run_coroutine_threadsafe(kitchen.w.close(), kitchen.loop); ok('the same after it joins again', wait(lambda: kitchen.of('idle_page') and kitchen.of('hello_ok')) and [p['title'] for p in last(kitchen, 'hello_ok')['pages']] == ['Cooking'] and last(kitchen, 'hello_ok')['layout']['start'] == 'p0')
save(bot_pages={kit: {'own_pages': False}}); bots(op='idle', id='main', page='stats'); bots(op='idle', id=kit, page='music'); bots(op='idle', id=bed, page='face', after=60)
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []; pg = br.new_context(viewport={'width': 1211, 'height': 940}, locale='en-GB', color_scheme=os.environ.get('MODE', 'light')).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout
    shot = lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png')
    pg.goto(A); w(2000); pg.click('nav [data-s=bots]'); w(400); subs = pg.locator('#subs-bots button').all_inner_texts(); ok('between My Bots and Alerts', subs == ['My Bots', 'Screen and Sleep', 'Idle Screens', 'Idle Animations', 'Celebrations', 'Motion and Touch', 'Alerts'])
    pg.evaluate("subTab('bots', 1); showSection('bots')"); w(500); card = lambda r: '#btIdleAt .card:has-text("' + r + '") '
    ok('a card each', pg.locator('#btIdleAt .card').count() == 3 and not pg.is_visible('#btList') and not pg.is_visible('#btAlerts')); shot('1 Idle Screens')
    ok('what each shows', [pg.locator('#btIdleAt select[aria-label^="Idle Screen"]').nth(i).input_value() for i in range(3)] == ['stats', 'music', 'face'])
    ok('the pages it can be', pg.locator(card('Kitchen') + 'select >> nth=0').locator('option').all_inner_texts() == ['The Face', 'PC Stats', 'Now Playing', 'Work Buttons', 'Media Buttons', 'Take Turns (Every Page)'] or print(pg.locator(card('Kitchen') + 'select >> nth=0').locator('option').all_inner_texts()))
    pg.select_option(card('Bedroom') + 'select >> nth=0', 'p1'); pg.wait_for_timeout(400); pg.select_option(card('Bedroom') + 'select >> nth=1', '120'); ok('chosen on the page', wait(lambda: screen(bedroom) == ('p1', 120)))
    pg.click('#btIdleEach button >> nth=0'); w(500); ok('all the same', pg.locator('#btIdleAt select[aria-label^="Idle Screen"]').nth(0).input_value() == pg.locator('#btIdleAt select[aria-label^="Idle Screen"]').nth(2).input_value() == 'p0'); shot('2 All the Same')
    pg.click('#btIdleEach button >> nth=1'); w(500); pg.click(card('Bedroom') + '.idl'); w(1200)
    ok('to its own pages', pg.is_visible('#pbRooms') and pg.locator('#pbForAt [aria-pressed=true]').inner_text() == 'Bedroom' and pg.input_value('#pbRoomSel') == '1' and pg.is_visible('#pbButtons')); shot('3 Its Own Pages')
    pg.click('#pbForAt button >> nth=1'); w(500); ok('one without: nothing to change', pg.input_value('#pbRoomSel') == '' and not pg.is_visible('#pbButtons') and not pg.is_visible('#pbSide') and not pg.is_visible('#pbStrip')); shot('4 Shared')
    pg.click('#pbForAt button >> nth=3'); w(500); pg.evaluate("pages[0].title='Night'; queueSave({pages}, 0)"); ok('a change is for that bot alone', wait(lambda: titles(bedroom) == ['Night', 'Media']) and titles(desk) == ['Work', 'Media'] and get('/api/state')[1]['pages'][0]['title'] == 'Work')
    pg.evaluate("layout.start='stats'; queueSave({layout}, 0)"); ok('its order too', wait(lambda: last(bedroom, 'layout').get('start') == 'stats') and last(desk, 'layout')['start'] == 'face')
    pg.click('#pbForAt button >> nth=0'); w(500); ok('all bots have the shared ones', pg.evaluate('pages[0].title') == 'Work' and pg.is_visible('#pbButtons') and not pg.is_visible('#pbRoomOwn'))
    pg.click('#pbWho button >> nth=1'); w(400); ok("the Companion's are apart", not pg.is_visible('#pbRooms')); pg.click('#pbWho button >> nth=0'); w(400); ok('and back', pg.is_visible('#pbRooms') and pg.is_visible('#pbButtons'))
    pg.click('.vw-seg [data-m=basic]'); w(500); ok('not in Basic', not pg.is_visible('#pbRooms')); pg.click('nav [data-s=bots]'); w(500); ok('nor its sub-tab', not pg.is_visible('nav [data-e="bots:1"]')); pg.click('nav [data-s=home]'); w(400); ok('Home says it is still on', 'Idle Screens' in pg.inner_text('.vw-note'))
    pg.click('.vw-seg [data-m=advanced]'); w(400); pg.click('nav [data-s=bots]'); w(300); pg.evaluate("subTab('bots', 1); showSection('bots')"); w(400)
    ok('no script errors', not errs or print(errs))
    bots(op='remove', id=bed); ok('its pages go with it', bed not in get('/api/state')[1]['bot_pages']); bots(op='remove', id=kit); w(1200)
    ok('one bot again: no sub-tab', not pg.is_visible('#btIdle') and pg.is_visible('#btList')); ok('and it stays where it was left', wait(lambda: screen(desk) == ('face', 0))); br.close()
