# What Bots May Do, and pictures and documents asked for: tools/app-test/run.sh comfy.py   (SHOTS=dir saves pictures)
import json,os,io,time,zlib,struct,asyncio,threading,urllib.parse,http.server,websockets,glob,zipfile
from playwright.sync_api import sync_playwright
from helpers import ok, client
B='http://127.0.0.1:8798'; api=client(B)
def png(w=64,h=36):
    c=lambda t,d: struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
    return b'\x89PNG\r\n\x1a\n'+c(b'IHDR',struct.pack('>IIBBBBB',w,h,8,2,0,0,0))+c(b'IDAT',zlib.compress((b'\0'+b'\x30\x60\xa0'*w)*h))+c(b'IEND',b'')
graphs=[]
class C(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def send(s,o,kind='application/json'):
        b=o if isinstance(o,bytes) else json.dumps(o).encode(); s.send_response(200); s.send_header('Content-Type',kind); s.send_header('Content-Length',str(len(b))); s.end_headers(); s.wfile.write(b)
    def do_GET(s):
        if s.path=='/system_stats': return s.send({'devices':[{'name':'cuda:0 AMD Radeon RX 9070 XT : native'}]})
        if s.path=='/object_info/UNETLoader': return s.send({'UNETLoader':{'input':{'required':{'unet_name':[['z_image_turbo_bf16.safetensors']]}}}})
        if s.path=='/object_info/CheckpointLoaderSimple': return s.send({'CheckpointLoaderSimple':{'input':{'required':{'ckpt_name':[['sd_xl_base_1.0.safetensors']]}}}})
        if s.path.startswith('/history/'): i=s.path.rsplit('/',1)[1]; return s.send({i:{'status':{'status_str':'success'},'outputs':{'10':{'images':[{'filename':'a.png','subfolder':'','type':'output'}]}}}})
        if s.path.startswith('/view'): return s.send(png(),'image/png')
        s.send_error(404)
    def do_POST(s):
        d=json.loads(s.rfile.read(int(s.headers.get('Content-Length') or 0)) or b'{}')
        if s.path=='/prompt': graphs.append(d['prompt']); return s.send({'prompt_id':'p%d'%len(graphs)})
        s.send({})
def comfy():
    h=http.server.ThreadingHTTPServer(('127.0.0.1',9931),C); threading.Thread(target=h.serve_forever,daemon=True).start(); return h
got=[]; answer=['once']; loop=asyncio.new_event_loop(); ws=[]
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None); ws.append(w)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.12.2","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if not isinstance(m,str): continue
        m=json.loads(m); got.append(m)
        if m.get('t')=='permit' and m.get('on') and answer[0]: await w.send(json.dumps({"t":"permit","id":m['id'],"a":answer[0]}))
threading.Thread(target=lambda:loop.run_until_complete(bot()),daemon=True).start(); time.sleep(1.5)
def wait(f,secs=20):
    end=time.time()+secs
    while time.time()<end:
        if f(): return True
        time.sleep(.2)
    return False
def cards(): return [m for m in got if m.get('t')=='permit' and m.get('on') and m.get('choices')]
def said(): return ' '.join(str(m.get('text','')) for m in got if m.get('t') in ('reply','delta','error','say','toast'))
def ask(t,done,secs=25):
    got.clear(); asyncio.run_coroutine_threadsafe(ws[0].send(json.dumps({"t":"ask","text":t})),loop)
    r=wait(lambda: done() ,secs); time.sleep(1.5); return r
def pictures(): return glob.glob('/tmp/e2e/Pictures/DeskBudai/*')
h=comfy()
shots=os.environ.get('SHOTS')
with sync_playwright() as p:
    br=p.chromium.launch(); pg=br.new_page(viewport={'width':1200,'height':1000}); errors=[]; pg.on('pageerror',lambda e: errors.append(str(e)))
    pg.goto(B+'/'); pg.wait_for_timeout(1500)
    api('/api/config',{'comfy':{'addr':'127.0.0.1:9931'}}); pg.reload(); pg.wait_for_timeout(1500)
    pg.evaluate("showSection('s-integrations')") if False else None
    def go(card):
        pg.evaluate("""id=>{const c=document.getElementById(id); showSection(c.closest('section').id); const b=[...document.querySelectorAll('.subtabs button')].find(b=>b.offsetParent&&/ComfyUI|What Bots May Do/.test(b.innerText)); }""",card); pg.wait_for_timeout(400)
    ok('the settings are there', pg.evaluate("!!document.getElementById('inComfy')&&!!document.getElementById('mayAt')&&!!document.getElementById('cantAt')"))
    ok('the ComfyUI address saved', api('/api/state').get('comfy',{}).get('addr')=='127.0.0.1:9931')
    r=api('/api/comfy',{}); ok('it finds ComfyUI, its card and models '+str(r), r.get('ok') and r.get('card')=='AMD Radeon RX 9070 XT' and len(r.get('models',[]))==2)
    api('/api/config',{'comfy':{'on':True}})
    ask('make me a wide picture of a lighthouse', lambda: 'Here it is' in said() or pictures())
    c=cards(); ok('it asks first', c and c[0]['head'].endswith('Wants to Make a Picture') and [x[0] for x in c[0]['choices']]==['Allow Once','Always Allow','Not Now'])
    wait(lambda: 'Here it is' in said()); ok('the picture is saved '+str(pictures()), len(pictures())==1 and 'Here it is' in said())
    ok('wide was asked for', graphs and graphs[-1]['7']['inputs']['width']==1344)
    answer[0]='no'; n=len(graphs); ask('draw me a robot', lambda: "haven't made it" in said()); ok('Not Now makes nothing: '+said()[-80:], len(graphs)==n and "OK, I haven't made it." in said())
    api('/api/config',{'may':{'pictures':'never'}}); ask('draw me a robot', lambda: "haven't made it" in said())
    c=cards(); ok('Never says you turned it off', c and c[0]['head']=='Turned Off by You' and len(graphs)==n)
    api('/api/config',{'may':{'pictures':'always'}}); ask('draw me a robot', lambda: 'Here it is' in said()); ok('Always Allow asks nothing', not cards() and len(graphs)==n+1)
    h.shutdown(); h.server_close(); answer[0]='no'; ask('draw me a robot', lambda: "haven't made it" in said())
    c=cards(); ok('ComfyUI not running is said plainly', c and c[0]['head']=="ComfyUI Isn't Running")
    h=comfy()
    # a document an AI writes
    json.dump({'answer':'Here is your list.\n[[doc: shopping.docx]]\nMilk\nBread\n[[/doc]]'},open('/tmp/e2e/claude_says.json','w'))
    # (the stand-in reads what to say as it starts: the one warmed up at the start is ended, so a new one is started)
    for p_ in os.listdir('/proc'):
        try:
            c_=open(f'/proc/{p_}/cmdline','rb').read() if p_.isdigit() else b''
            if b'/tmp/e2e/bin/claude' in c_ and b'stream-json' in c_: os.kill(int(p_),9)
        except OSError: pass
    time.sleep(1); answer[0]='once'; ask('write me a shopping list and save it on my desktop', lambda: os.path.exists('/tmp/e2e/Desktop/shopping.docx'),40)
    c=cards(); ok('it asks before saving a document '+str([x['head'] for x in c]), bool(c))
    ok('the Word file is on the Desktop', os.path.exists('/tmp/e2e/Desktop/shopping.docx') and b'Milk' in zipfile.ZipFile('/tmp/e2e/Desktop/shopping.docx').read('word/document.xml'))
    ok('the document marks are not said', '[[' not in said())
    api('/api/config',{'may':{'pictures':'ask'}})
    pg.set_viewport_size({'width':1100,'height':900})
    pg.goto('about:blank'); pg.goto(B+'/#may'); pg.wait_for_timeout(2500)
    ok('a card\'s Change the Setting lands on What Bots May Do', pg.is_visible('#auMay') and pg.is_visible('#auCant'))
    if shots: pg.screenshot(path=f'{shots}/may.png',full_page=True)
    pg.locator('#mayAt [data-may=apps] button',has_text='Never').click(); pg.wait_for_timeout(1200)
    ok('a chip saves', api('/api/state').get('may',{}).get('apps')=='never')
    pg.evaluate("showSection('integrations')"); pg.wait_for_timeout(600)
    for name in ['ComfyUI']:
        t=pg.locator('nav button',has_text=name)
        if t.count() and t.first.is_visible(): t.first.click(); pg.wait_for_timeout(600)
    ok('the ComfyUI card shows', pg.is_visible('#inComfy'))
    pg.locator('#inComfy').scroll_into_view_if_needed(); pg.evaluate("document.querySelector('#inComfy').open=true"); pg.wait_for_timeout(1500)
    if shots: pg.screenshot(path=f'{shots}/comfy.png')
    ok('no page errors '+str(errors), not errors)
    br.close()
h.shutdown()
