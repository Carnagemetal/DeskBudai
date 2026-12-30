# The update animation's setting: it's kept, both are told which it is (a surprise as 1 to 3), and Try It plays the one chosen.
import json,urllib.request,asyncio,threading,websockets,time,sys
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; got=[]
async def bot():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as ws:
        await ws.send(json.dumps({"t":"hello","token":"test-token-123","name":"deskbot","bin":2}))
        async for m in ws:
            if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda: asyncio.run(bot()),daemon=True).start(); time.sleep(1.5)
def last(t): return [m for m in got if m.get('t')==t][-1:]
hello=last('hello_ok'); print('hello', hello and hello[0].get('upgrade')); assert hello and hello[0]['upgrade'] in (1,2,3)
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1300,'height':1000}); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(1500)
    pg.evaluate("showSection('appearance')"); pg.wait_for_timeout(400)
    pg.evaluate("document.getElementById('apParty').open=true"); pg.wait_for_timeout(300)
    assert pg.input_value('#upStyle')=='surprise'
    for v,n in (('level',1),('evolve',2),('power',3)):
        pg.select_option('#upStyle',v); pg.wait_for_timeout(500); assert last('upgrade')[0]['upgrade']==n,(v,last('upgrade'))
        pg.click('#upTry'); pg.wait_for_timeout(400); assert last('updated')[0]['upgrade']==n
    assert hello[0]['upgrade_sound'] is True and pg.is_checked('#upSound')
    pg.locator('label.switch:has(#upSound)').click(); pg.wait_for_timeout(500); assert last('upgrade')[0]['upgrade_sound'] is False
    pg.locator('#upStyle').scroll_into_view_if_needed(); pg.screenshot(path=sys.argv[1] if len(sys.argv)>1 else '/tmp/update_animation.png')
    pg.reload(); pg.wait_for_timeout(1500); assert pg.input_value('#upStyle')=='power' and not pg.is_checked('#upSound')
    pg.evaluate("fetch('/api/config',{method:'POST',headers:{'Content-Type':'application/json','X-Deskbot':'1'},body:JSON.stringify({party:{upgrade:'x'}})}).then(r=>window.bad=r.status)"); pg.wait_for_timeout(400); print('refused', pg.evaluate('window.bad')); assert pg.evaluate('window.bad')!=200
    assert not errs,errs; print('ok'); b.close()
