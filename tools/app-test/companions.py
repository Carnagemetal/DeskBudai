# Several Windows Companions: one is as it was, then each with its own name and AIs, joined into a group, and the page.
# With stand-in Companions: tools/app-test/run.sh companions.py   (SHOTS=dir saves pictures, MODE=dark for dark ones)
import asyncio, http.server, json, os, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'
def ok(what, x, more=''): print('ok  ' if x else 'FAIL', what, '' if x else more, flush=True)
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
        who = 'gemini' if s.path.startswith('/gem') else 'chatgpt'; m = json.loads(s.rfile.read(int(s.headers['Content-Length'])))['messages']; asked.append((who, m)); time.sleep(.2)
        s.send({'choices': [{'message': {'content': who.title() + ' says morning.'}}], 'usage': {'prompt_tokens': 12, 'completion_tokens': 3}})
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1', 9914), T).serve_forever, daemon=True).start()
class Desk:
    def __init__(s, id=None):
        s.id, s.got, s.know, s.up, s.closed = id, [], {}, threading.Event(), None
        s.state = {'t': 'desk_state', 'size': 280, 'edge': True, 'on_top': True, 'eye': -1, 'theme': 2, 'volume': 70, 'anim': {'on': True, 'speed': 100}, 'own_look': bool(id and id != 'desk')}
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); s.up.wait(4); time.sleep(.4)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        try:
            async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as s.w:
                await s.w.send(json.dumps({'t': 'hello', 'name': 'desktop', 'token': 'test-token-123', 'bin': 2, 'more': True, 'all': True, **({'companion': s.id} if s.id else {})}))
                async for m in s.w:
                    if not isinstance(m, str): continue
                    m = json.loads(m); s.got.append(m); s.know[m['t']] = m
                    if m['t'] == 'hello_ok': await s.w.send(json.dumps(s.state)); s.up.set()
                    if m['t'] == 'desk_set' and not {'chat', 'quit'} & set(m): s.state.update({k: v for k, v in m.items() if k != 't' and '_' not in k or k in s.state and k != 't'}); await s.w.send(json.dumps(s.state))
        except websockets.ConnectionClosed: pass
        s.closed = s.w.close_code; s.up.set()
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
    def last(s, t): return s.know.get(t, {}) if t in ('companions', 'stickies') else (s.of(t) or [{}])[-1]
    def ask(s, q, n=1): s.got.clear(); s.say(t='ask', text=q); wait(lambda: len([m for m in s.of('busy') if not m['on']]) >= n, 25); return s.last('reply').get('text', '')
    def end(s): asyncio.run_coroutine_threadsafe(s.w.close(), s.loop); wait(lambda: s.closed)
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
co = lambda **m: get('/api/companions', m)
by = lambda i: next(c for c in get('/api/companions')[1]['list'] if c['id'] == i)
# ---- one, as it always was (an older one doesn't say which it is)
one = Desk(); ok('one: nobody else', not one.last('companions').get('list') and one.last('hello_ok')['name'] == 'DeskBudai')
a = one.ask('Hello there'); ok('one: answers as before', 'Hello there' in a and one.of('reply') and not one.of('answering'), a); one.ask('Everyone, hello there'); ok('one: “everyone” is only a word', not one.of('answering') and any('Everyone, hello there' in m['text'] for m in one.of('heard')))
ok('one that was never added is turned away', wait(lambda: Desk('desk7').closed == 4001)); ok('and the one is still there', get('/api/state')[1]['desktop']['connected'])
r = get('/api/desktop', {'eye': 0x7FE0A8}); ok('one: its eye colour', r[0] == 200 and wait(lambda: one.state['eye'] == 0x7FE0A8)); get('/api/desktop', {'eye': -1})
# ---- another
r = co(op='add'); two_id = r[1]['list'][1]['id']; ok('added', r[0] == 200 and two_id == 'desk2' and r[1]['list'][1]['name'] == 'Sprout', r); two = Desk('desk2')
ok('its own look and name', wait(lambda: two.state['eye'] == 0x7FE0A8 or two.state['eye'] > 0) and two.last('hello_ok')['name'] == 'Sprout' and by('desk')['name'] == 'DeskBudai')
ok('each knows of the other', wait(lambda: [m['name'] for m in one.last('companions')['list']] == ['DeskBudai', 'Sprout'] and two.last('companions')['me'] == 'desk2'))
ok('no two names the same, nor everyone', [co(op='set', id='desk', name=n)[0] for n in ('sprout', 'Everyone', 'Gemini', ' ')] == [400, 400, 400, 400] or print([co(op='set', id='desk', name=n) for n in ('sprout', 'Everyone', 'Gemini', ' ')]))
ok('renamed', co(op='set', id='desk', name='Buddy')[0] == 200 and wait(lambda: one.last('name').get('name') == 'Buddy'))
ok('an AI that is not connected', co(op='set', id='desk2', ais=['gemini'])[0] == 400)
get('/api/ai/key', {'platform': 'gemini', 'key': 'gemkey123'}); get('/api/config', {'ai': {'gemini': {'model': 'gemini-3-flash'}}}); ok('Gemini is connected', wait(lambda: 'gemini' in get('/api/state')[1]['ask']['connected']))
ok('its own AI', co(op='set', id='desk2', ais=['gemini'])[0] == 200 and by('desk2')['ais'] == ['gemini'] and by('desk')['ais'] == ['claude'], by('desk2'))
ok('it answers with that', 'Gemini' in two.ask('What time is best?') and asked[-1][0] == 'gemini', two.got)
one.got.clear(); two.got.clear(); one.say(t='ask', text='Sprout, name my fern'); ok('by its name, from the other', wait(lambda: two.of('reply')) and two.last('heard')['text'] == 'Name my fern' and one.last('toast')['text'] == 'Asking Sprout' and not one.of('reply'), (one.got[-4:], two.got[-4:]))
ok('it remembers its own chat only', any('What time is best' in str(m) for m in asked[-1][1]) and not any('Hello there' in str(m) for m in asked[-1][1]))
co(op='options', by_name=False); one.got.clear(); two.got.clear(); one.ask('Sprout, hello again'); ok('not by name when that is off', one.of('reply') and not two.of('reply')); co(op='options', by_name=True)
# ---- the main one gets what's for you
sticky = lambda d: d.last('stickies').get('items')
get('/api/say', {'text': 'hi'}); co(op='main', id='desk2'); ok('another is the main one', by('desk2')['main'] and wait(lambda: [m['main'] for m in one.last('companions')['list']] == [False, True]) and sticky(one) == [] and two.of('stickies'))
one.got.clear(); two.got.clear(); get('/api/config', {'name': 'DeskBudai'}); co(op='main', id='desk')
get('/api/desktop', {'id': 'desk2', 'size': 200}); ok('its settings by themselves', wait(lambda: two.state['size'] == 200) and one.state['size'] == 280)
co(op='copy', id='desk2', part='window'); ok('copied to the others', wait(lambda: one.state['size'] == 200)); ok('nothing else to copy', co(op='copy', id='desk2', part='pages')[0] == 400)
# ---- three, joined
def later(d, q, **m): d.got.clear(); d.say(t='ask', text=q, **m); wait(lambda: d.of('reply_more')); return time.time()
long = 'One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty'
t = later(one, long); one.say(t='stop'); ok('Stop, while it answers', wait(lambda: one.of('stopped') and one.of('busy') and not one.of('busy')[-1]['on'], 1) and time.time() - t < .9, one.got[-5:]); k = len(one.got); time.sleep(1); ok('nothing more comes', not [m for m in one.got[k:] if m['t'] in ('reply', 'reply_more', 'say')], one.got[k:])
later(one, long); two.got.clear(); two.say(t='ask', text='Buddy, stop'); ok('stopped from another one, by its name', wait(lambda: one.of('stopped')) and wait(lambda: two.of('nothing')) and not two.of('heard') and not two.of('reply'), (one.got[-3:], two.got))
one.got.clear(); one.say(t='stop'); ok('nothing to stop', wait(lambda: one.of('nothing')) and not one.of('stopped')); ok('and it answers again', 'And now' in one.ask('And now?'))
two.got.clear(); one.got.clear(); one.say(t='ask', text='What is a fern?', to='desk2'); ok('Ask Another', wait(lambda: two.of('reply')) and two.last('heard')['text'] == 'What is a fern?' and not one.of('reply'), one.got)
speak = lambda: json.load(open(E + 'deskbot_config.json'))['voice'].get('speak', 'voice'); one.say(t='speak_all', on=True); ok('Speak Typed Replies', wait(lambda: speak() == 'all') and wait(lambda: one.last('all_set').get('speak') == 'all')); one.say(t='speak_all', on=False); wait(lambda: speak() == 'voice'); get('/api/config', {'voice': {'speak': 'off'}}); one.got.clear(); one.say(t='speak_all', on=True); ok('Never wins', wait(lambda: 'Never' in one.last('toast').get('text', '')) and speak() == 'off'); get('/api/config', {'voice': {'speak': 'voice'}})
co(op='add'); three = Desk('desk3'); ok('a third', wait(lambda: len(one.last('companions')['list']) == 3) and by('desk3')['name'] == 'Pip')
two.got.clear(); one.got.clear(); three.say(t='group', do='near', id='desk2', side=2); ok('held near: those sides light up', wait(lambda: two.last('group_near').get('side') == 2))
two.say(t='group', do='join', to='desk', col=1, row=0); G = lambda d: d.last('companions').get('groups')
ok('joined', wait(lambda: G(one) and G(one)[0]['cells'] == [['desk', 0, 0], ['desk2', 1, 0]] and G(one)[0]['host'] == 'desk'), G(one)); time.sleep(.8); ok('no box opens by itself', not any(m.get('chat') for m in one.of('desk_set') + two.of('desk_set')))
one.say(t='group', do='mark', id='desk2', what=1); ok('the one that is spoken to shows it', wait(lambda: two.last('group_mark').get('what') == 1)); two.say(t='group', do='mark', id='desk', what=1); time.sleep(.3); ok('only the one that listens for them says so', not one.of('group_mark'))
three.say(t='group', do='join', to='desk2', col=1, row=1); time.sleep(.4); ok('not under a row', len(G(one)[0]['cells']) == 2); three.say(t='group', do='join', to='desk2', col=1, row=-1); ok('on top of one', wait(lambda: len(G(one)[0]['cells']) == 3)); three.say(t='group', do='join', to='desk', col=5, row=5); time.sleep(.3); ok('nowhere else', G(one)[0]['cells'] == [['desk3', 1, 0], ['desk', 0, 1], ['desk2', 1, 1]], G(one))
one.say(t='group', do='open', on=True); ok('the others are told it is open', wait(lambda: G(three)[0]['open']))
n = len(asked); one.got.clear(); two.got.clear(); one.ask('Everyone, when to water it?'); ans = one.of('answering')
ok('everyone answers there, in turn, the same AI once', [(m['id'], m['follow'], m['with']) for m in ans] == [('desk', False, ['desk3']), ('desk2', True, [])] and not two.of('reply') and len(asked) == n + 1, ans)
ok('the right ones', [r['text'].split('\n\n')[1][:6] for r in one.of('reply') if r['text'].startswith('\u201cWhen to water it?')] != [] and any('Gemini says' in r['text'] for r in one.of('reply')))
n = len(asked); one.ask('Everyone, take a note: the bins go out on Monday'); ok('something for the PC is done once, and no AI is told', [m['id'] for m in one.of('answering')] == ['desk'] and 'Noted' in one.last('reply').get('text', '') and len(asked) == n and not any('Asking' in m['text'] for m in one.of('step')), (one.got, len(asked) - n))
one.ask('Sprout, and in winter?'); ok('one of them by name', [m['id'] for m in one.of('answering')] == ['desk2'] and one.last('heard')['text'] == 'And in winter?'); ok('the group has a chat of its own', any('When to water it' in str(m) for m in asked[-1][1]) and not any('name my fern' in str(m).lower() for m in asked[-1][1]))
one.say(t='group', do='pick', id='desk2'); ok('picked', wait(lambda: G(one)[0]['to'] == 'desk2')); one.ask('And in spring?'); ok('it goes to that one', [m['id'] for m in one.of('answering')] == ['desk2'])
one.say(t='group', do='pick', id='desk'); wait(lambda: G(one)[0]['to'] == 'desk'); one.say(t='group', do='pick', id='desk2'); wait(lambda: G(one)[0]['to'] == 'desk2'); one.ask('Ask all, best pot for it?'); st = [m for m in one.of('all') if m.get('k') == 'start']; ok('the main one leads, whoever is picked', [m['id'] for m in one.of('answering')] == ['desk'] and st and st[0]['ais'][0][0] == 'claude', (one.of('answering'), st)); one.say(t='group', do='pick', id='desk'); wait(lambda: G(one)[0]['to'] == 'desk'); one.ask('Ask all, best pot for it?'); rn = [m['n'] for m in one.of('all') if m.get('k') == 'start']; one.got.clear(); one.say(t='all_carry', n=rn[-1] if rn else 0, what='gemini'); ok('carry on listens', wait(lambda: any(m.get('listen') for m in one.of('wake'))), one.got)
n = len(asked); one.ask('Clay or plastic?'); ok('the one that is picked goes on with that AI', len(asked) == n + 1); n = len(asked); one.say(t='group', do='pick', id='desk3'); wait(lambda: G(one)[0]['to'] == 'desk3'); one.ask('And how big?'); ok('another one keeps its own', len(asked) == n and [m['id'] for m in one.of('answering')] == ['desk3'], one.got); one.say(t='group', do='pick', id='desk2')
three.say(t='group', do='pick', open=True); ok('a face pressed: that one, and the box', wait(lambda: G(one)[0]['to'] == 'desk3' and any(m.get('chat') for m in one.of('desk_set'))))
for d in (one, two, three): d.got.clear()
three.say(t='group', do='tuck', on=True); ok('hiding is for all that are joined', wait(lambda: all(any(m.get('tuck') is True for m in d.of('desk_set')) for d in (one, two, three))) and wait(lambda: all(c['tuck'] for c in one.last('companions')['list'])))
one.say(t='group', do='out', on=True); ok('they hide with the one that has the box', wait(lambda: two.last('group_out').get('on') is True and three.last('group_out').get('on') is True) and not one.of('group_out')); two.say(t='group', do='out', on=False); time.sleep(.3); ok('only that one says so', three.last('group_out')['on'] is True)
r = get('/api/desktop', {'id': 'desk2', 'tuck': False}); ok('and from the app', wait(lambda: not any(c['tuck'] for c in one.last('companions')['list'])))
ok('kept', len(json.load(open(E + 'deskbot_config.json'))['desktop']['groups'][0]) == 3)
one.say(t='group', do='order', ids=['desk2', 'desk3', 'nobody']); ok('their order in the chat box is kept', wait(lambda: G(one)[0]['order'] == ['desk2', 'desk3'])); one.ask('Everyone, and at noon?'); ok('and they answer in it', [(m['id'], m['with']) for m in one.of('answering')] == [('desk', ['desk3']), ('desk2', [])], one.of('answering'))
three.got.clear(); one.got.clear(); three.say(t='group', do='pick', bar=True); ok('one click: the bar, not the box', wait(lambda: one.of('group_bar')) and not any(m.get('chat') for m in one.of('desk_set')))
one.say(t='group', do='leave', id='desk3', x=40, y=50); ok('one is pulled out', wait(lambda: three.last('group_go') == {'t': 'group_go', 'x': 40, 'y': 50} and len(G(one)[0]['cells']) == 2))
three.say(t='group', do='leave', id='desk2'); time.sleep(.3); ok('not by one outside', len(G(one)[0]['cells']) == 2)
two.end(); ok('one goes: no group', wait(lambda: G(one) == [])); two = Desk('desk2'); ok('back: joined again', wait(lambda: G(one) and len(G(one)[0]['cells']) == 2))
two.say(t='group', do='leave'); ok('split', wait(lambda: G(one) == [] and G(two) == [])); two.ask('Still there?'); ok('with its own chat', any('ame my fern' in str(m) for m in asked[-1][1]) and not any('water it' in str(m) for m in asked[-1][1]))
two.say(t='chat_load', turns=[["what's on my shopping list", 'Shopping: Capers'], ['Name a fast animal', 'A cheetah']]); two.ask('And a slow one?'); ok('an old chat goes on, without what was for the PC alone', 'cheetah' in str(asked[-1][1]) and 'Capers' not in str(asked[-1][1]), asked[-1][1])
get('/api/desktop', {'id': 'desk3', 'eye': 0x8AB4FF}); ok('the colour on its card too', wait(lambda: by('desk3')['eye'] == 0x8AB4FF))
three.end(); co(op='remove', id='desk3'); ok('removed', len(get('/api/companions')[1]['list']) == 2 and co(op='remove', id='desk')[0] == 400); co(op='add'); ok('a new one never gets a removed one\'s chats', [c['id'] for c in get('/api/companions')[1]['list']][-1] == 'desk4'); three = Desk('desk4'); co(op='set', id='desk4', name='Panel', eye=0xF5BC5D, ais=['', 'gemini'])
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []; pg = br.new_context(viewport={'width': 1211, 'height': 1180}, locale='en-GB', color_scheme=os.environ.get('MODE', 'light')).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout; pg.on('dialog', lambda d: d.accept())
    shot = lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png')
    # (it says it works on Windows only, here: the switches are looked at as they are there)
    pg.route('**/api/state*', lambda r: (lambda x, j: (j.get('desktop', {}).update(supported=True, on=True), r.fulfill(response=x, json=j)))(*(lambda x: (x, x.json()))(r.fetch())))
    pg.goto(A); w(2000); pg.click('nav [data-s=companion]'); w(700); ok('the sub-tabs', pg.locator('#subs-companion button').all_inner_texts() == ['Companions', 'Size and Position', 'Pages and Appearance', 'Animations', 'Link and Help'], pg.locator('#subs-companion button').all_inner_texts())
    ok('a card each', pg.locator('.wccard').count() == 3 and '3 Companions' in pg.inner_text('#wcMany') and pg.locator('.wccard.main').count() == 1 and not pg.is_visible('#wcTop') and not pg.is_visible('#wcFor')); shot('1 Companions')
    card = lambda n: f'.wccard >> nth={n} >> '
    fits = "l => l.every(h => { const t = h.querySelector('.mname'); return t.scrollWidth <= t.clientWidth && t.getBoundingClientRect().right <= h.getBoundingClientRect().right - 30; })"
    ok('the AI names fit their boxes', pg.eval_on_selector_all('.wccard .mhead:has(.mname)', fits), pg.eval_on_selector_all('.wccard .mhead:has(.mname)', "l=>l.map(h=>{const t=h.querySelector('.mname');return [t.textContent,t.scrollWidth,t.clientWidth,h.clientWidth,t.getBoundingClientRect().right-h.getBoundingClientRect().right]})"))
    pg.click(card(1) + '.mhead'); w(300); ok('the same list of AIs', 'Gemini' in pg.inner_text(card(1) + '.mlist')); shot('2 Its AIs'); pg.click(card(1) + '.mlist label:has-text("The Usual")'); w(500); ok('ticked', set(by('desk2')['ais']) == {'gemini', 'claude'}, by('desk2')); pg.click(card(1) + '.aidone button'); w(200)
    drop = lambda k: pg.click(card(1) + f'.mhead[data-k={k}desk2]'); drop('eye'); w(300); ok('fourteen colours', pg.locator(card(1) + '.wcgrid14 button').count() == 14 and pg.locator('.wcgrid14').count() == 1); shot('2a Eye Colour'); pg.click(card(1) + '.wcgrid14 button:has-text("Pink")'); ok('a colour', wait(lambda: two.state['eye'] == 0xF48FB8)); w(300); ok('and it says so', 'Pink' in pg.inner_text(card(1) + '.mhead[data-k=eyedesk2]') and pg.locator('.wcgrid14').count() == 0)
    drop('eye'); w(200); pg.click(card(1) + 'button:has-text("Pick My Own")'); w(300); pg.locator(card(1) + '.wcsq').click(position={'x': 200, 'y': 20}); w(200); shot('2b Pick My Own'); pv = lambda: pg.evaluate("getComputedStyle(document.querySelectorAll('.wccard > .wcface')[1]).getPropertyValue('--eye').trim()"); ok('the preview changes as you pick', pv() != '#f48fb8', pv())
    pg.fill(card(1) + '.wchex input', '#nonsense'); ok('not a colour', pg.is_disabled(card(1) + '.wchex button')); pg.fill(card(1) + '.wchex input', '#001080'); w(200); lit = pv(); pg.click(card(1) + '.wchex button'); ok('a dark one is lightened, and the preview was right', wait(lambda: two.state['eye'] not in (0xF48FB8, 0x001080)) and '#%06x' % two.state['eye'] == lit, (two.state['eye'], lit)); w(300); ok('My Own', 'My Own' in pg.inner_text(card(1) + '.mhead[data-k=eyedesk2]'))
    pg.click(card(1) + 'label.switch:has(input[aria-label$="Now Playing Banner"])'); ok('banner off, and it\'s told', wait(lambda: by('desk2')['banner'] is False and two.last('companions').get('no_banner') == ['desk2']), two.last('companions').get('no_banner')); pg.click(card(1) + 'label.switch:has(input[aria-label$="Now Playing Banner"])'); ok('and on again', wait(lambda: by('desk2')['banner'] and two.last('companions').get('no_banner') == []))
    drop('tilt'); w(200); shot('2c Eye Tilt'); pg.click(card(1) + '.wceyes button:has-text("Upright")'); ok('upright', wait(lambda: two.state.get('upright') is True) and by('desk2')['upright'] and wait(lambda: any(m.get('upright') for m in one.last('companions')['list'])), two.state); drop('eye'); pg.keyboard.press('Escape'); w(200); ok('Escape shuts it', pg.locator('.wcgrid14').count() == 0); drop('eye'); pg.click(card(1) + '.wcgrid14 button:has-text("Green")'); w(300)
    pg.fill(card(1) + 'input[type=text]', 'Buddy'); pg.keyboard.press('Enter'); w(500); ok('a name that is taken', 'called Buddy already' in pg.inner_text('#wcMany')); pg.fill(card(1) + 'input[type=text]', 'Clover'); pg.keyboard.press('Enter'); w(500); ok('and one that is not', by('desk2')['name'] == 'Clover' and not pg.locator('#wcMany .err').is_visible())
    pg.click(card(1) + 'button:has-text("Make Main")'); w(500); ok('the main one', by('desk2')['main'] and pg.locator('#wcMany select').input_value() == 'desk2'); pg.select_option('#wcMany select', 'desk'); w(400)
    pg.click('#subs-companion button >> nth=1'); w(500); ok('whose settings', pg.is_visible('#wcFor') and pg.is_visible('#wcTop') and 'Buddy ★' in pg.inner_text('#wcFor .mhead')); pg.click('#wcFor .mhead'); w(300); shot('3 Change Settings For')
    pg.click('#wcFor .wcopt >> nth=2'); w(400); one.got.clear(); pg.evaluate("document.getElementById('deskSize').value=320; document.getElementById('deskSize').dispatchEvent(new Event('input'))"); ok('only that one changes', wait(lambda: three.state['size'] == 320) and one.state['size'] == 200, (three.state['size'], one.state['size'])); w(1800); ok('and it stays shown', pg.input_value('#deskSize') == '320')
    pg.click('#wcFor .mhead'); w(200); pg.click('.wcall'); ok('copied to all', wait(lambda: one.state['size'] == two.state['size'] == 320)); w(300)
    pg.click('#subs-companion button >> nth=3'); w(500); ok('on the others too', pg.is_visible('#wcFor') and pg.is_visible('#anAll')); shot('4 Animations'); pg.click('#subs-companion button >> nth=0'); w(300)
    for _ in range(2): pg.click('.wccard:last-child button:has-text("Remove")'); w(700)
    ok('one again: no picker', pg.locator('.wccard').count() == 1 and pg.locator('.wccard .btn').count() == 1 or print(pg.locator('.wccard .btn').all_inner_texts())); shot('5 Only One'); pg.click('#subs-companion button >> nth=1'); w(400); ok('as it was', not pg.is_visible('#wcFor') and pg.is_visible('#wcTop'))
    pg.click('#subs-companion button >> nth=0'); pg.click('.vw-seg [data-m=basic]'); w(500); ok('not in Basic', not pg.is_visible('#wcMany') and pg.is_visible('#wcWindow') and not pg.is_visible('#subs-companion button >> nth=0'))
    pg.set_viewport_size({'width': 420, 'height': 900}); pg.click('.vw-seg [data-m=advanced]', force=True); w(400); ok('no script errors', not errs, errs); br.close()
one.ask('Everyone, hello there'); ok('and the one answers as before', not one.of('answering') and not one.last('companions').get('list') and one.of('reply'))
# ---- shut down from the right-click menu: all of them off, and only the one switched back on returns
r = co(op='add'); ids = lambda: [c['id'] for c in get('/api/companions')[1]['list'] if c['on']]; wait(lambda: len(ids()) == 2)
one.say(t='desk_shut'); ok('shut down: all of them off', wait(lambda: get('/api/state')[1]['desktop']['on'] is False), get('/api/state')[1]['desktop'])
co(op='set', id='desk', on=True); ok('one switched back on comes alone', wait(lambda: ids() == ['desk']), ids())
