# Gemini as the AI, Codex's hooks and Set Up, and GitHub celebrations: the bridge, a pretend bot and the app page.
from helpers import ok, client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,subprocess,http.server,os
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; EXE=__file__.rsplit('/tools/',1)[0]+'/target/app-test/release/deskbot-bridge'; HOME='/tmp/e2e'
gh={'branches':[('main','a1')],'pulls':[(1,'Old one')],'releases':[]}; asked=[]
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def send(s,o,c=200): s.send_response(c); s.end_headers(); s.wfile.write(json.dumps(o).encode())
    def do_POST(s):
        b=json.loads(s.rfile.read(int(s.headers['Content-Length']))); asked.append((s.path,b))
        if s.headers.get('Authorization')!='Bearer gemkey123': return s.send([{'error':{'code':400,'message':'API key not valid.'}}],400)
        s.send({'choices':[{'message':{'content':'Hello from Gemini'}}],'usage':{'prompt_tokens':12,'completion_tokens':3}})
    def do_GET(s):
        p=s.path
        if p=='/gem/models': return s.send({'data':[{'id':'models/gemini-3-flash'},{'id':'models/gemini-embedding-001'},{'id':'models/gemini-3-pro'}]})
        if '/branches' in p: return s.send([{'name':n,'commit':{'sha':x}} for n,x in gh['branches']])
        if '/pulls' in p: return s.send([{'number':n,'title':t,'merged_at':'2026-12-23T10:00:00Z'} for n,t in gh['pulls']]+[{'number':99,'title':'Closed only','merged_at':None}])
        if '/releases' in p: return s.send([{'id':n,'name':t,'tag_name':'v'+t,'draft':d} for n,t,d in gh['releases']])
        s.send({'login':'someone'})
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9914),T).serve_forever,daemon=True).start()
api=client(B)
got=[]; ws=[None,None]
async def bot():
    ws[1]=asyncio.get_running_loop(); w=ws[0]=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.8.3","ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
say=lambda m: asyncio.run_coroutine_threadsafe(ws[0].send(json.dumps(m)),ws[1]).result()
def last(t): return next((m for m in reversed(got) if m['t']==t),None)
def wait(f,s=9):
    e=time.time()+s
    while time.time()<e:
        if f(): return True
        time.sleep(.1)
    return False
def hook(ev,env={},**k):
    p=subprocess.Popen([EXE,'hook','codex'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,env={**os.environ,**env}); p.stdin.write(json.dumps({'session_id':'c1','cwd':'C:\\x\\website','hook_event_name':ev,**k})); p.stdin.close(); return p
# Gemini
api('/api/ai/key',{'platform':'gemini','key':'wrong'}); api('/api/config',{'ai':{'platform':'gemini','gemini':{'model':'gemini-3-flash','effort':'minimal'}}}); time.sleep(.5)
ok('a wrong key is said plainly','API key not valid' in json.dumps(api('/api/ai/test',{}))); api('/api/ai/key',{'platform':'gemini','key':'gemkey123'})
ok('the models that chat',api('/api/ai/models',{'platform':'gemini','via':'api'}).get('models')==['gemini-3-flash','gemini-3-pro'])
r=api('/api/ai/test',{}); ok('an answer','Hello from Gemini' in json.dumps(r)); ok('model and effort sent',asked[-1][1]['model']=='gemini-3-flash' and asked[-1][1]['reasoning_effort']=='minimal')
u=api('/api/usage')['gemini']; ok('on the Usage page',u['ready'] and u['via']=='api' and u['tokens']['hour']['in']>=12); ok('no plan offered','plan can' in json.dumps(api('/api/config',{'ai':{'gemini':{'via':'cli'}}})) or "can't be used" in json.dumps(api('/api/config',{'ai':{'gemini':{'via':'cli'}}})))
ok('the key stays out of the app','gemkey123' not in json.dumps(api('/api/state')))
# Set Up
os.makedirs(HOME+'/.codex',exist_ok=True); os.makedirs(HOME+'/.claude',exist_ok=True); F=HOME+'/.claude/settings.json'; mine={'model':'opus','hooks':{'Stop':[{'hooks':[{'type':'command','command':'say done'}]}]}}
json.dump(mine,open(F,'w')); ok('set up',api('/api/ai/hooks',{'tool':'claude','on':True})=={'ok':True} and api('/api/ai/hooks',{'tool':'codex','on':True})=={'ok':True})
c=json.load(open(F)); x=json.load(open(HOME+'/.codex/hooks.json')); ok('theirs stay',c['model']=='opus' and c['hooks']['Stop'][0]==mine['hooks']['Stop'][0] and len(c['hooks']['Stop'])==2)
cmd=x['hooks']['PermissionRequest'][0]['hooks'][0]; ok('Codex asks as Codex',cmd['command'].endswith('deskbot-bridge hook codex') and cmd['timeout']==150); t=api('/api/state')['permit']['tools']; ok('shown as set up',t['claude']['set'] and t['codex']['set'])
ok('a copy is kept',json.load(open(HOME+'/.claude/settings.json.before-deskbudai'))==mine); api('/api/ai/hooks',{'tool':'claude','on':False}); ok('out again',json.load(open(F))==mine)
open(F,'w').write('{ // mine\n}'); ok('an odd file is left alone','othing' in json.dumps(api('/api/ai/hooks',{'tool':'claude','on':True})) and open(F).read()=='{ // mine\n}'); json.dump(mine,open(F,'w'))
# Codex at work, while another AI is chosen
hook('UserPromptSubmit').wait(); ok('Codex on Active sessions',wait(lambda:any(s['name']=='Codex: website' and s['state']=='working' for s in last('cc')['sessions'])))
p=hook('PermissionRequest',tool_name='Bash',tool_input={'command':'npm test','description':'x'}); ok('its question',wait(lambda:(last('permit') or {}).get('on'))); q=last('permit'); ok('in its own name',q['ai']=='Codex' and q['text']=='npm test' and q['who']=='website')
say({'t':'permit','id':q['id'],'a':'allow'}); ok('allowed',json.loads(p.stdout.read())['hookSpecificOutput']['decision']=={'behavior':'allow'})
n=len(got); hook('UserPromptSubmit',{'DESKBUDAI_OWN':'1'},session_id='own',cwd='/x/own').wait(); time.sleep(.6); ok("the bot's own questions aren't sessions",not any('own' in json.dumps(m) for m in got[n:] if m['t']=='cc'))
hook('Stop').wait(); ok('done',wait(lambda:any(s['state']=='done' for s in last('cc')['sessions'])))
# GitHub
time.sleep(9); api('/api/integrations/key',{'id':'github_token','value':'ghtoken123'}); api('/api/config',{'github':{'repo':'me/thing'}}); time.sleep(6)
parties=lambda: sum(m['t']=='party' for m in got); toast=lambda s: any(m['t']=='toast' and s in m.get('text','') for m in got)
ok('nothing to begin with',parties()==0 and not toast('Old one')); gh['branches']=[('main','a1'),('idea','b2')]; ok('pushed',wait(lambda:toast('New work on idea'),12) and parties()==1 and last('party')['s']==1)
gh['branches']=[('main','a1'),('idea','b3')]; time.sleep(9); ok('one at a time',parties()==1)
gh['pulls'].append((2,'Notes tab')); gh['branches'][0]=('main','c4'); ok('merged',wait(lambda:toast('Merged: Notes tab'),12) and parties()==2 and last('party')['s']==0); time.sleep(8)
gh['releases']=[(5,'0.9.0',True)]; time.sleep(5); ok('a draft is no news',parties()==2); gh['releases']=[(5,'0.9.0',False)]; ok('released',wait(lambda:toast('0.9.0 is released'),12) and parties()==3 and last('party')['s']==2)
api('/api/config',{'github':{'celebrate':False}}); time.sleep(8); gh['pulls'].append((3,'Quiet one')); time.sleep(6); ok('switched off',parties()==3)
with sync_playwright() as pw:
    b=pw.chromium.launch(); pg=b.new_page(viewport={'width':1200,'height':1000},device_scale_factor=2); errs=[]; pg.on('pageerror',lambda e:errs.append(str(e))); pg.goto(B); time.sleep(2)
    pg.evaluate("showSection('ai')"); time.sleep(1.5); ok('five AIs',pg.locator('.airow').count()==5); pg.screenshot(path='/tmp/e2e/ai.png')
    pg.evaluate("showSection('integrations')"); time.sleep(1.5)
    for g,i in (('ig3','inPermit'),): pg.evaluate("([g,i])=>{let e=document.getElementById(i);e.open=true;while(e=e.parentElement)if(e.tagName=='DETAILS')e.open=true}",[g,i])
    time.sleep(.5); print(pg.inner_text('#pmState'),'|',pg.inner_text('#pmHow_claude'),'|',pg.inner_text('#pmHow_codex')); pg.locator('#inPermit').screenshot(path='/tmp/e2e/permit.png')
    pg.click('#pm_claude'); ok('Set Up button',wait(lambda:pg.inner_text('#pm_claude')=='Remove',4))
    pg.evaluate("()=>{let e=document.getElementById('inGithub');e.open=true;while(e=e.parentElement)if(e.tagName=='DETAILS')e.open=true}"); time.sleep(.5); pg.locator('#inGithub').screenshot(path='/tmp/e2e/github.png')
    pg.evaluate("renderParty()"); ok('sounds for each',pg.locator('#pt_released').count()==1)
    pg.evaluate("showSection('usage')"); time.sleep(1); ok('usage cards',pg.locator('#usageCards .ucard').count()==4)
    pg.evaluate("guideTab='gemini'; showSection('setup'); renderGuide()"); ok('guide','AI Studio' in pg.inner_text('#guide')); print('page errors:',errs); b.close()
