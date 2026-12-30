# No Internet: its group on the Animations page keeps its choices, Play plays one, and when the internet goes every screen is
# told the same: tools/app-test/run.sh no_internet.py   (SHOTS=dir saves pictures; the bridge looks every ten seconds)
from helpers import ok, client
import asyncio, json, os, threading, time, websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; api = client(A); SHOTS = os.environ.get('SHOTS')
USUAL = {'on': True, 'bots': True, 'desk': True, 'chat': True, 'sounds': True, 'speed': 100, 'stay': 20, 'pick': 0, 'repeat': True, 'full': True, 'windows': True, 'off': 0, 'like': 0, 'dislike': 0}
kept = lambda: json.load(open(E + 'deskbot_config.json')).get('no_net') or {}
class Screen:
    def __init__(s, **hello): s.hello, s.got = hello, []; threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); time.sleep(1)
    async def run(s):
        async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as ws:
            await ws.send(json.dumps({'t': 'hello', 'token': 'test-token-123', 'bin': 2, 'more': True, 'ic': True, **s.hello}))
            async for m in ws:
                if isinstance(m, str): s.got.append(json.loads(m))
    def net(s): return [m for m in s.got if m['t'] == 'net']
def wait(f, t=35):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.1)
    return False
line = lambda s: open('/tmp/stand/internet', 'w').write(s)
line('here')
ok('as usual to begin with', api('/api/nonet') == {**USUAL, 'down': False})
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er = []
    pg = b.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', device_scale_factor=2 if SHOTS else 1, reduced_motion='reduce').new_page(); pg.on('pageerror', lambda e: er.append(str(e))); pg.set_default_timeout(6000); w = pg.wait_for_timeout
    def show(): pg.goto(A); w(2000); pg.click('nav [data-s=companion]'); w(500); pg.click('#subs-companion button:has-text("Animations")'); w(900); pg.click('#an-net > summary b'); w(400)
    def press(s): pg.click(s); w(500)
    G = lambda k: f'[data-net={k}]'
    pill = lambda: pg.inner_text('#an-net > summary .pill')
    show(); ok('five of them, all on', pg.locator('#an-net .play').count() == 5 and pill() == 'All 5 On')
    if SHOTS:
        for m in ('light', 'dark'): pg.evaluate("m => { document.documentElement.dataset.mode = m; document.activeElement.blur(); document.getElementById('an-net').scrollIntoView(); }", m); w(400); pg.locator('#an-net').screenshot(path=f'{SHOTS}/No Internet ({m}).png')
    press(G('dislike-1')); ok('a dislike', kept()['dislike'] == 2 and pill() == '4 of 5 On'); press(G('like-1')); ok('a like instead', (kept()['like'], kept()['dislike']) == (2, 0))
    press(f'label:has({G("on-4")})'); ok('one switched off', kept()['off'] == 16 and pill() == '4 of 5 On')
    for id, k in (('netBots', 'bots'), ('netDesk', 'desk'), ('netChat', 'chat')): press(f'#an-net label:has(#{id})'); ok('off: ' + k, kept()[k] is False)
    pg.evaluate("(() => { netStay.value = 45; netStay.dispatchEvent(new Event('input')); })()"); w(900); ok('how long it stays', kept()['stay'] == 45 and pg.inner_text('#netSecs') == '45 seconds')
    press('#an-net > summary .switch'); ok('the group off', kept()['on'] is False and pill() == 'Off')
    show(); ok('all still so', pill() == 'Off' and not pg.is_checked('#netChat') and pg.input_value('#netStay') == '45')
    pg.evaluate("netReset.click()"); w(700); ok('Reset To Defaults', kept() == USUAL and pill() == 'All 5 On')
    press(G('play-2')); ok('nothing on: Play says so', 'nothing on to play it' in pg.inner_text('#an-net .what .err'))
    old = Screen(name='deskbot'); press(G('play-2')); ok('nor can older firmware', 'update it first' in pg.inner_text('#an-net .what .err') or print(pg.inner_text('#an-net .what .err')))
    desk = Screen(name='desktop', companion='desk', net=True); api('/api/nonet', {'change': {'speed': 200}}); desk.got.clear(); press(G('play-2')); ok('Play', desk.net() and (desk.net()[0]['up'], desk.net()[0]['film'], desk.net()[0]['speed']) == (False, 3, 200) or print(desk.net()))
    ok('and it is put right', wait(lambda: len(desk.net()) == 2 and desk.net()[1]['up'] and desk.net()[1]['film'] == 3, 8)); ok('no script errors', not er or print(er)); b.close()
# the internet really goes: only one of the Lighthouse and the Jungle may play
api('/api/nonet', {'change': {**USUAL, 'off': 0b10101}}); desk.got.clear(); line('gone')
ok('it goes', wait(lambda: desk.net())); m = desk.net()[0]; ok('one of those that may', m['up'] is False and m['film'] in (2, 4) and m['chat'] is True or print(m)); ok('the app knows', api('/api/nonet')['down'] is True)
ok('older firmware hears nothing of it', not old.net()); late = Screen(name='desktop', companion='desk', net=True); ok('one that comes late has only the words', [(x['up'], x['film']) for x in late.net()] == [(False, 0)] or print(late.net()))
late.got.clear(); line('here'); ok('and it is back', wait(lambda: late.net()) and (late.net()[0]['up'], late.net()[0]['film']) == (True, m['film'])); time.sleep(1)
ok('not said in words as well', not [x for x in late.got if x['t'] == 'news']); ok('once', len(late.net()) == 1)
api('/api/nonet', {'change': {'on': False}}); late.got.clear(); line('gone'); ok('switched off: only the words', wait(lambda: late.net()) and late.net()[0]['film'] == 0); line('here'); ok('and Back Online as before', wait(lambda: [x for x in late.got if x['t'] == 'news' and x['head'] == 'BACK ONLINE']))
