# Group Animations: the page's choices are kept and reach every Companion, Play goes to a group that's joined, and what one
# Companion says about playing together goes to its own group only: tools/app-test/run.sh group_animations.py  (SHOTS=dir saves pictures)
from helpers import ok, client
import asyncio, json, os, threading, time
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; api = client(A); SHOTS = os.environ.get('SHOTS')
PARTS = ('idle', 'moves', 'chat', 'side', 'updates', 'big', 'calls')
USUAL = {'on': True, 'speed': 100, 'every': 5, 'big_on': True, 'big_box': True, 'big_every': 20, 'big_speed': 100, 'big_pick': 0, 'big_sound': False, 'take': 255, 'take_each': {}, 'off': 0, 'box_size': 1, 'box_idle': 5, 'pick': 0, 'repeat': True, 'skip': True, 'full': True, 'windows': True, 'move': True, 'parts': 127, **{f'{k}_{p}': 0 for k in ('like', 'dislike') for p in PARTS}}
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
class Desk:
    def __init__(s, id):
        s.id, s.got, s.up = id, [], threading.Event()
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); s.up.wait(4); time.sleep(.4)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        try:
            async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as s.w:
                await s.w.send(json.dumps({'t': 'hello', 'name': 'desktop', 'token': 'test-token-123', 'bin': 2, 'more': True, 'all': True, 'ic': True, 'post': True, 'companion': s.id}))
                async for m in s.w:
                    if not isinstance(m, str): continue
                    m = json.loads(m); s.got.append(m)
                    if m['t'] == 'hello_ok': await s.w.send(json.dumps({'t': 'desk_state', 'size': 280, 'edge': True, 'eye': -1, 'theme': 2, 'mics': []})); s.up.set()
        except websockets.ConnectionClosed: pass
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps({'t': 'group', **m})), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
    def end(s): asyncio.run_coroutine_threadsafe(s.w.close(), s.loop)
co = lambda **m: api('/api/companions', m)
kept = lambda: json.load(open(E + 'deskbot_config.json'))['desktop'].get('group_anim')
bare = lambda m: {k: v for k, v in m.items() if k != 't'}
one = Desk('desk'); ok('told as it connects', [bare(m) for m in one.of('group_set')] == [USUAL])
ok('nobody to play it', 'joined yet' in co(op='group_play', part='idle', n=0).get('error', ''))
for _ in range(2): co(op='add')
two, out = Desk('desk2'), Desk('desk3'); trio = (one, two, out)
def clear():
    for d in trio: d.got.clear()
def heard(t): time.sleep(.4); return [d.id for d in trio if d.of(t)]
ok('not joined', api('/api/companions')['joined'] is False)
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er = []
    pg = b.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', device_scale_factor=2 if SHOTS else 1, reduced_motion='reduce').new_page(); pg.on('pageerror', lambda e: er.append(str(e))); pg.set_default_timeout(6000); w = pg.wait_for_timeout
    # (it says it works on Windows only, here: the page is looked at as it is there)
    pg.route('**/api/state*', lambda r: (lambda x, j: (j.get('desktop', {}).update(supported=True, on=True), r.fulfill(response=x, json=j)))(*(lambda x: (x, x.json()))(r.fetch())))
    def show(): pg.goto(A); w(2000); pg.click('nav [data-s=companion]'); w(500); pg.click('#subs-companion button:has-text("Animations")'); w(900); pg.evaluate("anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); document.getElementById('an-together').open = true"); w(300)
    def press(s): pg.click(s); w(500)
    G = lambda k: f'[data-grp={k}]'
    pill = lambda part: pg.inner_text(f'#an-together details[data-part={part}] > summary .pill')
    show(); ok('its page', pg.inner_text('#s-companion > h1') == 'Animations' and pg.is_visible('#an-together'))
    ok('one Animations sub-tab', pg.eval_on_selector_all('#subs-companion button', 'l => l.map((e) => e.dataset.e)') == [f'companion:{n}' for n in (0, 1, 2, 3, 4)])
    ok('it can be set with nobody joined, and says when they play', pg.is_enabled('#grpSpeed') and pg.is_visible('#grpAlone'))
    press('#an-together details[data-part=idle] > summary b'); press(G('play-idle0')); ok('Play explains', 'joined yet' in pg.inner_text('#an-together .what .err')); press('#an-together details[data-part=idle] > summary b')
    two.say(do='join', to='desk', col=1, row=0); ok('joined', wait(lambda: api('/api/companions')['joined'])); w(1200); ok('and the page knows', not pg.is_visible('#grpAlone') and not pg.locator('#an-together .what .err').count())
    if SHOTS:
        def snap(name, parts):
            for m in ('light', 'dark'):
                pg.evaluate("m => document.documentElement.dataset.mode = m", m); pg.evaluate("l => { document.querySelectorAll('#an-together details').forEach((d) => d.open = l.includes(d.dataset.part)); document.activeElement.blur(); }", parts)
                pg.set_viewport_size({'width': 1300, 'height': 1000}); h = pg.evaluate("Math.ceil(document.getElementById('an-together').getBoundingClientRect().bottom + document.querySelector('main').scrollTop + 24)")
                pg.set_viewport_size({'width': 1300, 'height': max(h, 800)}); pg.evaluate("document.querySelector('main').scrollTop = 0"); w(400); pg.screenshot(path=f'{SHOTS}/{name} ({m}).png')
            pg.set_viewport_size({'width': 1300, 'height': 1000}); pg.evaluate("document.documentElement.dataset.mode = 'light'")
        snap('Settings, sections closed', []); snap('Settings, Idle Together and Chat Box open', ['idle', 'chat'])
    pg.evaluate("document.querySelectorAll('#an-together details').forEach((d) => d.open = true)")
    ok('the rows', [pg.locator(f'#an-together details[data-part={p}] .play').count() for p in PARTS[:4]] == [8, 11, 10, 9] and [pill(p) for p in PARTS[:4]] == ['All 8 On', 'All 11 On', 'All 10 On', 'All 9 On'])
    ok('Hop Down is after Heave Ho, as number 7', pg.eval_on_selector_all('#an-together details[data-part=chat] .play', 'l => l.map((e) => e.dataset.grp.slice(9)).join("")') == '0123789456' and pg.get_attribute(G('play-chat7'), 'aria-label') == 'Play Hop Down')
    clear(); press(G('dislike-idle1')); ok('a dislike is kept, and all are told', kept()['dislike_idle'] == 2 and heard('group_set') == ['desk', 'desk2', 'desk3'] and bare(out.of('group_set')[-1]) == {**USUAL, 'dislike_idle': 2} and pill('idle') == '7 of 8 On')
    press(G('like-idle1')); ok('a like instead', (kept()['like_idle'], kept()['dislike_idle']) == (2, 0) and pg.get_attribute(G('dislike-idle1'), 'aria-pressed') == 'false'); press(G('dislike-idle1')); ok('and the other way', (kept()['like_idle'], kept()['dislike_idle']) == (0, 2))
    pg.evaluate("['like-side0', 'like-side1', 'dislike-side2', 'like-side0'].forEach((k) => document.querySelector(`[data-grp=${k}]`).click())"); w(900); ok('quick presses all count', (kept()['like_side'], kept()['dislike_side']) == (2, 4))
    was = pg.evaluate("document.querySelector('#an-together details[data-part=side]').open"); press('#an-together details[data-part=side] > summary .switch'); ok('a section off, and it stays open', kept()['parts'] == 127 - 8 and pill('side') == 'Off' and pg.evaluate("document.querySelector('#an-together details[data-part=side]').open") == was)
    def slide(id, v): pg.evaluate(f"(() => {{ const e = document.getElementById('{id}'); e.value = {v}; e.dispatchEvent(new Event('input')); }})()")
    slide('grpSpeed', 150); slide('grpEvery', 7); w(900); ok('the sliders', (kept()['speed'], kept()['every']) == (150, 1) and pg.inner_text('#grpOften') == 'About every minute' and pg.inner_text('#grpFast') == '150%')
    press('#grpSpeedReset'); ok('Reset for the speed', kept()['speed'] == 100 and pg.inner_text('#grpFast') == '100%, as it comes'); press('#grpPick [data-v="2"]'); ok('How To Pick', kept()['pick'] == 2)
    for id, k in (('grpOn', 'on'), ('grpRepeat', 'repeat'), ('grpSkip', 'skip'), ('grpFull', 'full'), ('grpWindows', 'windows')): press(f'label:has(#{id})'); ok('off: ' + k, kept()[k] is False)
    show(); ok('all still so', not pg.is_checked('#grpOn') and pill('side') == 'Off' and pg.input_value('#grpEvery') == '7'); two.end(); w(400); two = Desk('desk2'); trio = (one, two, out); ok('and as one connects', bare(two.of('group_set')[0]) == kept()); wait(lambda: api('/api/companions')['joined'])
    co(op='group_anim', change={'big_speed': 150, 'move': False, 'off': 2, 'like_updates': 1}); w(1200); press('#grpReset'); ok('Reset To Defaults, and it leaves the other page alone', kept() == {**USUAL, 'big_speed': 150, 'move': False, 'off': 2, 'like_updates': 1} and pg.is_checked('#grpOn') and pill('side') == 'All 9 On')
    pg.evaluate("document.querySelectorAll('#an-together details').forEach((d) => d.open = true)"); clear(); press(G('play-side8')); ok('Play goes to the one with the box', one.of('group_show') == [{'t': 'group_show', 'part': 3, 'n': 8}] and heard('group_show') == ['desk'] and not pg.locator('#an-together .what .err').count())
    press(G('play-idle5')); ok('Hide And Seek suits two as well', len(one.of('group_show')) == 2 and not pg.locator('#an-together .what .err').count())
    pg.set_viewport_size({'width': 1000, 'height': 900}); w(300); wide = pg.evaluate("(() => { const w = document.getElementById('an-together'), r = w.getBoundingClientRect().right; return [...w.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > r + 1).map((e) => e.className || e.textContent); })()"); ok('it fits a narrow window', not wide or print(wide)); pg.set_viewport_size({'width': 1300, 'height': 1000})
    for q in ('staring contest', 'lights out', 'group animations'):
        pg.fill('#settingsSearch', q); w(400); ok('Search Settings: ' + q, 'Animations' in pg.inner_text('#ssPop'))
    pg.evaluate("showSection('home')"); pg.evaluate("document.querySelectorAll('#an-together details').forEach((d) => d.open = false)"); pg.fill('#settingsSearch', 'staring contest'); w(300); pg.keyboard.press('Enter'); w(900); ok('and it goes there', pg.is_visible(G('play-idle4')))
    ok('no script errors', not er or print(er)); b.close()
# ---- what they say to each other
clear(); t = time.time() * 1000; one.say(do='play', part=0, n=3, seed=77, **{'with': ['desk2', 'desk3']}); ok('a game: the group, not the one outside', heard('group_play') == ['desk', 'desk2'])
m = one.of('group_play')[0]; ok('one start time and seed', m == two.of('group_play')[0] and m['seed'] == 77 and 150 < m['at'] - t < 500 and m['with'] == ['desk2'] and (m['part'], m['n']) == (0, 3) or print(m))
clear(); two.say(do='play', part=0, n=3, seed=1); out.say(do='play', part=0, n=3, seed=1); one.say(do='play', part=0, n=60, seed=1); ok('only from the one with the box, and only a real one', heard('group_play') == [])
clear(); out.say(do='hush'); ok('an outsider hushes nobody', heard('group_hush') == []); two.say(do='hush'); ok('hush', heard('group_hush') == ['desk', 'desk2'])
clear(); two.say(do='answering', id='desk2'); one.say(do='answering', id='desk3'); ok('answering: only one of them, said by the one with the box', heard('group_answering') == []); one.say(do='answering', id='desk2'); one.say(do='answering', id=''); ok('answering', heard('group_answering') == ['desk', 'desk2'] and [m['id'] for m in two.of('group_answering')] == ['desk2', ''])
clear(); out.say(do='carry', on=True, near='desk2'); ok('carried', heard('group_carry') == ['desk', 'desk2'] and one.of('group_carry') == [{'t': 'group_carry', 'id': 'desk3', 'on': True, 'near': 'desk2'}]); clear(); two.say(do='carry', on=True); ok('not one that is joined', heard('group_carry') == [])
clear(); out.say(do='haul', on=True); two.say(do='haul', on=True); ok('the group dragged', heard('group_haul') == ['desk', 'desk2'] and one.of('group_haul') == [{'t': 'group_haul', 'id': 'desk2', 'on': True}])
# ---- Message Animations that joined ones have together
api('/api/intercom', {'op': 'set', 'on': True}); play = lambda n: api('/api/intercom', {'op': 'anim_play', 'part': 'joined', 'n': n}); cards = lambda d: [m for m in d.of('card') if m.get('k')]
for n, kind in enumerate((None, 'message', 'note', 'alert', None, 'announce')):
    clear(); play(n); time.sleep(.7); ok(f'Play: joined {n + 9}', heard('post' if kind is None else 'card') == ['desk'] and (one.of('post')[0]['film'][4] if kind is None else (cards(one)[-1]['k'], cards(one)[-1]['film'][:2], cards(one)[-1]['film'][4:])) == (n + 1 if kind is None else (kind, [0, 0], [n + 1, 0, 5 if n == 2 else 0])) or print(one.got))
api('/api/intercom', {'op': 'anim_play', 'part': 'box', 'n': 0}); clear(); api('/api/intercom', {'op': 'announce', 'text': 'Tea is ready'}); time.sleep(.8); ok('an announcement: the one with the box has it for them all', cards(one) and cards(one)[-1].get('film', [0] * 7)[4] == 6 or print(one.got))
clear(); t = time.time() * 1000; one.say(do='post', n=6, at=int(t) + 180, pace=100, words='SAM: TEA', secs=0, full=True, windows=True); time.sleep(.4); m = two.of('group_post'); ok('the rest are told, and nobody outside', heard('group_post') == ['desk2'] and m[0]['words'] == 'SAM: TEA' and abs(m[0]['at'] - t - 180) < 5 and m[0]['lead'] == 'desk' or print(m))
clear(); two.say(do='post', n=1, at=int(t)); out.say(do='post', over=1); time.sleep(.3); ok('only by the one with the box', heard('group_post') == []); one.say(do='post', over=2); ok('its words have been read', heard('group_post') == ['desk2'] and two.of('group_post')[0]['over'] == 2)
