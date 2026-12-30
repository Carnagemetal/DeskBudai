# Spoken commands done without waiting for the end, against a stand-in whisper server: tools/app-test/run.sh voice_quick.py
import asyncio,json,os,struct,time,websockets
E='/tmp/e2e/'
def ok(what,x,more=''): print('ok  ' if x else 'FAIL',what,more)
# stand-in whispers: the main one takes 0.3 s and says what's in words.txt, the quick (wake word) one 0.05 s and quick.txt
open(E+'bin/whisper-cli','w').write('#!/bin/sh\necho slow\n'); open(E+'bin/whisper-server','w').write('''#!/usr/bin/python3
import sys,time,json,http.server
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(s): s.send_response(200); s.end_headers()
    def do_POST(s):
        s.rfile.read(int(s.headers.get('Content-Length') or 0)); time.sleep(DELAY); open('/tmp/e2e/asked','a').write('x')
        b=json.dumps({'text':open('/tmp/e2e/'+FILE).read()}).encode(); s.send_response(200); s.send_header('Content-Length',str(len(b))); s.end_headers(); s.wfile.write(b)
    def log_message(s,*a): pass
http.server.ThreadingHTTPServer(('127.0.0.1',int(sys.argv[sys.argv.index('--port')+1])),H).serve_forever()
'''.replace('DELAY','.3').replace('FILE',"'words.txt'")); os.makedirs(E+'bin/quick',exist_ok=True); [open(E+'bin/quick/'+n,'w').write(open(E+'bin/'+n).read().replace('time.sleep(.3)','time.sleep(.05)').replace('words.txt','quick.txt').replace("/asked'","/asked_quick'")) for n in ('whisper-cli','whisper-server')]
[os.chmod(E+d+n,0o500) for d in ('bin/','bin/quick/') for n in ('whisper-cli','whisper-server')]
def sound(ms,loud): return b''.join(struct.pack('<h',loud if i%2 else -loud) for i in range(ms*16))
asked=lambda: len(open(E+'asked').read()) if os.path.exists(E+'asked') else 0
async def main():
    w=await websockets.connect('ws://127.0.0.1:8797',max_size=None); got=[]
    async def read():
        async for m in w:
            if isinstance(m,str): got.append((time.time(),json.loads(m)))
    asyncio.create_task(read()); await w.send(json.dumps({'t':'hello','name':'deskbot','token':'test-token-123','bin':2})); await asyncio.sleep(1)
    async def say(words,parts,hands=True,quick=None):
        """parts: (ms, loud); returns when each thing came back, counted from the last sound"""
        open(E+'words.txt','w').write(words); open(E+'quick.txt','w').write(words if quick is None else quick); got.clear(); n=asked(); await w.send(json.dumps({'t':'voice','on':True,'rate':16000,'followup':hands})); last=0; stopped=False
        for ms,loud in parts:
            for _ in range(ms//60):
                if any(m['t']=='stop_listening' for _,m in got): stopped=True; break
                await w.send(sound(60,loud)); await asyncio.sleep(.06)
            if loud>1000: last=time.time()
        await w.send(json.dumps({'t':'voice','on':False,**({'cancel':True} if stopped else {})})); end=time.time()+9
        while time.time()<end and not (got and got[-1][1]=={'t':'busy','on':False}): await asyncio.sleep(.1)
        await asyncio.sleep(.5)
        at=lambda k: next((round(t-last,2) for t,m in got if m['t']==k),None)
        return {'stop':at('stop_listening'),'reply':at('reply'),'toast':at('toast'),'say':sum(m['t']=='say' for _,m in got),'toasted':next((m.get('text') for _,m in got if m['t']=='toast'),''),'heard':at('heard'),'times':sum(m['t']=='heard' for _,m in got),'asked':asked()-n,'text':next((m.get('text') for _,m in got if m['t']=='reply'),'')}
    await say('hello there everyone',[(600,9000),(900,20)])   # (starts the stand-in)
    r=await say('open Spotify',[(300,20),(700,9000),(900,20)]); ok('an app, before the end',r['stop'] and r['heard']<.9 and 'Spotify' in r['toasted'] and r['times']==1,r)
    ok('opening is shown, not answered or said',r['reply'] is None and not r['say'],r)
    r=await say('open Spotify',[(300,20),(700,9000),(900,20)],quick='open spotty fly'); ok('the main model when the quick one is not sure',r['stop'] and 'Spotify' in r['toasted'],r)
    r=await say('banana banana',[(300,20),(700,9000),(900,20)],quick='could you open up Portal for me'); ok('the quick model alone for a clear command',r['stop'] and r['toasted']=='Opening Portal 2',r)
    r=await say('play Portal two',[(300,20),(700,9000),(900,20)]); ok('a Steam game, by name',r['toasted']=='Opening Portal 2' and not r['say'],r)
    r=await say('close Portal 2',[(300,20),(700,9000),(900,20)]); ok('closing it, before the end',r['stop'] and r['text'].endswith('Closed Portal 2'),r)
    r=await say('close Spotify',[(300,20),(700,9000),(900,20)]); ok('closing what is not open says so',"Spotify isn't open" in r['text'],r)
    r=await say('open spot',[(300,20),(700,9000),(900,20)]); ok('part of a name waits for the end',not r['stop'] and r['heard']>=.85,r)
    r=await say('what is a very big number',[(300,20),(700,9000),(900,20)]); ok('a question waits, with its words ready',not r['stop'] and .85<=r['heard']<1.1 and r['asked']==1,r)
    r=await say('volume down',[(300,20),(500,9000),(500,20),(500,9000),(240,20)],hands=False); ok('not while a finger is held on the face',not r['stop'] and r['times']==1,r)
    r=await say('volume down',[(300,20),(500,9000),(240,20),(500,9000),(900,20)]); ok('a short pause is not the end',r['stop'] and r['times']==1,r)
    # the Companion with the bot's microphone: its own "finished" arrives just after the command has been done
    d=await websockets.connect('ws://127.0.0.1:8797',max_size=None); seen=[]
    async def hear():
        async for m in d:
            if isinstance(m,str): seen.append(json.loads(m))
    asyncio.create_task(hear()); await d.send(json.dumps({'t':'hello','name':'desktop','token':'test-token-123','bin':2})); await asyncio.sleep(1); open(E+'words.txt','w').write('volume down'); open(E+'quick.txt','w').write('volume down')
    await d.send(json.dumps({'t':'voice','on':True,'rate':16000,'followup':True,'mic':'bot'})); await asyncio.sleep(.3); await w.send(json.dumps({'t':'voice','on':True,'rate':16000})); got.clear()
    for ms,loud in ((300,20),(700,9000),(900,20)):
        for _ in range(ms//60): await w.send(sound(60,loud)); await asyncio.sleep(.06)
    await d.send(json.dumps({'t':'voice','on':False})); await asyncio.sleep(3); await w.send(json.dumps({'t':'voice','on':False})); await asyncio.sleep(.5)
    n=sum(m['t']=='heard' for m in seen); ok('done once, and the bot stops listening',n==1 and any(m['t']=='stop_listening' for _,m in got),n)
    ok('nothing kept',not os.path.exists(E+'last_voice.wav'))
asyncio.run(main()); os.system("pkill -f /tmp/e2e/bin/whisper-server; pkill -f /tmp/e2e/bin/quick/whisper-server")
