# The Chat Box Animations panel on the Windows Companion's page: each choice reaches the companion, and Reset
# To Defaults puts them all back. And what has happened (a timer, an alarm, a task that's due) is told to the companion.
import json,asyncio,threading,websockets,time,os,datetime
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; got=[]; news=[]; back=[]; OUT=os.environ.get('SHOT','/tmp')
USUAL={'on':True,'sounds':True,'chance':25,'news':100,'pick':0,'repeat':True,'skip':True,'full':True,'windows':True,'speed':100,'likes':[],'dislikes':[],'off':[]}
async def desk():
    async with websockets.connect("ws://127.0.0.1:8797",max_size=None) as ws:
        await ws.send(json.dumps({"t":"hello","token":"test-token-123","name":"desktop","bin":2}))
        state=dict(USUAL)
        await ws.send(json.dumps({"t":"desk_state","size":280,"anim":state,"mics":[]}))
        async def say():
            while True:
                while back: await ws.send(json.dumps(back.pop(0)))
                await asyncio.sleep(.1)
        talk=asyncio.create_task(say())
        async for m in ws:
            if not isinstance(m,str): continue
            m=json.loads(m)
            if m.get('t')=='news': news.append(m)
            if m.get('t')!='desk_set': continue
            got.append(m); changed=False
            for k,v in m.items():
                if k.startswith('anim_') and k!='anim_play': state[k[5:]]=v; changed=True
            if changed: await ws.send(json.dumps({"t":"desk_state","size":280,"anim":state,"mics":[]}))
threading.Thread(target=lambda: asyncio.run(desk()),daemon=True).start(); time.sleep(1.5)
def told(k): return [m[k] for m in got if k in m][-1]
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1300,'height':1600}); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    def show(): pg.goto(B); pg.wait_for_timeout(1500); pg.evaluate("showSection('companion')"); pg.evaluate("subTab('companion', 3)"); pg.evaluate("anOld.hidden = false; document.querySelectorAll('#anOld > details').forEach((d) => d.open = true); if (!anEach.checked) anEach.click(); document.querySelectorAll('#anAll details').forEach((d) => d.open = true)"); pg.wait_for_timeout(400)
    def press(sel): pg.click(sel); pg.wait_for_timeout(500)
    def slide(id,v): pg.evaluate(f"const e=document.getElementById('{id}');e.value={v};e.dispatchEvent(new Event('input'))"); pg.wait_for_timeout(700)
    def part(p): return f':is(#an-chat,#an-news) details[data-part={p}]'
    def pill(p): return pg.inner_text(part(p)+' summary .pill')
    def open_part(p): pg.evaluate("p=>document.querySelector(p).open=true",part(p)); pg.wait_for_timeout(150)
    show(); assert pg.locator('#anAll [data-anim^=part-]').count()==32 and pg.locator('#anAll .line:has(.play[data-anim])').count()==140 and pg.is_checked('#animOn') and pg.is_checked('#animSounds')
    assert pg.locator('#an-chat [data-anim^=part-]').count()==6 and pg.locator('#an-news [data-anim^=part-]').count()==26
    assert pill('clear')=='All 9 On' and pill('think')=='All 4 On' and pg.inner_text('#animOften')=='About 1 in 4' and pg.inner_text('#animNewsOften')=='Every time'
    # the sliders, and how to pick
    slide('animChance',60); assert told('anim_chance')==60 and pg.inner_text('#animOften')=='About 6 in 10'
    slide('animNews',0); assert told('anim_news')==0 and pg.inner_text('#animNewsOften')=='Never'
    slide('animSpeed',150); assert told('anim_speed')==150
    press('#animSpeedReset'); assert told('anim_speed')==100 and pg.inner_text('#animFast')=='100%, as it comes'
    press('#animPick [data-v="2"]'); assert told('anim_pick')==2
    # one that's liked isn't disliked as well
    open_part('clear'); press('[data-anim=like-T8]'); assert told('anim_likes')==['T8']
    press('[data-anim=dislike-T8]'); assert told('anim_dislikes')==['T8'] and told('anim_likes')==[] and pill('clear')=='8 Of 9 On'
    press('[data-anim=dislike-K5]'); assert told('anim_dislikes')==['T8','K5'] and pill('clear')=='7 Of 9 On'
    press('[data-anim=dislike-K5]'); press('[data-anim=like-T1]')
    pg.set_viewport_size({'width':1300,'height':3900})
    for t in ('light','dark'):
        pg.emulate_media(color_scheme=t); pg.wait_for_timeout(300); pg.locator('#anAll').screenshot(path=f'{OUT}/anim-{t}.png')
    pg.set_viewport_size({'width':1300,'height':1600})
    # a whole occasion off, and on again
    press(part('door')+' summary .switch'); assert told('anim_off')==['door'] and pill('door')=='Off'
    press(part('timer')+' summary .switch'); press(part('door')+' summary .switch'); assert told('anim_off')==['timer']
    # Play: a film, an older one, and a way the box moves
    press('[data-anim=play-T1]'); assert told('anim_play')=='T1'
    press('[data-anim=play-K3]'); assert told('anim_play')=='K3'
    open_part('moves'); press('[data-anim=play-M3]'); assert told('move_play')==3
    press('label:has(#animSkip)'); assert told('anim_skip') is False
    press('label:has(#animSounds)'); assert told('anim_sounds') is False
    # what can't be is left out
    assert pg.evaluate("api('/api/desktop',{anim_likes:['T2','nope',7,'T2'],anim_off:['timer','T2'],anim_play:'nope'}).then(()=>1)")==1
    pg.wait_for_timeout(400); assert told('anim_likes')==['T2'] and told('anim_off')==['timer'] and told('anim_play')=='K3'
    # it's all there after a fresh look, and found by a search
    show(); assert pg.input_value('#animChance')=='60' and not pg.is_checked('#animSkip') and not pg.is_checked('#animSounds') and pg.get_attribute('[data-anim=dislike-T8]','aria-pressed')=='true' and pill('timer')=='Off'
    press('#animReset'); assert all(told('anim_'+k)==v for k,v in USUAL.items()), {k:told('anim_'+k) for k in USUAL}
    assert pill('clear')=='All 9 On' and pill('timer')=='All 4 On'
    # what has happened, for the chat box
    def told_of(f,secs=5):
        end=time.time()+secs
        while time.time()<end:
            l=[n for n in news if f(n)]
            if l: return l[0]
            pg.wait_for_timeout(100)
        raise AssertionError(news)
    def post(path,body): return pg.evaluate("([p,b])=>api(p,b)",[path,body])
    back.append({'t':'timer_done'}); n=told_of(lambda n: n['head']=='TIMER'); assert n['kind']=='timer' and n['btn']==[]
    post('/api/calendar',{'kind':'alarm','title':'Bins','start':(datetime.datetime.now()+datetime.timedelta(seconds=4)).strftime('%Y-%m-%dT%H:%M:%S')})
    n=told_of(lambda n: n['head']=='ALARM',75); assert n['kind']=='timer' and n['alert'] and n['text'].startswith('Bins\n')
    # a task that's due can be ticked off there, once
    post('/api/notes',{'op':'add','kind':'list'}); l=pg.evaluate("api('/api/notes')")['items'][0]['id']; post('/api/notes',{'op':'task','id':l,'text':'Send the invoice'})
    task=lambda: pg.evaluate("api('/api/notes')")['items'][0]['tasks'][0]
    at=datetime.datetime.now()+datetime.timedelta(minutes=1); post('/api/notes',{'op':'edit','id':l,'task':task()['id'],'due':at.strftime('%Y-%m-%d'),'at':at.strftime('%H:%M'),'from':0})
    n=told_of(lambda n: n['kind']=='reminder',75); assert n['btn']==['Done'] and n['text'].startswith('Send the invoice\nDue') and not task()['done']
    back.append({'t':'news_tap','id':n['id'],'b':1}); pg.wait_for_timeout(400); assert not task()['done']
    back.append({'t':'news_tap','id':n['id'],'b':0}); pg.wait_for_timeout(600); assert task()['done']
    back.append({'t':'film_sound','id':'T1','part':0,'speed':100,'others':2,'pressed':None}); back.append({'t':'film_sound','id':'zz','part':9}); pg.wait_for_timeout(500)
    back.append({'t':'timer_done'}); pg.wait_for_timeout(600); assert len([n for n in news if n['head']=='TIMER'])==2
    # in a narrow window nothing sticks out
    pg.set_viewport_size({'width':900,'height':900}); pg.wait_for_timeout(300); open_part('clear'); open_part('party')
    wide=pg.evaluate("[...document.querySelectorAll('#anAll, #anAll *')].filter(e=>e.offsetParent&&e.getBoundingClientRect().right>anAll.getBoundingClientRect().right+1).map(e=>e.id||e.textContent.slice(0,30))"); print(pg.evaluate("(()=>{const t=[...anAll.querySelectorAll('.line .toolbar')].find(e=>e.offsetParent&&e.getBoundingClientRect().right>anAll.getBoundingClientRect().right+1); if(!t) return ''; const o=[]; for(let e=t;e&&e!==anAll.parentElement;e=e.parentElement){const r=e.getBoundingClientRect(); o.push([e.tagName,e.className,Math.round(r.left),Math.round(r.width),getComputedStyle(e).display,getComputedStyle(e).flexWrap])} return JSON.stringify(o)})()"))
    assert not wide,wide
    assert not errs,errs; print('ok'); b.close()
