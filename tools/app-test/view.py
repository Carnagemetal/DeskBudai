# Basic and Advanced, the first-time choice, the warnings on risky features, and the Daily Planner: tools/app-test/run.sh view.py
import urllib.error,json,time,asyncio,threading,websockets,urllib.request,datetime as D
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'; SHOT='/tmp/e2e/'
def api(p,b=None):
    r=urllib.request.Request(B+p,None if b is None else json.dumps(b).encode(),{'Content-Type':'application/json','X-Deskbot':'1','Origin':B})
    try: return json.load(urllib.request.urlopen(r,timeout=20))
    except urllib.error.HTTPError as e: print(p,b,e.read()[:200]); raise
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.9.32","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w: pass
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
def ok(n,v): print(('ok   ' if v else 'FAIL ')+n)
T=D.date.today().isoformat()
api('/api/day/remind',{'text':'Ring the bank'}); api('/api/day/remind',{'text':'Post the parcel','at':T+'T23:30'})
api('/api/calendar',{'kind':'event','title':'Team call','start':T+'T23:00:00','mins':30,'before':None,'repeat':'none'})
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1211,'height':860}); er=[]; pg.on('pageerror',lambda e:er.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(2000)
    seen=lambda s:pg.locator(s).first.is_visible(); kept=lambda s:pg.locator(s).evaluate('e=>getComputedStyle(e).display!=="none"'); shot=lambda n:(pg.wait_for_timeout(300),pg.screenshot(path=SHOT+n+'.png'))
    st=lambda:api('/api/state')['view']
    ok('not chosen: all shows',pg.evaluate("e => getComputedStyle(document.querySelector(e)).display !== 'none'", 'nav [data-s=nfc]') and st()['mode']=='')
    # the first-time screens
    pg.evaluate("void window.viewFirstRun()"); shot('first')
    pg.click('.vw-pick:has-text("Custom")'); pg.click('dialog.vw-first .btn.primary'); pg.locator('.vw-tk input').nth(1).click(); pg.locator('.vw-grp summary').nth(1).click()
    pg.locator('.vw-ones label:has-text("TrueNAS") input').click()
    ok('group tick takes all, then part',pg.locator('.vw-tk input').nth(1).evaluate('e=>e.indeterminate')); shot('custom')
    pg.click('dialog.vw-first .btn.primary'); pg.wait_for_timeout(1200)
    ok('custom saved',st()['mode']=='basic' and sorted(st()['extras'])==['ha','nfc','routines','tail'])
    ok('extras show',pg.evaluate("e => getComputedStyle(document.querySelector(e)).display !== 'none'", 'nav [data-s=nfc]'))
    pg.evaluate("showSection('integrations')"); pg.wait_for_timeout(900); shot('integ')
    ok('basic hides',not kept('#inGithub') and not kept('#inNas') and not kept('#inMcp') and not kept('#inPermit') and kept('#inHa') and kept('#inTail'))
    pg.evaluate("showSection('home')"); pg.click('.vw-seg [data-m=advanced]'); pg.wait_for_timeout(900); pg.evaluate("showSection('integrations')"); pg.wait_for_timeout(500)
    ok('advanced shows',kept('#inGithub') and kept('#inNas'))
    pg.click('.vw-link'); shot('compare'); ok('compare rows',pg.locator('.vw-cmp tbody tr').count()>20); pg.click('.vw-cmp .btn')
    pg.hover('.vw-seg'); shot('hover')
    # warnings: not now leaves it off; accept switches it on, once
    pg.mouse.move(5,500); pg.evaluate("document.querySelector('#inMcp').open=true")
    pg.evaluate("document.querySelector('#mcOn').click()"); shot('warn'); pg.click('dialog.vw-warn .btn:has-text("Not Now")'); pg.wait_for_timeout(600)
    ok('not now',not api('/api/state')['mcp']['on'] and not pg.locator('#mcOn').is_checked())
    pg.evaluate("document.querySelector('#mcOn').click()"); pg.click('dialog.vw-warn .btn.primary'); pg.wait_for_timeout(1500)
    ok('accepted',api('/api/state')['mcp']['on'] and st()['warned']==['mcp'])
    # in Basic, what is on but hidden is said
    pg.evaluate("showSection('home')"); pg.click('.vw-seg [data-m=basic]'); pg.wait_for_timeout(1200); shot('basic'); ok('still on note',seen('.vw-note') and 'Claude on Your Bot' in pg.inner_text('.vw-note'))
    ok('extras kept',sorted(st()['extras'])==['ha','nfc','routines','tail'])
    # Calendar: the planner, then focus and breaks
    pg.evaluate("subTab('calendar', 0); showSection('calendar')"); pg.evaluate("subTab('calendar', 1)"); pg.wait_for_timeout(1500); shot('planner')
    ok('planner rows',all(x in pg.inner_text('#plList') for x in ['Ring the bank','Post the parcel','Team call']))
    pg.locator('.pl-row:has-text("Ring the bank") input').click(); pg.wait_for_timeout(1500)
    ok('ticked, kept struck',pg.locator('.pl-row.done:has-text("Ring the bank")').count()==1 and 'Ring the bank' not in json.dumps(api('/api/integrations')['day']['reminders']))
    pg.fill('#plWhat','Water the plants'); pg.click('#plSave'); pg.wait_for_timeout(1200); ok('added','Water the plants' in pg.inner_text('#plList'))
    pg.evaluate("document.querySelector('#inDay').open=true"); ok('planner settings',seen('#dyPage'))
    pg.evaluate("subTab('calendar', 2)"); pg.wait_for_timeout(500); shot('focus'); ok('focus and breaks',seen('#inFocus') and seen('#inMeeting') and seen('#inBreaks') and not seen('#calPlan'))
    pg.click('nav [data-s=device]'); pg.click('#subs-device button:nth-child(5)'); pg.wait_for_timeout(500); pg.evaluate("document.querySelector('#devApp').open=true"); shot('settings'); ok('ticks in settings',seen('#viewExtras .vw-grp'))
    pg.evaluate("document.documentElement.dataset.mode='dark'"); pg.evaluate("subTab('calendar', 0); showSection('calendar')"); pg.evaluate("subTab('calendar', 1)"); shot('planner-dark')
    pg.set_viewport_size({'width':800,'height':900}); shot('narrow')
    ok('no page errors '+str(er[:3]),not er)
