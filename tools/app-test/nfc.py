from helpers import client
import json,os,urllib.request,urllib.error,time
from playwright.sync_api import sync_playwright
# NFC tags with a stand-in reader: tools/app-test/run.sh nfc.py   (SHOTS=dir saves pictures)
B='http://127.0.0.1:8798'; TAG='/tmp/stand/nfc'
api=client(B)
bad=[]
def ok(what,x):
    print('ok  ' if x else 'FAIL',what)
    if not x: bad.append(what)
def blank():
    m=bytearray(180); m[12:16]=bytes([0xE1,0x10,0x12,0]); m[16:24]=bytes([1,3,0xA0,0x0C,0x34,3,0,0xFE]); return m.hex()
def put(uid,memory=None,sak=0): open(TAG,'w').write(json.dumps({'uid':uid,'sak':sak,'memory':memory or blank()})); time.sleep(1.2)
def lift():
    if os.path.exists(TAG): os.remove(TAG)
    time.sleep(1.2)
A,Z='04A2197F2A1180','04BBCCDDEEFF10'
if os.path.exists(TAG): os.remove(TAG)
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1211,'height':1000},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(2000)
    ok('off to start with',api('/api/nfc')['on'] is False)
    shot=lambda n: os.environ.get('SHOTS') and pg.screenshot(path=f"{os.environ['SHOTS']}/{n}.png",full_page=True)
    pg.evaluate("showSection('nfc')"); pg.wait_for_timeout(600)
    pg.click('#lv3-nfc button:nth-child(2)'); pg.wait_for_timeout(600)
    pg.click('#nfcOn'); pg.wait_for_timeout(2500)
    ok('the reader is found','Connected on COM5' in pg.inner_text('#nfcReader'))
    ok('waits for a tag','New blank tags will initiate tag set up' in pg.inner_text('#nfcCard'))
    put(A); pg.wait_for_timeout(1500)
    ok('a new blank tag starts its set up','Set Up New Tag' in pg.inner_text('#nfcCard'))
    ok('routines are offered',not pg.eval_on_selector('option[value=routine]','o=>o.disabled'))
    f=lambda label: pg.locator(f'#nfcCard [aria-label="{label}"]')
    f('Name').fill('Kitchen <b>Fridge</b>'); f('When it is put on the reader').select_option('ai'); f('AI').select_option('chatgpt')
    f('Group').fill('Home'); f('Location').fill('Kitchen'); f('Write a link or text on it').select_option('link'); f('What to write').fill('https://example.com')
    pg.wait_for_timeout(1500)
    ok('typing is not lost while the page keeps asking',f('Name').input_value()=='Kitchen <b>Fridge</b>')
    shot('new'); pg.click('#nfcCard button:has-text("Save Tag")'); pg.wait_for_timeout(2500)
    s=api('/api/nfc'); t=s['tags'][0] if s['tags'] else {}
    ok('saved, with what was written',t.get('does')=={'type':'ai','platform':'chatgpt','model':''} and s['tag']['holds']=={'kind':'link','value':'https://example.com'})
    card=pg.inner_text('#nfcCard'); ok('a known tag shows its details, as words and not as markup','Known Tag' in card and '<b>Fridge</b>' in card and 'https://example.com' in card); shot('known')
    mem=json.load(open(TAG))['memory']; lift(); put(A,mem)
    platform=lambda: api('/api/state')['ai']['platform']
    ok('nothing runs while Read And Write is open',api('/api/nfc')['last']['name'].startswith('Kitchen') and platform()=='claude')
    pg.click('#nfcCard button:has-text("Edit Tag")'); f('Write a link or text on it').select_option('text'); f('What to write').fill('Fridge')
    pg.click('#nfcCard button:has-text("Save Changes")'); pg.wait_for_timeout(1500)
    ok('replacing asks first','already' in pg.inner_text('#nfcSay') and api('/api/nfc')['tag']['holds']['kind']=='link')
    pg.click('#nfcCard button:has-text("Replace And Save")'); pg.wait_for_timeout(2500)
    ok('and then replaces',api('/api/nfc')['tag']['holds']=={'kind':'text','value':'Fridge'})
    mem=json.load(open(TAG))['memory']
    pg.click('#lv3-nfc button:nth-child(1)'); pg.wait_for_timeout(1500)
    ok('My Tags shows it as a tile',pg.locator('.nfc-tile').count()==1 and pg.locator('.nfc-tile b:has-text("Fridge")').count()==1)
    time.sleep(6); lift(); put(A,mem); pg.wait_for_timeout(1000)
    ok('put down again with that page shut, it runs',platform()=='chatgpt')
    put(Z); ok('an unknown one does nothing',len(api('/api/nfc')['tags'])==1 and platform()=='chatgpt')
    pg.click('#nfcBar button:has-text("Group")'); ok('by group','Home' in pg.inner_text('#nfcTiles h2'))
    pg.click('#nfcBar button:has-text("Location")'); ok('by location','Kitchen' in pg.inner_text('#nfcTiles h2'))
    pg.click('#nfcBar button:has-text("All Tags")'); shot('mine')
    api('/api/nfc',{'op':'rename','what':'group','from':'Home','to':'House'}); ok('a group renamed',api('/api/nfc')['tags'][0]['group']=='House')
    no=lambda **k: 'error' in api('/api/nfc',{'op':'save','uid':A,'name':'x',**k})
    ok('nonsense is refused',no(does={'type':'format'}) and no(does={'type':'profile','id':'nobody'}) and no(does={'type':'button','id':'gone'}) and no(does={'type':'none'},write={'kind':'link','value':'javascript:1'}))
    ok('a tag that is not there cannot be saved or written','error' in api('/api/nfc',{'op':'save','uid':'0011223344','name':'x','does':{'type':'none'}}) and no(does={'type':'none'},write={'kind':'text','value':'a'},replace=True))
    pg.click('.nfc-tile button:has-text("Forget")'); pg.click('.nfc-tile button:has-text("Sure?")'); pg.wait_for_timeout(800)
    ok('forgotten',api('/api/nfc')['tags']==[])
    lift(); ok('no page errors',not er) or er and print(er)
    b.close()
print('FAILED',bad) if bad else print('all passed')
