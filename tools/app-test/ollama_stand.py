# A stand-in for Ollama and for a cloud AI, and pretend devices, for local_ai.py and local_ai_page.py.
import asyncio,io,json,os,threading,time,urllib.error,urllib.request,http.server,websockets,zipfile
from playwright.sync_api import sync_playwright
A='http://127.0.0.1:8798'; OUT='/tmp/stand/out'; MODE=os.environ.get('MODE','light')
def ok(what,x,more=''): print('ok  ' if x else 'FAIL',what,'' if x else str(more)[:900],flush=True)
def api(p,b=None):
    r=urllib.request.Request(A+p,json.dumps(b).encode() if b is not None else None,{'Content-Type':'application/json','X-Deskbot':'1','Origin':A})
    try: return json.load(urllib.request.urlopen(r,timeout=60))
    except urllib.error.HTTPError as e: return json.load(e)
L=lambda **k: api('/api/local',k) if k else api('/api/local')
S=lambda **k: L(op='set',set=k)
def wait(f,s=8):
    e=time.time()+s
    while time.time()<e:
        if f(): return True
        time.sleep(.1)
    return False
have={'qwen3.5:9b':(6.6e9,['completion','vision','tools','thinking'],{}),'deepseek-r1:14b':(9e9,['completion','thinking'],{}),'my-desk-model:latest':(4.7e9,['completion'],{'parent_model':'llama3'}),'embed:1b':(1e8,['embedding'],{}),'far:cloud':(300,['completion'],{}),'sly:1b':(300,['completion'],{})}
asked=[]; pulls=[]; say=dict(text='Because of the way light scatters.',wait=0); cloud=[]; reply=dict(text='From the cloud.')
class O(http.server.BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def log_message(s,*a): pass
    def handle(s):
        try: super().handle()
        except OSError: pass # (it hung up: that's its right)
    def send(s,o,code=200): b=json.dumps(o).encode(); s.send_response(code); s.send_header('Content-Length',str(len(b))); s.end_headers(); s.wfile.write(b)
    def body(s): return json.loads(s.rfile.read(int(s.headers.get('Content-Length') or 0)) or b'{}')
    def lines(s,l):
        s.send_response(200); s.send_header('Transfer-Encoding','chunked'); s.end_headers()
        for d,o in l:
            time.sleep(d); b=(json.dumps(o)+'\n').encode()
            try: s.wfile.write(b'%x\r\n%s\r\n'%(len(b),b)); s.wfile.flush()
            except OSError: return
        s.wfile.write(b'0\r\n\r\n')
    def do_GET(s):
        if s.path=='/api/version': return s.send({'version':'0.40.26'})
        if s.path=='/api/tags': return s.send({'models':[{'name':n,'size':int(z),'digest':'d'+n,'details':d,**({'remote_host':'https://ollama.com'} if n=='sly:1b' else {})} for n,(z,c,d) in have.items()]})
        if s.path=='/api/ps': return s.send({'models':[{'name':'qwen3.5:9b','size':100,'size_vram':100}]})
        s.send({},404)
    def do_DELETE(s): have.pop(s.body()['model'],None); s.send({})
    def do_POST(s):
        b=s.body()
        if s.path=='/api/show': return s.send({'capabilities':have[b['model']][1]})
        if s.path=='/api/pull':
            m=b['model']; pulls.append(m)
            if m=='nope': return s.lines([(0,{'status':'pulling manifest'}),(.1,{'error':'pull model manifest: file does not exist'})])
            s.lines([(0,{'status':'pulling manifest'})]+[(.25,{'status':'pulling abc','digest':'abc','total':1000,'completed':n}) for n in range(0,1001,125)]+[(.1,{'status':'verifying sha256 digest'}),(.1,{'status':'success'})]); have[m]=(4e9,['completion'],{}); return
        if not b['messages']: return s.send({'done':True})
        asked.append(b); q=b['messages'][-1]['content']; t=say['text']
        if 'format' in b:
            d=q.split('>\n',1)[1].split('\n</document>')[0].split('\n'); i=next((i for i,x in enumerate(d) if 'Sort money' in x),1); t=json.dumps({'document':'\n'.join(d[:i]+['- Budget: £600 for the week']+([] if say.get('short') else d[i+1:])),'said':'Swapped the money line for a budget.'})
        elif '<document' in q: t='It is a week in Cornwall. [[do: close word]]'
        s.lines([(say['wait'],{'message':{'content':t[:7]},'done':False}),(.05,{'message':{'content':t[7:]},'done':False}),(.02,{'message':{'content':''},'done':True,'prompt_eval_count':30,'eval_count':9})])
srv=http.server.ThreadingHTTPServer(('127.0.0.1',9921),O)
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def send(s,o,code=200): b=json.dumps(o).encode(); s.send_response(code); s.send_header('Content-Length',str(len(b))); s.end_headers(); s.wfile.write(b)
    def do_GET(s): s.send({'data':[{'id':'models/gemini-3-flash'}]})
    def do_POST(s): b=json.loads(s.rfile.read(int(s.headers['Content-Length']))); cloud.append(b['messages']); s.send({'choices':[{'message':{'content':reply['text']}}],'usage':{'prompt_tokens':12,'completion_tokens':3}})
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9914),T).serve_forever,daemon=True).start()
class Dev:
    def __init__(s,name,**more):
        s.got=[]; s.tap=None; s.hello={'t':'hello','name':name,'token':'test-token-123','bin':2,**more}; s.up=threading.Event(); threading.Thread(target=lambda:asyncio.run(s.run()),daemon=True).start(); s.up.wait(5); time.sleep(.6)
    async def run(s):
        s.loop=asyncio.get_running_loop(); s.w=await websockets.connect('ws://127.0.0.1:8797',max_size=None); await s.w.send(json.dumps(s.hello))
        if s.hello['name']!='desktop': await s.w.send(json.dumps({'t':'settings','volume':55,'brightness':82,'wake_word':True,'theme':2,'eye':-1,'version':'0.10.0','ota':True,'motion':True,'screen_off':10,'cues':True}))
        s.up.set()
        async for m in s.w:
            if isinstance(m,str):
                m=json.loads(m); s.got.append(m)
                if m['t']=='permit' and m['on'] and s.tap: await asyncio.sleep(.2); await s.w.send(json.dumps({'t':'permit','id':m['id'],'a':s.tap}))
    def say(s,**m): asyncio.run_coroutine_threadsafe(s.w.send(json.dumps(m)),s.loop).result()
    def ask(s,q,secs=50):
        s.got.clear(); asked.clear(); cloud.clear(); s.say(t='ask',text=q); end=time.time()+secs
        while time.time()<end and not any(m=={'t':'busy','on':False} for m in s.got): time.sleep(.05)
        time.sleep(.3); return list(s.got)
last=lambda got: next((m['text'].split('\n\n',1)[-1] for m in reversed(got) if m['t'] in('reply','reply_more','toast','error')),'')
by=lambda got: next((m['text'] for m in got if m['t']=='by'),''); card=lambda got: next((m for m in got if m['t']=='permit' and m['on']),None)
def begin():
    api('/api/ai/key',{'platform':'gemini','key':'gemkey123'}); api('/api/config',{'ai':{'platform':'gemini','gemini':{'model':'gemini-3-flash'}}}); time.sleep(.5)
def word(p):
    with zipfile.ZipFile(p,'w') as z: z.writestr('[Content_Types].xml','<Types/>'); z.writestr('word/document.xml','<w:document><w:body><w:p><w:r><w:t>Trip</w:t></w:r></w:p><w:p><w:pPr><w:b/></w:pPr><w:r><w:t>- Sort money</w:t></w:r></w:p></w:body></w:document>')
