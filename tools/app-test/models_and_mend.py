# Claude's models for the plan, in one list; and Set Up with a mistake in Claude Code's own settings file.
import json,urllib.request,os,sys
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; D=sys.argv[1] if len(sys.argv)>1 else '/tmp'; F='/tmp/e2e/.claude/settings.json'
get=lambda p: json.load(urllib.request.urlopen(B+p))
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1000,'height':760},device_scale_factor=2); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(1500); pg.evaluate("showSection('ai')"); pg.wait_for_timeout(6000); pg.evaluate("document.getElementById('auModel').open=true"); pg.wait_for_timeout(300)
    names=pg.locator('#aiPick option').all_text_contents(); print(names); assert names==['Default (Opus 9.1)','Opus 9.1','Fable 9.2 (Costs Extra)','Sonnet 9.1','Haiku 9','Type a Name…'],names
    assert 'your Pro plan' in pg.inner_text('#aiModelHint'),pg.inner_text('#aiModelHint'); pg.locator('#aiPick').scroll_into_view_if_needed(); pg.screenshot(path=D+'/models.png')
    pg.select_option('#aiPick','fable'); pg.wait_for_timeout(500); assert get('/api/state')['ai']['claude']['model']=='fable' and "isn't included in your Pro plan" in pg.inner_text('#aiModelHint')
    pg.select_option('#aiPick',label='Type a Name…'); assert pg.is_visible('#aiModel'); pg.fill('#aiModel','claude-opus-9'); pg.press('#aiModel','Enter'); pg.wait_for_timeout(500)
    assert get('/api/state')['ai']['claude']['model']=='claude-opus-9' and pg.input_value('#aiPick')=='claude-opus-9' and not pg.is_visible('#aiModel')
    pg.select_option('#aiPick','opus'); pg.wait_for_timeout(400)
    os.makedirs(os.path.dirname(F),exist_ok=True); bad='{\n  "model": "opus"\n"theme": "dark"\n}\n'; open(F,'w').write(bad)
    pg.reload(); pg.wait_for_timeout(1500); pg.evaluate("showSection('integrations')"); pg.wait_for_timeout(500); pg.evaluate("document.getElementById('ig3').open=document.getElementById('inPermit').open=true"); pg.wait_for_timeout(300)
    assert not pg.is_visible('#pmBad'); pg.click('#pm_claude'); pg.wait_for_timeout(600); t=pg.inner_text('#pmBad'); print(t); assert 'comma is missing at the end of line 2' in t and '[mend]' not in t and open(F).read()==bad
    pg.locator('#pmMend').scroll_into_view_if_needed(); pg.screenshot(path=D+'/mend.png'); pg.click('#pmMend'); pg.wait_for_timeout(1200)
    v=json.load(open(F)); assert v['model']=='opus' and v['theme']=='dark' and 'Stop' in v['hooks'] and open(F[:-5]+'.json.before-deskbudai').read()==bad and not pg.is_visible('#pmBad') and pg.inner_text('#pm_claude')=='Remove'
    pg.click('#pm_claude'); pg.wait_for_timeout(800); assert json.load(open(F)).get('hooks') in (None,{}) ; open(F,'w').write('{ // mine\n}'); pg.click('#pm_claude'); pg.wait_for_timeout(500); assert pg.is_visible('#pmMsg') and not pg.is_visible('#pmMend')
    assert not errs,errs; print('ok'); b.close()
