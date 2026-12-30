# Security Posture, with something really open on the network: tools/app-test/run.sh posture.py   (SHOTS=dir saves pictures)
from helpers import ok
import json,os,socket,urllib.request
from playwright.sync_api import sync_playwright
B='http://127.0.0.1:8798'
def items(): return {i['id']:i for i in json.load(urllib.request.urlopen(urllib.request.Request(B+'/api/posture',headers={'X-Deskbot':'1','Origin':B}),timeout=20))['items']}
i=items(); ok('the new checks are there',{'pins','lock','signed','reach'}<=set(i) and i['lock']['state']==i['signed']['state']=='ok' and i['pins']['state']=='warn')
u=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); u.connect(('8.8.8.8',80)); ip=u.getsockname()[0]
ok('closed to the network',ip not in i['reach']['note'] and 'answer on your network' in i['reach']['note'] or 'public internet' in i['reach']['note'])
s=socket.socket(); s.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1); s.bind((ip,8798)); s.listen(8)
i=items()['reach']; ok('notices when it is open',i['state']=='bad' and 'the app page' in i['note']); s.close(); ok('and when it is shut again',items()['reach']['state']!='bad')
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]; pg=b.new_page(viewport={'width':1300,'height':1200},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(2000); pg.click('nav button[data-s=device]'); pg.wait_for_timeout(600); pg.click('#subs-device button >> nth=3'); pg.wait_for_timeout(1500)
    ok('shown',pg.locator('#postureList .pz').count()==len(items())); os.environ.get('SHOTS') and pg.screenshot(path=os.environ['SHOTS']+'/posture.png'); ok('no errors',not er); b.close()
