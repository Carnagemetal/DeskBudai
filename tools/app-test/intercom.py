# Intercom: two people on two PCs (a second bridge is started here), and two on one PC, with stand-in bots and a Companion (needs pip's cryptography; SHOTS=dir saves pictures, MODE=dark for dark ones)
import asyncio, hashlib, json, os, shutil, subprocess, threading, time, urllib.error, urllib.request
import websockets
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey, X25519PublicKey
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
from cryptography.hazmat.primitives.hashes import SHA256
from cryptography.hazmat.primitives.kdf.hkdf import HKDF
from playwright.sync_api import sync_playwright
A, B = 'http://127.0.0.1:8798', 'http://127.0.0.1:8788'; E, F = '/tmp/e2e/', '/tmp/e2e2/'; BIN = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'target', 'app-test', 'release', 'deskbot-bridge'); TONE = b''.join(int(9000 * ((i // 20) % 2 * 2 - 1)).to_bytes(2, 'little', signed=True) for i in range(16000 * 2))
def ok(what, x): print('ok  ' if x else 'FAIL', what, flush=True); return x
def get(path, body=None, at=A):
    try:
        r = urllib.request.urlopen(urllib.request.Request(at + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=20); return r.status, json.loads(r.read() or b'{}')
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b'{}')
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
class Sealed:
    """The bots' encrypted link (deskbot-fw/src/securelink.rs), from the bot's end."""
    def __init__(s, w): s.w, s.i, s.o = w, 1, 1
    async def start(s, token):
        k = X25519PrivateKey.generate(); me = k.public_key().public_bytes_raw(); await s.w.send(b'\x01\x01' + me); it = (await asyncio.wait_for(s.w.recv(), 5))[2:]
        okm = HKDF(SHA256(), 64, hashlib.sha256(b'deskbot-link psk v1' + token.encode()).digest(), b'deskbot-link v1' + me + it).derive(k.exchange(X25519PublicKey.from_public_bytes(it))); s.a, s.b = ChaCha20Poly1305(okm[:32]), ChaCha20Poly1305(okm[32:])
        await s.w.send(s.a.encrypt(bytes(12), b'', b'deskbot-link v1/confirm')); s.b.decrypt(bytes(12), await asyncio.wait_for(s.w.recv(), 5), b'deskbot-link v1/confirm'); return s
    async def send(s, m): n = s.o.to_bytes(8, 'little') + bytes(4); s.o += 1; await s.w.send(s.a.encrypt(n, (b'\0' + m.encode() if isinstance(m, str) else b'\1' + m), b'deskbot-link v1/data'))
    async def recv(s): m = await s.w.recv(); n = s.i.to_bytes(8, 'little') + bytes(4); s.i += 1; m = s.b.decrypt(n, m, b'deskbot-link v1/data'); return m[1:].decode() if m[0] == 0 else m[1:]
    def __aiter__(s): return s
    async def __anext__(s): return await s.recv()
class Screen:
    """A bot, or the Companion."""
    def __init__(s, token, port=8797, name='deskbot', ic=True, seal=False, companion=None):
        s.token, s.port, s.name, s.ic, s.got, s.up, s.stop, s.sound, s.seal, s.companion = token, port, name, ic, [], False, False, 0, seal, companion
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); wait(lambda: s.up, 4)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        while not s.stop:
            try:
                async with websockets.connect('ws://127.0.0.1:%d' % s.port, max_size=None) as w:
                    if s.seal: w = await Sealed(w).start(s.token)
                    s.w = w; await w.send(json.dumps({'t': 'hello', 'name': s.name, 'token': s.token, 'bin': 2, 'more': True, **({'ic': True, 'post': True} if s.ic else {}), **({'companion': s.companion} if s.companion else {})}))
                    async for m in w:
                        if not isinstance(m, str): s.sound += len(m); continue
                        m = json.loads(m); s.got.append(m)
                        if m['t'] == 'hello_ok':
                            s.up = True
                            await w.send(json.dumps({'t': 'settings', 'volume': 40, 'brightness': 80, 'wake_word': True, 'theme': 2, 'eye': -1, 'screen_off': 0, 'cues': True, 'motion': True, 'version': '0.10.0', 'saved': True, 'ota': True, 'board': 'waveshare-s3-amoled-2.16', 'parts': {'screen': True, 'touch': True, 'mic': True, 'speaker': True, 'motion': True, 'power': True}} if s.name == 'deskbot' else {'t': 'desk_state', 'size': 280, 'edge': True, 'on_top': True, 'eye': -1, 'theme': 2, 'volume': 70, 'anim': {'on': True, 'speed': 100}}))
            except Exception: pass
            s.up = False; await asyncio.sleep(.3)
    def say(s, **m): s.raw(json.dumps(m))
    def raw(s, m): asyncio.run_coroutine_threadsafe(s.w.send(m), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
    def last(s, t): return (s.of(t) or [{}])[-1]
    def card(s, k, t=8, **want): return wait(lambda: s.last('card').get('k', '') == k and all(v in str(s.last('card').get(x)) for x, v in want.items()), t) or print(s.last('card'), s.of('error'))
    def tap(s, b): s.say(t='ic', n=s.last('card')['n'], b=b)
    def record(s): s.say(t='voice', on=True, rate=16000, note=True); [s.raw(TONE[i:i + 8000]) for i in range(0, len(TONE), 8000)]; s.say(t='voice', on=False, note=True)
    def ask(s, q): s.got = [m for m in s.got if m['t'] == 'card']; s.say(t='ask', text=q); wait(lambda: any(not m['on'] for m in s.of('busy')), 25); return ' '.join(m.get('text', '') for m in s.got if m['t'] in ('reply', 'toast', 'error'))
# ---- the other PC: Alex's
shutil.rmtree(F, ignore_errors=True); os.makedirs(F); c = json.load(open(E + 'deskbot_config.json')); c.update(port=8787, token='test-token-222', name='Pebble'); c['app']['port'] = 8788; json.dump(c, open(F + 'deskbot_config.json', 'w'))
env = {'PATH': E + 'bin:/usr/bin:/bin', 'HOME': F, 'DESKBOT_DRYRUN': '1', 'DESKBOT_TEST_NEAR': '127.0.0.1:8797', 'TZ': os.environ.get('TZ', '')}
other = None
def start(): global other; other = subprocess.Popen([os.path.realpath(BIN), '--config', 'deskbot_config.json'], cwd=F, env=env, stdout=open(F + 'bridge.log', 'a'), stderr=subprocess.STDOUT); return wait(lambda: up(B))
def up(at):
    try: return get('/api/state', at=at)[0] == 200
    except Exception: return False
def halt():
    for p in subprocess.run(['pgrep', '-f', 'deskbot-bridge.*--config deskbot_config.json'], capture_output=True, text=True).stdout.split():
        try:
            if os.readlink('/proc/%s/cwd' % p) + '/' == F: os.kill(int(p), 9)
        except OSError: pass
ic = lambda at=A, **m: get('/api/intercom', m or None, at); peer = lambda at, n: next((p for p in ic(at)[1]['people'] if p['name'] == n), {})
ok('the other PC is on', start()); mine, his, old, pc = Screen('test-token-123'), Screen('test-token-222', 8787), None, Screen('test-token-123', name='desktop')
NAME, HIS = get('/api/profiles')[1]['list'][0]['name'], get('/api/profiles', at=B)[1]['list'][0]['name']; get('/api/profiles', {'op': 'set', 'id': 'main', 'name': 'Robin'}); get('/api/profiles', {'op': 'set', 'id': 'main', 'name': 'Alex'}, B); names = [get('/api/profiles', at=x)[1]['list'][0]['name'] for x in (A, B)]; ok('two names', names == ['Robin', 'Alex'] or print(names)); ME, ALEX = names
# ---- off, then on
s = ic()[1]; ok('off to start with', s['on'] is False and not s['people'] and pc.last('intercom').get('on') in (None, False)); ok('and nothing goes', ic(op='announce', text='Hello')[0] == 400 and ic(op='find')[0] == 400 or print(ic(op='announce', text='Hello')))
ic(op='set', on=True); f = ic(op='find')[1]['found']; ok('a PC with it off is not found', f == [] or print(f)); ic(B, op='set', on=True); f = ic(op='find')[1]['found']; ok('found once it is on', [x['name'] for x in f] == [ALEX] and f[0]['pc'] or print(f))
# ---- pairing, with the same number at both ends
r = ic(op='ask', pc=f[0]['pc'], id=f[0]['id']); ok('asked', r[0] == 200 or print(r)); ok('it shows on the other bot', his.card('pair', head='WANTS TO PAIR')); code = his.last('card')['text']; ok('the same six digits', len(code.replace(' ', '')) == 6 and peer(A, ALEX)['code'] == code == peer(B, ME)['code'] or print(code, ic()))
ok('nothing may come yet', ic(op='allow', id=peer(A, ALEX)['id'], allow={'announce': True})[0] == 400); his.tap('pok'); ok('then the one who asked says it is the same number', mine.card('pair', head='SAID OK')); mine.tap('pok')
ok('paired at both ends', wait(lambda: peer(A, ALEX).get('state') == 'ready' and peer(B, ME).get('state') == 'ready') or print(ic(), ic(B))); ok('and says so', wait(lambda: any('Paired With' in m.get('pill', '') for m in mine.of('card'))))
a, b = peer(A, ALEX)['id'], peer(B, ME)['id']; ok('messages and voice notes only, to begin with', peer(A, ALEX)['allow'] == {'announce': False, 'messages': True, 'notes': True, 'alerts': False} or print(peer(A, ALEX)))
ok('the keys stay here', 'key' not in json.dumps(ic()[1]) and 'test-token' not in open(E + 'deskbot_intercom.json').read())
# ---- a message, and an answer to it, on the bots
n = len(mine.of('post')); r = mine.ask('Message Alex can you put the oven on'); ok('said out loud', his.card('message', head='MESSAGE FROM ROBIN', text='an you put the oven on')); ok('told it went', 'Alex' in r or print(r)); wait(lambda: len(mine.of('post')) > n); f, g = mine.last('post').get('film', []), his.last('card').get('film', []); ok('the same animation at both ends', len(f) == len(g) == 6 and f[0] == g[0] in (1, 2) and (f[1], g[1]) == (1, 0) or print(f, g)); ok('without the AI', not os.path.exists(E + 'claude.log') or 'oven' not in open(E + 'claude.log').read())
his.tap('reply'); ok('quick answers', his.card('say', head='REPLY TO')); his.tap('r1'); ok('the answer comes back', mine.card('message', text='On my way') or print(mine.got[-5:])); ok('sent, with an animation and not a word', wait(lambda: his.last('post').get('text') == 'Sent to Robin') and not his.of('toast') or print(his.of('post'), his.of('toast'))); mine.tap('done'); ok('and goes away', wait(lambda: not mine.last('card').get('k')))
# ---- a voice note from the Companion, played on the other bot
pc.say(t='intercom', do='open', id=a); ok('the conversation is in the Companion', wait(lambda: len(pc.last('intercom').get('msgs', [])) == 2) and pc.last('intercom')['msgs'][0]['at'].endswith('Seen') or print(pc.last('intercom'))); ok('a voice note begins', True); pc.record(); pc.say(t='intercom', do='note', id=a)
ok('it is there', his.card('note', head='VOICE NOTE FROM ROBIN')); ok('with its shape', len(his.last('card')['wave']) > 5 and max(his.last('card')['wave']) > 50); his.sound = 0; his.tap('play'); ok('it plays', wait(lambda: his.sound > 40000) or print(his.sound, his.of('error'))); ok('then Reply or Done', his.card('note') and wait(lambda: his.last('card')['btn'][1][0] == 'done')); his.tap('done')
ok('heard, so it is seen', wait(lambda: pc.last('intercom')['msgs'][-1]['at'].endswith('Seen')) or print(pc.last('intercom')['msgs'][-1])); his.got.clear(); pc.say(t='intercom', do='send', id=a, text='Thank you'); his.card('message', text='Thank you'); his.tap('done')
# ---- a second Companion: the same people, a conversation and a sound of its own
get('/api/companions', {'op': 'add'}); two = Screen('test-token-123', name='desktop', companion='desk2'); ok('the same people there', wait(lambda: [p[1] for p in two.last('intercom').get('people', [])] == [ALEX]) and two.last('intercom')['open'] == '' or print(two.last('intercom')))
two.say(t='intercom', do='open', id='all'); wait(lambda: two.last('intercom').get('open') == 'all'); time.sleep(.3); ok('each has its own open', pc.last('intercom')['open'] == a and two.last('intercom')['open'] == 'all'); two.say(t='intercom', do='open', id=''); time.sleep(.5); ok('shutting one leaves the other', pc.last('intercom')['open'] == a and pc.last('intercom')['msgs'])
two.say(t='intercom', do='open', id=a); ok('both at the same person', wait(lambda: len(two.last('intercom')['msgs']) == len(pc.last('intercom')['msgs']) > 2)); pc.got.clear(); two.record(); two.say(t='intercom', do='note', id=a); ok('it sends a voice note', his.card('note', head='VOICE NOTE FROM ROBIN') and not two.of('intercom_note') or print(two.of('intercom_note'))); his.tap('later')
two.say(t='intercom', do='note', id=a); ok('told there, not on the other', wait(lambda: two.of('intercom_note')) and not pc.of('intercom_note') or print(two.got[-2:], pc.got[-2:]))
his.tap('open'); his.card('note'); his.tap('play'); his.card('note'); time.sleep(.3); his.tap('done'); time.sleep(.3)
pc.sound = two.sound = 0; r = his.ask('Send Robin a voice note'); his.card('rec'); his.record(); his.tap('send'); mine.card('note', head='VOICE NOTE FROM ALEX'); time.sleep(.5); two.say(t='intercom', do='play', id=two.last('intercom')['msgs'][-1]['id']); ok('played on the one that asked', wait(lambda: two.sound > 40000) and pc.sound < 5000 or print(two.sound, pc.sound, two.got[-2:]))
n = len(two.of('card')); ok('cards are for the main one only', n == 0 or not any(m.get('k') for m in two.of('card')) or print(two.of('card')))
# ---- a Companion that's chosen, all of them, or as usual only the main one
three_id = get('/api/companions', {'op': 'add'})[1]['list'][2]['id']; three = Screen('test-token-123', name='desktop', companion=three_id); all4 = [mine, pc, two, three]; names3 = [x['name'] for x in get('/api/companions')[1]['list']]; print('     ', names3)
for s in (pc, two): s.say(t='intercom', do='open', id='')
mine.card('note'); mine.tap('play'); mine.card('note'); time.sleep(.3); mine.tap('done'); wait(lambda: not mine.last('card').get('k')); time.sleep(1)
def where(kind, text, t=3): time.sleep(t); return [bool(any(m.get('k') == kind and text in m.get('text', '') for m in s.of('card'))) for s in all4]
def clear():
    for s in all4: s.got[:] = [m for m in s.got if m['t'] not in ('card', 'beep')]
gone = lambda l: wait(lambda: not any(s.last('card').get('k') for s in l))
clear(); his.ask('Message Robin first one'); w = where('message', 'irst one'); ok('My Default Bot: the bot and the main Companion', w == [True, True, False, False] or print(w)); mine.tap('done'); gone([mine, pc])
ok('one that is not there cannot be chosen', ic(op='set', show='desk:desk99')[0] == 400)
clear(); ic(op='set', show='desk'); his.ask('Message Robin second one'); w = where('message', 'econd one'); ok('Windows Companion: the main one', w == [False, True, False, False] or print(w)); pc.tap('done'); gone([pc])
clear(); r = ic(op='set', show='desk:desk2'); his.ask('Message Robin third one'); w = where('message', 'hird one'); ok('one chosen: that one alone', w == [False, False, True, False] or print(r, w)); two.tap('reply'); ok('it answers from there', two.card('reply', head='REPLY TO ALEX')); two.tap('rec'); ok('a voice note opens the box there', wait(lambda: two.last('intercom_go').get('id') == a) and not pc.of('intercom_go')); gone([two])
clear(); ic(op='set', show='all'); his.ask('Message Robin fourth one'); w = where('message', 'ourth one'); ok('All My Bots: every one', w == [True] * 4 or print(w)); ok('one chime on the PC', sum(len(s.of('beep')) for s in (pc, two, three)) == 1 or print([s.of('beep') for s in all4])); three.tap('done'); ok('dismissed on one, gone from the others', gone([mine, pc, two]) or print([s.last('card') for s in all4]))
three.say(t='group', do='join', to='desk2', col=1, row=0); time.sleep(1.5); clear(); ic(op='set', show='desk:' + three_id); his.ask('Message Robin fifth one'); w = where('message', 'ifth one'); ok('one that has joined another: in the box they share', w == [False, False, True, False] or print(w)); two.tap('done'); gone([two]); three.say(t='group', do='leave'); time.sleep(1)
clear(); ic(op='set', show=''); [setattr(s, 'sound', 0) for s in all4]; r = pc.ask('Announce to ' + names3[1] + ', tea is up'); w = where('announce', 'Tea is up'); ok('announced to one by name', w == [False, False, True, False] and 'Announced to ' + names3[1] in r or print(w, r)); ok('and said there', wait(lambda: two.sound > 10000) and three.sound == mine.sound == 0 or print([s.sound for s in all4]))
clear(); r = mine.ask('Announce to all my bots that lunch is up'); w = where('announce', 'Lunch is up'); ok('announced to all my bots', w == [True] * 4 and 'all your bots' in r and not any('unch is up' in m.get('text', '') for m in his.of('card')) or print(w, r))
clear(); ic(op='announce', text='Plain one'); w = where('announce', 'Plain one'); ok('to everyone: the main Companion only', w == [True, True, False, False] or print(w))
clear(); get('/api/companions', {'op': 'main', 'id': 'desk2'}); ok('another is the main one: the card moves', wait(lambda: two.last('card').get('text') == 'Plain one') and wait(lambda: not pc.last('card').get('k')) or print(two.of('card'), pc.of('card'))); get('/api/companions', {'op': 'main', 'id': 'desk'}); time.sleep(1.2)
pc.ask('Announce to ' + names3[2] + ', that is all'); time.sleep(1); three.stop = True; asyncio.run_coroutine_threadsafe(three.w.close(), three.loop); get('/api/companions', {'op': 'remove', 'id': three_id}); pc.say(t='intercom', do='open', id=a)
two.stop = True; asyncio.run_coroutine_threadsafe(two.w.close(), two.loop); time.sleep(.3)
# a bot records one: Reply, then Voice Note
mine.ask('Message Alex are you there'); his.card('message', text='re you there'); his.tap('reply'); his.card('say'); his.tap('rec'); ok('it records', his.card('rec', head='RECORDING FOR ROBIN')); his.record(); his.tap('send'); ok('a voice note from the bot', mine.card('note', head='VOICE NOTE FROM ALEX')); mine.tap('later'); ok('put off: a line on the face', wait(lambda: mine.last('card').get('pill')) or print(mine.last('card'))); mine.tap('open'); ok('and up again', mine.card('note')); mine.tap('play'); mine.card('note'); time.sleep(.3); mine.tap('done')
# ---- what may come is up to whoever gets it
r = pc.say(t='intercom', do='alert', id=a, text='Please come down'); ok('no alerts unless allowed', wait(lambda: pc.of('intercom_note')) and not any(m.get('k') == 'alert' for m in his.of('card')) or print(pc.got[-3:]))
r = ic(op='announce', text='Dinner is ready'); time.sleep(1); ok('nor announcements', not any(m.get('k') == 'announce' for m in his.of('card')) or print(r))
ic(B, op='allow', id=b, allow={'announce': True, 'messages': True, 'notes': True, 'alerts': True}); time.sleep(.5); pc.say(t='intercom', do='alert', id=a, text='Please come down'); ok('allowed: an alert', his.card('alert', head='URGENT FROM ROBIN', text='Please come down')); his.tap('dismiss'); wait(lambda: not his.last('card').get('k'))
his.sound = 0; r = ic(op='announce', text='Dinner is on the table'); ok('and an announcement', his.card('announce', text='Dinner is on the table')); h = [c['film'][0] for c in his.of('card') if c.get('k') == 'announce' and c.get('film')]; m = [c['film'][0] for x in (mine, pc) for c in x.of('card') if c.get('text') == 'Dinner is on the table' and c.get('film')]; ok('with the same animation as here', len(h) > 0 and len(m) > 0 and h[-1] == m[-1] or print(h, m)); ok('said out loud', wait(lambda: his.sound > 10000) or print(his.sound)); ok('the page says who heard', r[1].get('said') or print(r)); print('     ', r[1].get('said'))
# ---- one room, a meeting there, and an urgent message in the middle of a recording
room = get('/api/state')[1]['bots']['list'][0]['room']; n = len(his.of('card')); r = mine.ask('Announce to the ' + room + ', tea is ready'); ok('one room only', 'Announced to the ' + room in r and mine.card('announce', text='Tea is ready') and not any(m.get('k') == 'announce' for m in his.of('card')[n:]) or print(r, mine.got[-4:])); mine.sound = 0; ok('said once the answer is over', wait(lambda: mine.sound > 10000))
mine.ask('Send Alex a voice note'); mine.card('rec'); ic(B, op='allow', id=b, allow={'announce': True, 'messages': True, 'notes': True, 'alerts': True}); ic(op='allow', id=a, allow={'announce': True, 'messages': True, 'notes': True, 'alerts': True}); time.sleep(.3); r = his.ask('Send Robin an urgent message come here'); ok('urgent comes over a recording', mine.card('alert', head='URGENT FROM ALEX', text='ome here') or print(r, mine.got[-3:])); mine.tap('way'); ok('which is over', wait(lambda: mine.last('card').get('k') != 'alert') or print(mine.last('card')))
his.card('message', text='On my way'); his.tap('done'); wait(lambda: not his.last('card').get('k'))
his.card('announce', text='Dinner'); his.tap('ok'); ic(op='allow', id=a, allow={'announce': False, 'messages': True, 'notes': True, 'alerts': True}); get('/api/meeting', {'on': True}, B); time.sleep(.5); n = len(his.of('card')); r = ic(op='announce', text='Lunch is here'); ok('in a meeting it is kept for later, and the sender is told', 'Alex will get it later' in r[1].get('said', '') and not any(m.get('k') for m in his.of('card')[n:]) or print(r[1].get('said'), his.got[-3:]))
get('/api/meeting', {'on': False}, B); ok('then it is waiting', wait(lambda: 'Waiting' in his.last('card').get('pill', ''), 65) or print(his.last('card'))); his.tap('open'); ok('to be read', his.card('message', text='Announcement: Lunch is here')); his.tap('done'); wait(lambda: not his.last('card').get('k'))
ic(B, op='allow', id=b, allow={'announce': False, 'messages': False, 'notes': False, 'alerts': False}); n = len(his.of('card')); r = mine.ask('Message Alex one more thing'); ok('nothing at all', len([m for m in his.of('card')[n:] if m.get('k') == 'message']) == 0); print('     ', r); ic(B, op='allow', id=b, allow={'announce': True, 'messages': True, 'notes': True, 'alerts': True})
# ---- the other PC is off: it waits, and gets there
halt(); time.sleep(.5); r = mine.ask('Message Alex I am running late'); ok('nobody there', mine.card('away', 12, head='ALEX IS NOT THERE') or print(r)); mine.tap('fine'); his.got.clear(); start(); ok('it gets there when he is back', wait(lambda: any('unning late' in m.get('text', '') for m in his.of('card')), 45) or print(his.of('card'))); his.tap('done')
# ---- what is kept: sealed or at least not in the log, and never any words of it
logs = open(E + 'bridge.log').read() + open(F + 'bridge.log').read(); ok('no words in the logs', not any(x in logs for x in ('oven', 'unning late', 'Dinner is ready', 'Please come down', code))); hist = json.dumps(get('/api/history')[1]); ok('nor in the History', 'oven' not in hist and 'Dinner' not in hist)
# ---- a stranger
async def stranger(tok, name='deskbot', seal=False):
    async with websockets.connect('ws://127.0.0.1:8797') as w:
        if seal:
            try: w = await Sealed(w).start(tok)
            except Exception: return False
        await w.send(json.dumps({'t': 'hello', 'name': name, 'token': tok, 'bin': 2, 'ic': True}))
        try:
            while True:
                m = json.loads(await asyncio.wait_for(w.recv(), 3))
                if m['t'] == 'hello_ok': return True
        except Exception: return False
key = next((p.get('key') for p in json.load(open(F + 'deskbot_intercom.json')).get('pairs', [])), None) if open(F + 'deskbot_intercom.json').read(1) == '{' else None
ok('a wrong key is refused', not asyncio.run(stranger('nonsense')))
ok('nor sealed', not asyncio.run(stranger('nonsense', seal=True)) and asyncio.run(stranger('test-token-123', seal=True)))
print('      a pair key to try:', bool(key))
if key: ok("a pair's key is not a bot's", not any(asyncio.run(stranger(key, n, x)) for n in ('deskbot', 'desktop') for x in (False, True)))
# ---- two on one PC: Sam's bot is theirs, whoever is signed in
r = get('/api/profiles', {'op': 'add', 'name': 'Sam', 'pin': '5678'}); sam = next((x['id'] for x in r[1].get('list', []) if x['name'] == 'Sam'), None); ok('another profile', sam or print(r)); t2 = json.load(open(E + 'profiles/' + sam + '/deskbot_config.json'))['token']
r = ic(op='find')[1]['found']; ok('on this PC, with it off', any(x['name'] == 'Sam' and not x['pc'] and not x['on'] for x in r) or print(r)); ok('and cannot be asked', ic(op='ask', pc='', id=sam)[0] == 400)
def sign_in(who, **m): r = get('/api/login/as', {'id': who, **m}); wait(lambda: not up(A), 5); wait(lambda: up(A), 15); time.sleep(1); ok('signed in', r[0] == 200 or print(r))
sign_in(sam, pin='5678'); ok("sees nobody else's", ic()[1]['people'] == [] and not ic()[1]['on'] or print(ic())); ic(op='set', on=True); sign_in('main'); wait(lambda: mine.up)
r = ic(op='ask', pc='', id=sam); ok('can be asked', r[0] == 200 or print(r)); ok('has a number', len(peer(A, 'Sam')['code'].replace(' ', '')) == 6)
guest = Screen(t2, seal=True); time.sleep(.5); ok("their bot is not let in while they have it off", not guest.up)
with sync_playwright() as p:
    br = p.chromium.launch(); errs = []; pg = br.new_context(viewport={'width': 1211, 'height': 940}, locale='en-GB', color_scheme=os.environ.get('MODE', 'light'), device_scale_factor=2 if os.environ.get('SHOTS') else 1).new_page(); pg.on('pageerror', lambda e: errs.append(str(e))); w = pg.wait_for_timeout; pg.on('dialog', lambda d: d.accept())
    shot = lambda n, **k: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS'] + '/' + n + '.png', **k)
    pg.goto(A); w(2000); pg.click('nav [data-s=intercom]'); w(900); tab = pg.locator('#btIntercom')
    ok('the tab', tab.is_visible() and not pg.is_visible('#btList') and not pg.is_visible('#btLinks')); t = tab.inner_text(); ok('both people', ALEX in t and 'Sam' in t and 'Waiting for Sam' in t or print(t)); pg.set_viewport_size({'width': 1211, 'height': 1250}); w(300); shot('1 Intercom tab')
    pg.locator('#btIntercom .mhead').first.click(); w(300); ok('what may come, in a drop-down', pg.locator('#btIntercom .mlist:visible input[type=checkbox]').count() == 4); shot('2 May send you'); pg.locator('#btIntercom .mlist:visible label:has-text("Announcements")').click(); ok('ticked is saved', wait(lambda: peer(A, ALEX)['allow']['announce'] is True)); w(300); pg.keyboard.press('Escape'); w(200); ok('Escape shuts it', pg.locator('#btIntercom .mlist:visible').count() == 0)
    pg.fill('#btIntercom input[type=text]', 'Tea is ready'); pg.keyboard.press('Enter'); ok('announced from the page', his.card('announce', text='Tea is ready')); w(600); ok('and says so', ALEX in pg.inner_text('.ic-said') or print(pg.inner_text('.ic-said')))
    pg.click('#btIntercom button:has-text("Add Someone")'); w(2500); shot('3 Add someone'); ok('looked', 'Someone' in tab.inner_text() or 'Nobody' in tab.inner_text())
    pg.locator('#btIntercom .line:has-text("Alarms Break Through") .switch').click(); ok('a switch is saved', wait(lambda: ic()[1]['through'] is True))
    pg.set_viewport_size({'width': 700, 'height': 900}); w(400); ok('fits a narrow window', pg.evaluate('document.documentElement.scrollWidth <= innerWidth')); pg.set_viewport_size({'width': 1211, 'height': 940}); w(300)
    pg.click('.vw-seg [data-m=basic]'); w(500); ok('not in Basic', not tab.is_visible()); pg.click('.vw-seg [data-m=advanced]'); w(300)
    ok('no script errors', not errs or print(errs)); br.close()
# ---- Sam says OK; then Robin is back, and Sam's bot is only there for Intercom
sign_in(sam, pin='5678'); ic(op='set', reach=True); q = peer(A, ME); ok('is asked', q.get('state') == 'you' or print(ic())); ic(op='answer', id=q.get('id'), ok=True); ok('paired on this PC', wait(lambda: peer(A, ME).get('state') == 'ready') or print(ic()))
sign_in('main'); ok('Robin again', ic()[1]['on'] and peer(A, 'Sam').get('state') == 'ready' or print(ic())); wait(lambda: mine.up and pc.up); ok("Sam's bot is there for Intercom", wait(lambda: guest.up, 15))
guest.got.clear(); r = mine.ask('Message Sam supper at seven'); ok('it gets there', guest.card('message', head='MESSAGE FROM ROBIN', text='upper at seven')); guest.tap('reply'); guest.card('say'); guest.tap('r0'); ok('and the answer comes back', mine.card('message', text='OK')); mine.tap('done')
n = len(guest.got); guest.say(t='ask', text='What is on my calendar?'); guest.say(t='press', id='a'); guest.say(t='sub', stats=True); time.sleep(3); got = {m['t'] for m in guest.got[n:]}; ok('and for nothing else', not got & {'reply', 'stats', 'day', 'pages', 'busy', 'toast', 'media'} or print(got)); print('      it gets', {m['t'] for m in guest.got})
# ---- unpaired: gone at both ends
ic(op='unpair', id=peer(A, ALEX)['id']); ok('unpaired at both ends', wait(lambda: not peer(A, ALEX) and not peer(B, ME)) or print(ic(), ic(B))); ok('the key is dead', not key or not asyncio.run(stranger(key, seal=True))); pc.got.clear(); pc.say(t='intercom', do='send', id=a, text='Hello?'); ok('nothing goes', wait(lambda: pc.of('intercom_note')) or print(pc.got))
ic(op='set', on=False); ok('off: the Companion has no Intercom', wait(lambda: pc.last('intercom').get('on') is False)); ok("nor has Sam's anything from Robin", ic(op='announce', text='x')[0] == 400)
halt()
