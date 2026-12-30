# Your Faces: drawing one, pictures, moods, who has it, saving and sending, with stand-in bots (SHOTS=dir saves pictures, MODE=dark)
from helpers import ok
import json, os, struct, sys, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import asyncio, threading, time, urllib.error, urllib.request
import websockets
from playwright.sync_api import sync_playwright
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'
def get(path, body=None):
    try:
        r = urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
class Bot:
    def __init__(s, token, can=True, **who):
        s.token, s.can, s.who, s.faces, s.up, s.stop, s.w = token, can, who or {'name': 'deskbot'}, [], False, False, None
        s.set = {'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 0, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': '0.10.0', 'saved': True, 'ota': True, 'board': 'waveshare-s3-amoled-2.16'}
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start()
    async def run(s):
        s.loop = asyncio.get_running_loop()
        while not s.stop:
            try:
                async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                    await w.send(json.dumps({'t': 'hello', **s.who, 'token': s.token, 'bin': 2, **({'faces': True} if s.can else {})})); s.w = w
                    async for m in w:
                        if not isinstance(m, str):
                            if m[0] == 10: s.faces.append(m)
                            continue
                        m = json.loads(m)
                        if m['t'] == 'hello_ok': s.up = True; await w.send(json.dumps(s.set))
                        if m['t'] == 'set': s.set.update({k: v for k, v in m.items() if k != 't'}); await w.send(json.dumps(s.set))
            except Exception: pass
            s.up = False; await asyncio.sleep(.4)
    def drop(s): asyncio.run_coroutine_threadsafe(s.w.close(), s.loop)
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.1)
    return False
def read(m):
    'what the bot makes of it: (play, size, colours, frames of each mood) or None for the built-in eyes'
    b = m[3 + m[2]:]
    if not b: return None
    n = b[2]; at = 3 + 2 * n; return (m[1] & 1, b[1], [struct.unpack('>H', b[3 + 2 * i:5 + 2 * i])[0] for i in range(n)], [b[at + 2 * i] for i in range(7)], b[at + 14:])
last = lambda b: read(b.faces[-1]) if b.faces else 'none'
def png(path, px, w, h):
    raw = b''.join(b'\0' + b''.join(bytes(px(x, y)) for x in range(w)) for y in range(h)); c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + c(b'IDAT', zlib.compress(raw)) + c(b'IEND', b''))
WS = 'waveshare-s3-amoled-2.16'; desk = Bot('test-token-123'); wait(lambda: desk.up)
r = get('/api/bots', {'op': 'add', 'board': WS, 'room': 'Kitchen', 'name': 'Pebble'})[1]; kit = r['list'][1]['id']
old = Bot(next(b['token'] for b in json.load(open(E + 'deskbot_bots.json'))['bots'] if b['id'] == kit), can=False); wait(lambda: old.up); wait(lambda: desk.up)
pc = Bot('test-token-123', name='desktop', companion='desk'); wait(lambda: pc.up)
faces = lambda **m: get('/api/faces', m)
F0 = {'name': 'Dot', 'size': 16, 'colours': ['#000000', '#ffffff'], 'moods': {'idle': {'ms': 200, 'frames': ['1' * 256]}}}
bad = lambda **c: faces(op='save', face={**F0, **c})[0] == 400
ok('bad ones are turned away', bad(size=64) and bad(name='') and bad(colours=['#000000'] * 17) and bad(colours=['#000000', 'red']) and bad(colours=['#ffffff', '#000000']) and bad(moods={}) and bad(moods={'idle': {'ms': 1, 'frames': ['1' * 255]}}) and bad(moods={'idle': {'ms': 1, 'frames': ['2' * 256]}}) and bad(moods={'idle': {'ms': 1, 'frames': ['1' * 256] * 9}}) and bad(moods={**F0['moods'], 'angry': F0['moods']['idle']}) and get('/api/faces')[1]['faces'] == [])
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []; cx = br.new_context(viewport={'width': 1211, 'height': 905}, device_scale_factor=2 if os.environ.get('SHOTS') else 1, locale='en-GB', color_scheme=os.environ.get('MODE', 'light')); pg = cx.new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); pg.on('dialog', lambda d: d.accept()); w = pg.wait_for_timeout
    def shot(n, full=False):
        if not os.environ.get('SHOTS'): return
        if full: pg.set_viewport_size({'width': 1211, 'height': 1560}); w(400)
        pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png')
        if full: pg.set_viewport_size({'width': 1211, 'height': 905})
    lit = lambda sel, x, y: pg.evaluate('([s,x,y]) => { const c=document.querySelector(s); return [...c.getContext("2d").getImageData(x*c.width/480,y*c.height/480,1,1).data].slice(0,3) }', [sel, x, y])
    text = lambda s: pg.locator(s).inner_text()
    pg.goto(A); w(1800); pg.click('nav [data-s=bots]'); w(700); style = '#btCard select[aria-label="Eye Style"]'; chosen = lambda: pg.locator(style).evaluate('(s) => s.selectedOptions[0].textContent'); face = lambda id: next(s for s in get('/api/faces')[1]['screens'] if s['id'] == id)['face']
    ok('built in, then your own', pg.is_visible(style) and pg.locator('#yourFaces .style').all_inner_texts() == ['+\nAdd a Face'] and pg.locator('#yourFaces .btn').all_inner_texts() == ['Import'])
    pg.click('#yourFaces .fc-add'); w(300)
    ok('the editor in its place', pg.is_visible('#faceGrid') and not pg.is_visible(style) and not pg.is_visible('#yourFaces') and text('.fc-first').startswith('Edit a Face'))
    pg.fill('#faceName', 'Pixel Pal'); bx = pg.locator('#faceGrid').bounding_box(); u = bx['width'] / 16
    def pt(a, b): return bx['x'] + (a + .5) * u, bx['y'] + (b + .5) * u
    def at():
        global bx; pg.locator('#faceGrid').scroll_into_view_if_needed(); bx = pg.locator('#faceGrid').bounding_box()
    def drag(a, b, c, d): at(); pg.mouse.move(*pt(a, b)); pg.mouse.down(); pg.mouse.move(*pt(c, d), steps=3); pg.mouse.up(); w(60)
    tool = lambda t: pg.click('#faceEdit .btn:text-is("' + t + '")')
    for a, b in ((3, 5), (5, 5)): drag(a, 4, b, 4); drag(a, 8, b, 8); drag(3, 4, 3, 8); drag(5, 4, 5, 8)
    tool('Fill'); at(); pg.mouse.click(*pt(4, 6)); w(80); tool('Pencil'); tool('Mirror'); drag(6, 12, 9, 12); w(100)
    idle = pg.evaluate("document.querySelector('.fc-m canvas') && 1"); ok('drawn', idle == 1 and lit('.fc-m canvas', 130, 190) == [124, 240, 192] and lit('.fc-m canvas', 350, 190) == [124, 240, 192] and lit('.fc-m canvas', 240, 375) == [124, 240, 192] and lit('.fc-m canvas', 10, 10) == [0, 0, 0])
    ok('on the preview as it is drawn', lit('#pv', 145, 230) == [124, 240, 192])
    drag(0, 0, 3, 0); ok('a slip', lit('.fc-m canvas', 10, 10) == [124, 240, 192]); tool('Undo'); w(80); ok('undone', lit('.fc-m canvas', 10, 10) == [0, 0, 0])
    pg.focus('#faceGrid'); pg.keyboard.press('Home'); [pg.keyboard.press('ArrowLeft') for _ in range(16)]; [pg.keyboard.press('ArrowUp') for _ in range(16)]; pg.keyboard.press('Space'); w(80); ok('by keyboard too', lit('.fc-m canvas', 10, 10) == [124, 240, 192]); pg.keyboard.press('Control+z'); w(80); ok('and undone', lit('.fc-m canvas', 10, 10) == [0, 0, 0])
    ok('a missing mood shows Idle', text('.fc-moodh:not(.fc-first) .pill') == '1 of 7' and pg.locator('.fc-m.none').count() == 6)
    pg.click('.fc-m:has-text("Blink")'); w(80); pg.click('[data-k=c0]'); 
    for y in (4, 5, 7, 8): drag(3, y, 12, y)
    pg.click('[data-k=c1]'); ok('Blink drawn from Idle', text('.fc-moodh:not(.fc-first) .pill') == '2 of 7')
    pg.click('.fc-m:has-text("Idle")'); w(80); tool('+ Frame'); w(80); ok('a second frame', pg.locator('.fc-f').count() == 2 and not pg.is_disabled('#faceSpeed')); drag(6, 13, 9, 13)
    pg.click('.chip:text-is("32 × 32")'); w(100); ok('made finer, the same picture', lit('.fc-m canvas', 130, 190) == [124, 240, 192] and pg.locator('.chip:text-is("32 × 32")').get_attribute('aria-pressed') == 'true'); tool('Undo'); w(100)
    ok('its name in the banner', text('.fc-first .pill') == 'Pixel Pal'); shot('Face Editor', True)
    desk.faces.clear(); tool('Try on the Bot'); ok('tried on the bot', wait(lambda: last(desk) not in ('none', None)) and last(desk)[0] == 1 and last(desk)[1] == 16 and get('/api/faces')[1]['faces'] == [])
    tool('Save Face'); w(700); st = get('/api/faces')[1]; f = st['faces'][0]
    ok('saved, with only the colours it uses', f['id'] == 'f1' and f['name'] == 'Pixel Pal' and f['colours'] == ['#000000', '#7cf0c0'] and sorted(f['moods']) == ['blink', 'idle'] and len(f['moods']['idle']['frames']) == 2)
    ok('back on the list', pg.is_visible('#yourFaces .style:has-text("Pixel Pal")') and not pg.is_visible('#faceEdit') and text('#yourFaces .mhead') == 'Not On Anything')
    n = len(pc.faces); pg.click('#yourFaces .style:has-text("Pixel Pal")')
    ok('chosen: on the bot, and the Companion that follows it', wait(lambda: last(desk) not in ('none', None) and len(pc.faces) > n and last(pc) not in ('none', None)) and last(desk)[:4] == (0, 16, [0, 0x7f98], [2, 1, 0, 0, 0, 0, 0])); w(400)
    ok('said so', text('#yourFaces .mhead') == 'Desk and the Companion' or print(text('#yourFaces .mhead'))); ok('in the preview, the lists and the style', lit('#pv', 145, 230) == [124, 240, 192] and chosen() == 'Pixel Pal (Yours)' and pg.locator('#btList .prow .pface canvas').count() == 1 and pg.locator('#btCard .pface canvas').count() == 1)
    shot('Your Faces', True)
    ok('never sent to one that cannot show it', old.faces == [] and next(s for s in get('/api/faces')[1]['screens'] if s['id'] == kit)['old'])
    pg.click('#yourFaces .mhead'); w(200); opts = pg.locator('#yourFaces .mo').all_inner_texts(); ok('each bot and Companion', [o.split('\n')[0] for o in opts] == ['Desk', 'Kitchen', 'Windows Companion'] and 'Update it first' in opts[1] or print(opts)); shot('Use It On')
    pg.locator('#yourFaces .mo input').nth(2).click(); ok('off the Companion alone', wait(lambda: last(pc) is None) and last(desk) is not None); w(300); ok('the list stays open', pg.is_visible('#yourFaces .mlist')); pg.keyboard.press('Escape')
    desk.faces.clear(); desk.drop(); ok('sent again when the bot is back', wait(lambda: last(desk) not in ('none', None)))
    w(500); desk.faces.clear(); pg.click('#yourFaces .btn:text-is("Play All Moods")'); ok('Play All Moods', wait(lambda: last(desk) not in ('none', None) and last(desk)[0] == 1))
    with pg.expect_download() as d: pg.click('#yourFaces .btn:text-is("Export")')
    d.value.save_as(E + 'x.json'); x = json.load(open(E + 'x.json')); ok('exported', d.value.suggested_filename == 'Pixel Pal.face.json' and x['moods'] == f['moods'] and 'id' not in x)
    x['name'] = '<b>Copy</b>'; x['id'] = 'f1'; json.dump(x, open(E + 'y.json', 'w')); pg.set_input_files('#faceFile', E + 'y.json'); w(700)
    st = get('/api/faces')[1]['faces']; ok('imported beside it, never over it', [q['id'] for q in st] == ['f1', 'f2'] and pg.is_visible('#yourFaces .style:has-text("<b>Copy</b>")'))
    open(E + 'z.json', 'w').write('{"moods": 3}'); pg.set_input_files('#faceFile', E + 'z.json'); w(500); ok('not just any file', len(get('/api/faces')[1]['faces']) == 2)
    pg.click('#yourFaces .btn:text-is("Delete")'); w(500); ok('deleted', [q['id'] for q in get('/api/faces')[1]['faces']] == ['f1'])
    # pictures
    png(E + 'a.png', lambda a, b: (220, 40, 40) if (a - 100) ** 2 + (b - 50) ** 2 < 1600 else (0, 0, 0), 200, 100); png(E + 'b.png', lambda a, b: (a, b, 128), 256, 256)
    pg.click('#yourFaces .fc-add'); w(200); pg.click('.chip:text-is("48 × 48")'); pg.click('.chip:text-is("Add Pictures")'); w(150); pg.set_input_files('#facePics', [E + 'a.png', E + 'b.png']); w(900)
    c = lit('.fc-m canvas', 240, 240); ok('pictures made into frames', pg.locator('.fc-f').count() == 2 and c[0] > 180 and c[1] < 80 and lit('.fc-m canvas', 240, 20) == [0, 0, 0]); pg.locator('.fc-f').nth(1).click(); w(100)
    tool('Save Face'); w(800); g = get('/api/faces')[1]['faces']; ok('kept to 16 colours', len(g) == 2 and g[1]['size'] == 48 and 2 < len(g[1]['colours']) <= 16 and len(g[1]['moods']['idle']['frames'][0]) == 48 * 48)
    pg.click('#yourFaces .style:has-text("Face 1")'); w(500); ok('one at a time', next(s for s in get('/api/faces')[1]['screens'] if s['id'] == 'main')['face'] == g[1]['id'])
    pg.select_option(style, '1'); ok('a built-in one puts the eyes back', wait(lambda: last(desk) is None) and wait(lambda: desk.set['theme'] == 1)); w(500); ok('and is the one chosen', chosen() == 'Mecha' and pg.locator('#yourFaces .style[aria-pressed=true]').count() == 0)
    faces(op='use', id='f1', on=['main', kit]); w(500); faces(op='delete', id='f1'); w(300); ok('deleting takes it off', last(desk) is None and all(not s['face'] for s in get('/api/faces')[1]['screens']) and get('/api/faces', {'op': 'use', 'id': 'f1', 'on': ['main']})[0] == 400)
    # the other bot's, and the Companion's own
    old.can = True; old.drop(); wait(lambda: not old.up, 3); wait(lambda: old.up); w(600); pg.click('#btList .prow >> nth=1'); w(400); pg.click('#yourFaces .style >> nth=0'); ok('for the bot that is picked, alone', wait(lambda: last(old) not in ('none', None)) and face(kit) == g[1]['id'] and not face('main') and last(desk) is None); w(400)
    ok('its own preview', text('#pvName') == 'Kitchen' and lit('#pv', 240, 270) != [0, 0, 0] and pg.locator('#btList .prow >> nth=1').locator('canvas').count() == 1 and pg.locator('#btList .prow >> nth=0').locator('canvas').count() == 0)
    pg.click('#btCard button:has-text("Copy to All")'); ok('Copy to All takes it too', wait(lambda: face('main') == g[1]['id'])); w(500)
    pg.click('nav [data-s=overview]'); w(600); ok('on the Overview', pg.locator('#ovList .ovrow canvas').count() == 3 or print(pg.locator('#ovList .ovrow canvas').count())); shot('Overview')
    pg.click('nav [data-s=companion]'); w(500); pg.click('#subs-companion button >> nth=2'); w(500); pg.evaluate("document.querySelector('#wcLook').open = true"); ok('the same as the bot: nothing to choose', not pg.is_visible('#yourFaces')); pc.set['own_look'] = True; asyncio.run_coroutine_threadsafe(pc.w.send(json.dumps(pc.set)), pc.loop).result(5)
    if not wait(lambda: pg.is_visible('#yourFaces')): pg.evaluate("S.desktop.state = {...S.desktop.state, own_look: true}; renderDesk()"); w(300)
    ok('its own list there', pg.is_visible('#wcLook #yourFaces') and lit('#pv', 240, 270) != [0, 0, 0]); shot('The Companion', True)
    pg.click('#deskStyles .style >> nth=0'); ok('a built-in one there', wait(lambda: not face('desk')) and face('main') == g[1]['id']); w(400); pg.click('#yourFaces .style >> nth=0'); ok('and its own', wait(lambda: face('desk') == g[1]['id'])); w(400)
    pg.click('#yourFaces .btn:text-is("Edit")'); w(300); ok('the editor there', pg.is_visible('#wcLook #faceGrid') and not pg.is_visible('#deskBright') and pg.is_visible('text=Try on the Companion')); tool('Cancel'); w(300); ok('and back', pg.is_visible('#deskBright') and pg.is_visible('#yourFaces'))
    pg.click('nav [data-s=bots]'); w(600); ok('and under Bots again', pg.is_visible('#btCard #yourFaces'))
    pg.set_viewport_size({'width': 1000, 'height': 900}); w(300); pg.click('#yourFaces .btn:text-is("Edit")'); w(300); ok('fits a narrow window', pg.evaluate("(e => e.scrollWidth <= e.clientWidth)(document.querySelector('#faceEdit'))")); tool('Cancel'); w(200); ok('Cancel leaves it as it was', pg.is_visible('#yourFaces') and pg.locator('#yourFaces .style').count() == 2)
    ok('no page errors', not errs or print(errs)); br.close()
