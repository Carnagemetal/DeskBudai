# Pointing from one ready-made button to the next moves nothing: the description's place stays one height, and every one fits in it.
import sys
from playwright.sync_api import sync_playwright
import all_cards
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1300,'height':900}); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto('http://127.0.0.1:8798'); pg.wait_for_timeout(1500)
    pg.evaluate("showSection('buttons')"); pg.wait_for_timeout(500); pg.evaluate("$('rmBox').open=true"); pg.wait_for_timeout(400)
    for w in (1300,1900,1000):
        pg.set_viewport_size({'width':w,'height':900}); pg.wait_for_timeout(400)
        r=pg.evaluate("""()=>{const box=$('btnInfo'),below=$('libCats'),hs=new Set(),ys=new Set();let cut=[],n=0;
          for(const [cat,items] of LIB) for(const it of items){infoHover=[cat,it];renderBtnInfo();n++;hs.add(box.offsetHeight);ys.add(below.getBoundingClientRect().top);if(box.scrollHeight>box.clientHeight)cut.push(it[0]);}
          infoHover=null;renderBtnInfo();hs.add(box.offsetHeight);ys.add(below.getBoundingClientRect().top);return {n,h:[...hs],y:[...ys].length,cut,w:box.offsetWidth}}""")
        print(w,r); assert r['n']>30 and len(r['h'])==1 and r['y']==1 and not r['cut']
    pg.set_viewport_size({'width':1300,'height':900}); pg.wait_for_timeout(300)
    # the groups: one open at a time, every kind of button in one of them, and the search puts them away
    g=pg.evaluate("libGroups().flatMap((x)=>x[1])"); assert sorted(g)==sorted(pg.evaluate('LIB.map((c)=>c[0])')) and len(g)==len(set(g)),g
    pg.click('#libCats .grp:has-text("Music")'); pg.wait_for_timeout(200); assert pg.locator('#libCats .grp[aria-expanded=true]').count()==1 and pg.inner_text('#libCats .cat[aria-current]')=='Spotify' and pg.locator('#libTiles .tile').count()>8
    pg.click('#libCats .cat:has-text("Cubase")'); assert pg.evaluate('libCat')=='Cubase'; pg.click('#libCats .grp:has-text("Music")'); assert not pg.locator('#libCats .cat').count()
    pg.fill('#libFind','volume'); pg.wait_for_timeout(200); assert not pg.is_visible('#libCats') and pg.locator('#libTiles .tile').count()>1; pg.fill('#libFind',''); assert pg.is_visible('#libCats')
    t=pg.locator('#libCats .tile, #rmAt .tile').last; t.scroll_into_view_if_needed(); t.hover(); pg.wait_for_timeout(300)
    y=pg.evaluate("[$('btnInfo').getBoundingClientRect().top,innerHeight]"); print('in view at',y); assert 0<=y[0]<y[1]-100
    pg.screenshot(path=sys.argv[1] if len(sys.argv)>1 else '/tmp/descriptions.png'); assert not errs,errs; print('ok'); b.close()
