# Message Animations: the panel under Connectivity > Intercom keeps its choices, Play says what's wrong, and it fits:
# tools/app-test/run.sh message_animations.py  (SHOTS=dir saves pictures)
from helpers import ok, client
import json, os, time
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; api = client(A); SHOTS = os.environ.get('SHOTS')
NAMES = ('message', 'note', 'alert', 'announce', 'joined', 'box'); SIZES = [2, 2, 1, 3, 6, 1]
USUAL = {'on': True, 'bots': True, 'desk': True, 'speed': 100, 'often': 100, 'pick': 0, 'repeat': True, 'skip': True, 'full': True, 'windows': True, 'parts': 63, **{f'{k}_{p}': 0 for k in ('like', 'dislike') for p in NAMES}}
kept = lambda: json.load(open(E + 'deskbot_config.json')).get('post_anim') or {}
api('/api/intercom', {'op': 'set', 'on': True}); ok('told with the Intercom', api('/api/intercom').get('anim') == USUAL)
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er = []
    pg = b.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', device_scale_factor=2 if SHOTS else 1, reduced_motion='reduce').new_page(); pg.on('pageerror', lambda e: er.append(str(e))); pg.set_default_timeout(6000); w = pg.wait_for_timeout
    def show(): pg.goto(A); w(2000); pg.click('nav [data-s=companion]'); w(500); pg.click('#subs-companion button:has-text("Animations")'); w(900); pg.evaluate("anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); anMore.open = true; document.getElementById('an-news').open = true; setTimeout(() => {})")
    def press(s): pg.click(s); w(500)
    G = lambda k: f'[data-pst={k}]'
    D = lambda part: f'#an-news details[data-part={part}]'
    pill = lambda part: pg.inner_text(D(part) + ' > summary .pill')
    isopen = lambda s: pg.evaluate("s => document.querySelector(s).open", s)
    show(); ok('with the announcements', pg.is_visible(D('message')))
    ok('the rows', [pg.locator(D(n) + ' .play').count() for n in NAMES] == SIZES and [pill(n) for n in NAMES] == ['All 2 On', 'All 2 On', 'On', 'All 3 On', 'All 6 On', 'On'])
    if SHOTS:
        for m in ('light', 'dark'):
            pg.evaluate("m => { document.documentElement.dataset.mode = m; document.querySelectorAll('#an-news details').forEach((d) => d.open = ['message', 'announce'].includes(d.dataset.part)); document.activeElement.blur(); }", m)
            pg.set_viewport_size({'width': 1300, 'height': 1000}); h = pg.evaluate("Math.ceil(document.getElementById('an-news').getBoundingClientRect().bottom + document.querySelector('main').scrollTop + 24)")
            pg.set_viewport_size({'width': 1300, 'height': h}); w(400); pg.screenshot(path=f'{SHOTS}/Message Animations open ({m}).png')
        pg.set_viewport_size({'width': 1300, 'height': 1000}); pg.evaluate("document.documentElement.dataset.mode = 'light'")
    pg.evaluate("document.querySelectorAll('#an-news details').forEach((d) => d.open = true)")
    press(G('dislike-message1')); ok('a dislike is kept', kept()['dislike_message'] == 2 and pill('message') == '1 of 2 On' and isopen('#an-news') and isopen(D('message')))
    press(G('like-message1')); ok('a like instead', (kept()['like_message'], kept()['dislike_message']) == (2, 0) and pg.get_attribute(G('dislike-message1'), 'aria-pressed') == 'false')
    pg.evaluate("['like-joined0', 'like-joined1', 'dislike-joined2', 'like-joined0'].forEach((k) => document.querySelector(`[data-pst=${k}]`).click())"); w(900); ok('quick presses all count', (kept()['like_joined'], kept()['dislike_joined']) == (2, 4))
    press(D('joined') + ' > summary .switch'); ok('a section off, and it stays open', kept()['parts'] == 63 - 16 and pill('joined') == 'Off' and isopen(D('joined')))
    def slide(id, v): pg.evaluate(f"(() => {{ const e = document.getElementById('{id}'); e.value = {v}; e.dispatchEvent(new Event('input')); }})()")
    slide('pstSpeed', 150); slide('pstOften', 30); w(900); ok('the sliders', (kept()['speed'], kept()['often']) == (150, 30) and pg.inner_text('#pstTimes') == 'About 3 times in 10' and pg.inner_text('#pstFast') == '150%')
    press('#pstSpeedReset'); ok('Reset for the speed only', (kept()['speed'], kept()['often']) == (100, 30)); press('#pstPick [data-v="2"]'); ok('How To Pick', kept()['pick'] == 2)
    for id, k in (('pstOn', 'on'), ('pstBots', 'bots'), ('pstDesk', 'desk'), ('pstRepeat', 'repeat'), ('pstSkip', 'skip'), ('pstFull', 'full'), ('pstWindows', 'windows')): (print(id, flush=True), press(f'label:has(#{id})')); ok('off: ' + k, kept()[k] is False)
    show(); ok('all still so', not pg.is_checked('#pstOn') and pill('joined') == 'Off' and pg.input_value('#pstOften') == '30')
    ok('and still open', isopen('#an-news')); press('#pstReset'); ok('Reset To Defaults', kept() == USUAL and pg.is_checked('#pstOn') and pill('joined') == 'All 6 On')
    # (Play: what the bridge says is wrong goes under the row)
    pg.route('**/api/intercom', lambda r: r.fulfill(status=400, json={'error': 'nothing here can play it'}) if 'anim_play' in (r.request.post_data or '') else r.continue_())
    press(D('message') + ' > summary b'); press(G('play-message0')); ok('Play explains', pg.inner_text('#an-news .what .err') == 'Nothing here can play it.'); pg.unroute('**/api/intercom')
    for width in (1000, 700):
        pg.set_viewport_size({'width': width, 'height': 900}); w(400); wide = pg.evaluate("(() => { const w = document.getElementById('an-news'), r = w.getBoundingClientRect().right; return [...w.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > r + 1).map((e) => e.className || e.textContent); })()"); ok(f'it fits {width} wide', not wide or print(wide))
    pg.set_viewport_size({'width': 1300, 'height': 1000})
    for q in ('pigeon post', 'message animations'):
        pg.fill('#settingsSearch', q); w(400); ok('Search Settings: ' + q, 'Animations' in pg.inner_text('#ssPop'))
    # what screens are told: a stand-in bot and Companion that can play them, and what goes with an announcement and with Play
    import asyncio, threading, websockets
    class Screen:
        def __init__(s, **hello): s.hello, s.got = hello, []; threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); time.sleep(1)
        async def run(s):
            async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as ws:
                await ws.send(json.dumps({'t': 'hello', 'token': 'test-token-123', 'bin': 2, 'more': True, 'ic': True, **s.hello}))
                async for m in ws:
                    if isinstance(m, str): s.got.append(json.loads(m))
        def cards(s): return [m for m in s.got if m['t'] == 'card' and m.get('k')]
    api('/api/intercom', {'op': 'anim', 'change': {**USUAL, 'dislike_announce': 5, 'speed': 150}}); play = lambda part, n: api('/api/intercom', {'op': 'anim_play', 'part': part, 'n': n})
    for part in ('message', 'box', 'joined'): press(D(part) + ' > summary b') if not isopen(D(part)) else None
    press(G('play-message0')); w(500); ok('nothing on: Play says so', 'nothing on to play it' in pg.inner_text('#an-news .what .err')); bot = Screen(name='deskbot', post=True); old = Screen(name='desktop')
    api('/api/intercom', {'op': 'announce', 'text': 'Tea is ready'}); w(1500); c = bot.cards()[-1]; ok('the one that is not disliked, at that speed', c.get('film') == [7, 0, 150, 7, 0, 0] or print(c)); ok('an older one gets only the card', old.cards() and 'film' not in old.cards()[-1] or print(old.cards()))
    n = len(bot.cards()); play('alert', 0); w(700); c = bot.cards()[-1]; ok('Play: sent, then in, on what can play it', len(bot.cards()) > n and c['film'][:2] == [5, 2] and 'JUST A TRY' in c['head'] or print(c)); n = len(bot.cards()); play('alert', 0); w(700); ok('and again', len(bot.cards()) == n + 1)
    press(G('play-box0')); w(400); ok('the chat box needs the Companion', 'open' in pg.inner_text('#an-news .what .err'))
    ok('no script errors', not er or print(er)); b.close()
