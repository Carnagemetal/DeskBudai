# The Start-Up And Shutdown Animations panel: each choice reaches the companion, the bot hears of them (when it connects
# and at each change), Play goes to both, and Reset To Defaults puts them all back.
import json,asyncio,threading,websockets,time,os
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; got=[]; bot=[]; OUT=os.environ.get('SHOT','/tmp')
USUAL={'on':True,'start':True,'stop':True,'bot':True,'chance':100,'speed':100,'pick':0,'repeat':True,'skip':True,'full':True,'windows':True,'like':15,'dislike':0}
async def desk():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as ws:
        await ws.send(json.dumps({"t":"hello","token":"test-token-123","name":"desktop","bin":2}))
        state=dict(USUAL,last=2)
        tell=lambda: ws.send(json.dumps({"t":"desk_state","size":280,"show":state,"mics":[]}))
        await tell()
        async for m in ws:
            if not isinstance(m,str): continue
            m=json.loads(m)
            if m.get('t')!='desk_set': continue
            got.append(m); changed=False
            for k,v in m.items():
                if k.startswith('show_') and k!='show_play': state[k[5:]]=v; changed=True
            if changed: await tell()
async def board():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as ws:
        await ws.send(json.dumps({"t":"hello","token":"test-token-123","name":"deskbot","bin":2}))
        async for m in ws:
            if isinstance(m,str): bot.append(json.loads(m))
def run(f): threading.Thread(target=lambda: asyncio.run(f()),daemon=True).start(); time.sleep(1.2)
run(desk); run(board)
def told(k): return [m[k] for m in got if k in m][-1]
def heard(): return [m['show'] for m in bot if m['t']=='shows'][-1]
assert heard()==USUAL,heard()
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1300,'height':1600}); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    def show(): pg.goto(B); pg.wait_for_timeout(1500); pg.evaluate("showSection('companion')"); pg.evaluate("subTab('companion', 3)"); pg.evaluate("anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); document.querySelectorAll('#anAll details').forEach((d) => d.open = true)"); pg.wait_for_timeout(400)
    def press(sel): pg.click(sel); pg.wait_for_timeout(500)
    def slide(id,v): pg.evaluate(f"const e=document.getElementById('{id}');e.value={v};e.dispatchEvent(new Event('input'))"); pg.wait_for_timeout(800)
    show(); assert pg.locator('#showList .line').count()==4 and pg.is_checked('#showOn') and pg.get_attribute('[data-show=like3]','aria-pressed')=='true'
    for t in ('light','dark'):
        pg.emulate_media(color_scheme=t); pg.wait_for_timeout(300); pg.locator('#an-start').screenshot(path=f'{OUT}/shows-{t}.png')
    pg.set_viewport_size({'width':1000,'height':1600}); pg.wait_for_timeout(300); wide=pg.evaluate("(()=>{const w=document.getElementById('an-start'),r=w.getBoundingClientRect().right;return [...w.querySelectorAll('*')].filter(e=>e.getBoundingClientRect().right>r+1).map(e=>e.id||e.className||e.textContent)})()"); assert not wide,wide; pg.locator('#an-start').screenshot(path=f'{OUT}/shows-narrow.png'); pg.set_viewport_size({'width':1300,'height':1600})
    slide('showChance',60); assert told('show_chance')==60 and heard()['chance']==60
    slide('showSpeed',150); assert told('show_speed')==150 and heard()['speed']==150
    press('#showPick [data-v="2"]'); assert told('show_pick')==2
    press('[data-show=dislike1]'); assert told('show_dislike')==2 and told('show_like')==13 and heard()['dislike']==2
    press('[data-show=play3]'); assert told('show_play')==3 and [m['n'] for m in bot if m['t']=='show_play']==[3]
    for id,k in [('showOn','on'),('showStart','start'),('showStop','stop'),('showBot','bot'),('showRepeat','repeat'),('showSkip','skip'),('showFull','full'),('showWindows','windows')]:
        press(f'label:has(#{id})'); assert told('show_'+k) is False and heard()[k] is False,k
    # off for the bot: it isn't shown one there
    press('[data-show=play0]'); assert told('show_play')==0 and len([m for m in bot if m['t']=='show_play'])==1
    show(); assert pg.input_value('#showChance')=='60' and not pg.is_checked('#showSkip') and pg.get_attribute('[data-show=dislike1]','aria-pressed')=='true'
    press('#showReset'); assert heard()==USUAL and pg.input_value('#showSpeed')=='100'
    assert not errs,errs; print('ok'); b.close()
