// ---- shared frame for the announcement ideas N1 to N10 and their options. One shared frame: the words card, the eyes' trip out and back, the others' places. Each scene gives its own art.
{const PR=5.05,OUT=5.45,HC=['#34B377','#E58E2A','#4C86EA','#9468EA','#EC6A58'];
const win=(t,a=.2,b=OUT,d=.45)=>K(t,[a,0],[a+d,1],[b,1],[b+d,0]);
const lay=(k,w=160,h=215)=>layer(k,w,h);
// draw f on its own layer so it can fade in and out without popping
const fade=(x,key,a,f)=>{if(a<=0)return;const L=lay(key);f(L);if(a<1)thin3(L,a);x.drawImage(L.canvas,0,0)};
const ann=o=>chat3({n:o.n,name:o.name,when:o.when,line:o.line,len:7,keys:o.keys||[.7,1.45,2.6,3.9,5.15,6.3],
 words:(t,d)=>{const k=win(t,.2,OUT+.2);CHAT.forEach((_,i)=>{g.save();g.globalAlpha*=mix(1,.1,k);d(i);g.restore()})},
 paint:(t,B,F,M)=>{fade(B,'nb',win(t,.15),L=>o.back&&o.back(L,t));fade(M,'nm',win(t,.3),L=>o.art&&o.art(L,t));B.clearRect(0,0,160,44);M.clearRect(0,0,160,44);if(o.front)fade(F,'nf',win(t,.3),L=>o.front(L,t))},
 actor:t=>{const e=rest(),k=K(t,[.2,0],[1.1,1],[OUT,1],[6.45,0]),P=o.pos?o.pos(t):[224,430,.8],p=go(k,P[0],P[1],P[2],14);blink(e,t,2.3);if(o.eyes)o.eyes(e,t);return{...p,e,over:x=>{if(o.hat){const w=win(t,.5);if(w>0){const L=layer('nh',160,160);o.hat(L,t,'#F4F5FA');if(w<1)thin3(L,w);x.drawImage(L.canvas,R_(e.x/3.125),R_(e.y/3.125))}}}}},
 team:(t,M)=>M.map((q,i)=>{const w=win(t,.55+i*.1,OUT+i*.06),c=HC[i];if(i<3&&o.spots){const k=K(t,[.45+i*.12,0],[1.35+i*.12,1],[OUT+i*.08,1],[6.4+i*.08,0]),[X,Y,S]=o.spots(t)[i];Object.assign(q,goM(i,k,X,Y,S,12));q.e.x*=1-k;q.e.y*=1-k}
   q.e.joy=Math.max(q.e.joy,o.cheer?K(t,[o.cheer,0],[o.cheer+.3,1],[OUT,1],[OUT+.3,0]):0);
   q.over=x=>{if(w<=0)return;const L=layer('nt',160,160);(o.mateProp||o.hat)(L,t,c,i);if(w<1)thin3(L,w);x.drawImage(L.canvas,R_(q.e.x/3.125),R_(q.e.y/3.125))};return q}),
 top:t=>{if(o.top)o.top(t);const k=K(t,[.55,0],[.9,1],[OUT,1],[OUT+.35,0]);notice({...o.card(t),press:t>PR&&t<PR+.3?0:-1},14,134,420,k)}});
const cap=(x,c,h=10)=>{plate4(x,80,62,[[-17,0],[-14,-h],[-6,-h-4],[6,-h-4],[14,-h],[17,0]],tone(c));bx(x,60,61,40,3,tone(c)[1])};
const flag=(x,X,Y,c,t)=>{bx(x,X,Y-30,2,34,'#C6CBDA');for(let i=0;i<18;i++)bx(x,X+2+i,Y-30+R_(2*Math.sin(t*9-i*.5)),1,11,c)};
globalThis.N={ann,win,lay,fade,cap,flag,PR,OUT,HC};}
