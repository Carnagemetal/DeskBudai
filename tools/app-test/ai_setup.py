# Setting an AI up (steps, a key that's another company's, Test Connection, Remove Key, Check Again) and the Usage page: Codex's
# 5-hour, weekly and monthly limits, questions counted for the others, Gemini's daily bar. Stand-ins for Codex and the APIs.
from helpers import ok, client,ai_row
import json,urllib.request,urllib.error,time,threading,http.server,os,socket,shutil,asyncio,websockets
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'; asked=[]; mode={'busy':0,'drop':0}; E='/tmp/e2e/'; HERE=os.path.dirname(os.path.abspath(__file__))
KEYS={'gem':'AQ.Ab8GemTestKey7Q4k','oa':'sk-proj-OpenTestKey9Z9z'}
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def send(s,o,c=200): s.send_response(c); s.end_headers(); s.wfile.write(json.dumps(o).encode())
    def key(s): return s.headers.get('Authorization','')[7:]
    def right(s):
        if s.key()==KEYS['gem' if '/gem/' in s.path else 'oa']: return True
        s.send([{'error':{'code':400,'message':'API key not valid. Please pass a valid API key.'}}] if '/gem/' in s.path else {'error':{'message':'Incorrect API key provided: '+s.key()[:8]+'****'+s.key()[-4:]+'.'}},401)
    def do_POST(s):
        json.loads(s.rfile.read(int(s.headers['Content-Length']))); asked.append((s.path,s.key()))
        if mode['drop']: mode['drop']-=1; s.connection.shutdown(socket.SHUT_RDWR); s.close_connection=True; return
        if mode['busy']: mode['busy']-=1; return s.send([{'error':{'code':503,'message':'This model is currently experiencing high demand.'}}],503)
        if s.right(): s.send({'choices':[{'message':{'content':'Hello'}}],'usage':{'prompt_tokens':12,'completion_tokens':3}})
    def do_GET(s):
        asked.append((s.path,s.key()))
        if s.right(): s.send({'data':[{'id':i} for i in (['models/gemini-3.5-flash','models/gemini-3-pro'] if '/gem/' in s.path else ['gpt-5','gpt-5-mini'])]})
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9914),T).serve_forever,daemon=True).start()
api=client(B)
def wait(f,s=9):
    e=time.time()+s
    while time.time()<e:
        if f(): return True
        time.sleep(.1)
    return False
got=[]
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None); await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start()
W=lambda pct,mins,days: {'usedPercent':pct,'windowDurationMins':mins,'resetsAt':int(time.time()+days*86400)}
plan=lambda **k: json.dump({'limitId':'codex','primary':None,'secondary':None,**k},open(E+'codex.json','w'))
log=lambda: open(E+'bridge.log',errors='replace').read(); state=lambda: api('/api/state')['ai']; bars=lambda: api('/api/usage')['chatgpt']['windows']
api('/api/config',{'claude':{'backend':'cli'},'ai':{'platform':'claude','chatgpt':{'via':'cli'}}})
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]; cx=b.new_context(viewport={'width':1211,'height':1000},locale='en-GB',device_scale_factor=2,permissions=['clipboard-read','clipboard-write'])
    pg=cx.new_page(); pg.on('pageerror',lambda e:er.append(str(e))); w=pg.wait_for_timeout; txt=pg.inner_text; vis=pg.is_visible
    sub=lambda n:(pg.click(f'#subs-aiusage button >> nth={n}'),w(500)); card=lambda n:(ai_row(pg,n,True),w(500)); about=lambda p:txt(f'.airow[data-p={p}] .what')
    dark=lambda on: pg.evaluate("d=>{const s=document.documentElement.dataset;s.mode=s.theme=d?'dark':'light'}",on)
    def shot(n,sel):
        over="()=>{const m=innerWidth;return [...(document.documentElement.scrollWidth>m?['the page']:[]),...[...document.querySelectorAll('#s-aiusage *')].filter(e=>e.checkVisibility()&&e.getBoundingClientRect().right>m+1).map(e=>e.id||e.className||e.tagName)]}"
        for wide in (420,560): pg.set_viewport_size({'width':wide,'height':900}); w(400); past=pg.evaluate(over); ok(f'{n}: fits {wide} across',not past); past and print('    ',past[:12],pg.evaluate("(()=>{const m=document.querySelector('main').getBoundingClientRect().right;return [...document.querySelectorAll('main button')].filter(x=>x.offsetParent&&x.getBoundingClientRect().right>innerWidth-4).map(x=>x.textContent.slice(0,40)+' '+x.className+' < '+x.parentElement.className+' '+x.parentElement.id)})()"))
        if os.environ.get('SHOTS'):
            for d in (False,True): dark(d); w(300); pg.evaluate("s=>document.querySelector(s).scrollIntoView()",'#auUse' if sel=='#auUse' else '#auConn'); w(200); pg.screenshot(path=f"{os.environ['SHOTS']}/{n} narrow ({'dark' if d else 'light'}).png")
            dark(False)
        pg.set_viewport_size({'width':1211,'height':1000}); w(300)
        if not os.environ.get('SHOTS'): return
        for d in (False,True):
            dark(d); w(300); h=pg.evaluate("s=>Math.ceil(document.querySelector(s).getBoundingClientRect().top+document.querySelector(s).scrollHeight+30)",sel); pg.set_viewport_size({'width':1211,'height':max(1000,h)}); w(300)
            pg.screenshot(path=f"{os.environ['SHOTS']}/{n} ({'dark' if d else 'light'}).png"); pg.set_viewport_size({'width':1211,'height':1000})
        dark(False)
    note=lambda: txt('#aiNote'); head=lambda: txt('#aiNote b')
    pg.goto(B); w(2000); pg.click('nav button[data-s=aiusage]'); w(900)
    ok('five rows, all closed',pg.locator('.airow').count()==5 and pg.locator('.airow[open]').count()==0 and 'Your Usual AI' in txt('.airow[data-p=claude]')); r=ai_row(pg,'Grok'); ok('one opens: what it costs, not its set-up',all(t in r.inner_text() for t in ('Free','With a Paid Plan','Billed Separately','Set Up')) and not vis('#auConn')); shot('0 One row open','#auPlat')
    # Codex isn't there, then it is
    card('ChatGPT'); ok('one row at a time',pg.locator('.airow[open]').count()==1); ok('the connection is its own',pg.text_content('#auConn summary > b')=='Set Up ChatGPT' and pg.text_content('#auConnPill')=='Your Plan'); ok('four steps, with commands',pg.locator('#aiSteps li').count()==4 and 'npm install -g @openai/codex' in txt('#aiSteps'))
    pg.click('#aiSteps [data-copy] >> nth=0'); w(200); ok('Copy',pg.evaluate("navigator.clipboard.readText()")=='npm install -g @openai/codex')
    ok('not found yet',wait(lambda:'Not found' in txt('#aiCliState')) and pg.is_disabled('#aiCli .ai-test')); shot('2 ChatGPT setup steps','#auPlat')
    plan(planType='free',primary=W(34,43200,12)); shutil.copy(HERE+'/bin/codex',E+'bin/codex'); pg.click('#aiCheck'); ok('Check Again finds it, with no restart',wait(lambda:'Signed in' in txt('#aiCliState')))
    ok('once connected the steps fold away',not vis('#aiSteps') and vis('#aiStepsBtn')); pg.click('#aiStepsBtn'); ok('and come back',vis('#aiSteps')); pg.click('#aiStepsBtn')
    # a free account's monthly limit, without a question to the AI
    ok('the monthly limit',wait(lambda:list(bars())==['month']) and bars()['month']['pct']==34 and 'exec' not in open(E+'codex.log').read())
    api('/api/config',{'ai':{'platform':'chatgpt'}}); ok('the bot says it beside the plan',wait(lambda:any(m['t']=='usage' and m.get('plan')=='Free 34%/month' and 'h5' not in m and 'wk' not in m for m in got)))
    w(500); sub(3); r=txt('.urow[data-p=chatgpt]'); ok('Monthly Limit, in place of the other two','Monthly Limit' in r and '34% used' in r and '5-Hour' not in r)
    plan(planType='plus',primary=W(21,300,.1),secondary=W(34,10080,3)); pg.click('.urow[data-p=chatgpt] summary'); pg.click('.urow[data-p=chatgpt] [data-check]'); ok('on a paid plan: 5-hour and weekly, and the monthly one goes',wait(lambda:sorted(bars())==['five_hour','seven_day']))
    w(600); r=txt('.urow[data-p=chatgpt]'); ok('both shown','5-Hour Limit' in r and '21% used' in r and '34% used' in r and 'Monthly' not in r); ok('Details stay open',vis('.urow[data-p=chatgpt] .utok')); pg.click('.urow[data-p=chatgpt] summary')
    api('/api/config',{'ai':{'platform':'claude'}}); w(600)
    # a key that's someone else's: held on the page, and by the bridge
    sub(0); card('Gemini'); ok('its own steps',pg.text_content('#auConnPill')=='Free' and 'aistudio.google.com/api-keys' in txt('#aiSteps')); n=len(asked); saves=[]; pg.on('request',lambda q: '/api/ai/key' in q.url and saves.append(q.url))
    pg.fill('#aiKey',KEYS['oa']); pg.click('#aiKeySave'); w(500); ok('said plainly',head()=='This Looks Like an OpenAI Key, Not a Gemini One'); print('    ',note().replace('\n',' | '))
    ok('nothing saved or sent',not saves and len(asked)==n and not state()['info']['gemini']['key'] and not state()['info']['chatgpt']['key']); shot('3 Wrong key','#auPlat')
    r=api('/api/ai/key',{'platform':'gemini','key':KEYS['oa']}); ok('the bridge holds it too, without repeating it',r.get('looks')=='chatgpt' and KEYS['oa'] not in json.dumps(r) and not state()['info']['gemini']['key'])
    ok("Anthropic's isn't taken for OpenAI's",api('/api/ai/key',{'platform':'chatgpt','key':'sk-ant-api03-abcdefgh'}).get('looks')=='claude')
    pg.click('#aiNote button:has-text("Cancel")'); w(200); ok('Cancel clears it',pg.input_value('#aiKey')=='' and not note())
    pg.fill('#aiKey',KEYS['oa']); pg.click('#aiKeySave'); w(300); pg.click('#aiNote button:has-text("Move It to ChatGPT")'); w(2000); s=state()
    ok('Move It',s['info']['chatgpt']['key'] and s['chatgpt']['via']=='api' and s['chatgpt']['model']=='gpt-5-mini' and not s['info']['gemini']['key'] and pg.text_content('#auConn summary > b')=='Set Up ChatGPT' and s['platform']=='claude')
    # testing
    pg.click('#aiApi .ai-test'); ok('ChatGPT answers',wait(lambda:'ChatGPT Answered in' in note())); print('    ',note().replace('\n',' | ')); ok('who replied, and with what','OpenAI’s service replied, using gpt-5-mini' in note()); w(700)
    ok('the card remembers','tested today' in about('chatgpt'))
    card('Gemini'); pg.fill('#aiKey','AIza'+'WrongKey12345'); pg.click('#aiKeySave'); w(1500); pg.click('#aiApi .ai-test'); ok('a refused key',wait(lambda:'✕' in note()) and head()=='✕ Gemini Refused the Key' and 'aistudio.google.com/api-keys' in note())
    w(600); ok('not tested then','tested' not in about('gemini'))
    pg.fill('#aiKey',KEYS['gem']); pg.click('#aiKeySave'); w(1800); ok('a new key takes the old note away',not note()); tst=lambda h:(pg.click('#aiApi .ai-test'),wait(lambda:'✕' in note() or '✓' in note(),15),h in head())[2]
    n=len(asked); mode['busy']=2; ok('busy: tried twice',tst('✕ Gemini Is Busy') and len(asked)==n+2); w(500); mode['drop']=2; ok('not reached',tst('✕ Couldn’t Reach Gemini')); w(500); mode['busy']=1; ok('busy once: it still answers',tst('✓ Gemini Answered in')); w(700); shot('1 Gemini setup and Test Connection','#auPlat')
    r=api('/api/ai/key',{'platform':'grok','key':KEYS['oa'],'anyway':True}); ok('Save It Here Anyway',r.get('ok') and state()['info']['grok']['key']); api('/api/ai/key',{'platform':'grok','key':''})
    card('Grok'); w(400); ok('Show Steps for another',pg.text_content('#auConn summary > b')=='Set Up Grok' and vis('#aiSteps') and state()['platform']=='claude')
    # counting
    g=api('/api/usage')['gemini']; ok('only what it answered is counted',g['asks']=={'hour':1,'week':1} and g['day']['asks']==1 and g['day']['limit']==0)
    for _ in range(3): api('/api/ai/test',{'platform':'gemini'})
    sub(3); w(800); r=txt('.urow[data-p=gemini]'); ok('asks, estimated','Last Hour' in r and '4 asks' in r and 'Estimated.' in r and 'Today' not in r); ok('no Local AI line while it is off',pg.locator('.urow').count()==4)
    ok('Grok is not set up','Not Set Up' in txt('.urow[data-p=grok]')); pg.fill('#uGemDay','50'); pg.press('#uGemDay','Tab'); w(900); r=txt('.urow[data-p=gemini]'); ok('a daily bar once the limit is typed','about 8% used' in r and '4 of your 50 requests' in r); shot('4 Usage','#auUse')
    f=json.load(open(E+'deskbot_usage.json')); ok('only times are kept',len(f['gemini']['asks'])==4 and all(isinstance(x,int) for x in f['gemini']['asks']) and 'Hello' not in json.dumps(f))
    pg.fill('#uGemDay',''); pg.press('#uGemDay','Tab'); w(700); ok('and goes again','Today' not in txt('.urow[data-p=gemini]')); pg.click('.urow[data-p=grok] a'); w(700); ok('Set It Up goes there',pg.text_content('#auConn summary > b')=='Set Up Grok' and vis('#auConn'))
    # Remove Key
    card('Gemini'); pg.click('#aiKeyDel'); w(900); ok('Remove Key',not state()['info']['gemini']['key'] and 'Needs an API key' in about('gemini') and 'Not Set Up' in txt('.airow[data-p=gemini] > summary'))
    l=log(); ok('no key in the log',not any(k in l for k in ('OpenTestKey','GemTestKey','WrongKey'))); print('page errors:',er); ok('no page errors',not er); b.close()
