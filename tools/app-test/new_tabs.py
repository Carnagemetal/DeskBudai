# The tabs' order, Bots as a tab, Setup and Connection, Advanced Tools, the Bot Status drop-down and the page previews (SHOTS=dir saves pictures)
from helpers import ok
import asyncio, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; WEB = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../src/web/'); WS = 'waveshare-s3-amoled-2.16'
def get(path, body=None):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
class Bot:
    def __init__(s, token, version, sys, **more):
        s.token, s.sys, s.got, s.up, s.away = token, sys, [], False, False
        s.set = {'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 0, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': version, 'saved': True, 'ota': True, 'board': WS, 'parts': {k: True for k in ('screen', 'touch', 'mic', 'speaker', 'motion', 'power')}, **more}
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start()
    async def run(s):
        while True:
            try:
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                    await w.send(json.dumps({'t': 'hello', 'name': 'deskbot', 'token': s.token, 'bin': 2}))
                    async for m in w:
                        if not isinstance(m, str): continue
                        m = json.loads(m); s.got.append(m)
                        if m['t'] == 'hello_ok': s.up = True; await w.send(json.dumps(s.set)); await w.send(json.dumps({'t': 'sys', 'cpu': 43, 'ram_pct': 61, 'fps': 59, **s.sys}))
                        if m['t'] == 'power': s.away = m['do'] == 'off'; break
            except Exception: pass
            s.up = False; await asyncio.sleep(1.5)
            while s.away: await asyncio.sleep(.2)
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.1)
    return False
by = lambda i: next(b for b in get('/api/bots')[1]['list'] if b['id'] == i)
fw = E + 'deskbot-fw'; os.makedirs(fw, exist_ok=True); open(fw + '/Cargo.toml', 'w').write('[package]\nversion = "0.9.31"\n') # the version the bots should have
want = get('/api/bots')[1]['want']
desk = Bot('test-token-123', want, {'rssi': -48, 'uptime': '0h 41m', 'usb': True, 'battery': 96, 'charging': False}, uid='A4:CF:12:7D:10:C1')
ids = {}
for room, name in (('Kitchen', 'Pebble'), ('Bedroom', 'Nook'), ('Study', 'Dot')): ids[room] = get('/api/bots', {'op': 'add', 'board': WS, 'room': room, 'name': name})[1]['list'][-1]['id']
key = lambda i: next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == i)
kit = Bot(key(ids['Kitchen']), want, {'rssi': -66, 'uptime': '3h 20m', 'usb': False, 'battery': 78, 'charging': False}, uid='A4:CF:12:7D:10:C8<b>')
bed = Bot(key(ids['Bedroom']), '0.9.30', {'rssi': -58, 'uptime': '2h 5m'})
study = Bot(key(ids['Study']), want, {'rssi': -70, 'uptime': '9h 0m'}, board='devkitc-s3-n16r8', uid='A4:CF:12:7D:10:D0', parts={'screen': 'none', 'touch': 'none', 'mic': True, 'speaker': 'maybe', 'motion': 'none', 'power': 'none'})
ok('all here', wait(lambda: desk.up and kit.up and bed.up and study.up)); time.sleep(.6)
ok('its address is kept, and only that', by(ids['Kitchen'])['uid'] == 'A4:CF:12:7D:10:C8b'[:17] and by(ids['Bedroom'])['uid'] == '')
op = lambda o, i: get('/api/bots', {'op': o, 'id': i})
ok('not on old firmware', op('restart', ids['Bedroom'])[0] == 400); ok("a board with no power chip can't be switched off", op('off', ids['Study'])[0] == 400)
with sync_playwright() as p:
    br = p.chromium.launch(); ctx = br.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', color_scheme=os.environ.get('MODE', 'light'), permissions=['clipboard-read', 'clipboard-write']); pg = ctx.new_page(); errs = []; asked = []
    pg.on('pageerror', lambda e: errs.append(str(e))); pg.on('dialog', lambda d: (asked.append(d.message), d.accept())); w = pg.wait_for_timeout
    if os.environ.get('LIVE'): # the page straight from the source, without building the bridge again
        def serve(r):
            f = WEB + (r.request.url.split('/', 3)[3].split('?')[0] or 'index.html')
            r.fulfill(path=f) if os.path.isfile(f) else r.continue_()
        pg.route(lambda u: u.split('?')[0].endswith(('.js', '.css', '8798/')) and not u.endswith('/in.js'), serve)
    shot = lambda n, **k: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png', **k)
    pg.goto(A); w(2500)
    pg.set_default_timeout(6000); ok('the order', [' '.join(t.split()) for t in pg.locator('nav > button[data-s]').all_inner_texts()] == ['Home', 'Overview', 'Bots', 'Windows Companion', 'Linked Screens', 'Task Groups', 'Intercom', 'Connectivity', 'Sound', 'AI and Usage', 'Pages and Buttons', 'Integrations', 'Routines', 'NFC Tags', 'Organiser', 'Settings and Updates'])
    pg.click('nav button[data-s=bots]'); w(600); ok('Bots is a tab', pg.is_visible('#btCard') and pg.is_visible('aside') and pg.locator('#btList .prow').count() == 4); shot('bots')
    pg.click('nav button[data-s=device]'); w(700); ok('no guide by itself', not pg.is_visible('#guide') and pg.is_visible('#devUpd') and not pg.is_visible('#devHelp'))
    pg.click('#subs-device button >> nth=2'); w(600); shot('advanced')
    ok('three jobs and a closed log', pg.locator('#devMore > .card:visible').count() == 3 and pg.is_visible('#logCard') and not pg.is_visible('#log') and pg.inner_text('#otaBtn') == 'Update Bots' and pg.is_enabled('#otaBtn') and not pg.is_visible('#devMore .uprog'))
    pg.evaluate("updJob({name:'ota',state:'running'})"); w(200); ok('progress on its own card', pg.locator('#devMore .uprog:visible').count() == 1 and pg.is_visible('#devMore .card:has(#otaBtn) .uprog')); pg.evaluate("updJob({name:'ota',state:'failed',msg:'No'})"); w(200); pg.click('#devMore .uprog:visible button'); w(500); ok('to the log', pg.is_visible('#log')); pg.evaluate("updProg=null;renderUpdProg();$('logCard').open=false")
    pg.click('#subs-device button >> nth=4'); w(500); pg.evaluate("$('shortcutCard').hidden=false"); ok('the shortcut', pg.is_visible('#devApp #shortcut'))
    pg.click('#subs-device button >> nth=5'); w(600); shot('setup'); ok('setup and connection', pg.is_visible('#devWizard') and pg.is_visible('#suSsid') and pg.locator('.crow').count() == 5)
    pg.click('#suNewTokBtn'); ok('a new token', pg.is_checked('#suNewTok') and 'new token' in pg.inner_text('#suWhat') and pg.inner_text('#suNewTokBtn') == 'Keep the Old One'); pg.click('#suNewTokBtn')
    pg.click('#devGuide'); w(500); ok('the guide', pg.is_visible('#guide')); pg.click('#subs-device button >> nth=0'); w(400); ok('stays', pg.is_visible('#guide')); pg.click('#subs-device button >> nth=5'); w(400); pg.click('#devGuide'); w(300); ok('and goes', not pg.is_visible('#guide'))
    pg.click('#subs-device button >> nth=6'); w(500); ok('profiles', pg.is_visible('#prList') and not pg.is_visible('aside'))
    # the drop-down
    pg.click('#conn'); w(300); row = lambda r: pg.locator('.brow', has_text=r); ok('marks', row('Desk').locator('.bpl').count() == 1 and row('Kitchen').locator('.bbt').count() == 1 and row('Kitchen').locator('.bpl').count() == 0 and row('Bedroom').locator('.bbt').count() == 0)
    row('Kitchen').locator('.bdn').click(); w(200); t = pg.inner_text('.bmore'); ok('opened', all(x in t for x in ('Good', '78%', '3h 20m', '127.0.0.1', 'A4:CF:12:7D:10:C8'))); shot('menu')
    kit.got.clear(); w(300); pg.click('.bids button >> nth=1'); w(200); ok('copied', pg.evaluate('navigator.clipboard.readText()') == 'A4:CF:12:7D:10:C8')
    row('Bedroom').locator('.bdn').click(); w(200); ok('old firmware: no buttons', pg.locator('.bmore').nth(1).locator('.bfoot .btn:disabled').count() == 2); row('Bedroom').locator('.bdn').click()
    drops = by(ids['Kitchen'])['drops']; pg.click('.bmore .btn >> nth=0'); w(500); ok('asked first, then restarted', 'Restart the Kitchen' in asked[-1] and any(m == {'t': 'power', 'do': 'restart'} for m in kit.got)); w(400); ok('it says so', 'Restarting' in row('Kitchen').inner_text()); ok('and is back', wait(lambda: pg.wait_for_timeout(100) or 'Connected' in row('Kitchen').inner_text())); ok('not a dropped connection', by(ids['Kitchen'])['drops'] == drops)
    kit.got.clear(); pg.click('.bmore .btn >> nth=1'); ok('powered down', wait(lambda: pg.wait_for_timeout(100) or 'Away since' in row('Kitchen').inner_text()) and 'Power down the Kitchen' in asked[-1] and any(m.get('do') == 'off' for m in kit.got)); w(200); t = pg.inner_text('.bmore'); ok('its ID is still known', 'Not on the network' in t and 'A4:CF' in t); shot('menu-away'); kit.away = False
    row('Desk').locator('.bgo').click(); w(600); ok('a row goes to its settings', pg.is_visible('#btCard') and pg.inner_text('#btCard h2') == 'Desk')
    # pages and buttons
    pg.set_viewport_size({'width': 1600, 'height': 1000}); pg.click('nav button[data-s=pb]'); w(1200)
    if not pg.is_visible('#libCats .cat'): pg.click('#libCats .grp >> nth=0'); w(300)
    pg.click('#libCats .cat >> nth=0'); w(400); a, b = pg.locator('#libTiles .tile').nth(0).bounding_box(), pg.locator('#libTiles .tile').nth(1).bounding_box(); ok('keys side by side', a['y'] == b['y'] and a['height'] >= 95); ok('names on one line', all(h < 50 for h in pg.evaluate("[...document.querySelectorAll('#libCats .grp')].map(e=>e.offsetHeight)"))); shot('keys')
    def page(i, n): pg.evaluate("(i)=>{selRow = i; renderPages(); drawPreview()}", i); w(1800); os.environ.get('SHOTS') and pg.locator('#pbPv').screenshot(path=os.environ['SHOTS'] + '/' + n + '.png')
    page('stats', 'pv-stats'); ok('live figures', pg.evaluate("!!pcNow && pcNow.pc_cpu >= 0")); page('music', 'pv-nothing')
    pg.evaluate("integ = integ || {}; integ.media = {...integ.media, now: {app:'Spotify', song:'Midnight City', artist:'M83'}}; pvBusy = true; drawPreview()"); w(200); os.environ.get('SHOTS') and pg.locator('#pbPv').screenshot(path=os.environ['SHOTS'] + '/pv-song.png'); pg.evaluate('pvBusy = false')
    pg.set_viewport_size({'width': 760, 'height': 900}); pg.evaluate("showSection('device'); subTab('device', 1)"); w(500); fits = "document.querySelector('main').scrollWidth <= document.querySelector('main').clientWidth + 1"; ok('fits a narrow window', pg.evaluate(fits)); shot('narrow-advanced'); pg.evaluate("subTab('device', 4)"); w(400); ok('and this', pg.evaluate(fits)); shot('narrow-setup')
    # Update Bots starts with the bot that's behind (there's no toolchain here, so it stops there and says which)
    pg.set_viewport_size({'width': 1300, 'height': 1000}); pg.evaluate("subTab('device', 1)"); w(300); pg.click('#otaBtn'); ok('it names the bot', wait(lambda: pg.wait_for_timeout(100) or 'Bedroom' in pg.inner_text('#devMore .card:has(#otaBtn)'), 20)); shot('update-failed'); print('     ', repr(pg.inner_text('#devMore .card:has(#otaBtn)'))); ok('no errors', not errs); print(errs[:3])
