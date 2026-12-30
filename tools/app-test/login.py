# The sign-in page. Run it with the sign-in on: DESKBOT_LOGIN=1 tools/app-test/run.sh login.py
from helpers import ok
import asyncio, hashlib, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; said = []; done = []
def get(path, body=None, cookie=None, pw=None):
    h = {'Content-Type': 'application/json', 'X-Deskbot': '1'}
    if cookie: h['Cookie'] = cookie
    if pw: h['X-Deskbot-Pass'] = pw
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=body and json.dumps(body).encode(), headers=h), timeout=5); return r.status, r.read().decode()
    except urllib.error.HTTPError as e: return e.code, e.read().decode()
async def bot():
    async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
        await w.send(json.dumps({'t': 'hello', 'name': 'deskbot', 'token': 'test-token-123', 'bin': 2}))
        async for m in w:
            m = json.loads(m) if isinstance(m, str) else {}
            if m.get('t') == 'toast' and m.get('code'): said.append(m['text'])
            if m.get('t') == 'code_done': done.append(1)
threading.Thread(target=lambda: asyncio.run(bot()), daemon=True).start(); time.sleep(1)
def ticket(ago=0):
    h = hashlib.sha256()
    for p in ['deskbot ticket', json.load(open('/tmp/e2e/deskbot_app.json'))['key'], str(int(time.time() // 60) - ago)]: h.update(len(p).to_bytes(4, 'little') + p.encode())
    return h.hexdigest()

for p in ['/api/usage', '/api/setup', '/api/integrations', '/api/profiles', '/api/sounds/hear', '/api/login/who']: ok('refused ' + p, get(p)[0] == 401)
ok('settings refused', get('/api/config', {'pages': []})[0] == 401)
ok('nothing in the state', set(json.loads(get('/api/state')[1])) == {'page_id', 'boot'})
ok('wrong pass', get('/api/usage', pw='a' * 64)[0] == 401 and get('/api/sounds/hear?pass=' + 'a' * 64)[0] == 401)
def old(): h = hashlib.sha256(); [h.update(len(p).to_bytes(4, 'little') + p.encode()) for p in ['deskbot cookie', json.load(open('/tmp/e2e/deskbot_app.json'))['key']]]; return h.hexdigest()
ok('the old cookie opens nothing', get('/api/usage', cookie='deskbudai_8798=' + old())[0] == 401)
ok('out needs a pass, as does signing in as somebody', get('/api/login/out', {})[0] == 401 and get('/api/login/as', {'id': 'main'})[0] == 401 and get('/api/login/bot', {'id': 'main'})[0] == 401)
ok('no code asked for yet', get('/api/login', {'code': '000000'})[0] == 400 and get('/api/login', {'code': ''})[0] == 400)
with sync_playwright() as p:
    b = p.chromium.launch(); errs = []
    for scheme in ['light', 'dark']:
        pg = b.new_page(viewport={'width': 900, 'height': 700}, color_scheme=scheme); pg.goto(A); pg.screenshot(path=f'/tmp/e2e/login-{scheme}.png'); pg.close()
    c = b.new_context(); pg = c.new_page(); pg.on('pageerror', lambda e: errs.append(str(e)))
    pg.goto(A + '/?in=' + 'b' * 64); pg.wait_for_selector('#ask'); ok('wrong ticket', 'run out' in pg.inner_text('#err'))
    pg.goto(A + '/?in=' + ticket(5)); pg.wait_for_selector('#ask'); ok('old ticket', 'run out' in pg.inner_text('#err'))
    pg.click('#ask'); pg.wait_for_selector('#code:visible'); time.sleep(.5)
    code = said[-1].split()[-1]; ok('the bot shows it', len(code) == 6)
    pg.fill('#code', '1' * 6 if code != '1' * 6 else '2' * 6); pg.click('#form button'); pg.wait_for_timeout(400); ok('wrong code', "isn't the code" in pg.inner_text('#err'))
    pg.click('#ask'); pg.wait_for_timeout(300); ok('not twice at once', 'moment ago' in pg.inner_text('#err'))
    pg.fill('#code', code); pg.click('#form button'); pg.wait_for_selector('#s-build', state='attached', timeout=8000); ok('in', pg.locator('#ask').count() == 0 and done)
    pg.reload(); pg.wait_for_timeout(800); ok('still in', pg.locator('#s-build').count() == 1)
    ok('no reuse', get('/api/login', {'code': code})[0] == 400)
    c2 = b.new_context(); pg = c2.new_page(); pg.goto(A + '/?in=' + ticket()); pg.wait_for_selector('#s-build', state='attached'); ok('from the icon', 'in=' not in pg.url and pg.url == A + '/')
    ok('no cookies at all', not c2.cookies() and not c.cookies())
    pw = pg.evaluate("localStorage.getItem('deskbudaiPass')"); ok('only its hash is kept', len(pw) == 64 and pw not in open('/tmp/e2e/deskbot_app.json').read() and get('/api/usage', pw=pw)[0] == 200)
    ok('not in an address', get('/api/usage?pass=' + pw)[0] == 401)
    # another program's page on this PC, at another port
    import http.server, socketserver; seen = []
    class Q(http.server.BaseHTTPRequestHandler):
        def do_GET(s): seen.append(str(s.headers)); s.send_response(200); s.send_header('Content-Type', 'text/html'); s.end_headers(); s.wfile.write(b'<p>hi')
        def log_message(s, *a): pass
    v = socketserver.TCPServer(('127.0.0.1', 0), Q); threading.Thread(target=v.serve_forever, daemon=True).start()
    p2 = c2.new_page(); p2.goto(f'http://127.0.0.1:{v.server_address[1]}/'); ok('nothing reaches another port', 'ookie' not in ''.join(seen) and pw not in ''.join(seen) and p2.evaluate('localStorage.length') == 0); p2.close()
    pg.wait_for_timeout(1500); ok('no errors', not errs); b.close()
ok('not in the log', not any(x.split()[-1] in open('/tmp/e2e/bridge.log').read() for x in said) and json.load(open('/tmp/e2e/deskbot_app.json'))['key'] not in open('/tmp/e2e/bridge.log').read())
