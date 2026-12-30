# Which of several Windows Companions is asked, by voice: the "!" and "?" follow what the group says is picked.
# With stand-in Companions that all hear the same words: tools/app-test/run.sh who_is_asked.py
import asyncio, json, threading, time, urllib.request
import websockets
A = 'http://127.0.0.1:8798'; E = '/tmp/e2e/'
def ok(what, x, more=''): print('ok  ' if x else 'FAIL', what, '' if x else more, flush=True)
def co(**m): return json.loads(urllib.request.urlopen(urllib.request.Request(A + '/api/companions', data=json.dumps(m).encode(), headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=15).read())
def wait(f, t=8):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.03)
    return False
class Desk:
    def __init__(s, id):
        s.id, s.got, s.know, s.up = id, [], {}, threading.Event()
        threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); s.up.wait(4); time.sleep(.4)
    async def run(s):
        s.loop = asyncio.get_running_loop()
        async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as s.w:
            await s.w.send(json.dumps({'t': 'hello', 'name': 'desktop', 'token': 'test-token-123', 'bin': 2, 'more': True, 'all': True, 'companion': s.id}))
            async for m in s.w:
                if not isinstance(m, str): continue
                m = json.loads(m); s.got.append(m); s.know[m['t']] = m
                if m['t'] == 'hello_ok': await s.w.send(json.dumps({'t': 'desk_state', 'size': 280, 'wake': True})); s.up.set()
    def say(s, **m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)), s.loop).result(5)
    def sound(s): asyncio.run_coroutine_threadsafe(s.w.send(b'\x10\x20' * 16000), s.loop).result(5)
    def of(s, t): return [m for m in s.got if m['t'] == t]
def picked(): return one.know['companions']['groups'][0]['to']
def pick(id): one.say(t='group', do='pick', id=id); wait(lambda: picked() == id)
def heard(words, first):
    """Every one hears these words; `first` is checked first."""
    time.sleep(4.1); open(E + 'woke', 'w').write(words); open(E + 'said', 'w').write(words)
    for d in all_: d.got.clear()
    for d in [first] + [d for d in all_ if d is not first]:
        d.say(t='hear', on=True, rate=16000); d.sound(); d.say(t='hear', on=False); time.sleep(.12)
    time.sleep(.8)
listens = lambda: [d.id for d in all_ for m in d.of('wake') if m['listen']]
answers = lambda: [m['id'] for d in all_ for m in d.of('answering')]
def answered(): return wait(lambda: any(d.of('reply') for d in all_))
one = Desk('desk'); co(op='add'); two = Desk('desk2'); co(op='add'); three = Desk('desk3'); all_ = [one, two, three]
co(op='set', id='desk', name='Buddy'); co(op='set', id='desk2', name='Sprout'); co(op='set', id='desk3', name='Sprouts')
two.say(t='group', do='join', to='desk', col=1, row=0); wait(lambda: one.know['companions'].get('groups')); three.say(t='group', do='join', to='desk2', col=2, row=0)
ok('three, joined', wait(lambda: one.know['companions']['groups'] and len(one.know['companions']['groups'][0]['cells']) == 3), one.know['companions'])
pick('desk3'); heard('Hey Buddy.', one); ok('the one with the box, called by its name: it is the one that listens', listens() == ['desk'] and picked() == 'desk', (listens(), picked()))
pick('desk3'); heard('Hey Buddy.', two); ok('the same, first heard by another (its name is the wake word they share)', listens() == ['desk'] and picked() == 'desk', (listens(), picked()))
heard('Hey Sprout.', three); ok('one with nearly the same name does not take it', listens() == ['desk'] and picked() == 'desk2', (listens(), picked()))
pick('desk3'); heard('Hey Buddy, how tall is an oak?', two); ok('the question in the same breath goes to it too', answered() and answers() == ['desk'] and picked() == 'desk', (answers(), picked()))
pick('desk3'); heard('Hey Buddy, how tall is an oak?', one); ok('and heard by itself', answered() and answers() == ['desk'] and picked() == 'desk', (answers(), picked()))
heard('Hey Sprout, how tall is an oak?', one); ok('and another', answered() and answers() == ['desk2'] and picked() == 'desk2' and all(m['text'] == 'How tall is an oak?' for m in one.of('heard')), (answers(), picked(), one.of('heard')))
pick('desk'); [d.got.clear() for d in all_]; one.say(t='ask', text='Sprouts, how old is an oak?'); ok('named in a typed question: what is said next is for that one', answered() and answers() == ['desk3'] and wait(lambda: picked() == 'desk3', 2), (answers(), picked()))
# held to talk, on one that isn't the one with the box
pick('desk'); [d.got.clear() for d in all_]; open(E + 'said', 'w').write('How wide is an oak?')
two.say(t='voice', on=True, rate=16000, followup=False); two.sound(); two.say(t='voice', on=False)
ok('held to talk: that one is asked', answered() and answers() == ['desk2'] and picked() == 'desk2', (answers(), picked())); ok('and it does not say that another is', not two.of('toast') and wait(lambda: two.of('nothing')), two.of('toast'))
# one is only waiting for a follow-up when another is spoken to
wait(lambda: one.of('busy') and not one.of('busy')[-1]['on'], 12)
[d.got.clear() for d in all_]; one.say(t='voice', on=True, rate=16000, followup=True); time.sleep(.2); two.say(t='voice', on=True, rate=16000, followup=False)
ok('a follow-up gives way to the one that is spoken to', wait(lambda: one.of('stop_listening'), 2) and not two.of('stop_listening')); one.say(t='voice', on=False, cancel=True)
three.say(t='voice', on=True, rate=16000, followup=True); ok('and none starts meanwhile', wait(lambda: three.of('stop_listening'), 2) and not two.of('stop_listening')); three.say(t='voice', on=False, cancel=True); two.say(t='voice', on=False, cancel=True)
co(op='set', id='desk', name='Moss'); pick('desk3'); heard('Hey Buddy.', two); ok('the wake word they share, first heard by any: the one that is picked', listens() == ['desk'] and picked() == 'desk3', (listens(), picked()))
