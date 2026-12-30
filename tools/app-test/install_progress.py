# The progress bar: an install as the bridge reports it, on Home and in Settings and Updates, then where Now Playing shows. A real, failing build runs too.
import json,urllib.request,time,sys
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; D=sys.argv[1] if len(sys.argv)>1 else '/tmp'
get=lambda p: json.load(urllib.request.urlopen(B+p))
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1000,'height':720},device_scale_factor=2); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(1500); pg.evaluate("showSection('home')")
    bar=pg.locator('#hUpd [data-uprog]'); step=lambda j: (pg.evaluate("p=>updStep(p)",j),pg.wait_for_timeout(1100))
    assert not bar.is_visible()
    step({'pct':42,'left':228,'line':'Building the app','to':'9.9.9','step':0}); t=bar.inner_text(); print(t.replace('\n',' | '))
    assert all(x in t for x in ('Installing DeskBudai 9.9.9','42%','About 4 minutes left','Restart')); pg.screenshot(path=D+'/progress-1.png')
    step({'pct':81,'left':18,'line':"Sending it to the bot over Wi-Fi",'to':'9.9.9','step':2}); t=bar.inner_text(); assert 'About 20 seconds left' in t; assert bar.locator('li.ok').count()==2 and bar.locator('li.now').count()==1
    step({'pct':50,'left':60,'line':"Building the bot's firmware",'to':'9.9.9','step':None}); assert 'Updating the bot' in bar.inner_text() or 'Updating the app' in bar.inner_text(); assert not bar.locator('ol').is_visible()
    step({'done':True,'to':'9.9.9','line':''}); assert 'DeskBudai 9.9.9 is installed' in bar.inner_text() and not bar.locator('.bar').is_visible()
    step(None); assert not bar.is_visible()
    # one for real: with no bot there, updating it fails, and the bar says so and is cleared up behind it
    r=pg.evaluate("api('/api/build',{what:'fw'}).then(()=>1,e=>String(e))"); seen=False
    for _ in range(60):
        s=get('/api/state'); seen=seen or bool(s['progress'])
        if s['job'] is None: break
        time.sleep(.2)
    pg.wait_for_timeout(500); t=bar.inner_text(); print(r,seen,t.replace('\n',' | ')); assert "Updating the bot didn't work" in t and get('/api/state')['progress'] is None
    # Now Playing: under the face, in its place, or neither
    pg.evaluate("showSection('integrations')"); pg.wait_for_timeout(500); pg.evaluate("document.getElementById('ig2').open=document.getElementById('inMedia').open=true"); pg.wait_for_timeout(300)
    for v,w in (('change',(True,False,False)),('always',(False,False,True)),('face',(False,True,False)),('none',(False,False,False)),('change',(True,False,False))):
        pg.select_option('#npWhere',v); pg.wait_for_timeout(500); s=get('/api/spotify'); assert (s['show_song'],s['now_playing'],s['marquee_always'])==w,(v,s)
    pg.locator('#npWhere').scroll_into_view_if_needed(); pg.screenshot(path=D+'/now-playing.png')
    pg.evaluate("showSection('appearance')"); pg.wait_for_timeout(300); assert pg.locator('#idUsual').text_content()=='Reset'
    assert not errs,errs; print('ok'); b.close()
