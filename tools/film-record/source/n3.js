// ---- options B, C and D of N4 (focus session ends), N5 (deadline due today) and N6 (a new bot joins)
{const{win,lay,fade,cap,flag,PR,OUT,HC}=N;const W0='#F4F5FA';
// the art stays inside the chat, above the text box, unless the scene says low
const ann=o=>N.ann({...o,art:(x,t)=>{x.save();x.beginPath();x.rect(0,44,160,o.low?171:145);x.clip();o.art(x,t);x.restore()},front:o.front&&((x,t)=>{x.save();x.beginPath();x.rect(0,44,160,145);x.clip();o.front(x,t);x.restore()})});
const own=(c,d)=>c==W0?d:c;
const duo=(x,X,Y,c,s=1,o=1)=>{for(const d of[-1,1])dsc(x,X+d*4.6*s,Y,2.9*s,c,Math.max(1,4.6*s*o))};
// a place on a path of [time,x,y,arc]: straight across, arc = how high it bows on the way in
const path=(t,P)=>{let i=1;while(i<P.length-1&&t>P[i][0])i++;const a=P[i-1],b=P[i],k=clamp((t-a[0])/(b[0]-a[0]));return[mix(a[1],b[1],k),mix(a[2],b[2],k)-(b[3]||0)*4*k*(1-k)]};
const mortar=(x,c)=>{const T=tone(c);plate4(x,80,64,[[-15,0],[-15,-7],[15,-7],[15,0]],[T[0],T[0],T[1],T[1],T[2]]);plate4(x,80,53,[[-25,0],[0,-8],[25,0],[0,8]],T);lin(x,80,52,99,56,'#FFC740',1);bx(x,98,56,2,8,'#FFC740');bx(x,97,63,4,4,'#FFC740')};

// N4B a pinball table. The bumpers are seats for the others
const BMP=[[126,122,1.75],[80,109,2.05],[34,122,2.35]],BALL=[[1.0,151,182],[1.42,151,104],[1.75,133,113,5],[2.05,86,117,8],[2.35,41,114,6],[2.95,80,150,14],[3.35,80,121,2],[3.7,96,146,8],[4.1,118,186,2]];
ann({n:'N4B',low:1,name:'Extra Ball',when:'A focus session ends',line:'The chat is a pinball table, down to its last ball. The flippers miss it, so the eyes head it home.',cheer:3.35,keys:[.9,1.75,2.5,2.95,3.6,6.3],
 card:t=>({head:'FOCUS TIME OVER',lines:['25 minutes done','That earns a break'],btn:['5 Minute Break','Go Again']}),
 pos:()=>[224,466,.52],spots:()=>BMP.map(([X,Y,h])=>[X*2.8,Y*2.8+2,.27]),
 art:(x,t)=>{bands(x,160,44,189,['#12082e','#1c0c44','#2a1160','#3a1478','#4c1a88']);for(let i=0;i<9;i++){const X=-60+i*35;lin(x,mix(X,80,.62),188,X,90,'#5a2399')};
  for(const s of[-1,1]){const E=80+s*79;bx(x,s<0?0:156,44,4,145,'#9DA3B5');bx(x,s<0?1:157,44,1,145,'#fff');if(s>0){bx(x,146,112,2,77,'#9DA3B5');bx(x,146,112,1,77,'#fff')}
   plate4(x,80+s*51,164,[[-13*s,-20],[-13*s,14],[12*-s*-1*.2,14]].map(p=>p),tone('#E5477E'))}
  for(let i=0;i<5;i++){const on=(Math.floor(t*2.5)+i)%5==0||t>3.35;for(const s of[-1,1]){const X=80+s*(8+i*7),Y=134+i*i*.7;dsc(x,X,Y,2.4,on?'#FFE39A':'#5b3a12');dsc(x,X,Y,1.3,on?'#fff':'#8a5a1c')}}
  BMP.forEach(([X,Y,h],i)=>{const u=t-h,hit=u>0?Math.exp(-u*5):0,on=hit>.15||(t>3.35&&t<4.8),r=12+2*hit,c=['#3DDC84','#FFC740','#4CC2FF'][i];dsc(x,X,Y+2,r+1,'#0d0620');dsc(x,X,Y,r,bl(c,'#000000',.45));rng(x,X,Y,r-1,on?'#fff':c,r-1,2);dsc(x,X,Y,r-3,on?bl(c,'#1a0f3d',.55):'#1a0f3d');if(i>=NM){const q=[10,20,25][i];t3(x,String(q),X+1,Y-2,1,on?'#fff':c,null)}});
  for(const s of[-1,1]){const a=-.42+1*(hill(t,2.42,2.72)+hill(t,3.35,3.6)*.5),px0=80+s*42,py0=177;lin(x,px0,py0,px0-s*Math.cos(a)*22,py0-Math.sin(a)*22,'#8d1640',7);lin(x,px0,py0-1,px0-s*Math.cos(a)*22,py0-1-Math.sin(a)*22,'#FF6F9F',4);dsc(x,px0,py0,4,'#F4F5FA')}
  if(t<4.1){const[X,Y]=path(t,BALL);dsc(x,X,Y,4,'#6B7080');dsc(x,X-.5,Y-.5,3,'#C6CBDA');bx(x,X-2,Y-2,2,2,'#fff')}bx(x,149,184-(t<1?6*hill(t,.7,1.05):0),5,8,'#E5477E');
  BMP.forEach(([X,Y,h],i)=>burst3(x,t,h,X,Y,14,45,['#fff','#FFC740'],.5,20,i));burst3(x,t,3.35,80,118,50,80,['#FFC740','#3DDC84','#4CC2FF','#FF6F9F','#fff'],1.3,50,4);
  // the score, in the text box
  bx(x,22,190,114,19,'#0b0614');bx(x,22,190,114,1,'#5a2399');bx(x,22,208,114,1,'#5a2399');const n=t<1.75?10:t<2.05?14:t<2.35?17:t<3.35?21:25;t3(x,t>3.35&&t<4.9&&(t*3%1)<.35?'':n+':00',80,194,2,'#FF9A3C',null)},
 hat:(x,t,c)=>{const C=own(c,'#2FBF71'),T=tone(C);plate4(x,80,66,[[-27,2],[-17,-6],[17,-6],[27,2],[14,-1],[-14,-1]],T);bx(x,62,58,36,2,T[1])},
 mateProp:(x,t,c)=>{dsc(x,80,58,9,bl(c,'#000000',.5),7);dsc(x,80,57,7,c,5);bx(x,76,54,4,2,'#fff')},
 eyes:(e,t)=>{const[X]=path(Math.min(t,3.35),BALL);e.x+=15*clamp((X-80)/60)*win(t,1.3,3.2)-15*clamp((80-X)/60)*win(t,1.3,3.2);e.y+=K(t,[1.2,0],[1.6,-8],[2.35,-8],[2.75,9],[2.97,-14],[3.3,0]);joyful(e,t,3.35,4.9,9)}});

// N4C waking from the ice on a spaceship
const podA=(x,X,Y,w,h,c,open,cold)=>{const T=tone(c);plate4(x,X,Y,[[-w/2-4,h],[-w/2-4,7],[-w/2+3,0],[w/2-3,0],[w/2+4,7],[w/2+4,h]],T);bx(x,X-w/2,Y+5,w,h-9,'#081521');for(let j=0;j<h-9;j++){const k=j/(h-9);bx(x,X-w/2+2,Y+5+j,2,1,bl('#1d5a78','#0c2233',k));bx(x,X+w/2-4,Y+5+j,2,1,bl('#1d5a78','#0c2233',k))}bx(x,X-w/2,Y+5,w,2,cold?'#8fe8ff':'#3DDC84')};
ann({n:'N4C',name:'Thawed Out',when:'A focus session ends',line:'Deep in the ice bay of a starship, the sleep pod opens on time. Somebody still needs to defrost.',cheer:3.3,keys:[.9,1.8,2.45,3.1,3.9,6.3],
 card:t=>({head:'FOCUS TIME OVER',lines:['25 minutes done','Welcome back. Have a stretch'],btn:['5 Minute Break','Go Again']}),
 pos:t=>[126,K(t,[2.3,400],[2.9,416]),.56],spots:()=>[[260,418,.27],[333,418,.27],[406,418,.27]],
 art:(x,t)=>{bands(x,160,44,189,['#0a1626','#0d2034','#112b42','#163850','#1b455c']);for(let i=0;i<7;i++){bx(x,i*26-6,44,2,132,'#0a1626');bx(x,i*26-4,44,1,132,'#2a6078')}bx(x,0,176,160,13,'#26323f');bx(x,0,176,160,1,'#7fb8c8');for(let i=0;i<20;i++)bx(x,i*8+2,180,5,1,'#141c26'),bx(x,i*8-2,184,5,1,'#141c26');
  const cold=t<2.2;podA(x,45,98,46,80,'#6f8fa6',0,cold);
  [93,119,145].forEach((X,i)=>{podA(x,X,122,19,56,'#4f6b80',0,t<3+i*.1);if(i>=NM){for(let j=0;j<44;j+=1)if((j+i*3)%9<5)bx(x,X-7+j%5,130+j,2,1,'#1d4a62');t3(x,'Z',X-1+R_(Math.sin(t*2+i)),146-R_((t*4+i*3)%8),1,'#8fe8ff',null)}bx(x,X-5,116,10,4,'#081521');bx(x,X-4,117,8,2,t<3+i*.1?'#4CC2FF':'#3DDC84')});
  // the clock over the small pods
  bx(x,76,97,78,15,'#050c14');rng(x,0,0,0,'#000');bx(x,76,97,78,1,'#4f6b80');const n=t<1?3:t<1.4?2:t<1.8?1:0;t3(x,t<2.2?'0:0'+n:'HELLO',115,100,2,t<2.2?'#8fe8ff':'#3DDC84',null);
  if(!cold){const k=K(t,[2.2,0],[2.8,1]);for(let i=0;i<9;i++)dsc(x,22+i*6,178-2*Math.sin(i*2+t*2),4+3*k,i%2?'#bfe6f2':'#e6f7fc',2+k)}},
 front:(x,t)=>{const k=K(t,[2.15,0],[2.65,1]);x.save();x.beginPath();x.rect(20,96,50,82);x.clip();const Y=103-74*k;for(let j=0;j<71;j++)for(let i=0;i<46;i++){const e=Math.min(i,45-i,j,70-j),f=e<3+4*rnd((i/3|0)+(j/3|0)*17);if(f&&(i+j)%2==0)bx(x,22+i,Y+j,1,1,'#dff6ff');else if((i-j+90)%31<4&&e>2)bx(x,22+i,Y+j,1,1,'rgba(220,246,255,.35)')}x.restore();
  for(const s of[-1,1])steam3(x,t,2.15,45+s*18,168,s*34,-26,1.3,16,['#E8F6FC','#A9CBD8'],s+3);burst3(x,t,3.2,45,146,46,62,['#dff6ff','#8fd8f2','#fff'],1,90,8)},
 hat:(x,t,c)=>{const T=tone(own(c,'#4C86EA'));plate4(x,80,64,[[-17,0],[-13,-13],[2,-22],[20,-16],[27,-2],[21,-4],[15,-9],[17,0]],T);for(let i=0;i<9;i++)dsc(x,63+i*4.2,64,3,'#F4F5FA');dsc(x,106,64,4,'#F4F5FA');
  if(t>1.05&&t<3.2){const cr_=t>2.8;for(let j=0;j<62;j++)for(let i=0;i<66;i++){const e=Math.min(i,65-i,j,61-j);if((BY4[(j%4)*4+i%4]+.5)/16>(t-1.05)/.4)continue;else if(e<2)bx(x,47+i,44+j,1,1,e?'#8fd8f2':'#dff6ff');else if((i+j)%17<2)bx(x,47+i,44+j,1,1,'rgba(230,250,255,.5)');else bx(x,47+i,44+j,1,1,'rgba(120,205,240,.24)')}if(cr_){let X=80,Y=44;for(let i=0;i<12*clamp((t-2.8)/.35);i++){const n=X+(rnd(i+5)-.5)*16;lin(x,X,Y,n,Y+5,'#fff',1);X=n;Y+=5}}}},
 mateProp:(x,t,c)=>{const T=tone(c);plate4(x,80,64,[[-17,0],[-13,-13],[2,-22],[20,-16],[27,-2],[21,-4],[15,-9],[17,0]],T);for(let i=0;i<9;i++)dsc(x,63+i*4.2,64,3,'#F4F5FA');dsc(x,106,64,4,'#F4F5FA')},
 eyes:(e,t)=>{e.open*=K(t,[1.1,1],[1.5,.1],[2.5,.1],[2.75,1]);e.x+=1.6*Math.sin(t*26)*win(t,2.6,3,.2);const s=hill(t,3.9,4.9);e.h*=1+.22*s;e.w*=1-.1*s;joyful(e,t,3.2,3.9,8);joyful(e,t,4.7,5.3,4)}});

// N4D a blackboard: the last job is ticked, and a chalk star turns to gold
const STAR=[...Array(11)].map((_,i)=>{const a=-Math.PI/2+i*Math.PI/5,r=i%2?8.5:20;return[Math.cos(a)*r,Math.sin(a)*r]});
const TICKS=[[14,108],[14,124],[14,140]];
ann({n:'N4D',name:'Gold Star',when:'A focus session ends',line:'The last job on the blackboard gets its tick. The chalk draws a star, and the star turns to gold.',cheer:3.35,keys:[.8,1.6,2.6,3.45,4.4,6.3],
 card:t=>({head:'FOCUS TIME OVER',lines:['25 minutes done','Top marks. Class dismissed'],btn:['5 Minute Break','Go Again']}),
 pos:t=>[K(t,[1,264],[1.6,264],[2.3,316]),470,.5],spots:()=>[[54,480,.29],[116,480,.29],[178,480,.29]],
 art:(x,t)=>{bands(x,160,44,97,['#5a3a22','#4c301c']);plate4(x,80,94,[[-80,0],[80,0],[80,95],[-80,95]],tone('#9a6233'));bx(x,5,99,150,84,'#1c4537');for(let j=0;j<84;j++)for(let i=0;i<150;i+=1)if(rnd((i/11|0)*7+(j/3|0)*13)>.9&&(i+j)%3==0)bx(x,5+i,99+j,1,1,'#2d5c4b');bx(x,5,99,150,2,'#0f2a20');
  const tip=[...[[0,0]]];TICKS.forEach(([X,Y],i)=>{const C='#e9efe9';for(let q=0;q<4;q++){lin(x,X+(q<2?q*10:q==2?0:0),Y+(q==1?0:0),X+(q<2?q*10:10),Y+(q<2?10:q==2?0:10),q<2?'#a9c2b6':'#a9c2b6',1)}const w=[46,34,41][i];for(let k=0;k<w;k++)bx(x,X+17+k,Y+4+R_(Math.sin(k*1.1+i)*1.7),1,k%5==0?3:1,C);
   const k=i<2?1:K(t,[1.35,0],[1.8,1]);const A=[X+1,Y+4],B=[X+5,Y+9],D=[X+15,Y-4],k1=clamp(k*3),k2=clamp((k*3-1)/2);if(k>0){lin(x,...A,mix(A[0],B[0],k1),mix(A[1],B[1],k1),'#7CF2B0',2);if(k2>0)lin(x,...B,mix(B[0],D[0],k2),mix(B[1],D[1],k2),'#7CF2B0',2)}});
  const CX=113,CYs=123,s=clamp((t-2.15)/1.05)*10,P=q=>{const i=Math.min(9,q|0),f=q-i;return[CX+mix(STAR[i][0],STAR[i+1][0],f),CYs+mix(STAR[i][1],STAR[i+1][1],f)]};
  if(t<3.35)for(let i=0;i<s;i++){const a=P(i),b=P(Math.min(s,i+1));lin(x,...a,...b,'#e9efe9',2)}else{const p=1+.35*hill(t,3.3,3.75);plate4(x,CX,CYs,STAR.slice(0,10).map(([a,b])=>[a*1.05*p,b*1.05*p]),['#8a5a00','#D9901A','#FFC740','#FFDF7A','#FFF6CF']);const q=(t-3.9)/.7;if(q>0&&q<1)for(let j=-20;j<20;j++){const X=-24+48*q-j*.4;for(let i=0;i<3;i++)if(inP(STAR.slice(0,10),X+i,j))bx(x,CX+X+i,CYs+j,1,1,'#fff')}for(let i=0;i<8;i++){const a=i*TAU/8+t*.5,r=28+2*Math.sin(t*5+i);bx(x,CX+Math.cos(a)*r,CYs+Math.sin(a)*r*.86,2,2,'#FFE39A')}}
  burst3(x,t,3.35,CX,CYs,46,72,['#FFC740','#FFF1B8','#fff'],1.1,50,2);
  // the chalk
  const T=K(t,[.6,0],[1.3,1]),A=t<1.35?[mix(80,15,T),mix(150,144,T)]:t<1.8?(()=>{const k=K(t,[1.35,0],[1.8,1]);return k<.333?[15+4*k*3,144+5*k*3]:[19+10*(k*3-1)/2,149-13*(k*3-1)/2]})():t<2.15?[mix(29,113,ease((t-1.8)/.35)),mix(136,103,ease((t-1.8)/.35))]:t<3.2?P(s):[mix(113,72,ease((t-3.2)/.6)),mix(103,182,ease((t-3.2)/.6))];if(t<3.8){lin(x,A[0]+1,A[1]-1,A[0]+7,A[1]-7,'#9fb0a8',4);lin(x,A[0],A[1]-1,A[0]+6,A[1]-7,'#fff',3);if((t>1.35&&t<1.8)||(t>2.15&&t<3.2))for(let i=0;i<5;i++)bx(x,A[0]+rnd(i)*8-4,A[1]+((t*30+i*5)%14),1,1,'#cfe0d6')}
  bx(x,0,186,160,5,'#C68A4E');bx(x,0,186,160,1,'#F0C088');bx(x,0,190,160,1,'#5a3a22');plate4(x,18,181,[[0,0],[22,0],[22,6],[0,6]],tone('#4C86EA'));if(t>=3.8)bx(x,68,184,9,3,'#fff')},
 hat:(x,t,c)=>mortar(x,own(c,'#4a4f63')),
 eyes:(e,t)=>{e.x+=K(t,[.9,0],[1.3,-14],[1.8,-14],[2.15,0],[3.3,0]);e.y-=K(t,[1.8,0],[2.2,9],[3.2,9],[3.4,0]);e.x+=5*Math.sin((t-2.15)*8)*win(t,2.2,3.1,.2);joyful(e,t,3.35,4.9,9)}});

// N5B a dragon asleep on the paperwork
const SCR=(x,X,Y,k=1)=>{bx(x,X-13,Y-4,26,9,'#8f7d50');bx(x,X-13,Y-4,26,7,'#F1E4BC');bx(x,X-13,Y-4,26,1,'#fff');for(const s of[-1,1]){dsc(x,X+s*13,Y,3,'#C9B47C',5);dsc(x,X+s*13,Y,1.5,'#8f7d50',3)}bx(x,X-3,Y-4,5,9,'#E2483D');bx(x,X-3,Y-4,1,9,'#FF8A7A')};
ann({n:'N5B',name:'Let Sleeping Dragons Lie',when:'A deadline is due today',line:'The dragon has been asleep on it for weeks. One eye opens… and even the dragon wants it gone.',cheer:4.3,keys:[.8,1.9,2.9,3.7,4.6,6.3],
 card:t=>({head:'DUE TODAY',lines:['Send the tax return','By 5 pm'],btn:['Done','Remind Me At 3'],alert:1}),
 pos:t=>[K(t,[.9,60],[1.6,80],[1.9,80],[2.5,70],[4.1,70],[4.7,72]),K(t,[1.1,420],[1.3,410],[1.5,420]),.46],spots:()=>[[258,308,.27],[330,300,.27],[402,316,.27]],
 art:(x,t)=>{bands(x,160,44,189,['#0b1020','#101a30','#152540','#1b3150']);for(const[X,h]of[[8,24],[30,14],[52,20],[150,16]])plate4(x,X,94,[[-8,0],[8,0],[0,h]],tone('#26324f'));
  for(const[X,Y,c]of[[8,184,'#8f74ff'],[16,187,'#4CC2FF'],[153,184,'#4CC2FF']])gem(x,X,Y-4,7,c,t);
  const br=Math.sin(t*2.2)*1.2,T=tone('#2F9E6E');
  // the hoard: papers
  for(let i=0;i<34;i++){const X=46+rnd(i)*108,Y=176+rnd(i+40)*12;bx(x,X,Y,13,3,i%4==0?'#F1C27A':'#E9E3D0');bx(x,X,Y+2,13,1,'#8a8470')}
  // tail, back plates, body
  for(let i=0;i<26;i++){const a=i/25;dsc(x,150-a*96,184+3*Math.sin(a*5)-2,6-3.5*a,i%3?'#2F9E6E':'#268259')}
  for(let i=0;i<8;i++){const a=.35+i*.33,X=112+Math.cos(Math.PI+a)*-44*-1,Y=162-br+Math.sin(Math.PI+a)*42;plate4(x,X,Y,[[-5,5],[0,-7],[6,5]],tone('#E58E2A'))}
  const body=[];for(let i=0;i<=24;i++){const a=Math.PI+i/24*Math.PI;body.push([Math.cos(a)*46,Math.sin(a)*(40+br)])}body.push([46,22],[-46,22]);plate4(x,112,164,body,T);for(let j=0;j<6;j++)for(let i=0;i<8;i++){const X=82+i*9+(j%2)*4,Y=136+j*7-br*(1-j/6);if(Math.hypot((X-112)/42,(Y-164)/36)<1){bx(x,X,Y,5,1,T[1]);bx(x,X+1,Y+1,3,1,T[1])}}
  // folded wing
  plate4(x,124,136-br,[[-18,10],[-6,-6],[22,2],[28,30],[16,22],[10,32],[0,20],[-6,28]],tone('#C9623A'));lin(x,118,131-br,134,166-br,'#7d3418');lin(x,120,131-br,149,163-br,'#7d3418');
  // the scroll under the chin
  const tug=K(t,[1.75,0],[2.0,3],[2.15,1],[2.45,5],[2.6,4],[3.9,4],[4.35,20]);if(t<4.35)SCR(x,54-tug,181);
  // head
  const h=K(t,[2.6,0],[2.95,-4],[3.75,-4],[4.4,0])-br*.5,HX=82,HY=162+h;for(const s of[0,1])plate4(x,HX+10+s*9,HY-9,[[-4,3],[8,-14],[5,4]],tone('#F1DDB0'));plate4(x,HX,HY,[[-32,2],[-28,-5],[-14,-7],[-6,-13],[10,-14],[22,-8],[26,6],[20,16],[-8,16],[-28,13],[-33,8]],T);bx(x,HX-31,HY+8,36,1,T[0]);for(let i=0;i<4;i++)bx(x,HX-27+i*8,HY+9,2,3,'#fff');dsc(x,HX-27,HY-1,1.6,T[0]);plate4(x,HX+20,HY+6,[[0,0],[9,-7],[7,3],[12,6],[2,8]],tone('#E58E2A'));
  const o=K(t,[2.65,0],[2.95,1],[3.85,1],[4.1,0]);if(o>.08){dsc(x,HX+1,HY-4,7,T[0],6*o+1);dsc(x,HX+1,HY-4,6,'#FFD24A',5*o);bx(x,HX-3+R_(K(t,[3.2,0],[3.5,3],[3.75,0])),HY-4-4*o,2,8*o,'#1A1016')}else{for(let i=-6;i<=6;i++)bx(x,HX+1+i,HY-3+R_(2-i*i/18),1,2,T[0])}bx(x,HX-6,HY-11+R_(o*-1),14,2,T[1]);
  // claws push it out
  const cl=K(t,[3.95,0],[4.3,-9],[4.8,0]);for(let i=0;i<3;i++){dsc(x,HX-13+cl+i*7,HY+20-h,4,'#268259',4);plate4(x,HX-15+cl+i*7,HY+21-h,[[0,0],[4,0],[-1,5]],tone('#F1DDB0'))}
  // snores
  if(t<2.6||t>4.4)for(let i=0;i<3;i++){const u=(t*.55+i/3)%1;dsc(x,HX-31-9*u,HY-3-20*u,1+3*u,u<.5?'#AEB8C8':'#6B7488')}if(t<2.6)t3(x,'Z',HX-20,HY-26-R_((t*5)%8),2,'#9fb6d8',null)},
 front:(x,t)=>{if(t>=4.3)SCR(x,K(t,[4.3,34],[4.7,26],[OUT,26],[OUT+.5,44]),K(t,[4.3,181],[4.7,168],[OUT,168],[OUT+.5,150]))},
 hat:(x,t,c)=>put4(x,helmP(own(c,'#9DA3B5')),80,80),
 eyes:(e,t)=>{const s=win(t,2.7,3.9,.2);e.size*=1+.14*s;e.x+=K(t,[1,0],[1.5,8],[4,8],[4.4,0]);e.y+=K(t,[1.4,0],[1.8,6],[2.5,6],[2.8,-3],[4,-3],[4.3,0]);e.roll-=.1*(hill(t,1.7,2.1)+hill(t,2.15,2.7));joyful(e,t,4.45,5.4,8)}});

// N5C an arcade game: calendar pages march down the screen
const COLS=[44,57,70,83,96],AIM=t=>K(t,[.8,44],[1.0,44],[1.9,96],[2.05,96],[2.95,50],[3.35,80]);
const page=(x,X,Y,w,h,c,t,i)=>{const s=(Math.floor(t*4)+i)%2;for(const d of[-1,1])bx(x,X+d*w*.25-1,Y+h/2,Math.max(1,w*.09),Math.max(2,h*.16)+(d<0?s:1-s)*Math.max(1,h*.06),c);bx(x,X-w/2,Y-h/2,w,h,'#F5F3EA');bx(x,X-w/2,Y-h/2,w,h*.27,c);bx(x,X-w/2,Y+h/2-1,w,1,'#9b9684')};
ann({n:'N5C',name:'Last Page Standing',when:'A deadline is due today',line:'The calendar is invading, one page at a time. They all fall but one, and that one is today.',keys:[.95,1.7,2.6,3.6,5.4,6.3],
 card:t=>({head:'DUE TODAY',lines:['Send the tax return','By 5 pm'],btn:['Done','Remind Me At 3'],alert:1}),
 pos:t=>[AIM(t)*2.8,474,.4],spots:()=>[[50,484,.29],[350,484,.29],[410,484,.29]],
 art:(x,t)=>{bx(x,0,44,160,145,'#05060f');for(let i=0;i<46;i++){const Y=96+(rnd(i)*92+t*(3+5*rnd(i+9)))%92;bx(x,rnd(i+70)*160,Y,1,1,i%4?'#39406b':'#aab4ff')}for(let j=0;j<9;j++)bx(x,0,150+j*j*.55,160,1,'#1c1450');
  const step=Math.floor(t*3),dx=[-3,0,3,0][step%4],y0=104+Math.min(6,Math.floor(t*1.6));
  for(let r=0;r<2;r++)COLS.forEach((X,i)=>{const last=r==1&&i==0,a=r==0?1.1+i*.2:2.1+(4-i)*.2,Y=y0+(1-r)*20;if(last)return;if(t<a)page(x,X+dx,Y,11,13,['#4CC2FF','#FF6F9F'][r],t,i+r);else burst3(x,t,a,X+dx,Y,16,48,['#fff',['#4CC2FF','#FF6F9F'][r],'#FFC740'],.6,20,i+r*7);
   const u=(a-t)/.17;if(u>0&&u<1)bx(x,X-1,mix(Y+7,160,u),2,7,'#7CF2B0')});
  const k=K(t,[2.75,0],[3.3,1]),gone=t>PR+.4,X=mix(44+dx,80+dx*.6,k),Y=mix(y0,121+Math.min(3,Math.max(0,(t-3.3)*1.6)),k),w=mix(11,40,k),h=mix(13,38,k);if(!gone){const sh=[3.65,4.15,4.65].reduce((s,a)=>s+hill(t,a,a+.18),0);page(x,X,Y-2*sh,w,h,'#E2483D',t,0);if(k>.95){t3(x,'TODAY',X,Y-16-2*sh,1,'#fff',null);for(const d of[-1,1]){bx(x,X+d*8-3,Y-2-2*sh,6,7,'#1A1016');bx(x,X+d*8-1+R_((AIM(t)-80)/20),Y+1-2*sh,3,3,'#FF5A4A');lin(x,X+d*13,Y-6-2*sh,X+d*4,Y-3-2*sh,'#1A1016',2)}bx(x,X-6,Y+10-2*sh,12,2,'#1A1016');for(let i=0;i<3;i++)bx(x,X-5+i*4,Y+11-2*sh,2,2,'#1A1016')}
   if(t>PR+.08){const q=1+.6*(1-ease((t-PR-.08)/.15));lin(x,X-14*q,Y+2,X-4,Y+13*q,'#1f8f52',7);lin(x,X-4,Y+13*q,X+17*q,Y-13*q,'#1f8f52',7);lin(x,X-14*q,Y+2,X-4,Y+13*q,'#3DDC84',4);lin(x,X-4,Y+13*q,X+17*q,Y-13*q,'#3DDC84',4)}}
  for(const a of[3.65,4.15,4.65]){const u=(t-a+.18)/.18;if(u>0&&u<1)bx(x,79,mix(158,142,u),2,7,'#7CF2B0');const v=(t-a)/.4;if(v>0&&v<1)for(const d of[-1,1])bx(x,80+d*(4+34*v),143+16*v*v-12*v,3,2,'#FFC740')}
  burst3(x,t,PR+.4,80,122,70,95,['#F5F3EA','#E2483D','#3DDC84','#FFC740'],.9,40,3);
  // the leader's turret, drawn round the eyes
  const A=K(t,[.2,AIM(1)],[1.0,AIM(1)])+AIM(t)-AIM(1),C=tone('#2FA36B');bx(x,A-2,153-(hill(t%.2,0,.2)*2|0),4,8,'#7CF2B0');plate4(x,A,160,[[-9,0],[9,0],[16,8],[20,18],[20,28],[-20,28],[-20,18],[-16,8]],C);bx(x,A-15,164,30,14,'#05120c');bx(x,A-15,164,30,1,C[0]);for(let i=0;i<5;i++)dsc(x,A-14+i*7,186,2.4,'#0d2a1c')},
 hat:(x,t,c)=>{},
 mateProp:(x,t,c)=>{const T=tone(c);plate4(x,80,66,[[-26,0],[-20,-7],[-5,-7],[-5,-18],[5,-18],[5,-7],[20,-7],[26,0]],T);plate4(x,80,95,[[-28,0],[28,0],[24,8],[-24,8]],T)},
 eyes:(e,t)=>{e.y+=3*win(t,1,4.9);e.size*=1+.1*win(t,3.2,PR,.3);for(const a of[3.65,4.15,4.65])e.y+=4*hill(t,a-.2,a+.1);joyful(e,t,PR+.35,6.3,4)}});

// N5D paperwork tied up in red tape, with a clock on it
const TP=[36,56,76],TIP=t=>K(t,[.9,112],[1.5,80],[1.9,80],[2.4,40],[2.8,40],[3.3,60],[3.95,60],[4.6,60],[5.1,100]);
ann({n:'N5D',name:'Cut The Red Tape',when:'A deadline is due today',line:'A bundle of forms, a ticking clock and three tapes. Which one to cut? They are all red.',cheer:4.25,keys:[.9,1.8,2.7,3.9,4.5,6.3],
 card:t=>({head:'DUE TODAY',lines:['Send the tax return','By 5 pm'],btn:['Done','Remind Me At 3'],alert:1}),
 pos:t=>[358,374,.52],spots:()=>[[312,494,.27],[362,494,.27],[412,494,.27]],
 art:(x,t)=>{bands(x,160,44,180,['#0c1f24','#103037','#14404a','#19525c']);for(let j=0;j<12;j++)bx(x,100,96+j*6,60,2,j%2?'#2c7480':'#0c1f24');for(let j=0;j<4;j++)lin(x,0,120+j*16,90,96+j*16,'#1f5f6a',2);bx(x,0,176,160,13,'#5b3420');bx(x,0,176,160,2,'#B8794A');for(let i=0;i<9;i++)bx(x,i*19+3,181+i%3*2,12,1,'#3f2213');
  const cut=t>4.05,u=Math.max(0,t-4.05),s=cut?6*Math.exp(-u*5)*Math.sin(u*24):0,swell=cut?K(t,[4.05,0],[4.35,5]):0,CX=56,Y=124-swell,H=54+swell;
  bx(x,16,176,84,3,'#3f2213');for(let j=0;j<H;j++){const q=R_(2*Math.sin((j>>1)*2.3)+(cut?1.5*Math.sin(j*.9+1):0));bx(x,CX-34+q,Y+j,68,1,j%3==2?'#9c927a':j%3?'#E6DEC6':'#F7F2E2');if(j%9==4)bx(x,CX+30+q,Y+j,4,1,'#4C86EA')}
  bx(x,CX-34,Y-2,68,4,'#FFFDF4');bx(x,CX-34,Y+1,68,1,'#C9BFA4');
  // the tapes
  TP.forEach((X,i)=>{if(cut&&i==1){const v=clamp(u/.5);for(const d of[-1,1]){let px0=X,py0=d<0?Y-2:Y+H;for(let q=0;q<9;q++){const a=q*.75*(1+v*.6),r=(9-q)*.55*v,nx=X+d*4*v+Math.sin(a+u*4)*r*1.6,ny=(d<0?Y-2:Y+H)-d*q*(3-2*v);lin(x,px0,py0,nx,ny,'#E2483D',4);px0=nx;py0=ny}}return}bx(x,X-3,Y-2,6,H+2,'#8f1f1c');bx(x,X-3,Y-2,5,H+2,'#E2483D');bx(x,X-2,Y-2,1,H+2,'#FF8A7A')});
  // the clock
  const near=t>1.2&&!cut,n=t<1.4?9:t<2?7:t<2.6?5:t<3.2?3:t<3.7?2:1,jx=near?R_(.7*Math.sin(t*40)):0,cy=Y-26;for(const d of[-1,1]){dsc(x,CX+d*11+jx,cy+3,6,'#A87410');dsc(x,CX+d*11+jx,cy+2,4,'#FFC740')}plate4(x,CX+jx,cy+4,[[-21,0],[21,0],[23,4],[23,20],[-23,20],[-23,4]],tone('#3f4658'));bx(x,CX-18+jx,cy+7,36,14,'#12060a');t3(x,'0:0'+n,CX+jx,cy+9,2,cut?'#3DDC84':n<4&&(t*2%1)<.3?'#8f1f1c':'#FF5A4A',null);
  if(cut)for(let i=0;i<5;i++){const v=clamp((t-4.1-i*.06)/1.3);if(v>0&&v<1){const d=i%2?1:-1,X=CX+d*(32+(20+i*7)*v),YY=Y+8+i*5-40*v+74*v*v;x.save();x.translate(X,YY);x.rotate((i-2)*v*1.6);bx(x,-5,-6,10,12,'#F7F2E2');for(let j=0;j<3;j++)bx(x,-3,-4+j*3,6,1,'#8E93A8');x.restore()}}
  burst3(x,t,4.05,CX,Y+26,24,60,['#FF8A7A','#FFC740','#fff'],.7,40,6);
  // scissors pointing left
  const X=TIP(t)-(t>2.8?0:0),yy=151,o=t<3.95?.36+.07*Math.sin(t*5):.36*(1-ease((t-3.95)/.12))+.3*ease((t-4.4)/.4);for(const d of[-1,1]){x.save();x.translate(X+16,yy);x.rotate(d*o);plate4(x,0,0,[[-22,-d*0-1],[-20,-2],[2,-3],[2,3],[-18,2]],['#59607a','#8E93A8','#C6CBDA','#E6E9F2','#fff']);x.restore();const a=-d*o*1.1,hx=X+16+Math.cos(a)*17,hy=yy+Math.sin(a)*17;lin(x,X+16,yy,hx,hy,'#E58E2A',4);rng(x,hx+4,hy-Math.sign(o)*d*2,6,'#E58E2A',5,3);rng(x,hx+4,hy-1-Math.sign(o)*d*2,6,'#FFC67A',5,1)}dsc(x,X+16,yy,2,'#59607a')},
 hat:(x,t,c)=>{const T=tone(own(c,'#E9B63A'));plate4(x,80,66,[[-23,0],[-20,-13],[-10,-21],[10,-21],[20,-13],[23,0]],T);bx(x,55,64,50,3,T[1]);bx(x,55,64,50,1,T[4]);bx(x,60,58,40,3,'#2B2E38');dsc(x,80,57,6,'#2B2E38');dsc(x,80,57,4,'#FFF6CF');if(t>1.6&&t<4.05&&c==W0){const u=(t*1.1)%1;dsc(x,109,66+16*u,2.4,'#7FD4FF',3.2);bx(x,109,61+16*u,1,3,'#7FD4FF')}},
 eyes:(e,t)=>{const a=(TIP(t)-112)/72;e.x+=17*a*win(t,.9,4.9);e.y+=3*win(t,1,4);e.open*=1-.72*hill(t,3.8,4.3);joyful(e,t,4.25,5.4,10)}});

// N6B a saucer lands. What a big shadow
ann({n:'N6B',name:'What A Big Shadow',when:'A new bot or Companion is added',line:'A saucer lands in the chat and a terrible shadow fills the doorway. Then its owner comes out.',cheer:3.6,keys:[.8,1.6,2.55,3.3,4.2,6.3],
 card:t=>({head:'NEW ARRIVAL',lines:t<3.3?['Somebody has landed','Stay calm']:['Say hello to Poppy','Added in the Study'],btn:['Say Hello','Later']}),
 pos:t=>[K(t,[2.2,104],[2.7,88],[3.5,88],[4,112]),452,.48],spots:()=>[[50,372,.27],[122,360,.27],[410,470,.29]],
 art:(x,t)=>{bands(x,160,44,189,['#0c0a2a','#141040','#1f1858','#2c226e','#3d2f80']);for(let i=0;i<40;i++)bx(x,rnd(i)*160,96+rnd(i+50)*50,1,1,(Math.sin(t*2+i)>.6)?'#fff':'#7d78c0');dsc(x,16,106,7,'#F3EBC8');dsc(x,19,104,6,'#1f1858');
  for(let i=0;i<160;i++){const h=20+5*Math.sin(i*.05+1)+3*Math.sin(i*.13);bx(x,i,189-h-6,1,h+6,'#173a3c');const h2_=12+3*Math.sin(i*.07+4);bx(x,i,189-h2_,1,h2_,'#1f5a4a');if(i%3==0)bx(x,i,188-h2_-rnd(i)*2,1,2,'#2f8a68')}
  const land=K(t,[.5,-70],[1.5,0]),bob=t<1.5?0:1.6*Math.exp(-(t-1.5)*4)*Math.sin((t-1.5)*18),X=104,Y=122+land+bob,r=K(t,[1.75,0],[2.15,1],[4.9,1],[5.3,0]);
  if(t<1.6){for(let j=0;j<10;j++)if(j%2==0)bx(x,X-14-j,Y+18+j*3,28+2*j,1,'#7CF2B0')}
  // light and ramp
  if(r>0){for(let j=0;j<50*r;j++){const w=11+j*.42;bx(x,X-w,Y+13+j,2*w,1,(j%2)?'#f6ffb8':'#e2f590')}for(let j=0;j<50*r;j+=6){const w=11+j*.42;bx(x,X-w,Y+13+j,2*w,1,'#a9c25c')}
   const k=K(t,[2.2,1],[3.15,.2]),a=K(t,[2.15,0],[2.4,1]);if(a>0&&t<3.2){const H=48*k,B=mix(Y+61,Y+50,1-k),C='#141040';x.save();x.beginPath();x.rect(X-36,Y+13,72,50);x.clip();dsc(x,X,B-H*.72,13*k*1.3,C,12*k*1.2);for(const d of[-1,1]){lin(x,X+d*6*k,B-H*.85,X+d*15*k,B-H*1.08,C,Math.max(1,R_(3*k)));dsc(x,X+d*15*k,B-H*1.08,3*k,C);lin(x,X+d*12*k,B-H*.4,X+d*26*k,B-H*.55+4*Math.sin(t*5),C,Math.max(1,R_(5*k)))}bx(x,X-13*k,B-H*.55,26*k,H*.56,C);for(const d of[-1,1])dsc(x,X+d*5*k,B-H*.74,2.6*k,'#FF5A4A');x.restore()}
   // the owner: very small
   const o=K(t,[3.05,0],[3.25,1]);if(o>0){const w=K(t,[3.1,0],[3.7,1]),hx=X,hy=Y+45+5*w-3*hill(t,3.7,4.1);dsc(x,hx,hy,10,'#141040',9);duo(x,hx,hy,'#FF9ED8',.95,(t>4.25&&t<4.4)?.15:1);rng(x,hx,hy-1,12,'#dff6ff',11,1);bx(x,hx-8,hy-7,3,2,'#fff');bx(x,hx-1,hy-18,2,6,'#C6CBDA');dsc(x,hx,hy-19,2,(t*2%1)<.5?'#FF6F9F':'#8f3a56');plate4(x,hx,hy+8,[[-7,0],[7,0],[8,4],[-8,4]],tone('#C6CBDA'));const wv=Math.sin(t*9)*win(t,3.7,4.9);lin(x,hx+11,hy+5,hx+17,hy+1-3*wv,'#C6CBDA',2)}}
  // saucer
  for(const d of[-1,1]){lin(x,X+d*26,Y+6,X+d*36,Y+26*clamp((t-1)/.4),'#8E93A8',3);bx(x,X+d*36-5,Y+26*clamp((t-1)/.4),10,2,'#C6CBDA')}
  dsc(x,X,Y-8,17,'#2f7f94',14);dsc(x,X-1,Y-9,15,'#6fd6e6',12);dsc(x,X-6,Y-14,4,'#e6fbff',3);dsc(x,X,Y+4,47,'#3b3f58',10);dsc(x,X,Y+2,47,'#8E93A8',9);dsc(x,X,Y,43,'#C6CBDA',6);dsc(x,X-12,Y-2,22,'#EEF0F6',2);for(let i=0;i<7;i++){const q=(i-3)*13;dsc(x,X+q,Y+5+(9-q*q/200)*.35,2.4,(Math.floor(t*4)+i)%3==0?'#FFE39A':['#FF6F9F','#7CF2B0','#FFC740'][i%3])}
  if(t>1.4)for(const d of[-1,1])steam3(x,t,1.45,X+d*20,176,d*34,-6,1.2,12,['#c9c4e8','#8f88c0'],d+2);burst3(x,t,3.7,X,150,26,50,['#FFC740','#7CF2B0','#FF6F9F'],1,30,9)},
 hat:(x,t,c)=>{const T=c==W0?['#59607a','#8E93A8','#C6CBDA','#E6E9F2','#ffffff']:tone(c);plate4(x,80,68,[[-22,0],[-14,-10],[-3,-27],[1,-29],[4,-24],[15,-9],[23,0],[12,-3],[4,1],[-6,-3],[-14,1]],T);for(const[a,b,q,d]of[[-12,-8,-2,-20],[2,-22,8,-6],[-4,-6,1,-16],[10,-8,15,-4]])lin(x,80+a,68+b,80+q,68+d,T[1])},
 eyes:(e,t)=>{e.x+=13*win(t,1.4,5);e.y-=K(t,[.6,0],[.9,9],[1.5,2],[2.3,2],[2.6,8],[3.1,6],[3.5,-2],[4.6,-2],[5,0]);e.size*=1+.16*win(t,2.35,3.1,.3);e.x+=1.5*Math.sin(t*28)*win(t,2.45,3.1,.2);joyful(e,t,3.75,5.2,8)}});

// N6C the character menu of a game: one more is unlocked
const CEL=[17,48.5,80,111.5,143],CC=['#7FE0A8','#F5BC5D','#C6A6FF','#FF9E8C','#FF9ED8'];
const lock=(x,X,Y,a)=>{x.save();x.translate(X,Y);rng(x,a*3,-5-a*3,4,'#C6CBDA',5,2);bx(x,-6,-3,12,10,'#A87410');bx(x,-6,-3,11,9,'#FFC740');bx(x,-6,-3,11,1,'#FFF1B8');bx(x,-1,0,2,4,'#5a3a00');x.restore()};
ann({n:'N6C',name:'New Character Unlocked',when:'A new bot or Companion is added',line:'Four faces in the menu, and one padlock. It drops off, and there is a new player to choose.',cheer:2.75,keys:[.8,1.6,2.35,2.95,4.3,6.3],
 card:t=>({head:'NEW ARRIVAL',lines:t<2.6?['One more to unlock','Who could it be?']:['Say hello to Poppy','Added in the Study'],btn:['Say Hello','Later']}),
 pos:()=>[74,460,.46],spots:()=>CEL.slice(0,3).map(X=>[X*2.8,313,.27]),
 art:(x,t)=>{bx(x,0,44,160,145,'#3a0f4a');for(let j=0;j<145;j++)for(let i=-1;i<6;i++)bx(x,i*32+((j+t*10)%32|0),188-j,14,1,'#4d1560');bx(x,0,127,160,2,'#FF6F9F');bx(x,0,129,160,1,'#7d1f55');
  const open=t>2.3,cur=t<1.1?0:t<1.35?1:t<1.6?2:t<1.85?3:4;CEL.forEach((X,i)=>{const s=i==cur,c=CC[i];bx(x,X-14,97,28,28,'#1a0724');bx(x,X-12,99,24,24,i<4||open?bl(c,'#1a0f2a',.72):'#241030');if(i<4&&(!TEAMN||i>=NM))duo(x,X,112,c,1.05,Math.sin(t*1.3+i*2)>.985?.2:1);if(i==4){if(open)duo(x,X,112,c,1.05);else t3(x,'',X,106,2,'#fff')}if(s){const q=(t*3%1)<.5?'#fff':'#FFC740';for(const[a,b,w,h]of[[-15,96,30,2],[-15,124,30,2],[-15,96,2,30],[13,96,2,30]])bx(x,X+a,b,w,h,q)}});
  // the stand
  const X=84;glowD2(x,X,160,30,open?'#FF9ED8':'#7d5aa0',.6);plate4(x,X,176,[[-20,0],[20,0],[25,5],[25,11],[-25,11],[-25,5]],tone('#6a3fb0'));bx(x,X-20,177,40,1,'#e0c8ff');
  const y=158+1.5*Math.sin(t*2.4),u=clamp((t-2.45)/.5),turn=open&&u<1?Math.abs(Math.cos(u*Math.PI*2)):1;x.save();x.translate(X,y);x.scale(Math.max(.1,turn),1);const on=t>2.7;dsc(x,0,0,17,on?'#0d0a18':'#160520',14);if(on)rng(x,0,0,17,'#FF9ED8',14,1);if(on){duo(x,0,0,'#FF9ED8',1.6,t>3.6&&t<3.75?.15:1);plate4(x,0,-11,[[-12,0],[-9,-6],[0,-8],[9,-6],[12,0]],tone('#FF6F9F'));dsc(x,0,-20,3,'#FFC740')}else t3(x,'?',0,-7,3,'#8a5aa8',null);x.restore();
  // what it is good at
  ['CHAT','TEA','TUNE'].forEach((s,i)=>{const Y=137+i*15;t3(x,s,132,Y,1,'#fff',null);bx(x,116,Y+7,38,5,'#1a0724');const v=[31,38,24][i]*K(t,[2.9+i*.2,0],[3.4+i*.2,1]);bx(x,117,Y+8,Math.min(36,v),3,['#3DDC84','#FFC740','#4CC2FF'][i]);if(i==1&&t>3.6&&(t*3%1)<.6)bx(x,152,Y+6,5,7,'#FFF1B8')});
  // the padlock falls out of its square
  const f=t-2.3;if(f<0)lock(x,143+R_(1.6*Math.sin(t*34)*hill(t,1.8,2.3)),112,0);else if(f<1)lock(x,143-22*f,112-30*f+190*f*f*.7,1);burst3(x,t,2.3,143,110,26,55,['#FFC740','#fff'],.7,50,2);burst3(x,t,2.7,X,156,46,75,['#FF9ED8','#FFC740','#FF6F9F','#fff'],1.1,40,7);
  if(t>2.8)t3(x,'HELLO',38,133+R_(1.5*Math.sin(t*5)),2,'#FFC740')},
 hat:(x,t,c)=>{const T=tone(own(c,'#4CC2FF'));for(let i=0;i<60;i++){const a=Math.PI+i/59*Math.PI;bx(x,80+Math.cos(a)*29-1,74+Math.sin(a)*23-1,3,3,i%2?T[2]:T[3])}for(const d of[-1,1])plate4(x,80+d*30,72,[[-5,0],[5,0],[5,17],[-5,17]],T);if(c==W0){lin(x,52,90,62,99,'#8E93A8',2);bx(x,61,98,6,3,'#E2483D')}},
 eyes:(e,t)=>{e.x+=K(t,[.7,0],[1.2,-4],[1.9,14],[2.4,14],[2.7,11],[4.8,11],[5.2,0]);e.y-=K(t,[.7,0],[1.1,10],[2.3,10],[2.65,0]);joyful(e,t,2.8,3.9,9);joyful(e,t,4.6,5.2,4)}});

// N6D a block of flats at dusk: somebody is moving in
const room=(x,X,Y,w,h,c)=>{bx(x,X-w/2-2,Y-2,w+4,h+4,'#F1DDB0');bx(x,X-w/2-2,Y+h+1,w+4,1,'#8a6a48');bx(x,X-w/2,Y,w,h,c);bx(x,X-w/2-3,Y+h+2,w+6,2,'#C9B08A')};
const drape=(x,X,Y,w,h,k,c)=>{const q=R_(w/2*(1-k)+3*k);for(const d of[-1,1])for(let i=0;i<q;i++)bx(x,d<0?X-w/2+i:X+w/2-1-i,Y,1,h,i%4==0?bl(c,'#000000',.35):i%4==2?bl(c,'#ffffff',.25):c)};
ann({n:'N6D',name:'New Neighbour',when:'A new bot or Companion is added',line:'A sofa goes up on a rope and in at the window. The light comes on, and there is a new face in the flats.',cheer:3.3,keys:[.9,1.6,2.4,3.1,4.2,6.3],
 card:t=>({head:'NEW ARRIVAL',lines:t<2.9?['Somebody is moving in','Mind the sofa']:['Say hello to Poppy','Added in the Study'],btn:['Say Hello','Later']}),
 pos:()=>[106,432,.44],spots:()=>[[56,318,.25],[134,318,.25],[218,432,.25]],
 art:(x,t)=>{bx(x,0,44,160,145,'#9a4a36');for(let j=0;j<36;j++){bx(x,0,44+j*4,160,1,'#7a3628');for(let i=0;i<21;i++){const X=i*8+(j%2)*4;bx(x,X,44+j*4,1,4,'#7a3628');if(rnd(i+j*23)>.82)bx(x,X+1,45+j*4,7,3,rnd(i*3+j)>.5?'#b05a42':'#86402e')}}bx(x,0,131,92,3,'#C9B08A');bx(x,0,133,92,1,'#6b4a35');bx(x,0,183,160,6,'#4a4a5c');bx(x,0,183,160,1,'#8E93A8');
  // three flats, with things in them when nobody is standing there
  [[20,101,24,24,'#40264a'],[48,101,24,24,'#264450'],[78,142,24,26,'#3d3a24']].forEach(([X,Y,w,h,c],i)=>{room(x,X,Y,w,h,c);bx(x,X-w/2,Y,w,3,bl(c,'#FFC740',.45));if(i>=NM){if(i==0){const s=win(t,1.5,5.2)*2;dsc(x,X,Y+19,6,'#17101c',6);dsc(x,X+s,Y+12,4.5,'#17101c');for(const d of[-1,1]){bx(x,X+s+d*3-1,Y+6,2,3,'#17101c');bx(x,X+s+d*2+(d<0?-1:0),Y+11,1,2,'#7CF2B0')}lin(x,X-5,Y+22,X-9,Y+17+2*Math.sin(t*3),'#17101c',2)}if(i==1){bx(x,X-1,Y+12,2,11,'#8a5528');plate4(x,X,Y+5,[[-7,8],[-4,0],[4,0],[7,8]],tone('#FFC740'))}if(i==2){plate4(x,X,Y+18,[[-5,0],[5,0],[4,8],[-4,8]],tone('#E58E2A'));for(let q=0;q<5;q++)lin(x,X,Y+18,X+(q-2)*4,Y+7+Math.abs(q-2)*3,q%2?'#3DDC84':'#1f8f52',2)}}drape(x,X,Y,w,h,1,['#E5477E','#4CC2FF','#7CF2B0'][i])});
  // the leader's flat
  room(x,38,140,46,34,'#2b2547');bx(x,15,140,46,3,'#6b5a4a');drape(x,38,140,46,34,1,'#FFC740');
  // front door
  bx(x,111,150,26,33,'#F1DDB0');plate4(x,124,153,[[-10,0],[10,0],[10,30],[-10,30]],tone('#2E8B7A'));bx(x,117,157,6,9,'#1d5a50');bx(x,126,157,6,9,'#1d5a50');dsc(x,131,170,1.5,'#FFC740');bx(x,107,181,34,3,'#C6CBDA');
  // the empty flat
  const NX=124,NY=99,nw=50,nh=33,on=t>2.35;room(x,NX,NY,nw,nh,on?'#6e4420':'#120d1c');if(on){glowD2(x,NX,NY+9,20,'#FFC740',.75);bx(x,NX,NY,1,5,'#1a1016');plate4(x,NX,NY+4,[[-6,4],[-3,0],[3,0],[6,4]],tone('#FFC740'))}
  x.save();x.beginPath();x.rect(NX-nw/2,NY,nw,nh);x.clip();
  if(t>2.6){const y=NY+21+22*(1-K(t,[2.75,0],[3.2,1]))-3*hill(t,3.3,3.7);dsc(x,NX,y,14,'#0d0a18',11);duo(x,NX,y,'#FF9ED8',1.5,t>3.9&&t<4.05?.15:1);const wv=Math.sin(t*9)*win(t,3.3,4.9);lin(x,NX+13,y+6,NX+19,y-1-3*wv,'#0d0a18',3);dsc(x,NX+19+wv,y-3-3*wv,2.6,'#FF9ED8')}drape(x,NX,NY,nw,nh,on?K(t,[2.45,0],[2.95,1]):t>1.95?K(t,[1.95,1],[2.2,0]):1,'#8f74ff');x.restore();
  // the sofa on its rope
  if(t<2){const k=K(t,[.5,0],[1.45,1]),z=K(t,[1.5,1],[1.95,.35]),X=NX+5*Math.sin(t*5)*(1-ease((t-1.3)/.4)),Y=mix(200,116,k);lin(x,NX,94,X,Y-8*z,'#E9D9B0',1);x.save();x.translate(R_(X),R_(Y));x.rotate(.09*Math.sin(t*5+1)*(z>.9?1:0));const T=tone('#E5477E'),q=v=>v*z;plate4(x,0,0,[[-17,-9],[17,-9],[17,3],[-17,3]].map(p=>p.map(q)),T);plate4(x,0,0,[[-21,-3],[-15,-3],[-15,2],[15,2],[15,-3],[21,-3],[21,9],[-21,9]].map(p=>p.map(q)),T);if(z>.8){bx(x,0,-7,1,9,T[1]);bx(x,-18,9,3,3,'#5a3a22');bx(x,15,9,3,3,'#5a3a22')}x.restore()}
  // a window box, a little later
  const b=K(t,[3.7,0],[4,1]);if(b>0){plate4(x,NX,NY+nh-1-8*(1-b)*0,[[-22*b,0],[22*b,0],[20*b,6],[-20*b,6]],tone('#8a5528'));for(let i=0;i<8;i++){const X=NX+(-18+i*5.2)*b;bx(x,X,NY+nh-4,1,4,'#3DDC84');dsc(x,X,NY+nh-5-(i%2),1.8*b,['#FF6F9F','#FFC740','#fff'][i%3])}}
  burst3(x,t,3.3,NX,NY+18,34,60,['#FFC740','#FF9ED8','#FF6F9F','#fff'],1,45,5)},
 hat:(x,t,c)=>cap(x,own(c,'#6a7a4a'),8),
 mateProp:(x,t,c,i)=>{const T=tone(c);for(let j=0;j<4;j++){dsc(x,62+j*12,62-(j%3?4:0),6,T[1]);dsc(x,61+j*12,61-(j%3?4:0),4.5,T[2]);bx(x,58+j*12,60-(j%3?4:0),8,1,T[4])}},
 eyes:(e,t)=>{e.x+=11*win(t,.8,5);e.y-=K(t,[.8,-6],[1.5,9],[4.8,9],[5.2,0])*win(t,.6,5);joyful(e,t,3.3,4.9,7)}});
}
