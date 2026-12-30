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


import datetime as D
now=D.datetime.now(); iso=lambda d:d.strftime('%Y-%m-%d'); T=iso(now)
print(api('/api/day/calendar',{'kind':'google','url':'http://127.0.0.1:9911/cal','name':'Family'}))
soon=now+D.timedelta(seconds=20)
def own(**k):
    r={'kind':'event','title':'x','start':T+'T09:00:00','mins':60,'before':10}; r.update(k)
    try: return api('/api/calendar',r)
    except urllib.error.HTTPError as e: return json.load(e)
own(title='Gym',start=iso(now-D.timedelta(days=14))+'T18:30:00',repeat='weekly',before=None)
own(title='Holiday in Wales',start=iso(now+D.timedelta(days=4))+'T00:00:00',mins=3,all_day=True)
own(title='Pay day',start=iso(now.replace(day=1)-D.timedelta(days=3))+'T00:00:00',mins=1,all_day=True,repeat='monthly')
print(own(kind='alarm',title='Wake up',start=T+'T07:00:00',repeat='weekdays'))
print(own(kind='alarm',title='Tea is ready',start=soon.strftime('%Y-%m-%dT%H:%M:%S')))
print('past:',own(kind='alarm',title='Late',start='2020-01-01T07:00:00'), 'noname:',own(title=' '),'junk:',own(start='nope'))
api('/api/day/remind',{'text':'Post the parcel','at':T+'T23:30'}); api('/api/day/remind',{'text':'Water the plants'})
api('/api/config',{'party':{'days':[{'name':"Sam's birthday",'month':(now+D.timedelta(days=2)).month,'day':(now+D.timedelta(days=2)).day}]}})
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1150},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('console',lambda m:er.append(m.text) if m.type=='error' else None)
    pg.goto(B); pg.wait_for_timeout(3000); pg.evaluate("subTab('calendar', 0); showSection('calendar')"); pg.wait_for_timeout(2500); pg.screenshot(path='/tmp/d1.png')
    # add an event in the page, over midnight, celebrated
    pg.click('#calAdd'); pg.wait_for_timeout(200); pg.fill('#cfTitle','Launch night'); pg.fill('#cfFrom','22:00'); pg.press('#cfFrom','Tab'); print('end',pg.input_value('#cfTo'),pg.input_value('#cfLast')==T)
    pg.focus('#cfFrom'); pg.fill('#cfFrom','23:30'); pg.press('#cfFrom','Tab'); print('end moved',pg.input_value('#cfTo'),pg.input_value('#cfLast'))
    pg.check('#cfParty'); pg.select_option('#cfRepeat','daily'); pg.screenshot(path='/tmp/d2.png'); pg.click('#cfSave'); pg.wait_for_timeout(1500); print('msg',pg.inner_text('#calMsg'),pg.locator('.cal-row').all_inner_texts())
    print('events',json.load(urllib.request.urlopen(B+'/api/state'))['party']['events'])
    # remove just one of them, on another day
    d=iso(now+D.timedelta(days=2)); pg.click(f'[data-d="{d}"]'); pg.wait_for_timeout(300); pg.locator('.cal-row',has_text='Launch night').last.get_by_text('Edit').click(); pg.wait_for_timeout(200); print('skip',pg.inner_text('#cfSkip'),pg.inner_text('#cfHead'))
    pg.click('#cfSkip'); pg.wait_for_timeout(900); print('after skip',pg.locator('.cal-row').all_inner_texts())
    pg.click('#calNext'); pg.wait_for_timeout(700); print(pg.inner_text('#calTitle'), pg.locator('.cal-i',has_text='Gym').count()); pg.click('#calToday')
    pg.click('#calAdd'); pg.click('#cfKind [data-k=alarm]'); pg.wait_for_timeout(200); pg.screenshot(path='/tmp/d3.png'); pg.click('#cfKind [data-k=reminder]'); pg.fill('#cfTitle','Ring the bank'); pg.fill('#cfDate',''); pg.click('#cfSave'); pg.wait_for_timeout(1200)
    pg.evaluate("document.querySelectorAll('#s-calendar > details').forEach(d=>d.open=true)"); pg.wait_for_timeout(400); pg.screenshot(path='/tmp/d4.png'); pg.evaluate("document.querySelector('#calLinks').scrollIntoView()"); pg.click('#dyKinds .chip:nth-child(2)'); pg.wait_for_timeout(300); pg.screenshot(path='/tmp/d5.png')
    pg.evaluate("document.querySelector('#calRem').scrollIntoView()"); pg.screenshot(path='/tmp/d6.png')
    pg.click('#calLegend .chip:nth-child(1)'); pg.wait_for_timeout(200); print('hidden linked', pg.locator('.cal-i',has_text='Mum').count()); pg.click('#calLegend .chip:nth-child(1)')
    pg.evaluate("document.querySelectorAll('#s-calendar > details').forEach(d=>d.open=false);document.documentElement.dataset.mode='dark'"); pg.evaluate("document.querySelector('main').scrollTop=0"); pg.screenshot(path='/tmp/d7.png')
    pg.set_viewport_size({'width':700,'height':1000}); pg.wait_for_timeout(300); pg.screenshot(path='/tmp/d8.png'); pg.set_viewport_size({'width':1211,'height':1150})
    pg.evaluate("showSection('integrations')"); pg.wait_for_timeout(600); pg.evaluate("document.querySelector('#inDay').open=true"); pg.screenshot(path='/tmp/d9.png')
    pg.evaluate("showSection('appearance')"); pg.evaluate("document.querySelectorAll('#s-appearance details').forEach(d=>d.open=d.id=='apParty')"); pg.wait_for_timeout(800); print('chips',pg.locator('#ptEvents .chip').all_inner_texts()); pg.locator('#ptEvents .chip:not([disabled])').first.click(); pg.select_option('#pt_timers','chime'); pg.wait_for_timeout(1200)
    st=json.load(urllib.request.urlopen(B+'/api/state'))['party']; print('both kept',st['events'],st['choices']['timers'])
    time.sleep(max(0,(soon+D.timedelta(seconds=18)-D.datetime.now()).total_seconds()))
    print('alarm:',[(m['t'],m.get('text') or m.get('kind') or m.get('on')) for m in got if m['t'] in('beep','reply','toast','say')][-12:])
    c=json.load(open('/tmp/e2e/deskbot_calendar.json')); print([ (o['kind'],o['title'],o['repeat'],o['skip']) for o in c]); print('errors',er)
