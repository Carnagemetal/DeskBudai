# 0.10.0's fixes: each AI answers for itself (Try It, its name, whose answer was whose), an API that can't be reached or is busy,
# a model chosen when a key is saved, the Usage page, closing Compare, and the Notes and Integrations tabs.
from helpers import ok, client,ai_row
import json,urllib.request,urllib.error,time,threading,http.server,os,socket
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'; asked=[]; mode={'drop':0,'busy':0}
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def send(s,o,c=200): s.send_response(c); s.end_headers(); s.wfile.write(json.dumps(o).encode())
    def do_POST(s):
        b=json.loads(s.rfile.read(int(s.headers['Content-Length']))); asked.append((s.path,b))
        if mode['drop']: mode['drop']-=1; s.connection.shutdown(socket.SHUT_RDWR); s.close_connection=True; return
        if mode['busy']: mode['busy']-=1; return s.send([{'error':{'code':503,'message':'This model is currently experiencing high demand.'}}],503)
        s.send({'choices':[{'message':{'content':'Hello from '+('Gemini' if '/gem/' in s.path else 'ChatGPT')}}],'usage':{'prompt_tokens':12,'completion_tokens':3}})
    def do_GET(s):
        if s.headers.get('Authorization')=='Bearer badkey12345': return s.send([{'error':{'code':400,'message':'API key not valid.'}}],400)
        s.send({'data':[{'id':i} for i in (['models/gemini-3-flash','models/gemini-3.5-flash','models/gemini-3.5-flash-lite','models/gemini-3-pro'] if '/gem/' in s.path else ['gpt-5','gpt-5-mini'])]})
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9914),T).serve_forever,daemon=True).start()
api=client(B)
log=lambda: open('/tmp/e2e/bridge.log',errors='replace').read()
api('/api/config',{'claude':{'backend':'cli'},'ai':{'platform':'claude','chatgpt':{'via':'api'}}})
# a model with the key
r=api('/api/ai/key',{'platform':'gemini','key':'badkey12345'}); ok('a key that is refused is saved, and says why there is no model',r.get('ok') and r['model']=='' and 'not valid' in r['why'])
r=api('/api/ai/model',{'platform':'gemini'}); ok('asking again says it too','not valid' in json.dumps(r) and not r.get('ok'))
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':800},locale='en-GB',device_scale_factor=2); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout; vis=pg.is_visible; tab=lambda s:(pg.evaluate('s => { if (s === `calendar`) subTab(s, 0); showSection(s) }',s) if s in ('appearance','calendar','notes','nfc') else pg.click(f'nav button[data-s={s}]'),w(500)); sub=lambda s,n:(pg.evaluate('([s, n]) => { subTab(s, n); showSection(s) }',[s,n]) if s in ('appearance','calendar','notes','nfc','bots','voice') else pg.click(f'#subs-{s} button >> nth={n}'),w(500))
    shot=lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS']+'/'+n+'.png')
    pg.goto(B); w(2000); state=lambda: api('/api/state')
    # Gemini: a key but no model. Pressing its card says why, then works once the key does
    tab('aiusage'); card=lambda n: ai_row(pg,n); usual=lambda n:(card(n).locator('button',has_text='Make Usual').click(),w(900)); r=card('Gemini'); ok('it says what is missing','Needs a Model' in r.inner_text()); r.locator('button',has_text='Choose a Model').click(); w(900); ok('says why on the page','not valid' in pg.inner_text('#aiErr')); ok('and Claude goes on answering',state()['ai']['platform']=='claude')
    ai_row(pg,'Gemini',True); pg.fill('#aiKey','gemkey12345'); pg.click('#aiKeySave'); w(1500); s=state(); ok('a model is chosen with the key',s['ai']['gemini']['model']=='gemini-3.5-flash' and s['ai']['platform']=='claude')
    tab('home'); tab('aiusage'); usual('Gemini'); ok('one press and it stays',state()['ai']['platform']=='gemini'); tab('home'); tab('aiusage'); ok('after going away too','Your Usual AI' in pg.inner_text('.airow[data-p=gemini] > summary') and pg.locator('.airow[open]').count()==0); usual('Claude')
    # Try It asks the one that's chosen there, and it's told who it is
    api('/api/ai/key',{'platform':'chatgpt','key':'oakey123456'}); w(900); sub('aiusage',1)
    for n,path,maker,model in (('ChatGPT','/oa/','OpenAI','gpt-5-mini'),('Gemini','/gem/','Google','gemini-3.5-flash')):
        pg.click(f'#aiWhose button:has-text("{n}")'); w(300); ok(n+' on the banner',pg.inner_text('#auModelPill')==model); pg.click('#aiTest'); w(1200); out=pg.inner_text('#aiTestOut'); sys=asked[-1][1]['messages'][0]['content']
        ok('Try It asks '+n,'Hello from '+n in out and '('+n+',' in out and path in asked[-1][0]); ok(n+' knows who it is',f'you: {n}, made by {maker}' in sys and model in sys and 'Claude' not in sys)
    shot('model'); ok('the usual AI is as it was',state()['ai']['platform']=='claude')
    # not reached, and busy
    test=lambda: api('/api/ai/test',{'platform':'gemini'})
    n=len(asked); mode['drop']=1; ok('dropped once: tried again','Hello from Gemini' in json.dumps(test()) and len(asked)==n+2)
    mode['drop']=2; e=json.dumps(test()); ok('dropped twice: said plainly',"couldn't reach Gemini" in e and 'http' not in e and mode['drop']==0); print('    ',e)
    ok('the cause is in the log, without the address',"Gemini couldn't be reached: " in log() and '9914' not in log()); print('    ',[l for l in log().splitlines() if "couldn't be reached" in l][-1][-160:])
    mode['busy']=1; ok('busy once: tried again','Hello from Gemini' in json.dumps(test())); mode['busy']=2; e=json.dumps(test()); ok('busy twice: said plainly','Gemini is very busy' in e); ok('no key in the log','gemkey' not in log())
    # Usage
    sub('aiusage',3); ok('usage cards',pg.locator('#usageCards .ucard').count()==4 and 'not defined' not in pg.inner_text('#usageCards')); shot('usage')
    # Compare: the cross, a click outside, Escape, and in larger text
    for z in ('1','1.25'):
        pg.evaluate("z=>document.documentElement.style.setProperty('--z',z)",z); w(200); up=lambda: pg.locator('dialog.vw-cmp').count()==1
        pg.click('.vw-mode .vw-link'); w(300); r=pg.evaluate("()=>{const f=(q)=>{const r=document.querySelector(q).getBoundingClientRect();return r.top>=0&&r.bottom<=innerHeight&&r.right<=innerWidth};return f('.vw-cmp .vw-x')&&f('.vw-cmp .toolbar button')}"); ok('both ways to close are in view at '+z,up() and r); shot('compare'+z)
        pg.click('.vw-cmp .vw-x'); w(200); ok('the cross',not up()); pg.click('.vw-mode .vw-link'); w(200); pg.click('.vw-cmp h2'); w(100); ok('a click inside keeps it',up()); pg.mouse.click(6,400); w(200); ok('a click outside closes it',not up())
        pg.click('.vw-mode .vw-link'); w(200); pg.keyboard.press('Escape'); w(200); ok('Escape',not up())
    pg.evaluate("document.documentElement.style.setProperty('--z','1')")
    # Notes: the tab is everything, and each kind has its page
    tab('notes'); ok('one for each kind',pg.locator('#lv3-notes button').all_inner_texts()==['Everything','Lists','Notes','Stickies']); news=lambda: [i for i in ('nL','nN','nS') if vis('#'+i)]; ok('everything first',news()==['nL','nN','nS'])
    sub('notes',2); ok('none yet',pg.inner_text('#s-notes h1')=='Stickies' and 'New Sticky' in pg.inner_text('#nNone') and news()==['nS']); shot('stickies-none')
    pg.click('#nS'); w(500); sub('notes',0); pg.click('#nL'); w(500); ok('made on its own page',pg.locator('#nList .ls').count()==1 and pg.inner_text('#s-notes h1')=='Lists' and news()==['nL'] and pg.get_attribute('#lv3-notes button >> nth=1','aria-pressed')=='true'); shot('lists')
    sub('notes',1); ok('no notes',pg.locator('#nList .ls').count()==0 and vis('#nNone')); pg.click('#lv3-notes button >> nth=0'); w(500); ok('Everything brings it all back',pg.locator('#nList .ls').count()==2 and pg.inner_text('#s-notes h1')=='Notes and Lists' and pg.get_attribute('nav [data-e="notes:-1"]','aria-current')=='true'); shot('notes')
    pg.click('nav button[data-s=organiser]'); w(500); ok('and then folds',not vis('nav [data-e="notes:-1"]')); tab('home'); tab('notes'); ok('everything from elsewhere',pg.locator('#nList .ls').count()==2)
    # Integrations
    tab('integrations'); ok('no Everything',pg.locator('#subs-integrations button').all_inner_texts()==['Everyday','Music and Creative','Calls and Work','Home and Network'] and vis('#ig1') and vis('#ig3'))
    sub('integrations',2); ok('one group',vis('#ig3') and not vis('#ig1')); tab('integrations'); ok('the tab shows them all',vis('#ig1') and vis('#ig3') and vis('#subs-integrations button >> nth=0')); shot('integrations')
    pg.click('#s-integrations .igchip[data-v=ig2]'); w(300); ok('the chips move the panel',pg.get_attribute('#subs-integrations button >> nth=1','aria-current')=='true')
    pg.click('#ig2 .btn:text-is("Set Up") >> nth=0'); w(500); opened=vis('#igBack'); tab('integrations'); ok('and it leaves an open one',opened and not vis('#igBack') and vis('#ig1'))
    print('page errors:',er); ok('no page errors',not er); b.close()
