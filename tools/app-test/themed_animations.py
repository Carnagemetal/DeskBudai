# Themed and Update Animations, the page: every choice is kept and reaches every Companion, and its Reset leaves Group Animations
# alone: tools/app-test/run.sh themed_animations.py  (SHOTS=dir saves pictures)
from helpers import ok, client
import json, os
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; api = client(A); SHOTS = os.environ.get('SHOTS')
kept = lambda: json.load(open(E + 'deskbot_config.json'))['desktop']['group_anim']
co = lambda **m: api('/api/companions', m)
USUAL = {'big_on': True, 'big_box': True, 'big_every': 20, 'big_speed': 100, 'big_pick': 0, 'big_sound': False, 'take': 255, 'take_each': {}, 'off': 0, 'box_size': 1, 'box_idle': 5, 'move': True, 'parts': 127, 'like_updates': 0, 'dislike_updates': 0, 'like_calls': 0, 'dislike_calls': 0}
mine = lambda: {k: kept()[k] for k in USUAL}
# the sections, and the numbers in them (desktop/src/grp/update/gather.rs: `section`)
SECTIONS = {'Update Classics': list(range(11)), 'Wild West': [15, 16, 17], 'Samurai': [13, 14], 'Machines': [18, 12, 11], 'Games': list(range(19, 25)), 'The Hive Ship': [25, 26, 27], 'Machine From Tomorrow': [28, 29], 'The Long Road': [30, 31, 32, 33], 'The Winter Crown': [34, 35, 36, 37], 'Longship': [38, 39, 40, 41, 42]}
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er = []
    pg = b.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', device_scale_factor=2 if SHOTS else 1, reduced_motion='reduce').new_page(); pg.on('pageerror', lambda e: er.append(str(e))); pg.set_default_timeout(6000); w = pg.wait_for_timeout
    # (it says it works on Windows only, here: the page is looked at as it is there)
    pg.route('**/api/state*', lambda r: (lambda x, j: (j.get('desktop', {}).update(supported=True, on=True), r.fulfill(response=x, json=j)))(*(lambda x: (x, x.json()))(r.fetch())))
    def show(): pg.goto(A); w(2000); pg.click('nav [data-s=companion]'); w(500); pg.click('#subs-companion button:has-text("Animations")'); w(900); pg.evaluate("anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); document.querySelectorAll('#anAll details').forEach((d) => d.open = true)"); w(300)
    def press(s): pg.click(s); w(500)
    opened = lambda l: pg.evaluate("l => { anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); anMore.open = true; document.getElementById('an-themed').open = true; document.querySelectorAll('#an-themed details').forEach((d, i) => d.open = !l || l.includes(i)); }", l)
    G = lambda k: f'[data-grp={k}]'; D = lambda i: f'#an-themed details[data-part=theme{i}]'; pill = lambda i: pg.inner_text(D(i) + ' > summary .pill'); flip = lambda id: press(f'label:has(#{id})')
    down = lambda id: pg.eval_on_selector_all(f'#{id} [aria-pressed=true]', 'l => l.map((e) => e.textContent)')
    show(); ok('its page', pg.inner_text('#s-companion > h1') == 'Animations' and pg.is_visible('#an-themed'))
    ok('it can be set with nobody joined', pg.is_enabled('#bigSpeed') and pg.is_enabled('#bigOn') and not pg.is_disabled(G('take9')))
    if SHOTS:
        for m in ('light', 'dark'):
            pg.evaluate("m => { document.documentElement.dataset.mode = m; document.activeElement.blur(); }", m); opened([0, 4]); pg.set_viewport_size({'width': 1300, 'height': 1000})
            h = pg.evaluate("Math.ceil(document.getElementById('an-themed').getBoundingClientRect().bottom + document.querySelector('main').scrollTop + 24)"); pg.set_viewport_size({'width': 1300, 'height': h}); pg.evaluate("document.querySelector('main').scrollTop = 0"); w(400); pg.screenshot(path=f'{SHOTS}/Themed And Update Animations ({m}).png')
        pg.set_viewport_size({'width': 1300, 'height': 1000}); pg.evaluate("document.documentElement.dataset.mode = 'light'")
    opened(None)
    ok('the sections', pg.eval_on_selector_all('#an-themed details > summary > b', 'l => l.map((e) => e.textContent)') == ['Calling Guests In', *SECTIONS] and [pill(i) for i in range(10)] == [f'All {len(l)} On' for l in SECTIONS.values()])
    ok('and the 43 in them, each once', [pg.eval_on_selector_all(D(i) + ' .play', "l => l.map((e) => +e.dataset.grp.replace('play-updates', ''))") for i in range(10)] == list(SECTIONS.values()))
    for id, k in (('bigOn', 'big_on'), ('bigBox', 'big_box'), ('bigMove', 'move')): flip(id); ok('off: ' + k, kept()[k] is False); flip(id)
    flip('bigSound'); ok('sounds, off till they are asked for', kept()['big_sound'] is True)
    for id, left in (('bigUpdates', 127 - 16), ('bigFun', 127 - 32)): flip(id); ok('off: ' + id, kept()['parts'] == left); flip(id)
    def slide(id, v): pg.evaluate(f"(() => {{ const e = document.getElementById('{id}'); e.value = {v}; e.dispatchEvent(new Event('input')); }})()")
    slide('bigSpeed', 150); slide('bigEvery', 1); w(900); ok('the sliders', (kept()['big_speed'], kept()['big_every'], kept()['speed'], kept()['every']) == (150, 60, 100, 5) and pg.inner_text('#bigOften') == 'About every hour' and pg.inner_text('#bigFast') == '150%')
    press('#bigPick [data-v="2"]'); ok('How To Pick, of their own', (kept()['big_pick'], kept()['pick']) == (2, 0))
    # how many take part
    ok('How Many Take Part: whatever suits it', down('bigTake') == ['Whatever Suits It Best'] and not pg.is_visible('#bigNumber')); press('#bigTake [data-v="0"]'); ok('whoever is there', kept()['take'] == 0 and down('bigTake') == ['Whoever Is There'])
    press('#bigTake [data-v="-1"]'); ok('a number: 4 to begin with', kept()['take'] == 4 and down('bigTake') == ['Choose A Number'] and down('bigNumber') == ['4'] and pg.locator('#bigNumber button').count() == 8); press('#bigNumber [data-v="6"]'); ok('or another', kept()['take'] == 6 and down('bigNumber') == ['6'])
    pg.select_option(G('take9'), '8'); pg.select_option(G('take24'), '1'); w(700); ok('one of its own for an animation', kept()['take_each'] == {'9': 8, '24': 1}); pg.select_option(G('take24'), '0'); w(500); ok('and back to Auto', kept()['take_each'] == {'9': 8} and pg.input_value(G('take9')) == '8')
    # how big it is in the chat box
    ok('Size In The Chat Box: big when idle, after 5 minutes', (down('bigSize'), down('bigIdle')) == (['Big When Idle'], ['5 Min'])); press('#bigIdle [data-v="15"]'); press('#bigSize [data-v="2"]')
    ok('always big, and then it does not matter when it is idle', (kept()['box_size'], kept()['box_idle']) == (2, 15) and not pg.is_visible('#bigIdle')); press('#bigSize [data-v="0"]'); ok('or small', kept()['box_size'] == 0 and down('bigSize') == ['Small'])
    # liked, disliked, and a section off
    press(G('like-updates10')); press(G('dislike-updates3')); press(G('dislike-updates24')); ok('liked and disliked', (kept()['like_updates'], kept()['dislike_updates']) == (1 << 10, 1 << 3 | 1 << 24) and (pill(0), pill(4)) == ('10 of 11 On', '5 of 6 On')); press(G('like-updates3')); ok('and changed over', (kept()['like_updates'], kept()['dislike_updates']) == (1 << 10 | 1 << 3, 1 << 24))
    press(G('dislike-updates42')); press(G('like-updates33')); ok('past the 32nd as well', (kept()['like_updates'], kept()['dislike_updates']) == (1 << 10 | 1 << 3 | 1 << 33, 1 << 24 | 1 << 42) and pill(9) == '4 of 5 On' and pill(4) == '5 of 6 On'); press(G('like-updates42')); press(G('like-updates33')); press(G('like-updates42')); ok('and back', (kept()['like_updates'], kept()['dislike_updates']) == (1 << 10 | 1 << 3, 1 << 24))
    press(D(9) + ' > summary .switch'); ok('the last section off', kept()['off'] == 1 << 9 and pill(9) == 'Off'); press(D(9) + ' > summary .switch')
    press(D(1) + ' > summary .switch'); ok('a section off, and it stays open', kept()['off'] == 2 and pill(1) == 'Off' and pg.evaluate("document.querySelector('#an-themed details[data-part=theme1]').open"))
    show(); ok('all still so', pill(1) == 'Off' and pg.input_value('#bigEvery') == '1' and down('bigNumber') == ['6'] and pg.input_value(G('take9')) == '8')
    # Play (only what's asked for is looked at: the bridge's own side is tested in group_updates.py)
    sent = []
    def caught(r):
        m = r.request.post_data_json or {}
        if m.get('op') != 'group_play': return r.continue_()
        sent.append(m); r.fulfill(status=400, json={'error': 'one of your Companions is busy'}) if m['n'] else r.fulfill(json={'ok': True})
    pg.route('**/api/companions', caught); opened(None); press(G('play-updates0')); press(G('play-updates10')); ok('Play: just for fun, and what it says if it cannot', sent == [{'op': 'group_play', 'part': 'big', 'n': n} for n in (0, 10)] and pg.inner_text('#an-themed .what .err') == 'One of your Companions is busy.')
    # Calling Guests In: ten, with Play, Like and Dislike, and no number
    C = '#an-themed details[data-part=calls]'; cp = lambda: pg.inner_text(C + ' > summary .pill')
    ok('Calling Guests In: ten, and no number', pg.locator(C + ' .play').count() == 10 and pg.locator(C + ' select').count() == 0 and cp() == 'All 10 On'); sent.clear(); press(G('play-calls9')); ok('Play', sent == [{'op': 'group_play', 'part': 'calls', 'n': 9}] or print(sent))
    press(G('dislike-calls3')); press(G('like-calls0')); ok('liked and disliked', (kept()['like_calls'], kept()['dislike_calls'], cp()) == (1, 8, '9 of 10 On')); press(C + ' > summary .switch'); ok('and off', kept()['parts'] == 63 and cp() == 'Off')
    flip('bigFun'); sent.clear(); press(G('play-updates0')); ok('with only updates on: as it is for one', sent == [{'op': 'group_play', 'part': 'updates', 'n': 0}]); pg.unroute('**/api/companions', caught)
    co(op='group_anim', change={'speed': 60, 'on': False, 'dislike_idle': 2}); w(1200); press('#bigReset'); ok('Reset To Defaults, and it leaves the other page alone', mine() == USUAL and (kept()['speed'], kept()['on'], kept()['dislike_idle']) == (60, False, 2) and pill(1) == 'All 3 On' and pg.input_value(G('take9')) == '0' or print(kept()))
    for width in (1000, 700):
        pg.set_viewport_size({'width': width, 'height': 900}); w(300); opened(None); wide = pg.evaluate("(() => { const w = document.getElementById('an-themed'), r = w.getBoundingClientRect().right; return [...w.querySelectorAll('*')].filter((e) => e.getBoundingClientRect().right > r + 1).map((e) => e.className + ' | ' + e.textContent.slice(0, 40) + ' | ' + Math.round(e.getBoundingClientRect().right - r)); })()"); ok(f'it fits a window {width} wide', not wide or print(wide))
    pg.set_viewport_size({'width': 1300, 'height': 1000})
    for q in ('storm voyage', 'fishing rod', 'calling guests in', 'coast road', 'move windows into place', 'how many take part', 'shield wall', 'size in the chat box'): pg.fill('#settingsSearch', q); w(400); ok('Search Settings: ' + q, 'Animations' in pg.inner_text('#ssPop') or print(pg.inner_text('#ssPop')))
    ok('no script errors', not er or print(er)); b.close()
