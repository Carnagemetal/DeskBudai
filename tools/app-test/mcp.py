# Claude's way to the bot (MCP): tools/app-test/run.sh mcp.py   (SHOTS=dir saves pictures)
from helpers import ok
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,subprocess,os,pathlib
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'
EXE=str(pathlib.Path(__file__).resolve().parents[2]/'target/app-test/release/deskbot-bridge'); HOME='/tmp/e2e'
def api(p,b=None,h={}):
    r=urllib.request.Request(B+p,b if isinstance(b,bytes) else json.dumps(b).encode() if b is not None else None,{'Content-Type':'application/json','X-Deskbot':'1',**h})
    try: return json.load(urllib.request.urlopen(r,timeout=20))
    except urllib.error.HTTPError as e: return json.load(e)
got=[]; VER=api("/api/state")["bridge_version"]
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":VER,"glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
# (the folder is given, so it works from anywhere, as when Claude starts it)
mcp=subprocess.Popen([EXE,'mcp',HOME],stdin=subprocess.PIPE,stdout=subprocess.PIPE,cwd='/',env={})
n=0
def rpc(method,params=None):
    global n; n+=1
    mcp.stdin.write((json.dumps({"jsonrpc":"2.0","id":n,"method":method,"params":params or {}})+'\n').encode()); mcp.stdin.flush()
    return json.loads(mcp.stdout.readline())
def tool(name,**a):
    r=rpc('tools/call',{"name":name,"arguments":a})['result']; time.sleep(.4); return r['isError'],r['content'][0]['text']
ok('starts',rpc('initialize',{"protocolVersion":"2025-06-18"})['result']['serverInfo']['name']=='deskbudai')
ok('four tools',len(rpc('tools/list')['result']['tools'])==4)
e,t=tool('show_message',text='hi'); ok('off to start with',e and 'switched off' in t)
ok('unsigned call refused','error' in api('/api/mcp',{"tool":"say","args":{"text":"x"}}))
api('/api/mcp/on',{'on':True}); ok('on',api('/api/state')['mcp']['on'])
ok('still refused unsigned','error' in api('/api/mcp',{"tool":"show_message","args":{"text":"x"}},{'x-deskbot-mcp':'0'*64}))
k=len(got); e,t=tool('show_message',text='Hello from Claude'); ok('message on the bot: '+t,not e and any(m.get('text')=='Hello from Claude' for m in got[k:]))
k=len(got); e,t=tool('show_face',mood='love'); ok('face',not e and any(m.get('t')=='mood' and m.get('mood')==6 for m in got[k:]))
e,t=tool('show_face',mood='nope'); ok('unknown face refused',e)
k=len(got); e,t=tool('task_finished',summary='Tests pass',speak=True); time.sleep(1.5)
ok('finished: '+t,not e and any('Claude has finished: Tests pass'==m.get('text') for m in got[k:]) and any(m.get('t')=='beep' for m in got[k:]))
ok('spoken',any(m.get('t')=='say' for m in got[k:]))
ok('never a reply (which would listen)',not any(m.get('t')=='reply' for m in got))
e,t=tool('say',text='x',bot='garage'); ok('unknown bot: '+t,e)
api('/api/meeting',{'on':True}); time.sleep(.5); k=len(got)
e,t=tool('say',text='Secret meeting words'); ok('held in a meeting: '+t,not e and 'Kept' in t and not any(m.get('t')=='say' for m in got[k:]))
api('/api/meeting',{'on':False}); time.sleep(.5)
ok('history of the log has no words','Secret meeting' not in open(HOME+'/bridge.log').read())
many=[tool('show_face',mood='wink')[1] for _ in range(20)]; ok('limited',any('too many' in x for x in many))
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':900},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e.stack or e)))
    pg.goto(B); pg.wait_for_timeout(2500)
    pg.evaluate("subTab('connect', 2); showSection('connect')"); pg.wait_for_timeout(800)
    T=lambda: pg.inner_text('#inMcp'); w=pg.wait_for_timeout; card=lambda n: pg.locator('#inMcp .card',has=pg.locator('h2',has_text=n))
    def until(f,s=12):
        end=time.time()+s
        while time.time()<end:
            if f(): return True
            w(150)
        return False
    def shot(n):
        if os.environ.get('SHOTS'):
            for m in ('light','dark'): pg.evaluate("m=>document.documentElement.dataset.mode=m",m); w(300); pg.screenshot(path=os.environ['SHOTS']+f'/{n} ({m}).png',full_page=True)
    CC=HOME+'/.claude.json'; APPS=['/tmp/stand/local/Claude-Data/Claude_abc/claude_desktop_config.json','/tmp/stand/roaming/Claude/claude_desktop_config.json']; J=lambda f: json.load(open(f)); mine={'command':EXE,'args':['mcp',HOME]}
    json.dump({'projects':{'x':1},'mcpServers':{'files':{'command':'npx'}}},open(CC,'w')); open(APPS[1],'w').write('\ufeff{"theme":"dark","mcpServers":{"files":{"command":"npx"}}}'); before=open(APPS[1]).read()
    pg.reload(); w(2000); pg.evaluate("subTab('connect', 2); showSection('connect')"); w(600)
    ok('neither to begin with',pg.is_checked('#mcOn') and T().count('Not Added')==2)
    card('Claude Code').get_by_role('button',name='Do It Myself').click(); w(200); ok('by hand: how to add and to take out','claude mcp add --scope user deskbudai' in card('Claude Code').inner_text() and 'claude mcp remove deskbudai --scope user' in card('Claude Code').inner_text()); card('Claude App').get_by_role('button',name='Do It Myself').click(); w(200); shot('2 By Hand'); [card(n).get_by_role('button',name='Hide the Steps').click() for n in ('Claude Code','Claude App')]
    card('Claude Code').get_by_role('button',name='Add It for Me').click(); ok('into Claude Code',until(lambda:'Any Claude Code window' in card('Claude Code').inner_text())); d=J(CC); ok('and nothing else touched',{k:d['mcpServers']['deskbudai'][k] for k in mine}==mine and d['mcpServers']['files']=={'command':'npx'} and d['projects']=={'x':1})
    card('Claude App').get_by_role('button',name='Add It for Me').click(); ok('into the Claude app',until(lambda:'Now quit Claude' in card('Claude App').inner_text())); ok('in every place it may look, the rest as it was',all(J(f)['mcpServers']['deskbudai']==mine for f in APPS) and J(APPS[1])['theme']=='dark' and J(APPS[1])['mcpServers']['files']=={'command':'npx'}); ok('a copy of what was there',open(APPS[1].replace('.json','.json.before-deskbudai')).read()==before); shot('1 Claude Control')
    w(500); time.sleep(61) # (the limit above has to pass)
    k=len(got); card('Claude Code').get_by_role('button',name='Test It').click(); ok('Test It shows it on the bot',until(lambda:'It Works' in card('Claude Code').inner_text(),25) and any(m.get('text')=='Claude can reach me' for m in got[k:])); ok('a test is not a use',api('/api/state')['mcp']['in']['code']['used'] is None)
    rpc('initialize',{"protocolVersion":"2025-06-18","clientInfo":{"name":"claude-code"}}); tool('show_face',mood='wink'); ok('last used, and by which',api('/api/state')['mcp']['in']['code']['used'] and not api('/api/state')['mcp']['in']['app']['used'])
    d=J(CC); d['mcpServers']['deskbudai']['command']='C:/old/deskbot-bridge.exe'; json.dump(d,open(CC,'w')); pg.reload(); w(2000); pg.evaluate("subTab('connect', 2); showSection('connect')"); w(500); ok('one that points elsewhere is noticed','Needs Adding Again' in card('Claude Code').inner_text()); card('Claude Code').get_by_role('button',name='Add It Again').click(); ok('and put right',until(lambda:J(CC)['mcpServers']['deskbudai']['command']==EXE))
    was=open(APPS[0]).read(); open(APPS[0],'w').write('{"a": 1,,}'); r=api('/api/mcp/set',{'op':'remove','who':'app'}); ok('a file with a mistake in it: nothing is changed','mistake' in r.get('error','') and open(APPS[0]).read()=='{"a": 1,,}' and 'deskbudai' in J(APPS[1])['mcpServers']); open(APPS[0],'w').write(was)
    until(lambda:card('Claude App').get_by_role('button',name='Remove from').is_enabled()); card('Claude App').get_by_role('button',name='Remove from').click(); ok('out of the Claude app',until(lambda:not any('deskbudai' in J(f)['mcpServers'] for f in APPS)) and J(APPS[1])['mcpServers']=={'files':{'command':'npx'}})
    until(lambda:'Removed' in card('Claude App').inner_text()); pg.get_by_role('button',name='Remove from Both').click(); ok('Remove from Both',until(lambda:'All Undone' in T()) and J(CC)=={'projects':{'x':1},'mcpServers':{'files':{'command':'npx'}}})
    ok('and it is off, its key gone',not api('/api/state')['mcp']['on'] and not os.path.exists(HOME+'/deskbot_mcp.json')); ok('nothing is added while it is off','error' in api('/api/mcp/set',{'op':'add','who':'code'}) and 'error' in api('/api/mcp/set',{'op':'add','who':'app'}) and 'error' in api('/api/mcp/set',{'op':'x','who':'y'}))
    pg.set_viewport_size({'width':480,'height':900}); w(400); ok('narrow: nothing sticks out',pg.evaluate("[...document.querySelectorAll('#inMcp .card')].every(e=>e.scrollWidth<=e.clientWidth+1)"))
    ok('no page errors '+str(er),not er); b.close()
e,t=tool('show_message',text='hi'); ok('off again',e)
mcp.stdin.close(); ok('stops when Claude does',mcp.wait(5)==0)
