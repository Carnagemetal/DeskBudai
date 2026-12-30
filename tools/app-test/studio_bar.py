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
# Studio Mode's switch in the top bar, and by voice or typing: tools/app-test/run.sh studio_bar.py   (SHOTS=dir saves pictures)
import os
st=lambda: api('/api/state')['studio']
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':800},locale='en-GB',device_scale_factor=2); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout; vis=pg.is_visible
    shot=lambda n: os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS']+'/'+n+'.png')
    pg.goto(B); w(2500)
    ok('status and both versions',pg.inner_text('#connText')=='Connected' and pg.inner_text('#connApp')==VER==pg.inner_text('#connBot') and not pg.locator('.cols .apart').count())
    pg.click('#histBtn'); w(300); ok('History opens',vis('#histBox')); pg.keyboard.press('Escape')
    ok('off to begin with',not vis('#barStudio') and not st()['bar'])
    pg.click('nav button[data-s=device]'); w(700); pg.click('#subs-device button >> nth=4'); w(600)
    if not vis('#studioBar + span'): pg.click('#devStudio > summary'); w(500)
    pg.check('#studioBar'); w(1500); ok('shown and saved',vis('#barStudio') and st()['bar'] and st()['auto'] and len(st()['apps'])==3); shot('studio-light')
    pg.check('#barStudioOn'); w(1200); ok('switches it on',st()['on'] and pg.is_checked('#studioOn')); ok('the bot is told',any(m.get('t')=='studio' and m.get('on') for m in got))
    pg.uncheck('#studioOn'); w(1200); ok('follows the other switch',not st()['on'] and not pg.is_checked('#barStudioOn'))
    api('/api/studio',{'on':True}); w(1500); ok('follows the bot and voice',pg.is_checked('#barStudioOn'))
    ok('beside the versions',pg.locator('#barStudio').bounding_box()['x']>pg.locator('#connBot').bounding_box()['x'])
    pg.evaluate("setSaved('ok','Saved \u00b7 on the bot')")
    for wide in (1211,1100,1500):
        pg.set_viewport_size({'width':wide,'height':800}); w(400); shot('bar-%d'%wide); ok('one row at %d'%wide,pg.locator('header').bounding_box()['height']<90)
    pg.set_viewport_size({'width':1211,'height':800}); w(300)
    pg.emulate_media(color_scheme='dark'); pg.reload(); w(2500); ok('still there',vis('#barStudio') and pg.is_checked('#barStudioOn'))
    pg.click('nav button[data-s=home]'); w(600); shot('studio-dark')
    ok('nothing off the side',pg.evaluate('document.documentElement.scrollWidth<=innerWidth'))
    pg.click('nav button[data-s=device]'); w(500); pg.click('#subs-device button >> nth=4'); w(500)
    if not vis('#studioBar + span'): pg.click('#devStudio > summary'); w(500)
    pg.uncheck('#studioBar'); w(1200); ok('and hidden again',not vis('#barStudio') and not st()['bar'])
    ok('no errors '+str(er[:5]),not er)
