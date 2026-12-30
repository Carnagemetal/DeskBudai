# Pages and Buttons: hiding, showing, renaming and deleting on the page tiles: tools/app-test/run.sh page_tiles.py   (SHOTS=dir saves pictures)
import os
from playwright.sync_api import sync_playwright
from helpers import client, ok
A='http://127.0.0.1:8798'; api=client(A); SHOTS=os.environ.get('SHOTS')
B=lambda i:{"id":"b"+i,"label":"Copy","icon":"clip","action":{"type":"key","keys":"ctrl+c"}}
PAGES=[{"title":t,"buttons":[B(str(i))]} for i,t in enumerate(["Work","Media","Old Page"])]
r=api('/api/config',{"pages":PAGES,"layout":{"order":["p0","p1","usage","settings"],"start":"p1"}}); ok('pages saved','error' not in r)
state=lambda: api('/api/state'); order=lambda: state()['layout']['order']; titles=lambda: [p['title'] for p in state()['pages']]
with sync_playwright() as p:
    br=p.chromium.launch(); errs=[]; pg=br.new_context(viewport={'width':1280,'height':1080},color_scheme=os.environ.get('MODE','light'),device_scale_factor=2 if SHOTS else 1).new_page(); pg.on('pageerror',lambda e: errs.append(str(e))); w=pg.wait_for_timeout; shot=lambda n: SHOTS and pg.screenshot(path=f'{SHOTS}/{n}.png')
    pg.goto(A); w(2000); pg.evaluate("showSection('pb')"); w(700); T=lambda sel: [x.get_attribute('data-id') for x in pg.locator(sel).all()]
    shownT=lambda: T('#pbThumbs > .thumbs .thumb[data-id]'); hiddenT=lambda: T('#pbThumbs .hrow .thumb[data-id]'); eye=lambda i: pg.locator(f'#pbThumbs .tb.eye[data-id={i}]'); bin=lambda i: pg.locator(f'#pbThumbs .tb.bin[data-id={i}]')
    ok('no All Pages list', not pg.locator('#pbPages').count() and shownT()==['face','p0','p1','usage','settings']); ok('the face and Settings always stay', not eye('face').count() and not eye('settings').count()); ok('only your own have a bin', bin('p0').count()==1 and not bin('usage').count())
    pg.locator('#pbThumbs .morepages').click(); w(200); ok('the hidden ones, in a row', 'p2' in hiddenT() and 'notes' in hiddenT()); shot('Page tiles')
    eye('usage').click(); w(900); ok('hidden with the eye', 'usage' in hiddenT() and 'usage' not in order()); eye('usage').click(); w(900); ok('and back, before Settings', order()==['p0','p1','usage','settings'] or print(order()))
    eye('p1').click(); w(900); ok('the start page that goes is the Face', state()['layout']['start']=='face' and pg.locator('#startPage').input_value()=='face'); eye('p1').click(); w(500)
    pg.locator('.thumb[data-id=notes]').click(); w(300); ok('a hidden page can be looked at', pg.inner_text('#pbButtons summary b')=='Notes' and not pg.locator('#pbShown input').is_checked() and not pg.is_visible('#pbPen')); pg.locator('#pbShown .switch').click(); w(900); ok('and shown from there', 'notes' in order())
    pg.locator('.thumb[data-id=p0]').click(); w(300); pg.click('#pbPen'); pg.fill('#pbName','Desk Work'); pg.keyboard.press('Enter'); w(900); ok('renamed', titles()[0]=='Desk Work' and pg.inner_text('#pbButtons summary b')=='Desk Work' and 'Desk Work' in pg.inner_text('#pbThumbs') and 'Desk Work' in pg.inner_text('#startPage')); pg.click('#pbPen'); pg.fill('#pbName','No'); pg.keyboard.press('Escape'); w(500); ok('Escape leaves it',titles()[0]=='Desk Work' and not pg.is_visible('#pbName')); pg.click('#pbPen'); pg.fill('#pbName','A B'); pg.keyboard.press('End'); pg.keyboard.type(' C'); ok('a space can be typed', pg.locator('#pbName').input_value()=='A B C' and pg.evaluate("$('pbButtons').open")); pg.keyboard.press('Escape')
    bin('p1').click(); w(300); ok('a bin asks first', len(titles())==3 and 'Press Again' in bin('p1').get_attribute('aria-label')); shot('Asking to delete'); bin('p1').click(); w(900); ok('then it goes, and the rest move up', titles()==['Desk Work','Old Page'] and 'p1' not in order() and order()[-1]=='settings' and set(order())=={'p0','usage','notes','settings'} or print(titles(),order())); ok('the hidden one is still hidden', 'p1' in hiddenT())
    bin('p1').click(); w(200); bin('p1').click(); w(900); ok('a hidden one can go too', titles()==['Desk Work'])
    pg.locator('.thumb.add').click(); w(300); ok('a new page asks for its name', pg.evaluate("document.activeElement.id")=='pbName'); pg.keyboard.type('Garden'); pg.keyboard.press('Enter'); w(900); ok('and has it', titles()==['Desk Work','Garden'])
    eye('p1').focus(); pg.keyboard.press('Enter'); w(300); ok('the keyboard stays where it was', pg.evaluate("document.activeElement.dataset.id")=='p1'); pg.locator('#pbThumbs .hrow button:has-text("Close")').click(); w(200); ok('the row shuts', not pg.is_visible('#pbThumbs .hrow') and pg.is_visible('#pbThumbs .morepages'))
    pg.set_viewport_size({'width':700,'height':900}); w(400); ok('fits a narrow window', pg.evaluate('document.documentElement.scrollWidth <= innerWidth')); ok('no script errors', not errs or print(errs)); br.close()
