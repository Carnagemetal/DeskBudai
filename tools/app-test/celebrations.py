import urllib.error,json,urllib.request,time,subprocess,sys,asyncio,threading,websockets
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'
def api(p,b): 
    r=urllib.request.Request(B+p,json.dumps(b).encode(),{'Content-Type':'application/json','X-Deskbot':'1','Origin':B}); return json.load(urllib.request.urlopen(r,timeout=20))
got=[]; bins=[]
SYS={"cpu":34,"fps":60,"ram_pct":57,"ram_used":190000,"ram_size":330000,"psram_pct":29,"psram_chip":8388608,"flash_pct":54,"image_size":2260000,"slot_size":4128768,"rssi":-54,"temp":47,"uptime":"3h 12m"}
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.8.2","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True,"sys":SYS}))
    async for m in w:
        got.append(json.loads(m)) if isinstance(m,str) else bins.append(m)
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)

def bad(p,b):
    try: return api(p,b)
    except urllib.error.HTTPError as e: return json.load(e)
print('clips',[(b[0],b[1],len(b)) for b in bins if b[0]==8])
print(bad('/api/day/calendar',{'kind':'google','url':'http://127.0.0.1:9911/search'}))
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1280,'height':1300}); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('console',lambda m:er.append(m.text) if m.type=='error' else None)
    pg.goto(B); pg.wait_for_timeout(3000); pg.evaluate("subTab('calendar', 0); showSection('calendar')"); pg.wait_for_timeout(1500)
    pg.evaluate("document.querySelectorAll('#s-calendar details').forEach(d=>d.open=true)"); pg.wait_for_timeout(300)
    pg.click("#dyKinds .chip:nth-child(2)"); pg.wait_for_timeout(300); pg.evaluate("document.getElementById('dyCals').scrollIntoView()"); pg.screenshot(path='/tmp/c1.png')
    pg.click("#dyKinds .chip:nth-child(1)"); pg.fill('#dyCal','http://127.0.0.1:9911/cal'); pg.fill('#dyName','Family'); pg.click('#dySave'); pg.wait_for_timeout(5000)
    pg.fill('#spWhat',"Sam's birthday"); pg.fill('#spWhen','1990-07-14'); pg.click('#spAdd'); pg.fill('#dyWhat','Post the parcel'); pg.click('#dyAdd'); pg.wait_for_timeout(2500)
    pg.evaluate("document.getElementById('dyCals').scrollIntoView()"); pg.screenshot(path='/tmp/c2.png'); print('said',pg.inner_text('#dyCalMsg'))
    print('special so far:',[(m['t'],m.get('s'),m.get('text','')[:40]) for m in got if m['t'] in('party',) or 'Today' in str(m.get('text',''))])
    time.sleep(8); got.clear(); pg.click('#dyRem [aria-label^="Done"]'); pg.wait_for_timeout(2500); print('ticked:',[(m['t'],m.get('s')) for m in got if m['t']=='party'],pg.inner_text('#dyRemMsg'))
    pg.evaluate("showSection('appearance')"); pg.evaluate("document.querySelectorAll('#s-appearance details').forEach(d=>d.open=d.id=='apParty')"); pg.wait_for_timeout(800); pg.screenshot(path='/tmp/c3.png')
    pg.click('#ptEvents .chip:nth-child(2)'); pg.select_option('#pt_timers','chime'); pg.wait_for_timeout(1500)
    st=json.load(urllib.request.urlopen(B+'/api/state'))['party']; print(st)
    print('keys leak:', 'cal' in json.dumps(json.load(urllib.request.urlopen(B+'/api/integrations'))['day'].get('calendars')) and '9911' in json.dumps(json.load(urllib.request.urlopen(B+'/api/integrations'))))
    got.clear(); api('/api/party',{'updated':True}); time.sleep(.5); print('updated:',[m['t'] for m in got])
    print('errors',er)
