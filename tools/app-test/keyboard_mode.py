# Keyboard Mode in the app, and what the bot and the Companion are told: tools/app-test/run.sh keyboard_mode.py   (SHOTS=dir saves pictures)
import json,os,time,asyncio,threading,urllib.request,urllib.error,websockets
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'
def api(p,b=None):
    r=urllib.request.Request(B+p,json.dumps(b).encode() if b is not None else None,{'Content-Type':'application/json','X-Deskbot':'1','Origin':B})
    try: return json.load(urllib.request.urlopen(r,timeout=30))
    except urllib.error.HTTPError as e: return {'error':e.read().decode()}
bad=[]; got={'deskbot':[],'desktop':[]}
def ok(what,x):
    print('ok  ' if x else 'FAIL',what)
    if not x: bad.append(what)
async def dev(name):
    w=await websockets.connect("ws://127.0.0.1:8797",max_size=None)
    await w.send(json.dumps({"t":"hello","name":name,"token":"test-token-123","bin":2}))
    if name=='deskbot': await w.send(json.dumps({"t":"settings","volume":55,"brightness":82,"wake_word":True,"theme":2,"eye":-1,"version":"0.9.32","glide":0,"ota":True,"motion":True,"screen_off":10,"cues":True}))
    async for m in w:
        if isinstance(m,str): got[name].append(json.loads(m))
async def both(): await asyncio.gather(dev('deskbot'),dev('desktop'))
def last(who):
    l=[m for m in got[who] if m.get('t') in('hello_ok','pages')]; return l[-1] if l else {}
def keys(who):
    out={}
    def walk(l):
        for b in l: out[b['id']]=b.get('keys'); walk(b.get('buttons',[]))
    for p in last(who).get('pages',[]): walk(p['buttons'])
    return out
K=lambda id,label,keys,**x: {"id":id,"label":label,"icon":"","action":{"type":"key","keys":keys,**x}}
A=lambda id,label,**a: {"id":id,"label":label,"icon":"","action":a}
PAGES=[{"title":"Media","buttons":[K("a","Play / pause","playpause"),K("b","Next","nexttrack"),K("c","Previous","prevtrack"),K("d","Mute","volumemute"),A("e","Volume up",type="volume",step=10),A("f","Volume down",type="volume",step=-10)]},
 {"title":"Work","buttons":[K("g","Copy","ctrl+c"),A("h","Lock PC",type="lock"),A("i","Timer 5 min",type="timer",minutes=5),A("j","New chat",type="reset_chat"),K("k","Teams mute","ctrl+shift+m",app="ms-teams"),A("l","More",type="folder",buttons=[K("m","Paste","ctrl+v"),A("n","Mic",type="mic_mute")])]}]
r=api('/api/config',{"pages":PAGES,"layout":{"order":["stats","p0","p1","settings"],"start":"face"}}); ok('pages saved','error' not in r)
threading.Thread(target=lambda:asyncio.run(both()),daemon=True).start(); time.sleep(1.5)
ok('off to start with: nothing about keys', last('deskbot').get('away') is False and not any(keys('deskbot').values()))
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]
    pg=b.new_page(viewport={'width':1211,'height':860},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    shot=lambda n: (pg.wait_for_timeout(300), os.environ.get('SHOTS') and pg.screenshot(path=f"{os.environ['SHOTS']}/{n}.png",full_page=True))
    pg.goto(B); pg.wait_for_timeout(2000); api('/api/config',{"view":{"mode":"basic"}}); pg.wait_for_timeout(800)
    pg.evaluate("showSection('pb')"); pg.wait_for_timeout(500)
    sub=lambda t: (pg.click(f'#subs-pb button:has-text("{t}")'), pg.wait_for_timeout(500))
    sub('Keyboard Mode')
    ok('its own page, in Basic', pg.is_visible('#kbBox') and not pg.is_visible('#pbCols') and not pg.is_visible('#pbSide') and not pg.is_visible('#pbH'))
    counts=pg.eval_on_selector_all('.kb-pages h3 small','l=>l.map(x=>x.textContent)'); ok('counts '+str(counts), counts==['All 6 Work','3 of 6 Work'] and pg.locator('.kb-bot').first.is_visible())
    ok('greyed', pg.eval_on_selector_all('.kb-bot .no','l=>l.map(x=>x.firstChild.textContent)')==['Timer 5 min','New chat','Teams mute']); shot('off')
    flip=lambda: (pg.click('#kbBox .switch'), pg.wait_for_timeout(500))
    flip(); shot('warning'); pg.click('dialog.vw-warn .btn:has-text("Not Now")'); pg.wait_for_timeout(500)
    ok('not now leaves it off', not api('/api/state')['keyboard']['on'] and not pg.is_checked('#kbOn'))
    flip(); pg.click('dialog.vw-warn .btn.primary'); pg.wait_for_timeout(1500)
    ok('accepted: on', api('/api/state')['keyboard']['on'] and pg.is_checked('#kbOn'))
    k=keys('deskbot'); ok('the bot has the keys '+str(k), last('deskbot')['away'] is True and k=={'a':'c00cdx1','b':'c00b5x1','c':'c00b6x1','d':'c00e2x1','e':'c00e9x5','f':'c00eax5','g':'k0106','h':'k080f','i':None,'j':None,'k':None,'l':None,'m':'k0119','n':None})
    ok('the Companion has none', not any(keys('desktop').values()) and not any(m.get('away') for m in got['desktop']))
    flip(); ok('off again, no warning', not api('/api/state')['keyboard']['on'] and last('deskbot')['away'] is False and not any(keys('deskbot').values()))
    flip(); ok('and on, no second warning', api('/api/state')['keyboard']['on'] and last('deskbot')['away'] is True)
    # a change to the buttons reaches it, and the preview
    PAGES[1]['buttons'][2]=K("i","Paste","ctrl+v"); api('/api/config',{"pages":PAGES}); pg.wait_for_timeout(1200)
    ok('a changed button', keys('deskbot')['i']=='k0119' and pg.locator('.kb-pages h3 small').nth(1).text_content()=='4 of 6 Work'); 
    pg.evaluate("document.documentElement.dataset.mode='dark'"); shot('on-dark')
    # a bot that mayn't change the PC doesn't get it
    n=api('/api/bots',{"op":"set","id":"main","pc":False}); pg.wait_for_timeout(800)
    ok('not for a bot that may not change the PC '+str(n)[:80], last('deskbot')['away'] is False and not any(keys('deskbot').values()))
    n=api('/api/bots',{"op":"set","id":"main","pc":True}); pg.wait_for_timeout(800); ok('and back', last('deskbot')['away'] is True)
    sub('Windows Companion'); ok('the others still show', pg.is_visible('#pbH') and not pg.is_visible('#kbBox'))
    sub('Keyboard Mode'); pg.evaluate("showSection('home')"); pg.wait_for_timeout(300); pg.evaluate("showSection('pages')"); pg.wait_for_timeout(500)
    ok('a link to the pages shows the pages', pg.is_visible('#pbCols') and not pg.is_visible('#kbBox'))
    # ---- the page editor: Full Mode or Keyboard Mode, and which of them a page shows in ----
    BOTH=[{"title":"Work","buttons":[K("w1","Copy","ctrl+c"),K("w2","Paste","ctrl+v"),A("w3","Lock",type="lock"),A("w4","Focus 25",type="timer",minutes=25),A("w5","Desk Light",type="home_assistant",cmd="toggle",entity="light.desk"),K("w6","Teams Mute","ctrl+shift+m",app="ms-teams")]},PAGES[0],
     {"title":"Presenting","buttons":[K("s1","Next Slide","right"),K("s2","Back a Slide","left"),K("s3","Start Show","f5"),K("s4","End Show","esc"),A("s5","Volume Up",type="volume",step=5),A("s6","Volume Down",type="volume",step=-5)]}]
    ICON={"w1":"clip","w2":"clip","w3":"lock","w4":"timer","w5":"info","w6":"mic","a":"play","b":"next","c":"prev","d":"mute","e":"vol+","f":"vol-","s1":"right","s2":"left","s3":"screen","s4":"stop","s5":"vol+","s6":"vol-"}
    for q in BOTH:
        for x in q["buttons"]: x["icon"]=ICON[x["id"]]
    r=api('/api/config',{"pages":BOTH,"layout":{"order":["p0","p1","p2","settings"],"start":"p2"},"view":{"mode":"advanced"}}); ok('three pages '+str(r)[:80],'error' not in r)
    order=lambda who: ([m for m in got[who] if m.get('t')=='layout' or m.get('layout')] or [{}])[-1]
    lay=lambda who: (lambda m: m.get('layout',m))(order(who)); kept=lambda: last('deskbot').get('kept')
    pg.reload(); pg.wait_for_timeout(2000); asked=[]; pg.on('request',lambda q:asked.append(q.url) if q.url.endswith('/api/keyboard/works') else None)
    pg.evaluate("showSection('pb')"); pg.wait_for_timeout(1200)
    ok('one request for every button '+str(len(asked)), len(asked)==1)
    pick=lambda i: (pg.click(f'#pbThumbs .thumb[data-id="{i}"]'), pg.wait_for_timeout(400))
    mode=lambda v: (pg.click(f'#kmCard button[data-v="{v}"]'), pg.wait_for_timeout(400))
    showin=lambda v: (pg.click(f'#kmIn button[data-v="{v}"]'), pg.wait_for_timeout(1300))
    tags=lambda: pg.eval_on_selector_all('#pbThumbs .km-tag','l=>l.map(x=>x.textContent)')
    pick('p0')
    ok('Full Mode: marks on what works', pg.locator('#slots .slot:has(.km-mark)').count()==3 and pg.locator('#slots .km-no').count()==0 and not pg.is_visible('#kmBot') and not pg.is_visible('#kmPick'))
    ok('each page is for both '+str(tags()), tags()==['Both']*3 and pg.get_attribute('#kmIn button[data-v="both"]','aria-pressed')=='true')
    ok('and so on the bot '+str(lay('deskbot')), lay('deskbot')['order']==["p0","p1","p2","settings"] and kept()=={"order":["p0","p1","p2","settings"],"start":"p2"})
    # only in Keyboard Mode
    pick('p2'); showin('keyboard')
    ok('tag '+str(tags()), tags()==['Both','Both','Keyboard Only'] and api('/api/state')['pages'][2]['show_in']=='keyboard')
    ok('Full Mode leaves it out '+str(lay('deskbot')), lay('deskbot')['order']==["p0","p1","settings"] and lay('deskbot')['start']=='face')
    ok('Keyboard Mode has it '+str(kept()), kept()=={"order":["p0","p1","p2","settings"],"start":"p2"})
    ok('every page keeps its number', [x['title'] for x in last('deskbot')['pages']]==['Work','Media','Presenting'] and keys('deskbot')['s3']=='k003e')
    ok('never on the Companion '+str(lay('desktop')), lay('desktop')['order']==["p0","p1","settings"] and last('desktop').get('kept') is None)
    ok('it can\'t be shown on a connected bot', pg.is_disabled('#pbOnBot') and 'only in Keyboard Mode' in pg.text_content('#kmCount'))
    def pics(look):
        pg.evaluate(f"document.documentElement.dataset.mode='{look}'")
        for n,m,i,w,h in (('1 Full Mode','full','p0',1280,1290),('2 Keyboard Mode','keyboard','p0',1560,1420),('3 Keyboard Mode Only page','keyboard','p2',1560,1420)):
            pg.set_viewport_size({'width':w,'height':h}); pick(i); mode(m); pg.wait_for_timeout(400); pg.mouse.move(0,0); pg.screenshot(path=f"{os.environ['SHOTS']}/{n} ({look}).png")
    if os.environ.get('SHOTS'): pics('light'); pics('dark'); pg.set_viewport_size({'width':1211,'height':860})
    # looking at Keyboard Mode
    pick('p0'); mode('keyboard')
    why=pg.eval_on_selector_all('#slots .km-why','l=>l.map(x=>x.textContent)'); ok('greyed, with why '+str(why), why==['Needs the app','Needs Home Assistant','Only for Teams'])
    ok('how many work '+pg.text_content('#kmCount'), pg.text_content('#kmCount').startswith('3 of 6 Work') and pg.is_visible('#kmBot canvas') and pg.locator('#slots .km-mark').count()==0)
    ok('looking doesn\'t change the bot', api('/api/state')['keyboard']['on'] and lay('deskbot')['order']==["p0","p1","settings"])
    n=pg.text_content('#kmPick b'); yes,every=map(int,n.split(' of ')); cats=pg.eval_on_selector_all('#libCats .cat','l=>l.map(x=>x.textContent)')
    ok(f'the picker: {n}, {cats}', 20<yes<every and every>400 and 'Windows' in cats and 'Timers' not in cats and pg.locator('#libTiles .km-no').count()==0)
    # every tile listed is one the bridge makes keys for, and none of those is missing: put to the bridge one group at a time
    all_=pg.evaluate("LIB.flatMap(c=>c[1].map(x=>x[2]))"); said=pg.evaluate("a=>api('/api/keyboard/works',{actions:a})",all_); ok('as the bridge says', sum(x=='' for x in said)==yes and len(said)==every)
    pg.fill('#libFind','a'); pg.wait_for_timeout(200); found=pg.locator('#libTiles .tile').count(); pg.click('#kmPick .btn'); pg.wait_for_timeout(200)
    ok('Show All', pg.locator('#libTiles .tile').count()>found and pg.locator('#libTiles .km-no').count()>0 and pg.text_content('#kmPick .btn')=='Show Only Those'); pg.click('#kmPick .btn'); pg.fill('#libFind','')
    # a button that's put on is known straight away, and is the one that was clicked although others are left out of the list
    pg.click('#slots .slot >> nth=3'); pg.click('#libCats .cat:has-text("Editing")'); t=pg.locator('#libTiles .tile').nth(1); name=t.text_content(); t.click(); pg.wait_for_timeout(1500)
    ok('put on: '+name, api('/api/state')['pages'][0]['buttons'][3]['label']==name and pg.text_content('#kmCount').startswith('4 of 6 Work') and bool(keys('deskbot')['w4']))
    # only in Full Mode
    showin('full'); ok('Full Mode Only '+str(tags()), tags()==['Full Only','Both','Keyboard Only'] and lay('deskbot')['order']==["p0","p1","settings"] and kept()['order']==["p1","p2","settings"] and lay('desktop')['order']==["p0","p1","settings"])
    ok('says so', "doesn’t show in Keyboard Mode" in pg.text_content('#kmCount') and not pg.is_visible('#kmBot canvas'))
    showin('both'); ok('back to both', 'show_in' not in api('/api/state')['pages'][0] and kept()['order']==["p0","p1","p2","settings"])
    # hidden is hidden in both, and a page taken away takes its numbers with it
    api('/api/config',{"layout":{"order":["p0","p1","settings"],"start":"face"}}); pg.wait_for_timeout(800); ok('a hidden one', kept()['order']==["p0","p1","settings"] and lay('deskbot')['order']==["p0","p1","settings"])
    ok('a wrong mode is refused', 'error' in api('/api/config',{"pages":[{"title":"x","buttons":[],"show_in":"desk"}]}))
    # not while it's the Companion's own pages
    sub('Windows Companion'); ok('not for the Companion', not pg.is_visible('#kmCard') and not pg.is_visible('#kmBot')); sub('The Bot'); ok('back', pg.is_visible('#kmCard'))
    pick('settings'); ok('nor for a fixed page', not pg.is_visible('#kmBot') and not pg.is_visible('#kmIn'))
    pg.set_viewport_size({'width':560,'height':900}); pick('p0'); ok('fits a narrow window', pg.evaluate("document.querySelector('#pbCols').scrollWidth<=document.querySelector('#pbCols').clientWidth+1"))
    ok('no page errors '+str(er), not er); b.close()
print('FAILED '+str(bad) if bad else 'ALL OK')
