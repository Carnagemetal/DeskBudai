// ---- options B, C and D of N1 (battery low), N2 (checks passed) and N3 (focus time starts)
{const{win,cap,PR,OUT}=N;
// the shared frame, with the picture kept clear of the text box
const cut=f=>f&&((x,t)=>{f(x,t);x.clearRect(0,189,160,26)}),ann=o=>N.ann({...o,back:cut(o.back),art:cut(o.art),front:cut(o.front)});
const W0='#F4F5FA',px=v=>v/CP,snd=l=>{SC[SC.length-1].snd=l};
// where the leader's eyes are, in art squares (for bodies that travel with them)
const at=(t,P)=>{const k=K(t,[.2,0],[1.1,1],[OUT,1],[6.45,0]),p=go(k,P[0],P[1],P[2],14);return[px(p.X),px(p.Y)]};
const tick=(x,X,Y,c,w=2)=>{lin(x,X-4,Y,X-1,Y+3,c,w);lin(x,X-1,Y+3,X+5,Y-4,c,w)};
const flame=(x,X,Y,s,t,cs=['#E2483D','#FF8A2A','#FFD65A'])=>cs.forEach((c,j)=>{const h=s*(1-.27*j);for(let i=0;i<h*1.7;i++){const w=h*.6*Math.sin(Math.PI*Math.min(1,.28+.72*i/(h*1.7)));bx(x,X-w+Math.sin(t*7+i*.45)*i*.09,Y-i,2*w,1,c)}});
const cord=(x,a,b,c,sag=14)=>{let q=a;for(let i=1;i<=24;i++){const u=i/24,p=[mix(a[0],b[0],u),mix(a[1],b[1],u)+sag*4*u*(1-u)];lin(x,q[0],q[1],p[0],p[1],bl(c,'#000000',.45),3);lin(x,q[0],q[1]-1,p[0],p[1]-1,c,1);q=p}};

// ---------------- N1: battery low
// N1B a tiny spaceship runs flat in deep space; an extension lead drifts up from the nearest planet
{const P=t=>[270+5*Math.sin(t*1.7),424+7*Math.sin(t*2.2),.72];
ann({n:'N1B',name:'Space Breakdown',when:'A bot’s battery is low',line:'A little spaceship coughs to a stop among the stars. The nearest socket is a planet away, on a very long lead.',keys:[.8,1.7,2.8,4,5.42,6.3],
 card:t=>({head:'BATTERY LOW · GARAGE BOT',lines:['8% left','Plug it in soon'],btn:['OK','Remind Me Later'],alert:1}),
 pos:P,spots:t=>[[56,322+5*Math.sin(t*2),.32],[290,322+4*Math.sin(t*2+2),.29],[392,486+5*Math.sin(t*2+4),.32]],
 back:(x,t)=>{bands(x,160,40,215,['#080818','#0C0B24','#130F33','#1C1444']);const u=Math.max(0,t-PR),go_=t*5*K(t,[1,1],[2.6,.45])+260*u*u,L=1+Math.min(26,120*u);
  for(let i=0;i<70;i++){const d=.4+.9*rnd(i+7),X=((rnd(i)*190-go_*d)%190+190)%190-15,Y=44+rnd(i+200)*145;bx(x,X,Y,i%9==0&&L<2?2:L*d,i%9==0?2:1,['#fff','#A9B4E8','#FFE39A'][i%3])}
  glowD2(x,16,190,46,'#FF8A5A',.35);dsc(x,16,192,32,'#8E3B3A');dsc(x,14,189,30,'#C85A48');dsc(x,9,183,22,'#E27B5A');for(const[a,b,r]of[[20,176,4],[6,172,3],[30,186,3],[10,185,4]]){dsc(x,a,b,r,'#8E3B3A',r*.7);dsc(x,a,b+1,r-1,'#B24E42',r*.5)}
  dsc(x,142,112,9,'#3C5C9C');dsc(x,140,110,7,'#6A93D8');rng(x,142,112,16,'#C9B8F5',4,1);dsc(x,140,109,6,'#6A93D8',4)},
 art:(x,t)=>{const[ex,ey]=P(t),X=px(ex),Y=px(ey),on=K(t,[PR,0],[PR+.18,1]),c=t<PR?Math.sin(t*34)*hill(t%1.25,.1,.4):0,CX=X-1+c;
  // the lead from the planet's own socket
  bx(x,22,160,9,8,'#C6CBDA');bx(x,22,160,9,1,'#fff');bx(x,24,163,1,3,'#23252C');bx(x,28,163,1,3,'#23252C');const s=[mix(50+4*Math.sin(t*1.8),CX-25,on),mix(179+3*Math.sin(t*2.4),Y+20,on)];cord(x,[27,166],s,'#FF9A2E',9);
  if(t<PR){for(let i=0;i<4;i++){const u=((t*.8+i*.25)%1);dsc(x,CX-41-15*u,Y+3-7*u+3*Math.sin(i*2),(1+4*u)*(1-u*.5),i%2?'#5A5F78':'#7C829C')}}else{for(let i=0;i<34*on;i++)bx(x,CX-39-i,Y+3-(7-i*.2)+Math.sin(t*60+i)*.8,1,2*(7-i*.2),i<9?'#fff':i<20?'#8FE3FF':'#4C86EA')}
  plate4(x,CX,Y,[[-30,-4],[-39,-22],[-28,-20],[-12,-5]],tone('#E2483D'));plate4(x,CX,Y,[[-24,12],[-36,24],[-24,24],[-6,14]],tone('#E2483D'));bx(x,CX-39,Y-5,6,17,'#565B6C');bx(x,CX-39,Y-5,2,17,'#8E93A8');
  plate4(x,CX,Y,[[-34,-6],[-20,-13],[14,-13],[30,-6],[42,4],[30,13],[12,18],[-20,17],[-34,11]],tone('#C9CEDF'));for(let i=0;i<10;i++)bx(x,CX+31+i,Y-4+i*.7,1,14-i*1.4,i?'#E2483D':'#8f2a2a');
  dsc(x,CX+1,Y-1,20,'#565B6C',15);dsc(x,CX+1,Y-1,18,'#10162F',13);for(let i=0;i<9;i++)bx(x,CX-12+i,Y-9-i*.35,2,1,'#4A5B94');
  const n=t<PR?1:1+R_(4*on);for(let i=0;i<5;i++)bx(x,CX-3+i*5,Y+14,4,3,i<n?t<PR?(t*1.4%1<.55?'#FF5A4A':'#7a2b2b'):'#3DDC84':'#2B2E38');
  bx(x,CX-28,Y+15,7,5,'#23252C');plate4(x,s[0],s[1],[[-4,-1],[4,-1],[4,6],[2,8],[-2,8],[-4,6]],tone('#FF9A2E'));if(on<1){bx(x,s[0]-3,s[1]-4,1,3,'#E6E9F4');bx(x,s[0]+2,s[1]-4,1,3,'#E6E9F4')}burst3(x,t,PR+.12,CX-25,Y+20,24,60,['#FFE39A','#8FE3FF','#fff'],.5,10,4)},
 mateProp:(x,t,c)=>{rng(x,80,79,25,'#C9CEDF',21,3);for(let i=0;i<8;i++)bx(x,62+i,68-i,2,1,'#fff');bx(x,79,52,2,7,'#C9CEDF');dsc(x,80,50,3,c);bx(x,66,98,28,4,c)},
 eyes:(e,t)=>{e.open*=1-.42*win(t,1.4,PR-.1,.5);e.x-=11*(hill(t,1.7,2.7)+hill(t,3.3,4.6));e.y+=6*hill(t,1.7,2.7)+6*hill(t,3.3,4.6);joyful(e,t,PR+.1,6.2,4)}});
snd([[500,220,60,500,.1,'sq'],[1300,120,70,160,.1,'no'],[2500,110,60,160,.1,'no'],[3800,100,50,200,.1,'no'],[5130,700,900,70,.18,'sq'],[5200,120,900,500,.14,'sin']])}

// N1C a side-on game level: one heart left, overtaken by a snail, and the charging stone at last
{const GY=174,P=t=>[172,440-2.5*Math.abs(Math.sin(t*4))*win(t,1.1,PR-.1,.2),.62];
const heart=(x,X,Y,on,c='#FF4D6A')=>{const f=(a,b,w,h,k)=>bx(x,X+a,Y+b,w,h,k),o='#140d24',m=on?c:'#3A3158';[[1,0,4,1],[7,0,4,1],[0,1,12,5],[1,6,10,2],[2,8,8,1],[3,9,6,1],[4,10,4,1],[5,11,2,1]].forEach(q=>f(...q,o));[[2,1,2,1],[8,1,2,1],[1,2,10,3],[2,5,8,2],[3,7,6,1],[4,8,4,1],[5,9,2,1]].forEach(q=>f(...q,m));if(on)f(2,2,2,2,'#FFD0D8')};
ann({n:'N1C',name:'One Heart Left',when:'A bot’s battery is low',line:'Four hearts gone and one blinking. Even the snail is faster, but the charging stone is just ahead.',keys:[.8,1.8,2.9,4.3,5.4,6.3],
 card:t=>({head:'BATTERY LOW · HALLWAY BOT',lines:['9% left','Plug it in soon'],btn:['OK','Remind Me Later'],alert:1}),
 pos:P,spots:()=>[[34,447,.29],[95,449,.26],[404,310,.28]],
 back:(x,t)=>{const w=t*13;bands(x,160,40,GY,['#1A1040','#24164F','#321E62','#46296F','#5F3674']);for(let i=0;i<26;i++)bx(x,rnd(i)*160,46+rnd(i+40)*70,1,1,'#C9B8F5');dsc(x,120,116,11,'#F1DDB0');dsc(x,116,113,9,'#46296F');
  for(let i=0;i<160;i++){const h=20+9*Math.sin((i+w*.3)*.05)+5*Math.sin((i+w*.3)*.13);bx(x,i,GY-h,1,h,'#2A1B50');const h3=9+6*Math.sin((i+w*.6)*.08+2);bx(x,i,GY-h3,1,h3,'#1E3E55')}
  for(let i=-1;i<12;i++){const X=i*16-w%16,n=Math.floor(w/16)+i;bx(x,X,GY,16,16,'#5A3B5E');bx(x,X,GY,16,1,'#8FF0B0');bx(x,X,GY+1,16,3,'#2E9B78');for(let q=0;q<16;q+=4)bx(x,X+q,GY+4,2,1+(q+n&4?1:0),'#2E9B78');bx(x,X+15,GY+4,1,12,'#38233F');bx(x,X,GY+15,16,1,'#38233F');bx(x,X+4,GY+8,3,2,'#7A5378');bx(x,X+10,GY+11,3,2,'#47304C')}
  for(let i=0;i<4;i++){const X=((i*53+30-w)%212+212)%212-20;if(i%2){bx(x,X,GY-9,2,9,'#2E9B78');dsc(x,X+1,GY-11,4,i==1?'#EC6A58':'#FFC740');dsc(x,X+1,GY-11,1.5,'#fff')}else{dsc(x,X,GY-3,8,'#1E6B5E',6);dsc(x,X-2,GY-5,4,'#2E9B78',3)}}},
 art:(x,t)=>{for(let i=0;i<5;i++){const f=i?K(t,[PR+.05+i*.06,0],[PR+.1+i*.06,1]):1;heart(x,8+i*14,100-(i?3*hill(t,PR+.05+i*.06,PR+.25+i*.06):0),i?f>.5:t>PR||t*1.4%1<.6)}
  // the charging stone scrolls in and lights up
  const w=t*13,X=102+(PR-Math.min(t,PR))*26,on=K(t,[PR,0],[PR+.15,1]);if(X<190){glowD2(x,X,GY-22,30,'#5FF0E0',.25+.5*on);plate4(x,X,GY,[[-13,0],[-11,-30],[-5,-38],[5,-38],[11,-30],[13,0]],tone('#56668C'));for(const[a,b]of[[-9,-6],[4,-9],[-7,-33]])bx(x,X+a,GY+b,5,1,'#33405F');const c=on?'#FFF6C0':'#5FF0E0';[[2,-31,4],[0,-28,5],[-3,-25,6],[-4,-22,10],[0,-19,5],[-1,-16,4],[-3,-13,4],[-4,-10,2]].forEach(([a,b,q])=>bx(x,X+a,GY+b,q,3,c))}
  // the snail that overtakes
  const sx=K(t,[1.4,-14],[4.9,176])+2*Math.sin(t*5);bx(x,sx-9,GY-4,20,4,'#E8C27A');bx(x,sx-9,GY-1,20,1,'#A8804A');bx(x,sx+7,GY-9,4,7,'#E8C27A');for(const q of[7,10]){bx(x,sx+q,GY-13,1,5,'#E8C27A');bx(x,sx+q,GY-14,2,2,'#fff')}dsc(x,sx-1,GY-9,7,'#8a3b5c');dsc(x,sx-2,GY-10,5,'#C85A86');rng(x,sx-1,GY-9,3,'#8a3b5c',3,1);if(t>1.6&&t<4.8)for(let i=0;i<3;i++)bx(x,sx-17-i*3,GY-4-i*4,5,1,'#fff');
  // the tired hero
  const[a,b]=at(t,P(t)),st=t<PR-.1?Math.sin(t*4):0;for(const q of[-1,1])bx(x,a+q*6-3,GY-4-Math.max(0,q*st)*3-(GY-17-b),6,4,'#B4661C');plate4(x,a,b,[[-17,-6],[-13,-10],[13,-10],[17,-6],[17,8],[13,13],[-13,13],[-17,8]],['#0B0715','#120C22','#171029','#1D1533','#4A3C78']);burst3(x,t,PR+.08,72,150,40,60,['#FF4D6A','#5FF0E0','#FFE39A'],.7,-20,6);
  for(let i=0;i<2;i++){const u=(t*.7+i*.5)%1;if(t>1.4&&t<PR)bx(x,a-19-u*5,b-9+u*9,2,3,'#8FD0FF')}},
 hat:(x,t,c)=>{const C=c==W0?'#8f5be0':c,s=Math.sin(t*4)*2;plate4(x,80,62,[[-20,2],[-17,-9],[-6,-16],[8,-16],[17,-9],[20,2]],tone(C));bx(x,58,60,44,6,'#F1DDB0');for(let i=0;i<44;i+=4)bx(x,58+i,60,1,6,'#C9A870');dsc(x,82+s,43,5,'#F1DDB0');dsc(x,81+s,42,3,'#fff')},
 eyes:(e,t)=>{e.open*=1-.4*win(t,1.2,PR-.1,.4);e.x+=11*K(t,[2.3,0],[2.8,1],[PR,1],[OUT,0]);e.y+=3*win(t,1.2,PR-.2);joyful(e,t,PR+.08,6.2,5)}});
snd([[600,196,196,120,.1,'sq'],[760,165,165,120,.1,'sq'],[920,131,131,260,.1,'sq'],[2000,440,440,60,.06,'sq'],[3200,440,440,60,.06,'sq'],[4400,440,440,60,.06,'sq'],[5080,523,523,70,.14,'sq'],[5150,659,659,70,.14,'sq'],[5220,784,784,70,.14,'sq'],[5290,1047,1047,220,.14,'sq']])}

// N1D the kitchen drawer answer to a flat battery: wire up the potatoes
{const TX=[16,42,68,94],TA=[.95,1.5,2.05,2.6],P=()=>[156,392,.66],lit=t=>t>PR?K(t,[PR,.2],[PR+.12,1]):TA.reduce((s,a)=>s+.32*clamp((t-a-.25)/.1)*Math.exp(-Math.max(0,t-a-.25)*2.2),.04)+.05*(1+Math.sin(t*9));
ann({n:'N1D',name:'Potato Power',when:'A bot’s battery is low',line:'No plug? Then potatoes. Each one buys a flicker, until the real lead goes in and lunch is ready too.',keys:[.8,1.4,2.45,3.7,5.42,6.3],
 card:t=>({head:'BATTERY LOW · KITCHEN BOT',lines:['7% left','Plug it in soon'],btn:['OK','Remind Me Later'],alert:1}),
 pos:P,spots:()=>[[28,392,.27],[262,392,.3],[262,330,.27]],
 back:(x,t)=>{bx(x,0,44,160,130,'#17363C');for(let j=0;j<14;j++)for(let i=0;i<14;i++){const X=i*13-(j%2)*6,Y=44+j*10;bx(x,X,Y,12,9,rnd(i*7+j*31)<.25?'#22505A':'#1D444C');bx(x,X,Y,12,1,'#2C636E')}const l=lit(t);if(l>.1)glowD2(x,132,126,44,'#FFD65A',l*.9);bx(x,0,174,160,15,'#8a5528');bx(x,0,174,160,2,'#D79A5C');for(let i=0;i<9;i++)bx(x,(i*37)%150,179+(i*5)%8,18,1,'#6b3f1d')},
 art:(x,t)=>{const l=lit(t),done=t>PR+.1;TX.forEach((X,i)=>{const u=clamp((t-TA[i])/.25),y=mix(-64,0,u*u)-4*hill(t,TA[i]+.25,TA[i]+.5);if(t<TA[i])return;const Y=167+y;dsc(x,X,Y,11,'#5F3A1C',8);dsc(x,X-1,Y-1,10,'#A8743C',7);dsc(x,X-3,Y-2,6,'#C9955A',4);for(const[a,b]of[[4,2],[-5,3],[6,-3],[0,4]])bx(x,X+a,Y+b,2,1,'#6E4A24');
   if(done){plate4(x,X,Y-6,[[-6,0],[-3,-3],[3,-3],[6,0],[3,4],[-3,4]],tone('#FFE9A8'));bx(x,X-2,Y-9,5,4,'#FFC740');bx(x,X-2,Y-9,5,1,'#FFF1B8')}else{bx(x,X-6,Y-12,2,7,'#D98A4A');bx(x,X+5,Y-12,2,7,'#C6CBDA')}});
  if(!done)for(let i=0;i<4;i++){if(t<TA[i]+.25)break;const a=TX[i]+6,b=i<3&&t>TA[i+1]+.25?TX[i+1]-5:null;if(b)cord(x,[a,155],[b,155],i%2?'#4C86EA':'#E2483D',-7);else cord(x,[a,155],[124,150],'#FFC740',-6)}
  // the bulb
  bx(x,117,170,31,5,'#3B3E49');bx(x,117,170,31,1,'#8E93A8');bx(x,126,144,13,26,'#8E93A8');for(let i=0;i<4;i++)bx(x,125,145+i*4,15,2,'#C6CBDA');const g_=bl('#33424C','#FFE88A',l);dsc(x,132,126,17,bl('#5A6C78','#FFC740',l),18);dsc(x,132,126,15,g_,16);bx(x,127,138,11,7,g_);lin(x,128,143,128,128,'#8a5528');lin(x,136,143,136,128,'#8a5528');for(let i=0;i<9;i++)bx(x,128+i,127+(i%2)*3,1,2,bl('#7a4a28','#FFFFFF',l));for(let i=0;i<7;i++)bx(x,121+i*.4,119+i,2,1,'#fff');if(t>PR)for(let i=0;i<9;i++){const a=Math.PI+i*Math.PI/8,r=K(t,[PR,18],[PR+.3,24]);lin(x,132+Math.cos(a)*r,124+Math.sin(a)*r,132+Math.cos(a)*(r+5),124+Math.sin(a)*(r+5),'#FFE39A',2)}
  // the real lead
  const k=K(t,[4.1,0],[4.6,.55],[PR-.02,.55],[PR+.08,1]),X=mix(176,148,k);cord(x,[X+7,166],[176,186],'#F4F5FA',3);if(k>0){plate4(x,X+3,166,[[-2,-5],[6,-5],[8,-2],[8,3],[6,6],[-2,6]],tone('#E6E9F4'));if(k<1){bx(x,X-3,163,4,1,'#FFC740');bx(x,X-3,167,4,1,'#FFC740')}}},
 front:(x,t)=>{if(t>PR)TX.forEach((X,i)=>steam3(x,t,PR+.05+i*.03,X,157,3,-24,.8,8,['#E8EEF6','#AEB8C8'],i))},
 hat:(x,t,c)=>{const C=c==W0?'#F4F5FA':bl(c,'#ffffff',.5),T=tone(C);for(const[a,b,r]of[[-12,52,9],[12,52,9],[0,47,11]]){dsc(x,80+a,b,r,T[1]);dsc(x,79+a,b-1,r-1,C)}plate4(x,80,67,[[-17,0],[-17,-12],[17,-12],[17,0]],tone(C));bx(x,63,63,34,3,c==W0?'#E2483D':c)},
 eyes:(e,t)=>{e.x+=K(t,[1,0],[1.2,-15],[1.6,-15],[1.8,-5],[2.1,-5],[2.3,4],[2.65,4],[2.9,14],[4.8,14],[PR+.3,0]);e.y+=K(t,[1,0],[1.2,8],[2.7,8],[3,0]);e.open*=1-.3*win(t,3.1,PR-.1,.3);joyful(e,t,PR+.08,6.2,5)}});
snd([[1200,140,80,90,.16,'sin'],[1250,300,500,120,.06,'sq'],[1750,140,80,90,.16,'sin'],[1800,320,520,120,.06,'sq'],[2300,140,80,90,.16,'sin'],[2350,340,540,120,.06,'sq'],[2850,140,80,90,.16,'sin'],[2900,360,560,120,.06,'sq'],[5120,900,1400,120,.16,'sq'],[5240,1568,1568,400,.12,'sin']])}

// ---------------- N2: the pull request's checks pass
// N2B a dragon inspects: one breath, one brazier, three ticks. Then it does the marshmallow
{const A=[1.35,1.8,2.25],BX=[22,48,74],P=t=>[118,456+2*Math.sin(t*20)*win(t,1.2,2.4,.2),.6],M=3.05;
ann({n:'N2B',name:'The Dragon Approves',when:'Your pull request’s checks pass',line:'The castle’s fussiest inspector lights a brazier for each check that passes, then sees to your marshmallow.',cheer:2.6,keys:[.85,1.5,2.4,3.25,4.3,6.3],
 card:t=>({head:'GITHUB · PULL REQUEST 27',lines:t<2.35?['Checks running…',`${3-A.filter(a=>t>a+.1).length} to go`]:['All checks passed','Ready for you to merge'],btn:['Open It','Later']}),
 pos:P,spots:()=>[[28,402,.25],[34,496,.27],[234,504,.26]],
 back:(x,t)=>{bx(x,0,44,160,171,'#1D1A35');for(let j=0;j<16;j++)for(let i=0;i<9;i++){const X=i*20-(j%2)*10,Y=44+j*9;bx(x,X,Y,19,8,rnd(i*5+j*17)<.3?'#2F2A52':'#272345');bx(x,X,Y,19,1,'#3B3566')}const n=A.filter(a=>t>a).length;for(let i=0;i<n;i++)glowD2(x,BX[i],108,26,'#FF8A2A',.55);bx(x,0,180,160,9,'#3B3452');bx(x,0,180,160,1,'#6A5F92')},
 art:(x,t)=>{BX.forEach((X,i)=>{bx(x,X-9,96,1,18,'#8E93A8');bx(x,X+8,96,1,18,'#8E93A8');const on=clamp((t-A[i])/.2);if(on>0)flame(x,X,114,11*on+1.5*Math.sin(t*6+i*2)*on,t+i);plate4(x,X,114,[[-11,0],[11,0],[8,6],[3,8],[-3,8],[-8,6]],tone('#6A5038'));bx(x,X-11,114,22,1,'#E3AE6A');plate4(x,X,124,[[-7,0],[7,0],[7,11],[0,15],[-7,11]],tone(on?'#1F9A5C':'#4A4668'));if(on>0)tick(x,X,129,'#fff')});
  // the dragon: neck, head, jaw
  const br=Math.max(...A.map(a=>hill(t,a-.18,a+.3)),.8*hill(t,M-.15,M+.45)),low=K(t,[2.6,0],[2.95,1],[4.9,1],[5.3,.4]),up=t<2.6?Math.max(...A.map(a=>hill(t,a-.3,a+.4))):0,inn=K(t,[.4,46],[1.05,0],[OUT,0],[OUT+.5,40]),X=118+inn-2*br,Y=134+low*11-up*5+1.2*Math.sin(t*2),G='#2FA06A',T=tone(G),D=tone('#D9A32A');
  plate4(x,X,Y,[[14,-8],[30,2],[46,30],[50,60],[14,60],[16,34],[4,14]],T);for(let i=0;i<5;i++)plate4(x,X+22+i*6,Y-1+i*9,[[-3,3],[4,-7],[5,6]],D);for(let i=0;i<5;i++)bx(x,X+15+i*.6,Y+20+i*6,9,4,'#E9D79A'),bx(x,X+15+i*.6,Y+23+i*6,9,1,'#A88E4E');
  const jw=3+9*br;plate4(x,X,Y+jw,[[-26,3],[-22,8],[2,11],[16,6],[14,0],[-20,0]],T);bx(x,X-20,Y+4,28,jw,'#5a1826');for(let i=0;i<4;i++)bx(x,X-19+i*7,Y+2+jw-3+1,2,3,'#fff');
  plate4(x,X,Y,[[-29,-1],[-27,-8],[-19,-11],[-8,-9],[-2,-18],[10,-20],[20,-12],[22,2],[14,8],[-24,5]],T);for(let i=0;i<5;i++)bx(x,X-23+i*7,Y+4,2,3,'#fff');bx(x,X-25,Y-7,3,2,'#0F3A26');
  plate4(x,X,Y,[[8,-18],[20,-34],[17,-20],[15,-14]],D);plate4(x,X,Y,[[15,-14],[32,-27],[24,-13],[20,-9]],D);const wk=t>3.9&&t<4.35||t>2.1&&t<2.2;bx(x,X-2,Y-12,9,7,'#0F3A26');if(wk)bx(x,X-1,Y-9,8,2,'#FFD65A');else{bx(x,X-1,Y-11,8,5,'#FFD65A');bx(x,X+1-low,Y-11,2,5,'#1A1016')}bx(x,X-3,Y-14,11,2,T[1]);
  // spectacles for a careful inspector
  rng(x,X+3,Y-9,7,'#F4F5FA',6,1);lin(x,X+10,Y-9,X+19,Y-12,'#F4F5FA');lin(x,X-4,Y-9,X-10,Y-7,'#F4F5FA');
  // fire
  A.concat(M).forEach((a,i)=>{const u=(t-a+.1)/.42;if(u<=0||u>=1)return;const q=i<3?[BX[i],112]:[92,158],s=[X-27,Y+5];for(let j=0;j<20;j++){const v=j/19;if(v>u*2||v<u*2-1)continue;const sw=(i<3?2+4*v:1.5+2*v)*Math.sin(Math.PI*clamp(.25+u*.75));dsc(x,mix(s[0],q[0],v),mix(s[1],q[1],v)-Math.sin(v*3.1)*(i<3?7:0)+Math.sin(t*30+j)*1.2,sw,j%3==0?'#FFD65A':j%3==1?'#FF8A2A':'#E2483D')}});
  // the fork and the marshmallow
  const k=K(t,[2.5,0],[2.9,1],[OUT,1],[OUT+.3,0]);if(k>0){const fx=mix(58,84,k);lin(x,58,170,fx,161,'#C6CBDA',2);const c=t>M+.2?'#E8B062':'#FFF6EA';plate4(x,fx+2,155,[[0,1],[2,0],[9,0],[11,1],[11,9],[9,10],[2,10],[0,9]],tone(c));if(t>M+.2)bx(x,fx+4,156,7,2,'#A8682E');if(t>M+.3)steam3(x,t,M+.3,fx+7,153,3,-16,1.4,7)}},
 hat:(x,t,c)=>{const C=c==W0?'#9DA3B5':c,T=tone(C);plate4(x,80,64,[[-27,4],[-24,-9],[-13,-19],[13,-19],[24,-9],[27,4],[20,1],[-20,1]],T);for(const q of[-1,1])bx(x,80+q*27-2,66,4,20,T[1]);const V=t>1.2&&t<2.5?6*win(t,1.2,2.2,.2):0;plate4(x,80,58+V,[[-21,3],[-18,-4],[18,-4],[21,3],[18,5],[-18,5]],tone(bl(C,'#000000',.2)));for(let i=0;i<9;i++)dsc(x,80+i*1.6,43-Math.sin(i*.35)*8,3,i%2?'#E2483D':'#B8324A')},
 eyes:(e,t)=>{e.x+=12*win(t,1.1,4.2,.3);e.y-=5*win(t,1.2,2.4,.3);joyful(e,t,2.45,2.95,5);joyful(e,t,3.4,4.9,8)}});
snd([[700,90,60,400,.16,'no'],[1250,500,120,350,.16,'no'],[1450,660,660,150,.1,'sin'],[1700,500,120,350,.16,'no'],[1900,784,784,150,.1,'sin'],[2150,500,120,350,.16,'no'],[2350,1047,1047,350,.13,'sin'],[2950,300,140,300,.08,'no']])}

// N2C an arcade dance machine: three arrows, three perfect steps
{const A=[1.35,1.85,2.35],LX=[52,80,108],HC2=['#FF4DA6','#35E0F0','#FFD23F'],PX=t=>K(t,[.9,224],[1.25,LX[0]*CP],[1.5,LX[0]*CP],[1.78,LX[1]*CP],[2,LX[1]*CP],[2.28,LX[2]*CP],[2.55,LX[2]*CP],[3,224]),P=t=>[PX(t)+(t>3?18*Math.sin((t-3)*5)*win(t,3,4.9,.4):0),458-A.reduce((s,a)=>s+20*hill(t,a-.35,a),0)-(t>3?7*Math.abs(Math.sin((t-3)*5))*win(t,3,4.9,.4):0),.58];
const arrow=(x,X,Y,d,c,f=1)=>{const T=tone(c);x.save();x.translate(R_(X),R_(Y));x.rotate([-Math.PI/2,0,Math.PI/2][d]);if(f)plate4(x,0,0,[[0,-9],[9,1],[4,1],[4,8],[-4,8],[-4,1],[-9,1]],T);else{for(let i=0;i<9;i++){bx(x,-i-1,-9+i,2,2,c);bx(x,i-1,-9+i,2,2,c)}for(const q of[-1,1]){bx(x,q*4-1,1,2,7,c);bx(x,q>0?4:-9,0,5,2,c)}bx(x,-5,7,10,2,c)}x.restore()};
ann({n:'N2C',name:'Perfect Steps',when:'Your pull request’s checks pass',line:'Three arrows drop down a neon dance machine, one for each check. Three perfect steps and the floor goes wild.',cheer:2.5,keys:[.9,1.36,1.86,2.5,4,6.3],
 card:t=>({head:'GITHUB · PULL REQUEST 31',lines:t<2.4?['Checks running…',`${3-A.filter(a=>t>a).length} to go`]:['All checks passed','Ready for you to merge'],btn:['Open It','Later']}),
 pos:P,spots:t=>[[44,356,.29],[404,356,.29],[44,300,.27]].map(([X,Y,S],i)=>[X,Y-5*Math.abs(Math.sin(t*5+i))*win(t,2.5,5,.3),S]),
 back:(x,t)=>{bx(x,0,44,160,171,'#0A0616');const go_=K(t,[2.35,0],[2.7,1]);for(let i=0;i<5;i++){const a=-1.57+(i-2)*.32+.18*Math.sin(t*1.6+i)*go_,c=[...HC2,'#9468EA','#3DDC84'][i];for(let r=0;r<150;r+=1){const w=r*.07;x.fillStyle=c;x.globalAlpha=.1+.16*go_;x.fillRect(R_(80+Math.cos(a)*r-w),R_(189+Math.sin(a)*r),R_(2*w)+1,1)}}x.globalAlpha=1;
  // the floor of lit squares
  for(let j=0;j<5;j++){const y0=170+[0,2,5,9,14][j],h=[2,3,4,5,6][j];for(let i=-6;i<6;i++){const s=13+j*3,o=(i+j+Math.floor(t*2))%3,c=HC2[(o+3)%3];bx(x,80+i*s,y0,s-1,h,bl('#1A1236',c,go_*.75+.12))}}},
 art:(x,t)=>{const on=t>2.35;for(const q of[0,1]){const X=q?130:2;for(let i=0;i<2;i++){const Y=133+i*28;plate4(x,X,Y,[[0,0],[28,0],[28,27],[0,27]],tone('#3A2A66'));const b=on?1.5*Math.sin(t*10):0;dsc(x,X+14,Y+14,10+b,'#0A0616');dsc(x,X+14,Y+14,8+b,HC2[(i+q)%3]);dsc(x,X+14,Y+14,5+b,'#1A1236');dsc(x,X+14,Y+14,2,'#C9B8F5')}}
  LX.forEach((X,i)=>{const hit=t-A[i];for(let y=98;y<144;y+=4)bx(x,X-12,y,1,2,'#4A3A80'),bx(x,X+11,y,1,2,'#4A3A80');arrow(x,X,132,i,hit>0?HC2[i]:'#7A6AB0',hit>0);if(hit<0&&hit>-1){arrow(x,X,132+hit*42,i,HC2[i]);}if(hit>0&&hit<.5)rng(x,X,132,10+26*hit,HC2[i],10+26*hit,2);burst3(x,t,A[i],X,132,22,50,[HC2[i],'#fff'],.6,10,i*7);if(hit>.02&&hit<.46)t3(x,'GREAT',X,109-9*hit,1,HC2[i])});
  if(t>2.8)t3(x,'3 HIT COMBO!',80,103,2,'#FFD23F','#2a0f38',i=>t<2.8+i*.035?999:-3*hill((t*1.6+3-i*.08)%1.6,.1,.5));burst3(x,t,2.4,80,130,60,75,[...HC2,'#fff'],1.2,50,31)},
 hat:(x,t,c)=>{const C=c==W0?'#FF4DA6':c;for(let i=0;i<7;i++){const X=62+i*6,h=17+13*Math.sin(Math.PI*(i+.5)/7)+1.5*Math.sin(t*9+i);plate4(x,X,66,[[-4,0],[(i-3)*1.2,-h],[4,0]],tone(i%2?C:bl(C,'#ffffff',.3)))}bx(x,58,64,44,3,'#35E0F0')},
 eyes:(e,t)=>{e.x+=K(t,[1.1,0],[1.3,-11],[1.55,-11],[1.8,0],[2.05,0],[2.3,11],[2.6,11],[2.9,0]);e.y+=A.reduce((s,a)=>s+6*hill(t,a-.05,a+.25),0);e.roll+=.12*Math.sin((t-3)*5)*win(t,3,4.9,.4);joyful(e,t,2.5,4.9,7)}});
snd([...tune(.6,[165,0,165,196,0,165],.07,125),[1350,659,659,130,.15,'sq'],[1850,784,784,130,.15,'sq'],[2350,1047,1047,300,.16,'sq'],...tune(2.8,[262,330,392,523,392,523,659,0,523,659,784,1047],.07,150)])}

// N2D the branch line: three signals, then the points swing over and it joins the main line on your word
{const A=[1.3,1.8,2.3],SX=[60,92,124],TR=t=>K(t,[.35,-40],[1.05,14],[1.35,16],[1.8,32],[1.85,33],[2.35,50],[2.4,50],[2.9,58],[PR-.02,58],[PR+.42,92]),TY=X=>150+18*ease((X-56)/52),P=t=>[Math.max(8,TR(t))*CP,(TY(TR(t))-10)*CP,.42];
const rail=(x,X0,X1,f)=>{for(let X=X0;X<X1;X+=6){const y=f(X);bx(x,X,y+1,3,3,'#5F4030')}for(let X=X0;X<X1;X++){bx(x,X,f(X),1,1,'#C6CBDA');bx(x,X,f(X)+2,1,1,'#7A8096')}};
const wheel=(x,X,Y,r,a,c)=>{dsc(x,X,Y,r,'#15121F');rng(x,X,Y,r-1,c,r-1,1);for(const q of[0,1.57])lin(x,X-Math.cos(a+q)*(r-2),Y-Math.sin(a+q)*(r-2),X+Math.cos(a+q)*(r-2),Y+Math.sin(a+q)*(r-2),c)};
ann({n:'N2D',name:'Signals Green',when:'Your pull request’s checks pass',line:'Your little branch train rolls past three signals. All green, so the points are set for the main line.',cheer:2.6,keys:[.95,1.5,2.05,2.9,5.35,6.3],
 card:t=>({head:'GITHUB · PULL REQUEST 8',lines:t<2.35?['Checks running…',`${3-A.filter(a=>t>a).length} to go`]:['All checks passed','Ready for you to merge'],btn:['Open It','Later']}),
 pos:P,spots:t=>[60,108,156].map((X,i)=>[X+(1-K(t,[.4,0],[1.2,1]))*-60,474+Math.abs(Math.sin(t*3+i)),.26]),
 back:(x,t)=>{bands(x,160,40,140,['#0F2338','#14304A','#1C4560','#2A6274','#418083']);for(let i=0;i<18;i++)bx(x,rnd(i+3)*160,46+rnd(i+60)*62,1,1,'#DDEBFF');dsc(x,24,112,7,'#F6E7B8');dsc(x,22,110,5,'#FFF8DC');for(let i=0;i<160;i++){const h=24+9*Math.sin(i*.045+1),h_=14+6*Math.sin(i*.07+4);bx(x,i,146-h,1,h+43,'#1F4F52');bx(x,i,147-h_,1,h_+42,'#1E6148')}bx(x,0,146,160,43,'#1B5A3F');for(let i=0;i<60;i++)bx(x,rnd(i+9)*160,150+rnd(i+99)*38,2,1,'#2F7D54');for(const X of[8,146]){bx(x,X-1,134,3,9,'#4A3324');dsc(x,X,130,8,'#174A38');dsc(x,X-2,127,5,'#27705A')}},
 art:(x,t)=>{rail(x,0,160,()=>183);rail(x,0,132,X=>X<56?152:152+31*ease((X-56)/72));
  SX.forEach((X,i)=>{const on=t>A[i],b=X<70?150:150;bx(x,X-1,114,3,b-114,'#C6CBDA');bx(x,X+1,114,1,b-114,'#6B7080');bx(x,X-4,b-1,9,2,'#565B6C');const c=on?'#3DDC84':'#FF5A4A';if(on)glowD2(x,X,108,13,c,.7);plate4(x,X,99,[[-5,0],[6,0],[6,17],[-5,17]],tone('#2B2E38'));dsc(x,X,103,3,on?'#4a2222':'#FF5A4A');dsc(x,X,111,3,on?'#3DDC84':'#1c4030');const k=K(t,[A[i],0],[A[i]+.25,1]);x.save();x.translate(X+1,120);x.rotate(-.6*k);bx(x,0,-2,15,4,on?'#3DDC84':'#E2483D');bx(x,10,-2,2,4,'#fff');x.restore()});
  // wagons waiting on the main line (the others ride in them)
  const wx=-60*(1-K(t,[.4,0],[1.2,1]))/CP;[21,39,56].forEach((X,i)=>{X+=wx;wheel(x,X-5,181,3,0,'#8E93A8');wheel(x,X+5,181,3,0,'#8E93A8');if(!NM||i>=NM){for(const[a,b]of[[-4,0],[3,0],[0,-3]])dsc(x,X+a,170+b,3,['#E2483D','#FFC740','#9468EA'][i]),bx(x,X+a-1,168+b,1,1,'#fff')}plate4(x,X,171,[[-8,0],[8,0],[7,9],[-7,9]],tone(['#A5683A','#3C6BB0','#8a3b5c'][i]));bx(x,X+8,178,2,1,'#C6CBDA')});
  // the engine
  const X=TR(t),Y=TY(X)+2,a=X*.35,dn=X>62?.22*Math.sin(Math.PI*clamp((X-56)/60)):0;x.save();x.translate(R_(X),R_(Y));if(dn)x.rotate(dn);const j=t>1&&t<5?.4*Math.sin(t*22):0;
  plate4(x,0,0,[[-13,-22],[13,-22],[13,-3],[-13,-3]],tone('#B8324A'));bx(x,-11,-18,22,13,'#140E1E');plate4(x,13,0,[[0,-15],[20,-15],[23,-12],[23,-5],[20,-3],[0,-3]],tone('#C23E55'));for(const q of[4,12])bx(x,13+q,-15,2,12,'#FFC740');plate4(x,28,-15+j,[[-2,0],[-4,-10],[5,-10],[3,0]],tone('#3B3E49'));dsc(x,20,-16,3,'#FFC740');bx(x,36,-11,2,4,'#FFE39A');plate4(x,34,0,[[0,-4],[6,2],[-2,2]],tone('#565B6C'));bx(x,-14,-4,48,2,'#3B2230');wheel(x,-6,-2,5,a,'#FFC740');wheel(x,7,-2,5,a,'#FFC740');wheel(x,20,-1,3,a,'#FFC740');wheel(x,29,-1,3,a,'#FFC740');lin(x,-6+2*Math.cos(a),-2+2*Math.sin(a),7+2*Math.cos(a),-2+2*Math.sin(a),'#E6E9F4',1);x.restore();
  for(let i=0;i<5;i++){const u=(t*1.1+i*.2)%1,X1=X+28-14*u-(t>PR?14*u:0);dsc(x,X1,Y-27-9*u,(2+4*u)*(1-u*u),u<.5?'#E8EEF6':'#9FB4BE')}burst3(x,t,2.32,124,111,34,50,['#3DDC84','#FFE39A','#fff'],.9,30,8)},
 hat:(x,t,c)=>{const C=c==W0?'#2F4C9C':c;plate4(x,80,63,[[-19,0],[-20,-9],[-15,-15],[15,-15],[20,-9],[19,0]],tone(C));bx(x,59,59,42,4,'#1A1426');bx(x,74,58,12,4,'#FFC740');bx(x,62,63,36,2,'#0B0C10')},
 eyes:(e,t)=>{e.x+=11*win(t,1,PR,.3);e.y-=5*win(t,1,2.4,.3);joyful(e,t,2.45,4.4,6)}});
snd([[500,110,90,90,.1,'no'],[720,110,90,90,.1,'no'],[940,110,90,90,.1,'no'],[1300,880,880,120,.13,'sin'],[1800,988,988,120,.13,'sin'],[2300,1319,1319,300,.15,'sin'],[5080,740,700,140,.14,'sin'],[5080,932,890,140,.14,'sin'],[5250,740,690,260,.14,'sin'],[5250,932,880,260,.14,'sin']])}

// ---------------- N3: focus time starts
// N3B an action film rooftop: every distraction flies in at once, and time slows right down
{const IT=[['bell',-1,30,122,0],['mail',1,128,118,.05],['phone',-1,36,156,.1],['chat',1,130,152,.02],['bird',1,104,107,.12]],P=t=>[224+9*Math.sin((t-1.3)*1.1)*win(t,1.3,4.7,.4),424,.74];
const item=(x,k,t)=>{if(k=='bell'){plate4(x,0,0,[[-8,6],[-6,2],[-5,-5],[-2,-8],[2,-8],[5,-5],[6,2],[8,6]],tone('#FFC740'));dsc(x,0,8,2,'#A87410')}
  if(k=='mail'){plate4(x,0,0,[[-10,-7],[10,-7],[10,7],[-10,7]],tone('#F1E9DA'));lin(x,-9,-6,0,1,'#A8896A');lin(x,9,-6,0,1,'#A8896A');dsc(x,8,-6,3,'#E2483D')}
  if(k=='phone'){plate4(x,0,0,[[-6,-10],[6,-10],[6,10],[-6,10]],tone('#3B3E58'));bx(x,-4,-7,8,13,'#6FD0F0');bx(x,-3,-5,6,2,'#fff');bx(x,-3,-2,4,1,'#fff')}
  if(k=='chat'){plate4(x,0,0,[[-10,-7],[10,-7],[10,4],[-2,4],[-6,9],[-6,4],[-10,4]],tone('#8f74ff'));for(const q of[-5,0,5])bx(x,q-1,-2,2,2,'#fff')}
  if(k=='bird'){const w=t<PR?-9:3;dsc(x,0,0,7,'#7C86A8',5);dsc(x,-7,-3,3.5,'#9AA4C6');bx(x,-13,-3,4,2,'#FFC740');bx(x,-9,-5,2,2,'#fff');bx(x,-8,-5,1,1,'#15171D');plate4(x,1,-2,[[-4,0],[1,w],[8,w],[5,0]],tone('#5C668C'));plate4(x,6,0,[[0,-2],[8,-4],[8,2]],tone('#5C668C'))}};
ann({n:'N3B',name:'Slow Motion',when:'Focus time starts',line:'Bells, letters and one surprised pigeon fly in at once. Then time slows, and nothing gets through.',keys:[.7,1.05,1.9,3.8,5.4,6.3],
 card:t=>({head:'FOCUS TIME',lines:['25 minutes, starting now','Only alarms and meetings get through'],btn:['Start','Not Now']}),
 pos:P,spots:()=>[[164,496,.26],[284,496,.26],[224,506,.26]],
 back:(x,t)=>{bands(x,160,40,152,['#22123F','#3A1848','#5E224F','#8E3450','#C25247','#E8813F']);dsc(x,80,138,24,'#FFB347');dsc(x,80,138,20,'#FFD27A');for(let i=0;i<14;i++){const w=8+rnd(i)*7,h=14+rnd(i+30)*26,X=i*12-4;bx(x,X,152-h,w+3,h+22,'#4A1C48');for(let a=0;a<3;a++)for(let b=0;b<4;b++)if(rnd(i*19+a*5+b)<.3)bx(x,X+2+a*4,155-h+b*6,2,2,'#FFB347')}
  // our own rooftop: a dark hut behind the eyes so that they stand out
  plate4(x,80,138,[[-30,0],[30,0],[30,36],[-30,36]],['#0F0818','#170C22','#1E1029','#241430','#5E224F']);bx(x,46,135,68,4,'#3A1848');bx(x,46,135,68,1,'#E8813F');bx(x,0,172,160,17,'#1A0D22');bx(x,0,172,160,2,'#8E3450');for(let i=0;i<12;i++)bx(x,i*15+(4),178,9,1,'#331a3a')},
 art:(x,t)=>{IT.forEach(([k,d,X1,Y1,dl],i)=>{const u=clamp((t-.55-dl)/.55);if(u<=0)return;const f=1-(1-u)**2,slow=Math.max(0,Math.min(t,PR)-1.1)*.9,X0=d<0?-22:182,X=mix(X0,X1,f)-d*slow,fall=Math.max(0,t-PR-i*.02),lim=k=='bird'?25:164-Y1+(i%2),Y=Y1+Math.min(lim,230*fall*fall*2.2)-(fall>.35?3*hill(fall,.35,.55):0);
   if(u>.3&&t<PR+.1)for(let r=0;r<4;r++){const q=X+d*(15+r*8);for(let a=-1;a<=1;a+=.07)bx(x,q-d*3*(1-Math.cos(a)),Y+Math.sin(a)*(11-r*2),1,1,bl('#FFE3B0','#8E3450',r*.25))}
   x.save();x.translate(R_(X),R_(Y));x.rotate((i%2?1:-1)*(.15+.05*slow)+(fall>0?fall*3*(i%2?1:-1)*(k=='bird'?0:1):0));item(x,k,t);x.restore()});
  if(t>PR+.32)for(const X of[30,128,80])steam3(x,t,PR+.32,X,172,10,-6,.4,6,['#8E5A70','#6A3A58'],X)},
 hat:(x,t,c)=>{const C=c==W0?'#15171D':bl(c,'#000000',.35),y=60;for(const q of[-1,1]){plate4(x,80+q*10,y,[[-9,-5],[9,-5],[8,3],[4,6],[-4,6],[-8,3]],tone(C));lin(x,80+q*10-4,y+2,80+q*10+1,y-3,'#fff',1)}bx(x,60,y-6,40,2,c==W0?'#3B3E49':c);plate4(x,80,50,[[-19,3],[-15,-6],[-3,-11],[14,-9],[20,3],[8,-1]],tone('#3A2230'))},
 eyes:(e,t)=>{const w=win(t,1.3,4.7,.4);e.roll+=.13*Math.sin((t-1.3)*1.1)*w;e.x+=13*Math.sin((t-1.3)*1.5)*w;e.open*=1-.35*w;joyful(e,t,PR+.35,6.3,3)}});
snd([[560,300,1400,400,.14,'no'],[1000,900,90,900,.14,'sin'],[2200,70,60,600,.12,'sin'],[3300,70,60,600,.12,'sin'],[5350,900,700,90,.12,'sq'],[5400,160,70,120,.18,'no'],[5470,500,300,80,.1,'sq']])}

// N3C a tower defence map: cushion cannons tuck up every noisy bell on the way to your den
{const G=[[-10,106],[38,106],[38,166],[84,166],[84,112],[122,112],[122,140]],SG=G.slice(1).map((q,i)=>Math.hypot(q[0]-G[i][0],q[1]-G[i][1])),TT=SG.reduce((a,b)=>a+b),on=s=>{for(let i=0;i<SG.length;i++){if(s<=SG[i])return[mix(G[i][0],G[i+1][0],s/SG[i]),mix(G[i][1],G[i+1][1],s/SG[i])];s-=SG[i]}return G[G.length-1]};
const TW_=[[17,130],[61,136],[103,136]],B_=[[.55,1.1,0],[.85,2.05,0],[1.35,3,1],[1.7,3.85,1],[1.75,4.55,2]],SPD=81,P=()=>[342,456,.6];
ann({n:'N3C',name:'Cushion Cannons',when:'Focus time starts',line:'Noisy bells march on your den. Cushion cannons put every one of them to bed on the way.',keys:[.8,1.65,2.6,3.6,4.7,6.3],
 card:t=>({head:'FOCUS TIME',lines:['25 minutes, starting now','Only alarms and meetings get through'],btn:['Start','Not Now']}),
 pos:P,spots:()=>[[TW_[0][0]*CP,TW_[0][1]*CP-9,.27],[TW_[1][0]*CP,TW_[1][1]*CP-9,.27],[TW_[2][0]*CP,TW_[2][1]*CP-9,.27]],
 back:(x,t)=>{for(let j=0;j<19;j++)for(let i=0;i<20;i++){bx(x,i*8,44+j*8,8,8,(i+j)%2?'#1F5440':'#235C46');const r=rnd(i*7+j*41);if(r<.12){bx(x,i*8+3,46+j*8,1,3,'#3C8A62');bx(x,i*8+5,47+j*8,1,2,'#3C8A62')}else if(r>.96){bx(x,i*8+3,47+j*8,3,3,'#EC9AB8');bx(x,i*8+4,48+j*8,1,1,'#FFE39A')}}
  const road=(w,c)=>{for(let i=1;i<G.length;i++){const[a,b]=G[i-1],[d,e]=G[i];bx(x,Math.min(a,d)-w,Math.min(b,e)-w,Math.abs(a-d)+2*w,Math.abs(b-e)+2*w,c)}};road(9,'#173F30');road(8,'#8A6A44');road(7,'#B08A5A');for(let i=0;i<60;i++){const p=on(rnd(i)*TT);bx(x,p[0]+rnd(i+9)*12-6,p[1]+rnd(i+77)*12-6,2,1,i%2?'#C9A472':'#93713F')}
  for(const[X,Y,r]of[[62,108,7],[58,116,5],[12,176,7],[20,182,5],[150,104,6]]){dsc(x,X+1,Y+3,r,'#143A2C',r*.7);dsc(x,X,Y,r,'#2E7D58');dsc(x,X-2,Y-2,r*.6,'#4FA878')}},
 art:(x,t)=>{TW_.forEach(([X,Y],i)=>{const s=B_.filter(b=>b[2]==i).reduce((a,b)=>Math.max(a,hill(t,b[1]-.45,b[1]-.15)),0);dsc(x,X,Y+7,12,'#143A2C',7);bx(x,X-10,Y-3,20,10,'#6B7080');dsc(x,X,Y+7,10,'#6B7080',5);for(let q=0;q<3;q++)bx(x,X-8+q*7,Y+1+(q%2)*4,5,1,'#474C5C');dsc(x,X,Y-3,11,'#C6CBDA',7);dsc(x,X,Y-3,9,'#2B2E38',5.5);if(!NM||i>=NM){const a=[-1.2,1.9,-1.2][i];lin(x,X,Y-3,X+Math.cos(a)*(10-4*s),Y-5+Math.sin(a)*(10-4*s),'#9468EA',7);lin(x,X-1,Y-4,X+Math.cos(a)*(10-4*s)-1,Y-6+Math.sin(a)*(10-4*s),'#C9B8F5',3)}});
  B_.forEach(([a,h,i],n)=>{const s=Math.max(0,Math.min(t,h)-a)*SPD,[X,Y]=on(s),z=t>h;if(t<a)return;
   if(!z){const q=2*Math.sin(t*14+n),up=Math.abs(Math.sin(t*9+n))*3;dsc(x,X,Y+5,5,'#7A5C38',2);for(const d of[-1,1])bx(x,X+d*3-1,Y+3-(d*q>0?1:0),2,3,'#5a3a10');x.save();x.translate(R_(X),R_(Y-up));x.rotate(.08*q);plate4(x,0,-1,[[-7,5],[-5,1],[-4,-5],[-1,-8],[1,-8],[4,-5],[5,1],[7,5]],tone('#FFC740'));bx(x,-3,-3,2,2,'#3A2410');bx(x,2,-3,2,2,'#3A2410');bx(x,-1,1,3,2,'#8f2a2a');x.restore();for(const d of[-1,1])bx(x,X+d*(10+q*.5),Y-7-up,1,4,'#FFE39A')}
   else{plate4(x,X,Y,[[-10,-3],[10,-3],[11,7],[-11,7]],tone('#F1E9DA'));dsc(x,X,Y-1,5,'#FFC740',4);bx(x,X-3,Y-1,2,1,'#3A2410');bx(x,X+2,Y-1,2,1,'#3A2410');bx(x,X-11,Y+2,22,6,['#4C86EA','#EC6A58','#9468EA'][n%3]);bx(x,X-11,Y+2,22,2,'#fff');for(let q=0;q<2;q++){const u=((t-h)*.6+q*.5)%1;t3(x,'Z',X+8+5*u,Y-7-9*u,1,'#fff')}}
   // the cushion in flight
   const f=(t-h+.4)/.4;if(f>0&&f<1){const T=TW_[i],[hx,hy]=on((h-a)*SPD),cx=mix(T[0],hx,f),cy=mix(T[1]-6,hy-3,f)-13*Math.sin(Math.PI*f);x.save();x.translate(R_(cx),R_(cy));x.rotate(f*5);plate4(x,0,0,[[-6,-5],[0,-4],[6,-5],[5,0],[6,5],[0,4],[-6,5],[-5,0]],tone(['#4C86EA','#EC6A58','#9468EA'][n%3]));x.restore()}burst3(x,t,h,on((h-a)*SPD)[0],on((h-a)*SPD)[1]-3,14,34,['#fff','#F1E9DA'],.6,14,n*5)});
  // the den: a dark tent made of a quilt
  const X=px(342),Y=px(456);dsc(x,X,Y+17,30,'#143A2C',8);plate4(x,X,Y,[[-30,18],[-20,-10],[-5,-17],[5,-17],[20,-10],[30,18]],tone('#C85A86'));for(let i=0;i<9;i++)for(let j=0;j<5;j++)if((i+j)%2)bx(x,X-24+i*6-(j<2?0:0),Y-11+j*6,3,3,Math.abs(-22+i*6)<14+j*3?'#FFE39A':'#C85A86');plate4(x,X,Y,[[-20,18],[-18,-6],[-10,-10],[10,-10],[18,-6],[20,18]],['#1a0f24','#1E1230','#231638','#2A1B42','#F1DDB0']);bx(x,X-1,Y-28,1,12,'#C6CBDA');for(let i=0;i<11;i++)bx(x,X+i,Y-28+Math.sin(t*5-i*.5),1,6,'#FFC740');bx(x,X-15,Y+13,30,5,'#F1E9DA');bx(x,X-15,Y+13,30,1,'#fff')},
 mateProp:(x,t,c)=>{plate4(x,80,66,[[-20,0],[-19,-12],[-12,-8],[-6,-17],[0,-9],[6,-17],[12,-8],[19,-12],[20,0]],tone(c))},
 hat:(x,t,c)=>{plate4(x,80,64,[[-20,2],[-16,-9],[-4,-16],[10,-15],[22,-8],[29,4],[24,5],[14,-3],[14,2]],tone('#4C86EA'));bx(x,59,62,38,5,'#F1E9DA');dsc(x,107,71,4,'#F4F5FA')},
 eyes:(e,t)=>{e.x-=12*win(t,1.1,3.2,.3);e.y-=4*win(t,1.1,4.2,.3);e.open*=1-.4*win(t,3.4,PR,.5);joyful(e,t,4.5,5.2,3)}});
snd(B_.flatMap(b=>[[(b[1]-.4)*1000,180,90,110,.14,'sin'],[b[1]*1000,500,200,120,.08,'no'],[b[1]*1000+60,1319,880,240,.06,'sin']]))}

// N3D turn the world down: big headphones land, and the dog and the parrot are suddenly tiny voices
{const C0=1.75,q_=t=>K(t,[C0,0],[C0+.45,1]),P=()=>[224,424,.8];
ann({n:'N3D',name:'Noise Off',when:'Focus time starts',line:'A barking dog, a shrieking parrot, and then: headphones on. They keep trying. You hear a pin drop.',keys:[.8,1.4,2.1,3.2,4.7,6.3],
 card:t=>({head:'FOCUS TIME',lines:['25 minutes, starting now','Only alarms and meetings get through'],btn:['Start','Not Now']}),
 pos:P,spots:()=>[[128,496,.28],[224,500,.28],[318,496,.28]],
 back:(x,t)=>{const k=q_(t);bx(x,0,44,160,171,bl('#3A2350','#1A2550',k));for(let i=0;i<160;i+=12)bx(x,i,44,5,128,bl('#452A5C','#1F2C5C',k));bx(x,0,172,160,17,bl('#6A3F58','#2B3A6A',k));bx(x,0,172,160,2,bl('#B4708A','#6A83C8',k));
  // the noise itself: four jagged lines that settle into one slow wave
  ['#FF5A7A','#FFC740','#3DDC84','#6FC8FF'].forEach((c,i)=>{let py=null;for(let X=0;X<160;X++){const n=(rnd(Math.floor(X/3)+Math.floor(t*11)*17+i*301)-.5)*52*(1-k),y=126+n+(3+i)*k*Math.sin(X*.07-t*1.6+i*.35);if(py!==null){const a=Math.min(py,y),h=Math.abs(py-y)+1;bx(x,X,a,1,h,bl(c,'#6FA8FF',k*.75))}py=y}})},
 art:(x,t)=>{const k=q_(t),b=Math.max(0,Math.sin(t*11)),bk=t<4.1?b:0,sl=K(t,[4.1,0],[4.5,1],[OUT,1]);
  glowD2(x,80,151,34,bl('#3A2350','#0F1738',k),1.4);
  // the dog
  const X=20,Y=172+5*0,h=sl*9,T=tone('#C98A4B');plate4(x,X-4,Y,[[-13,0],[-12,-14+h],[-4,-20+h],[8,-18+h],[10,0]],T);bx(x,X-1,Y-4,5,4,'#F1DDB0');bx(x,X-13,Y-4,6,4,'#F1DDB0');const hx=X+6,hy=Y-24+h*1.7-2*bk;plate4(x,hx,hy,[[-10,-7],[-4,-11],[5,-10],[10,-4],[18,-2],[18,3],[8,6],[-7,8],[-11,3]],T);if(bk>.2)plate4(x,hx,hy+3+4*bk,[[4,1],[16,-1],[14,3],[5,5]],tone('#8a3b3a'));bx(x,hx+15,hy-3,4,3,'#23153F');plate4(x,hx-7,hy-7,[[-4,0],[2,-2],[3,10],[-2,14],[-6,8]],tone('#7A4A28'));if(sl>.5)bx(x,hx+3,hy-3,4,1,'#23153F');else{bx(x,hx+3,hy-5,3,4,'#fff');bx(x,hx+4,hy-4,2,2,'#23153F')}bx(x,hx-8,hy+7,13,3,'#E2483D');
  lin(x,X-16,Y-8+h*.6,X-21,Y-15+h-3*Math.sin(t*(sl?2:16)),'#C98A4B',3);
  // the parrot on its perch
  const p=142,py=134+sl*3,sq=t<4.3?Math.max(0,Math.sin(t*9+1)):0;bx(x,p-1,148,3,38,'#8a5528');bx(x,p-14,146,28,3,'#C98A4B');bx(x,p-10,185,20,3,'#8a5528');plate4(x,p,py,[[-8,-10],[-3,-17],[5,-16],[9,-8],[9,5],[4,12],[-5,12],[-9,2]],tone('#1FB08A'));plate4(x,p+4,py-2-3*sq,[[-3,-3],[5,-5+(-7*sq)],[10,8],[2,11]],tone('#4C86EA'));plate4(x,p+3,py+12,[[-3,0],[4,0],[7,17],[1,17]],tone('#E2483D'));dsc(x,p-4,py-9,4,'#F4F5FA');bx(x,p-6,py-10,2,sl>.5?1:3,'#15171D');plate4(x,p-8,py-8-2*sq,[[0,-3],[-7,1],[-5,5],[0,3]],tone('#FFC740'));if(sq>.2)bx(x,p-12,py-2+sq,5,2,'#A87410');for(let i=0;i<3;i++)lin(x,p,py-16,p+3+i*3,py-24+i*2-2*sq,'#FFC740',2);bx(x,p-5,144,3,3,'#FFC740');bx(x,p+2,144,3,3,'#FFC740');
  // their voices
  if(t>.8&&t<4.1&&(b>.05||k<1)){if(k<.5)t3(x,'WOOF!',34,112-3*b,3,'#FFC740');else t3(x,'WOOF',42,134-3*b,1,'#8FA6DC',null)}if(t>1&&t<4.3){if(k<.5)t3(x,'KRAAA!',122,100-3*sq,3,'#FF7A9A');else t3(x,'KRAAA',114,120-3*sq,1,'#8FA6DC',null)}
  if(sl>.6)for(let i=0;i<2;i++){const u=(t*.6+i*.5)%1;t3(x,'Z',36+6*u,148-12*u,1,'#C9D6FF',null)}},
 hat:(x,t,c,i)=>{const C=c==W0?'#F4F5FA':c,d=(i??-1)>=0?.12*(i+1):0,y=80-70*(1-K(t,[1.2+d,0],[C0+d,1]))-3*hill(t,C0+d,C0+d+.25),T=tone(C);for(let a=0;a<=60;a++){const q=Math.PI+a/60*Math.PI;bx(x,80+Math.cos(q)*29-2,y+Math.sin(q)*30-2,5,5,T[1]);}for(let a=0;a<=60;a++){const q=Math.PI+a/60*Math.PI;bx(x,80+Math.cos(q)*29-1,y+Math.sin(q)*30-2,3,2,T[3])}for(const s of[-1,1]){plate4(x,80+s*30,y,[[-6,-9],[-3,-13],[3,-13],[6,-9],[6,10],[3,14],[-3,14],[-6,10]],tone('#EC6A58'));bx(x,80+s*24-1,y-10,3,21,'#2B2036')}},
 eyes:(e,t)=>{const n=win(t,1.05,1.5,.15);e.x+=12*Math.sin(t*8)*n;e.open*=1-.35*n;e.y-=5*hill(t,1.4,1.9);joyful(e,t,2.2,3.4,2);e.open*=1-.45*win(t,3.5,PR,.4)}});
snd([[850,300,160,110,.2,'sq'],[1050,1100,1700,160,.12,'sq'],[1250,300,160,110,.2,'sq'],[1500,1200,1800,160,.12,'sq'],[1750,160,70,160,.24,'sin'],[2300,300,160,90,.02,'sq'],[2700,1200,1700,120,.015,'sq'],[3100,300,160,90,.02,'sq'],[2200,262,262,1500,.05,'sin'],[2200,392,392,1500,.04,'sin']])}
}
