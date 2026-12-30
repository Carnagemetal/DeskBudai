# Backup and Restore: tools/app-test/run.sh backup.py   (SHOTS=dir saves pictures)
from helpers import ok, client
import json,urllib.request,urllib.error,time,os,glob,io,math,struct,wave
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'; E='/tmp/e2e/'; OUT='/tmp/stand/out'; os.makedirs(OUT,exist_ok=True)
api=client(B)
load=lambda f: json.load(open(E+f))
shots=os.environ.get('SHOTS'); PW='correct horse battery'
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1000},locale='en-GB',device_scale_factor=2 if shots else 1); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout
    def shot(n):
        if not shots: return
        for m in ('light','dark'):
            pg.evaluate("m=>document.documentElement.dataset.mode=m",m); h=pg.evaluate("(()=>{const m=document.querySelector('main');return m.scrollHeight+m.getBoundingClientRect().top+24})()")
            pg.set_viewport_size({'width':1211,'height':max(1000,min(int(h),2200))}); w(300); pg.screenshot(path=f'{shots}/{n} ({m}).png')
        pg.set_viewport_size({'width':1211,'height':1000})
    show=lambda: (pg.evaluate("()=>{subTab('device',6);showSection('device');subTab('device',6)}"),w(900))
    api('/api/day/remind',{'text':'buy milk','at':''}); api('/api/calendar',{'kind':'alarm','title':'Up','start':'2027-01-04T07:00:00'}); print(api('/api/notes',{'do':'add','kind':'list','title':'Shopping','items':[]}) if False else '',end='')
    api('/api/config',{'name':'Moss','wake_phrase':'Hey Moss'}); api('/api/integrations/key',{'id':'ha_token','value':'sk-ant-secret-1234567890'})
    # a sound of your own, chosen for timers
    a=io.BytesIO(); x=wave.open(a,'wb'); x.setparams((1,2,16000,0,'NONE','')); x.writeframes(b''.join(struct.pack('<h',int(9000*math.sin(i/6))) for i in range(16000))); x.close()
    d=json.load(urllib.request.urlopen(urllib.request.Request(B+'/api/sounds/file?name=bell.wav',a.getvalue(),{'Content-Type':'application/octet-stream','X-Deskbot':'1','Origin':B})))
    api('/api/sounds',{'op':'save','name':'Kitchen bell','draft':d['draft'],'from':d['from'],'to':d['to']}); sid=load('deskbot_sounds.json')['own'][0]['id']; api('/api/sounds',{'op':'pick','device':'all','event':'timers','sound':'own:'+sid})
    snd=lambda: open(E+'deskbot_sounds/'+sid+'.wav','rb').read(); was=snd()
    pg.goto(B); w(2500); show(); K=pg.locator('#devBackup')
    ok('the page is there, full width',K.is_visible() and not pg.locator('aside').is_visible() and 'DeskBudai Backups' in K.inner_text())
    K.get_by_role('button',name='Change').click(); w(900); ok('another folder',OUT in K.inner_text())
    K.get_by_label('Password for the backup').fill('short'); K.get_by_role('button',name='Back Up Now').click(); w(300); ok('a short password is refused','at least 8' in K.inner_text())
    # a button that runs something, for the warning before it's restored
    pages=load('deskbot_config.json')['pages']; more=json.loads(json.dumps(pages)); more[0]['buttons'].append({'id':'run1','label':'Lights Out','icon':'','action':{'type':'shell','argv':['cmd','/c','echo two words']}}); api('/api/config',{'pages':more}); w(300)
    K.get_by_label('Password for the backup').fill(PW); K.get_by_label('Type the password again').fill('something else'); K.get_by_role('button',name='Back Up Now').click(); w(300); ok('and two that differ','not the same' in K.inner_text())
    K.get_by_label('Type the password again').fill(PW); K.get_by_role('button',name='Back Up Now').click(); K.get_by_text('Saved as').first.wait_for(timeout=20000); w(500)
    f=glob.glob(OUT+'/deskbudai-2*.backup'); raw=open(f[0],'rb').read() if f else b''
    ok('one file, and nothing in it can be read',len(f)==1 and raw.startswith(b'DESKBUDAI-BACKUP 1\n') and b'milk' not in raw and b'sk-ant' not in raw and b'test-token' not in raw and b'Moss' not in raw)
    ok('it is up to be restored, from this PC','on this PC, version' in K.inner_text() and os.path.basename(f[0]) in K.inner_text())
    ok('the passwords are gone from the page',K.get_by_label('Password for the backup').input_value()=='')
    ok('the state tells nothing secret','sk-ant' not in json.dumps(api('/api/backup')) and 'password' not in json.dumps(api('/api/state')['quiet']))
    # things change, and are put back
    api('/api/config',{'name':'Fern'}); api('/api/integrations/key',{'id':'ha_token','value':'sk-ant-other-000000000'}); d=load('deskbot_day.json'); rid=d['reminders'][0]['id']
    api('/api/day/remind',{'text':'something new','at':''}); api('/api/sounds',{'op':'delete','id':sid}); w(500); ok('the sound is gone',load('deskbot_sounds.json')['own']==[] and not os.path.exists(E+'deskbot_sounds/'+sid+'.wav'))
    K.get_by_label("The backup's password").fill('wrong password'); K.get_by_role('button',name='Open',exact=True).click(); w(2500); ok('the wrong password does not open it',"doesn't open it" in K.inner_text())
    K.get_by_label("The backup's password").fill(PW); K.get_by_role('button',name='Open',exact=True).click(); w(2500)
    ok('what is in it','Replaces what you have now.' in K.inner_text() and '2 events and reminders.' in K.inner_text() and '1 bot, 0 households.' in K.inner_text())
    t=K.locator('.ev-runs'); ok('it says what it can start',t.count()==1 and 'Lights Out' in t.inner_text() and 'Runs cmd /c echo "two words"' not in t.inner_text() and 'Runs cmd /c "echo two words"' in t.inner_text() and 'You have all of these already.' in t.inner_text())
    api('/api/config',{'pages':pages}); w(300); api('/api/backup',{'do':'pick','name':os.path.basename(f[0])}); r=api('/api/backup',{'do':'open','password':PW})['runs']; ok('and what is not here now',[(x['name'],x['new']) for x in r]==[('Button: Lights Out',True)])
    pg.reload(); w(2500); show(); K.get_by_label("The backup's password").fill(PW); K.get_by_role('button',name='Open',exact=True).click(); w(2500); ok('said on the page','(Not Here Now)' in K.locator('.ev-runs').inner_text())
    K.locator('.ev-runs').scroll_into_view_if_needed(); os.environ.get('RUNS') and pg.screenshot(path=os.environ['RUNS'])
    shot('Backup and Restore')
    token=load('deskbot_config.json')['token']; stt=load('deskbot_config.json')['voice'].get('stt')
    K.get_by_role('button',name='Restore Ticked').click(); K.get_by_text('starting again').first.wait_for(timeout=20000)
    t=time.time(); done=None
    while time.time()-t<45 and not done:
        try: done=api('/api/backup').get('done')
        except Exception: pass
        time.sleep(.5)
    ok('back again with it in place '+str(done),bool(done) and not done['missed'] and 'settings' in done['what']); w(4500)
    c=load('deskbot_config.json'); k=load('deskbot_keys.json'); d=load('deskbot_day.json')
    ok('the settings are the old ones',c['name']=='Moss' and api('/api/state')['name']=='Moss'); ok('and the keys',k.get('ha_token')=='sk-ant-secret-1234567890')
    j=load('deskbot_sounds.json'); ok('and the sound of your own, still chosen',j['own'][0]['name']=='Kitchen bell' and j['all']['timers']=='own:'+sid and snd()==was)
    ok('and the reminders',[r['text'] for r in d['reminders']]==['buy milk'])
    ok("this PC's own things are kept",c['token']==token and c['voice'].get('stt')==stt and c['port']==8797 and OUT in c['backup']['folder'])
    ok('a safety copy was made first',len(glob.glob(OUT+'/deskbudai-before-restore-*.backup'))==1); ok('nothing is left waiting',not os.path.exists(E+'deskbot_restore.json'))
    show(); ok('the page says what was put back','Put back: Settings' in K.inner_text())
    # every week
    K.locator('.switch').first.click(); w(300); K.get_by_label('Password for the weekly backup').fill(PW); K.get_by_label('Type the weekly password again').fill(PW); K.get_by_role('button',name='Switch It On').click(); w(3500)
    s=api('/api/backup'); ok('every week, and the first one straight away',s['weekly'] and len(glob.glob(OUT+'/deskbudai-weekly-*.backup'))==1)
    ok('its password is not kept anywhere',all(PW.encode() not in open(x,'rb').read() for x in glob.glob(E+'*') if os.path.isfile(x)))
    api('/api/backup',{'do':'pick','name':os.path.basename(glob.glob(OUT+'/deskbudai-weekly-*.backup')[0])}); ok('the weekly one opens with the same password','has' in api('/api/backup',{'do':'open','password':PW}))
    ok('a file outside the folder is refused','error' in api('/api/backup',{'do':'pick','name':'../../etc/passwd'}))
    # a file chosen by hand
    open('/tmp/stand/holiday.backup','wb').write(b'PK not a backup'); pg.set_input_files('#s-device input[type=file][accept=".backup"]','/tmp/stand/holiday.backup'); w(700); ok('another kind of file is refused',"isn't a DeskBudai backup" in K.inner_text())
    pg.set_input_files('#s-device input[type=file][accept=".backup"]',f[0]); w(900); ok('a backup from elsewhere is taken','Its Password' in K.inner_text())
    K.locator('.switch').first.click(); w(900); ok('off again',api('/api/backup')['weekly'] is False and 'backup' not in load('deskbot_keys.json'))
    # everything that's kept, wherever it's written
    log=open(E+'bridge.log','rb').read(); ok('the log has none of it',b'milk' not in log and PW.encode() not in log and b'sk-ant' not in log)
    ok('no errors '+str(er[:5]),not er)
