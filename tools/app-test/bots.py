# Several bots on one profile, with stand-in bots: keys, what each may have, choosing bots, the page and the drop-down (SHOTS=dir saves pictures)
from helpers import ok
import asyncio, base64, json, os, socket, threading, time, urllib.error, urllib.request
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
WS = 'waveshare-s3-amoled-2.16'; desk = Bot('test-token-123'); ok('the first bot, as always', wait(lambda: desk.up))
l = get('/api/bots', {'op': 'add', 'board': WS, 'room': 'Kitchen', 'name': 'Pebble'}); kit = l[1]['list'][1]['id']
ok('added, and its key stays here', l[0] == 200 and 'token' not in json.dumps(l[1]) and 'token' not in json.dumps(get('/api/state')[1]['bots']))
ok('a room, and a name of its own', get('/api/bots', {'op': 'add', 'board': WS, 'room': 'kitchen', 'name': 'pebble'})[0] == 400 and get('/api/bots', {'op': 'set', 'id': 'main', 'room': 'Kitchen'})[0] == 200 and get('/api/bots', {'op': 'add', 'board': WS, 'room': 'kitchen'})[0] == 400 and get('/api/bots', {'op': 'set', 'id': 'main', 'room': 'Desk'})[0] == 200 and get('/api/bots', {'op': 'add', 'board': WS, 'room': ' '})[0] == 400)
get('/api/bots', {'op': 'add', 'board': WS, 'room': 'Bedroom', 'name': 'Nook'}); bed = get('/api/bots')[1]['list'][2]['id']
key = lambda i: next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == i)
ok('three different keys', len({key(kit), key(bed), 'test-token-123'}) == 3 and len(key(kit)) > 20)
kitchen = Bot(key(kit), parts={'screen': True, 'touch': True, 'mic': True, 'speaker': True, 'motion': False, 'power': True}, rssi=-78); bedroom = Bot(key(bed), version='0.9.28')
ok('all at once', wait(lambda: kitchen.up and bedroom.up) and desk.up); time.sleep(.6)
ok('each by its own name', kitchen.of('hello_ok')[0]['name'] == 'Pebble' and bedroom.of('hello_ok')[0]['name'] == 'Nook')
bad = Bot('wrong'); time.sleep(1.2); ok('not with a made-up key', not bad.up and not bad.of('hello_ok')); bad.stop = True
b = by(kit); ok('it knows which is which', b['connected'] and b['live']['settings']['volume'] == 40 and by(bed)['version'] == '0.9.28')
# parts: found ones aren't a question
ok('no motion sensor', b['parts']['motion'] == {'has': False, 'found': False} and b['parts']['mic']['found']); ok('you say it has one', get('/api/bots', {'op': 'has', 'id': kit, 'part': 'motion', 'on': True})[0] == 200 and by(kit)['parts']['motion']['has'])
ok('but not against what was found', get('/api/bots', {'op': 'has', 'id': kit, 'part': 'mic', 'on': False})[0] == 400 and get('/api/bots', {'op': 'has', 'id': kit, 'part': 'legs', 'on': True})[0] == 400)
# another kind of board, with no screen
ok('a board there is no firmware for, or none chosen', get('/api/bots', {'op': 'add', 'room': 'Shed'})[0] == 400 and get('/api/bots', {'op': 'add', 'room': 'Shed', 'board': 'toaster'})[0] == 400)
s = get('/api/bots', {'op': 'add', 'room': 'Study', 'name': 'Dot', 'board': 'devkitc-s3-n16r8'})[1]['list'][-1]; ok('which board it is, before it has been here', s['board'] == 'devkitc-s3-n16r8' and by('main')['board'] == 'waveshare-s3-amoled-2.16')
study = Bot(key(s['id']), board='devkitc-s3-n16r8', parts={'screen': 'none', 'touch': 'none', 'mic': True, 'speaker': 'maybe', 'motion': 'none', 'power': 'none'}); ok('it is in', wait(lambda: study.up)); time.sleep(.4); q = by(s['id'])['parts']
ok('never a screen, maybe a speaker', q['screen'] == {'has': False, 'found': False, 'never': True} and q['speaker'] == {'has': True, 'found': False} and get('/api/bots', {'op': 'has', 'id': s['id'], 'part': 'screen', 'on': True})[0] == 400)
with sync_playwright() as p:
    br = p.chromium.launch(); pg = br.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB').new_page(); w = pg.wait_for_timeout; pg.goto(A); w(2000); pg.click('#conn'); w(300); pg.click('.brow:has-text("Study") .bgo'); w(600); pg.click('.btabs .chip:has-text("Health")'); w(300)
    x = pg.inner_text('#btCard'); ok('only the speaker is a question', "can't tell whether one is wired up" in x and 'a Speaker' in x and 'Have a Screen' not in x and 'Have a Motion' not in x); os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/screenless.png')
    pg.click('#btList .wide'); w(300); ok('two boards to choose from', pg.locator('.pnew select option').count() == 3 and pg.input_value('.pnew select') == ''); os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/board.png'); pg.fill('.pnew input >> nth=0', 'Loft'); pg.select_option('.pnew select', 'devkitc-s3-n16r8'); pg.click('.pnew .primary'); w(600); ok('it says which firmware it gets', 'DevKitC-1' in pg.inner_text('#btCard')); br.close()
ok('no Allow or Deny without a screen', get('/api/bots', {'op': 'set', 'id': s['id'], 'permit': True})[0] == 400 and not by(s['id'])['permit'])
for x in [b['id'] for b in get('/api/bots')[1]['list'] if b['room'] in ('Study', 'Loft')]: get('/api/bots', {'op': 'remove', 'id': x})
study.stop = True
# said on one bot, for another, by room or name (typed, which takes the same path)
def told(x, t): x.got.clear(); x.say({'t': 'ask', 'text': t})
for x in (desk, kitchen, bedroom): x.got.clear()
told(desk, 'set a 10 minute timer in the kitchen'); ok('a timer there, not here', wait(lambda: kitchen.of('timer')) and not desk.of('timer') and not bedroom.of('timer'))
told(kitchen, 'turn Nook down'); ok('by nickname, from another room', wait(lambda: bedroom.set['volume'] == 30) and kitchen.set['volume'] == 40)
told(desk, 'restart the kitchen bot'); time.sleep(1); ok('no restart on firmware without it', not kitchen.of('power'))
told(desk, 'celebrate in the bedroom'); ok('confetti there', wait(lambda: bedroom.of('party')) and not kitchen.of('party'))
ok('spoken unless chosen', wait(lambda: desk.of('reply')))
for x in (desk, kitchen, bedroom): x.got.clear()
told(desk, "tell the kitchen dinner's ready"); ok('a message shown and said there only', wait(lambda: any(m.get('msg') and m['text'] == "Dinner's ready" for m in kitchen.of('toast')) and kitchen.of('say')) and not any(m.get('msg') for m in desk.of('toast') + bedroom.of('toast')) and not bedroom.of('say'))
get('/api/config', {'voice': {'quiet_controls': True}}); told(desk, 'turn the kitchen bot down'); ok('silent volume: a note, no reply', wait(lambda: kitchen.set['volume'] == 30 and any('volume' in m.get('text', '') for m in desk.of('toast'))) and not desk.of('reply'))
get('/api/config', {'voice': {'quiet_controls': False}}); get('/api/device', {'bot': kit, 'volume': 40})
get('/api/device', {'bot': bed, 'volume': 40}); wait(lambda: bedroom.set['volume'] == 40)
# settings for one
get('/api/device', {'bot': kit, 'volume': 77}); ok('its own volume', wait(lambda: kitchen.set['volume'] == 77) and desk.set['volume'] == 40 and bedroom.set['volume'] == 40)
get('/api/device', {'theme': 2}); ok('one look for all', wait(lambda: all(x.set['theme'] == 2 for x in (desk, kitchen, bedroom))))
# its own AI
ok('an AI that is not set up', get('/api/bots', {'op': 'set', 'id': kit, 'ais': ['grok']})[0] == 400 and get('/api/bots', {'op': 'set', 'id': kit, 'ais': ['nobody']})[0] == 400); ok('its own', get('/api/bots', {'op': 'set', 'id': kit, 'ais': ['claude']})[0] == 200 and by(kit)['ai_name'] == 'Claude')
# notes: chosen bots only
n = get('/api/notes', {'op': 'add', 'kind': 'list'})[1]['id']; get('/api/notes', {'op': 'set', 'id': n, 'name': 'Shopping'}); get('/api/notes', {'op': 'task', 'id': n, 'text': 'Milk'})
for x in (desk, kitchen, bedroom): x.got.clear()
get('/api/notes', {'op': 'set', 'id': n, 'bots': [kit]}); get('/api/notes', {'op': 'set', 'id': n, 'bot': True}); has = lambda x: 'Milk' in json.dumps(x.got)
ok('on the kitchen bot', wait(lambda: has(kitchen))); time.sleep(.5); ok('and no other', not has(desk) and not has(bedroom))
m = get('/api/notes', {'op': 'add', 'kind': 'note'})[1]['id']; get('/api/notes', {'op': 'set', 'id': m, 'name': 'Work', 'body': 'Plan for Monday', 'bots': ['main']}); get('/api/notes', {'op': 'set', 'id': m, 'bot': True}); ok('each has its own page', wait(lambda: 'Plan for Monday' in json.dumps(desk.got)) and not 'Plan for Monday' in json.dumps(kitchen.got) and all(i['bot'] for i in get('/api/notes')[1]['items'] if i['id'] in (n, m)))
get('/api/bots', {'op': 'usual', 'kind': 'list', 'bots': [bed]}); ok('where new ones go', get('/api/notes', {'op': 'add', 'kind': 'list'})[0] == 200 and any(i['bots'] == [bed] for i in get('/api/notes')[1]['items']))
# a reminder and an alarm for one
r = get('/api/day/remind', {'text': 'Water the plants', 'bots': [bed]}); ok('a reminder for one', r[0] == 200)
a = get('/api/calendar', {'kind': 'alarm', 'title': 'Up', 'start': '2030-01-01T07:00:00', 'mins': 0, 'repeat': 'none', 'bots': [bed, 'nobody']}); own = get('/api/calendar?from=2029-12-31&to=2030-01-03')[1]['own']; ok('an alarm for one, and only bots there are', a[0] == 200 and own[0]['bots'] == [bed])
# what it may have
kitchen.got.clear(); get('/api/bots', {'op': 'set', 'id': kit, 'private': False}); ok('it connects again', wait(lambda: kitchen.of('hello_ok'))); time.sleep(.8); ok('without private things', 'Milk' not in json.dumps(kitchen.got[[m['t'] for m in kitchen.got].index('hello_ok'):]))
get('/api/bots', {'op': 'set', 'id': kit, 'pc': False}); kitchen.got.clear(); kitchen.say({'t': 'press', 'id': 'lock'}); time.sleep(.8); ok('no buttons that change the PC', any('error' in m['t'] or m['t'] == 'toast' for m in kitchen.got) and not any('Locked' in json.dumps(m) for m in kitchen.got)); print('    ', [m for m in kitchen.got if m['t'] in ('error', 'toast')])
kitchen.say({'t': 'permit', 'id': 1, 'a': 'allow'}); time.sleep(.3); ok('no Allow or Deny', 'may not give one' in open(E + 'bridge.log').read())
kitchen.got.clear(); get('/api/bots', {'op': 'set', 'id': kit, 'private': True, 'pc': True}); wait(lambda: kitchen.of('hello_ok') and by(kit)['connected'])
# the Companion listening with a bot's microphone: only ever the first one's
async def lent():
    async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
        await w.send(json.dumps({'t': 'hello', 'name': 'desktop', 'token': 'test-token-123', 'bin': 2})); r = []
        async def upto(f, t=4):
            try:
                async with asyncio.timeout(t):
                    async for m in w:
                        if isinstance(m, str) and f(json.loads(m)): return True
            except TimeoutError: return False
        await w.send(json.dumps({'t': 'desk', 'mic': 'bot', 'shown': True})); r.append(await upto(lambda m: m['t'] == 'bot_mic' and m['here']))
        desk.stop = True; await asyncio.to_thread(desk.end); r.append(await upto(lambda m: m['t'] == 'bot_mic' and not m['here'], 6)); r.append(by(kit)['connected']); return r
r = asyncio.run(lent()); ok("the first bot's microphone is lent", r[0]); ok("another room's never is", r[1] and r[2]); desk = Bot('test-token-123'); wait(lambda: desk.up)
# find it, a new key, blocked
time.sleep(1); bedroom.got.clear(); desk.got.clear(); get('/api/bots', {'op': 'find', 'id': bed}); ok('find it', wait(lambda: any('Bedroom' in m.get('text', '') for m in bedroom.of('toast'))) and not desk.of('toast'))
ok('not without the Wi-Fi details', get('/api/bots', {'op': 'key', 'id': bed})[0] == 400 and key(bed) == bedroom.token); json.dump({'ssid': 'Home', 'password': 'x' * 8, 'ip': [127, 0, 0, 1], 'port': 8797, 'token': 'test-token-123'}, open(E + 'deskbot_net.json', 'w'))
old = bedroom.token; get('/api/bots', {'op': 'key', 'id': bed}); ok('a new key over the link', wait(lambda: bedroom.token != old) and bedroom.token == key(bed)); asyncio.run_coroutine_threadsafe(bedroom.w.close(), bedroom.loop); bedroom.up = False; ok('and back with it', wait(lambda: bedroom.up)); time.sleep(.5)
thief = Bot(old); time.sleep(1.2); ok('the old one is no use after that', not thief.up); thief.stop = True
ok("the first can't go", all(get('/api/bots', {'op': o, 'id': 'main'})[0] == 400 for o in ('block', 'remove', 'key')))
print('     state', {b['room']: (b['connected'], b['version'], b['behind']) for b in get('/api/bots')[1]['list']})
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []; pg = br.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', color_scheme=os.environ.get('MODE', 'light')).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout; pg.on('dialog', lambda d: d.accept())
    shot = lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png')
    pg.goto(A); w(2500); ok('the top bar', '3 of 3 Connected' in pg.inner_text('#conn')); pg.click('#conn'); w(300); shot('menu'); ok('a row each', pg.locator('.brow').count() == 3 and 'Pebble' in pg.inner_text('.brow >> nth=1') and 'weak signal' in pg.inner_text('.brow >> nth=1') and 'Claude' in pg.inner_text('.brow >> nth=1'))
    pg.click('.brow >> nth=1 >> .bgo'); w(700); ok('to its settings', pg.is_visible('#btCard') and pg.inner_text('#btCard h2') == 'Kitchen'); shot('settings')
    pg.click('.btabs .chip:has-text("Health")'); w(300); shot('health'); ok('what it can do', 'Not Available' not in pg.inner_text('.bcan') and 'Motion Sensor' in pg.inner_text('#btCard') and 'Have a Microphone' not in pg.inner_text('#btCard'))
    pg.click('.line:has-text("Motion Sensor") .seg button >> nth=1'); w(500); ok('answered', 'Not Available' in pg.inner_text('.bcan') and not by(kit)['parts']['motion']['has'])
    pg.click('.btabs .chip:has-text("Security")'); w(300); shot('security'); pg.click('.line:has-text("Private Things") .switch'); w(700); ok('switched off', by(kit)['private'] is False); pg.click('.line:has-text("Private Things") .switch'); w(700)
    pg.click('.btabs .chip:has-text("Look")'); pg.fill('#btCard input[aria-label=Room]', '<b>Kit</b>'); pg.keyboard.press('Tab'); w(700); ok('a room is only text', pg.inner_text('#btCard h2') == '<b>Kit</b>'); pg.fill('#btCard input[aria-label=Room]', 'Kitchen'); pg.keyboard.press('Tab'); w(500)
    pg.click('#btUsual .line:has-text("Notes") .mhead'); w(200); pg.click('#btUsual .mo:has-text("Bedroom") >> visible=true'); w(500); ok('where new ones go, from the page', get('/api/bots')[1]['usual']['note'] == [bed]); shot('usual'); pg.keyboard.press('Escape')
    pg.evaluate("subTab('bots', 3); showSection('bots')"); w(500); ok('the Alerts sub-tab', pg.is_visible('#btAlerts') and not pg.is_visible('#btList'))
    pg.select_option('#btAlertsAt select[aria-label="Default Bot"]', bed); w(500); ok('a default bot', get('/api/bots')[1]['alerts']['main'] == bed)
    pg.click('#btAlertsAt .line:has-text("Alarms and Timers") .mhead'); w(200); pg.click('#btAlertsAt .mo:has-text("Windows Companion") >> visible=true'); w(500); ok('alarms elsewhere, list still open', get('/api/bots')[1]['alerts']['kinds']['alarm'] == ['desk'] and pg.is_visible('#btAlertsAt .mlist >> visible=true'))
    pg.keyboard.press('Escape'); pg.click('#btAlertsAt .line:has-text("Follow Me") .switch'); w(500); ok('follow me', get('/api/bots')[1]['alerts']['follow'] is True and pg.is_visible('#btAlertsAt .line:has-text("Which Alerts Follow You")')); shot('alerts')
    pg.evaluate("subTab('bots', 0); showSection('bots')"); w(400)
    pg.click('#btList .wide'); pg.fill('.pnew input >> nth=0', 'Hall'); pg.select_option('.pnew select', WS); pg.click('.pnew .primary'); w(600); ok('a new one asks for the cable', 'USB' in pg.inner_text('#btCard') and pg.inner_text('#btCard h2') == 'Hall'); shot('add'); pg.click('#btCard .toolbar .btn >> nth=1'); w(500); ok('and can go', len(get('/api/bots')[1]['list']) == 3)
    pg.evaluate("showSection('voice'); subTab('voice', 1)"); w(500); shot('who'); pg.select_option('#vWhoAt select', bed); w(400); ok('who answers', get('/api/bots')[1]['answers'] == bed); pg.click('#vWhoAt .switch >> nth=0'); w(400); ok('the Companion first', get('/api/bots')[1]['desk_first'] is False)
    pg.evaluate("showSection('notes')"); w(600); pg.click('.ls:has-text("Shopping")'); w(300); ok('chosen', pg.get_attribute('#nUnder [data-k="bot%s"]' % kit, 'aria-pressed') == 'true' and 'Kitchen' in pg.inner_text('.ls:has-text("Shopping")')); pg.click('#nUnder [data-k="bot%s"]' % bed); w(600); ok('and another', next(i for i in get('/api/notes')[1]['items'] if i['id'] == n)['bots'] == [kit, bed]); shot('notes')
    pg.evaluate("subTab('calendar', 0); showSection('calendar')"); w(600); pg.click('#calAdd'); w(300); pg.click('#cfKind [data-k=reminder]'); w(200); pg.fill('#cfTitle', 'Bins'); pg.click('#cfBots [data-k="botmain"]'); w(200); shot('calendar'); pg.fill('#cfDate', '2030-01-01'); pg.click('#cfSave'); w(700); ok('a reminder from the page', any(i['title'] == 'Bins' and i['bots'] == ['main'] for i in get('/api/calendar?from=2029-12-31&to=2030-01-03')[1]['items']))
    kitchen.end(); w(1500); pg.click('#conn'); w(300); ok('away', 'Away since' in pg.inner_text('.brow >> nth=1') and '2 of 3' in pg.inner_text('#conn')); pg.keyboard.press('Escape')
    # Forget Wi-Fi: one bot or all of them, by name, and the one that's away (the Kitchen's) can't be told
    asked = []; bp, pg = pg, pg.context.new_page(); pg.goto(A); w = pg.wait_for_timeout; w(2000); pg.on('dialog', lambda d: (asked.append(d.message), d.dismiss() if len(asked) == 1 else d.accept())); pg.evaluate("subTab('device', 4); showSection('device'); $('devConn').open = true"); w(700)
    said = lambda: pg.inner_text('#suForgetMsg'); told = lambda: [len(x.of('net_forget')) for x in (desk, bedroom)]
    ok('forget: a choice of bots', pg.is_visible('#suForgetWho') and pg.locator('#suForgetWho option').count() == 4 and 'not connected' in pg.inner_text(f'#suForgetWho option[value="{kit}"]')); pg.locator('#suForget').scroll_into_view_if_needed(); shot('forget')
    pg.select_option('#suForgetWho', kit); pg.click('#suForget'); w(300); ok('forget: one that is away', "isn't connected" in said() and not asked)
    pg.select_option('#suForgetWho', bed); pg.click('#suForget'); w(400); ok('forget: named, and No is no', len(asked) == 1 and '(Bedroom)' in asked[0] and told() == [0, 0] or print(asked))
    pg.click('#suForget'); w(500); ok('forget: that one only', told() == [0, 1] and '(Bedroom) has forgotten' in said() or print(told(), said()))
    pg.select_option('#suForgetWho', 'all'); pg.click('#suForget'); w(500); ok('forget: all, with who is left out', told() == [1, 2] and "can't be told:" in asked[-1] and '(Kitchen)' in asked[-1].split("can't be told")[1] and "couldn't be told" in said() or print(asked[-1], told(), said()))
    ok('forget: an id is checked', get('/api/setup/forget', {'on': 'nobody'})[0] == 400 and get('/api/setup/forget', {'on': 5})[0] == 400 and get('/api/setup/forget', {'on': kit})[0] == 400 and told() == [1, 2]); pg.close(); pg = bp; w = pg.wait_for_timeout
    pg.set_viewport_size({'width': 760, 'height': 900}); pg.evaluate("showSection('bots')"); w(500); ok('fits a narrow window', pg.evaluate("document.querySelector('#devBots').scrollWidth <= document.querySelector('main').clientWidth + 1")); shot('narrow')
    ok('no errors', not errs); print(errs[:3])
# a bot whose firmware ignores being blocked: a bare link that never closes from its side
def raw(token):
    k = socket.create_connection(('127.0.0.1', 8797)); k.sendall(b'GET / HTTP/1.1\r\nHost: x\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: ' + base64.b64encode(os.urandom(16)) + b'\r\nSec-WebSocket-Version: 13\r\n\r\n')
    k.settimeout(5); k.recv(4096); put(k, {'t': 'hello', 'name': 'deskbot', 'token': token, 'bin': 2}); return k
def put(k, m):
    b = json.dumps(m).encode(); k.sendall(bytes([0x81, 0x80 | 126]) + len(b).to_bytes(2, 'big') + bytes(4) + b)
def heard(q):
    lines = open(E + 'bridge.log').read(); return q in lines
bedroom.stop = True; get('/api/bots', {'op': 'set', 'id': bed, 'permit': True, 'private': True}); bad = raw(key(bed)); put(bad, bedroom.set); time.sleep(1)
ok('the bare one is in', by(bed)['connected']); get('/api/bots', {'op': 'block', 'id': bed}); time.sleep(.5)
def after():
    try:
        for n in range(5): put(bad, {'t': 'permit', 'id': n, 'a': 'allow'}); put(bad, {'t': 'ask', 'text': 'zebra'}); time.sleep(.2)
        bad.settimeout(8)
        while bad.recv(65536): pass
        return True
    except (BrokenPipeError, ConnectionResetError): return True
    except TimeoutError: return False
ok('blocked: hung up on, whatever it does', after() and not by(bed)['connected'] and not heard('zebra')); bedroom.up = False
ok('blocked', wait(lambda: not bedroom.up)); time.sleep(1); ok('and stays out', not bedroom.up and by(bed)['blocked'])
