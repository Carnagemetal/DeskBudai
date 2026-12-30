# A bot that goes silent (its plug pulled: nothing closes the link): tools/app-test/run.sh gone.py   (about a minute)
import asyncio, json, threading, time
import websockets
from helpers import ok, client
api = client('http://127.0.0.1:8798'); news, bot, deaf = [], {}, threading.Event()
async def link(name, more, on):
    async with websockets.connect('ws://127.0.0.1:8797', max_size=None, ping_interval=None) as w:
        await w.send(json.dumps({'t': 'hello', 'name': name, 'token': 'test-token-123', 'bin': 2, **more}))
        async for m in w:
            if isinstance(m, str): on(json.loads(m))
            if name == 'deskbot' and deaf.is_set(): w.transport.pause_reading(); await asyncio.sleep(600)
start = lambda *a: threading.Thread(target=lambda: asyncio.run(link(*a)), daemon=True).start()
start('desktop', {'more': True, 'all': True}, lambda m: m['t'] == 'news' and news.append((time.time(), m)))
start('deskbot', {}, lambda m: bot.update({m['t']: 1}))
here = lambda: next(b for b in api('/api/bots')['list'] if b['main'])['connected']
time.sleep(4); ok('it is connected', here())
time.sleep(32); ok('a quiet one that still answers stays', here() and not news)
deaf.set(); t0 = time.time()
while here() and time.time() - t0 < 60: time.sleep(.5)
gone = time.time() - t0; print(f'   shown as disconnected after {gone:.0f} s'); ok('noticed soon, though nothing closed the link', not here() and gone < 45)
while not news and time.time() - t0 < 90: time.sleep(.5)
print('  ', news and (round(news[0][0] - t0), news[0][1]['head'], news[0][1]['text'])); ok('the Companion shows it, for the main bot too', bool(news) and news[0][1]['kind'] == 'offline')
time.sleep(12); ok('once', len(news) == 1)
deaf.clear(); start('deskbot', {}, lambda m: None); t1 = time.time()
while len(news) < 2 and time.time() - t1 < 20: time.sleep(.5)
ok('and that it is back', len(news) == 2 and 'is back' in news[1][1]['text'])
