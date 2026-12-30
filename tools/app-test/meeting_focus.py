from helpers import ok, client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,datetime as D
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'
api=client(B)
got=[]; VER=api("/api/state")["bridge_version"]
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":VER,"glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
# Meeting Mode and the focus timer: tools/app-test/run.sh meeting_focus.py   (SHOTS=dir saves pictures)
import os
st=lambda k: api('/api/state')[k]
last=lambda t: next((m for m in reversed(got) if m.get('t')==t),{})
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':900},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout
    shot=lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS']+'/'+n+'.png')
    pg.goto(B); w(2500)
    api('/api/meeting',{'on':True}); w(800)
    ok('meeting on, the bot told',st('meeting')['on'] and last('meeting').get('on') and last('meeting').get('deaf'))
    api('/api/focus',{'do':'start'}); w(800)
    ok('focus on, the bot told',st('focus')['on'] and last('focus').get('part')=='Focus' and last('focus').get('total')==1500)
    def alarm(name):
        n=len(got); api('/api/calendar',{'kind':'alarm','title':name,'start':(D.datetime.now()+D.timedelta(seconds=3)).strftime('%Y-%m-%dT%H:%M:%S')}); w(7000)
        return got[n:]
    api('/api/meeting',{'on':False}); api('/api/focus',{'do':'start'}); w(800)
    a=alarm('Tea'); ok('an alarm gets through focus, with its sound',any('Tea' in m.get('text','') for m in a) and any(m.get('t')=='beep' for m in a) and st('meeting')['held']==0)
    w(15000); api('/api/config',{'focus':{'alarms':False}}); w(600)
    a=alarm('Oven'); ok('held when that switch is off',not any(m.get('t') in ('toast','reply','beep') for m in a) and st('meeting')['held']==1)
    api('/api/config',{'focus':{'alarms':True}}); api('/api/focus',{'do':'stop'}); w(800); api('/api/meeting',{'on':True}); api('/api/focus',{'do':'start'}); w(800)
    a=alarm('Post'); ok('a meeting still holds it',not any(m.get('t') in ('toast','reply','beep') for m in a) and st('meeting')['held']==1)
    api('/api/meeting',{'on':False}); api('/api/focus',{'do':'stop'}); w(800); api('/api/meeting',{'on':True}); api('/api/focus',{'do':'start'}); w(800)
    api('/api/focus',{'do':'pause'}); w(500); ok('paused',st('focus')['paused'] and last('focus').get('paused'))
    api('/api/focus',{'do':'pause'}); w(500); ok('resumed',not st('focus')['paused'])
    n=len(got); api('/api/focus',{'do':'skip'}); w(1500)
    ok('skipped to the break',st('focus')['part']=='Break')
    ok('its news is held by the meeting, without a sound',st('meeting')['held']==1 and not any(m.get('t') in ('toast','beep') for m in got[n:]))
    n=len(got); api('/api/meeting',{'on':False}); w(1000)
    ok('handed over afterwards',any('While you were busy' in m.get('text','') for m in got[n:]) and st('meeting')['held']==0)
    # by hand off with no call on, then a real call: it still comes on by itself, and its switch counts at once
    mic=lambda t: open('/tmp/stand/mic','w').write(t)
    mic('C:#x#Zoom.exe'); w(4500); ok('a call switches it on after one switched off by hand',last('meeting').get('on') is True)
    api('/api/config',{'meeting':{'auto':False}}); w(600); ok('off at once when its switch is',last('meeting').get('on') is False)
    api('/api/config',{'meeting':{'auto':True}}); w(600); ok('and on again',last('meeting').get('on') is True)
    mic(''); w(4500); ok('off when the call ends',last('meeting').get('on') is False)
    pg.evaluate("subTab('calendar',2); showSection('calendar')"); w(800)
    pg.evaluate("for (const id of ['inFocus','inMeeting']) { let e=document.getElementById(id); while(e){ if(e.tagName==='DETAILS') e.open=true; e=e.parentElement; } } document.getElementById('inMeeting').scrollIntoView()"); w(600)
    pg.emulate_media(color_scheme='dark'); w(500); shot('cards')
    ok('countdown on the page',':' in pg.inner_text('#fcTime'))
    api('/api/focus',{'do':'stop'}); w(500); ok('stopped',not st('focus')['on'] and not last('focus').get('on'))
    ok('no errors '+str(er[:5]),not er)
