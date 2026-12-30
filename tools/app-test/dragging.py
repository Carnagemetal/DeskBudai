from helpers import ok,client
import os
from playwright.sync_api import sync_playwright
# Dragging: the others slide aside and a dashed place shows where it lands: tools/app-test/run.sh dragging.py   (SHOTS=dir saves pictures)
B='http://127.0.0.1:8798'; api=client(B)
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]; pg=b.new_page(viewport={'width':1211,'height':1100},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e))); w=pg.wait_for_timeout
    mid=lambda l:(lambda q:(q['x']+q['width']/2,q['y']+q['height']/2))(l.bounding_box())
    def drag(a,c,n,esc=False):
        (x,y),(X,Y)=mid(a),mid(c); pg.mouse.move(x,y); pg.mouse.down(); pg.mouse.move(x+9,y+4); pg.mouse.move(X,Y,steps=8); w(300); there=pg.locator('.dr-gap:visible, .dr-to:visible, .dr-land:visible').count()
        if os.environ.get('SHOTS'): pg.screenshot(path=f"{os.environ['SHOTS']}/{n}.png")
        if esc: pg.keyboard.press('Escape'); w(200)
        pg.mouse.up(); w(500); return there
    pg.goto(B); w(2300); pg.click('nav button[data-s=pb]'); w(800); T=pg.locator('.tw:not(.off) .thumb[data-id]'); ids=lambda: T.evaluate_all('l=>l.map(e=>e.dataset.id)')
    a=ids(); n=len(a); drag(T.nth(1),T.last,'page'); ok('a page goes to the end',ids()==[a[0],*a[2:],a[1]]); w(900); pg.reload(); w(2300); pg.click('nav button[data-s=pb]'); w(800); ok('and that is kept',ids()==[a[0],*a[2:],a[1]])
    x=ids(); drag(T.last,T.nth(1),'page back',esc=True); ok('Escape puts it back',ids()==x); drag(T.last,T.nth(1),'page back'); ok('and to the front again',ids()==a)
    S=pg.locator('#slots .slot:visible'); sl=lambda:[s.strip() for s in S.all_inner_texts()]
    for k in range(T.count()):
        T.nth(k).click(); w(500)
        if len([s for s in sl() if '+ Add' not in s])>=3: break
    a=sl(); full=[s for s in a if '+ Add' not in s]; ok('a page with several buttons',len(full)>=3)
    drag(S.nth(0),S.nth(2),'button'); ok('a button moves along, the others close up',sl()[:3]==[a[1],a[2],a[0]] or print(a,sl()))
    t=pg.locator('#libTiles .tile:visible').first; name=t.inner_text().strip(); was=sl(); drag(t,S.nth(1),'ready-made'); now=sl(); ok('a ready-made one goes in between',now[1].lower()==name.lower() and now[0]==was[0] and now[2]==was[1] or print(name,was,now))
    ok('no page errors',not er); print(er or ''); b.close()
