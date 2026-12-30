from helpers import ok
import io,json,os,tarfile,threading,time,http.server,urllib.request
from playwright.sync_api import sync_playwright
# Parakeet: the banner, the download (from stand-in archives) and the choice: tools/app-test/run.sh parakeet.py   (SHOTS=dir saves pictures)
B='http://127.0.0.1:8798'
P='sherpa-onnx-v2.0.4-win-x64-static-MT-Release-no-tts'; M='sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8'
def archive(names):
    b=io.BytesIO()
    with tarfile.open(fileobj=b,mode='w:bz2') as t:
        for n in names:
            i=tarfile.TarInfo(n); i.size=4; i.mode=0o755; t.addfile(i,io.BytesIO(b'stub'))
    return b.getvalue()
files={f'/v2.0.4/{P}.tar.bz2':archive([P+'/bin/sherpa-onnx-offline-websocket-server',P+'/lib/big.lib']),
       f'/asr-models/{M}.tar.bz2':archive([f'{M}/{f}' for f in ['encoder.int8.onnx','encoder.int8.weights','decoder.int8.onnx','joiner.int8.onnx','tokens.txt']])}
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(s):
        d=files.get(s.path); s.send_response(200 if d else 404); s.send_header('Content-Length',str(len(d or b''))); s.end_headers(); s.wfile.write(d or b'')
    def log_message(s,*a): pass
threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9920),H).serve_forever,daemon=True).start()
with sync_playwright() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROMIUM') or None); er=[]
    pg=b.new_page(viewport={'width':1100,'height':760},locale='en-GB'); pg.on('pageerror',lambda e:er.append(str(e)))
    w=pg.wait_for_timeout; pg.goto(B); w(2500)
    def show():
        pg.click('nav button[data-s=voice]'); w(400); pg.get_by_text('Voice Commands',exact=True).first.click(); w(400)
        pg.eval_on_selector('#sttWith',"e=>{const d=e.closest('details'); d.open=true}"); w(300)
    show()
    ok('not there yet',pg.inner_text('#vSttPill')=='Whisper' and 'Not downloaded' in pg.inner_text('#pkState') and pg.is_visible('#pkGet'))
    said=[]; pg.on('dialog',lambda d:(said.append(d.message),d.accept()))
    F='/tmp/e2e/firewall'; open(F,'w').close(); open(F+'.no','w').close()
    pg.click('#pkGet'); w(5000)
    ok('says why first',said and said[0].startswith('Windows will ask permission so speech stays on this PC only'))
    ok('declined: nothing fetched, Whisper carries on',pg.inner_text('#vSttPill')=='Whisper' and 'Not downloaded' in pg.inner_text('#pkState'))
    os.remove(F+'.no'); pg.click('#pkGet'); w(7000)
    ok('a block rule for the server',P+'/bin/sherpa-onnx-offline-websocket-server|' in open(F).read())
    ok('downloaded',pg.inner_text('#vSttPill')=='Parakeet' and 'ready' in pg.inner_text('#pkState') and not pg.is_visible('#pkGet'))
    d=os.path.join('/tmp/e2e','parakeet')
    ok('only the server kept',os.path.isfile(f'{d}/{P}/bin/sherpa-onnx-offline-websocket-server') and not os.path.exists(f'{d}/{P}/lib') and not [f for f in os.listdir(d) if f.endswith(('.bz2','.part')) or f=='unpacking'])
    pg.select_option('#sttWith','whisper'); w(1500)
    ok('whisper picked',pg.inner_text('#vSttPill')=='Whisper')
    pg.reload(); w(2500); ok('and kept',pg.eval_on_selector('#sttWith','e=>e.value')=='whisper')
    # a PC that had it before the rule: asked when the page opens, and Whisper until it's allowed
    show()
    pg.select_option('#sttWith','parakeet'); w(1500); open(F,'w').close(); said.clear(); pg.evaluate('localStorage.clear()'); open(F+'.no','w').close()
    pg.reload(); w(6000); show()
    ok('asked on opening, declined, Whisper',len(said)==1 and pg.inner_text('#vSttPill')=='Whisper' and pg.is_visible('#pkAllow'))
    os.remove(F+'.no'); pg.click('#pkAllow'); w(5000)
    ok('allowed: Parakeet again',pg.inner_text('#vSttPill')=='Parakeet' and not pg.is_visible('#pkAllow'))
    if os.environ.get('SHOTS'): pg.screenshot(path=os.environ['SHOTS']+'/parakeet.png')
    ok('no page errors',not er)
    for e in er: print(e)
