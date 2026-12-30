# An app update shown by several Companions together, and the same animations now and then for fun: who goes where, who is told,
# what's said when it doesn't fit, a real update (with a stand-in cargo), and going on with it after the restart:
# tools/app-test/run.sh group_updates.py  (it starts four more bridges, in /tmp/e2e-gu-*, and stops them again)
from helpers import ok, client
import asyncio, json, os, re, shutil, signal, subprocess, threading, time, traceback
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; api = client(A)
HERE = re.search(r'^version = "(.+?)"', open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'Cargo.toml')).read(), re.M)[1]
IDS = ['desk', 'desk2', 'desk3', 'desk4']; SIDE = 218
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.03)
    return False
class Desk:
    """A stand-in Companion. `here` is what it answers when it's asked where it is (None: it doesn't answer)."""
    def __init__(s, id, port=8797):
        i = IDS.index(id); s.id, s.port, s.got, s.up = id, port, [], threading.Event()
        s.here = dict(x=100 + i * 400, y=[100, 500, 200, 600][i], side=SIDE, size=200, dpi=96, area=[0, 0, 1920, 1040], free=True, may=True, shown=True)
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); s.up.wait(6)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        try:
            async with websockets.connect(f'ws://127.0.0.1:{s.port}', max_size=None) as s.w:
                await s.w.send(json.dumps({'t': 'hello', 'name': 'desktop', 'token': 'test-token-123', 'bin': 2, 'more': True, 'all': True, 'companion': s.id}))
                async for m in s.w:
                    if not isinstance(m, str): continue
                    m = json.loads(m); m['_at'] = time.time(); s.got.append(m)
                    if m['t'] == 'hello_ok': await s.w.send(json.dumps({'t': 'desk_state', 'size': 200, 'edge': True, 'eye': -1, 'theme': 2, 'mics': []})); s.up.set()
                    if m['t'] == 'group_update' and m['do'] == 'ask' and s.here is not None: await s.w.send(json.dumps({'t': 'group', 'do': 'up_here', **s.here}))
        except (websockets.ConnectionClosed, OSError): pass
    def raw(s, m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def say(s, **m): s.raw({'t': 'group', **m})
    def of(s, do): return [m for m in s.got if m['t'] == 'group_update' and m['do'] == do]
    def plain(s): return [m for m in s.got if m['t'] == 'app_update']
    def end(s): asyncio.run_coroutine_threadsafe(s.w.close(), s.loop).result(5)
bare = lambda m: {k: v for k, v in m.items() if k != '_at'}
def clear(l):
    for d in l: d.got = []
def told(l, do): return [d.id for d in l if d.of(do)]
def all_told(l, do, t=5): return wait(lambda: len(told(l, do)) == len(l), t)
def apart(g):
    """No two of them in the same place, or over each other."""
    s = g['seats']; return all(max(abs(a['x'] - b['x']), abs(a['y'] - b['y'])) >= g['side'] for i, a in enumerate(s) for b in s[:i]) and len({(a['c'], a['r']) for a in s}) == len(s)
def right(l, n, real=False, fin=False):
    """Each of these, and nobody else in it, has had the same `go` once, with a place of its own and one host."""
    if not all_told(l, 'go'): return print('no go for all of', [d.id for d in l], told(l, 'go'))
    g = [bare(d.of('go')[-1]) for d in l]; ids = [d.id for d in l]
    return all(x == g[0] and len(d.of('go')) == 1 for x, d in zip(g, l)) and sorted(s['id'] for s in g[0]['seats']) == ids and apart(g[0]) and g[0]['host'] in ids and (g[0]['real'], g[0]['fin']) == (real, fin) and (n is None or g[0]['n'] == n) and g[0]['at'] > g[0]['start'] or print(g)

# ---- more bridges, each with a folder and ports of its own
def exe():
    # (the same program as the one that run.sh started)
    for p in filter(str.isdigit, os.listdir('/proc')):
        try:
            if os.readlink(f'/proc/{p}/cwd') + '/' == E and 'deskbot-bridge' in os.readlink(f'/proc/{p}/exe'): return os.readlink(f'/proc/{p}/exe')
        except OSError: pass
class Bridge:
    def __init__(s, name, n, **app):
        s.dir, s.port, s.at = f'/tmp/e2e-gu-{name}/', 8810 + 2 * n, f'http://127.0.0.1:{8811 + 2 * n}'; s.api, s.p = client(s.at), None
        shutil.rmtree(s.dir, ignore_errors=True); os.makedirs(s.dir + 'bin'); c = json.load(open(E + 'deskbot_config.json')); c.update(port=s.port, token='test-token-123'); c['app'].update(port=8811 + 2 * n, **app); s.write('deskbot_config.json', c)
        s.kept = s.dir + 'deskbot_gather.json'
    def write(s, name, what): json.dump(what, open(s.dir + name, 'w'))
    def start(s):
        env = {'PATH': s.dir + 'bin:/usr/bin:/bin', 'HOME': s.dir, 'DESKBOT_DRYRUN': '1', 'TZ': os.environ.get('TZ', '')}
        s.p = subprocess.Popen([EXE, '--config', 'deskbot_config.json'], cwd=s.dir, env=env, stdout=open(s.dir + 'bridge.log', 'a'), stderr=subprocess.STDOUT, start_new_session=True); return wait(s.on, 15)
    def on(s):
        try: return s.api('/api/state')['ok'] is not False
        except KeyError: return True
        except Exception: return False
    def stop(s):
        # (the keeper and the bridge it keeps: a group of their own)
        if s.p:
            try: os.killpg(s.p.pid, signal.SIGKILL)
            except ProcessLookupError: pass
            s.p.wait(); s.p = None
    def desks(s, ids=IDS): l = [Desk(i, s.port) for i in ids]; wait(lambda: all([m for m in d.got if m['t'] == 'group_set'] for d in l)); time.sleep(.2); return l
def kept(**m):
    """What the bridge keeps for the restart, as it writes it."""
    return {'at': int(time.time()), 'from': '0.1.0', 'to': HERE, 'n': 3, 'host': 'desk', 'size': 200, 'side': SIDE, 'way': 1, 'seats': [{'id': d, 'x': 300 + i * SIDE, 'y': 500, 'c': i, 'r': 0} for i, d in enumerate(IDS)], **m}

# ---- a real update: the bridge is built by a stand-in cargo, which waits to be told how it went
def real_update():
    b = Bridge('build', 0, bridge_dir='src'); say = lambda s: 'real: ' + s
    try:
        os.makedirs(b.dir + 'src'); open(b.dir + 'src/Cargo.toml', 'w').write('[package]\nname = "x"\nversion = "99.9.9"\n'); open(b.dir + 'deskbot_build_secs', 'w').write('8')
        open(b.dir + 'bin/cargo', 'w').write(f'#!/bin/sh\nfor i in $(seq 400); do [ -f {b.dir}went ] && break; sleep .05; done\nr=$(cat {b.dir}went); rm -f {b.dir}went; exit ${{r:-1}}\n'); os.chmod(b.dir + 'bin/cargo', 0o700)  # a stand-in program for this test has to be runnable; its owner only. nosemgrep: python.lang.security.audit.insecure-file-permissions.insecure-file-permissions
        ok(say('the bridge is on'), b.start()); l = b.desks(); one = l[0]
        def build(): clear(l); r = b.api('/api/build', {'what': 'bridge'}); return 'error' not in r or print(r)
        def went(n): open(b.dir + 'part', 'w').write(str(n)); os.rename(b.dir + 'part', b.dir + 'went')
        idle = lambda: wait(lambda: b.api('/api/state').get('job') is None)
        r = b.api('/api/companions', {'op': 'group_play', 'part': 'big', 'n': 9}); ok(say('one for fun is on'), 'error' not in r and right(l, 9) or print(r))
        ok(say('it begins'), build()); ok(say('what was for fun goes home first, then all have the same go'), right(l, None, real=True) and all(len(d.of('home')) == 1 and d.of('home')[0]['_at'] + 2 < d.of('go')[0]['_at'] for d in l))
        g = one.of('go')[0]; ok(say('from this version to the new one'), (g['from'], g['to']) == (HERE, '99.9.9') or print(g))
        ok(say('how far it is, rising, for all of them'), wait(lambda: all(len({m['p'] for m in d.of('pct')}) > 2 for d in l), 12)); p = [m['p'] for m in one.of('pct')]; ok(say('never back, and never all of it yet'), p == sorted(p) and p[-1] < 100 or print(p)); ok(say('the plain one is not shown too'), not any(d.plain() for d in l))
        r = b.api('/api/companions', {'op': 'group_play', 'part': 'big', 'n': 9}); ok(say('Play is turned down meanwhile'), 'one already' in r.get('error', '') and all(len(d.of('go')) == 1 for d in l) or print(r))
        clear(l); went(1); ok(say('it could not be built: all go home'), all_told(l, 'home')); ok(say('and nothing is kept'), idle() and not os.path.exists(b.kept))
        # somebody clicks one of them
        ok(say('again'), build() and right(l, None, real=True)); clear(l); l[2].say(do='up_off'); ok(say('a click on one sends all home'), all_told(l, 'home')); ok(say('then one shows the plain one'), wait(lambda: len(one.plain()) > 1) and [d.id for d in l if d.plain()] == ['desk'] and one.plain()[-1]['pct'] is not None or print([d.plain() for d in l])); ok(say('and no more of the other'), not [m for d in l for m in d.of('pct') if m['_at'] > d.of('home')[0]['_at'] + .1])
        went(1); idle(); ok(say('which is taken off as it fails'), wait(lambda: one.plain()[-1]['pct'] is None) and all(len(d.of('home')) == 1 for d in l))
        # only one on
        for d in l[1:]: d.end()
        l = [one]; time.sleep(.5); b.api('/api/companions', {'op': 'group_anim', 'change': {'dislike_updates': 7, 'take': 0}}); ok(say('one on its own has a themed one'), build() and right(l, None, real=True) and one.of('go')[0]['n'] >= 11 and not one.plain() or print(one.got)); clear(l); went(1); ok(say('and it goes home'), all_told(l, 'home')); idle()
        b.api('/api/companions', {'op': 'group_anim', 'change': {'dislike_updates': (1 << 43) - 8}}); ok(say('or one of its own three, by itself'), build() and wait(one.plain) and not one.of('go') or print(one.got)); went(1); idle()
        b.api('/api/companions', {'op': 'group_anim', 'change': {'dislike_updates': 0, 'big_on': False}}); ok(say('with them all off too'), build() and wait(one.plain) and not one.of('go') or print(one.got)); went(1); idle(); b.api('/api/companions', {'op': 'group_anim', 'change': {'dislike_updates': 0, 'big_on': True}})
        # and one that works: where they are is kept, and the bridge starts again
        l = [one] + b.desks(IDS[1:]); ok(say('one that works'), build() and right(l, None, real=True)); g = one.of('go')[0]; t = time.time(); went(0); ok(say('all of it is in'), wait(lambda: all(d.of('pct') and d.of('pct')[-1]['p'] == 100 for d in l)))
        ok(say('they are kept for the restart'), wait(lambda: os.path.exists(b.kept), 2)); k = json.load(open(b.kept)); ok(say('as they were told'), all(k[x] == g[x] for x in ('n', 'from', 'to', 'host', 'size', 'side', 'seats')) and abs(k['at'] - t) < 5 or print(k)); ok(say('and nobody goes home'), not told(l, 'home'))
        ok(say('it starts again, and (still the old version) forgets it'), wait(lambda: not os.path.exists(b.kept), 15) and wait(b.on, 15))
    finally: b.stop()

# ---- after the restart
def all_back():
    b = Bridge('back', 1); say = lambda s: 'back: ' + s
    try:
        b.write('deskbot_gather.json', kept()); ok(say('the bridge is on, and the file is gone'), b.start() and not os.path.exists(b.kept)); l = b.desks(IDS[:2]); time.sleep(3.2); ok(say('they wait for the rest'), not told(l, 'go') and not told(l, 'home'))
        l += b.desks(IDS[2:]); t = time.time(); ok(say('all here: the end of it, for all'), right(l, 3, real=True, fin=True)); g = l[0].of('go')[0]; ok(say('from where they were'), g['seats'] == kept()['seats'] and (g['from'], g['to'], g['host'], g['size'], g['side']) == ('0.1.0', HERE, 'desk', 200, SIDE) or print(g)); ok(say('soon after the last'), time.time() - t < 5)
        time.sleep(1); ok(say('once, and nothing else'), all(len(d.of('go')) == 1 and not d.of('home') and not d.plain() and not [m for m in d.got if m['t'] == 'updated'] for d in l))
        clear(l); l[3].say(do='up_off'); ok(say('and a click ends it'), all_told(l, 'home'))
    finally: b.stop()
def one_missing():
    b = Bridge('missing', 2); say = lambda s: 'missing: ' + s
    try:
        b.write('deskbot_gather.json', kept()); ok(say('the bridge is on, and the file is gone'), b.start() and not os.path.exists(b.kept)); t = time.time(); l = b.desks(IDS[:3]); ok(say('the rest go home'), all_told(l, 'home', 30)); t = l[0].of('home')[0]['_at'] - t; ok(say('after about 20 seconds'), 18 < t < 27 or print(t)); ok(say('without a go'), not told(l, 'go'))
        up = lambda: [(d.id, m['from']) for d in l for m in d.got if m['t'] == 'updated']; ok(say('then one shows the end of it'), wait(up, 6) and up() == [('desk', '0.1.0')] or print(up()))
    finally: b.stop()
def not_ours():
    b = Bridge('stale', 3)
    try:
        for what, k in (('an old one', kept(at=int(time.time()) - 16 * 60)), ('one for another version', kept(to='99.9.9')), ('one from the future', kept(at=int(time.time()) + 3600)), ('nonsense', {'at': 'now', 'seats': 7})):
            say = lambda s: f'{what}: ' + s; b.write('deskbot_gather.json', k); ok(say('deleted'), b.start() and not os.path.exists(b.kept)); l = b.desks(); time.sleep(3.4); ok(say('and nothing comes of it'), not told(l, 'go') and not told(l, 'home')); b.stop()
        # a click while they wait for the last one: home at once, and that was it
        b.write('deskbot_gather.json', kept()); b.start(); l = b.desks(IDS[:3]); time.sleep(.5); l[1].say(do='up_off'); ok('a click while they wait: home at once', all_told(l, 'home', 2)); l += b.desks(IDS[3:]); time.sleep(3.4); ok('and nothing more once the last is back', not told(l, 'go') and all(len(d.of('home')) == 1 for d in l[:3]))
    finally: b.stop()

co = lambda **m: api('/api/companions', m)
play = lambda part, n: co(op='group_play', part=part, n=n)
def off(l): l[0].say(do='up_off'); r = all_told(l, 'home'); time.sleep(.1); return r
one = Desk('desk'); co(op='group_anim', change={'take': 0})  # (whoever is there: guests are further on)
for _ in range(3): co(op='add')
EXE = exe(); jobs = []
def job(f):
    def run():
        try: f()
        except Exception: ok(f.__name__ + ' ended early', print(traceback.format_exc()))
    jobs.append(threading.Thread(target=run)); jobs[-1].start()
for f in (real_update, all_back, one_missing, not_ours): job(f)
desks = [one] + [Desk(i) for i in IDS[1:]]; two, three, four = desks[1:]

# ---- Play, from the page
with sync_playwright() as p:
    b = p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er = []
    pg = b.new_context(viewport={'width': 1300, 'height': 1000}, locale='en-GB', reduced_motion='reduce').new_page(); pg.on('pageerror', lambda e: er.append(str(e))); pg.set_default_timeout(8000); w = pg.wait_for_timeout
    # (it says it works on Windows only, here: the page is looked at as it is there)
    pg.route('**/api/state*', lambda r: (lambda x, j: (j.get('desktop', {}).update(supported=True, on=True), r.fulfill(response=x, json=j)))(*(lambda x: (x, x.json()))(r.fetch())))
    pg.goto(A); w(1500); pg.click('nav [data-s=companion]'); w(400); pg.click('#subs-companion button:has-text("Animations")'); w(900); pg.evaluate("anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); document.querySelectorAll('#anAll details').forEach((d) => d.open = true)")
    err = lambda: pg.inner_text('#an-themed .what .err') if pg.locator('#an-themed .what .err').count() else ''
    pg.click('label:has(#bigFun)'); w(400)
    clear(desks); pg.click('[data-grp=play-updates3]'); ok('Play with only During An Update on: all four, the same one', right(desks, 3)); g = one.of('go')[0]; ok('with a version before and this one', g['to'] == HERE and re.fullmatch(r'\d+\.\d+\.\d+', g['from']) and g['from'] != HERE or print(g)); w(300); ok('and nothing to complain about', not err())
    clear(desks); two.say(do='up_off'); ok('a click on one: all go home', all_told(desks, 'home')); w(100)
    pg.click('label:has(#bigFun)'); w(400); clear(desks); pg.click('[data-grp=play-updates9]'); ok('Play', right(desks, 9)); g = one.of('go')[0]; ok('with nothing about an update', (g['from'], g['to']) == ('', '') or print(g))
    off(desks); one.here['free'] = False; clear(desks); pg.click('[data-grp=play-updates9]'); ok('the page says why not', wait(lambda: (w(50), 'busy' in err())[1]) or print(err())); one.here['free'] = True
    ok('no script errors', not er or print(er)); b.close()

# ---- a second one while one is on
clear(desks); ok('one is on', 'error' not in play('updates', 0) and right(desks, 0)); clear(desks); r = play('big', 9)
ok('a second Play: the first goes home, then it plays', 'error' not in r and right(desks, 9) and all(d.of('home')[0]['_at'] + 2 < d.of('go')[0]['_at'] for d in desks) or print(r)); off(desks)

# ---- when it doesn't fit: it says why, and nobody is told to do anything
def refused(what, r, *words): time.sleep(.3); ok(what, all(x in r.get('error', '') for x in words) and not told(desks, 'go') and not told(desks, 'home') or print(r, told(desks, 'go')))
def plays(what, who): r = play('updates', 15); ok(what, 'error' not in r and right(who, 15) and not told([d for d in desks if d not in who], 'go') or print(r)); off(who); clear(desks)
clear(desks); four.here['shown'] = False; plays('three that can be seen: those three', desks[:3])
for d in (two, three): d.here['shown'] = False
plays('only one: that one', [one]); one.here['shown'] = False; refused('none', play('big', 0), 'none that can be seen')
for d in desks: d.here['shown'] = True
three.here['free'] = False; plays('one is busy: the main one plays it', [one]); three.here['free'] = True
one.here['free'] = False; refused('the main one is busy', play('updates', 0), 'busy'); one.here['free'] = True
co(op='group_anim', change={'move': False}); plays('Move Windows Into Place is off, and they are not joined: the main one', [one]); co(op='group_anim', change={'move': True})
refused('one that there is not', play('updates', 60), '')

# ---- who is in it, and who may end it
clear(desks); four.here['shown'] = False; three.here = None; ok('one that is hidden and one that does not answer are left out', 'error' not in play('big', 0) and right([one, two], 0) and not told([three, four], 'go'))
clear(desks); four.say(do='up_off'); three.say(do='up_off'); time.sleep(.5); ok('and they end nothing', not told(desks, 'home')); two.say(do='up_off'); time.sleep(.5); ok('one that is in it does, for those in it', told(desks, 'home') == ['desk', 'desk2'])
clear(desks); two.say(do='up_off'); time.sleep(.4); ok('nothing on: nothing to end', not told(desks, 'home'))
four.here['shown'] = True; good = dict(four.here); three.here = {**good, 'x': 900, 'y': 200}

# ---- nonsense
JUNK = [{**good, 'x': 'left', 'y': []}, {**good, 'x': 10 ** 18}, {**good, 'y': -1e300}, {**good, 'side': -5}, {**good, 'size': 10 ** 9}, {**good, 'dpi': 0}, {**good, 'area': [9, 9, 9, 9]}, {**good, 'area': 'all'}, {**good, 'area': [0, 0, 10 ** 15, 10 ** 15]}, {**good, 'shown': 'yes'}, {}]
bad = []
for j in JUNK:
    clear(desks); four.here = j; r = play('big', 0)
    if 'error' in r or not right([one, two, three], 0) or told([four], 'go'): bad.append((j, r))
    off([one, two, three])
ok('one that talks nonsense is left out', not bad or print(bad)); four.here = good
for m in ({'do': 'up_play'}, {'do': 'up_play', 'n': 'x'}, {'do': 'up_play', 'n': -1}, {'do': 'up_play', 'n': 10 ** 18}, {'do': 'up_sound', 'n': 99, 'p': 10 ** 12}, {'do': 'up_sound', 'n': [], 'p': {}}, {'do': ['up_off']}, {'do': 'up_what'}): four.say(**m)
clear(desks); time.sleep(1); ok('and the bridge carries on', 'error' not in play('big', 0) and right(desks, 0)); off(desks)

# ---- now and then: only the one with its group's box begins one
two.say(do='join', to='desk', col=1, row=0); three.say(do='join', to='desk', col=2, row=0); ok('three are joined', wait(lambda: api('/api/companions')['joined'])); time.sleep(.5)
def quiet(what, d, n=0): clear(desks); d.say(do='up_play', n=n); time.sleep(.8); ok('no big one: ' + what, not told(desks, 'go') and not told(desks, 'ask') or print(told(desks, 'go'), told(desks, 'ask')))
quiet('asked for by one without the box', two); quiet('that there is not', one, 60)
co(op='group_anim', change={'dislike_updates': 1}); quiet('that is disliked', one); co(op='group_anim', change={'dislike_updates': 0, 'parts': 127 - 32}); quiet('with Now And Then off', one); co(op='group_anim', change={'parts': 127, 'big_on': False}); quiet('with all of them off', one); co(op='group_anim', change={'big_on': True, 'off': 1}); quiet('with its section off', one); co(op='group_anim', change={'off': 0, 'on': False, 'dislike_big': 1})
clear(desks); one.say(do='up_play', n=0); ok('from the one with the box, its group only', right([one, two, three], 0) and not told([four], 'go') and one.of('go')[0]['host'] == 'desk' and one.of('go')[0]['to'] == ''); co(op='group_anim', change={'on': True, 'dislike_big': 0}); off([one, two, three])
clear(desks); one.say(do='up_play', n=3); time.sleep(1); ok('Boss Battle, with the three there are', right([one, two, three], 3)); off([one, two, three])
clear(desks); four.say(do='up_play', n=11); ok('one that is in no group plays a themed one alone', right([four], 11) and not told([one, two, three], 'go') and four.of('go')[0]['host'] == 'desk4'); off([four])
clear(desks); r = play('big', 24); ok('Play on the last of the themed ones', 'error' not in r and wait(lambda: one.of('go'), 3) and len(one.of('go')[0]['seats']) in (1, 4) or print(r)); off([one])
# joined, with nothing moved: they play it where they are
for i, d in enumerate((one, two, three)): d.here.update(x=300 + i * SIDE, y=300)
co(op='group_anim', change={'move': False}); clear(desks); r = play('big', 0); ok('joined, with Move Windows off: where they are', 'error' not in r and right([one, two, three], 0) and {s['id']: (s['x'], s['y']) for s in one.of('go')[0]['seats']} == {d.id: (d.here['x'], d.here['y']) for d in (one, two, three)} or print(r)); off([one, two, three])
co(op='group_anim', change={'move': True})

# ---- How Many Take Part: guests make up the number, and those with no part stand by
def seats(d): return [s['id'] for s in d.of('go')[0]['seats']]
def played(what, n, who, many, change):
    co(op='group_anim', change=change); clear(desks); r = play('big', n); ok(what + ': plays', 'error' not in r and wait(lambda: one.of('go'), 3) or print(r)); s = seats(one); time.sleep(.3)
    ok(what, len(s) == many and sorted(i for i in s if not i.startswith('guest')) == who and apart(one.of('go')[0]) and all(bare(d.of('go')[0]) == bare(one.of('go')[0]) for d in desks if d.of('go')) or print(one.of('go'))); g = bare(one.of('go')[0]); off([d for d in desks if d.id in who]); return g
for d in (one, two, three): d.here.update(y=700)
four.here['shown'] = False
played('eight asked for: guests come', 0, ['desk', 'desk2', 'desk3'], 8, {'take': 8})
g = played('two asked for: one stands by', 0, ['desk', 'desk2'], 2, {'take': 2}); ok('and it is told where', [a['id'] for a in g['aside']] == ['desk3'] or print(g['aside']))
played('one with a number of its own', 9, ['desk', 'desk2', 'desk3'], 5, {'take_each': {'9': 5}})
ok('whatever suits it best: Boss Battle has more than three', len(played('whatever suits it', 3, ['desk', 'desk2', 'desk3'], 4, {'take': 255, 'take_each': None})['seats']) == 4)
# ---- Calling Guests In
g = one.of('go')[-1] if one.of('go') else None
def called(what, change, n=3):
    co(op='group_anim', change=change); clear(desks); r = play('big', n); ok(what + ': plays', 'error' not in r and wait(lambda: one.of('go'), 3) or print(r)); g = one.of('go')[0]; off([one, two, three]); return g
g = called('called in by the only one that is liked', {'dislike_calls': 1023 - (1 << 4)}); ok('the bell, and then it starts', g['call']['n'] == 4 and not g['call']['only'] and g['start'] < g['call']['at'] < g['at'] - 3000 or print(g))
ok('nobody comes: nobody is called', called('whoever is there', {'take': 0}, 9)['call'] is None); co(op='group_anim', change={'take': 255})
ok('with the list off nobody calls them', called('the list off', {'parts': 127 - 64})['call'] is None)
g = called('without Move Windows', {'parts': 127, 'move': False}); ok('they just appear then too', g['call'] is None and any(s['id'].startswith('guest') for s in g['seats']) or print(g)); co(op='group_anim', change={'move': True, 'dislike_calls': 0})
clear(desks); r = play('calls', 8); ok('Play on one of them', 'error' not in r and wait(lambda: one.of('go'), 3) and (one.of('go')[0]['call']['n'], one.of('go')[0]['call']['only'], len(seats(one)), one.of('go')[0]['to']) == (8, True, 5, '') or print(r)); off([one, two, three])
for out in (False, True): one.say(do='up_call', out=out)
clear(desks); one.here['box'] = True; refused('from the chat box', play('calls', 8), 'shut the shared chat box'); one.here['box'] = False
for j in jobs: j.join()
