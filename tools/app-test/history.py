# The top bar's message fades and says what finished, and History lists it: newest first, kept in a file, never with a value in it.
import json,sys
from playwright.sync_api import sync_playwright
import all_cards
F='/tmp/e2e/deskbot_history.json'
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1300,'height':800}); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto('http://127.0.0.1:8798'); pg.wait_for_timeout(1500)
    pg.click('#histBtn'); pg.wait_for_timeout(300); pg.click('#histBtn')
    rows=lambda: pg.locator('#histList > div span').all_inner_texts()
    for c in ({'party':{'upgrade':'power'}},{'party':{'upgrade':'level'}},{'name':'Zebedee'}): pg.evaluate('c=>queueSave(c,0)',c); pg.wait_for_timeout(400)
    assert pg.inner_text('#saved').startswith('Saved'),pg.inner_text('#saved')
    pg.click('#histBtn'); pg.wait_for_timeout(400); print(rows()); assert rows()[:2]==['Settings saved: Name','Settings saved: Celebrations and Updates'] and rows().count(rows()[1])==1
    pg.evaluate("api('/api/build',{what:'flash'}).catch(e=>console.log(e))"); pg.wait_for_timeout(3000); print(pg.inner_text('#saved'),'|',rows()[0]); assert pg.inner_text('#saved')==rows()[0]=="Updating the bot didn't work"
    pg.screenshot(path=sys.argv[1] if len(sys.argv)>1 else '/tmp/history.png')
    assert 'Zebedee' not in open(F).read()
    pg.keyboard.press('Escape'); assert pg.is_hidden('#histBox'); pg.click('#histBtn'); pg.mouse.click(700,790); assert pg.is_hidden('#histBox')
    pg.evaluate("setSaved('ok','Saved')"); pg.wait_for_timeout(5000); assert pg.inner_text('#saved')=='Saved'; pg.wait_for_timeout(2000); assert pg.inner_text('#saved')==''
    pg.reload(); pg.wait_for_timeout(1200); pg.click('#histBtn'); pg.wait_for_timeout(400); assert len(rows())==3,rows()
    pg.click('#histClear'); pg.wait_for_timeout(400); assert not rows() and json.load(open(F))==[]
    assert not errs,errs; print('ok'); b.close()
