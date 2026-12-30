# The idle animations' sliders and switches: kept, told to the bot (when it connects, and as they change), and there after a reload.
import json,urllib.request,asyncio,threading,websockets,time,os
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; got=[]; OUT=os.environ.get('SHOT','/tmp')
async def bot():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as ws:
        await ws.send(json.dumps({"t":"hello","token":"test-token-123","name":"deskbot","bin":2}))
        async for m in ws:
            if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda: asyncio.run(bot()),daemon=True).start(); time.sleep(1.5)
hello=[m for m in got if m.get('t')=='hello_ok'][-1]; assert hello['idle']=={'every':35,'many':1,'play_every':5,'pace':100,'off':0},hello['idle']
def told(): return [m for m in got if m.get('t')=='idle'][-1]['idle']
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1300,'height':1900},device_scale_factor=2); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    def slide(i,v): pg.evaluate("([i,v])=>{const e=document.getElementById(i);e.value=v;e.dispatchEvent(new Event('input'));e.dispatchEvent(new Event('change'))}",[i,v]); pg.wait_for_timeout(700)
    def show(): pg.goto(B); pg.wait_for_timeout(1500); pg.evaluate("showSection('appearance')"); pg.evaluate("document.querySelectorAll('#s-appearance details').forEach(d=>d.open=d.id==='apIdle')"); pg.wait_for_timeout(400)
    show(); assert pg.locator('#idFace input').count()==14 and pg.locator('#idGames input').count()==7
    assert '35 seconds' in pg.inner_text('#idEveryV') and '5 minutes' in pg.inner_text('#idPlayV')
    for t in ('light','dark'):
        pg.emulate_media(color_scheme=t); pg.wait_for_timeout(300); pg.locator('#apIdle').screenshot(path=f'{OUT}/idle-{t}.png')
    slide('idEvery',4); assert told()['every']==60; assert 'minute' in pg.inner_text('#idEveryV')
    slide('idMany',3); slide('idPlay',7); assert told()=={'every':60,'many':3,'play_every':1,'pace':100,'off':0},told()
    # two switches in quick succession are both kept
    pg.locator('#idFace label:has([data-k=naps])').click(); pg.locator('#idGames label:has([data-k=topple])').click(); pg.wait_for_timeout(900); assert told()['off']==1<<10|1<<22,told()
    show(); assert pg.input_value('#idMany')=='3' and not pg.is_checked('[data-k=naps]') and not pg.is_checked('[data-k=topple]') and pg.is_checked('[data-k=wink]')
    pg.click('#idUsual'); pg.wait_for_timeout(900); assert told()=={'every':35,'many':1,'play_every':5,'pace':100,'off':0} and pg.is_checked('[data-k=naps]') and pg.input_value('#idEvery')=='6',told()
    r=urllib.request.Request(B+'/api/config',json.dumps({'idle':{'every':1,'many':99,'off':['wink','nonsense']}}).encode(),{'Content-Type':'application/json','X-Deskbot':'1','Origin':B}); urllib.request.urlopen(r); time.sleep(.4)
    assert told()=={'every':10,'many':4,'play_every':5,'pace':100,'off':4},told()
    slide('idPace',150); assert told()['pace']==150 and '150%' in pg.inner_text('#idPaceV')
    assert pg.locator('#idleBox [data-idle]').count()==20
    pg.click('[data-idle=wink]'); pg.click('[data-idle=topple]'); pg.wait_for_timeout(600)
    assert [m['n'] for m in got if m.get('t')=='idle_play']==[2,22],got
    # the update's three, as ordinary ones: before Naps, played by number, and switched off by the same number
    assert pg.eval_on_selector_all('#idFace input','l=>l.slice(-4).map(e=>[e.dataset.k,e.getAttribute("aria-label")])')==[['level','Level Up'],['evolve','Evolution'],['power','Power Up'],['naps','Naps']]
    for k in ('level','evolve','power'): pg.click(f'[data-idle={k}]'); pg.wait_for_timeout(200)
    pg.wait_for_timeout(400); assert [m['n'] for m in got if m.get('t')=='idle_play'][2:]==[11,12,13],got
    pg.click('#idUsual'); pg.wait_for_timeout(900)
    for k,n in (('level',11),('evolve',12),('power',13)):
        pg.locator(f'#idFace label:has([data-k={k}])').click(); pg.wait_for_timeout(900); assert told()['off']==1<<n,told()
        pg.locator(f'#idFace label:has([data-k={k}])').click(); pg.wait_for_timeout(900); assert told()['off']==0,told()
    pg.locator('#idleBox').screenshot(path=f'{OUT}/idle.png')
    assert not errs,errs; print('ok'); b.close()
