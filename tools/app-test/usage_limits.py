# Claude's limits on the Usage page and Home: Fable's own, used up, another model's, none; and a plan that Claude Code has wrong.
from helpers import client
import json,sys,time
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'; D=sys.argv[1] if len(sys.argv)>1 else '/tmp'; api=client(B); T=int(time.time()); WK=T+3*86400
one=lambda u,full=False: {'at_limit':full,'resets_at':WK,'utilization':u}
def says(others,claimed=None,**k):
    s={'others':others}
    if claimed: s['claimed']=claimed
    json.dump({'limits':{'rateLimitType':'five_hour','resetsAt':T+9000,'status':'allowed','unifiedWindows':{'five_hour':{'resetsAt':T+9000,'utilization':.04},'seven_day':{'resetsAt':WK,'utilization':.11}},'usageScopes':s},**k},open('/tmp/e2e/claude_says.json','w'))
def check():
    api('/api/usage/check',{'platform':'claude'}); return api('/api/usage')['claude']
api('/api/config',{'claude':{'backend':'cli'},'ai':{'platform':'claude','claude':{'via':'cli'}}})
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1280,'height':860},color_scheme='light',device_scale_factor=1); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(1500)
    def usage():
        x=pg.locator('#subs-aiusage button:has-text("Usage")'); x.is_visible() or pg.click('nav button[data-s=aiusage]'); pg.wait_for_timeout(400); x.click(); pg.evaluate("loadUsage()"); pg.wait_for_timeout(900); r=pg.locator('.urow[data-p=claude]')
        if not r.locator('details').evaluate('x=>x.open'): r.locator('summary').click(); pg.wait_for_timeout(200)
        return r.inner_text()
    # signed in on Pro, no limit of one model's: only a note
    says({}); u=check(); assert u['scopes']==[],u
    for _ in range(80):
        if api('/api/usage')['claude'].get('plan')=='Pro': break
        time.sleep(.5)
    t=usage(); assert 'Fable' not in t and 'Detect (Pro)' in t and 'Claude Code says Pro. If you’ve changed plan, sign in again or pick it here.' in t,t
    # the one there is, not known by name: shown as Fable's, but that's a guess, so it says nothing about the plan
    says({'264d05e766ec':one(.02)}); u=check(); assert [x['label'] for x in u['scopes']]==['Fable Limit'] and u['plan']=='Pro' and not u['plan_doubt'],u
    # known to be Fable's, from its own answer: Pro hasn't got one, so the plan isn't Pro
    says({},{'usage_scope':'264d05e766ec',**one(.02)},model='claude-fable-9')
    api('/api/config',{'ai':{'claude':{'model':'fable'}}}); r=api('/api/ai/test',{'platform':'claude'}); u=api('/api/usage')['claude']
    assert [(x['label'],round(x['pct']),x['full']) for x in u['scopes']]==[('Fable Limit',2,False)] and u['plan']=='' and u['plan_doubt'],u
    t=usage(); assert 'Fable Limit' in t and '2% used' in t and 'Detect (Not Sure)' in t and 'which Pro doesn’t come with' in t,t
    pg.locator('.urow[data-p=claude]').scroll_into_view_if_needed(); pg.screenshot(path=D+'/usage-plan-unsure.png')
    pg.select_option('[data-plan=claude]','Max 5x'); pg.wait_for_timeout(700); t=usage(); assert api('/api/usage')['claude']['plan']=='Max 5x' and 'Claude Code says' not in t,t
    pg.screenshot(path=D+'/usage.png')
    pg.evaluate("showSection('home')"); pg.wait_for_timeout(1200); h=pg.inner_text('#hAiAt'); assert 'Fable limit' in h and '2%' in h and 'Max 5x' in h,h
    pg.screenshot(path=D+'/home.png'); pg.locator('#hAi').screenshot(path=D+'/home-ai-card.png')
    # two, neither known: no guessing. Fable's own answer then says which is Fable's
    says({'c':one(.02),'b':one(.3)}); assert [x['label'] for x in check()['scopes']]==['Another Model’s Limit']*2
    says({'b':one(.3)},{'usage_scope':'c',**one(.99,True)},model='claude-fable-9')
    api('/api/config',{'ai':{'claude':{'model':'fable'}}}); r=api('/api/ai/test',{'platform':'claude'})
    u=api('/api/usage')['claude']; assert [(x['label'],x['full']) for x in u['scopes']]==[('Fable Limit',True),('Another Model’s Limit',False)],(u,r)
    t=usage(); assert 'Used up' in t,t; pg.screenshot(path=D+'/usage-used-up.png')
    pg.evaluate("showSection('home')"); pg.wait_for_timeout(1000); assert 'Used up' in pg.inner_text('#hAiAt')
    # a plan without one
    says({}); assert check()['scopes']==[]; assert 'Fable' not in usage()
    assert not errs,errs; print('ok'); b.close()
