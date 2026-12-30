# Intercom's Send To: locations, groups, bots that share a room and Companions with a location, on the page and from a Companion.
# With stand-in bots: tools/app-test/run.sh send_to.py   (SHOTS=dir saves pictures, light and dark)
import asyncio, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; SHOTS = os.environ.get('SHOTS')
def ok(what, x, *more): print('ok  ' if x else 'FAIL', what, *(() if x else more), flush=True)
def get(path, body=None):
    try: return json.load(urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=20))
    except urllib.error.HTTPError as e: return json.load(e)
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
class Screen:
    def __init__(s, token='test-token-123', companion=None):
        s.token, s.companion, s.got, s.up = token, companion, [], False
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); wait(lambda: s.up, 4)
    async def run(s):
        s.loop = asyncio.get_running_loop(); desk = {'name': 'desktop', 'companion': s.companion} if s.companion else {'name': 'deskbot'}
        async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as s.w:
            await s.w.send(json.dumps({'t': 'hello', 'token': s.token, 'bin': 2, 'more': True, 'ic': True, **desk}))
            async for m in s.w:
                if isinstance(m, str):
                    m = json.loads(m); s.got.append(m)
                    if m['t'] == 'hello_ok': s.up = True; s.companion or await s.w.send(json.dumps({'t': 'settings', 'volume': 40, 'brightness': 80, 'version': '0.10.1', 'saved': True, 'board': 'waveshare-s3-amoled-2.16', 'parts': {'screen': True, 'touch': True, 'mic': True, 'speaker': True}}))
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def last(s, t): return ([m for m in s.got if m['t'] == t] or [{}])[-1]
    def ask(s, q): s.got.clear(); s.say(t='ask', text=q); wait(lambda: any(m['t'] == 'busy' and not m['on'] for m in s.got), 25); return ' '.join(m.get('text', '') for m in s.got if m['t'] in ('reply', 'toast', 'error'))
ic = lambda **m: get('/api/intercom', m or None)
def add(room, name): was = {b['id'] for b in get('/api/state')['bots']['list']}; get('/api/bots', {'op': 'add', 'room': room, 'name': name, 'board': 'waveshare-s3-amoled-2.16'}); return next((b['id'] for b in get('/api/state')['bots']['list'] if b['id'] not in was), None)
key = lambda i: next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == i)
bots = {n: add(r, n) for r, n in (('Hall', 'Dot'), ('Bedroom', 'Nook'), ('Kitchen', 'Pebble'), ('Study', 'Biscuit'))}; tea = add('Kitchen', 'Teapot')
l = get('/api/state')['bots']['list']; ok('two bots share a room', tea and {b['label'] for b in l if b['room'] == 'Kitchen'} == {'Kitchen (Pebble)', 'Kitchen (Teapot)'} and next(b for b in l if b['room'] == 'Hall')['label'] == 'Hall', l)
get('/api/bots', {'op': 'remove', 'id': tea}); get('/api/companions', {'op': 'add'}); get('/api/companions', {'op': 'set', 'id': 'desk', 'name': 'Juniper', 'place': 'Study'}); get('/api/companions', {'op': 'set', 'id': 'desk2', 'name': 'Moss', 'place': 'study'})
main = Screen(); pebble = Screen(key(bots['Pebble'])); biscuit = Screen(key(bots['Biscuit'])); nook = Screen(key(bots['Nook'])); juniper = Screen(companion='desk'); moss = Screen(companion='desk2')
ALL = {'main': main, 'pebble': pebble, 'biscuit': biscuit, 'nook': nook, 'juniper': juniper, 'moss': moss}
def got(text, t=2): time.sleep(t); return {n for n, s in ALL.items() if any(m['t'] == 'card' and m.get('k') == 'announce' and text in m.get('text', '') for m in s.got)}
s = ic(op='set', on=True)['send']; ok('The Whole House to start with', s['chips'] == [['house', 'The Whole House']] and s['top'][0]['state'] == 1, s); ok('a location for each place, once', [p['name'] for p in s['places']] == ['Bedroom', 'Desk', 'Hall', 'Kitchen', 'Study'] and s['places'][4]['sub'] == '1 bot, 2 Companions', s['places'])
ok('a group needs a name', 'name' in ic(op='group', name=' ', members=['loc:Hall'])['error']); ok('and somebody in it', 'error' in ic(op='group', name='Downstairs', members=['nobody'])); ok('not the name of a room', 'already' in ic(op='group', name='kitchen', members=['loc:Hall'])['error'])
g = ic(op='group', name='Downstairs', members=['loc:Kitchen', 'loc:Hall'])['send']['groups'][0]; ok('a group', g['sub'] == 'Kitchen and Hall' and g['count'] == '2 bots', g); ok('one name, one group', 'already' in ic(op='group', name='downstairs', members=['loc:Hall'])['error'])
ic(op='group', name='Upstairs', members=['loc:Bedroom', 'loc:Study']); ic(op='group', name='Office', members=['bot:main', 'c:desk'])
ic(op='tick', k='grp:' + g['id']); s = ic(op='tick', k='loc:Study')['send']; ok('ticks take the place of the house', [c[1] for c in s['chips']] == ['Downstairs', 'Study'], s['chips']); st = {x['name']: x['state'] for k in ('places', 'groups', 'bots', 'companions') for x in s[k]}
ok('what comes with them', {n for n, v in st.items() if v == 2} == {'Hall', 'Kitchen', 'Dot', 'Pebble', 'Biscuit', 'Juniper', 'Moss'} and {n for n, v in st.items() if v == 1} == {'Downstairs', 'Study'}, st); ok('who gets it, and who misses it', 'Pebble (Kitchen)' in s['who'] and 'Nook' not in s['who'] and s['missed'].startswith('Dot (Hall) isn'), s['who'], s['missed'])
r = ic(op='announce', text='Dinner is ready'); w = got('Dinner is ready'); ok('only those hear it', w == {'pebble', 'biscuit', 'juniper', 'moss'}, w, r); ok('and it says who missed it', r.get('said') == 'Announced to Downstairs and Study. Dot missed it', r.get('said'))
v = juniper.last('intercom'); ok('the Companion has the same choice', [c[1] for c in v['send']['chips']] == ['Downstairs', 'Study'], v)
juniper.say(t='intercom', do='open', id='all'); ok('and what was announced', wait(lambda: (juniper.last('intercom').get('msgs') or [{}])[-1].get('text') == 'Dinner is ready'), juniper.last('intercom')); juniper.say(t='intercom', do='tick', id='grp:' + g['id']); ok('ticked off there', wait(lambda: [c[1] for c in ic()['send']['chips']] == ['Study']), ic()['send']['chips'])
juniper.say(t='intercom', do='send', id='all', text='Film time'); w = got('Film time'); ok('sent from there', w == {'biscuit', 'juniper', 'moss'}, w)
r = pebble.ask('Announce to Downstairs that the bus is here'); w = got('bus is here'); ok('a group by voice', w == {'pebble'} and 'Downstairs' in r, w, r); r = pebble.ask('Announce to the study tea is up'); w = got('ea is up'); ok('a location by voice, Companions too', w == {'biscuit', 'juniper', 'moss'}, w, r)
s = ic(op='clear'); r = pebble.ask('Announce to upstairs lights out'); w = got('ights out'); ok('and another group', w == {'nook', 'biscuit', 'juniper', 'moss'}, w, r)
r = pebble.ask('Announce to upstares bath time'); w = got('ath time', 1); ok('a name not caught goes nowhere', not w and 'know where that is' in r, w, r); ic(op='group', name='The Shed', members=['c:gone']); r = pebble.ask('Announce to the shed bath time'); w = got('ath time', 1); ok('nor does an empty group', not w and 'nothing in The Shed' in r, w, r)
ok('no room, bot or Companion takes the name of a group', all('group' in x.get('error', '') for x in (get('/api/bots', {'op': 'set', 'id': bots['Nook'], 'room': 'upstairs'}), get('/api/bots', {'op': 'set', 'id': bots['Nook'], 'name': 'Shed'}), get('/api/companions', {'op': 'set', 'id': 'desk', 'name': 'Upstairs'}), get('/api/companions', {'op': 'set', 'id': 'desk', 'place': 'Upstairs'}))))
get('/api/bots', {'op': 'set', 'id': bots['Nook'], 'room': 'Loft'}); up = lambda: next(x['sub'] for x in ic()['send']['groups'] if x['name'] == 'Upstairs'); ok('a renamed room stays in its group', up() == 'Loft and Study', up()); get('/api/bots', {'op': 'set', 'id': bots['Nook'], 'room': 'Bedroom'})
get('/api/bots', {'op': 'set', 'id': bots['Nook'], 'room': 'Kitchen'}); ok('one that joins another room brings nobody along', 'Kitchen' not in up(), up()); get('/api/bots', {'op': 'set', 'id': bots['Nook'], 'room': 'Bedroom'})
u = next(x['id'] for x in ic()['send']['groups'] if x['name'] == 'Upstairs'); ic(op='tick', k='grp:' + u); ok('the only one picked can\'t be deleted', 'Send To' in ic(op='ungroup', id=u).get('error', '')); ic(op='clear')
ic(op='tick', k='loc:STUDY'); s = ic(op='tick', k='loc:Study')['send']; ok('capitals make no difference', s['chips'] == [['house', 'The Whole House']], s['chips']); r = ic(op='announce', text='Whole lot'); w = got('Whole lot'); ok('who will get it is who does', {n.capitalize() for n in w if n != 'main'} == {x for x in ('Pebble', 'Biscuit', 'Nook', 'Juniper', 'Moss') if x in s['who']}, w, s['who'])
ic(op='tick', k='loc:Hall'); r = ic(op='announce', text='Anyone'); ok('nobody there: it says so, and goes nowhere', 'connected' in r.get('error', '') and not got('Anyone', 1), r); ic(op='clear'); ok('nothing made up is taken', 'error' in ic(op='tick', k='grp:../x') and 'error' in ic(op='tick', k='x'))
r = pebble.ask('Set the kitchen bot volume to 30'); ok('a room by voice still means its bot', '30' in r, r)
ic(op='tick', k='grp:' + g['id']); ic(op='tick', k='loc:Study')
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []
    for mode in ('light', 'dark') if SHOTS else ('light',):
        pg = br.new_context(viewport={'width': 1280, 'height': 1110}, locale='en-GB', color_scheme=mode, device_scale_factor=2 if SHOTS else 1).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); pg.on('dialog', lambda d: d.accept()); w = pg.wait_for_timeout; shot = lambda n: SHOTS and pg.screenshot(path=f'{SHOTS}/{n} ({mode}).png')
        pg.goto(A); w(2000); pg.click('nav [data-s=intercom]'); w(900); T = lambda q: pg.inner_text('#btIntercom ' + q); tab = pg.locator('#btIntercom')
        ok('the choice is there, shut', 'Downstairs' in T('.ic-sth') and 'Who Will Get It' in T('.ic-who') and not tab.locator('.ic-cols').count()); pg.set_viewport_size({'width': 1280, 'height': 1090}); w(200); shot('2 Announce and Groups'); tab.locator('.ic-stb').click(); w(300); ok('opened', tab.locator('.ic-cols').count() == 1 and tab.locator('.ic-tk input:checked').count() == 2); shot('1 Announce, Send To')
        if mode == 'light':
            tab.locator('.ic-tk:has-text("Desk")').first.click(); ok('ticking is saved', wait(lambda: 'Desk' in [c[1] for c in ic()['send']['chips']])); w(300); tab.locator('button.ic-chip:has-text("Desk")').click(); ok('its chip takes it off', wait(lambda: 'Desk' not in [c[1] for c in ic()['send']['chips']])); w(300)
        tab.locator('button:has-text("Done")').click(); w(200); tab.locator('button[aria-label="Edit Downstairs"]').click(); w(200); ok('a group opens to change', tab.locator('.ic-ged input[type=text]').input_value() == 'Downstairs' and tab.locator('.ic-ged input:checked').count() == 2 and 'With Kitchen' in T('.ic-ged')); pg.set_viewport_size({'width': 1280, 'height': 1300}); w(200); shot('3 Changing a Group')
        if mode == 'light':
            tab.locator('.ic-ged .ic-tk:has-text("Juniper")').click(); w(100); tab.locator('.ic-ged button:has-text("Save")').click(); ok('and is saved', wait(lambda: 'Juniper' in ic()['send']['groups'][0]['sub']) and wait(lambda: not tab.locator('.ic-ged').count())); ic(op='group', id=g['id'], name='Downstairs', members=['loc:Kitchen', 'loc:Hall']); w(400)
            tab.locator('button:has-text("New Group")').click(); w(200); tab.locator('.ic-ged input[type=text]').fill('Garden'); tab.locator('.ic-ged .ic-tk:has-text("Nook")').click(); w(100); ok('the name stays while ticking', tab.locator('.ic-ged input[type=text]').input_value() == 'Garden'); tab.locator('.ic-ged button:has-text("Save")').click(); ok('a new one', wait(lambda: 'Garden' in [x['name'] for x in ic()['send']['groups']])); w(300); tab.locator('button[aria-label="Edit Garden"]').click(); w(200); tab.locator('button:has-text("Delete Group")').click(); ok('and gone again', wait(lambda: 'Garden' not in [x['name'] for x in ic()['send']['groups']]))
            pg.set_viewport_size({'width': 700, 'height': 900}); w(400); ok('fits a narrow window', pg.evaluate('document.documentElement.scrollWidth <= innerWidth'))
        pg.set_viewport_size({'width': 1280, 'height': 900}); pg.evaluate("showSection('companion')"); w(900); f = pg.locator('.wccard [data-k=placedesk2]'); ok('a Companion has a location', f.input_value().lower() == 'study', f.count()); shot('4 Companion locations')
        if mode == 'light': f.fill('Bedroom'); pg.keyboard.press('Enter'); ok('changed there', wait(lambda: '1 bot, 1 Companion' in [x['sub'].split(', in')[0] for x in ic()['send']['places'] if x['name'] == 'Bedroom']), ic()['send']['places']); get('/api/companions', {'op': 'set', 'id': 'desk2', 'place': 'Study'})
        pg.close()
    ok('no script errors', not errs, errs); br.close()
ic(op='ungroup', id=g['id']); ok('a group that goes is no longer sent to', [c[1] for c in ic()['send']['chips']] == ['Study'])
