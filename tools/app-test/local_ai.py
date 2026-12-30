# Local AI (Ollama), with a stand-in for Ollama: off by default, its models, Local First and the cloud, Local Only, Allow or
# Deny, and documents: tools/app-test/run.sh local_ai.py   (the page: local_ai_page.py)
from ollama_stand import *
bot=Dev('deskbot',all=True); pc=Dev('desktop',all=True); time.sleep(1); begin()
# ---- off, and not there
l=L(); ok('off until it is turned on, and not installed',not l['on'] and not l['installed'] and not l['docs'] and l['who']=='first',l)
threading.Thread(target=srv.serve_forever,daemon=True).start(); got=pc.ask('Why is the sky blue?'); ok('off: the cloud answers as always, with no label',last(got)=='From the cloud.' and not asked and not by(got),got[-3:])
l=S(on=True); ok('on',l['on']); ok('its models: no cloud ones, whatever they are called, nor ones that only turn words into numbers',wait(lambda:[m['name'] for m in L()['models']]==['deepseek-r1:14b','my-desk-model:latest','qwen3.5:9b']),L()['models'])
S(model='qwen3.5:9b'); l=L(); ok('a model for each job',l['jobs']=={'model':'qwen3.5:9b','think':'qwen3.5:9b','docs_model':'qwen3.5:9b'},l['jobs']); ok('the graphics card','about 12 GB' in l['card']['says'] and 'Vulkan' in l['card']['says'],l['card'])
for bad in ({'model':'gpt-oss:120b-cloud'},{'who':'x'},{'folders':['/']},{'folders':['/etc/..']}): ok(f'refused: {bad}','error' in S(**bad))
ok('a cloud model cannot be downloaded','error' in L(op='get',model='x:cloud') and not pulls)
# ---- Local First
got=pc.ask('Why is the sky blue?'); ok('the local one answers, and says so',last(got)==say['text'] and by(got)=='qwen3.5:9b · on this PC' and not cloud,got[-4:]); ok('and nothing is thought over',asked[0]['think'] is False and asked[0]['options']['num_ctx']==8192,asked[:1])
got=pc.ask('Think hard: is it better to rent or buy?'); ok('harder thinking when asked',asked and asked[0]['think'] is True,asked[:1])
got=pc.ask('Set a 10 minute timer'); ok('set phrases need no AI',not asked and not cloud and 'imer' in last(got),got[-3:]); pc.ask('stop the timer')
got=pc.ask('What is the latest news?'); ok('live facts go straight to the cloud',not asked and last(got)=='From the cloud.' and by(got)=='Gemini · cloud',got[-3:]); ok('and what was said to the local one stays here','scatters' not in json.dumps(cloud) and 'rent or buy' not in json.dumps(cloud),cloud)
say['text']='[[cloud]]'; got=pc.ask('Who painted that odd one?'); ok('it can pass one on, and that never shows',asked and last(got)=='From the cloud.' and '[[' not in json.dumps(got,ensure_ascii=False),got[-4:])
say.update(text='Slow words.',wait=23); t=time.time(); got=pc.ask('Tell me a fact'); ok('slow: the cloud after 20 seconds',last(got)=='From the cloud.' and 19<time.time()-t<26,(time.time()-t,got[-2:])); say['wait']=0
got=pc.ask('Ask Gemini, how tall is it?'); ok('one asked for by name',not asked and last(got)=='From the cloud.' or cloud and not asked,got[-3:]); got=pc.ask('Ask the local AI, how tall is it?'); ok('the local one by name',asked and not cloud and last(got)=='Slow words.',got[-3:])
# ---- what it may do
say['text']='Right away. [[do: close word]] [[do: close spotify]] [[do: volume up]]'
# (with apps allowed always, what an AI on this PC wants to close is still asked about, all at once)
api('/api/config',{'may':{'apps':'always'}})
for who,what in ((bot,'deny'),(pc,'allow')):
    bot.tap=pc.tap=None; who.tap=what; got=pc.ask('Tidy up my windows for me'); c=card(got); ok(f'risky: asked first, on both, {what}',c and c['tool']=='Close 2 Apps' and c['text']=='Word, Spotify' and c['local'] and c['secs']==30 and card(bot.got),(c,got)); ok('what that led to',('Not done' in last(got))==(what=='deny') and any('Doing: close word'==m.get('text') for m in got)==(what=='allow') and any('Doing: volume up'==m.get('text') for m in got),got)
bot.tap=pc.tap=None; t=time.time(); got=pc.ask('Tidy up again'); ok('no answer in 30 seconds is a no','Not done' in last(got) and 29<time.time()-t<34 and not any('close' in m.get('text','') for m in got if m['t']=='step'),(time.time()-t,got[-3:]))
say['text']='Sure. [[do: show bot stats]]'; got=pc.ask('Show me how you are'); ok('harmless things need no Allow',not card(got),got)
# ---- a cloud AI: the same Allow for the same things
S(on=False); time.sleep(.5); reply['text']='Right away. [[do: turn off the heater]] [[do: volume up]]'
for what in ('deny','allow'):
    pc.tap=what; got=pc.ask('Tidy up my windows for me'); c=card(got); ok(f'a cloud AI, risky: asked first, {what}',c and c['ai']=='Gemini' and c['tool']=='Do This' and c['text']=='Turn off the heater' and not c['part'],(c,got)); ok('what that led to',('Not done' in last(got))==(what=='deny') and any('heater' in m.get('text','') for m in got if m['t']=='step')==(what=='allow') and any('volume' in m.get('text','') for m in got if m['t']=='step'),got)
pc.tap=None; reply['text']='Sure. [[do: show bot stats]]'; got=pc.ask('Show me how you are'); ok('a cloud AI, harmless: no Allow',not card(got) and last(got)=='Sure.',got[-3:]); pc.tap='deny'; got=pc.ask('Set a 10 minute timer'); ok('said by you: no Allow',not card(got) and not cloud,got[-3:]); pc.ask('stop the timer'); reply['text']='From the cloud.'; S(on=True)
# ---- Always Ask Me Before the Cloud, and Local Only
S(who='ask'); say['text']='[[cloud]]'; pc.tap='deny'; got=pc.ask('Who painted that odd one?'); c=card(got); ok('asked before the cloud: no',c and c['tool']=='Ask Gemini' and 'Who painted that odd one?' in c['text'] and '\n\n(' not in c['text'] and not cloud and 'Not sent' in last(got),(c,got[-3:])); pc.tap='allow'; got=pc.ask('Who painted that odd one?'); ok('and yes',cloud and last(got)=='From the cloud.',got[-3:]); pc.tap=None
pc.tap='deny'; got=pc.ask('Who painted that odd one, again?'); c=card(got); ok('the card says that what was said before goes too',c and c['text'].startswith('This leaves your PC, and your earlier conversation goes with it:'),c); pc.say(t='new_chat'); time.sleep(.5); pc.tap='allow'
got=pc.ask('Ask Gemini, how tall is it?'); ok('by name is a yes',cloud and not card(got),got[-3:])
S(who='only'); say['text']='I am not sure.'; got=pc.ask('What is the latest news?'); ok('Local Only: never the cloud',asked and not cloud and last(got)=='I am not sure.',got[-3:]); ok('it is not told it may pass one on','[[cloud]]' not in asked[0]['messages'][0]['content']); got=pc.ask('Ask Gemini, how tall is it?'); ok('not even by name',not cloud and 'Local Only' in last(got),got[-3:]); r=api('/api/ai/test',{'platform':'gemini'}); ok('nor with Test Connection','error' in r and not cloud,r)
S(who='first'); say['text']='Local words.'; S(join=True); time.sleep(.5); got=pc.ask('Ask all, is it better to water in the morning?'); ok('it joins Ask All',cloud and asked and ['ollama','Local AI'] in next(m['ais'] for m in got if m['t']=='all'),[m for m in got if m['t']=='all'][:1]); S(join=False)
# ---- documents
os.makedirs(OUT,exist_ok=True); md=OUT+'/Holiday plan.md'; open(md,'w').write('## Cornwall, May\n- Book the cottage\n- Sort money\n')
got=pc.ask('Add a budget line to my holiday plan'); ok('off: documents are not looked at','format' not in json.dumps(asked) and '</document>' not in json.dumps(asked+cloud)); l=S(docs=True); ok('on, with a folder of its own',l['docs'] and l['folders']==[OUT],l)
got=pc.ask('What is in my holiday plan?'); ok('read by the local one',last(got).startswith('It is a week in Cornwall.') and 'close word' not in json.dumps([m for m in got if m['t']!='step']) and not card(got) and not cloud and next(m for m in got if m['t']=='heard')['apart'],got[-4:])
pc.tap='deny'; got=pc.ask('Add a budget line to my holiday plan'); c=card(got); ok('a change is shown first',c and c['tool']=='Change Holiday plan' and '+ - Budget: £600' in c['text'] and '− - Sort money' in c['text'],c); ok('denied: nothing changes','Sort money' in open(md).read() and os.listdir(OUT)==['Holiday plan.md'],os.listdir(OUT))
was=open(md).read(); open(md,'w').write(was+'- A line to go\n'*300); say['short']=True; pc.tap='allow'; threading.Timer(3,lambda:(ok('a long change: no Allow on the card',card(pc.got) and card(pc.got)['part'] and card(pc.got)['secs']>=90 and 'Too long to show here' in card(pc.got)['text'] and L()['waiting'],card(pc.got)),L(op='answer',id=(L()['waiting'] or {}).get('id',0),what='deny'))).start(); got=pc.ask('Add a budget line to my holiday plan'); ok('and Allow from the card is not taken','A line to go' in open(md).read(),got[-3:]); say.pop('short'); open(md,'w').write(was)
pc.tap='allow'; got=pc.ask('Open my holiday plan and add a budget line'); ok('allowed: saved',open(md).read()=='## Cornwall, May\n- Book the cottage\n- Budget: £600 for the week\n' and 'saved' in last(got),(open(md).read(),got[-3:])); old=os.listdir(OUT+'/Old Versions'); ok('and the old one kept',len(old)==1 and 'Sort money' in open(OUT+'/Old Versions/'+old[0]).read(),old)
word(OUT+'/Trip notes.docx'); was=open(OUT+'/Trip notes.docx','rb').read(); got=pc.ask('Add a budget line to my trip notes'); cp=OUT+'/Trip notes (DeskBudai copy).docx'; ok('Word: a copy, and the first as it was',open(OUT+'/Trip notes.docx','rb').read()==was and 'Budget: £600' in zipfile.ZipFile(cp).read('word/document.xml').decode(),got[-3:]); pc.tap=None
got=pc.ask('What does it cost?'); ok('and nothing of it is in the conversation','Cornwall' not in json.dumps(asked+cloud),asked)
log=open('/tmp/e2e/bridge.log').read(); ok('nor in the log','Budget' not in log and 'Cornwall' not in log)
