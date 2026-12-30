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


print('hello name',[m.get('name') for m in got if m['t']=='hello_ok'])
open('/tmp/people.csv','w').write('First Name,Middle Name,Last Name,Birthday\nSam,,Jones,1990-07-14\nPriya,,Shah,1988-03-02\nMo,,Ellis,1979-12-25\nNo,,Date,\n')
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1211,'height':900},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('console',lambda m:er.append(m.text) if m.type=='error' else None)
    pg.goto(B); pg.wait_for_timeout(3000); pg.evaluate("showSection('appearance')"); pg.wait_for_timeout(500)
    pg.evaluate("document.querySelectorAll('#s-appearance details').forEach(d=>d.open=d.id=='apName')"); pg.fill('#botName','  Sprocket <b> '); pg.click('#botNameSave'); pg.wait_for_timeout(1500)
    print('name sent',[m for m in got if m['t']=='name'],pg.input_value('#botName'),pg.inner_text('#apNamePill'),'| top:',pg.inner_text('#hdName')); pg.screenshot(path='/tmp/f1.png')
    pg.evaluate("showSection('calendar')"); pg.wait_for_timeout(800); pg.evaluate("document.querySelector('#calDays').open=true;document.querySelector('#bdHow').open=true")
    pg.set_input_files('#bdFile','/tmp/people.csv'); pg.wait_for_timeout(500); print(pg.inner_text('#bdMsg')); pg.locator('#bdList .chip').nth(0).click(); pg.evaluate("document.querySelector('#calDays').scrollIntoView()"); pg.wait_for_timeout(200); pg.screenshot(path='/tmp/f2.png')
    pg.click('#bdAdd'); pg.wait_for_timeout(1200); print(json.load(urllib.request.urlopen(B+'/api/state'))['party']['days']); pg.set_input_files('#bdFile','/tmp/people.csv'); pg.wait_for_timeout(300); print('again',pg.inner_text('#bdMsg'))
    pg.evaluate("showSection('appearance')"); pg.click('#botNameUsual'); pg.wait_for_timeout(1200); print(json.load(urllib.request.urlopen(B+'/api/state'))['name'],'top hidden:',pg.is_hidden('#hdName'),er)
