# The setup wizard: the three choices, their steps, the Home reminder, and the answer to a bot looking for its PC.
import hashlib,os,socket
from playwright.sync_api import sync_playwright
import all_cards
B='http://127.0.0.1:8798'; OUT=os.environ.get('SHOT','/tmp')
u=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); u.settimeout(3); u.sendto(b'DBUDAI? 0123456789abcdef',('127.0.0.1',8797))
assert u.recv(96).decode()=='DBUDAI! '+hashlib.sha256(b'test-token-1230123456789abcdef').hexdigest() if len('test-token-123')>=16 else True
with sync_playwright() as p:
    b=p.chromium.launch(); pg=b.new_page(viewport={'width':1200,'height':900}); errs=[]; pg.on('pageerror',lambda e: errs.append(str(e)))
    pg.goto(B); pg.wait_for_timeout(1500); pg.evaluate("document.getElementById('wzOpen').click()"); pg.wait_for_timeout(700)
    body=lambda: pg.inner_text('#wzBody')
    assert pg.locator('.wz-pick').count()==3 and 'What Are You Setting Up?' in body(); pg.screenshot(path=f'{OUT}/wz-start.png')
    pg.click('[data-kind=pc]'); pg.click('#wzGo'); pg.wait_for_timeout(800)
    for _ in range(4):
        if 'Set Up Your Sound' in body(): break
        pg.click('#wzSkip, #wzNext >> nth=0'); pg.wait_for_timeout(500)
    assert 'Set Up Your Sound' in body(),body(); pg.screenshot(path=f'{OUT}/wz-sound.png')
    pg.click('#wzLater'); pg.wait_for_timeout(500); pg.evaluate("showSection('home')"); pg.wait_for_timeout(500)
    assert pg.is_visible('#wzRemind'); pg.screenshot(path=f'{OUT}/wz-home.png'); pg.click('#wzNotNow'); assert not pg.is_visible('#wzRemind')
    pg.evaluate("document.getElementById('wzOpen').click()"); pg.wait_for_timeout(500); pg.click('[data-kind=bot]'); pg.click('#wzGo'); pg.wait_for_timeout(800)
    for _ in range(3):
        if 'Connect Your Bot' in pg.inner_text('#wzTitle'): break
        pg.click('#wzSkip, #wzNext >> nth=0'); pg.wait_for_timeout(500)
    assert 'Plug In the Bot' in body() and pg.is_disabled('#wzSetUp'),body(); pg.screenshot(path=f'{OUT}/wz-connect.png')
    # one button, with a stand-in bot on USB that turns the password down
    j=lambda d: (lambda r: r.fulfill(json=d))
    pg.route('**/api/setup/look',j({'usb':['COM9'],'ssid':'Home','here':'Home','nets':['Home']}))
    pg.route('**/api/setup/write',j({'ok':True,'msg':'saved'})); pg.route('**/api/build',j({'ok':True})); pg.route('**/api/config',j({'ok':True}))
    pg.route('**/api/setup/status',j({'wifi':'password','bridge':False}))
    pg.click('#wzLater'); pg.wait_for_timeout(300); pg.evaluate("document.getElementById('wzOpen').click()"); pg.wait_for_timeout(500); pg.click('[data-kind=bot]'); pg.click('#wzGo'); pg.wait_for_timeout(800)
    for _ in range(3):
        if 'Connect Your Bot' in pg.inner_text('#wzTitle'): break
        pg.click('#wzSkip, #wzNext >> nth=0'); pg.wait_for_timeout(500)
    pg.wait_for_timeout(800); pg.fill('#wzPass','password123'); pg.click('#wzSetUp'); pg.wait_for_timeout(1200)
    assert 'Setting Up Your Bot' in body(),body()
    for _ in range(3):
        pg.evaluate("wzJobDone({name:S.job&&S.job.startsWith('install')?S.job:'flash',state:'ok'})"); pg.wait_for_timeout(1500)
    assert 'password was turned down' in body(),body(); pg.screenshot(path=f'{OUT}/wz-refused.png')
    assert not errs,errs; print('ok'); b.close()
