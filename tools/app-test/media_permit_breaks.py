# Now Playing from any app, Allow or Deny for Claude Code, and break reminders: the bridge, a pretend bot and the app page.
from helpers import ok, client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,subprocess,base64,http.server,io
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; M='/tmp/stand/media'; EXE=__file__.rsplit('/tools/',1)[0]+'/target/app-test/release/deskbot-bridge'
api=client(B)
got=[]; art=[]; ws=[None,None]
async def bot():
    ws[1]=asyncio.get_running_loop(); w=ws[0]=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.8.3","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
        else: art.append(m)
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
say=lambda m: asyncio.run_coroutine_threadsafe(ws[0].send(json.dumps(m)),ws[1]).result()
def last(t): return next((m for m in reversed(got) if m['t']==t),None)
def wait(f,s=9):
    e=time.time()+s
    while time.time()<e:
        if f(): return True
        time.sleep(.1)
    return False
vl=[]; tvc=[]; jf={'paused':False}
class T(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def do_POST(s): tvc.append(s.path); s.send_response(204); s.end_headers()
    def do_GET(s):
        j=s.headers.get('Authorization','').startswith('MediaBrowser Token="jfkey12345"'); x=s.headers.get('X-Plex-Token')=='pxtoken123'; p=s.path; o=None
        if p.startswith('/player/'): tvc.append(p+' '+str(s.headers.get('X-Plex-Target-Client-Identifier'))); s.send_response(404); s.end_headers(); return
        s.send_response(200 if j or x else 401); s.end_headers()
        if j and p.startswith('/Sessions'): o=[{'Id':'se1','UserName':'Robin','PlayState':{'PositionTicks':10**8},'NowPlayingItem':{'Id':'it1','Name':'Pilot','SeriesName':'A Show','ParentIndexNumber':1,'IndexNumber':2,'RunTimeTicks':10**10}}]
        if j and p=='/Users': o=[{'Name':'Robin'},{'Name':'Sam'}]
        if j and p.startswith('/Items/it1/Images'): s.wfile.write(png)
        if x and p=='/status/sessions': o={'MediaContainer':{'Metadata':[{'type':'movie','title':'Big Film','year':1999,'duration':10**6,'viewOffset':5,'thumb':'/t','User':{'title':'Robin'},'Player':{'machineIdentifier':'tv1','state':'playing'}}]}}
        if x and p=='/accounts': o={'MediaContainer':{'Account':[{'name':''},{'name':'Robin'}]}}
        if o is not None: s.wfile.write(json.dumps(o).encode())
threading.Thread(target=http.server.HTTPServer(('127.0.0.1',9913),T).serve_forever,daemon=True).start()
class V(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def do_GET(s):
        good=s.headers.get('Authorization')=='Basic '+base64.b64encode(b':vlcpw').decode(); vl.append(s.path); s.send_response(200 if good else 401); s.end_headers()
        if good and s.path.startswith('/requests'): s.wfile.write(json.dumps({'state':'playing','time':5,'length':90,'information':{'category':{'meta':{'filename':'holiday.mkv'}}}}).encode())
threading.Thread(target=http.server.HTTPServer(('127.0.0.1',9912),V).serve_forever,daemon=True).start()
png=base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=='); open('/tmp/stand/c.png','wb').write(png)
def media(*l): json.dump(list(l),open(M,'w'))
yt={'app':'Chrome','song':'How Synths Work','artist':'A Channel','playing':True,'pos':60000,'dur':300000,'cover':'/tmp/stand/c.png'}; td={'app':'com.squirrel.TIDAL.TIDAL','song':'Night Drive','artist':'Someone','album':'LP','playing':True,'pos':0,'dur':200000}
def hook(ev,**k): return subprocess.Popen([EXE,'hook'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True),json.dumps({'session_id':'s1','cwd':'/home/x/bridge','hook_event_name':ev,**k})
def ask(cmd='cargo test --release',tool='Bash',**i):
    n=sum(m['t']=='permit' and m['on'] for m in got); p,j=hook('PermissionRequest',tool_name=tool,tool_input=i or {'command':cmd}); p.stdin.write(j); p.stdin.close()
    wait(lambda: sum(m['t']=='permit' and m['on'] for m in got)>n,2); return p,last('permit') if sum(m['t']=='permit' and m['on'] for m in got)>n else None
def out(p,s=5):
    try: p.wait(s); return p.stdout.read(),p.returncode
    except subprocess.TimeoutExpired: return None,None
api('/api/config',{'spotify':{'now_playing':True}})
media(yt); ok('YouTube shows',wait(lambda:(last('np') or {}).get('song')=='How Synths Work')); ok('with its cover',wait(lambda:any(len(a)>80000 for a in art),2))
say({'t':'np_ctl','cmd':'next'}); ok('button goes to that app',wait(lambda:'Chrome next' in open(M+'.log').read() if __import__('os').path.exists(M+'.log') else False,3))
media(td,yt); time.sleep(4); ok('stays with the first',last('np')['song']=='How Synths Work')
api('/api/config',{'media':{'source':'tidal'}}); ok('only the chosen app',wait(lambda:last('np').get('song')=='Night Drive',5) and last('np').get('art')==False)
media(yt); ok('nothing from another app',wait(lambda:last('np')['on']==False,8))
api('/api/config',{'media':{'source':'auto'}}); media()
ok('wrong VLC password','password' in str(api('/api/integrations/key',{'id':'vlc_password','value':'no'}) and api('/api/integrations/test',{'app':'vlc','cmd':'test'})))
api('/api/integrations/key',{'id':'vlc_password','value':'vlcpw'}); ok('VLC',wait(lambda:last('np').get('song')=='holiday.mkv',8)); say({'t':'np_ctl','cmd':'playpause'}); ok('VLC button',wait(lambda:any('pl_pause' in x for x in vl),3))
# Jellyfin and Plex
api('/api/integrations/key',{'id':'vlc_password','value':''}); key=lambda i,v: api('/api/integrations/key',{'id':i,'value':v}); test=lambda a: api('/api/integrations/test',{'app':a})
api('/api/config',{'media':{'jellyfin_url':'127.0.0.1:9913/web/index.html#/home','plex_url':'http://127.0.0.1:9913/'}}); key('jellyfin_key','wrongkey'); ok('wrong Jellyfin key',"key isn't right" in str(test('jellyfin')))
key('jellyfin_key','jfkey12345'); n=len(art); ok('Jellyfin answers',test('jellyfin').get('users')==['Robin','Sam']); ok('Jellyfin shows',wait(lambda:last('np').get('song')=='Pilot') and (last('np')['artist'],last('np')['album'])==('A Show','S1 E2')); ok('its cover',len(art)>n)
say({'t':'np_ctl','cmd':'playpause'}); ok('Jellyfin button',wait(lambda:'/Sessions/se1/Playing/PlayPause' in tvc,3))
api('/api/config',{'media':{'jellyfin_user':'Sam'}}); ok("not someone else's",wait(lambda:last('np')['on']==False,8))
key('plex_token','pxtoken123'); ok('Plex answers',test('plex').get('users')==['Robin']); ok('Plex shows',wait(lambda:last('np').get('song')=='Big Film')); say({'t':'np_ctl','cmd':'playpause'}); ok('Plex button, and says when it cannot',wait(lambda:any(x.startswith('/player/playback/pause') and x.endswith(' tv1') for x in tvc) and any("doesn't take buttons" in str(m.get('text')) for m in got),4))
ok('bad address',"doesn't look right" in str(api('/api/config',{'media':{'plex_url':'ftp://x'}}))); ok('keys stay off the page','jfkey' not in str(api('/api/integrations')) and 'pxtoken' not in str(api('/api/integrations')))
key('plex_token','')
# Claude Code
p,q=ask('rm -rf target && cargo build'); ok('asked, with the whole command',q and q['text']=='rm -rf target && cargo build' and q['who']=='bridge')
say({'t':'permit','id':q['id']+5,'a':'allow'}); time.sleep(.5); ok('a wrong id does nothing',p.poll() is None)
say({'t':'permit','id':q['id'],'a':'allow'}); o,c=out(p); ok('allow',c==0 and json.loads(o)['hookSpecificOutput']=={'hookEventName':'PermissionRequest','decision':{'behavior':'allow'}}); ok('gone from the bot',wait(lambda:last('permit')['on']==False,2))
p,q=ask(); say({'t':'permit','id':q['id'],'a':'deny'}); o,c=out(p); ok('deny',json.loads(o)['hookSpecificOutput']['decision']=={'behavior':'deny'})
p,q=ask(); say({'t':'permit','id':q['id'],'a':'pc'}); ok('on the PC: says nothing',out(p)==('',0))
p,q=ask(); p2,j=hook('PostToolUse',tool_name='Bash'); p2.communicate(j); ok('answered on the PC',out(p)==('',0) and wait(lambda:last('permit')['on']==False,2))
p,q=ask(); p.kill(); ok('hook stopped: card goes',wait(lambda:last('permit')['on']==False,3))
p,q=ask(); p3,q3=ask('echo two'); ok('one at a time',q3 is None and last('permit')['id']==q['id']); say({'t':'permit','id':q['id'],'a':'deny'}); ok('then the next',wait(lambda:last('permit').get('text')=='echo two',3)); say({'t':'permit','id':last('permit')['id'],'a':'deny'}); out(p); out(p3)
p,q=ask(tool='AskUserQuestion',questions=[]); ok('many answers: left to the PC',q is None and out(p)==('',0))
p,q=ask('x'*3001); ok('too long: left to the PC',q is None and out(p)==('',0))
api('/api/config',{'permit':{'on':False}}); p,q=ask(); ok('switched off',q is None and out(p)==('',0)); api('/api/config',{'permit':{'on':True}})
log=open('/tmp/e2e/bridge.log').read(); ok('nothing in the log',not any(x in log for x in('Synths','Night Drive','holiday','cargo','rm -rf','vlcpw','Pilot','Big Film','jfkey','pxtoken')))
media(yt)
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1500},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('console',lambda m:er.append(m.text) if m.type=='error' else None)
    w=pg.wait_for_timeout; pg.goto(B); w(2500); pg.click('nav [data-s=integrations]'); w(1500)
    def openup(g,i): pg.evaluate("([g,i])=>{for(const d of document.querySelectorAll('.integ'))if(d.id.startsWith('i'))d.open=false;$(g).open=true;$(i).open=true}",[g,i]); w(500)
    openup('ig2','inMedia'); print(pg.inner_text('#npState'),'|',pg.inner_text('#npNow')); pg.locator('#inMedia').screenshot(path='/tmp/e2e/media.png')
    pg.select_option('#npSource','tidal'); w(3500); ok('saved the app',api('/api/integrations')['media']['source']=='tidal' and pg.input_value('#npSource')=='tidal'); pg.select_option('#npSource','auto'); w(800)
    pg.evaluate("subTab('calendar', 0); showSection('calendar')"); pg.evaluate("subTab('calendar', 2)"); w(800); pg.evaluate("document.querySelector('#inBreaks').open=true"); pg.click('#inBreaks .integ-body .switch'); pg.fill('#brEvery','45'); pg.keyboard.press('Tab'); w(1200); ok('breaks saved',json.load(open('/tmp/e2e/deskbot_config.json'))['breaks']=={'on':True,'every':45}); pg.locator('#inBreaks').screenshot(path='/tmp/e2e/breaks.png')
    pg.click('nav [data-s=integrations]'); w(800); openup('ig3','inPermit'); print(pg.inner_text('#pmState'),'|',pg.inner_text('#pmHow_claude')); pg.locator('#inPermit').screenshot(path='/tmp/e2e/permit.png')
    pg.evaluate("document.documentElement.scrollWidth>innerWidth") and print('FAIL sideways scroll'); print('page errors:',er); b.close()
