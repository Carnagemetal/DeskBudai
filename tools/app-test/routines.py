# Routines, by hand, by voice, by tag and asked on the bot: tools/app-test/run.sh routines.py   (SHOTS=dir saves pictures)
import json,os,time,asyncio,threading,urllib.request,urllib.error,websockets
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'; TAG='/tmp/stand/nfc'
def api(p,b=None):
    r=urllib.request.Request(B+p,json.dumps(b).encode() if b is not None else None,{'Content-Type':'application/json','X-Deskbot':'1','Origin':B})
    try: return json.load(urllib.request.urlopen(r,timeout=30))
    except urllib.error.HTTPError as e: return {'error':e.read().decode()}
bad=[]; got=[]; answer=['allow']; loop=asyncio.new_event_loop(); ws=[]
def ok(what,x):
    print('ok  ' if x else 'FAIL',what)
    if not x: bad.append(what)
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None); ws.append(w)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.9.32","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if not isinstance(m,str): continue
        m=json.loads(m); got.append(m)
        if m.get('t')=='permit' and m.get('on') and answer[0]: await w.send(json.dumps({"t":"permit","id":m['id'],"a":answer[0]}))
threading.Thread(target=lambda:loop.run_until_complete(bot()),daemon=True).start(); time.sleep(1)
def toasts(): return [m.get('text','') for m in got if m.get('t')=='toast']
def wait(f,secs=15):
    end=time.time()+secs
    while time.time()<end:
        if f(): return True
        time.sleep(.2)
    return False
def blank():
    m=bytearray(180); m[12:16]=bytes([0xE1,0x10,0x12,0]); m[16:24]=bytes([1,3,0xA0,0x0C,0x34,3,0,0xFE]); return m.hex()
def put(uid): open(TAG,'w').write(json.dumps({'uid':uid,'sak':0,'memory':blank()})); time.sleep(1.5)
def lift():
    if os.path.exists(TAG): os.remove(TAG)
    time.sleep(1.5)
lift()
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1100},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(2000)
    shot=lambda n: (pg.wait_for_timeout(300), os.environ.get('SHOTS') and pg.screenshot(path=f"{os.environ['SHOTS']}/{n}.png",full_page=True))
    ok('nothing runs to start with', api('/api/routines')['on'] is False)
    pg.click('nav [data-s=routines]'); pg.wait_for_timeout(1500)
    pg.click('#rtBody button:has-text("New Routine")'); pg.click('dialog.vw-warn .btn:has-text("Not Now")'); ok('not now leaves it off', api('/api/routines')['on'] is False)
    pg.click('#rtBody button:has-text("New Routine")'); pg.click('dialog.vw-warn .btn.primary'); pg.wait_for_timeout(1200)
    pg.fill('#rtBody input[aria-label=Name]','Close All')
    for t in ['Save Where Possible','Close All Apps','Show Desktop']: pg.click(f'#rtBody .rt-add button:has-text("+ {t}")')
    pg.click('#rtBody .rt-add button:has-text("+ Wait")'); pg.fill('#rtBody input[aria-label=Seconds]','1'); pg.click('.rt-adder .btn.primary')
    shot('by-hand'); pg.click('#rtBody button:has-text("Save Routine")'); pg.wait_for_timeout(1500)
    r=api('/api/routines')['list']; ok('saved', len(r)==1 and r[0]['phrases']==['close all'] and len(r[0]['steps'])==4 and r[0]['on'])
    shot('list')
    got.clear(); pg.click('#rtBody button:has-text("Test")'); ok('test runs every step', wait(lambda:'Close All done' in toasts()) and any('4 of 4' in t for t in toasts()))
    ok('a progress bar is asked for', any(m.get('of')==4 and m.get('step')==2 for m in got))
    # by voice, typed to the bot as speech would arrive
    def say(t):
        got.clear(); asyncio.run_coroutine_threadsafe(ws[0].send(json.dumps({"t":"ask","text":t})),loop)
        wait(lambda:any(m.get('t') in ('reply','toast','error') for m in got)); time.sleep(.4)
        return ' '.join(m.get('text','') for m in got if m.get('t') in ('reply','toast','error'))
    ok('asks the name', 'What should I call it' in say('new routine'))
    ok('asks a step', 'first step' in say('Power down.'))
    ok('a step', 'Got it' in say('lock the PC'))
    ok('another', 'Got it' in say('shut down the PC'))
    ok('removed', 'Removed' in say('remove the last one'))
    say('shut down the PC')
    pg.click('nav [data-s=home]'); pg.click('nav [data-s=routines]'); pg.wait_for_timeout(1500); pg.click('#rtBody button:has-text("Carry On")'); pg.wait_for_timeout(800)
    ok('the page follows', 'Shut Down This PC' in pg.inner_text('#rtBody') and 'Power Down' in pg.inner_text('#rtBody')); shot('by-voice')
    ok('saved by voice', 'Saved Power Down' in say("that's it"))
    pd=[x for x in api('/api/routines')['list'] if x['name']=='Power Down']; ok('a shutdown asks first', pd and pd[0]['ask'])
    got.clear(); answer[0]='deny'; say('power down'); ok('cancel on the bot', wait(lambda:'Power Down cancelled' in toasts()) and not any('1 of' in t for t in toasts()))
    q=[m for m in got if m.get('t')=='permit' and m.get('on')]; ok('run card', q and q[0]['run'] and q[0]['tool']=='Power Down')
    got.clear(); answer[0]='allow'; say('power down'); ok('run on the bot', wait(lambda:'Power Down done' in toasts()))
    # a tag
    api('/api/nfc',{'op':'reader','on':True}); time.sleep(2); api('/api/nfc',{'op':'open'}); put('04A2197F2A1180')
    api('/api/nfc',{'op':'save','uid':'04A2197F2A1180','name':'Keyring','group':'','location':'','does':{'type':'none'}})
    cid=api('/api/routines')['list'][0]['id']
    api('/api/routines',{'op':'tag','id':cid,'uid':'04A2197F2A1180'}); api('/api/nfc',{'op':'close'}); ok('tag says so', api('/api/nfc')['tags'][0]['what']=='Runs your routine: Close All')
    lift(); got.clear(); put('04A2197F2A1180'); ok('the tag runs it', wait(lambda:'Close All done' in toasts()))
    r=api('/api/routines',{'op':'save','routine':{'id':'','name':'Other','phrases':['close all'],'steps':[{'do':'desktop'}]}}); ok('one phrase, one routine', 'already runs' in r.get('error',''))
    api('/api/routines',{'op':'forget','id':cid}); ok('forgotten, and off its tag', api('/api/nfc')['tags'][0]['does']['type']=='none')
    pg.evaluate("document.documentElement.dataset.mode='dark'"); pg.click('nav [data-s=home]'); pg.click('nav [data-s=routines]'); pg.wait_for_timeout(1500); shot('dark')
    ok('no page errors '+str(er[:3]), not er)
print('failed:',bad)
