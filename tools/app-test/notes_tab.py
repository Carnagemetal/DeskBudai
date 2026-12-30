from helpers import ok, client
import json,urllib.request,urllib.error,time,asyncio,threading,websockets,datetime as D
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'
api=client(B)
got=[]
async def bot():
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":"deskbot","token":"test-token-123","bin":2})); await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.8.3","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got.append(json.loads(m))
threading.Thread(target=lambda:asyncio.run(bot()),daemon=True).start(); time.sleep(1)
# the Windows Companion, as the bridge sees it
desk=[]; say={}
async def companion():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as w:
        say.update(ws=w,loop=asyncio.get_running_loop()); await w.send(json.dumps({"t":"hello","name":"desktop","bin":2,"more":True,"token":"test-token-123"}))
        try:
            async for m in w:
                if isinstance(m,str): desk.append(json.loads(m))
        except websockets.ConnectionClosed: pass
def join(): threading.Thread(target=lambda:asyncio.run(companion()),daemon=True).start(); time.sleep(1)
def leave(): asyncio.run_coroutine_threadsafe(say['ws'].close(),say['loop']).result(); time.sleep(.5)
click=lambda **k: (asyncio.run_coroutine_threadsafe(say['ws'].send(json.dumps({'t':'desk_note',**k})),say['loop']).result(),time.sleep(.5))
stuck=lambda: ([m for m in desk if m['t']=='stickies'] or [None])[-1]
n=lambda **k: api('/api/notes',k)
now=D.datetime.now(); T=now.strftime('%Y-%m-%d'); file=lambda: json.load(open('/tmp/e2e/deskbot_notes.json'))
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1150},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('console',lambda m:er.append(m.text) if m.type=='error' else None)
    w=pg.wait_for_timeout; tx=pg.inner_text; saved=lambda: w(900)
    pg.goto(B); w(2500); pg.evaluate("showSection('notes')"); w(500); ok('empty',pg.is_visible('#nNone') and not pg.is_visible('#nCard'))
    # a list, by hand
    pg.click('#nL'); w(400); pg.keyboard.type('Client Launch'); w(200); pg.click('#nAdd')
    for t in ('Final mix approved','Send the invoice','Upload the masters'): pg.keyboard.type(t); pg.keyboard.press('Enter'); w(250)
    ok('typed',[t['text'] for t in file()[0]['tasks']]==['Final mix approved','Send the invoice','Upload the masters'] and file()[0]['name']=='Client Launch')
    ok('add keeps the keyboard',pg.evaluate('document.activeElement.id')=='nAdd')
    # a task's details
    pg.click('.tk:has-text("Send the invoice") .tx'); w(200); ok('remind waits for a deadline',pg.is_disabled('[data-k=from]'))
    pg.fill('[data-k=due]',T); w(200); pg.fill('[data-k=at]','23:59'); pg.press('[data-k=at]','Tab'); pg.select_option('[data-k=from]','120'); w(200); pg.select_option('[data-k=every]','30'); w(300)
    t=file()[0]['tasks'][1]; ok('deadline',(t['due'],t['at'],t['from'],t['every'])==(T,'23:59:00',120,30)); ok('shown','Due today 23:59' in tx('#nCard') and 'every 30 minutes' in tx('#nCard'))
    # leaving a field by pressing a button does both
    pg.fill('[data-k=note]','To Sam, not Alex'); pg.click('[data-k=up]'); w(400); t=file()[0]['tasks'][0]; ok('note and move in one click',(t['text'],t['note'])==('Send the invoice','To Sam, not Alex'))
    pg.click('.tk:has-text("Upload") .tx'); pg.fill('[data-k=mins]','25'); pg.click('[data-k=run]'); w(2200); ok('timer','Timer 24:5' in tx('#nCard')); pg.click('[data-k=run]'); w(300); ok('paused','Paused 24:5' in tx('#nCard')); pg.click('[data-k=run]'); w(300)
    # hearts, then a celebration for the last one
    got.clear(); pg.click('.tk:has-text("Final mix") .ck'); w(600); ok('hearts',[m['mood'] for m in got if m['t']=='mood']==[6] and not any(m['t']=='party' for m in got))
    # more of them
    pg.click('#nN'); w(400); pg.keyboard.type('Studio Ideas'); pg.fill('#nCard textarea','Try the reversed reverb\nAsk Sam about the strings'); saved(); ok('note',file()[0]['body'].startswith('Try the reversed'))
    pg.click('[data-k=turn]'); w(400); ok('into a list',len(file()[0]['tasks'])==2 and 'It was a note' in tx('#nMsg')); pg.click('#nMsg button'); w(400); ok('undone',file()[0]['kind']=='note' and file()[0]['body'].endswith('strings'))
    pg.click('#nS'); w(400); pg.keyboard.type('Wi-Fi engineer'); pg.fill('#nCard textarea','Comes Tuesday, between 9 and 12'); saved(); pg.click('[data-k=colb]'); w(300)
    n(op='add',kind='list'); i=api('/api/notes')['items'][0]['id']; n(op='set',id=i,name='Shopping',colour='y'); [n(op='task',id=i,text=t) for t in ('Dog food','Coffee')]; w(400); ok('changed elsewhere','Shopping' in tx('#nList'))
    pg.click('.ls:has-text("Shopping")'); w(300); got.clear(); pg.click('.tk:nth-of-type(2) .ck'); w(300); pg.click('.tk:nth-of-type(3) .ck'); w(1200); ok('finished list',any(m['t']=='party' for m in got))
    pg.click('[data-k=delete]'); w(400); ok('deleted','Shopping' not in tx('#nList')); pg.click('#nMsg button'); w(400); ok('back','Shopping' in tx('#nList'))
    # on the bot
    pg.click('.ls:has-text("Client Launch")'); w(300); got.clear(); pg.check('[data-k=bot]',force=True); w(1200)
    bd=[m for m in got if m['t']=='board' and m['id']=='notes']; ok('page on the bot',bd and bd[-1]['title']=='Client Launch' and bd[-1]['rows'][0]['v']=='Send the invoice'); ok('in the layout',api('/api/state')['layout']['order'][0]=='notes'); print(bd[-1]['rows'] if bd else '')
    pg.evaluate("document.querySelector('main').scrollTop=0"); pg.screenshot(path='/tmp/n1.png')
    # on the desktop: only the companion is told, all of them when it starts, and again when something changes
    everything=list(got); pg.click('.ls:has-text("Client Launch")'); w(300); ok('new stickies are there',[i['desk'] for i in file() if i['kind']=='sticky']==[True] and not any(i['desk'] for i in file() if i['kind']!='sticky')); ok('says what it needs','Windows only' in tx('.opts'))
    pg.check('[data-k=desk]',force=True); w(300); join(); s=stuck(); names=lambda s:sorted(i['name'] for i in s['items']); ok('sent when it starts',s and s['dark'] is False and names(s)==['Client Launch','Wi-Fi engineer'])
    cl=lambda s:[i for i in s['items'] if i['name']=='Client Launch'][0]; t=cl(s)['tasks']; ok('with its labels',[(x['due'],x['soon']) for x in t if x['text']=='Send the invoice']==[('Due today 23:59',True)] and [x for x in t if x['text']=='Upload the masters'][0]['ends']>time.time())
    k=[x['id'] for x in t if x['text']=='Send the invoice'][0]; c=cl(s)['id']; got.clear(); desk.clear(); click(do='tick',id=c,task=k,done=True); ok('ticked on the desktop',[x['done'] for x in cl(stuck())['tasks'] if x['id']==k]==[True] and pg.get_attribute(f'[data-k=c{k}]','aria-pressed')=='true'); ok('hearts for it',[m['mood'] for m in got if m['t']=='mood']==[6]); click(do='tick',id=c,task=k,done=False); ok('and back',not file()[[x['id'] for x in file()].index(c)]['tasks'][0]['done'])
    n_=len(desk); click(do='tick',id=c,task=k,done=False); time.sleep(3); ok('quiet when nothing changes',not [m for m in desk[n_:] if m['t']=='stickies'])
    click(do='tick',id=999,task=1,done=True); ok('gone meanwhile: told what there is',any(m['t']=='stickies' for m in desk[n_:])); before=file(); click(do='delete',id=c); click(op='delete',id=c); ok('nothing else can be asked for',file()==before)
    click(do='small',id=c,on=True); ok('small',cl(stuck())['small'] and file()[[x['id'] for x in file()].index(c)]['small']); click(do='small',id=c,on=False)
    pg.evaluate("S.desktop={...S.desktop,supported:true,on:false};drawNotes()"); ok('off: says so','is off: switch it on in its tab' in tx('.opts')); pg.evaluate("S.desktop.on=true;drawNotes()"); w(200); ok('running: no more to say','Windows Companion' not in tx('.opts').replace('matches the companion',''))
    pg.locator('.opts').scroll_into_view_if_needed(); pg.locator('#nUnder').screenshot(path='/tmp/n5.png')
    pg.click('[data-k=lookDark]'); w(800); ok('dark',stuck()['dark'] and api('/api/state')['desktop']['dark_stickies'] and pg.get_attribute('[data-k=lookDark]','aria-pressed')=='true'); pg.click('[data-k=lookColoured]'); w(800); ok('coloured',not stuck()['dark'])
    click(do='close',id=c); w(300); ok('closed, and kept',names(stuck())==['Wi-Fi engineer'] and any(i['id']==c and not i['desk'] for i in file()) and not pg.is_checked('[data-k=desk]'))
    ok('the bot never gets them',not any(m['t'] in('stickies','desk_note') for m in everything+got)); leave()
    # typing isn't disturbed by a change from elsewhere
    pg.click('.ls:has-text("Studio")'); w(300); pg.focus('#nCard textarea'); pg.keyboard.type('More '); n(op='set',id=i,name='Food'); w(300); pg.keyboard.type('here '); saved(); ok('typing kept',pg.evaluate("document.activeElement.tagName")=='TEXTAREA' and 'More here' in file()[[x['name'] for x in file()].index('Studio Ideas')]['body'])
    pg.click('.ls:has-text("Client")'); w(200); pg.click('.tk:has-text("Send") .tx'); w(300); pg.evaluate("document.documentElement.dataset.mode='dark'"); pg.screenshot(path='/tmp/n2.png'); pg.evaluate("document.documentElement.dataset.mode='light'")
    pg.set_viewport_size({'width':560,'height':1000}); w(300); pg.evaluate("document.querySelector('main').scrollTop=0"); pg.screenshot(path='/tmp/n3.png'); ok('narrow',pg.evaluate("document.querySelector('main').scrollWidth<=document.querySelector('main').clientWidth")); pg.set_viewport_size({'width':1211,'height':1150})
    # the calendar has it, and ticks it off
    pg.evaluate("subTab('calendar', 0); showSection('calendar')"); w(1500); r=pg.locator('.cal-row',has_text='Send the invoice'); ok('in the calendar',r.count()==1); pg.screenshot(path='/tmp/n4.png'); r.get_by_text('›').click(); w(600); ok('opened from there',pg.is_visible('#s-notes') and pg.input_value('[data-k=text]')=='Send the invoice')
    pg.evaluate("subTab('calendar', 0); showSection('calendar')"); w(800); r.get_by_text('✓').click(); w(700); ok('ticked there','Deadline, done' in r.inner_text())
    pg.evaluate("showSection('pb'); "); w(400); pg.locator('#pbThumbs .morepages').count() and pg.click('#pbThumbs .morepages'); pg.click('.thumb[data-id=notes]'); w(300); ok('preview',pg.evaluate("notesRows()[0]")=='Client Launch')
    # a reminder and a timer, really waited for. The clock is by the minute, so the deadline is the next one
    soon=(D.datetime.now()+D.timedelta(minutes=1)).replace(second=0); i=n(op='add',kind='list')['id']; k=n(op='task',id=i,text='Ring the bank')['task']; got.clear()
    n(op='edit',id=i,task=k,due=soon.strftime('%Y-%m-%d'),at=soon.strftime('%H:%M'),**{'from':0},how='say'); k2=n(op='task',id=i,text='Tea')['task']; n(op='timer',id=i,task=k2,do='start',mins=1)
    time.sleep(66); said=[m.get('text') for m in got if m['t'] in('toast','reply')]; print(said); kn=[(m['title'],m['line'],m['hard']) for m in got if m['t']=='knock']; ok('knocked once',kn==[('Ring the bank','Due now',True)]); ok('no message too',not any('Ring the bank' in (s or '') for s in said)); ok('timer ended',sum("Time's up: Tea" in (s or '') for s in said)==1)
    log=open('/tmp/e2e/bridge.log').read(); ok('nothing in the log',not any(s in log for s in('bank','invoice','reverb','Tea','Tuesday','Launch'))); print('bad:',n(op='tick',id=i,task=999),n(op='set',id=i,due='x'))
    ok('no errors',[e for e in er if '400' not in e]==[]); print(er)
