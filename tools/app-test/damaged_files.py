# Damaged settings, keys, calendar and My Day files: the app starts, nothing is written over, and the app page keeps what
# couldn't be saved. Run: tools/app-test/run.sh damaged_files.py
import json, os, subprocess, time, urllib.request
from playwright.sync_api import sync_playwright
import all_cards
E, URL = '/tmp/e2e', 'http://127.0.0.1:8798'
def post(p, b): return json.load(urllib.request.urlopen(urllib.request.Request(URL + p, json.dumps(b).encode(), {'Content-Type': 'application/json', 'X-Deskbot': '1'})))
def get(p): return json.load(urllib.request.urlopen(URL + p))
def bridges(): return [p for p in subprocess.run(['pgrep', '-f', 'deskbot-bridge.*--config deskbot_config.json'], capture_output=True, text=True).stdout.split() if os.path.realpath(f'/proc/{p}/cwd') == E]
def stop():
    for p in bridges(): subprocess.run(['kill', p])
    time.sleep(1)
def start():
    exe = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../target/app-test/release/deskbot-bridge'))
    subprocess.Popen([exe, '--config', 'deskbot_config.json'], cwd=E, env={**os.environ, 'HOME': E, 'DESKBOT_DRYRUN': '1'}, stdout=open(E + '/again.log', 'w'), stderr=subprocess.STDOUT)
    for _ in range(40):
        try: return get('/api/state')
        except Exception: time.sleep(.25)
    raise SystemExit('the bridge did not start: ' + open(E + '/again.log').read()[-600:])
text = lambda f: open(f'{E}/{f}').read()
post('/api/config', {'name': 'Marvin'}); post('/api/config', {'breaks': {'on': True}})
stop()
bad = '{"half": '
for f in ['deskbot_config', 'deskbot_keys', 'deskbot_calendar', 'deskbot_day']: open(f'{E}/{f}.json', 'w').write(bad)
s = start()
assert s['name'] == 'Marvin', 'the settings from the save before'
post('/api/integrations/key', {'id': 'github_token', 'value': 'made-up-key'})
post('/api/day/remind', {'text': 'Post the parcel', 'at': ''})
for f in ['deskbot_config', 'deskbot_keys', 'deskbot_day']: assert text(f + '.unread.json') == bad, f
assert 'made-up-key' in text('deskbot_keys.json') and 'Post the parcel' in text('deskbot_day.json')
assert 'made-up-key' not in text('again.log')
print('damaged files: kept, and the app works')
with sync_playwright() as p:
    b = p.chromium.launch(); g = b.new_page(); errs = []; g.on('pageerror', lambda e: errs.append(str(e)))
    g.goto(URL); g.wait_for_function('() => typeof S !== "undefined" && S && integ !== undefined')
    # the bridge can't be reached: the change waits, and is saved when it's back
    g.route('**/api/config', lambda r: r.abort()); g.evaluate('queueSave({breaks: {every: 77}}, 0)'); g.wait_for_function('() => $("saved").textContent.startsWith("Not saved yet")')
    g.unroute('**/api/config'); g.evaluate('saveKept()'); g.wait_for_function('() => $("saved").textContent === "Saved"'); assert get('/api/state')['breaks']['every'] == 77
    # refused: it says why
    g.evaluate('queueSave({voice: {speak: "loudly"}}, 0)'); g.wait_for_function('() => $("saved").textContent.includes("unknown speak setting")')
    # an address being typed stays when the page is refreshed
    g.evaluate('loadIntegrations()'); g.evaluate('() => { const u = $("jfUrl"); u.value = "http://nas:8096"; u.dispatchEvent(new Event("input", {bubbles: true})); }')
    g.evaluate('loadIntegrations()'); assert g.evaluate('$("jfUrl").value') == 'http://nas:8096'
    # settings from before Gemini: choosing it, then a model
    post('/api/config', {'ai': {'platform': 'gemini'}}); post('/api/config', {'ai': {'gemini': {'model': 'gemini-test'}}})
    assert get('/api/state')['ai']['gemini']['via'] == 'api'
    g.reload(); g.wait_for_function('() => typeof S !== "undefined" && S && S.ai.platform === "gemini"'); assert not errs, errs
    b.close()
print('app page: all good')
stop()
