from helpers import ok, client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,datetime as D
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'
api=client(B)
got=[]
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.9.21","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
# drop-down tabs in the app's panel: tools/app-test/run.sh sub_tabs.py   (SHOTS=dir saves pictures)
import os
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':800},locale='en-GB',device_scale_factor=2); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('console',lambda m:er.append(m.text) if m.type=='error' and 'status of 400' not in m.text else None)   # (no espflash or app list here)
    w=pg.wait_for_timeout; vis=pg.is_visible; tab=lambda s:(pg.evaluate('s => { if (s === `calendar`) subTab(s, 0); showSection(s) }',s) if s in ('appearance','calendar','notes','nfc') else pg.click(f'nav button[data-s={s}]'),w(700)); sub=lambda s,n:(pg.evaluate('([s, n]) => { subTab(s, n); showSection(s) }',[s,n]) if s in ('appearance','calendar','notes','nfc','bots','voice') else pg.click(f'#subs-{s} button >> nth={n}'),w(600))
    shot=lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS']+'/'+n+'.png')
    pg.goto(B); w(2500)
    tab('bots'); ok('drops down',vis('#subs-bots button >> nth=0') and vis('#btMine') and not vis('#apScreen')); shot('bots')
    pg.click('#subs-bots button >> nth=3'); w(600); ok('one card',vis('#apIdle') and not vis('#apStyle'))
    tab('bots'); ok('folds away',not vis('#subs-bots button >> nth=0') and vis('#apIdle'))
    tab('bots'); ok('and back',vis('#subs-bots button >> nth=3'))
    tab('voice'); ok('only one open',not vis('#subs-bots button >> nth=0') and vis('#soundDesk') and not vis('#vWake')); sub('voice',1); ok('voice',vis('#vWake') and vis('#nvAt') and not vis('#vCmd') and not vis('#soundDesk')); sub('voice',3); ok('notification sounds',vis('#lsBox') and not vis('#vSay') and pg.inner_text('#s-voice h1') == 'Notification Sounds'); pg.evaluate("subTab('appearance', 3); showSection('appearance')"); w(700); ok('to celebrations',vis('#apParty') and vis('#subs-bots button >> nth=4') and not vis('#subs-voice button >> nth=0'))
    tab('calendar'); ok('month',vis('#calCard') and not vis('#calRem')); sub('calendar',5); ok('reminders',vis('#calRem') and not vis('#calCard'))
    tab('notes')
    for i in ('#nL','#nN','#nS'): pg.click(i); w(700)
    sub('notes',0); ok('lists only',pg.locator('#nList .ls').count()==1); sub('notes',2); ok('stickies only',pg.locator('#nList .ls').count()==1); sub('notes',-1); pg.click('#nN'); w(700); ok('everything again',pg.locator('#nList .ls').count()==4)
    tab('pb'); sub('pb',1); ok('companion pages',pg.get_attribute('#pbWho button >> nth=1','aria-pressed')=='true'); pg.click('#pbWho button >> nth=0'); w(300); ok('panel follows',pg.get_attribute('#subs-pb button >> nth=0','aria-current')=='true')
    tab('integrations'); sub('integrations',2); ok('one group',vis('#ig3') and not vis('#ig1')); shot('integrations')
    tab('aiusage'); sub('aiusage',3); ok('usage',vis('#auUse') and not vis('#auPlat'))
    tab('companion'); sub('companion',3); ok('animations',vis('#anAll') and not vis('#wcWindow'))
    tab('device'); ok('updates',vis('#devUpd') and not vis('#devConn')); sub('device',1); ok('downloads',vis('#devDown') and not vis('#devMore')); sub('device',2); ok('advanced',vis('#devMore') and not vis('#devSec')); sub('device',3); ok('posture',vis('#devSec') and not vis('#devMore')); shot('posture')
    ok('order',[t.strip() for t in pg.locator('#subs-device button').all_inner_texts()]==['Updates','Downloads','Maintenance','Security Posture','App Settings','Setup and Connection','Profiles','Backup and Restore'])
    sub('device',5); ok('connection',vis('#devConn') and not vis('#devUpd')); shot('device')
    pg.click('nav button[data-s=home]'); w(500); ok('home has none',not vis('#subs-device button >> nth=0'))
    pg.reload(); w(2500); tab('bots'); ok('remembered',vis('#subs-bots button >> nth=0'))
    pg.emulate_media(color_scheme='dark'); tab('voice'); shot('voice-dark')
    ok('no errors '+str(er[:5]),not er)
