# Quiet Hours, the Morning Briefing and Search Settings: tools/app-test/run.sh evenings.py   (SHOTS=dir saves pictures)
from helpers import ok, client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,os,datetime as D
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
last=lambda t: next((m for m in reversed(got) if m.get('t')==t),{})
S=lambda: api('/api/state')
shots=os.environ.get('SHOTS')
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1000},locale='en-GB',device_scale_factor=2 if shots else 1); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout
    def shot(n):
        if not shots: return
        for m in ('light','dark'):
            pg.evaluate("m=>document.documentElement.dataset.mode=m",m)
            pg.set_viewport_size({'width':1211,'height':1000}); h=pg.evaluate("(()=>{const m=document.querySelector('main');return m.scrollHeight+m.getBoundingClientRect().top+24})()")
            pg.set_viewport_size({'width':1211,'height':max(1000,min(int(h),2200))}); w(300); pg.screenshot(path=f'{shots}/{n} ({m}).png')
        pg.set_viewport_size({'width':1211,'height':1000})
    go=lambda t,n: (pg.evaluate("([t,n])=>{subTab(t,n);showSection(t);subTab(t,n)}",[t,n]),w(500))
    pg.goto(B); w(2500)

    # ---- quiet hours
    go('calendar',8); Q=pg.locator('#vQuiet')
    ok('under Organiser',pg.get_attribute('nav button[data-s=organiser]','aria-current')=='page' and pg.inner_text('#s-calendar h1')=='Quiet Hours')
    pg.evaluate("()=>{showSection('home');subTab('voice',4);showSection('voice')}"); w(300); ok('an old link still finds it',Q.is_visible() and pg.locator('#subs-organiser [data-e="calendar:8"]').get_attribute('aria-current')=='true')
    ok('its page takes the full width',Q.is_visible() and not pg.locator('aside').is_visible())
    ok('off to begin with',S()['quiet']['on'] is False and S()['quiet']['ends'] is None)
    Q.get_by_role('button',name='For 1 Hour').click(); w(700)
    m=last('quiet'); ok('quiet for an hour: the bot is told how long and how loud',m.get('on') and 3500<m['secs']<=3600 and m['vol']==20 and m['cues'] and m['knock'] and not m['alarms'] and m['dim'])
    ok('and the page says so',Q.locator('.pill').first.inner_text()=='On Now' and 'On now until' in Q.inner_text())
    n=len(got); api('/api/day/remind',{'text':'water the moss','at':''}); api('/api/calendar',{'kind':'event','title':'Standup','start':(D.datetime.now()+D.timedelta(minutes=5)).strftime('%Y-%m-%dT%H:%M:%S'),'end':(D.datetime.now()+D.timedelta(minutes=35)).strftime('%Y-%m-%dT%H:%M:%S')})
    api('/api/calendar',{'kind':'alarm','title':'Tea','start':(D.datetime.now()+D.timedelta(seconds=3)).strftime('%Y-%m-%dT%H:%M:%S')}); w(8000)
    ok('an alarm still rings',any('Tea' in x.get('text','') for x in got[n:]) and any(x.get('t')=='beep' for x in got[n:]))
    api('/api/config',{'quiet':{'alarms':False}}); w(500); n=len(got); ok('told of the change',last('quiet').get('alarms') is True)
    api('/api/calendar',{'kind':'alarm','title':'Oven','start':(D.datetime.now()+D.timedelta(seconds=3)).strftime('%Y-%m-%dT%H:%M:%S')}); w(8000)
    ok('unticked, it shows without a sound',any('Oven' in x.get('text','') for x in got[n:]) and not any(x.get('t')=='beep' for x in got[n:]))
    first=S()['bots']['list'][0]['id']; api('/api/config',{'quiet':{'off':[first]}}); w(500); ok('a bot that is left out is not quiet',last('quiet').get('on') is False)
    api('/api/config',{'quiet':{'off':[],'alarms':True}}); w(500)
    Q.get_by_role('button',name='End It Now').click(); w(600); ok('ended by hand',last('quiet').get('on') is False and S()['quiet']['ends'] is None)
    # the timetable: it's nine in the morning in here
    Q.get_by_label('Until',exact=True).fill('11:30'); Q.get_by_label('Until',exact=True).blur(); w(300); Q.locator('.switch').first.click(); w(900)
    ok('on by its timetable',last('quiet').get('on') is True and S()['quiet']['until']=='11:30')
    shot('Quiet Hours')
    Q.get_by_role('button',name='End It Now').click(); w(600); ok('ended early, it stays off until the next night',last('quiet').get('on') is False and S()['quiet']['on'])
    Q.locator('.ev-days .btn').first.click(); w(500); ok('a night can be left out',S()['quiet']['days'][0] is False)
    go('bots',0); pg.locator('.btabs .chip',has_text='Health').click(); w(700); ok("the Bots tab says these are used instead of its own",'Not in Quiet Hours, 22:00 to 11:30' in pg.locator('#s-bots').inner_text())
    api('/api/config',{'quiet':{'on':False,'days':[True]*7,'until':'07:00'}})
    ok('a bad time is refused','error' in api('/api/config',{'quiet':{'from':'25:99'}}))

    # ---- the briefing
    go('calendar',7); w(1200); R=pg.locator('#calBrief')
    text=lambda: R.locator('.ev-say').inner_text()
    ok('its preview: '+text(),text().startswith('Good ') and "Don't forget: water the moss." in text() and 'Standup' in text())
    R.get_by_label('Reminders, bot').uncheck(); w(1200); ok('unticked, it is left out',"water the moss" not in text() and 'reminders' not in S()['day']['brief']['bot'] and 'reminders' in S()['day']['brief']['desk'])
    R.get_by_label('Reminders, bot').check(); R.get_by_label('Your own line',exact=True).fill('Take your tablets'); R.get_by_label('Your own line',exact=True).blur(); R.get_by_label('Your Own Line, bot').check(); w(1200)
    ok('your own line comes last',text().endswith('Take your tablets.'))
    g=R.get_by_label('Move Your Own Line'); g.focus()
    for _ in range(9): pg.keyboard.press('ArrowUp'); w(60)
    w(1200); ok('moved to the top with the arrow keys',text().startswith('Take your tablets. Good ') and S()['day']['brief']['order'][0]=='line')
    a=R.get_by_label('Move Calendar').bounding_box(); z=R.locator('.ev-row[data-p=line]').bounding_box()
    pg.mouse.move(a['x']+8,a['y']+8); pg.mouse.down(); pg.mouse.move(a['x']+8,a['y']-60,steps=6); pg.mouse.move(z['x']+20,z['y']+4,steps=14); pg.mouse.up(); w(1200)
    ok('dragged above it '+str(S()['day']['brief']['order'][:3]),S()['day']['brief']['order'][0]=='calendar')
    R.get_by_label('How much of the calendar').select_option('count'); w(1200); ok('only how many','thing' in text() and 'Standup' not in text())
    n=len(got); R.get_by_role('button',name='Hear It').click(); w(2500); ok('Hear It says it or says why not',any(x.get('t')=='say' for x in got[n:]) or R.locator('.err').count()==1)
    R.locator('.switch').nth(1).click(); w(500); ok('at a set time',S()['day']['brief']['timed'])
    api('/api/config',{'day':{'brief':{'order':['greeting'],'cal':'every'}}}); pg.reload(); w(2500); go('calendar',7); w(1200)
    ok('the rest of an order is filled in',len(S()['day']['brief']['order'])==10)
    shot('Morning Briefing')
    ok('nothing odd gets in','error' in api('/api/config',{'day':{'brief':{'cal':'all'}}}))

    # ---- search
    X=pg.locator('#settingsSearch'); P=pg.locator('#ssPop'); X.fill('wake'); w(500)
    ok('found: '+P.locator('.ss-n').inner_text(),P.is_visible() and P.locator('.ss-r').count()>1 and 'Sound ▸' in P.inner_text())
    shot('Search Settings') if not shots else [ (pg.evaluate("m=>document.documentElement.dataset.mode=m",m),w(300),pg.screenshot(path=f'{shots}/Search Settings ({m}).png')) for m in ('light','dark')]
    X.fill('quiet hours'); w(300); X.press('Enter'); w(900); ok('Enter goes to the first',Q.is_visible())
    X.fill('little sounds'); w(300); ok('the old name finds the new','Notification Sounds' in P.inner_text())
    X.fill('daily briefing'); w(300); ok('and the briefing','Morning Briefing' in P.inner_text())
    X.fill('text size'); w(300); P.locator('.ss-r').first.click(); w(900); ok('a setting inside a fold is shown',pg.locator('#textSize').is_visible())
    X.fill('dnd'); w(300); ok('other words for it','Quiet Hours' in P.inner_text())
    X.fill('zzzz'); w(300); ok('nothing found says so','Nothing matches' in P.inner_text()); X.press('Escape'); w(200); ok('Escape shuts it',not P.is_visible() and X.input_value()=='')
    X.fill('nfc'); w(300); had=P.locator('.ss-r').count(); X.press('Escape'); api('/api/config',{'view':{'mode':'basic','extras':[]}}); pg.reload(); w(2500); X.fill('nfc tags'); w(400)
    ok('what Basic hides is not found',had>0 and P.locator('.ss-r').count()==0); X.press('Escape')
    every=pg.evaluate("""async()=>{const b=document.getElementById('settingsSearch'),out=[];for(const q of ['a','e','i','o','u','s','t']){b.value=q;b.oninput();out.push(document.querySelector('.ss-n').textContent.split(' ')[0])}b.value='';b.oninput();return out}""")
    ok('it knows a good many '+str(every),max(map(int,every))>150)
    pg.set_viewport_size({'width':800,'height':900}); go('calendar',8); w(300); ok('narrow: nothing sticks out',pg.evaluate("document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth+1"))
    ok('no errors '+str(er[:5]),not er)
