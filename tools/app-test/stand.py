import asyncio,json,ssl,base64,hashlib,datetime as D,http.server,threading,os,sys
import websockets
from websockets.asyncio.server import serve
b=lambda x:base64.b64encode(hashlib.sha256(x.encode()).digest()).decode()
st={'rec':False,'live':False,'scene':'Webcam','bad':False}
async def obs(ws):
    await ws.send(json.dumps({'op':0,'d':{'rpcVersion':1,'authentication':{'challenge':'cc','salt':'ss'}}}))
    m=json.loads(await ws.recv())
    if m['d'].get('authentication')!=b(b('pw12'+'ss')+'cc'): await ws.close(4009,'no'); return
    await ws.send(json.dumps({'op':2,'d':{}}))
    async for t in ws:
        d=json.loads(t)['d']; q=d['requestType']; r={}; ok=True
        if q=='GetVersion': r={'obsVersion':'31.0.2'}
        elif q=='GetRecordStatus': r={'outputActive':st['rec'],'outputTimecode':'00:01:05.123','outputPaused':False}
        elif q=='GetStreamStatus': r={'outputActive':st['live'],'outputTimecode':'00:00:00.000'}
        elif q=='GetSceneList': r={'currentProgramSceneName':st['scene'],'scenes':[{'sceneName':'Desktop'},{'sceneName':'Webcam'}]}
        elif q=='ToggleRecord': st['rec']^=True; r={'outputActive':st['rec']}
        elif q=='SetCurrentProgramScene': st['scene']=d['requestData']['sceneName']
        elif q=='SaveReplayBuffer': ok=False
        await ws.send(json.dumps({'op':7,'d':{'requestId':d['requestId'],'requestType':q,'requestStatus':{'result':ok,'code':100,**({} if ok else {'comment':'Replay buffer is not available.'})},'responseData':r}}))
async def nas(ws):
    assert ws.request.path=='/api/current'
    async for t in ws:
        m=json.loads(t); q=m['method']; r=None; err=None
        if os.path.exists('/tmp/stand/bad'): st['bad']=True
        if q=='auth.login_with_api_key': r= False
        elif q=='auth.login_ex': r={'response_type':'SUCCESS' if m['params'][0]['username']=='robin' and m['params'][0]['api_key']=='1-key' else 'AUTH_ERR'}
        elif q=='system.info': r={'hostname':'vault','version':'25.10.1','uptime_seconds':5}
        elif q=='pool.query': r=[{'name':'tank','status':'DEGRADED' if st['bad'] else 'ONLINE','healthy':not st['bad'],'size':24e12,'allocated':15e12,'scan':{'state':'FINISHED'}}]
        elif q=='pool.dataset.query': r=[{'id':'tank','used':{'parsed':7.4e12},'available':{'parsed':3.9e12}}]
        elif q=='disk.temperatures': r={'sda':38,'sdb':41,'sdc':36,'sdd':39,'sde':40}
        elif q=='alert.list': r=[{'uuid':'x1','level':'CRITICAL','dismissed':False,'formatted':'Pool <b>tank</b> state is DEGRADED: one or more devices has been removed.'}] if st['bad'] else []
        else: err={'message':'no'}
        await ws.send(json.dumps({'jsonrpc':'2.0','id':m['id'],**({'error':err} if err else {'result':r})}))
class H(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def do_GET(s):
        n=D.datetime.now(D.timezone.utc); f=lambda m:(n+D.timedelta(minutes=m)).strftime('%Y%m%dT%H%M%SZ')
        if s.path.startswith('/cal'): o='BEGIN:VCALENDAR\r\n'+''.join(f'BEGIN:VEVENT\r\nUID:{t}\r\nDTSTART:{f(m)}\r\nDTEND:{f(m+30)}\r\nSUMMARY:{t}\r\nEND:VEVENT\r\n' for t,m in (('Team stand-up',8),('Mix review with Sam',95)))+'BEGIN:VEVENT\r\nUID:bd\r\nDTSTART;VALUE=DATE:'+n.strftime('%Y%m%d')+'\r\nSUMMARY:Mum\'s birthday\r\nEND:VEVENT\r\n'+'END:VCALENDAR\r\n'
        elif s.path.startswith('/search'): o=json.dumps({'results':[{'name':'Leeds','admin1':'England','country':'United Kingdom','latitude':53.8,'longitude':-1.55}]})
        elif s.path.startswith('/forecast'):
            import time; q=int(time.time())//900*900; m=q//86400*86400; dry=os.path.exists('/tmp/stand/dry')
            wet=(lambda i:3<=i<=9) if dry else (lambda i:i<=6)
            o=json.dumps({'utc_offset_seconds':0,'current':{'temperature_2m':6.4,'weather_code':3 if dry else 61,'is_day':1},'daily':{'time':[m+86400*i for i in range(6)],'weather_code':[61,80,2,0,73,3],'temperature_2m_max':[9.2,8,7,5,2,6],'temperature_2m_min':[2.1,1,0,-1,-2,1],'precipitation_probability_max':[60,70,20,5,60,30]},'minutely_15':{'time':[q+900*i for i in range(96)],'precipitation':[0.3 if wet(i) else 0 for i in range(96)],'weather_code':[61]*96}})
        else: o=json.dumps({'current':{'temperature_2m':6.4,'weather_code':61},'daily':{'temperature_2m_max':[9.2],'temperature_2m_min':[2.1],'precipitation_probability_max':[60]}})
        s.send_response(200); s.end_headers(); s.wfile.write(o.encode())
async def main():
    threading.Thread(target=http.server.ThreadingHTTPServer(('127.0.0.1',9911),H).serve_forever,daemon=True).start()
    c=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); c.load_cert_chain('/tmp/stand/c.pem','/tmp/stand/k.pem')
    async with serve(obs,'127.0.0.1',4456), serve(nas,'127.0.0.1',9943,ssl=c): await asyncio.Future()
asyncio.run(main())
