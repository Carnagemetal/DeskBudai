# Nothing typed or kept in the Notes tab gets lost: two windows, a slow or missing bridge, double-clicks, Undo.
from helpers import ok, client
import json,urllib.request,urllib.error,datetime as D
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'
api=client(B)
n=lambda **k: api('/api/notes',k)
items=lambda: api('/api/notes')['items']; get=lambda i: next((x for x in items() if x['id']==i),None)
def new(kind,name,body=None,tasks=()):
    i=n(op='add',kind=kind)['id']; n(op='set',id=i,name=name,**({'body':body} if body else {})); [n(op='task',id=i,text=t) for t in tasks]; return i
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]; cx=b.new_context(viewport={'width':1211,'height':1150},locale='en-GB'); pg=cx.new_page(); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout; tx=pg.inner_text; row=lambda t: pg.click(f'.ls:has-text("{t}")'); K=pg.keyboard
    def slow(ms): pg.route('**/api/notes',lambda r:(w(ms),r.continue_()))
    pg.goto(B); w(1500)
    # the preview, and opening a task from the calendar, before the tab has been looked at
    i=new('list','First',tasks=['One','Two']); t=get(i)['tasks'][1]['id']; n(op='set',id=i,bot=True); pg.reload(); w(1500); ok('preview has it from the start',pg.evaluate('notesRows()[0]')=='First')
    pg.evaluate(f'openNote({i},{t})'); w(500); ok('opens the task',pg.input_value('[data-k=text]')=='Two')
    # typing on while it saves, with a slow bridge
    a=new('list','Fast'); w(300); row('Fast'); slow(80); pg.click('#nAdd'); K.type('Milk\nEggs\nBread\n',delay=60); w(1500); ok('fast tasks',[x['text'] for x in get(a)['tasks']]==['Milk','Eggs','Bread'])
    K.type('Half a'); pg.click('.tk:has-text("Milk") .ck'); w(600); ok('half a task stays',pg.input_value('#nAdd')=='Half a')
    pg.click('.tk:has-text("Eggs") .tx'); w(200); pg.fill('[data-k=text]','Six eggs'); K.press('Tab'); pg.click('[data-k=note]'); K.type('ring before noon',delay=40); w(1500); x=get(a)['tasks'][1]; ok('task note saved while in it',(x['text'],x['note'])==('Six eggs','ring before noon')); ok('shown',('Six eggs' in tx('#nCard')))
    pg.unroute('**/api/notes')
    # a date that's changed with the keyboard keeps its time
    pg.fill('[data-k=due]','2027-01-31'); pg.fill('[data-k=at]','17:00'); w(300); pg.click('[data-k=due]',position={'x':14,'y':12}); K.type('05',delay=150); w(500); x=get(a)['tasks'][1]; ok('date by keyboard',x['at']=='17:00:00' and x['due']!='2027-01-31'); print(x['due'],x['at'])
    pg.fill('[data-k=due]',''); w(400); x=get(a)['tasks'][1]; ok('date cleared',x['due'] is None and x['at'] is None)
    # deleting: a second click straight after does nothing, and nor does Enter
    c=[new('note',f'Del {k}','x') for k in range(4)]; w(300); row('Del 1'); w(200); pg.dblclick('[data-k=delete]'); w(500); ok('double-click deletes one',[bool(get(k)) for k in c]==[True,False,True,True])
    pg.click('#nMsg button'); w(400); ok('and it comes back',bool(get(c[1]))); w(900); pg.focus('[data-k=delete]'); K.press('Enter'); w(150); K.press('Enter'); w(900); K.press('Enter'); w(400); ok('Enter deletes one',sum(bool(get(k)) for k in c)==3)
    # deleted in another window while it's being typed in
    d=new('note','Doomed','doomed text'); k=new('note','Keep','PRECIOUS'); w(400); row('Doomed'); pg.click('#nCard textarea'); n(op='delete',id=d); w(400); K.type('X'); w(900); ok('the other note is as it was',get(k)['body']=='PRECIOUS' and all(x['body']!='doomed textX' for x in items()))
    d=new('note','Doomed','doomed'); w(400); row('Doomed'); pg.click('#nCard textarea'); K.press('Control+End'); pg.route('**/api/notes',lambda r:r.abort()); K.type(' and more'); n(op='delete',id=d); pg.unroute('**/api/notes'); w(4500); ok('typed text rescued',any(x['body']=='doomed and more' for x in items()) and 'new note' in tx('#nMsg'))
    # changed in another window while the cursor's in it
    d=new('note','Shared','one'); w(400); row('Shared'); pg.click('#nCard textarea'); K.press('Control+End'); n(op='set',id=d,body='one two'); w(400); ok('shown under the cursor',pg.input_value('#nCard textarea')=='one two'); K.press('Control+End'); K.type('!'); w(900); ok('both edits',get(d)['body']=='one two!')
    pg.route('**/api/notes',lambda r:r.abort()); K.type('?'); n(op='set',id=d,body='elsewhere'); pg.unroute('**/api/notes'); w(4500); ok('both kept if they clash',get(d)['body']=='one two!?' and any(x['name']=='Shared, other version' and x['body']=='elsewhere' for x in items()))
    # the bridge isn't there for a while, and the page starts again meanwhile
    pg.route('**/api/notes',lambda r:r.abort()); pg.click('#nCard textarea'); K.press('Control+End'); K.type(' offline'); w(1200); ok('says so','Not saved yet' in tx('#nMsg')); pg.unroute('**/api/notes'); w(3500); ok('tried again',get(d)['body']=='one two!? offline' and not pg.is_visible('#nMsg'))
    pg.route('**/api/notes',lambda r:r.abort()); K.type(' again'); w(900); pg.reload(); w(500); pg.unroute('**/api/notes'); pg.reload(); w(2000); ok('kept through a reload',get(d)['body']=='one two!? offline again')
    pg.evaluate("showSection('notes')"); w(300); row('Shared'); pg.click('#nCard textarea'); K.press('Control+End'); K.type(' quick'); pg.reload(); w(1500); ok('reloaded at once',get(d)['body'].endswith('again quick'))
    # Undo after more work
    pg.evaluate("showSection('notes')"); w(300); u=new('list','Undo me',tasks=['A','B']); w(300); row('Undo me'); pg.click('[data-k=turn]'); w(300); pg.click('#nCard textarea'); K.press('Control+End'); K.type(' plus'); w(900); pg.click('#nMsg button'); w(400); ok('both kept by Undo',get(u)['body']=='A\nB plus' and [len(x['tasks']) for x in items() if x['name']=='Undo me, as it was']==[2])
    # the bot's page: hidden in Pages and Buttons it stays hidden
    L=lambda: api('/api/state'); hide=L()['layout']; hide['order']=[x for x in hide['order'] if x!='notes']; api('/api/config',{'layout':hide}); w(600); row('Undo me'); w(900); pg.click('[data-k=delete]'); w(900); ok('stays hidden','notes' not in L()['layout']['order'])
    row('Shared'); w(200); pg.check('[data-k=bot]',force=True); w(900); ok('on the bot','notes' in L()['layout']['order']); pg.uncheck('[data-k=bot]',force=True); w(900); ok('and off again','notes' not in L()['layout']['order'])
    # the keyboard stays where it was when it's drawn again
    row('Fast'); w(200); pg.focus('.tk .ck'); f=pg.evaluate('document.activeElement.dataset.k'); pg.evaluate('drawNotes()'); ok('focus kept',pg.evaluate('document.activeElement.dataset.k')==f)
    pg.screenshot(path='/tmp/ns.png'); ok('no errors',er==[]); print(er)
