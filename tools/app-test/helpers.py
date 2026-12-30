# What the page tests share: `from helpers import ok, client`.
import json,urllib.error,urllib.request

def ok(what,x): print(f"{'ok  ' if x else 'FAIL'} {what}\n",end='',flush=True) # (in one piece, for tests with several parts at once)

def client(base):
    """api(path) to get and api(path, body) to send, as the app page does; an error's reply is returned, not raised."""
    def api(p,b=None):
        r=urllib.request.Request(base+p,json.dumps(b).encode() if b is not None else None,{'Content-Type':'application/json','X-Deskbot':'1','Origin':base})
        try: return json.load(urllib.request.urlopen(r,timeout=60))
        except urllib.error.HTTPError as e: return json.load(e)
    return api

def ai_row(pg,name,setup=False):
    """Opens an AI's row under Platform and Connection, by its name; with setup, its connection too. Gives the row."""
    r=pg.locator('.airow',has=pg.locator('summary > b',has_text=name)).first
    if not r.evaluate('e=>e.open'): r.locator('> summary').click(); pg.wait_for_timeout(400)
    b=r.locator('.aitop button',has_text='Set Up').or_(r.locator('.aitop button',has_text='Change')).first
    if setup and b.count() and b.inner_text()!='Hide Setup': b.click(); pg.wait_for_timeout(300)
    return r
