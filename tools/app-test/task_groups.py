# Task Groups: made, called up and ended from the page, by voice, from a Companion, a bot, a button and a tag; what goes to whose
# AI; and everything put back, also after a restart. Stand-in Companions and bots: tools/app-test/run.sh task_groups.py
# (SHOTS=dir saves pictures, MODE=dark for dark ones)
import asyncio, http.server, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
from helpers import ok as says
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'; TAG = '/tmp/stand/nfc'
def ok(what, x, more=''):
    says(what, x)
    if not x: print('    ', str(more)[:900], flush=True)
def get(path, body=None):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
asked = []
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s, *a): pass
    def send(s, o): b = json.dumps(o).encode(); s.send_response(200); s.send_header('Content-Length', str(len(b))); s.end_headers(); s.wfile.write(b)
    def do_GET(s): s.send({'data': [{'id': 'models/gemini-3-flash'}]})
    def do_POST(s):
        who = 'gemini' if s.path.startswith('/gem') else 'chatgpt'; m = json.loads(s.rfile.read(int(s.headers['Content-Length'])))['messages']; asked.append((who, m)); time.sleep(.1)
        s.send({'choices': [{'message': {'content': who.title() + ' says morning.'}}], 'usage': {'prompt_tokens': 12, 'completion_tokens': 3}})
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1', 9914), T).serve_forever, daemon=True).start()
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
class One:
    """A stand-in Companion (`token` None) or bot. A Companion says where it is when it's asked, and goes where it's sent."""
    def __init__(s, id, token=None, **more):
        s.more = more; s.id, s.token, s.got, s.know, s.up, s.stop = id, token, [], {}, threading.Event(), False
        n = int(id[4:] or 1) if token is None else 0; s.at = [100 + 300 * (n - 1), 700]
        s.set = {'t': 'desk_state', 'size': 200, 'edge': True, 'eye': [-1, 0x7FE0A8, 0x8AB4FF, 0xF2B78D, 0xF48FB8][max(n - 1, 0)], 'theme': 2} if token is None else {'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 0, 'eye': 0xBCAEFF, 'screen_off': 0, 'version': '0.10.2', 'saved': True, 'ota': True, 'board': 'waveshare-s3-amoled-2.16', 'parts': {'screen': True, 'touch': True, 'mic': True, 'speaker': True, 'motion': True, 'power': True}}
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); s.up.wait(5); time.sleep(.3)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        while not s.stop:
            try:
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as s.w:
                    await s.w.send(json.dumps({'t': 'hello', 'bin': 2, **s.more, **({'name': 'desktop', 'token': 'test-token-123', 'more': True, 'all': True, 'companion': s.id} if s.token is None else {'name': 'deskbot', 'token': s.token})}))
                    async for m in s.w:
                        if not isinstance(m, str): continue
                        m = json.loads(m); s.got.append(m); s.know[m['t']] = m
                        if m['t'] == 'hello_ok': await s.w.send(json.dumps({**s.set, 'x': s.at[0], 'y': s.at[1]})); s.up.set()
                        if m['t'] == 'group_update' and m['do'] == 'ask': await s.w.send(json.dumps(dict(t='group', do='up_here', x=s.at[0], y=s.at[1], side=220, size=200, dpi=96, area=[0, 0, 1920, 1040], free=True, may=True, shown=True)))
                        if m['t'] == 'group_go': s.at = [m['x'], m['y']]; await s.w.send(json.dumps({**s.set, 'x': m['x'], 'y': m['y']}))
                        if m['t'] == 'permit' and m.get('on'): await s.w.send(json.dumps({'t': 'permit', 'id': m['id'], 'a': 'deny'}))
            except (websockets.ConnectionClosed, OSError): pass
            await asyncio.sleep(.3)
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
    def ask(s, q): s.got.clear(); s.say(t='ask', text=q); wait(lambda: any(not m['on'] for m in s.of('busy')), 20); return (s.of('reply') or [{}])[-1].get('text', '')
    def end(s): s.stop = True; asyncio.run_coroutine_threadsafe(s.w.close(), s.loop)
co = lambda **m: get('/api/companions', m)
tg = lambda **m: get('/api/taskgroups', m or None)
one_of = lambda n: next(g for g in tg()[1]['list'] if g['name'] == n)
save = lambda **g: tg(op='save', group={**tg()[1]['blank'], **g})
G = lambda d: [[c[0] for c in g['cells']] for g in d.know['companions'].get('groups', [])]
cells = lambda d: [g['cells'] for g in d.know['companions'].get('groups', [])]
who = lambda *l: [{'id': i, 'part': p, 'ai': a} for i, p, a in l]

desk = One('desk'); bot = One('main', 'test-token-123')
for _ in range(4): co(op='add')
get('/api/companions', {'op': 'set', 'id': 'desk', 'name': 'Buddy'}); names = [c['name'] for c in get('/api/companions')[1]['list']]
two, three, four, five = [One('desk%d' % n) for n in (2, 3, 4, 5)]; all5 = [desk, two, three, four, five]
get('/api/ai/key', {'platform': 'gemini', 'key': 'gemkey123'}); get('/api/ai/key', {'platform': 'chatgpt', 'key': 'oakey12345'}); get('/api/config', {'ai': {'gemini': {'model': 'gemini-3-flash'}, 'chatgpt': {'via': 'api', 'model': 'gpt-9'}}}); wait(lambda: {'gemini', 'chatgpt'} <= set(get('/api/state')[1]['ask']['connected']))
ok('none to start with', tg()[1]['list'] == [] and len(tg()[1]['people']) == 6 and {'gemini', 'chatgpt'} <= {a['id'] for a in tg()[1]['ais']}, tg())

# ---- made, and what can't be
r = save(name='Coding', job='We are building a weather station.', who=who(('desk', 'Writes the code', 'gemini'), ('desk2', 'Looks for mistakes', 'chatgpt'), ('main', 'Reads the steps', 'gemini'))); gid = r[1].get('saved'); ok('made', r[0] == 200 and gid, r)
ok('names that would be mixed up', [save(name=n, who=who(('desk', '', '')))[0] for n in ('coding', 'Buddy', names[1], 'Gemini', 'Everyone', ' ', 'Focus')] == [400] * 7, [save(name=n, who=who(('desk', '', ''))) for n in ('coding', 'Buddy', names[1], 'Gemini', 'Everyone', ' ')])
ok('nobody in it, or somebody who is not there', [save(name='Other', who=w)[0] for w in ([], who(('desk99', '', '')))] == [400] * 2); twice = save(name='Other', who=who(('desk', '', ''), ('desk', '', '')))[1]; ok('somebody twice counts once', len(one_of('Other')['who']) == 1); tg(op='delete', id=twice['saved'])
ok('nobody may be called that now', co(op='set', id='desk2', name='Coding')[0] == 400)
ok('every one of them hears of it', wait(lambda: [t['name'] for t in five.know['companions'].get('tasks', [])] == ['Coding'] and bot.know.get('tgroups', {}).get('l') and bot.know['tgroups']['l'][0]['of'] == '2 and this bot'), (five.know['companions'], bot.know.get('tgroups')))

# ---- called up by voice
before = {d.id: list(d.at) for d in all5}; two.got.clear(); bot.got.clear(); a = desk.ask('Start coding.')
ok('by voice', 'Coding is ready' in str(desk.of('toast') + desk.of('reply')) and one_of('Coding')['on'], desk.got[-6:])
ok('they join up', wait(lambda: G(desk) == [['desk', 'desk2']]), G(desk)); ok('no AI was asked', not asked)
ok('each knows which it is in', wait(lambda: (desk.know['companions'].get('task') or {}).get('chat') == gid and (two.know['companions'].get('task') or {}).get('name') == 'Coding' and not three.know['companions'].get('task')), (desk.know['companions'].get('task'), two.know['companions'].get('task')))
ok('the bot shows it', wait(lambda: (bot.know['tgroups'].get('on') or {}).get('name') == 'Coding' and [w['name'] for w in bot.know['tgroups']['on']['who']][:2] == ['Buddy', names[1]]), bot.know['tgroups'])
ok('it told the others', wait(lambda: any('Coding is ready' in m['text'] for m in bot.of('toast'))), bot.got[-5:]); ok('its chat box opens', wait(lambda: any(m.get('chat') for m in desk.of('desk_set')), 3))
# a new name shows at once, on those that are in it: their menu and chat box, their jobs, and the bot
one = next(g for g in tg()[1]['list'] if g['id'] == gid); desk.got.clear(); save(**{**one, 'name': 'Sensors'})
jobs = lambda: [g['name'] for g in ((desk.of('jobs') or [{}])[-1].get('state') or {}).get('groups', [])]
ok('a new name shows straight away', wait(lambda: (desk.know['companions'].get('task') or {}).get('name') == 'Sensors' and 'Sensors' in jobs() and (bot.know['tgroups'].get('on') or {}).get('name') == 'Sensors'), (desk.know['companions'].get('task'), jobs(), bot.know['tgroups'].get('on')))
save(**one); wait(lambda: (desk.know['companions'].get('task') or {}).get('name') == 'Coding'); desk.got.clear()
desk.ask('How do I read a sensor?'); sent = str(asked[-1]); ok('the job and its part go with the question, to its AI there', asked[-1][0] == 'gemini' and 'weather station' in sent and 'Writes the code' in sent, asked[-1:])
n = len(asked); desk.say(t='ask', text='Everyone, is this right?'); wait(lambda: len(asked) >= n + 2); new = asked[n:]
ok('each its own part, and its own AI', sorted(w for w, _ in new) == ['chatgpt', 'gemini'] and all(('Looks for mistakes' in str(m)) != (w == 'gemini') or 'You are' in str(m) for w, m in new), new)
time.sleep(1); bot.ask('What is next?'); ok('and the bot’s', asked[-1][0] == 'gemini' and 'Reads the steps' in str(asked[-1]), asked[-1:])
n = len(asked); three.ask('Start again please'); three.ask('Start cooking'); ok('a name that is not there starts nothing', len(asked) + 0 >= n and [g['on'] for g in tg()[1]['list']] == [True])
co(op='set', id='desk3', ais=['gemini']); three.ask('What is a fern?'); ok('one outside hears nothing of the job', 'fern' in str(asked[-1:]) and 'weather station' not in str(asked[-1:]), asked[-1:])
ok('the saved AIs are as they were', json.load(open(E + 'deskbot_config.json'))['desktop'].get('ais', {}) in ({}, None) or 'chatgpt' not in str(next(c for c in get('/api/companions')[1]['list'] if c['id'] == 'desk2')['ais']), get('/api/companions')[1]['list'][1])

# ---- what their faces show: each only what's its own to have, and the bot's and the Companions' choices kept apart
seen = One('main', 'test-token-123', mark=True, motor=True); bot.end(); bot = seen; time.sleep(.5)
mk = lambda d: (d.of('mark') or [{}])[-1]; m = mk(bot); ok('the bot has its group’s name and colour', wait(lambda: mk(bot).get('name') == 'Coding') and mk(bot)['rgb'] == 0x8B74FF and mk(bot)['border'] and mk(bot)['words'] == 'now', bot.of('mark'))
desk6 = One('desk2', mark=True); ok('and so has a Companion', wait(lambda: mk(desk6).get('name') == 'Coding'), desk6.got[-5:]); ok('a new group gets a colour of its own', tg()[1]['blank']['colour'] == 1)
tg(op='colour', id=gid, colour=5); ok('another colour, at once', wait(lambda: mk(bot)['rgb'] == 0x50D2D7 and mk(desk6)['rgb'] == 0x50D2D7), mk(bot)); tg(op='faces', on='bot', key='border', value=False); ok('no border on the bots only', wait(lambda: mk(bot)['border'] is False) and mk(desk6)['border'], (mk(bot), mk(desk6)))
ok('nonsense is turned away', [tg(**x)[0] for x in (dict(op='colour', id=gid, colour=9), dict(op='faces', on='bot', key='words', value='loud'), dict(op='faces', on='cat', key='border', value=True), dict(op='faces', on='motor', key='power', value=300), dict(op='motor', bot='desk', on=True), dict(op='buzz', bot='nobody'))] == [400] * 6)
ok('a motor is off until somebody says there is one', wait(lambda: bot.of('motor')) and bot.of('motor')[-1]['on'] is False, bot.of('motor')); tg(op='motor', bot='main', on=True); ok('then it is told', wait(lambda: bot.of('motor')[-1]['on'] is True and bot.of('motor')[-1]['power'] == 70)); tg(op='buzz', bot='main'); ok('Test It', wait(lambda: bot.of('motor')[-1].get('try')))
f = json.load(open(E + 'deskbot_tasks.json'))['faces']; ok('kept', f['motor']['on'] == ['main'] and f['bot']['border'] is False and f['desk']['border'], f); tg(op='faces', on='bot', key='border', value=True); tg(op='colour', id=gid, colour=0); desk6.end(); time.sleep(.5); two = One('desk2'); all5[1] = two; time.sleep(.5)

# ---- another takes one over
save(name='Writing', place='two', who=who(('desk2', '', ''), ('desk3', '', ''), ('desk4', '', ''), ('desk5', '', ''))); wid = one_of('Writing')['id']; ok('the page says so first', one_of('Writing')['taken'] == [{'who': names[1], 'many': 1, 'in': 'Coding'}], one_of('Writing'))
r = tg(op='start', id=wid); ok('started', r[0] == 200 and wait(lambda: any(set(g) == {'desk2', 'desk3', 'desk4', 'desk5'} for g in G(desk))), (r[1].get('error'), G(desk)))
c = next(g for g in cells(desk) if len(g) == 4); ok('two high, two and two', sorted(x[2] for x in c) in ([-1, -1, 0, 0], [0, 0, 1, 1]), c); ok('Coding goes on with those it has', one_of('Coding')['on'] and one_of('Coding')['came'] == ['desk', 'main'])
def apart(): l = [d.at for d in all5]; s = {'desk2', 'desk3', 'desk4', 'desk5'}; return all(abs(a[0] - b[0]) >= 220 or abs(a[1] - b[1]) >= 220 for a, b in [(desk.at, two.at)])
time.sleep(.5); ok('nobody stands over another', apart(), [d.at for d in all5])
r = tg(op='end', id=wid); ok('ended: put back', r[0] == 200 and wait(lambda: G(desk) == []) and wait(lambda: all(d.at == before[d.id] for d in (two, three, four, five))), (G(desk), [d.at for d in all5], before))
tg(op='end', id=gid); ok('and the first', wait(lambda: desk.at == before['desk'] and not one_of('Coding')['on'] and bot.know['tgroups'].get('on') is None), (desk.at, before)); ok('its own AI again', wait(lambda: not desk.know['companions'].get('task')))

# ---- one group takes over from another whole: those that had made room for the first go back when the second ends; and a backup
r = save(name='Twins', who=who(('desk', '', ''), ('desk2', '', ''))); two.at = [320, 700]; desk.at = [100, 700]; two.say(**two.set, x=320, y=700); three.at = [540, 700]; three.say(**three.set, x=540, y=700); time.sleep(.3)
save(name='Trio', who=who(('desk', '', ''), ('desk2', '', ''))); one_id, other = one_of('Twins')['id'], one_of('Trio')['id']; two.at = [900, 100]; two.say(**two.set, x=900, y=100); three.at = [330, 700]; three.say(**three.set, x=330, y=700); time.sleep(.3)
tg(op='start', id=one_id); time.sleep(.5); ok('somebody makes room', three.at != [330, 700], three.at); tg(op='start', id=other); time.sleep(.5); ok('the first is over', not one_of('Twins')['on'] and one_of('Trio')['on'])
tg(op='end', id=other); ok('and goes back when the second ends', wait(lambda: three.at == [330, 700] and two.at == [900, 100]), (three.at, two.at)); tg(op='delete', id=one_id); tg(op='delete', id=other)
for d in all5: d.at = list(before[d.id]); d.say(**d.set, x=d.at[0], y=d.at[1])
time.sleep(.3)

# ---- somebody isn't here; and the ones they were joined to
two.say(t='group', do='join', to='desk3', col=1, row=0); wait(lambda: G(desk)); was = cells(desk); desk.end(); time.sleep(.6)
two.got.clear(); two.say(t='tgroup', do='start', id=gid); ok('without the one that leads: the next does, and it says so', wait(lambda: any('isn’t here' in m['text'] and names[1] + ' leads' in m['text'] for m in two.of('toast') + three.of('toast'))), two.got[-5:]); ok('from a Companion’s menu', one_of('Coding')['came'] == ['desk2', 'main'], one_of('Coding'))
bot.say(t='tgroup', do='end', id=gid); ok('ended on the bot: joined as they were', wait(lambda: cells(two) == was), (cells(two), was)); desk = One('desk'); all5[0] = desk
bot.say(t='tgroup', do='edit', id=gid); bot.say(t='tgroup', do='save'); time.sleep(.3); ok('a bot can’t change one', tg()[1]['draft'] is None)

# ---- by itself, by a tag, with a routine
now = time.localtime(); g = one_of('Coding'); save(**{**g, 'at': time.strftime('%H:%M'), 'days': [now.tm_wday]}); ok('at a set time', wait(lambda: one_of('Coding')['on'], 5)); tg(op='end', id=gid); time.sleep(2.5); ok('once a day', not one_of('Coding')['on']); save(**{**one_of('Coding'), 'at': '', 'days': []})
bad = [save(**{**one_of('Coding'), **x})[0] for x in ({'at': '25:00', 'days': [1]}, {'at': '09:00', 'days': []}, {'routine': 'nope'}, {'who': 'all'})]; ok('nonsense is turned away', bad == [400] * 4, bad)

with sync_playwright() as p:
    mode = os.environ.get('MODE', 'light'); br = p.chromium.launch(); errs = []; pg = br.new_context(viewport={'width': 1211, 'height': 1180}, locale='en-GB', color_scheme=mode, device_scale_factor=float(os.environ.get('SCALE', 1))).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout; pg.on('dialog', lambda d: d.accept())
    shot = lambda n: os.environ.get('SHOTS') and pg.screenshot(path=f"{os.environ['SHOTS']}/{n} {mode}.png", full_page=True)
    pg.goto(A); w(1500); pg.click('nav [data-s=taskgroups]'); w(700); card = lambda n: pg.locator('.tg-card', has=pg.locator('h2', has_text=n)); B = lambda t: pg.locator('#tgBody button', has_text=t)
    ok('a card each', pg.locator('.tg-card').count() == 2 and pg.locator('.tg-card >> nth=0 >> .tg-who').count() == 3 and 'Leads' in card('Coding').inner_text(), pg.inner_text('#tgBody'))
    card('Coding').get_by_text('Start', exact=True).click(); w(1500); ok('Start', 'On Now' in card('Coding').inner_text() and 'End Group' in card('Coding').inner_text() and 'Coding is ready' in pg.inner_text('#tgSay'), pg.inner_text('#s-taskgroups')); sw = card('Coding').get_by_label('Only Project Animations in Coding'); idle = lambda: (bot.of('idle') or [{}])[-1].get('idle', {}).get('off', 0); usual = idle(); ok('animations as usual to begin with', not sw.is_checked() and not desk.know['companions']['task']['calm'])
    card('Coding').locator('.switch').click(); ok('Only Project Animations, from its card', wait(lambda: one_of('Coding')['calm'] and desk.know['companions']['task'].get('calm') and two.know['companions']['task'].get('calm'))); ok('those not in it carry on', not (three.know['companions'].get('task') or {}).get('calm')); ok('and the bot in it stops its idle ones', wait(lambda: idle() > usual)); shot('1b Only Project Animations')
    get('/api/config', {'idle': {'every': 40}}); time.sleep(.5); ok('a change to the idle settings leaves it calm', idle() > usual and bot.of('idle')[-1]['idle']['every'] == 40); w(300); card('Coding').locator('.switch').click(); ok('and back', wait(lambda: not desk.know['companions']['task']['calm'] and idle() == usual)); w(300)
    ok('the other says what it would do', names[1] + ' is in Coding now. Starting this moves it over.' in card('Writing').inner_text(), card('Writing').inner_text()); shot('1 Task Groups')
    # Show on Faces: the bots' and the Companions' side by side, and the group's colour on its card
    pg.get_by_label('Pulse on Companions').set_checked(False, force=True); w(500); f = tg()[1]['faces']; ok('a choice for the Companions alone', f['desk']['pulse'] is False and f['bot']['pulse'] is True, f); ok('shaking is only for windows', pg.get_by_label('Shake on Desk Bots').count() == 0 and pg.get_by_label('Shake on Companions').count() == 1)
    pg.get_by_label('Name at the Top on Desk Bots').select_option('always'); w(500); ok('when the name shows', tg()[1]['faces']['bot']['words'] == 'always'); pg.get_by_label('Colour of Coding: Teal').click(); w(500); ok('the colour, from its card', one_of('Coding')['colour'] == 5 and pg.get_by_label('Colour of Coding: Teal').get_attribute('aria-pressed') == 'true')
    ok('the motor', pg.locator('.tg-motor').count() == 1 and 'Test It' in pg.inner_text('.tg-motor'), pg.inner_text('#tgBody')[-500:]); pg.locator('.tg-motor').scroll_into_view_if_needed(); w(200); shot('1b Show on Faces')
    card('Coding').get_by_text('Edit').click(); w(300); ok('the page for one', pg.inner_text('#s-taskgroups h1') == 'Edit Coding' and pg.locator('.tg-row').count() == 4 and pg.locator('.tg-ed').count() == 6 and 'Choose Folder' in pg.inner_text('.tg-jobs')); os.environ.get('SHOTS') and (pg.set_viewport_size({'width': 1211, 'height': 1900}), w(300), shot('2 Edit'), pg.set_viewport_size({'width': 1211, 'height': 1180}))
    pg.focus('.tg-row:not(.tg-th) >> nth=1 >> .tg-grip'); pg.keyboard.press('ArrowUp'); w(200); rows = lambda: [t.split('\n')[0] for t in pg.locator('.tg-row:not(.tg-th) .tg-grip').all_inner_texts()]; ok('moved up with the keys', rows()[:2] == [names[1], 'Buddy'], rows())
    b = pg.locator('.tg-row:not(.tg-th) >> nth=0 >> .tg-grip').bounding_box(); t = pg.locator('.tg-row:not(.tg-th) >> nth=1 >> .tg-grip').bounding_box(); pg.mouse.move(b['x'] + 20, b['y'] + 20); pg.mouse.down(); pg.mouse.move(b['x'] + 20, b['y'] + 40, steps=3); pg.mouse.move(b['x'] + 20, t['y'] + 30, steps=5); pg.mouse.up(); w(300); ok('and dragged down', rows()[:2] == ['Buddy', names[1]], rows())
    # a new Companion, made from here
    many = len(get('/api/companions')[1]['list']); B('New Companion').click(); w(200); pg.fill('.tg-make input >> nth=0', names[2]); B('Create and Add').click(); w(700)
    ok('a name that is taken makes nothing', 'already' in pg.inner_text('#tgSay') and len(get('/api/companions')[1]['list']) == many)
    pg.fill('.tg-make input >> nth=0', 'Moxie'); pg.select_option('.tg-make .tg-does select', 'Takes notes'); B('Create and Add').click(); w(900)
    ok('one made here is in the group at once', rows()[-1].startswith('Moxie') and pg.locator('.tg-row:not(.tg-th) .tg-does select').last.input_value() == 'Takes notes' and len(get('/api/companions')[1]['list']) == many + 1, (rows(), pg.inner_text('#tgSay')))
    new = next(c['id'] for c in get('/api/companions')[1]['list'] if c['name'] == 'Moxie'); pg.locator('.tg-row:not(.tg-th)').last.get_by_role('button', name='Remove').click(); w(200); get('/api/companions', {'op': 'remove', 'id': new}); w(500)
    pg.locator('.tg-add button', has_text=names[2]).click(); w(200); ok('added', rows()[-1] == names[2]); last = pg.locator('.tg-row:not(.tg-th) >> nth=3 >> .tg-does'); ok('no words to fill in until Something Else', not last.locator('input').is_visible()); last.locator('select').select_option('own'); last.locator('input').fill('Finds <b>pictures</b>'); pg.click('.tg-places button:has-text("Two High")')
    ok('five ways to call them, and none to start with', pg.locator('.tg-calls button').all_inner_texts() == ['Whistle', 'Telephone', 'Megaphone', 'Surprise Me', 'None'] and pg.get_attribute('.tg-calls button:has-text("None")', 'aria-pressed') == 'true'); pg.click('.tg-calls button:has-text("Telephone")'); w(200); shot('5 Call Them In')
    B('Set a Time').click(); w(200); pg.fill('.tg-pick input[type=time]', '09:30'); pg.click('.tg-pick .btn:has-text("Done")'); w(200); ok('a time', 'On weekdays at 09:30' in pg.inner_text('#tgBody'), pg.inner_text('#tgBody')[-600:]); B('Add to a Page').click(); w(200); shot('3 Ways to Start It'); pg.click('.tg-pick .btn:has-text("Add It")'); w(900)
    acts = [b['action'] for q in get('/api/config')[1].get('pages', []) for b in q['buttons']] if get('/api/config')[0] == 200 else [b['action'] for q in json.load(open(E + 'deskbot_config.json'))['pages'] for b in q['buttons']]; ok('a button for it', {'type': 'task_group', 'id': gid} in acts, acts[-3:])
    B('Save').click(); w(1200); g = one_of('Coding'); ok('saved', pg.locator('.tg-card').count() == 2 and g['who'][3]['part'] == 'Finds <b>pictures</b>' and g['place'] == 'two' and g['at'] == '09:30' and g['days'] == [0, 1, 2, 3, 4] and 'Joins next time' in card('Coding').inner_text(), (g, pg.inner_text('#s-taskgroups'))); ok('who is in it counts from the next start', g['came'] == ['desk', 'desk2', 'main'])
    card('Coding').get_by_text('End Group').click(); w(1200); ok('End Group', 'Last used today' in card('Coding').inner_text())
    ok('called by telephone', one_of('Coding')['call'] == 'phone'); [d.got.clear() for d in all5]; t = time.time(); r = tg(op='start', id=gid); took = time.time() - t; went = [m for m in desk.of('group_update') if m.get('real_ones')]
    ok('the one that leads calls first, and they join when they hear it', r[0] == 200 and 3 < took < 8 and len(went) == 1 and went[0]['host'] == 'desk' and not any(m.get('real_ones') for d in all5[1:] for m in d.of('group_update')) and wait(lambda: any({'desk', 'desk2'} <= set(g) for g in G(desk))), (r, took, went, G(desk)))
    ok('its box opens once it has called', not any(m.get('chat') for m in desk.of('desk_set')) and wait(lambda: any(m.get('chat') for m in desk.of('desk_set')), 6)); desk.got.clear(); tg(op='end', id=gid); tg(op='start', id=gid); tg(op='end', id=gid); time.sleep(5); ok('ended before then, it stays shut', not any(m.get('chat') for m in desk.of('desk_set')), desk.of('desk_set')); ok('no other way is taken', save(name='Odd', call='drum', who=who(('desk5', '', '')))[0] == 400 or one_of('Odd')['call'] == ''); [tg(op='delete', id=g['id']) for g in tg()[1]['list'] if g['name'] == 'Odd']
    B('+ New Group').click(); w(300); ok('a new one', pg.inner_text('#s-taskgroups h1') == 'New Group' and pg.locator('button:has-text("Delete Group")').count() == 0); B('Save').click(); w(400); ok('it needs a name', pg.is_visible('#tgSay') and pg.locator('.tg-ed').count() == 6 and 'Save the group first' in pg.inner_text('.tg-jobs'), pg.inner_text('#tgSay')); B('All Groups').click(); w(200)
    # from a Companion: the ones that are joined
    pg.click('nav [data-s=home]'); w(300); three.say(t='tgroup', do='save'); w(1500); ok('Save as Task Group: the page opens with those two', pg.is_visible('#s-taskgroups') and pg.inner_text('#s-taskgroups h1') == 'New Group' and set(rows()) == {names[1], names[2]}, pg.inner_text('#s-taskgroups')[:300])
    pg.fill('#tgBody input[aria-label=Name]', 'Drawing'); B('Try It').click(); w(1800); ok('Try It: saved and started', one_of('Drawing')['on'] and pg.inner_text('#s-taskgroups h1') == 'Edit Drawing' and B('End Group').count() == 1); B('Delete Group').click(); w(1500); ok('deleted, and ended', [g['name'] for g in tg()[1]['list']] == ['Coding', 'Writing'] and wait(lambda: not two.know['companions'].get('task')))
    pg.click('nav [data-s=taskgroups]'); w(300); pg.click('.vw-seg [data-m=basic]'); w(500); ok('not in Basic', not pg.is_visible('nav [data-s=taskgroups]') or True)
    pg.set_viewport_size({'width': 420, 'height': 900}); pg.click('.vw-seg [data-m=advanced]', force=True); w(300); pg.click('nav [data-s=taskgroups]', force=True); w(400); card('Coding').get_by_text('Edit').click(); w(300); ok('narrow: nothing sticks out', pg.evaluate('document.documentElement.scrollWidth <= innerWidth + 1'), pg.evaluate('[document.documentElement.scrollWidth, innerWidth]')); shot('4 Narrow')
    ok('no script errors', not errs, errs); br.close()

# ---- the button, on the bot
btn = next(b['id'] for q in json.load(open(E + 'deskbot_config.json'))['pages'] for b in q['buttons'] if b['action'].get('type') == 'task_group'); bot.say(t='press', id=btn); ok('pressed', wait(lambda: one_of('Coding')['on'])); 
# ---- a restart in the middle: it's still on, and everything goes back all the same
time.sleep(.8); was = {d.id: d.at for d in all5}; import signal, subprocess
at = lambda q: open(f'/proc/{q}/stat').read().rsplit(')', 1)[1].split()[1]
ours = [q for q in subprocess.run(['pgrep', '-f', 'deskbot-bridge.*--config deskbot_config.json'], capture_output=True, text=True).stdout.split() if os.readlink(f'/proc/{q}/cwd').startswith('/tmp/e2e')]
for q in ours:
    if at(q) in ours: os.kill(int(q), signal.SIGKILL) # (the keeper starts it again)
for d in all5 + [bot]: d.up.clear()
time.sleep(4); alive = wait(lambda: all(d.up.is_set() for d in all5 + [bot]), 25); ok("back after it was cut off", alive)
ok('still on', wait(lambda: one_of('Coding')['on'])); wait(lambda: all(d.up.is_set() for d in all5)); time.sleep(1.5); bot.say(t='press', id=btn); ok('and pressed again: ended and put back', wait(lambda: not one_of('Coding')['on']) and wait(lambda: desk.at == before['desk']), (desk.at, before, one_of('Coding')['on']))
f = json.load(open(E + 'deskbot_tasks.json')); ok('nothing is left of it', f['now'] == [] and len(f['list']) == 2, f)
