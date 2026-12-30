from helpers import ok
import json,time,asyncio,threading,os,websockets
from playwright.sync_api import sync_playwright
# the Noise Cancelling card, with a stand-in companion: tools/app-test/run.sh noise_cancelling.py   (SHOTS=dir saves pictures)
B='http://127.0.0.1:8798'
state={"t":"desk_state","size":280,"mics":["USB Mic"],"mic":"","noise":False,"noise_strength":100,"mic_test":0,"volume":70,"cues":True}
async def desk():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as ws:
        await ws.send(json.dumps({"t":"hello","token":"test-token-123","name":"desktop","bin":2})); await ws.send(json.dumps(state))
        async for m in ws:
            if not isinstance(m,str): continue
            m=json.loads(m)
            if m.get('t')!='desk_set': continue
            for k in ('noise','noise_strength','cues'):
                if k in m: state[k]=m[k]
            if 'mic_test' in m:
                state['mic_test']=1 if m['mic_test']==1 else 3; await ws.send(json.dumps(state)); await asyncio.sleep(1.5); state['mic_test']=2
            await ws.send(json.dumps(state))
threading.Thread(target=lambda: asyncio.run(desk()),daemon=True).start(); time.sleep(1.5)
def api(p): return json.load(__import__('urllib.request').request.urlopen(B+p,timeout=20))
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':800},locale='en-GB',device_scale_factor=2); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout; pg.goto(B); w(2500)
    pg.click('nav button[data-s=voice]'); w(600); pg.click('.sdt button[data-d=desk]'); w(300); T=lambda: pg.inner_text('.sdc .line:has-text("Microphone Test")'); K=lambda k: f'.sdc [data-k={k}]'
    ok('off to start',pg.is_visible('#soundDesk') and not pg.is_checked(K('noise')) and pg.is_disabled('[data-mt="2"]'))
    pg.click('.switch:has([data-k=noise])'); w(800); ok('switched on',state['noise'] is True and pg.is_enabled(K('noise_strength')))
    pg.fill(K('noise_strength'),'60'); w(800); ok('strength',state['noise_strength']==60)
    pg.click('[data-mt="1"]'); w(400); ok('recording',pg.is_disabled('[data-mt="1"]') and 'Recording' in T()); w(2000)
    ok('ready to play',pg.is_enabled('[data-mt="2"]') and pg.is_enabled('[data-mt="3"]'))
    # the rest of the Sound Desk
    ok('one of each',pg.locator('#pcDev').count()==1 and pg.is_visible('#pcDev') and not pg.is_visible('#pcVolRow'))
    pg.select_option('.mixSel >> nth=2','pc'); w(1200); v=api('/api/state')['voice']; ok('one kind on the PC',v['output']=='mixed' and v['mix']=={'speech':'bot','listen':'bot','alerts':'pc'} and pg.is_visible('#pcVolRow'))
    pg.select_option('.mixSel >> nth=2','bot'); w(1200); ok('all back on the bot',api('/api/state')['voice']['output']=='bot')
    pg.click('.switch:has([data-k=cues])'); w(600); ok('its beeps',state.get('cues') is False)
    if os.environ.get('SHOTS'): pg.set_viewport_size({'width':1211,'height':1250}); w(400); pg.emulate_media(color_scheme='dark'); w(300); pg.screenshot(path=os.environ['SHOTS']+'/desk-dark.png'); pg.emulate_media(color_scheme='light'); w(300); pg.screenshot(path=os.environ['SHOTS']+'/desk-light.png'); pg.set_viewport_size({'width':820,'height':1250}); w(400); pg.screenshot(path=os.environ['SHOTS']+'/desk-narrow.png'); pg.set_viewport_size({'width':1211,'height':800}); w(300); pg.evaluate("subTab('voice', 3); showSection('voice')"); w(500)
    if os.environ.get('SHOTS'): pg.screenshot(path=os.environ['SHOTS']+'/noise.png')
    ok('no errors '+str(er[:5]),not er)
