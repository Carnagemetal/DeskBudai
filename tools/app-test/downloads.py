from helpers import ok,client
import io,os,tarfile,threading,time,http.server
from playwright.sync_api import sync_playwright
# Downloads, under Settings and Updates, and the bar beside the button: tools/app-test/run.sh downloads.py   (SHOTS=dir saves pictures)
B='http://127.0.0.1:8798'; api=client(B)
P='sherpa-onnx-v2.0.4-win-x64-static-MT-Release-no-tts'; M='sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8'
def archive(names,size=4):
    b=io.BytesIO()
    with tarfile.open(fileobj=b,mode='w:bz2') as t:
        for n in names: i=tarfile.TarInfo(n); i.size=size; i.mode=0o755; t.addfile(i,io.BytesIO(os.urandom(size)))
    return b.getvalue()
files={f'/v2.0.4/{P}.tar.bz2':archive([P+'/bin/sherpa-onnx-offline-websocket-server']),
       f'/asr-models/{M}.tar.bz2':archive([f'{M}/{f}' for f in ['encoder.int8.onnx','encoder.int8.weights','decoder.int8.onnx','joiner.int8.onnx','tokens.txt']],800_000)}
slow={'s':12}
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(s):
        d=files.get(s.path) or b''; s.send_response(200 if d else 404); s.send_header('Content-Length',str(len(d))); s.end_headers()
        try:
            for i in range(0,len(d),40_000): s.wfile.write(d[i:i+40_000]); s.wfile.flush(); time.sleep(slow['s']*40_000/4_000_000 if len(d)>40_000 else 0)
        except OSError: pass
    def log_message(s,*a): pass
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9920),H).serve_forever,daemon=True).start()
def wait(f,s=12):
    end=time.time()+s
    while time.time()<end:
        if f(): return True
        pg.wait_for_timeout(200)
    return False
D=lambda: api('/api/downloads')
with sync_playwright() as p:
    b=p.chromium.launch(); er=[]; pg=b.new_page(viewport={'width':1211,'height':900},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e))); pg.on('dialog',lambda d:d.accept()); w=pg.wait_for_timeout; T=pg.inner_text
    page=lambda: (pg.click('nav button[data-s=device]'),w(300),pg.click('#subs-device button:has-text("Downloads")'),w(400))
    shot=lambda n: os.environ.get('SHOTS') and pg.screenshot(path=f"{os.environ['SHOTS']}/{n}.png")
    pg.goto(B); w(2300); page(); ok('nothing yet','Nothing is downloading' in T('#devDown') and 'Waiting' not in T('#devDown') and 'Finished' not in T('#devDown'))
    pg.click('nav button[data-s=voice]'); w(300); pg.click('#subs-voice button:has-text("Voice Commands")'); w(400); pg.click('#pkGet')
    bar=pg.locator('.dl-here[data-dl=install_parakeet]'); ok('a bar beside the button',wait(lambda:'Downloading, ' in bar.inner_text() and 'Part 2 of 2' in bar.inner_text())); shot('beside')
    pct=lambda: int(pg.get_attribute('#devDown [role=progressbar]','aria-valuenow') or 0)
    page(); ok('and on the page, with where it began','Started from Sound, Voice Commands. Part 2 of 2' in T('#devDown') and ' of 4.' in T('#devDown'),); a=pct(); ok('it moves on',wait(lambda:pct()>a)); ok('time left',wait(lambda:'left' in T('#devDown')))
    r=api('/api/build',{'what':'install_ollama'}); w(400); ok('a second one waits',r.get('waiting') is True and 'Starts when the one above finishes' in T('#devDown')); api('/api/build',{'what':'install_ollama'}); ok('only once',len(D()['waiting'])==1); shot('page')
    pg.click('#devDown [aria-label="Remove Ollama"]'); ok('taken out of the queue',wait(lambda:not D()['waiting']) and len(D()['now'])==1)
    pg.click('#devDown button:has-text("Cancel")'); ok('Cancel stops it',wait(lambda:not D()['now'])); w(400); t=T('#devDown'); ok('and says how far it got','Stopped at ' in t and 'Try Again' in t and not D()['ended'][0]['ok'] or print(t,D())); ok('nothing half-done left',not [f for f in os.listdir('/tmp/e2e/parakeet') if f.endswith('.part')])
    slow['s']=1; pg.click('#devDown button:has-text("Try Again")'); ok('Try Again finishes it',wait(lambda:D()['ended'] and D()['ended'][0]['ok'],25)); w(400); ok('Done','Installed today at' in T('#devDown') and 'Done' in T('#devDown')); shot('done')
    ok('an odd ask is refused','error' in api('/api/downloads',{'op':'cancel','id':999}) and 'error' in api('/api/downloads',{'op':'again','id':999}))
    f=open('/tmp/e2e/deskbot_downloads.json').read(); ok('kept, with no addresses in it','install_parakeet' in f and 'http' not in f)
    pg.reload(); w(2000); page(); ok('still there after a reload','Installed today at' in T('#devDown')); pg.click('#devDown button:has-text("Clear the List")'); ok('Clear',wait(lambda:not D()['ended']) and wait(lambda:'Finished' not in T('#devDown')))
    ok('no page errors',not er); print(er or ''); b.close()
