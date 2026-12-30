# Profiles, PINs, signing out and switching. Run it with the sign-in on: DESKBOT_LOGIN=1 tools/app-test/run.sh profiles.py   (SHOTS=dir saves pictures)
from helpers import ok
import asyncio, hashlib, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; said = []; on = {}
def get(path, body=None, pw=None):
    h = {'Content-Type': 'application/json', 'X-Deskbot': '1', **({'X-Deskbot-Pass': pw} if pw else {})}
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers=h), timeout=10); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
async def bot(token, name):
    while True:
        try:
            async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                await w.send(json.dumps({'t': 'hello', 'name': 'deskbot', 'token': token, 'bin': 2}))
                async for m in w:
                    m = json.loads(m) if isinstance(m, str) else {}
                    if m.get('t') == 'hello_ok': on[name] = True
                    if m.get('t') == 'toast' and m.get('code'): said.append((name, m['text'].split()[-1]))
        except Exception: pass
        on[name] = False; await asyncio.sleep(.5)
def go(token, name): threading.Thread(target=lambda: asyncio.run(bot(token, name)), daemon=True).start()
def ticket():
    h = hashlib.sha256()
    for p in ['deskbot ticket', json.load(open(E + 'deskbot_app.json'))['key'], str(int(time.time() // 60))]: h.update(len(p).to_bytes(4, 'little') + p.encode())
    return h.hexdigest()
go('test-token-123', 'Robin'); time.sleep(1.5)
with sync_playwright() as p:
    b = p.chromium.launch(); errs = []; c = b.new_context(viewport={'width': 1300, 'height': 900}, locale='en-GB', color_scheme=os.environ.get('MODE', 'dark'), device_scale_factor=1)
    pg = c.new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout; pg.on('dialog', lambda d: d.accept())
    shot = lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png')
    in_app = lambda: pg.wait_for_selector('#whoBtn:visible', timeout=40000); pw = lambda: pg.evaluate("localStorage.getItem('deskbudaiPass')")
    # a profile from before PINs has to choose one, here without being asked for it
    pg.goto(A + '/?in=' + ticket()); in_app(); pg.wait_for_selector('#pinGate'); shot('gate'); ok('nothing else works until then', pg.evaluate("document.querySelector('header').inert"))
    pg.fill('#pinGate .ppin >> nth=0', '1234'); pg.fill('#pinGate .ppin >> nth=1', '1243'); pg.click('#pinGate .primary'); w(300); ok('must match there too', "aren't the same" in pg.inner_text('#pinGate .err'))
    pg.click('#pinGate .switch'); w(200); ok('warned', 'Anyone who uses this computer' in pg.inner_text('#pinGate .pwarn')); shot('gate-warning')
    pg.fill('#pinGate .ppin >> nth=1', '1234'); pg.click('#pinGate .primary'); w(900); me = get('/api/profiles', None, pw())[1]; ok('chosen, not asked for', not pg.locator('#pinGate').count() and me['list'][0]['pin'] and not me['list'][0]['asks'] and not pg.evaluate("document.querySelector('header').inert"))
    ok('one profile to begin with', pg.locator('#whoMenu .prow').count() == 1)
    get('/api/notes', {'op': 'add', 'kind': 'note'}, pw()); n = get('/api/notes', None, pw())[1]['items'][0]['id']; get('/api/notes', {'op': 'set', 'id': n, 'name': 'Private Plan'}, pw())
    # the section, and another person
    pg.click('#whoBtn'); w(200); pg.click('.pline:has-text("Manage")'); w(600); ok('the section', pg.is_visible('#prCard') and not pg.is_visible('#devUpd'))
    pg.click('#prList .btn'); pg.fill('#prCard input[type=text]', 'Sam'); pg.fill('#prCard .ppin >> nth=0', '5678'); pg.fill('#prCard .ppin >> nth=1', '5678'); shot('add'); ok('no profile without a PIN', get('/api/profiles', {'op': 'add', 'name': 'x'}, pw())[0] == 400 and get('/api/login/add', {'name': 'x'}, pw())[0] == 400); pg.click('#prCard .btn.primary'); w(600)
    st = get('/api/profiles', None, pw())[1]; sam = [x['id'] for x in st['list'] if x['name'] == 'Sam'][0]; f = E + 'profiles/' + sam + '/'; cfg = json.load(open(f + 'deskbot_config.json'))
    ok('its own token, the PC\'s ports', cfg['token'] not in ('', 'test-token-123') and cfg['app']['port'] == 8798 and cfg['port'] == json.load(open(E + 'deskbot_config.json'))['port'])
    cfg['app']['setup_done'] = True; json.dump(cfg, open(f + 'deskbot_config.json', 'w'))   # (or the setup wizard opens for Sam)
    go(cfg['token'], 'Sam'); w(1500); ok('only one bot at a time', on['Robin'] and not on.get('Sam'))
    # a PIN for the one in use
    pg.click('#prList .prow >> nth=0'); w(200); shot('open'); pg.click('#prCard .line:has-text("Ask for the PIN") .switch'); w(300); ok('needs the PIN too', not get('/api/profiles', None, pw())[1]['list'][0]['asks'] and get('/api/profiles', {'op': 'asks', 'id': 'main', 'on': True}, pw())[0] == 400); pg.fill('.ppin >> nth=0', '1234'); pg.click('.pask .primary'); w(700); ok('PIN asked for', get('/api/profiles', None, pw())[1]['list'][0]['asks'] and '1234' not in open(E + 'deskbot_profiles.json').read())
    pg.click('#prCard .line:has-text("PIN") .btn >> nth=0'); w(200); pg.fill('.ppin >> nth=0', '1234'); pg.fill('.ppin >> nth=1', '4321'); pg.fill('.ppin >> nth=2', '4322'); pg.click('.pask .primary'); w(300); ok('must match', "aren't the same" in pg.inner_text('#prErr')); pg.click('.pask .btn:has-text("Cancel")'); w(300)
    pg.click('#prCard .line:has-text("Ask for the PIN") .switch'); w(300); ok('a warning first', 'Anyone who uses this computer' in pg.inner_text('.pask .pwarn') and get('/api/profiles', None, pw())[1]['list'][0]['asks']); shot('details'); pg.click('.pask .btn:has-text("Cancel")'); w(200)
    ok('not off without it', get('/api/profiles', {'op': 'asks', 'id': 'main', 'on': False}, pw())[0] == 400 and get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '', 'pin': '9999'}, pw())[0] == 400 and get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '1234', 'pin': None}, pw())[0] == 400)
    ok("not for somebody else's", get('/api/profiles', {'op': 'asks', 'id': sam, 'on': False, 'old': '5678'}, pw())[0] == 400)
    # not asked for, but guessing it still counts: signing in again doesn't wipe the wrong tries
    x = pw(); get('/api/profiles', {'op': 'asks', 'id': 'main', 'on': False, 'old': '1234'}, x)
    for i in range(5): get('/api/profiles', {'op': 'asks', 'id': 'main', 'on': False, 'old': '0000'}, x); ok('in without it', get('/api/login/as', {'id': 'main'}, x)[0] == 200) if i == 4 else get('/api/login/as', {'id': 'main'}, x)
    ok('the wait stands', 'too many' in get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '1234', 'pin': '1234'}, x)[1].get('error', '')); w(62000); ok('and ends', get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '1234', 'pin': '1234', 'asks': True}, x)[0] == 200)
    # Sam doesn't want to be asked
    mine = pw(); get('/api/login/out', {}, mine); ok('Sam is asked', get('/api/login/as', {'id': sam}, mine)[0] == 400); get('/api/login/as', {'id': sam, 'pin': '5678'}, mine); w(3500); ok('and then not', get('/api/profiles', {'op': 'asks', 'id': sam, 'on': False, 'old': '5678'}, mine)[0] == 200)
    get('/api/login/out', {}, mine); get('/api/login/as', {'id': 'main', 'pin': '1234'}, mine); w(3500); pg.goto(A); in_app(); w(1500)
    # switching to somebody who isn't asked for a PIN, straight from the menu
    old = pw(); c2 = b.new_context(); p2 = c2.new_page(); p2.goto(A + '/?in=' + ticket()); p2.wait_for_selector('#whoBtn:visible')
    pg.click('#whoBtn'); w(200); shot('menu'); pg.click('#whoMenu .prow:has-text("Sam")'); w(1500); pg.wait_for_selector('#whoBtn:has-text("Sam")', timeout=40000); w(2500)
    ok('their own notes', get('/api/notes', None, pw())[1]['items'] == [] and os.path.exists(E + 'deskbot_notes.json')); ok('their own bot', on.get('Sam') and not on['Robin'])
    ok('other windows are out', p2.url.endswith('/sign-in')); c2.close()
    get('/api/config', {'name': 'Sammy'}, pw()); ok('settings kept apart', json.load(open(f + 'deskbot_config.json')).get('name') == 'Sammy' and json.load(open(E + 'deskbot_config.json')).get('name') != 'Sammy')
    ok("can't change or remove Robin's", get('/api/profiles', {'op': 'set', 'id': 'main', 'name': 'x'}, pw())[0] == 400 and get('/api/profiles', {'op': 'remove', 'id': 'main'}, pw())[0] == 400)
    ok('nor get in without the PIN', get('/api/login/as', {'id': 'main'}, pw())[0] == 400 and get('/api/login/as', {'id': 'main', 'pin': ''}, pw())[0] == 400)
    ok('bad ids', all(get('/api/login/as', {'id': i}, pw())[0] == 400 for i in ('../main', '', 'nobody')))
    ok('nor by a code while signed in', get('/api/login/bot', {'id': 'main'}, pw())[0] == 400 and get('/api/login/as', {'id': 'main', 'code': '000000'}, pw())[0] == 400)
    # signing out
    pg.click('#whoBtn'); w(200); pg.click('.pline:has-text("Sign Out")'); pg.wait_for_selector('#pick:visible'); ok('out', get('/api/notes', None, pw())[0] == 401 and get('/api/login/who', None, pw())[0] == 200); w(400); shot('pick')
    pg.goto(A + '/?in=' + ticket()); pg.wait_for_selector('#pick:visible'); ok('the icon asks who, too', pg.locator('#faces button').count() == 2)
    pg.click('#faces button >> nth=0'); pg.wait_for_selector('#pin:visible'); pg.keyboard.type('99'); shot('pin'); pg.keyboard.type('99'); w(900); ok('wrong PIN', '4 more tries' in pg.inner_text('#err'))
    pg.keyboard.type('1234'); w(1500); in_app(); w(2500); ok('back as before', pg.inner_text('#whoBtn') != 'Sam' and get('/api/notes', None, pw())[1]['items'][0]['name'] == 'Private Plan' and on['Robin'] and not on['Sam'])
    # a code asked for before signing out is no use after it, and there's no way in to the last person's things while it changes over
    get('/api/login/ask', {}); said.clear(); get('/api/login/ask', {'pin_of': 'main'}, pw()); w(300); early = said[-1][1]; ok('for its own purpose', get('/api/login', {'code': early})[0] == 400)
    get('/api/login/out', {}, pw()); mine = pw(); ok('an early code is no use', get('/api/login/as', {'id': 'main', 'code': early}, mine)[0] == 400 and get('/api/login', {'code': early})[0] == 400)
    r = get('/api/login/as', {'id': sam}, mine)[1]; seen = [get('/api/login', {'ticket': ticket()})[1].get('in')]; t0 = time.time()
    while time.time() - t0 < .45:
        try: seen += [get('/api/notes', None, mine)[0], get('/api/config', {'name': 'Taken'}, mine)[0]]
        except Exception: break
    ok('shut while it changes over', r.get('again') and len(seen) > 5 and set(seen) == {401, False}); w(3500)
    ok('nothing was changed', json.load(open(E + 'deskbot_config.json')).get('name') != 'Taken' and get('/api/notes', None, mine)[0] == 200)
    get('/api/login/out', {}, mine); get('/api/login/as', {'id': 'main', 'pin': '1234'}, mine); w(3500); r = get('/api/login/bot', {'id': 'main'}, mine); ok("asking for a code doesn't sign anyone out", r[0] == 200 and get('/api/notes', None, mine)[0] == 200); pg.goto(A); in_app()
    # a forgotten PIN: the code is on that person's own bot
    pg.click('#whoBtn'); w(200); pg.click('.pline:has-text("Sign Out")'); pg.wait_for_selector('#pick:visible'); pg.click('#faces button >> nth=1'); w(1500); in_app(); w(1500); ok('no PIN, straight in', pg.inner_text('#whoBtn') == 'Sam')
    pg.click('#whoBtn'); w(200); pg.click('.pline:has-text("Sign Out")'); pg.wait_for_selector('#pick:visible'); pg.click('#faces button >> nth=0'); pg.wait_for_selector('#pin:visible'); said.clear(); pg.click('#forgot'); pg.wait_for_selector('#form:visible', timeout=40000); w(500); shot('code')
    ok('on the right bot', said and said[-1][0] == 'Robin'); ok('still out', get('/api/notes', None, pw())[0] == 401)
    pg.fill('#code', said[-1][1]); pg.click('#form button'); in_app(); ok('in by the code', get('/api/profiles', None, pw())[1]['active'] == 'main')
    # and straight to choosing another, once, only in this browser
    ok('a code is for a new PIN, not for leaving it unasked', get('/api/profiles', {'op': 'asks', 'id': 'main', 'on': False}, pw())[0] == 400)
    pg.wait_for_selector('.pask .ppin'); ok('asked for a new PIN, not the old one', pg.locator('.pask .ppin').count() == 2); shot('forgot')
    c3 = b.new_context(); p3 = c3.new_page(); p3.goto(A + '/?in=' + ticket()); p3.wait_for_selector('#whoBtn:visible'); other = p3.evaluate("localStorage.getItem('deskbudaiPass')")
    ok('not from another browser', not get('/api/profiles', None, other)[1]['forgot'] and get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '', 'pin': '9999'}, other)[0] == 400); c3.close()
    ok("nor anyone else's", get('/api/profiles', {'op': 'pin', 'id': sam, 'old': '', 'pin': '9999'}, pw())[0] == 400)
    pg.fill('.ppin >> nth=0', '1234'); pg.fill('.ppin >> nth=1', '1234'); pg.click('.pask .primary'); w(900); ok('changed', not pg.locator('.pask').count() and not pg.inner_text('#prErr'))
    ok('only once', get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '', 'pin': '9999'}, pw())[0] == 400 and get('/api/profiles', {'op': 'pin', 'id': 'main', 'old': '1234', 'pin': '1234'}, pw())[0] == 200)
    # somebody new, from the sign-in screen
    ok('adding needs a pass', get('/api/login/add', {'name': 'x'})[0] == 401)
    pg.click('#whoBtn'); w(200); pg.click('.pline:has-text("Sign Out")'); pg.wait_for_selector('#pick:visible'); pg.click('#add'); w(500); shot('new'); pg.fill('#newName', 'Alex'); pg.fill('#newPin', '2468'); pg.fill('#newPin2', '2468'); pg.click('#newGo'); pg.wait_for_selector('#whoBtn:has-text("Alex")', timeout=40000); w(1500)
    ok('added and signed in', pg.is_visible('.vw-first') or pg.is_visible('h2:has-text("How Would You Like to Start?")')); pg.click('button:has-text("Continue With Basic")'); w(1500); ok('then the wizard', pg.is_visible('#wizard')); ok('back to the first', get('/api/login/as', {'id': 'main', 'pin': '1234'}, pw())[0] == 200); w(2500); pg.goto(A); in_app()
    # five wrong ones and it waits
    r = [get('/api/login/as', {'id': 'main', 'pin': '0000'}, pw()) for _ in range(5)]; ok('too many', 'too many' in get('/api/login/as', {'id': 'main', 'pin': '1234'}, pw())[1]['error'])
    # removing somebody
    pg.click('#whoBtn'); w(200); pg.click('.pline:has-text("Manage")'); w(400); pg.click('#prList .prow:has-text("Sam")'); w(200); pg.fill('#prCard .ppin', '5678'); pg.click('#prCard .danger'); w(700); ok('removed', not os.path.exists(f) and pg.locator('#prList .prow').count() == 2)
    # a damaged file: the PINs are gone, so nobody is signed in by it
    open(E + 'deskbot_profiles.json', 'w').write('{not json'); os.system("pkill -f -- '--config deskbot_config.json'"); w(1500)
    import subprocess; v = dict(os.environ, DESKBOT_DRYRUN='1', DESKBOT_LOGIN='1', HOME=E); z = subprocess.Popen([os.path.dirname(os.path.abspath(__file__)) + '/../../target/app-test/release/deskbot-bridge', '--config', 'deskbot_config.json'], cwd=E, env=v, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); w(2500)
    r = get('/api/login/who', None, pw()); ok('a damaged file signs nobody in', r[1].get('lost') and r[1]['out'] and get('/api/notes', None, pw())[0] == 401); pg.goto(A + '/?in=' + ticket()); pg.wait_for_selector('#pick:visible'); ok('and says so', 'PINs are gone' in pg.inner_text('#err')); z.terminate()
    ok('no errors', not errs); print(errs) if errs else 0; b.close()
