# The one Animations page: its six groups, and that each control above them reaches every set of animations:
# tools/app-test/run.sh animations_page.py   (SHOTS=dir saves pictures)
from helpers import ok, client
import json, os, time
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; api = client(A); SHOTS = os.environ.get('SHOTS')
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er = []
    pg = b.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', device_scale_factor=2 if SHOTS else 1, reduced_motion='reduce').new_page(); pg.on('pageerror', lambda e: er.append(str(e))); pg.set_default_timeout(6000); w = pg.wait_for_timeout
    sent = []
    # (the Companion is made out to be up, and what's sent to it is noted)
    # (and what's sent to it is kept, as the Companion keeps the chat box's and the start-up's choices)
    keeps = {'anim': {}, 'show': {}}
    def state(r):
        x = r.fetch(); j = x.json(); d = j.setdefault('desktop', {}); d.update(supported=True, on=True, connected=True)
        d.setdefault('state', {}).update({k: v for k, v in keeps.items() if v}); r.fulfill(response=x, json=j)
    pg.route('**/api/state*', state)
    def note(r):
        if r.request.method == 'POST':
            m = r.request.post_data_json; sent.append(m); r.fulfill(json={'ok': True})
            for k, v in m.items():
                for part in keeps:
                    if k.startswith(part + '_'): keeps[part][k[len(part) + 1:]] = v
        else: r.continue_()
    pg.route('**/api/desktop*', note)
    pg.goto(A); w(2500); pg.click('nav [data-s=companion]'); w(500); pg.click('#subs-companion button:has-text("Animations")'); w(1500)
    ok('the sub-tabs', pg.locator('#subs-companion button').all_inner_texts() == ['Companions', 'Size and Position', 'Pages and Appearance', 'Animations', 'Link and Help'])
    ok('its page', pg.inner_text('#s-companion > h1') == 'Animations' and pg.is_visible('#anAll') and not pg.is_visible('#anOld'))
    names = pg.eval_on_selector_all('#anAll > details.integ > summary > b', 'l => l.map((e) => e.textContent)')
    ok('More Options and six groups', names == ['More Options', 'In The Chat', 'Announcements', 'Together', 'Themed', 'Start-Up And Shutdown', 'No Internet'])
    pill = lambda g: pg.inner_text(f'#an-{g} > summary .pill')
    pills = [pill(g) for g in ('chat', 'news', 'together', 'themed', 'start')]; print(pills)
    ok('all on to begin with', all(x.startswith('All ') for x in pills))
    ok('every animation is there once', pg.locator('#anAll .play').count() == pg.locator('#anAll .play, #anOld .play').count() and pg.locator('#anOld .play').count() == 0)
    def shot(name, open_=()):
        if not SHOTS: return
        for m in ('light', 'dark'):
            pg.evaluate("([m, l]) => { document.documentElement.dataset.mode = m; document.querySelectorAll('#anAll details').forEach((d) => d.open = l.includes(d.id || d.dataset.part)); document.activeElement.blur(); }", [m, list(open_)])
            pg.set_viewport_size({'width': 1300, 'height': 1000}); w(300); h = pg.evaluate("Math.ceil(document.getElementById('anAll').getBoundingClientRect().bottom + document.querySelector('main').scrollTop + 24)")
            pg.set_viewport_size({'width': 1300, 'height': max(h, 900)}); pg.evaluate("document.querySelector('main').scrollTop = 0"); w(400); pg.screenshot(path=f'{SHOTS}/{name} ({m}).png')
        pg.evaluate("document.documentElement.dataset.mode = 'light'"); pg.set_viewport_size({'width': 1300, 'height': 1000})
    shot('1 Animations'); shot('2 Themed open', ['an-themed', 'theme1']); shot('3 More Options', ['anMore']); pg.evaluate("document.querySelectorAll('#anAll details').forEach((d) => d.open = false)")
    co = lambda: api('/api/companions').get('group_anim') or {}
    post = lambda: api('/api/intercom')['anim']
    said = lambda k: [m[k] for m in sent if k in m][-1]
    def press(s): pg.click(s); w(900)
    press('#anLively button[data-v=Calm]'); ok('Calm reaches every set', said('anim_chance') == 10 and said('anim_news') == 50 and said('show_chance') == 30 and co()['every'] == 12 and co()['big_every'] == 45 and post()['often'] == 50)
    ok('and stays pressed', pg.get_attribute('#anLively button[data-v=Calm]', 'aria-pressed') == 'true')
    pg.evaluate("(() => { anSpeed.value = 150; anSpeed.dispatchEvent(new Event('input')); })()"); w(1500)
    ok('one speed for all', said('anim_speed') == 150 and said('show_speed') == 150 and (co()['speed'], co()['big_speed'], post()['speed']) == (150, 150, 150))
    press('#anAll label:has(#anOn)'); ok('Play Animations off', said('anim_on') is False and said('show_on') is False and (co()['on'], co()['big_on'], post()['on']) == (False, False, False) and all(pill(g) == 'Off' for g in ('chat', 'news', 'together', 'themed', 'start')))
    press('#anAll label:has(#anOn)'); ok('and on', (co()['on'], co()['big_on'], post()['on']) == (True, True, True))
    press('#an-together > summary .switch'); ok('a group off', co()['parts'] & 15 == 0 and pill('together') == 'Off' and pill('themed').startswith('All'))
    press('#an-together > summary .switch'); ok('and on again', co()['parts'] & 15 == 15)
    press('#an-themed > summary .switch'); ok('Themed off', co()['off'] == 1023 and not co()['parts'] & 64 and pill('themed') == 'Off'); press('#an-themed > summary .switch'); ok('on', co()['off'] == 0 and co()['parts'] & 64)
    press('#an-news > summary .switch'); ok('Announcements off leaves the chat on', post()['parts'] == 0 and 'house' in said('anim_off') and 'clear' not in said('anim_off') and pill('news') == 'Off' and pill('chat').startswith('All'))
    press('#an-news > summary .switch'); ok('and on', post()['parts'] == 63 and said('anim_off') == [])
    press('#an-start > summary .switch'); ok('Start-Up off', said('show_start') is False and said('show_stop') is False and pill('start') == 'Off'); press('#an-start > summary .switch')
    net = lambda: api('/api/nonet'); press('#an-net > summary .switch'); ok('No Internet off, alone', net()['on'] is False and pill('net') == 'Off' and pill('chat').startswith('All')); press('#an-net > summary .switch'); ok('and on', net()['on'] and pill('net') == 'All 5 On' and net()['speed'] == 150)
    pg.click('#anMore > summary b'); w(300)
    press('#anPick button[data-v="2"]'); ok('How To Pick for all', said('anim_pick') == 2 and said('show_pick') == 2 and (co()['pick'], co()['big_pick'], post()['pick']) == (2, 2, 2))
    press('#anAll label:has(#anSkip)'); ok('Stay Out Of The Way for all', said('anim_skip') is False and said('show_full') is False and (co()['skip'], co()['full'], post()['skip']) == (False, False, False))
    ok('no separate sliders till asked for', not pg.locator('#anAll .an-each:not([hidden])').count())
    press('#anAll label:has(#anEach)'); pg.click('#an-together > summary b'); w(400); ok('each group then has its own', pg.is_visible('#an-together #grpSpeed') and pg.is_visible('#an-together #grpEvery'))
    pg.evaluate("(() => { grpSpeed.value = 80; grpSpeed.dispatchEvent(new Event('input')); })()"); w(2500)
    ok('one group alone, and the top says so', co()['speed'] == 80 and co()['big_speed'] == 150 and pg.inner_text('#anFast') == 'Different In Each Group')
    press('#anReset'); ok('Reset To Defaults', (co()['speed'], co()['big_speed'], co()['every'], post()['speed']) == (100, 100, 5, 100) and said('show_speed') == 100 and said('anim_speed') == 100)
    pg.evaluate("showSection('home')"); pg.fill('#settingsSearch', 'staring contest') if pg.locator('#settingsSearch').count() else None; w(600)
    for width in (1300, 1000):
        pg.set_viewport_size({'width': width, 'height': 900}); pg.evaluate("showSection('companion'); subTab('companion', 3)"); pg.evaluate("document.querySelectorAll('#anAll details').forEach((d) => d.open = true)"); w(500)
        wide = pg.evaluate("(() => { const r = anAll.getBoundingClientRect().right; return [...anAll.querySelectorAll('*')].filter((e) => e.offsetParent && e.getBoundingClientRect().right > r + 1).map((e) => e.className + ' in ' + e.closest('details').id + '/' + e.closest('details').dataset.part); })()")
        ok(f'nothing spills at {width}', not wide or print(wide[:8]))
    pg.evaluate("subTab('companion', 7)"); w(300); ok('an old link still lands here', pg.is_visible('#anAll'))
    ok('no page errors', not er or print(er))
    b.close()
