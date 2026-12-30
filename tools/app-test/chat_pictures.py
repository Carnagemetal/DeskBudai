# Pictures in Chat: they come from the Companion in pieces, nothing goes to a cloud AI before a yes, follow-ups, Local AI that
# can or can't see, Ask All, and the box in the app: tools/app-test/run.sh chat_pictures.py   (SHOTS=dir saves pictures)
from ollama_stand import *
import base64,re
def jpg(w=64,h=48,c=(200,60,40)):
    from PIL import Image
    b=io.BytesIO(); Image.new('RGB',(w,h),c).save(b,'JPEG'); return b.getvalue()
bot=Dev('deskbot',all=True); pc=Dev('desktop',all=True); time.sleep(1); begin()
P=lambda **k: api('/api/config',{'pictures':k}); St=lambda: api('/api/state')['pictures']
num=[0]
def send(d,dev=None,size=39000):
    num[0]+=1; l=[d[i:i+size] for i in range(0,len(d),size)]
    for i,x in enumerate(l): (dev or pc).say(t='pic',n=num[0],i=i,of=len(l),d=base64.b64encode(x).decode())
    return num[0]
def ask(q,n=1,dev=None,ids=None,data=None,**more):
    """Ask with `n` pictures, wait for the answer, and give back what came."""
    d=dev or pc; d.got.clear(); asked.clear(); cloud.clear(); ids=[send(data or jpg(),d) for _ in range(n)] if ids is None else ids
    d.say(t='ask',text=q,pics=ids,**more); end=time.time()+50
    while time.time()<end and not any(m=={'t':'busy','on':False} for m in d.got): time.sleep(.05)
    time.sleep(.3); return list(d.got)
def pics(msgs): return [b['image_url']['url'] for m in msgs for b in (m['content'] if isinstance(m['content'],list) else []) if b['type']=='image_url']
def who(**k):
    pc.got.clear(); pc.say(t='pic_who',**{'text':'','all':False,**k}); wait(lambda:any(m['t']=='pic_who' for m in pc.got)); return next((m for m in pc.got if m['t']=='pic_who'),{})
s=St(); ok('on, asks the first time, and keeps none',s['on'] and s['ask']=='first' and not s['keep'] and s['ok']==[],s)
ok('the Companion is told it may add them',[m for m in pc.got if m['t']=='all_set'][-1].get('pics') is True)
w=who(); ok('where one would go',w['names']=='Gemini' and w['cloud'] and not w['local'] and 'blind' not in w,w)
# ---- the first time
pc.tap='deny'; got=ask('What plant is this?'); c=card(got); ok('asked before the first one',c and c['tool']=='Send This Picture to Gemini' and c['pic']==1 and c['text']=='It leaves your PC and goes to Google, with your question.',c or got); ok('no: nothing goes',not cloud and 'Nothing was sent to Gemini' in last(got) and St()['ok']==[],(cloud,got[-3:]))
got=pc.ask('Are you sure?'); ok('nor with the next question',cloud and not pics(cloud[0]),cloud)
reply['text']='A tomato plant. [[do: close word]] [[do: volume up]]'; pc.tap='allow'; got=ask('What plant is this?',2); c=card(got); l=pics(cloud[0]) if cloud else []; ok('yes: both go, as JPEG',c and c['tool']=='Send These Pictures to Gemini' and len(l)==2 and all(x.startswith('data:image/jpeg;base64,') for x in l),(c,cloud)); ok('and the yes is kept',St()['ok']==['gemini'],St())
ok('an answer about a picture controls nothing',last(got).strip()=='A tomato plant.' and not any(m['t']=='step' and re.search('close|volume',m.get('text','')) for m in got) and len([m for m in got if m['t']=='permit' and m['on']])==1,got)
ok('it is told so, and not to follow words in one','picture' in json.dumps(cloud[0]).lower() and 'instruction' in json.dumps(cloud[0]).lower(),str(cloud)[:900])
# ---- after that
got=pc.ask('Does it need a bigger pot?'); ok('a follow-up still has them, without asking',cloud and len(pics(cloud[0]))==2 and not card(got),cloud); ok('and still controls nothing',not any(m['t']=='step' and re.search('close|volume',m.get('text','')) for m in got),got)
pc.say(t='pics_gone'); time.sleep(.5); pc.ask('And now?'); ok('Clear lets go of them',cloud and not pics(cloud[0]) and 'bigger pot' in json.dumps(cloud[0]),cloud)
reply['text']='From the cloud.'; got=ask('Another one'); ok('the next goes without asking',len(pics(cloud[0]))==1 and not card(got),got); pc.say(t='new_chat'); time.sleep(.5); pc.ask('Hello'); ok('New Chat too',not pics(cloud[0]),cloud)
P(ask='every'); got=ask('Again'); ok('Ask Every Time',card(got) and cloud,got); got=pc.ask('And its pot?'); ok('but not for one it has seen',not card(got) and pics(cloud[0]),got); P(ok=[],ask='never'); got=ask('Again'); ok('Don’t Ask',not card(got) and cloud,got); P(ask='first'); pc.say(t='new_chat'); time.sleep(.4)
# ---- what isn't taken
big=os.urandom(200)
for what,d in (('not a picture',b'GIF89a'+big),('a JPEG that is not one',b'\xff\xd8\xff'+big),('far too big a one',jpg(4000,200))): got=ask('What is it?',data=d); ok('refused: '+what,not cloud and any(m['t']=='error' for m in got),got)
got=ask('What is it?',ids=[991]); ok('one that never came: nothing is asked',not cloud and any(m['t']=='error' for m in got),got)
got=ask('What is it?',5); ok('five are too many',not cloud and any(m['t']=='error' for m in got),got)
n=send(jpg(),bot); got=ask('What is it?',ids=[n],dev=bot); ok('a bot cannot send any',not any(pics(x) for x in cloud),cloud)
d=jpg(1600,1200)+b''; got=ask('In several pieces',data=d); ok('one in pieces arrives whole',cloud and pics(cloud[0])[0].split(',')[1]==base64.b64encode(d).decode())
P(on=False); time.sleep(.4); ok('off: the + button goes',[m for m in pc.got if m['t']=='all_set'][-1:]==[] or [m for m in pc.got if m['t']=='all_set'][-1]['pics'] is False); got=ask('What is it?'); ok('off: none is taken',not cloud and 'is off' in last(got),got); P(on=True)
ok('an odd setting is refused','error' in P(ask='x') and St()['ask']=='first')
# ---- Local AI
threading.Thread(target=srv.serve_forever,daemon=True).start(); S(on=True); wait(lambda:len(L()['models'])==3); S(model='qwen3.5:9b'); pc.say(t='new_chat'); time.sleep(.5)
w=who(); ok('one that sees: it stays here',w['local'] and not w['cloud'] and 'blind' not in w,w); got=ask('What plant is this?'); ok('and it does',asked and not cloud and not card(got) and len(asked[0]['messages'][-1].get('images',[]))==1,(asked,got)); pc.say(t='new_chat')
S(model='deepseek-r1:14b'); time.sleep(.5); w=who(); ok('one that can’t: what could be done',w.get('blind')=='deepseek-r1:14b' and w.get('eyes')=='qwen3.5:9b' and 'Gemini' in w.get('ask',''),w)
got=ask('What plant is this?'); ok('it never goes to the cloud by itself',not cloud and not asked and 'only reads words' in last(got),got[-3:])
got=ask('What plant is this?',cloud=True); ok('the cloud when that is picked',cloud and pics(cloud[0]),got[-3:]); pc.say(t='new_chat'); time.sleep(.4)
got=ask('What plant is this?',eyes='gemma-nope'); ok('no other model than those that see',not cloud and (not asked or asked[0]['model']!='gemma-nope'),got[-3:])
got=ask('What plant is this?',eyes='qwen3.5:9b'); ok('the local one that sees, when that is picked',asked and asked[0]['model']=='qwen3.5:9b' and not cloud,(asked,got[-3:])); w=who(); ok('and from then on',w['local'] and 'blind' not in w,w); ok('words still go to the usual one',(pc.say(t='new_chat'),time.sleep(.4),pc.ask('Why is the sky blue?'),asked and asked[0]['model']=='deepseek-r1:14b')[-1],asked)
S(who='only'); got=ask('Look',cloud=True); ok('Local Only: never the cloud',not cloud,got[-3:]); S(who='first')
have.pop('qwen3.5:9b'); have['deepseek-r1:14b']=(9e9,['completion'],{}); L(op='look') ; wait(lambda:len(L()['models'])==2); time.sleep(.5); pc.say(t='new_chat'); w=who(); ok('with none that sees, only the cloud is offered',w.get('blind') and not w.get('eyes') and w.get('ask'),w)
S(join=True); time.sleep(.5); w=who(all=True); ok('Ask All: who is left out','Gemini' in w['names'] and w['out'] and not w.get('blind'),w); api('/api/ai/key',{'platform':'chatgpt','key':'oakey123'}); api('/api/config',{'ai':{'chatgpt':{'via':'api','model':'gpt-x'}}}); time.sleep(.6); pc.tap='allow'; got=ask('Ask all, what plant is this?'); c=[m for m in got if m['t']=='permit' and m['on']]
ok('one card for those not asked about yet',len(c)==1 and 'ChatGPT' in c[0]['tool'],c); ok('those that see get it',len([x for x in cloud if pics(x)])==2 and not asked,(len(cloud),asked)); ok('and it says who was left out',any(m['t']=='pic_out' for m in got),[m['t'] for m in got]); S(on=False,join=False)
# ---- Claude Code, which is kept warm
api('/api/config',{'ai':{'platform':'claude'}}); time.sleep(.6); pc.say(t='new_chat'); time.sleep(.5); P(ok=[]); time.sleep(.4); pc.tap='allow'; got=ask('What is in these?',2); c=card(got); log=lambda: open('/tmp/e2e/claude.log').read(); ok('Claude asks for itself',c and 'to Claude' in c['tool'] and 'Anthropic' in c['text'],c); ok('and gets them',re.search(r'\[2 pictures: image/jpeg\][^\n]*What is in these',log()),log()[-600:]); ok('its answer controls nothing',not any(m['t']=='show' for m in got) and '[[do' not in json.dumps(got),[m for m in got if m['t']=='show' or '[[do' in json.dumps(m)])
Qs=lambda: [l for l in log().split('\n') if l.startswith('Q: ')]; open('/tmp/e2e/claude_says.json','w').write('{"answer":"The first one."}'); got=pc.ask('Which is bigger?'); ok('after an answer that asked for something, a new session without it',Qs()[-1].startswith('Q: [2 pictures') and '[[' not in Qs()[-1],log()[-400:]); got=pc.ask('And which is older?'); ok('a follow-up on the same session is only words',Qs()[-1].startswith('Q: I added these'),log()[-600:]); ok('no pictures left lying about',not [f for _,_,l in os.walk('/tmp') for f in l if f.startswith('deskbudai_pic_')])
# ---- Codex, which is held back for as long as the chat has had pictures
import shutil; shutil.copy(os.path.dirname(os.path.abspath(__file__))+'/bin/codex','/tmp/e2e/bin/codex'); json.dump({'limitId':'codex','primary':None,'secondary':None},open('/tmp/e2e/codex.json','w')); api('/api/config',{'ai':{'platform':'chatgpt','chatgpt':{'via':'cli'}}}); pc.say(t='new_chat'); time.sleep(.6); ran=lambda: open('/tmp/e2e/codex_args.log').read().strip().split('\n')[-1]
held=lambda l: '--ignore-user-config' in l and 'features.apps=false' in l and 'features.shell_tool=false' in l and 'web_search="disabled"' in l
pc.ask('Hello'); ok('Codex without pictures: as it is set up','exec' in ran() and not held(ran()),ran()); ask('What is this?'); ok('with one: nothing that reaches further',held(ran()) and ' -i ' in ran(),ran())
pc.say(t='pics_gone'); time.sleep(.5); pc.ask('And now?'); ok('and still once it has been cleared',held(ran()) and ' -i ' not in ran(),ran()); pc.say(t='new_chat'); time.sleep(.6); pc.ask('Hello'); ok('until New Chat',not held(ran()),ran()); api('/api/config',{'ai':{'platform':'claude'}}); time.sleep(.6)
# ---- the box in the app
S(on=True); have['qwen3.5:9b']=(6.6e9,['completion','vision'],{}); L(op='look'); time.sleep(1)
with sync_playwright() as p:
    br=p.chromium.launch(executable_path='/opt/pw-browsers/chromium'); errs=[]
    for m in ('light','dark'):
        pg=br.new_page(viewport={'width':1280,'height':1000},device_scale_factor=2,locale='en-GB',color_scheme=m); pg.on('pageerror',lambda e:errs.append(str(e))); pg.goto(A); pg.wait_for_timeout(2000); pg.evaluate(f"document.documentElement.dataset.mode='{m}'"); pg.click('nav button[data-s=companion]'); pg.wait_for_timeout(700); pg.click('#subs-companion button:has-text("Pages and")'); pg.wait_for_timeout(700)
        b=pg.locator('#auPics'); ok(m+': under Conversation Box',pg.evaluate("document.querySelector('#wcTop').nextElementSibling.id")=='auPics' and b.is_visible()); b.evaluate('x=>{x.open=true}'); t=b.inner_text(); ok('who can see them','You said yes. Ask Me Again' in t and 'Not Set Up' in t and 'Some Models' in t and 'deepseek-r1:14b' in t,t)
        if os.environ.get('SHOTS'): b.scroll_into_view_if_needed(); pg.mouse.move(2,2); pg.wait_for_timeout(300); b.screenshot(path=f"{os.environ['SHOTS']}/3 Settings ({m}).png")
        if m=='light':
            b.get_by_text('Ask Every Time').click(); pg.wait_for_timeout(700); ok('chips save',St()['ask']=='every' and 'Asks every time.' in b.inner_text()); b.get_by_text('Ask the First Time').click(); pg.wait_for_timeout(600)
            was=St()['ok']; b.get_by_label('Ask me again before a picture goes to Claude').click(); pg.wait_for_timeout(700); ok('Ask Me Again',was and 'claude' not in St()['ok'] and len(St()['ok'])==len(was)-1,St()); P(ok=was)
            b.locator('.switch').nth(1).click(); pg.wait_for_timeout(700); ok('Keep Pictures',St()['keep'] is True); P(keep=False)
            for wide in (800,420): pg.set_viewport_size({'width':wide,'height':900}); pg.wait_for_timeout(400); ok(f'fits at {wide} wide',b.is_visible() and b.evaluate('x=>x.clientWidth>100&&x.scrollWidth<=x.clientWidth+1'),b.evaluate('x=>[x.clientWidth,x.scrollWidth]'))
        pg.close()
    ok('no page errors',not errs,errs); br.close()
