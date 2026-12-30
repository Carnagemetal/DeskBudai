# The 0.10.0 layout with stand-in bots and Companions: tools/app-test/run.sh layout.py   (SHOTS=dir saves pictures, MODE=dark for dark ones)
import asyncio, json, os, socket, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; WEB = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../src/web/'); WS = 'waveshare-s3-amoled-2.16'
bad = 0
def ok(what, x):
    global bad
    bad += not x; print('ok  ' if x else 'FAIL', what, flush=True)
def get(path, body=None):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        nap(.1)
    return False
nap = time.sleep # (in the browser part its own wait, or the page's requests wait for us)
class Link:
    """A bot, or a Companion (desk_token): it answers a change with how it's set now, as the real ones do."""
    def __init__(s, token, name, more=None, **now):
        s.token, s.name, s.more, s.now, s.got, s.up = token, name, more or {}, now, [], False
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start()
    async def run(s):
        while True:
            try:
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                    await w.send(json.dumps({'t': 'hello', 'name': s.name, 'token': s.token, 'bin': 2, 'ic': True, **s.more}))
                    async for m in w:
                        if not isinstance(m, str): continue
                        m = json.loads(m); s.got.append(m)
                        if m['t'] == 'hello_ok': s.up = True; await w.send(json.dumps(s.now)); s.name == 'deskbot' and await w.send(json.dumps({'t': 'sys', **SYS}))
                        if m['t'] in ('set', 'desk_set'): s.now.update({k: v for k, v in m.items() if k != 't' and k in s.now}); await w.send(json.dumps(s.now))
            except Exception: pass
            s.up = False; await asyncio.sleep(1)
    def of(s, t): return [m for m in s.got if m['t'] == t]
SYS = {'cpu': 43, 'ram_pct': 61, 'ram_used': 200000, 'ram_size': 330000, 'psram_chip': 8388608, 'psram_pct': 40, 'flash_pct': 63, 'image_size': 2600000, 'slot_size': 4194304, 'temp': 48, 'fps': 59, 'rssi': -55, 'uptime': '2h 10m'}
os.makedirs(E + 'deskbot-fw', exist_ok=True); open(E + 'deskbot-fw/Cargo.toml', 'w').write('[package]\nversion = "0.10.0"\n')
def bot(token, **more): return Link(token, 'deskbot', **{'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 2, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': '0.10.0', 'saved': True, 'ota': True, 'uid': 'ab:cd', 'sens': 50, 'mic': 0, 'board': WS, 'parts': {k: True for k in ('screen', 'touch', 'mic', 'speaker', 'motion', 'power')}, **more})
get('/api/config', {'view': {'mode': 'advanced', 'extras': [], 'warned': ['nfc', 'mcp', 'intercom', 'routines', 'claude']}}); get('/api/config', {'name': 'Asuka'})
main = bot('test-token-123')
def add(room, name, **more):
    r = get('/api/bots', {'op': 'add', 'room': room, 'name': name, 'board': WS})[1]; i = next(b['id'] for b in r['list'] if b['room'] == room)
    return i, bot(next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == i), **more)
def desk(i=None, **more): return Link('test-token-123', 'desktop', {'more': True, 'all': True, **({'companion': i} if i else {})}, **{'t': 'desk_state', 'size': 280, 'edge': True, 'on_top': True, 'eye': -1, 'theme': 2, 'volume': 70, 'cues': True, 'wake': True, 'mic': '', 'mics': ['USB Microphone', 'Headset'], 'noise': True, 'noise_strength': 75, 'sens': 60, 'mic_test': 0, 'motion': True, 'anim': {'on': True, 'speed': 100}, 'own_look': bool(i), **more})
kid, kitchen = add('Kitchen', 'Misato', volume=70, eye=0xffba38)
d1 = desk(); wait(lambda: d1.up and main.up and kitchen.up)
B = lambda i: next(b for b in get('/api/bots')[1]['list'] if b['id'] == i)
C = lambda i: next(c for c in get('/api/companions')[1]['list'] if c['id'] == i)
ray = next(c['id'] for c in get('/api/companions', {'op': 'add'})[1]['list'] if not c['main']); get('/api/companions', {'op': 'set', 'id': ray, 'name': 'Ray', 'eye': 0xff8fc0}); d2 = desk(ray, volume=30, eye=0xff8fc0); wait(lambda: d2.up); time.sleep(1)

SHOTS, MODE = os.environ.get('SHOTS'), os.environ.get('MODE', 'light')
with sync_playwright() as p:
    b = p.chromium.launch(); er = []
    pg = b.new_page(viewport={'width': 1211, 'height': 900}, locale='en-GB', color_scheme=MODE, device_scale_factor=2 if SHOTS else 1)
    pg.on('pageerror', lambda e: er.append(str(e))); pg.on('console', lambda m: er.append(m.text) if m.type == 'error' and 'status of 400' not in m.text else None)
    if os.environ.get('LIVE'): # (the page as it is in the sources now, without building the bridge again)
        def src(r):
            f = WEB + (r.request.url.split('/', 3)[3].split('?')[0] or 'index.html')
            r.fulfill(path=f) if os.path.isfile(f) else r.continue_()
        pg.route(lambda u: u.split('?')[0].endswith(('.js', '.css', '8798/')) and not u.endswith('/in.js'), src)
    nap = lambda t: pg.wait_for_timeout(t * 1000)
    w = pg.wait_for_timeout; vis = pg.is_visible; T = pg.inner_text
    def tab(s): pg.click(f'nav button[data-s={s}]'); w(450)
    def sub(e): pg.click(f'nav .subs.open [data-e="{e}"]'); w(450)
    def shot(n):
        if not SHOTS: return
        h = pg.evaluate("Math.max(900, document.querySelector('main').scrollHeight + document.querySelector('header').offsetHeight + 10)"); pg.set_viewport_size({'width': 1211, 'height': min(h, 3000)}); w(350); pg.screenshot(path=f'{SHOTS}/{n} ({MODE}).png'); pg.set_viewport_size({'width': 1211, 'height': 900})
    dialogs = []; pg.on('dialog', lambda d: (dialogs.append(d.message), d.accept()))
    pg.set_default_timeout(6000); pg.goto(A); w(2000)
    pg.evaluate("m => { document.documentElement.dataset.mode = m }", MODE)
    pv = lambda: vis('#pv')

    # the side menu
    names = [x.split('\n')[0] for x in pg.locator('nav > button[data-s]').all_inner_texts()]
    ok('menu order', names == ['Home', 'Overview', 'Bots', 'Windows Companion', 'Linked Screens', 'Task Groups', 'Intercom', 'Connectivity', 'Sound', 'AI and Usage', 'Pages and Buttons', 'Integrations', 'Routines', 'NFC Tags', 'Organiser', 'Settings and Updates'] or print(names))
    ok('home: four boxes, no preview', pg.locator('.h4cards > .card:visible').count() == 4 and not pv()); ok('home: their order', pg.eval_on_selector_all('.h4cards > .card', 'l => l.map((e) => e.id)') == ['hQuick', 'hAi', 'hPc', 'hBot'])
    ok('home: figures', '61%' not in T('#hBotAt') and '43%' in T('#hBotAt') and '59 frames/s' in T('#hBotAt'))
    pg.select_option('#hBotSel', kid); ok('home: another bot', 'Misato' in T('#hBotName')); shot('Home')
    SEEN = {'bots': [('bots:0', 'Bots', '#btCard', True), ('appearance:1', 'Screen and Sleep', '#apScreen', True), ('bots:1', 'Idle Screens', '#btIdle', True), ('appearance:2', 'Idle Animations', '#apIdle', True), ('appearance:3', 'Celebrations', '#apParty', True), ('appearance:4', 'Motion and Touch', '#apMotion', True), ('bots:3', 'Alerts', '#btAlerts', False)],
      'companion': [('companion:0', None, '#wcMany', False), ('companion:1', None, '#wcWindow', False), ('companion:2', None, '#wcLook', True), ('companion:3', None, '#anAll', True), ('companion:4', None, '#wcBot', False)],
      'connect': [('connect:0', 'Connectivity', '#cnBots', False), ('connect:1', 'Allowed Devices', '#cnAllow', False)],
      'voice': [('voice:0', 'Sound', '#soundDesk', False), ('voice:1', 'Names and Voices', '#nvAt', False), ('voice:2', 'Voice Commands', '#vCmd', False), ('voice:3', 'Notification Sounds', '#lsBox', False)],
      'organiser': [('calendar:7', 'Morning Briefing', '#calBrief', False), ('calendar:1', 'Organiser', '#s-calendar', False), ('calendar:0', 'Calendar', '#calCard', False), ('notes:-1', 'Notes and Lists', '#s-notes', False), ('calendar:2', 'Focus and Breaks', '#inFocus', False), ('calendar:8', 'Quiet Hours', '#vQuiet', False)],
      'aiusage': [('aiusage:0', 'Platform and Connection', '#auPlat', False), ('aiusage:1', 'Model and Effort', '#auModel', False), ('aiusage:2', 'Ask All AIs', '#auAsk', False), ('aiusage:3', 'Usage', '#auUse', False), ('connect:2', 'Claude Control', '#inMcp', False)]}
    for head, l in SEEN.items():
        tab(head)
        for e, title, what, preview in l:
            sub(e); h1 = [x for x in pg.locator('main section:not([hidden]) h1:visible').all_inner_texts()]
            good = vis(what) and pv() == preview and (not title or h1 == [title]) and pg.get_attribute(f'nav button[data-s={head}]', 'aria-current') == 'page' and pg.get_attribute(f'nav .subs.open [data-e="{e}"]', 'aria-current') == 'true'
            ok(f'{head}, {e}', good or print('    ', vis(what), pv(), h1)); shot(head + ' ' + (title or e.replace(':', ' ')))
    # every entry in the menu has a heading and a line of its own, whatever was open before it
    said = pg.evaluate('''async () => { const out = []; for (const [id, l] of Object.entries(subMap.SUBS)) for (const back of [0, 1]) for (let n = 0; n < l.length; n++) { const i = back ? l.length - 1 - n : n; subTab(id, i); showSection(id); await new Promise((r) => setTimeout(r, 30)); const see = (s) => { const e = [...document.querySelectorAll('main section:not([hidden]) ' + s)].find((x) => x.offsetParent); return e ? e.textContent : ''; }; out.push([id + ':' + i, see('h1'), see('.lead')]); } return out; }''')
    heads = {}
    for k, h, lead in said: heads.setdefault((h, lead), set()).add(k)
    twice = [(h, sorted(k)) for h, k in heads.items() if len(k) > 1 or not h[0] or not h[1] and k != {'pb:2'}] # (Keyboard Mode's words are in its card)
    ok('a heading each', len(said) > 80 and not twice or print('    ', twice)); pg.evaluate("subTab('calendar', 8); showSection('calendar')"); w(300)
    for s, what, h in (('intercom', '#btIntercom', 'Intercom'), ('nfc', '#s-nfc', 'NFC Tags')): tab(s); ok(h + ' has a heading of its own', vis(what) and pg.get_attribute(f'nav button[data-s={s}]', 'aria-current') == 'page' and T('main section:not([hidden]) h1') == h)
    tab('links'); ok('linked screens', vis('#btLinks') and not pv() and pg.get_attribute('nav button[data-s=links]', 'aria-current') == 'page' and T('main section:not([hidden]) h1') == 'Linked Screens'); shot('Linked Screens')
    tab('organiser'); ok('back where it was', T('main section:not([hidden]) h1') == 'Quiet Hours'); sub('calendar:0'); pg.click('#lv3-calendar .chip >> nth=3'); w(300); ok('calendar chips', vis('#calRem') and not vis('#calCard')); tab('home'); tab('organiser'); ok('and that is kept', vis('#calRem'))
    sub('notes:-1'); pg.click('#lv3-notes .chip >> nth=1'); w(300); ok('note chips', T('main section:not([hidden]) h1') == 'Lists')
    for s in ('integrations', 'routines', 'pb', 'aiusage'): tab(s); ok(s + ': no preview', not pv())
    ok('Claude Control left Integrations', not pg.locator('#s-integrations #inMcp').count())
    tab('device'); pg.evaluate("subTab('device', 4)"); w(300); pg.evaluate("document.querySelector('#devGuide').click()"); w(400); ok('the guide still opens', vis('#guide')); pg.evaluate("document.querySelector('#devGuide').click()"); w(300); ok('and closes', not vis('#guide'))

    # the Organiser's first page
    tab('organiser'); sub('calendar:1'); pg.click('#plWhen .chip >> nth=2'); w(400); ok('this week', T('#plTitle') == 'The Next Seven Days' and not vis('#plNew')); pg.click('#plWhen .chip >> nth=0'); w(300); ok('notes, focus and calendar', vis('#orgMore') and 'Focus Timer' in T('#orgMore'))
    pg.click('#orgMore .chip:has-text("Lists")'); w(100); pg.click('#orgMore button:has-text("+ New")'); w(700); ok('a new list', T('main section:not([hidden]) h1') == 'Lists' and pg.locator('#nList .ls').count() == 1)
    sub('calendar:1'); w(300); ok('and it shows', 'List' in T('#orgMore .line >> nth=0')); shot('Organiser')

    # the Overview
    tab('overview'); ok('overview: everything', pg.locator('.ovrow').count() == 4 and not pv()); pg.click('.ovrow:has-text("Misato")'); w(300); ok('picked', 'Kitchen bot' in T('#ovCard h2')); 
    pg.select_option('#ovCard [data-k=group]', '\u0001'); pg.fill('#ovCard input[data-k=group]', 'Downstairs'); pg.keyboard.press('Enter'); ok('group', wait(lambda: B(kid)['own']['group'] == 'Downstairs')); w(400); ok('and listed', 'Downstairs · Kitchen' in T('#ovList')); shot('Overview')
    pg.fill('#ovCard [data-k=name]', 'Rei'); pg.keyboard.press('Enter'); ok('name', wait(lambda: B(kid)['name'] == 'Rei')); w(300)
    pg.click('.chips [data-k=onlydesk]'); w(200); ok('only Companions', pg.locator('.ovrow').count() == 2); pg.click('.ovrow:has-text("Ray")'); w(300); pg.select_option('#ovCard [data-k=place]', 'Kitchen'); ok('place', wait(lambda: C(ray)['own']['place'] == 'Kitchen'))
    pg.click('.chips [data-k=only]'); pg.click('.ovrow:has-text("Rei")'); w(300); pg.click('#ovCard button:has-text("Open in Bots")'); w(400); ok('its look', 'Kitchen' in T('#btCard .ptop') and T('#pvName') == 'Kitchen')
    # its look
    pg.click('#btCard .swatch[title=Green]'); ok('eye colour', wait(lambda: kitchen.now['eye'] == 0x6ee36e)); w(300); pg.click('#btCard button:has-text("Copy to All")'); ok('copied', wait(lambda: main.now['eye'] == 0x6ee36e)); w(300); pg.click('.btabs .chip:has-text("Health")'); w(300); ok('no preview by its health', not pv())

    # the Sound Desk
    tab('voice'); sub('voice:0'); vol = '#soundDesk [data-k=volume]'
    ok('all devices: mixed', 'Mixed' in T('.sdc >> nth=0') and pg.locator('.sdt button').count() == 5); shot('Sound, all devices')
    pg.evaluate("v => { const i = document.querySelector('#soundDesk [data-k=volume]'); i.value = v; i.dispatchEvent(new Event('input', {bubbles: true})) }", 55); ok('all set at once', wait(lambda: [x.now['volume'] for x in (main, kitchen, d1, d2)] == [55] * 4)); w(1700); ok('no longer mixed', 'Mixed' not in T('.sdc >> nth=0'))
    pg.click(f'.sdt button[data-d="{kid}"]'); w(300); ok('one device', 'Changing Rei only. The other 3 devices stay as they are.' in T('.sdnote') and not vis('.sdc .line:has-text("Cancel Background Noise")')); pg.select_option('.sdc select[data-k=mic]', '1'); ok('its microphone', wait(lambda: kitchen.now['mic'] == 1 and main.now['mic'] == 0)); shot('Sound, one bot')
    pg.evaluate("v => { const i = document.querySelector('#soundDesk [data-k=sens]'); i.value = v; i.dispatchEvent(new Event('input', {bubbles: true})) }", 80); ok('its sensitivity', wait(lambda: kitchen.now['sens'] == 80 and main.now['sens'] == 50))
    pg.click(f'.sdt button[data-d="{ray}"]'); w(300); ok('a Companion', vis('.sdc .line:has-text("Cancel Background Noise")') and vis('#pcDev')); pg.click('.sdc label.switch:has([data-k=noise])'); ok('its noise cancelling', wait(lambda: d2.now['noise'] is False and d1.now['noise'] is True)); shot('Sound, one Companion')
    pg.click('.sdt button[data-d="all"]'); w(300); pg.evaluate("() => { const i = document.querySelector('#pace'); i.value = .6; i.dispatchEvent(new Event('input')); i.dispatchEvent(new Event('change')) }"); ok('faster than before', wait(lambda: abs(get('/api/state')[1]['voice']['pace'] - .6) < .001))
    # Names and Voices
    sub('voice:1'); ok('a card each', pg.locator('.nvc').count() == 4); f = f'#nvAt [data-k="phrase{kid}"]'; pg.fill(f, 'Hey Rei'); pg.keyboard.press('Enter'); ok('own wake word', wait(lambda: B(kid)['own']['phrase'] == 'Hey Rei')); w(300)
    pg.fill(f'#nvAt [data-k="phrase{ray}"]', 'Hey Rei'); pg.keyboard.press('Enter'); w(600); ok('not the same twice', 'already' in T('#nvAt') and not C(ray)['own']['phrase'])
    pg.fill(f'#nvAt [data-k="like{kid}"]', 'hey ray-ee'); pg.keyboard.press('Enter'); ok('sounds like', wait(lambda: B(kid)['own']['like'] == 'hey ray-ee')); w(300); shot('Names and Voices')
    # Listening, and stopping
    ok('listening', 'Listening · Stop' in T('#navListen')); pg.click('#navListen'); ok('everything stops', wait(lambda: not any((main.now['wake_word'], kitchen.now['wake_word'], d1.now['wake'], d2.now['wake'])))); w(500); ok('it says so', 'Not Listening' in T('#navListen')); pg.click('#navListen'); ok('and starts again', wait(lambda: all((main.now['wake_word'], kitchen.now['wake_word'], d1.now['wake'], d2.now['wake']))))

    # an unknown device, from another address
    # (an address of this machine's own that isn't 127.0.0.1, which is never a stranger: the machine's name may well mean that one)
    own = [i[4][0] for i in socket.getaddrinfo(socket.gethostname(), None, socket.AF_INET)] + os.popen('hostname -I').read().split()
    me = os.environ.get('STRANGER') or next(i for i in own if '.' in i and not i.startswith('127.'))
    async def stranger():
        try:
            async with websockets.connect(f'ws://{me}:8797', proxy=None) as x: await x.send(json.dumps({'t': 'hello', 'name': 'deskbot', 'token': 'nope', 'bin': 2})); await x.recv()
        except Exception as e: print('    turned away:', type(e).__name__)
    tab('home'); asyncio.run(stranger()) if False else threading.Thread(target=lambda: asyncio.run(stranger())).start()
    try: pg.wait_for_selector('.riskbox', timeout=9000); ok('the warning', me in T('.riskbox') and 'Nothing' not in T('.riskbox h2'))
    except Exception: ok('the warning', False); print(get('/api/doors'))
    ok('and on the bots', wait(lambda: any('RISK' in json.dumps(m) for m in main.got) and any('RISK' in json.dumps(m) for m in d1.got))); w(300); shot('Risk warning')
    pg.click('.riskbox button:has-text("Show Me")'); w(900); ok('leads to Allowed Devices', T('main section:not([hidden]) h1') == 'Allowed Devices' and me in T('#cnAllow') and not vis('.riskbox')); shot('Allowed Devices, one blocked')
    pg.click('#cnAllow button:has-text("Keep Blocked")'); w(500); ok('kept out', 'Blocked for Good' in T('#cnAllow'))
    pg.click('#cnAllow button:has-text("Disconnect Everything")'); w(600); ok('disconnected', 'Let Them Back In' in T('#cnAllow') and get('/api/doors')[1]['shut']); pg.click('#cnAllow button:has-text("Let Them Back In")'); w(500); ok('back in', not get('/api/doors')[1]['shut'])
    # the mouse's Back and Forward buttons (the window's own history): the pages that were open, once each
    here = lambda: pg.evaluate("document.body.dataset.tab + ':' + subNow(document.body.dataset.tab) + '|' + ((document.querySelector('nav button[data-s][aria-current]') || {dataset: {}}).dataset.s || '')")
    trail = []
    for f in (lambda: tab('overview'), lambda: tab('voice'), lambda: sub('voice:0'), lambda: sub('voice:2'), lambda: tab('home')):
        f(); w(300); at = here(); trail[-1:] == [at] or trail.append(at)
    back = []
    for _ in range(3): pg.go_back(); w(450); back.append(here())
    ok('Back goes through the pages that were open', back == trail[-2:-5:-1] or print('   ', trail, back))
    fwd = []
    for _ in range(3): pg.go_forward(); w(450); fwd.append(here())
    ok('and Forward again', fwd == trail[-3:] or print('   ', trail, fwd))
    pg.go_back(); w(450); tab('overview'); pg.go_back(); w(450); ok('somewhere else from there, and back', here() == trail[-2] or print('   ', here())); tab('connect')
    # Basic
    pg.click('.vw-seg [data-m=basic]'); w(900); ok('Basic: what it hides', not vis('nav [data-s=nfc]') and not vis('nav [data-e="connect:2"]') and not vis('nav [data-s=links]') and vis('nav [data-e="connect:1"]')); shot('Basic')
    # narrow, and nothing sticking out
    for wd in (760, 1000):
        pg.set_viewport_size({'width': wd, 'height': 900})
        for s in ('home', 'overview', 'connect', 'voice'): tab(s); o = pg.evaluate("(() => { const m = document.querySelector('main'); return m.scrollWidth - m.clientWidth })()"); ok(f'{s} fits at {wd}', o <= 1 or print('    over by', o))
    ok('no errors on the page', not er or print(er[:5])); b.close()
print('failed:', bad)
