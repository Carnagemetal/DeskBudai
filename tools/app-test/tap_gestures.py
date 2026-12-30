from helpers import client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'
api=client(B)
got=[]; VER=api("/api/state")["bridge_version"]; box={}
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None); box['w'],box['l']=w,asyncio.get_running_loop()
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":VER,"glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
# Tap gestures: tools/app-test/run.sh tap_gestures.py   (SHOTS=dir saves a picture)
import os
bad=[]
def ok(what,x):
    print('ok  ' if x else 'FAIL',what)
    if not x: bad.append(what)
last=lambda t: next((m for m in reversed(got) if m.get('t')==t),{})
def tap(n,**more): return say({"t":"tap","n":n,"woke":False,**more})
def say(m):
    at=len(got); asyncio.run_coroutine_threadsafe(box['w'].send(json.dumps(m)),box['l']).result(); time.sleep(1); return got[at:]
has=lambda l,t: next((m for m in l if m.get('t')==t),None)
PAGES=[{"title":"Mine","buttons":[{"id":"mic","label":"Mute the Mic","icon":"","action":{"type":"timer","minutes":3}},{"id":"off","label":"Shut Down","icon":"","action":{"type":"shutdown"}}]}]
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':900},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    ok('the bot is told on joining: two taps, normal',last('taps')=={"t":"taps","max":2,"firm":2,"hold":"talk"})
    ok('two taps turn the page',has(tap(2),'turn')=={"t":"turn","by":1})
    ok('three do nothing yet',not has(tap(3),'turn'))
    ok('taps that woke the screen turn nothing',not has(tap(2,woke=True),'turn'))
    api('/api/config',{'pages':PAGES}); pg.goto(B); pg.wait_for_timeout(2000)
    pg.evaluate("showSection('appearance')"); pg.wait_for_timeout(600)
    pg.evaluate("subTab('appearance', 4); showSection('appearance'); document.getElementById('apMotion').open=true"); pg.wait_for_timeout(600)
    opts=pg.eval_on_selector('#tap_triple','s=>[...s.options].map(o=>o.value)')
    ok('your buttons can be chosen, but not one that asks first',pg.is_visible('#tap_triple') and 'button:mic' in opts and 'button:off' not in opts and 'next_page' in opts)
    pg.select_option('#tap_triple','button:mic'); pg.select_option('#tapFirm','3'); pg.wait_for_timeout(900)
    t=api('/api/state')['taps']; ok('saved',t=={"on":True,"double":"next_page","triple":"button:mic","hold":"talk","testing":False,"firm":3})
    ok('and the bot told',last('taps')=={"t":"taps","max":3,"firm":3,"hold":"talk"})
    m=tap(3); ok('three press the button',has(m,'timer') is not None or any('imer' in json.dumps(x) for x in m)); pg.wait_for_timeout(300)
    ok('the page says a tap was felt','triple tap' in pg.inner_text('#tapSeen'))
    ok('talk is only for holding, and NFC is there but greyed out',pg.eval_on_selector('#tap_hold','s=>s.value')=='talk' and 'talk' not in opts and pg.eval_on_selector_all('option[value=nfc]','l=>l.length==3&&l.every(o=>o.disabled)'))
    ok('neither can be saved where it does not work','error' in api('/api/config',{'taps':{'double':'talk'}}) and 'error' in api('/api/config',{'taps':{'hold':'nfc'}}))
    pg.select_option('#tap_hold','face'); pg.wait_for_timeout(900)
    ok('holding does something else: the bot is told to say so',last('taps').get('hold')=='tell' and has(say({"t":"hold"}),'show')=={"t":"show","page":"face"})
    pg.select_option('#tap_hold','talk'); pg.wait_for_timeout(900)
    os.environ.get('SHOTS') and pg.locator('#apMotion').screenshot(path=os.environ['SHOTS']+'/taps.png')
    # the live test
    ok('knocks are kept to itself unless the test is on',not say({"t":"jolt","mg":900}) and pg.eval_on_selector('#ttFill','e=>e.style.width') in ('','0px','0'))
    pg.click('#ttGo'); pg.wait_for_timeout(700)
    ok('test on: the bot is told, and listens for three',last('taps').get('test') is True and last('taps').get('max')==3 and pg.inner_text('#ttGo')=='Stop Test')
    ok('taps do nothing during it',not tap(3) and not tap(2))
    say({"t":"jolt","mg":500}); say({"t":"jolt","mg":500,"end":"soft"}); say({"t":"jolt","mg":2000,"end":"<b>x</b>"}); say({"t":"jolt","mg":1240,"end":"double"})
    rows=pg.eval_on_selector_all('.tt-row','l=>l.map(e=>e.innerText.replace(/\\s+/g," "))'); ok('each is listed, the newest first '+str(rows),rows==['Double tap Felt: Double Tap','Soft knock Ignored: Too Soft'])
    say({"t":"jolt","mg":1240,"end":"one"}); ok('the bar follows',pg.eval_on_selector('#ttFill','e=>parseFloat(e.style.width)') in (0,49.6))
    os.environ.get('SHOTS') and (pg.evaluate("ttJolt({mg:1240})"),pg.wait_for_timeout(250),pg.locator('#apTapTest').screenshot(path=os.environ['SHOTS']+'/taptest.png'))
    pg.click('#ttGo'); pg.wait_for_timeout(700); ok('test off: back to normal','test' not in last('taps') and pg.inner_text('#ttGo')=='Start Test' and api('/api/state')['taps']['testing'] is False)
    ok('nonsense is refused','error' in api('/api/config',{'taps':{'double':'format'}}) and api('/api/state')['taps']['double']=='next_page')
    api('/api/config',{'taps':{'double':'button:off'}}); m=tap(2); ok('a button that asks first is never pressed by a tap',has(m,'error') is not None and not has(m,'busy'))
    api('/api/config',{'taps':{'double':'profile'}}); m=tap(2); ok('no other profile: it says so','no other profile' in (has(m,'error') or {}).get('text',''))
    pg.wait_for_timeout(600); pg.click('label:has(#tapOn)'); pg.wait_for_timeout(900)
    ok('off: the bot stops listening',last('taps').get('max')==0 and not tap(2) and pg.is_disabled('#tap_double') and pg.is_enabled('#tap_hold') and last('taps').get('hold')=='talk')
    ok('no errors '+str(er[:5]),not er)
print('ALL PASSED' if not bad else 'FAILED: '+', '.join(bad))
