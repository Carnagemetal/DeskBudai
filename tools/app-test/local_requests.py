# Everyday requests answered on the PC, with no AI: tools/app-test/run.sh local_requests.py
import asyncio,json,urllib.request,websockets
E='/tmp/e2e/'
def ok(what,x,more=''): print('ok  ' if x else 'FAIL',what,'' if x else more)
ASKS=[ # said, what the answer has in it
 ('Take a note: the meter reading is 4512.','Noted'),('read my last note','The meter reading is 4512.'),
 ('add milk and eggs to my shopping list','Added Milk and Eggs to Shopping'),("what's on my shopping list",'Shopping: Milk and Eggs'),
 ('tick off the milk','Ticked off Milk'),('undo that','Undone'),('remove eggs from the shopping list','Removed Eggs'),('undo that','Undone'),
 ('make a packing list with socks and a charger','Packing list: Socks and A charger'),('delete the packing list','Deleted Packing'),
 ('new sticky ring the dentist','Sticky made'),('set an alarm for 7 am','Alarm set for 7:00'),('cancel my alarm','Alarm for 7:00 cancelled'),
 ('set a reminder to water the plants at 6 pm',"I'll remind you"),('what reminders do i have','Water the plants'),('cancel the plants reminder','Cancelled: Water the plants'),
 ("what's on tomorrow",'on tomorrow'),("what's 18% of 240",'43.2'),('what time is it',"It's "),('how many miles is 10 km','6.21 miles'),
]
async def main():
    w=await websockets.connect('ws://127.0.0.1:8797',max_size=None); got=[]
    async def read():
        async for m in w:
            if isinstance(m,str): got.append(json.loads(m))
    asyncio.create_task(read()); await w.send(json.dumps({'t':'hello','name':'deskbot','token':'test-token-123','bin':2})); await asyncio.sleep(4)
    async def ask(text):
        got.clear(); await w.send(json.dumps({'t':'ask','text':text})); end=asyncio.get_event_loop().time()+15
        while asyncio.get_event_loop().time()<end and {'t':'busy','on':False} not in got: await asyncio.sleep(.05)
        return next((m.get('text','') for m in got if m['t'] in ('reply','toast','error')),'(nothing)')
    for said,want in ASKS:
        a=await ask(said); ok(said,want in a,a)
    a=await ask('set an alarm for 6.30 am on weekdays'); a=await ask('turn off the alarm'); ok('one that repeats is only switched off','switched off' in a and '"off": true' in open(E+'deskbot_calendar.json').read().replace('"off":true','"off": true'),a)
    import urllib.request; urllib.request.urlopen(urllib.request.Request('http://127.0.0.1:8798/api/config',data=json.dumps({'voice':{'commands':False}}).encode(),headers={'Content-Type':'application/json','X-Deskbot':'1'})); await asyncio.sleep(1)
    for said,want in (('take a note the boiler man comes Friday','Noted'),('add eggs to my shopping list','Eggs'),('wake me at 7','Alarm set')): a=await ask(said); ok('voice commands off: '+said,want in a,a)
    a=await ask('what is the tallest mountain in Wales'); ok('a real question still goes to the AI','Wyddfa' in a,a)
    log=open(E+'bridge.log').read()
    ok('nothing said is in the log',not any(x in log for x in ('meter reading','4512','dentist','water the plants','Water the plants','Milk')))
    ok('no usage check while idle','live usage' not in log)
asyncio.run(main())
