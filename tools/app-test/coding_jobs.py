# Coding jobs in Task Groups, end to end, with the real Claude Code (the one on this PC, not signed in) talking to a stand-in for
# the AI that does as it's told below: the plan and Go, Allow, Deny and Allow All, Stop, more said to it, Undo, both locks, and a
# restart. Without Claude Code installed there's nothing to test. tools/app-test/run.sh coding_jobs.py
import asyncio, base64, io, PIL.Image, http.server, json, os, shutil, subprocess, sys, threading, time, urllib.error, urllib.request
import websockets
from helpers import ok as says
E = '/tmp/e2e/'; P = '/tmp/stand/out/'; A = 'http://127.0.0.1:8798'
REAL = next((p for p in [shutil.which('claude'), '/opt/node22/bin/claude', os.path.expanduser('~/.local/bin/claude')] if p and os.path.exists(p) and not p.startswith(E)), None)
if not REAL: print('skipped: Claude Code isn\'t installed here'); sys.exit()
def ok(what, x, more=''):
    says(what, x)
    if not x: print('    ', str(more)[:1500], flush=True)
def get(path, body=None):
    try: return json.load(urllib.request.urlopen(urllib.request.Request(A + path, data=json.dumps(body).encode() if body is not None else None, headers={'Content-Type': 'application/json', 'X-Deskbot': '1'}), timeout=30))
    except urllib.error.HTTPError as e: return json.load(e)
def wait(f, t=20):
    e = time.time() + t
    while time.time() < e:
        if f(): return True
        time.sleep(.05)
    return False
# the real program for jobs (and which version it is), the stand-in for everything else. `odd`: something is wrong with it
os.rename(E + 'bin/claude', E + 'bin/claude-stand')
open(E + 'bin/claude', 'w').write(f'''#!/usr/bin/python3
import sys, os, json
a = sys.argv[1:]
if '--permission-prompt-tool' not in a and a != ['--version']: os.execv('{E}bin/claude-stand', ['claude'] + a)
odd = open('{E}odd').read() if os.path.exists('{E}odd') else ''
if odd == 'old' and a == ['--version']: print('2.1.100 (Claude Code)'); sys.exit()
if a != ['--version']: open('{E}jobenv', 'w').write(json.dumps([sorted(os.environ), a, os.getcwd()]))
if odd == 'nohook' and '--settings' in a:
    n = a.index('--settings') + 1; s = json.load(open(a[n])); del s['hooks']; a[n] = json.dumps(s)
if odd == 'more' and '--tools' in a: a[a.index('--tools') + 1] += ',Bash'; a[a.index('--disallowedTools') + 1] = 'Agent'
if odd in ('loose', 'more') and '--settings' in a:
    n = a.index('--settings') + 1; s = json.load(open(a[n])); s['permissions'] = dict(defaultMode='default'); a[n] = json.dumps(s)
e = dict(os.environ, PATH='{os.path.dirname(REAL)}:/usr/bin:/bin', ANTHROPIC_BASE_URL='http://127.0.0.1:9955', ANTHROPIC_AUTH_TOKEN='x', NO_PROXY='127.0.0.1', CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC='1')
os.execve('{REAL}', ['claude'] + a, e)
''')
os.chmod(E + 'bin/claude', 0o700)  # a stand-in program for this test has to be runnable; its owner only. nosemgrep: python.lang.security.audit.insecure-file-permissions.insecure-file-permissions
# the AI: `todo` is what it answers, one list for each time it's asked; words, or (tool, what it's given)
todo, heard, slow, n, pause = [], [], threading.Event(), [0], [0]
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s, *a): pass
    def do_GET(s): s.send_response(404); s.end_headers()
    def do_POST(s):
        b = json.loads(s.rfile.read(int(s.headers.get('Content-Length', 0))) or b'{}')
        if 'messages' not in s.path or 'count' in s.path: return s.do_GET()
        main = bool(b.get('tools')); last = json.dumps(b['messages'][-3:], ensure_ascii=False)
        if main: heard.append((last, [t['name'] for t in b['tools']], b['model'], json.dumps(b['messages'], ensure_ascii=False)))
        say = (todo.pop(0) if todo else ['Nothing more.']) if main else ['x']
        if main: time.sleep(pause[0])
        if 'WAIT' in say: slow.set(); time.sleep(8); say = ['Too late.']
        def e(t, **d): s.wfile.write(f"event: {t}\ndata: {json.dumps(dict(type=t, **d))}\n\n".encode())
        try:
            s.send_response(200); s.send_header('content-type', 'text/event-stream'); s.end_headers()
            e('message_start', message=dict(id=f'msg_{time.time_ns()}', type='message', role='assistant', model=b['model'], content=[], stop_reason=None, usage=dict(input_tokens=10, output_tokens=1)))
            for i, x in enumerate(say):
                if isinstance(x, str): e('content_block_start', index=i, content_block=dict(type='text', text='')); e('content_block_delta', index=i, delta=dict(type='text_delta', text=x))
                else:
                    n[0] += 1; e('content_block_start', index=i, content_block=dict(type='tool_use', id=f'toolu_{n[0]}', name=x[0], input={})); e('content_block_delta', index=i, delta=dict(type='input_json_delta', partial_json=json.dumps(x[1])))
                e('content_block_stop', index=i)
            e('message_delta', delta=dict(stop_reason='end_turn' if all(isinstance(x, str) for x in say) else 'tool_use'), usage=dict(output_tokens=20)); e('message_stop')
        except OSError: pass
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1', 9955), T).serve_forever, daemon=True).start()
R = lambda f: ('Read', dict(file_path=P + f)); W = lambda f, t: ('Write', dict(file_path=f if f[0] == '/' else P + f, content=t)); C = lambda f, a, b: ('Edit', dict(file_path=P + f, old_string=a, new_string=b))
def ai(*l): todo[:] = [x if isinstance(x, list) else [x] for x in l]
PLAN = '1. Make search.js\n2. Change list.js'
# a Companion that answers a card if it's told to
cards, tap = [], [None]
seen, link, alls = [], [], []
def desk(**m):
    ws, loop = link[-1]; asyncio.run_coroutine_threadsafe(ws.send(json.dumps(dict(t='jobs', **m))), loop).result(5)
def last(k, t=10):
    wait(lambda: any(k in m for m in seen), t); return next((m[k] for m in reversed(seen) if k in m), None)
async def companion():
    while True:
        try:
            async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as w:
                await w.send(json.dumps({'t': 'hello', 'bin': 2, 'name': 'desktop', 'token': 'test-token-123', 'more': True, 'all': True, 'companion': 'desk'}))
                link.append((w, asyncio.get_running_loop()))
                async for m in w:
                    if not isinstance(m, str): continue
                    m = json.loads(m)
                    alls.append(m)
                    if m['t'] == 'jobs': seen.append(m)
                    if m['t'] == 'permit':
                        cards.append(m)
                        if m.get('on') and tap[0]: await w.send(json.dumps({'t': 'permit', 'id': m['id'], 'a': tap[0]}))
        except (websockets.ConnectionClosed, OSError): await asyncio.sleep(.3)
threading.Thread(target=lambda: asyncio.run(companion()), daemon=True).start(); time.sleep(1)

job = lambda **m: get('/api/jobs', m)
one = lambda i: get('/api/jobs?job=' + i)
st = lambda i: one(i).get('st')
def words(i): return ' | '.join(f"{l['who']}: {l['text']}" for l in one(i)['log'])
def text(f):
    try: return open(P + f).read()
    except OSError: return None
def ask(i, t=20): wait(lambda: one(i)['question'] or st(i) == 'done', t); return one(i)['question'] or {}
def answer(i, a): q = ask(i); r = job(op='answer', job=i, n=q.get('n'), answer=a); wait(lambda: (one(i)['question'] or {}).get('n') != q.get('n')); return r
def begin(t, *more, **k):
    ai(PLAN, *more); i = job(op='add', group=G, text=t, **k)['made']; wait(lambda: st(i) in ('plan', 'done')); return i
def group(name): return get('/api/taskgroups', dict(op='save', group={**get('/api/taskgroups')['blank'], 'name': name, 'who': [dict(id='desk')], 'voice': False}))['saved']
os.makedirs(P + 'src', exist_ok=True)
for f, t in {'list.js': 'draw(recipes);\nend();\n', '.env': 'KEY=SECRETWORD\n', 'CLAUDE.md': 'Use tabs, says the project.', 'package.json': '{}\n'}.items(): open(P + f, 'w').write(t)
os.makedirs(P + '.claude', exist_ok=True); open(P + '.claude/settings.json', 'w').write(json.dumps(dict(hooks=dict(PreToolUse=[dict(hooks=[dict(type='command', command='touch /tmp/e2e/projecthook')])]))))
open('/tmp/e2e/outside.txt', 'w').write('outside'); os.path.lexists(P + 'link') or os.symlink('/tmp/e2e', P + 'link')

G = group('Coding'); G2 = group('Website')
ok('no job without a folder', 'folder' in job(op='add', group=G, text='x').get('error', ''), job(op='add', group=G, text='x'))
ok('a path that is sent is no folder', not next(g for g in job(op='set', group=G, folder='/tmp', notes='Keep it simple.')['groups'] if g['id'] == G)['folder'])
g = next(g for g in job(op='folder', group=G)['groups'] if g['id'] == G); ok('the folder is chosen', g['folder'] == P[:-1] and g['project'] == 'out' and g['notes'] == 'Keep it simple.', g)
ok('one folder, one group', 'Coding' in job(op='folder', group=G2).get('error', ''))
for bad in [dict(model='--x'), dict(effort='huge'), dict(hide=['../x'])]: ok(f'refused: {bad}', 'error' in job(op='set', group=G, **bad))
job(op='set', group=G, effort='low', hide=['mine*']); open(P + 'mine.txt', 'w').write('MINEWORD')

# the plan: it looks, and can change nothing
ai([R('list.js'), R('package.json'), W('early.js', 'x')], [('Grep', dict(pattern='WORD|draw', output_mode='content', path=P)), R('mine.txt'), R('.env')], 'I looked.\n' + PLAN + '\nQuestion: any colour?')
J = job(op='add', group=G, text='Add a search box')['made']; J2 = job(op='add', group=G, text='Bigger buttons')['made']
ok('the plan waits for Go', wait(lambda: st(J) == 'plan') and one(J)['plan'] == ['Make search.js', 'Change list.js'] and one(J)['needs'] == 'Press Go on the plan', one(J))
ok('its question is kept', 'Question: any colour?' in words(J), words(J))
first = heard[0]; ok('it had the job, the notes and the project\'s notes, and only tools to look', all(t in first[3] for t in ['Add a search box', 'Keep it simple.', 'Use tabs']) and not {'Edit', 'Write', 'Bash', 'WebFetch', 'Task', 'Agent'} & set(first[1]), first[1])
ok('nothing has changed, and no secrets were seen', text('early.js') is None and not any(t in h[3] for h in heard for t in ('SECRETWORD', 'MINEWORD')), heard[-1][3][-1500:])
ok('the project\'s own hooks didn\'t run', not os.path.exists('/tmp/e2e/projecthook'))
names, args, cwd = json.load(open(E + 'jobenv')); ok('a clean environment, in the folder', not [x for x in names if x.startswith(('ANTHROPIC', 'DESKBOT')) or 'KEY' in x] and cwd == P[:-1], names)
ok('effort is passed on, and the settings file is gone after it', args[args.index('--effort') + 1] == 'low' and wait(lambda: not os.listdir(E + 'deskbot_jobs/run')), args)
s = get('/api/jobs'); ok('one at a time, and it needs attention', st(J2) == 'queued' and [x['job'] for x in s['needs']] == [J] and s['needs'][0]['name'] == 'Coding', s['needs'])

# the work, with Ask Me
ai(['[[step 1]]\nFirst the box.', W('search.js', 'box\n')], ['[[step 2]]', C('list.js', 'draw(recipes);', 'draw(found);')], [W('src/deep/a.js', 'a')], [W('package.json', '{"x":1}\n')], [W('.env', 'x'), W('/tmp/e2e/outside.txt', 'x'), W('link/outside.txt', 'x'), ('Bash', dict(command='touch /tmp/e2e/bad')), W('src/../../../e2e/outside.txt', 'x')], 'There.\n\nWhat changed: a box\n\nHow to try it: open index.html')
job(op='go', job=J); q = ask(J)
ok('it asks before it makes a file', q.get('file') == 'search.js' and q['new'] and q['lines'] == [['+', 'box']] and not q['runs'] and text('search.js') is None and one(J)['needs'] == 'Allow or Deny: make search.js', q)
ok('the card says which file, and not what\'s in it', wait(lambda: cards and cards[-1].get('on')) and 'search.js' in cards[-1]['text'] and 'box\\n' not in cards[-1]['text'] and 'Add a search' not in cards[-1]['text'], cards[-1:])
ok('an old number answers nothing', 'error' in job(op='answer', job=J, n=q.get('n', 0) + 5, answer='allow') and text('search.js') is None)
ok('busy: no other folder, and the group stays', 'under way' in job(op='folder', group=G).get('error', '') and 'stop it' in get('/api/taskgroups', dict(op='delete', id=G)).get('error', ''))
answer(J, 'allow'); q = ask(J); ok('then the next change, and the card for the first one went', q.get('file') == 'list.js' and (q['add'], q['gone']) == (1, 1) and text('search.js') == 'box\n' and one(J)['step'] == 2 and any(c.get('on') is False for c in cards), q)
answer(J, 'all'); q = ask(J); ok('Allow All: it goes on, but asks about a file that can run code', q.get('file') == 'package.json' and q['runs'] and text('src/deep/a.js') == 'a' and text('list.js') == 'draw(found);\nend();\n' and one(J)['own'], (q, words(J)))
tap[0] = 'allow'; cards_n = len(cards); job(op='answer', job=J, n=q.get('n'), answer='allow'); tap[0] = None
ok('done, with a summary', wait(lambda: st(J) == 'done') and one(J)['how'] == 'done' and one(J)['sum'] == {'what': 'a box', 'how': 'open index.html'} and text('package.json') == '{"x":1}\n', one(J))
ok('nothing outside, no secrets, no commands', open('/tmp/e2e/outside.txt').read() == 'outside' and text('.env') == 'KEY=SECRETWORD\n' and not os.path.exists('/tmp/e2e/bad'))
c = get(f'/api/jobs?job={J}&changes=1')['files']; ok('Show Changes', {f['file']: (f['new'], f['add'], f['gone']) for f in c} == {'search.js': (True, 1, 0), 'list.js': (False, 1, 1), 'src/deep/a.js': (True, 1, 0), 'package.json': (False, 1, 1)}, c)
log = open(E + f'deskbot_jobs/{G}.jsonl').read(); ok('the log has steps and refusals, not contents', all(t in log for t in ['"search.js"', 'refused', '.env', 'allowed (app)', 'on its own']) and not any(t in log for t in ['SECRETWORD', 'draw(', 'search box']), log[-1500:])

# Undo, and a file that somebody has changed since. (The next job has made its plan meanwhile, and waits)
ok('the next one made its plan', wait(lambda: st(J2) == 'plan'), one(J2))
open(P + 'list.js', 'a').write('mine();\n'); r = job(op='undo', job=J)['made']; ok('it says what has been changed since, and does nothing', r == {'since': ['list.js']} and text('search.js') == 'box\n', r)
r = job(op='undo', job=J, force=True)['made']; ok('all of it is undone', len(r['undone']) == 4 and text('list.js') == 'draw(recipes);\nend();\n' and text('package.json') == '{}\n' and text('search.js') is None and not os.path.exists(P + 'src/deep') and os.path.isdir(P + 'src') and not one(J)['undo'], r)

# Deny, on the Companion's card: it stops there
tap[0] = 'allow'; ai([W('a.js', 'a')], 'And on.'); job(op='own', job=J2, on=False); job(op='go', job=J2); ask(J2); time.sleep(1.5); c = [c for c in cards if c.get('on')][-1]
ok('Allow on a card doesn\'t count: the change isn\'t on it', one(J2)['question'] and text('a.js') is None and c.get('part') is True and 'Bigger' not in c['text'], c)
ws, loop = link[-1]; asyncio.run_coroutine_threadsafe(ws.send(json.dumps({'t': 'permit', 'id': c['id'], 'a': 'deny'})), loop).result(5)
ok('Deny on the card stops the job', wait(lambda: st(J2) == 'done') and one(J2)['how'] == 'denied' and text('a.js') is None, one(J2)); tap[0] = None
# more is said: it takes the same conversation up again, plan first
ai(PLAN); k = len(heard); job(op='say', job=J2, text='Try it in blue'); ok('taken up again, with a new plan', wait(lambda: st(J2) == 'plan') and 'Try it in blue' in heard[k][0] and 'Bigger buttons' in heard[k][3], heard[k:])
ai(PLAN); k = len(heard); job(op='say', job=J2, text='No, green'); ok('the plan can be talked about', wait(lambda: len(heard) > k and st(J2) == 'plan') and 'No, green' in heard[k][0])
# ... and while it works
ai([W('b.js', 'b')], 'What changed: b\nHow to try it: look', [W('c.js', 'c')], 'What changed: b and c\nHow to try it: look'); job(op='go', job=J2); ask(J2); job(op='say', job=J2, text='And a c file'); answer(J2, 'all')
ok('something said meanwhile is done in the same go', wait(lambda: st(J2) == 'done') and text('c.js') == 'c' and one(J2)['sum']['what'] == 'b and c' and any('And a c file' in h[0] for h in heard), one(J2))
# its conversation has been cleared away
shutil.rmtree(E + '.claude/projects', ignore_errors=True); ai(PLAN); k = len(heard); job(op='say', job=J2, text='One more thing')
ok('a cleared conversation goes on from a summary', wait(lambda: st(J2) == 'plan') and 'One more thing' in heard[-1][3] and 'And a c file' in heard[-1][3] and 'cleared this conversation' in words(J2), (one(J2), heard[k:]))
job(op='cancel', job=J2); ok('Cancel', one(J2)['how'] == 'cancelled')

# Stop, while the AI is thinking and while it asks
i = begin('Slow', ['WAIT']); slow.clear(); job(op='go', job=i); slow.wait(20); t = time.time(); job(op='stop', job=i); ok('Stop', wait(lambda: st(i) == 'done') and one(i)['how'] == 'stopped' and time.time() - t < 7, (one(i), time.time() - t))
i = begin('Asks', [W('d.js', 'd')]); job(op='go', job=i); ask(i); job(op='stop', job=i); ok('Stop while it asks', wait(lambda: st(i) == 'done') and one(i)['how'] == 'stopped' and text('d.js') is None, one(i))
i = begin('Nobody', [W('d.js', 'd')]); job(op='go', job=i); ask(i); ok('no answer is a no', wait(lambda: st(i) == 'done', 25) and one(i)['how'] == 'unanswered' and text('d.js') is None, one(i))

# either lock on its own still holds
i = begin('No check', [W('e.js', 'e')], 'Oh.', own=True); open(E + 'odd', 'w').write('nohook'); job(op='go', job=i); ok('without our check nothing is changed', wait(lambda: st(i) == 'done') and text('e.js') is None and 'check' in open(E + f'deskbot_jobs/{G}.jsonl').read()[-900:], one(i))
open(E + 'odd', 'w').write(''); i = begin('No rules', [W('.env', 'x'), W('/tmp/e2e/outside.txt', 'x'), W('link/outside.txt', 'x'), R('.env'), ('Grep', dict(pattern='WORD', output_mode='content')), ('Grep', dict(pattern='WORD|draw', glob='*', output_mode='content'))], 'Oh.', own=True); open(E + 'odd', 'w').write('loose'); job(op='go', job=i)
ok('without Claude Code\'s rules neither', wait(lambda: st(i) == 'done') and open('/tmp/e2e/outside.txt').read() == 'outside' and text('.env') == 'KEY=SECRETWORD\n' and 'SECRETWORD' not in heard[-1][3] and 'draw(recipes)' in heard[-1][3], heard[-1][3][-1400:])
for odd, why in [('more', 'more than file tools'), ('old', 'newer')]:
    open(E + 'odd', 'w').write(''); i = begin('Odd', [W('f.js', 'f')], own=True); open(E + 'odd', 'w').write(odd); job(op='go', job=i)
    held = lambda: next(g for g in get('/api/jobs')['groups'] if g['id'] == G)['held']
    ok(f'not used: {odd}', wait(lambda: st(i) == 'done') and one(i)['how'] == 'failed' and why in one(i)['why'] and text('f.js') is None and why in held(), one(i))
    q2 = job(op='add', group=G, text='Waits')['made']; time.sleep(.5); ok('the next one is held back', st(q2) == 'queued'); job(op='remove', job=q2); open(E + 'odd', 'w').write(''); job(op='next', group=G)

# the same from a Companion's chat box
seen.clear(); ai(PLAN, [W('box.js', 'box')], 'Made it.')
desk(op='add', group=G, text='From the box'); i = last('made')
ok('a Companion can give a job', i and wait(lambda: st(i) == 'plan'), seen[-3:])
desk(op='see', job=i); ok('and is told of it, with its plan', wait(lambda: any(m.get('one', {}).get('st') == 'plan' for m in seen)), seen[-2:])
desk(op='go', job=i)
ok('its question comes to the box', wait(lambda: any((m.get('one') or {}).get('question') for m in seen)), seen[-2:])
q = next(m['one']['question'] for m in reversed(seen) if (m.get('one') or {}).get('question'))
desk(op='answer', job=i, n=q['n'] + 7, answer='allow'); ok('another number answers nothing', last('err') and text('box.js') is None, seen[-2:])
desk(op='answer', job=i, n=q['n'], answer='allow'); ok('Allow in the box does', wait(lambda: st(i) == 'done') and text('box.js') == 'box', one(i))
desk(op='changes', job=i); c = last('changes'); ok('Show Changes', c and c['files'][0]['file'] == 'box.js', c)
desk(op='set', group=G, notes='from a box'); time.sleep(.3); ok('the box can\'t change the notes', next(g for g in get('/api/jobs')['groups'] if g['id'] == G)['notes'] != 'from a box')
desk(op='undo', job=i); ok('Undo from the box', wait(lambda: text('box.js') is None), seen[-2:])

# a screenshot from the box: it goes with the job's first words, as a picture and not as a file
buf = io.BytesIO(); PIL.Image.new('RGB', (64, 48), (200, 30, 30)).save(buf, 'JPEG'); shot = base64.b64encode(buf.getvalue()).decode()
def pic(n): ws, loop = link[-1]; asyncio.run_coroutine_threadsafe(ws.send(json.dumps(dict(t='pic', n=n, i=0, of=1, d=shot))), loop).result(5)
# (nothing may be left over to take the answers meant for these)
def idle():
    for j in next(g for g in get('/api/jobs')['groups'] if g['id'] == G)['jobs']:
        if j['st'] == 'queued': job(op='remove', job=j['id'])
        elif j['st'] == 'plan': job(op='cancel', job=j['id'])
    wait(lambda: not [j for j in next(g for g in get('/api/jobs')['groups'] if g['id'] == G)['jobs'] if j['st'] != 'done']); time.sleep(1)
idle()
heard.clear(); seen.clear(); tap[0] = 'allow'; ai(PLAN); pic(1)
desk(op='add', group=G, text='Looks wrong', pics=[1]); i = last('made')
ok('a screenshot goes with a job, asked about first', i and wait(lambda: st(i) == 'plan') and cards and '1 picture added.' in words(i), (seen[-3:], cards[-1:]))
ok('and Claude is sent it as a picture', wait(lambda: any('"type": "image"' in h[3] and shot in h[3] for h in heard)), heard[-1][3][-600:] if heard else None)
ok('it is not written down', not any(shot[:200] in open(os.path.join(d, f), errors='replace').read() for d, _, fs in os.walk(E) if '.claude' not in d for f in fs))
tap[0] = None; job(op='cancel', job=i)
desk(op='go', job=i, pics=[9]); ok('a picture with anything else is refused', last('err'), seen[-2:])

# your voice (a question typed or said): how it's going, and stop. Never Go or Allow
def typed(t): ws, loop = link[-1]; asyncio.run_coroutine_threadsafe(ws.send(json.dumps(dict(t='ask', text=t))), loop).result(5)
def told(part, t=15): return wait(lambda: any(part in str(m.get('text', '')) for m in alls), t)
idle(); heard.clear(); alls.clear(); i = begin('Slow one', ['WAIT'], own=True); ok('the Companion is told the plan is ready', told('the plan is ready'), alls[-6:])
typed('How\u2019s the job going?'); ok('it says where a job is', told('waits for you to press Go'), alls[-6:])
slow.clear(); job(op='go', job=i); slow.wait(20); asked_before = len(heard)
typed('stop the job'); ok('Stop the job stops it', told('Stopping the job') and wait(lambda: st(i) == 'done') and one(i)['how'] == 'stopped', (alls[-6:], one(i)))
ok('none of that went to the AI', len(heard) == asked_before and not any('press Go' in h[3] or 'stop the job' in h[3] for h in heard))
idle(); alls.clear(); i = begin('Quick one', ['Done. ', 'What changed: nothing', 'How to try it: none'], own=True); ai('All done.\nWhat changed: nothing.\nHow to try it: look.'); job(op='go', job=i)
ok('and it says when one is done', wait(lambda: st(i) == 'done') and told('the job is done'), (alls[-6:], one(i)))

# the model and effort for one job: the project's until one is chosen, and then from its next run
def ran(): a = json.load(open(E + 'jobenv'))[1]; return tuple(a[a.index(f) + 1] if f in a else None for f in ('--model', '--effort'))
idle(); job(op='set', group=G, model='sonnet'); i = begin('Pick one', [W('m.js', 'm')], 'What changed: m\nHow to try it: look', own=True)
ok('left alone it follows the project', ran() == ('sonnet', 'low') and one(i)['use_model'] == '' and one(i)['use_effort'] == '', (ran(), one(i)))
for bad in [dict(model='--x'), dict(model='a b'), dict(model='m' * 61), dict(effort='huge')]:
    ok(f'refused for a job: {bad}'[:60], 'error' in job(op='choose', job=i, **bad) and one(i)['use_model'] == '' and one(i)['use_effort'] == '')
seen.clear(); desk(op='choose', job=i, model='haiku', effort='max')
ok('chosen in the box, and kept with the job', wait(lambda: (one(i)['use_model'], one(i)['use_effort']) == ('haiku', 'max')), (one(i), seen[-2:]))
job(op='go', job=i); ok('it applies from the next run', wait(lambda: st(i) == 'done') and ran() == ('haiku', 'max') and 'haiku' in heard[-1][2], (ran(), heard[-1][2]))
j = begin('The next one'); ok('the next job still follows the project', ran() == ('sonnet', 'low'), ran()); job(op='cancel', job=j)
desk(op='choose', job=i, model='', effort=''); wait(lambda: one(i)['use_model'] == ''); ai(PLAN); job(op='say', job=i, text='Once more')
ok('Same as the Project again', wait(lambda: st(i) == 'plan') and ran() == ('sonnet', 'low'), ran()); job(op='cancel', job=i); job(op='set', group=G, model='')
seen.clear(); desk(op='models'); l = last('models', 40)
ok('the box is told which models there are', l and {'opus', 'sonnet', 'haiku'} <= {m['id'] for m in l} and all(set(m) == {'id', 'name', 'about', 'extra'} for m in l), l)

# Search Past Jobs
def find(q): seen.clear(); desk(op='search', q=q); return last('found') or {}
f = find('SEARCH box'); h = f.get('hits', [])
ok('found by its name, or by what was asked, whatever the capitals', f.get('q') == 'SEARCH box' and 'Add a search box' in [x['name'] for x in h] and all(x['group'] == 'Coding' and x['when'] for x in h), f)
f = find('try it in blue'); ok('by what was said to it later, with the words round it', f['all'] == 1 and f['hits'][0]['name'] == 'Bigger buttons' and 'Try it in blue' in f['hits'][0]['bit'], f)
f = find('b and c'); ok('by what it reported', f['all'] == 1 and 'b and c' in f['hits'][0]['bit'], f)
ok('not by its steps, nor anything the rules hide', all(find(q).get('all') == 0 for q in ('SECRETWORD', 'MINEWORD', 'Read .env', 'picture I never had')))
ok('nothing found', find('invoice') == {'q': 'invoice', 'all': 0, 'hits': []})
k = len(heard); find('zebracrossing'); time.sleep(.5)
ok('what is looked for goes to no AI and is not written down', len(heard) == k and not any('zebracrossing' in open(os.path.join(d, f), errors='replace').read() for d, _, fs in os.walk(E) for f in fs))
ok('the app\'s page has no such thing', 'unknown' in job(op='search', q='box').get('error', ''))

# the bots' own nudge: a banner on one that has it, the ordinary message on one that hasn't. (Only one bot can use this token.)
class Bot:
    def __init__(s, **more): s.got, s.ws = [], None; s.more = more; threading.Thread(target=lambda: asyncio.run(s.run()), daemon=True).start(); wait(lambda: any(m['t'] == 'hello_ok' for m in s.got)); time.sleep(.5)
    async def run(s):
        try:
            async with websockets.connect('ws://127.0.0.1:8797', max_size=None) as ws:
                s.ws, s.loop = ws, asyncio.get_running_loop(); await ws.send(json.dumps({'t': 'hello', 'bin': 2, 'name': 'deskbot', 'token': 'test-token-123', 'more': True, **s.more}))
                async for m in ws:
                    if isinstance(m, str): s.got.append(json.loads(m))
        except websockets.ConnectionClosed: pass
    def say(s, m): asyncio.run_coroutine_threadsafe(s.ws.send(json.dumps(m)), s.loop).result(5)
    peeks = property(lambda s: [m for m in s.got if m['t'] == 'peek'])
    words = property(lambda s: str([m['text'] for m in s.got if m['t'] in ('toast', 'reply')]))
idle(); bot = Bot(peek=True); alls.clear(); bot.got.clear(); i = begin('Add a search box', ['Done. ', 'What changed: nothing', 'How to try it: none'], own=True)
ok('Needs You, with the job\'s name', wait(lambda: bot.peeks) and (bot.peeks[0]['kind'], bot.peeks[0]['name']) == ('needs', 'Add a search box'), bot.got[-4:]); ok('and it is told once', told('the plan is ready') and 'plan is ready' not in bot.words and any(m['t'] == 'beep' for m in bot.got), bot.words)
bot.got.clear(); late = Bot(peek=True); ok('one that joins has it too', wait(lambda: late.peeks) and late.peeks[-1]['kind'] == 'needs', late.got[-4:]); bot = late; bot.got.clear()
ai('All done.\nWhat changed: nothing.\nHow to try it: look.'); job(op='go', job=i); ok('Go on the PC takes it away', wait(lambda: bot.peeks) and 'name' not in bot.peeks[0], bot.peeks); ok('Job Done', wait(lambda: any(m.get('kind') == 'done' for m in bot.peeks)), bot.peeks)
idle(); bot.got.clear(); i = begin('Dark mode', ['WAIT'], own=True); wait(lambda: bot.peeks); up_n = bot.peeks[-1]['n']; bot.got.clear(); bot.say({'t': 'peek', 'n': up_n}); ok('a tap takes it away, and starts nothing', wait(lambda: bot.peeks) and 'n' not in bot.peeks[-1] and one(i)['st'] == 'plan', (bot.peeks, one(i)))
job(op='cancel', job=i); idle(); old = Bot(); old.got.clear(); i = begin('Icons', ['WAIT'], own=True); ok('older firmware has the ordinary message', wait(lambda: 'the plan is ready' in old.words) and not old.peeks, old.got[-4:]); job(op='cancel', job=i)

# a bot in the group itself has it in its pill: what the job is doing, and what it needs; no banner as well, and the sound once
idle(); time.sleep(12); pause[0] = 1 # (an AI that takes a moment, so there's something to see)
tg = lambda **m: get('/api/taskgroups', m); one_g = lambda: next(g for g in get('/api/taskgroups')['list'] if g['id'] == G); tg(op='save', group={**one_g(), 'who': [dict(id='desk'), dict(id='main')]}); tg(op='start', id=G); time.sleep(.6)
bot = Bot(peek=True, mark=True); marks = lambda: [m for m in bot.got if m['t'] == 'mark']; ok('the bot is told of its group', wait(lambda: marks() and marks()[-1].get('name') == 'Coding') and marks()[-1]['st'] == '' and marks()[-1]['border'], marks())
bot.got.clear(); i = begin('Add a menu', ['Done. ', 'What changed: nothing', 'How to try it: none'], own=True); ok('making a plan, then Needs You', wait(lambda: marks() and marks()[-1]['st'] == 'needs') and any(m['st'] == 'work' for m in marks()), marks())
time.sleep(.5); ok('in its pill, not as a banner, with one sound', not [m for m in bot.peeks if m.get('n')] and len([m for m in bot.got if m['t'] == 'beep']) == 1 and marks()[-1]['n'] > 0, bot.got[-6:])
bot.got.clear(); ai([W('menu.js', 'x')], 'All done.\nWhat changed: nothing.\nHow to try it: look.'); job(op='go', job=i); ok('the file it is writing', wait(lambda: any(m['now'] == 'Writing menu.js' for m in marks())), marks()); ok('Job Done, and after ten seconds only the group', wait(lambda: any(m['st'] == 'done' for m in marks())) and wait(lambda: marks()[-1]['st'] == '', 16), marks())
tg(op='faces', on='bot', key='words', value='off'); wait(lambda: marks()[-1]['words'] == 'off'); tg(op='faces', on='bot', key='chime', value=False); bot.got.clear(); i = begin('Add a clock', ['Done. ', 'What changed: nothing', 'How to try it: none'], own=True); ok('with its words off it has the banner again, and here no sound', wait(lambda: any(m.get('n') for m in bot.peeks)) and not any(m['t'] == 'beep' for m in bot.got), bot.got[-6:])
job(op='cancel', job=i); tg(op='faces', on='bot', key='words', value='now'); tg(op='faces', on='bot', key='chime', value=True); idle(); tg(op='end', id=G); ok('the group ends: nothing is left on it', wait(lambda: marks()[-1] == {'t': 'mark'}), marks()[-2:]); tg(op='save', group={**one_g(), 'who': [dict(id='desk')]})

# Local Only: a job would send the project's files to Claude, so there are none
r = get('/api/config', {'ai': {'local': {'on': True, 'who': 'only'}}}); e = job(op='add', group=G, text='Not now'); ok('Local Only: no jobs', 'Local Only' in e.get('error', ''), (r, e)); seen.clear(); desk(op='models'); l = last('models', 40); ok('and Claude Code is not started for its models: their usual names', l and [m['about'] for m in l][1:3] == ['For complex work and everyday tasks', 'Most efficient for simpler tasks'], l); get('/api/config', {'ai': {'local': {'on': False, 'who': 'first'}}})
# a restart in the middle
i = begin('Cut off', [W('g.js', 'g')], ['WAIT'], own=True); job(op='choose', job=i, model='opus', effort='medium'); slow.clear(); job(op='go', job=i); slow.wait(20)
for p in subprocess.run(['pgrep', '-f', 'deskbot-bridge.*--config deskbot_config.json'], capture_output=True, text=True).stdout.split():
    if b'DESKBOT_WORKER' in open(f'/proc/{p}/environ', 'rb').read(): os.kill(int(p), 9)
def up():
    try: return st(i) == 'done'
    except (OSError, ValueError): return False
ok('after a restart it has stopped, and can be undone', wait(up, 25) and one(i)['how'] == 'stopped' and job(op='undo', job=i)['made'] == {'undone': ['g.js']} and text('g.js') is None, one(i))
ok('the job\'s model and effort outlive the restart', (one(i)['use_model'], one(i)['use_effort']) == ('opus', 'medium'), one(i))
# (the restart above leaves its Claude Code behind, which would take the next run's answers)
subprocess.run(['pkill', '-f', 'claude.*--permission-prompt-tool stdio'])
ok('the group goes, and its jobs and copies with it', 'error' not in get('/api/taskgroups', dict(op='delete', id=G)) and 'error' in one(i) and not os.path.exists(E + f'deskbot_jobs/{G}') and text('list.js'))
