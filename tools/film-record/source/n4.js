// ---- options B, C and D of N7 (backup saved), N8 (security warning), N9 (voice routine) and N10 (internet drops)
{const{ann,win,lay,fade,cap,flag,PR,OUT,HC}=N;
const _st={},st=(x,k,f)=>{let c=_st[k];if(!c){c=_st[k]=document.createElement('canvas');c.width=160;c.height=215;f(c.getContext('2d'))}x.drawImage(c,0,0)};   // a still background, drawn once
const lc=(v,a,b)=>Math.max(a,Math.min(b,v)),own=(c,d)=>c=='#F4F5FA'?d:c;
const grad=(x,y0,y1,cs)=>{for(let y=y0;y<y1;y++){const u=(y-y0)/(y1-y0)*(cs.length-1),i=Math.min(cs.length-2,u|0);for(let k=0;k<160;k+=2)bx(x,k+(y%2),y,2,1,bl(cs[i],cs[i+1],R_((u-i)*7+((k/2+y)%2)*.5)/7))}};
const floorOff=x=>x.clearRect(0,189,160,26);
const tick=(x,X,Y,c='#3DDC84',p=1)=>{lin(x,X-4*p,Y,X-1*p,Y+3*p,c,2*p);lin(x,X-1*p,Y+3*p,X+5*p,Y-4*p,c,2*p)};
const mini=(x,X,Y,c,open=1,joy=0,s=1)=>{for(const d of[-1,1]){if(joy>.5){for(let a=Math.PI;a<=TAU+.01;a+=.12)bx(x,X+d*7*s+Math.cos(a)*4*s-1,Y+2+Math.sin(a)*4*s-1,2,2,c)}else dsc(x,X+d*7*s,Y,4*s,c,Math.max(.8,6*s*open))}};
const at=(t,a)=>K(t,[a,0],[a+.12,1]);
const say=(s,X,Y,k)=>{if(k<=0)return;g.save();g.globalAlpha*=k;g.font='600 14px Inter';const w=g.measureText(s).width+20;rr(X-w/2,Y-13,w,26,9,'#F4F5FA');g.beginPath();g.moveTo(X-6,Y+12);g.lineTo(X+6,Y+12);g.lineTo(X,Y+20);g.fillStyle='#F4F5FA';g.fill();tx(s,X,Y+5,'600 14px','#1b1c24','center');g.restore()};

// ======== N7: a backup was saved
// N7B sci-fi: two glass pods, and a copy that is always a beat behind
const scanHat=(x,t,c)=>{const C=own(c,'#35C6C0');bx(x,60,61,40,4,C);bx(x,60,61,40,1,'#fff');for(const d of[-1,1]){lin(x,80+d*12,60,80+d*17,48+Math.sin(t*6+d),C,2);dsc(x,80+d*17,46+Math.sin(t*6+d),3,'#FFC740')}};
ann({n:'N7B',name:'A Beat Behind',when:'A backup has been saved',line:'Into the glass pod, please. The scanner builds a spare in the other one. It is perfect, just a little late.',keys:[.8,1.75,2.35,3.55,3.95,6.3],
 card:t=>({head:'BACKUP',lines:t<2.6?['Making a copy…','Please stand still in the pod']:['Backup saved','Settings, notes and faces'],btn:['OK','Open Folder']}),
 pos:()=>[112,400,.6],spots:()=>[[224,376,.26],[224,438,.26],[224,500,.24]],
 art:(x,t)=>{st(x,'7b',x=>{grad(x,44,189,['#0B1B2A','#123A48','#1B5560']);for(let i=0;i<160;i+=32)bx(x,i,44,1,128,'#0A2430');for(let y=60;y<172;y+=28)bx(x,0,y,160,1,'#0A2430');grad(x,172,189,['#0E2A34','#081820']);bx(x,0,172,160,1,'#4FA6A8');
   bx(x,62,100,36,16,'#0A2430');bx(x,63,101,34,14,'#06141C');
   for(const X of[40,120]){bx(x,X-22,108,44,66,'#0C2C38');for(let i=-22;i<22;i++)if(Math.abs(i)>13)bx(x,X+i,108,1,66,Math.abs(i)>18?'#2C7780':'#15444F')}});
  // arrows run from the first pod to the second
  for(let i=0;i<4;i++){const u=(t*1.2+i/4)%1,X=66+u*26,c=t<2.6?'#35C6C0':'#3DDC84';for(let j=-3;j<=3;j++)bx(x,X+3-Math.abs(j),108+j,2,1,c)}
  const sc=clamp((t-1.2)/1.4),on=t>1.1&&t<2.65,Y=mix(170,112,ease(sc)),up=win(t,2.6,PR);
  // the copy, row by row from its feet up, then alive, and late
  if(t>1.2){const L=layer('cp',160,215),lag=.38,q={open:1};q.open*=1-.94*bump(t-lag,3.3,3.53);const jy=K(t-lag,[3.55,0],[3.75,1],[4.9,1],[5.2,0]),hop=5*hill(t-lag,3.5,3.95);mini(L,120,143-hop,'#7FF3EA',q.open,jy);bx(L,107,131-hop,26,3,'#35C6C0');for(const d of[-1,1]){lin(L,120+d*8,130-hop,120+d*11,123-hop,'#35C6C0');dsc(L,120+d*11,122-hop,2,'#D9FFFB')}
   if(sc<1)L.clearRect(0,0,160,R_(Y));for(let j=113;j<172;j+=3)if((j+R_(t*10))%2==0&&t<2.9)L.clearRect(98,j,44,1);x.drawImage(L.canvas,0,0)}
  if(on)for(const X of[40,120]){bx(x,X-21,Y,42,1,'#D9FFFB');bx(x,X-21,Y+1,42,2,'#35C6C0');glowD2(x,X,R_(Y),20,'#35C6C0',.45)}
  for(const X of[40,120]){plate4(x,X,108,[[-25,0],[-20,-9],[20,-9],[25,0]],tone('#7D8AA0'));plate4(x,X,172,[[-25,0],[25,0],[28,12],[-28,12]],tone('#7D8AA0'));bx(x,X-14,177,28,4,'#06141C');bx(x,X-13,178,26*(X<80?1:t<1.2?0:sc),2,sc>=1?'#3DDC84':'#FFC740');for(const d of[-22,21])bx(x,X+d,108,1,64,'#9FE6E6');lin(x,X-17,114,X-17,150,'#CFF7F5');lin(x,X-15,114,X-15,128,'#6FC9C9')}
  burst3(x,t,2.62,120,142,26,34,['#3DDC84','#D9FFFB','#FFC740'],.9,10,5);floorOff(x)},
 hat:scanHat,mateProp:scanHat,
 eyes:(e,t)=>{e.open*=1+.08*win(t,1.2,2.5,.2);e.x+=16*win(t,2.7,4.9,.35);blink(e,t,3.3);joyful(e,t,3.55,4.9,8)}});

// N7C video game: the old console will not read the cartridge until somebody blows on it
const phones=(d)=>(x,t,c)=>{const C=own(c,d);for(let i=0;i<60;i++){const a=Math.PI*(1+i/59);bx(x,80+Math.cos(a)*26-1,76+Math.sin(a)*25-1,3,3,'#23262F');bx(x,80+Math.cos(a)*26-1,76+Math.sin(a)*25-1,2,2,C)}for(const q of[-1,1]){dsc(x,80+q*26,79,5,'#23262F',8);dsc(x,80+q*27,79,3,C,6)}};
const cart=(x,X,Y)=>{plate4(x,X,Y,[[-11,-20],[11,-20],[11,0],[-11,0]],tone('#7E63C8'));bx(x,X-8,Y-17,16,11,'#F5E9C8');bx(x,X-8,Y-17,16,3,'#E2483D');for(const d of[-1,1])dsc(x,X+d*3,Y-10,1.6,'#23262F',2.4);bx(x,X-7,Y-3,14,3,'#2C2350');for(let i=0;i<5;i++)bx(x,X-6+i*3,Y-2,1,2,'#FFC740')};
ann({n:'N7C',name:'Blow The Dust Off',when:'A backup has been saved',line:'The old games console will not read it. Out it comes, one good puff, back in. Works every time.',cheer:2.7,keys:[.75,1.3,1.75,2.1,3.1,6.3],
 card:t=>({head:'BACKUP',lines:t<2.65?['Saving your settings…','Turning it off and on again']:['Backup saved','Settings, notes and faces'],btn:['OK','Open Folder']}),
 pos:t=>[380-14*win(t,1.75,2.25,.2),382,.55],spots:()=>[[50,500,.3],[140,504,.3],[232,504,.28]],
 art:(x,t)=>{st(x,'7c',x=>{grad(x,44,168,['#2A2148','#3D2C5E','#5A3A68']);for(let i=4;i<160;i+=14)for(let y=50+(i%28?0:7);y<166;y+=16){bx(x,i,y,3,1,'#6E4A7C');bx(x,i+1,y-1,1,3,'#6E4A7C')}bx(x,0,165,160,3,'#24183A');grad(x,168,189,['#9A5A3C','#6E3A30']);for(let i=0;i<150;i++)bx(x,rnd(i)*160,169+rnd(i+300)*19,2,1,i%2?'#B87048':'#5A2C28');
   plate4(x,48,168,[[-30,0],[-27,-10],[27,-10],[30,0]],tone('#6B4226'));plate4(x,46,158,[[-40,0],[-40,-56],[-37,-60],[37,-60],[40,-56],[40,0]],tone('#A06A3C'));bx(x,11,103,57,49,'#1A120E');for(let i=0;i<6;i++)bx(x,72,128+i*3,10,1,'#5A3820');for(const y of[108,118]){dsc(x,77,y,4,'#2B2018');bx(x,76,y-3,2,4,'#E3B47A')}});
  const io=K(t,[.65,0],[.95,1],[1.45,1],[1.65,0],[2.35,0],[2.6,1]),ok=t>2.65,bad=t>.98&&t<1.45;
  // the screen
  bx(x,13,105,53,45,ok?'#123B52':'#14141E');if(bad)for(let j=0;j<9;j++)for(let i=0;i<11;i++){const q=rnd(i*7+j*31+(t*3|0));if(q>.45)bx(x,14+i*4.7,106+j*4.8,4,4,['#3C4F8A','#6A3A78','#2F6A66','#8A5A3A'][q*40%4|0])}
  if(!ok&&!bad)for(let i=0;i<60;i++)bx(x,13+rnd(i+(t*8|0))*52,105+rnd(i+90+(t*8|0))*44,1,1,'#3A3A4C');
  if(ok){const u=t-2.65;for(let i=0;i<7;i++)bx(x,13,140+i,53,1,i?'#2E8B57':'#6BE08E');const h=Math.abs(Math.sin(u*4))*6;mini(x,28,131-h,'#fff',1,1,.7);bx(x,44,114,1,26,'#F5F3EA');const w=K(t,[2.8,0],[3.2,1]);for(let i=0;i<16*w;i++)bx(x,45+i,115+R_(Math.sin(t*6-i*.5)),1,11,'#3DDC84');if(w>=1)tick(x,51,121,'#fff');for(let i=0;i<4;i++)bx(x,18+i*12,109+(i%2)*3,2,2,'#FFC740')}
  for(let j=106;j<150;j+=3)bx(x,13,j,53,1,'rgba(0,0,0,.22)');lin(x,16,110,22,106,'rgba(255,255,255,.5)');lin(x,56,166,100,178,'#1A1420',2);
  // the cartridge goes in behind the console's front edge
  const cx=118,cy=mix(158,176,io),dx=-3*win(t,1.7,2.3,.15);cart(x,cx+dx,cy);plate4(x,122,164,[[-30,0],[30,0],[33,6],[33,18],[-33,18],[-33,6]],tone('#8E93A8'));bx(x,104,164,30,2,'#23262F');bx(x,92,172,22,3,'#4A4F62');dsc(x,146,174,2,ok?'#3DDC84':bad?'#FF6A4A':'#4A4F62');for(const d of[126,134])bx(x,d,172,5,4,'#E2483D');
  // the puff
  if(t>1.75&&t<2.9)for(let i=0;i<56;i++){const u=(t-1.8-rnd(i)*.35)/.7;if(u<0||u>1)continue;dsc(x,116-u*(24+34*rnd(i+5)),146+(rnd(i+9)-.5)*22*(.4+u)-6*u,(1.6+3.4*u)*(1-u*.6),i%3?'#D9CDB8':'#A89A88')}
  burst3(x,t,2.66,40,126,30,40,['#FFC740','#3DDC84','#fff','#9fd4f2'],.9,40,2);floorOff(x)},
 hat:phones('#3DDC84'),mateProp:phones('#3DDC84'),
 eyes:(e,t)=>{e.y+=9*win(t,.7,2.6,.3)-9*win(t,1.66,2.35,.15);e.x-=10*win(t,1,1.5,.2)+14*win(t,2.7,4.9,.35);e.open*=1-.35*win(t,1.1,1.45,.15)-.55*win(t,1.78,2.2,.12);e.roll+=.12*win(t,1.7,2.2,.2);joyful(e,t,2.75,4.8,9)}});

// N7D the job: stores for the winter, and one acorn too many
const oakHat=(x,t,c)=>{const T=tone(own(c,'#9A6A38'));plate4(x,80,63,[[-21,0],[-19,-8],[-11,-15],[0,-17],[11,-15],[19,-8],[21,0]],T);for(let j=0;j<4;j++)for(let i=-15+(j%2)*3;i<16;i+=6)if(Math.abs(i)<20-j*1.5-(3-j)*3)bx(x,80+i,49+j*4,2,2,T[1]);bx(x,59,60,42,3,T[1]);lin(x,80,46,84,39,'#5A3A20',3)};
const acn=(x,X,Y,s=1)=>{dsc(x,X,Y+1,4*s,'#C98A3C',5*s);dsc(x,X-1,Y,2*s,'#F0C070',3*s);dsc(x,X,Y-3*s,5*s,'#6B4226',2.5*s);bx(x,X,Y-7*s,1,2,'#4A2C18')};
const oakLeaf=(x,X,Y,c,a)=>{const w=1+3*Math.abs(Math.cos(a));bx(x,X-w,Y-1,2*w,2,c);bx(x,X-w/2,Y-2,w,4,c);bx(x,X,Y+2,1,2,'#6B3A1C')};
ann({n:'N7D',name:'Stores For The Winter',when:'A backup has been saved',line:'Everything worth keeping goes in the old oak tree. There is room for one more. No, there is not.',cheer:3.6,keys:[.85,1.6,2.55,3.15,4.3,6.3],
 card:t=>({head:'BACKUP',lines:t<2.6?['Storing it all away…','One acorn at a time']:['Backup saved','Settings, notes and faces'],btn:['OK','Open Folder']}),
 pos:t=>[146,428,.55],spots:()=>[[48,350,.3],[46,496,.3],[232,500,.28]],
 art:(x,t)=>{st(x,'7d',x=>{grad(x,44,189,['#5A2C48','#B4553C','#E08A44','#F0B060']);dsc(x,30,124,13,'#FFD98A');dsc(x,30,124,10,'#FFE9B0');for(let i=0;i<160;i++){const a=150+6*Math.sin(i*.05)+3*Math.sin(i*.13),b=163+5*Math.sin(i*.04+2);bx(x,i,a,1,189-a,'#A34E30');bx(x,i,b,1,189-b,'#7A3A28');bx(x,i,176+2*Math.sin(i*.07),1,20,'#54331F')}
   for(let i=0;i<9;i++){const X=6+i*9,Y=150+6*Math.sin(X*.05);for(let j=0;j<9;j++)bx(x,X-j/2.4,Y-9+j,Math.max(1,j/1.2),1,'#C2652F')}
   plate4(x,120,189,[[-42,0],[-32,-14],[-29,-50],[-31,-96],[-34,-145],[34,-145],[31,-96],[29,-50],[33,-14],[42,0]],tone('#7A5030'));for(let i=0;i<90;i++){const X=92+rnd(i)*54,Y=96+rnd(i+40)*84;bx(x,X,Y,1,3+rnd(i+9)*6,i%2?'#5A3820':'#946440')}
   dsc(x,120,140,25,'#4A2C18',28);dsc(x,120,140,22,'#22120C',25);bx(x,99,158,43,2,'#8a5528');for(let i=0;i<90;i++)oakLeaf(x,rnd(i+7)*160,180+rnd(i+70)*8,['#E08A2E','#C2452A','#F0B84A'][i%3],i)});
  // the store fills up
  const T0=i=>1+i*.24,P=[[108,154],[117,154],[126,154],[134,152],[112,146],[122,146],[131,145],[117,138]];
  P.forEach(([X,Y],i)=>{const u=(t-T0(i))/.5;if(u<0||(i==7&&t>2.95))return;if(u>=1)acn(x,X,Y,1);else acn(x,mix(52,X,u),mix(168,Y,u)-34*Math.sin(Math.PI*u),1)});
  // one drops out again and lands on somebody's hat
  const v=(t-2.95)/.4;if(v>0){if(v<1)acn(x,mix(117,56,v),mix(138,136,v)-20*Math.sin(Math.PI*v));else{const w=(t-3.35)/.55;if(w<1)acn(x,mix(56,28,w),mix(136,180,w*w)-14*Math.sin(Math.PI*w)*(1-w*.4));else acn(x,28,180)}}
  // a pile still to go
  for(let i=0;i<8;i++)if(t<T0(i)+.05)acn(x,70+(i%4)*5-(i>3?-2:0),182-(i>3?6:0),.8);
  // the little door
  const d=K(t,[3.7,0],[4.15,1]);if(d>0){const w=R_(46*d);for(let j=-26;j<=26;j++){const q=Math.sqrt(1-j*j/27/27);const a=120-23*q,b=Math.min(120+23*q,97+w);if(b>a){bx(x,a,140+j,b-a,1,j%9==0?'#6B4226':'#B57A3E');bx(x,a,140+j,1,1,'#E3AE6A')}}if(d>=1){dsc(x,136,142,2,'#FFC740');for(const q of[-1,1])dsc(x,120+q*3,131,3.4,'#7A2B2B');for(let j=0;j<6;j++)bx(x,114+j,133+j,13-2*j,1,'#7A2B2B')}}
  for(let i=0;i<11;i++){const u=(t*.16+rnd(i+3))%1;oakLeaf(x,rnd(i)*160+9*Math.sin(t*1.6+i),96+u*92,['#E9A03A','#D2552E','#F4C65A'][i%3],t*3+i)}floorOff(x)},
 hat:oakHat,mateProp:oakHat,
 eyes:(e,t)=>{e.x+=14*win(t,1,3.3,.3);e.y-=4*Math.sin(Math.PI*clamp((t-1)/1.9*4%1))*win(t,1,2.9,.1);e.y+=K(t,[3.33,0],[3.42,9],[3.7,0]);e.open*=1-.75*win(t,3.32,3.55,.08);e.x-=12*win(t,3.4,3.75,.2);joyful(e,t,4.05,5,8)}});

// ======== N8: Security Posture finds something to fix
const warn=(a,b)=>t=>t<PR+.3?({head:'SECURITY CHECK',lines:['One thing needs fixing','The app has no PIN yet'],btn:['Fix It','Later'],alert:1}):({head:'SECURITY CHECK',lines:[a,b],btn:['OK']});
// N8B fantasy: a dragon in perfect armour, but for one scale
const knight=(x,t,c)=>{const T=tone('#A9B2C6'),C=own(c,'#E2483D');plate4(x,80,63,[[-22,0],[-20,-11],[-10,-19],[10,-19],[20,-11],[22,0]],T);for(const d of[-1,1])plate4(x,80+d*23,62,[[-3,0],[3,0],[3,20],[0,26],[-3,20]],T);bx(x,79,44,3,18,T[4]);bx(x,57,60,46,3,T[1]);for(let i=0;i<16;i++)bx(x,80+i,38-6*Math.sin(i/5)+Math.sin(t*5-i*.4)*i*.12,2,7-i*.25,i%4==3?bl(C,'#ffffff',.4):C)};
const GX=79,GY=136;
ann({n:'N8B',name:'One Loose Scale',when:'Security Posture finds something to fix',line:'A thousand scales of solid armour, and one missing. Best to point it out quietly. The owner is asleep.',keys:[.8,1.7,2.7,3.5,5.25,6.3],
 card:warn('Opening Security Posture','A plaster will do for now'),
 pos:t=>[K(t,[1.2,392],[2.3,318]),K(t,[1.2,336],[2.3,344]),.5],spots:()=>[[262,500,.28],[334,500,.28],[404,500,.28]],
 art:(x,t)=>{st(x,'8b',x=>{grad(x,44,189,['#1C1230','#33204A','#4A2C4A']);for(let i=0;i<12;i++){const X=i*14+4,h=8+rnd(i)*16;for(let j=0;j<h;j++)bx(x,X-(h-j)/5,96+j,Math.max(1,(h-j)/2.5),1,'#120A20')}for(let i=0;i<160;i++)bx(x,i,176+3*Math.sin(i*.08),1,14,'#A87410')});
  const br=1.5*Math.sin(t*1.7);x.save();x.translate(0,R_(br));
  st(x,'8bd',x=>{const inB=(X,Y)=>{const u=(X-98)/64,v=(Y-190)/88;return u*u+v*v<1};
   for(let Y=190;Y>=98;Y-=7){}for(let r=14;r>=0;r--){const Y=190-r*6.4;for(let i=-1;i<17;i++){const X=26+i*9.6+(r%2)*4.8;if(!inB(X,Y+1))continue;const k=clamp((X-40)/130+.1),c=bl(bl('#58C27A','#1E6E5C',k),'#0E3A3C',clamp((Y-120)/110));dsc(x,X,Y+1,6,bl(c,'#000000',.45),6);dsc(x,X,Y,5.4,c,5.4);bx(x,X-3,Y-3,3,1,bl(c,'#ffffff',.4))}}
   for(let i=0;i<9;i++){const a=Math.PI*(1.17+i*.085),X=98+Math.cos(a)*63,Y=190+Math.sin(a)*88;if(Y>97)for(let j=0;j<9;j++)bx(x,X-j/2.5,Y-7+j,Math.max(1,j/1.2),1,j<3?'#FFD98A':'#E08A44')}});
  // the gap
  const fix=t>PR+.12,p=.5+.5*Math.sin(t*4);dsc(x,GX,GY,8,'#0E3A3C',7);dsc(x,GX,GY,6,bl('#E88A92','#FFC2C2',p),5.5);dsc(x,GX-1,GY+1,2,'#C85A6A');if(t>1.9&&!fix){rng(x,GX,GY,11+2*p,'#FFC740',11+2*p,2)}
  if(fix){const k=at(t,PR+.12),q=mix(5,0,k);x.save();plate4(x,GX,GY-q,[[-13,2],[-10,7],[13,-2],[10,-7]],tone('#E9BE94'));bx(x,GX-4,GY-4-q,8,8,'#F8E4CC');for(const d of[[-9,3],[-7,0],[7,0],[9,-3]])bx(x,GX+d[0],GY+d[1]-q,1,1,'#A8744A');x.restore()}
  x.restore();
  // the head, chin on the gold
  const hy=R_(br*.5),T=tone('#48B070'),wake=win(t,2.75,3.75,.3);
  plate4(x,34,178+hy,[[-32,-1],[-32,-11],[-24,-17],[-10,-19],[-2,-28],[12,-30],[22,-20],[24,0]],T);for(const d of[0,8])plate4(x,36+d,151+hy,[[-2,0],[4,1],[13,-13],[8,-11]],tone('#F1DDB0'));bx(x,3,173+hy,34,1,T[0]);for(let i=0;i<4;i++)bx(x,8+i*7,174+hy,2,3,'#fff');dsc(x,7,167+hy,1.6,T[0]);
  if(wake>.15){dsc(x,32,161+hy,5,'#FFD34A',5*wake);bx(x,32+3*win(t,3,3.6,.2),161+hy-4*wake,2,8*wake,'#1A1016');bx(x,27,161+hy-5*wake-1,11,2,T[1])}else{bx(x,27,162+hy,10,2,T[0]);bx(x,26,161+hy,2,1,T[0])}
  for(let i=0;i<3;i++){const u=(t*.5+i/3)%1;dsc(x,7-3*Math.sin(u*5),163-u*30,(1+3*u)*(1-u*.7),bl('#B8A8C8','#4A3A5C',u))}
  st(x,'8bg',x=>{for(let i=0;i<190;i++){const X=rnd(i)*162,Y=189-rnd(i+99)*(6+5*Math.sin(X*.07+1));dsc(x,X,Y,2.4,i%5?'#D99A22':'#A87410',1.6);bx(x,X-1,Y-1,2,1,'#FFE39A')}gem(x,58,183,4,'#4C86EA');gem(x,150,182,4,'#EC4A6A');gem(x,82,186,3,'#9468EA')});
  for(let i=0;i<5;i++)if(Math.sin(t*2.4+i*2)>.85)cr(x,20+i*30,184-(i%2)*3,2,'#fff');floorOff(x)},
 hat:knight,mateProp:knight,
 eyes:(e,t)=>{e.x-=13*win(t,1.7,2.7,.4)+15*win(t,2.85,3.7,.2)+13*win(t,3.9,PR,.3);e.y+=6*win(t,1.7,2.7,.4)+8*win(t,2.85,3.7,.2)+6*win(t,3.9,PR,.3);e.open*=1+.16*win(t,2.85,3.7,.15);joyful(e,t,PR+.15,6.1,4)}});

// N8C video game: a pinball table with a hole down the middle
const BUMP=[[42,122,'#2FD0C8'],[118,122,'#EC4AA0'],[80,108,'#FFC740']],HITS=[[.55,151,186],[.95,150,100],[1.3,126,119],[1.7,50,119],[2.2,80,127],[2.65,111,118],[3.05,50,121],[3.55,80,127],[4.0,49,119],[4.45,111,119],[4.98,80,127],[5.35,80,119],[5.7,80,126],[6.5,80,126]];
const ball=t=>{let i=0;while(i<HITS.length-2&&t>HITS[i+1][0])i++;const[a,x0,y0]=HITS[i],[b,x1,y1]=HITS[i+1],u=clamp((t-a)/(b-a)),arc=i==0?0:i<2?3:10;return[mix(x0,x1,u),mix(y0,y1,i==3||i==6||i==9?u*u:u)-arc*Math.sin(Math.PI*u)*(i>10?0:1)]};
const keeper=(x,t,c)=>{const T=tone(own(c,'#EC6A2E'));plate4(x,80,62,[[-23,2],[-21,-10],[-12,-18],[12,-18],[21,-10],[23,2]],T);for(const d of[-9,0,9])bx(x,79+d,46,3,14,T[0]);for(const d of[-1,1]){dsc(x,80+d*24,72,5,T[1],8);dsc(x,80+d*24,72,3,T[3],6)}};
ann({n:'N8C',name:'Down The Middle',when:'Security Posture finds something to fix',line:'Bumpers, bells and a very big gap between the flippers. Somebody has to stand in it until you fix it.',keys:[.8,1.32,2.2,3.55,5.45,6.3],
 card:warn('Opening Security Posture','The gap has a post in it now'),
 pos:()=>[224,428,.5],spots:()=>[[56,404,.27],[388,404,.27],[56,500,.27]],
 art:(x,t)=>{st(x,'8c',x=>{grad(x,44,189,['#0D0F33','#1A1552','#2C1660']);for(let i=0;i<50;i++)bx(x,rnd(i)*160,96+rnd(i+60)*90,1,1,i%3?'#5A4AA8':'#9FB4FF');for(const r of[58,48,38])rng(x,80,196,r,r==48?'#3D2A8C':'#4A2C94',r*1.1,1);
   for(let i=0;i<5;i++)for(const d of[-1,1]){bx(x,80+d*(22+i*6)-1,163-i*7,3,3,'#F0A030');bx(x,80+d*(22+i*6),163-i*7,1,1,'#FFF1B8')}
   for(const X of[0,155]){bx(x,X,44,5,145,'#6A4AD0');bx(x,X+1,44,1,145,'#B9A3FF');bx(x,X+4,44,1,145,'#2C1A6A')}bx(x,143,110,2,79,'#8E93A8');bx(x,143,110,1,79,'#E6E9F2');
   plate4(x,5,189,[[0,0],[0,-32],[30,-12],[30,0]],tone('#4A35B0'));plate4(x,143,189,[[0,0],[0,-32],[-24,-12],[-24,0]],tone('#4A35B0'))});
  // the gap: hazard stripes until it is fixed
  const fx=t>PR+.3,gl=.5+.5*Math.sin(t*5);for(let i=0;i<26;i++)for(let j=0;j<4;j++)bx(x,67+i,185+j,1,1,fx?'#2E8B57':(i+j+R_(t*6))%8<4?bl('#B8324A','#FF5A6A',gl):'#1A1010');
  BUMP.forEach(([X,Y,c],i)=>{const h=Math.max(0,...HITS.map(([a,q,w])=>t>=a&&t<a+.3&&Math.hypot(q-X,w-Y)<18?1-(t-a)/.3:0)),r=(i==2?7:11)+2*h;dsc(x,X,Y+2,r+1,'#0A0824');dsc(x,X,Y,r,bl(c,'#000000',.45));dsc(x,X,Y-1,r-2,bl(c,'#ffffff',.55*h));dsc(x,X,Y-1,r-5,'#F4F5FA');dsc(x,X,Y-1,r-7,c);if(h>0)rng(x,X,Y,r+3+6*(1-h),c,0,1)});
  // flippers
  for(const d of[-1,1]){const k=[2.2,3.55,4.98].reduce((s,a)=>s+hill(t,a-.12,a+.28),0),a=.42-.85*k,X=80+d*42,Y=172,ex=X-d*25*Math.cos(a),ey=Y+25*Math.sin(a);lin(x,X,Y+1,ex,ey+1,'#7A1A30',7);lin(x,X,Y,ex,ey,'#EC4A5A',6);lin(x,X,Y-2,ex,ey-2,'#FFB0B0',1);dsc(x,X,Y,5,'#EC4A5A');dsc(x,X,Y,2,'#F4F5FA')}
  // the post
  const p=K(t,[PR+.2,0],[PR+.42,1]);if(p>0){const h=R_(16*p);bx(x,76,189-h,8,h,'#23a86a');bx(x,77,189-h,2,h,'#9BF0BE');bx(x,75,187-h,10,3,'#3DDC84')}
  const[X,Y]=ball(t);for(let i=4;i>0;i--){const q=ball(t-i*.03);dsc(x,q[0],q[1],4-i*.6,bl('#8E93C8','#2C1660',i/5))}dsc(x,X,Y,4.4,'#6E768C');dsc(x,X-.5,Y-.5,3.4,'#C6CBDA');bx(x,X-2,Y-3,2,2,'#fff');
  burst3(x,t,2.2,80,129,12,40,['#FFC740','#fff'],.4,20,1);burst3(x,t,3.55,80,129,12,40,['#FFC740','#fff'],.4,20,4);burst3(x,t,5.0,80,129,14,40,['#3DDC84','#fff'],.5,20,7);floorOff(x)},
 hat:keeper,mateProp:keeper,
 eyes:(e,t)=>{const[X,Y]=ball(t),w=win(t,.7,4.9,.3);let a=0,b=0,n=0;for(let i=-5;i<6;i++){const q=ball(t+i*.05);a+=q[0];b+=q[1];n++}e.x+=lc((a/n-80)/45,-1,1)*15*w;e.y+=lc((b/n-128)/40,-1,1)*5*w;for(const h of[2.2,3.55,4.98])e.y-=14*hill(t,h-.2,h+.3);e.open*=1-.3*hill(t,2.1,2.4)-.3*hill(t,3.45,3.75);joyful(e,t,PR+.2,6.2,5)}});

// N8D the job: every lock in the shop, and the key under the mat
const guard=(x,t,c)=>{const T=tone(own(c,'#2F4C9C'));plate4(x,80,63,[[-20,0],[-20,-8],[-24,-15],[-12,-21],[12,-21],[24,-15],[20,-8],[20,0]],T);bx(x,60,57,40,5,T[0]);plate4(x,80,66,[[-16,0],[-18,-4],[18,-4],[16,0]],['#0B0C10','#15171D','#23262F','#565B6C','#8E93A8']);dsc(x,80,51,4,'#FFC740');bx(x,79,48,2,5,'#A87410')};
const lock=(x,X,Y,k,c)=>{const y=Y-3*(1-k);rng(x,X,y-4,4,'#C6CBDA',5,2);bx(x,X-6,Y-2,12,10,bl(c,'#000000',.4));bx(x,X-6,Y-2,11,9,c);bx(x,X-6,Y-2,11,1,bl(c,'#ffffff',.6));bx(x,X-1,Y+1,2,4,'#1A1010')};
ann({n:'N8D',name:'Under The Mat',when:'Security Posture finds something to fix',line:'Padlocks, bolts and a chain. Nobody is getting through that door. Now, what is that under the mat?',keys:[.75,1.45,2.15,3.1,5.35,6.3],
 card:warn('Opening Security Posture','I will look after this key'),
 pos:t=>[86,K(t,[2.1,372],[2.7,410]),.52],spots:()=>[[396,340,.28],[396,414,.28],[396,490,.28]],
 art:(x,t)=>{st(x,'8d',x=>{for(let y=44;y<176;y++)for(let i=0;i<160;i++){const r=y/6|0,o=(r%2)*7,m=(y%6==0)||((i+o)%14==0),q=rnd(((i+o)/14|0)*13+r*7);bx(x,i,y,1,1,m?'#4A2A2A':bl(q<.5?'#8E4236':'#7C3830','#2A1428',clamp(Math.hypot(i-124,(y-104)*1.2)/170)))}
   grad(x,176,189,['#6E7488','#4A5064']);bx(x,0,176,160,1,'#A9B0C4');plate4(x,82,176,[[-32,0],[-32,-79],[32,-79],[32,0]],tone('#E4DCC8'));plate4(x,82,176,[[-27,0],[-27,-75],[27,-75],[27,0]],tone('#2A6E8E'));for(const y of[106,142])for(const X of[60,86]){bx(x,X,y,18,28,'#1C4E68');bx(x,X+1,y+1,17,27,'#337FA2');bx(x,X+17,y,1,28,'#5FB0D0')}dsc(x,60,140,2.4,'#FFC740');
   bx(x,121,98,2,6,'#23262F');plate4(x,122,116,[[-5,0],[-6,-10],[0,-14],[6,-10],[5,0]],tone('#FFC740'));
   plate4(x,24,186,[[-9,0],[-12,-14],[12,-14],[9,0]],tone('#B5603A'));for(let i=0;i<7;i++){const a=-2.6+i*.35;for(let j=0;j<17;j++)bx(x,24+Math.cos(a)*j*.8,172+Math.sin(a)*j+j*j*.02,3-j/8,3-j/8,i%2?'#3E8A56':'#58B070')}for(const[a,b]of[[14,158],[24,154],[35,159]]){dsc(x,a,b,3,'#EC6A8A');bx(x,a,b,1,1,'#FFC740')}});
  glowD2(x,122,110,26,'#FFD98A',.35);
  // the locks go on, one after another
  const B=(i)=>K(t,[.95+i*.2,0],[1.1+i*.2,1]);
  const ch=B(0);if(ch>0){for(let i=0;i<12*ch;i++){const X=57+i*4.6,Y=112+7*Math.sin(i/11*Math.PI);rng(x,X,Y,2.4,i%2?'#C6CBDA':'#8E93A8',1.8,1)}}
  [[1,124,56],[3,156,56]].forEach(([i,Y,X])=>{const k=B(i);if(k>0){bx(x,X+20,Y-3,12,7,'#4A4F62');bx(x,X+46-22*(1-k),Y-3,9,7,'#4A4F62');bx(x,X+22-20*(1-k),Y-1,30,3,'#D9DDE8');bx(x,X+22-20*(1-k),Y+1,30,1,'#8E93A8')}});
  [[2,99,139,'#FFC740'],[4,68,142,'#EC6A58'],[5,84,170,'#9468EA']].forEach(([i,X,Y,c])=>{const k=B(i);if(k>0)lock(x,X,Y-6*(1-k),k,c)});
  // the mat, and the key
  const L=K(t,[2.4,0],[2.8,1],[PR+.5,1],[PR+.75,0]),got=K(t,[PR+.1,0],[PR+.5,1]);bx(x,48,180,68,8,'#2C1C14');
  for(let i=0;i<68;i++){const lift=L*Math.max(0,(30-i)/30)**1.5*16;for(let j=0;j<7;j++)bx(x,48+i+lift*.4,180+j-lift,1,1,i<2||i>65||j<1||j>5?'#5A3A20':(i+j)%3?'#B07A40':'#8A5A2C')}
  t3(x,'HELLO',92,181,1,'#3A2010',null);
  if(L>.2){const X=mix(60,42,got),Y=mix(184,150,got)-6*Math.sin(Math.PI*got);rng(x,X-6,Y,4,'#FFC740',3.6,2);bx(x,X-2,Y-1,14,2,'#FFC740');bx(x,X-2,Y-1,14,1,'#FFF1B8');bx(x,X+7,Y+1,2,3,'#D9A32A');bx(x,X+11,Y+1,2,3,'#D9A32A');if(Math.sin(t*5)>.3)cr(x,X-8,Y-4,2,'#fff')}
  for(let i=0;i<4;i++)if(t>1.15+i*.2)burst3(x,t,1.12+i*.2,[84,100,100,70][i],[116,124,138,156][i],8,26,['#FFE39A','#fff'],.3,20,i);floorOff(x)},
 hat:guard,mateProp:guard,
 eyes:(e,t)=>{e.x+=12*win(t,.9,2.2,.3);for(let i=0;i<5;i++)e.y+=5*hill(t,.98+i*.2,1.16+i*.2);e.x+=8*win(t,2.45,PR,.3);e.y+=9*win(t,2.45,PR,.3);e.open*=1+.15*win(t,2.75,3.3,.15)-.4*win(t,3.5,PR-.2,.3);joyful(e,t,PR+.35,6.2,4)}});

// ======== N9: a voice routine has run
const steps=(a,b,c)=>t=>({head:'ROUTINE · POWER DOWN',lines:[t<c?'Running 3 steps…':'All 3 steps done',t<a?'Starting':t<b?'Saved your work':t<c?'Saved, closed':'Saved, closed, lights off'],btn:['OK','Run Again']});
// N9B action film: three boards, and the last one has its pride
const band=(x,t,c)=>{const C=own(c,'#E2483D');bx(x,59,62,42,6,C);bx(x,59,62,42,1,bl(C,'#ffffff',.5));bx(x,59,67,42,1,bl(C,'#000000',.4));dsc(x,80,64,3,'#F4F5FA');for(const q of[0,1])for(let i=0;i<15;i++)bx(x,101+i,64+q*4+Math.sin(t*7-i*.45+q)*(1+i*.18),2,3,q?bl(C,'#000000',.25):C)};
const board=(x,X,Y,u,i)=>{const T=tone('#D9A55A');if(u<=0){plate4(x,X,Y,[[-17,0],[17,0],[17,6],[-17,6]],T);for(let k=0;k<4;k++)bx(x,X-13+k*7,Y+2+(k%2),4,1,'#A8743A');return}const v=Math.min(u*3,1),d=v*8;for(const q of[-1,1]){const P=[[0,0],[17,0],[17,6],[2,6]].map(([a,b])=>{const an=v*.62;const px_=a-17,py_=b;return[q*(17+px_*Math.cos(an)+py_*Math.sin(an)*.3),py_-px_*Math.sin(an)+0]});plate4(x,X,Y,P,T)}};
ann({n:'N9B',name:'Three Boards',when:'A voice routine has run',line:'One chop for each step. The third board does not so much as creak. Then a petal lands on it.',cheer:3.05,keys:[.85,1.3,1.97,2.55,3.6,6.3],
 card:steps(1.35,1.95,2.97),
 pos:t=>[K(t,[.9,112],[1.4,112],[1.88,224],[1.98,224],[2.42,336],[3.1,336],[3.7,300]),374,.52],spots:()=>[[50,502,.27],[168,504,.27],[280,504,.27]],
 art:(x,t)=>{st(x,'9b',x=>{grad(x,44,172,['#4A1C22','#6E2A26','#8A3A28']);for(let s=0;s<4;s++){const X=4+s*39;bx(x,X-2,44,39,124,'#2A1410');for(let i=0;i<2;i++)for(let j=0;j<6;j++){bx(x,X+1+i*17,62+j*18-8,15,16,s==1||s==2?'#D0683A':'#A84E34')}}dsc(x,80,132,25,'#F0A848');for(let i=0;i<2;i++)for(let s=1;s<3;s++){const X=4+s*39;bx(x,X-2,44,3,124,'#2A1410');bx(x,X+16,44,2,124,'#2A1410')}bx(x,80,44,3,124,'#2A1410');for(let j=0;j<7;j++)bx(x,0,52+j*18,160,2,'#2A1410');
   bx(x,0,166,160,4,'#1C0E0C');grad(x,170,189,['#8E8A4A','#5E6034']);for(let i=0;i<160;i+=40)bx(x,i,170,2,19,'#3C3E24');for(let j=172;j<189;j+=3)bx(x,0,j,160,1,'rgba(40,44,20,.25)');
   for(const X of[14,146]){bx(x,X,96,1,10,'#2A1410');dsc(x,X,114,7,'#E2483D',9);dsc(x,X-1,113,4,'#FFB07A',7);bx(x,X-4,104,8,2,'#1C0E0C');bx(x,X-4,122,8,2,'#1C0E0C')}});
  const H=[1.35,1.95,2.97];[40,80,120].forEach((X,i)=>{for(const d of[-15,15]){plate4(x,X+d,176,[[-5,0],[-5,-18],[5,-18],[5,0]],tone('#8E93A8'))}const sh=i==2&&t>2.45&&t<2.62?Math.sin(t*90):0;board(x,X+sh,152,t-H[i],i);if(t>H[i]){burst3(x,t,H[i],X,153,22,46,['#F0C878','#A8743A','#fff'],.6,70,i);const k=at(t,H[i]+.1);dsc(x,X,184,6*k,'#23a86a',4*k);if(k>=1)tick(x,X-1,184,'#fff',.7)}});
  if(t>2.45&&t<2.8)for(let i=0;i<3;i++){const u=(t-2.45)/.35;rng(x,120,150,8+u*14+i*3,'#FFE39A',4+u*7+i,1)}
  // the petal takes its time
  const pt=(u,s)=>[120+16*Math.sin(u*7+1)*(1-u),mix(60,150,u)];const u=clamp((t-.6)/2.35),[X,Y]=t<2.97?pt(u):[120+(t-2.97)*16,150+30*(t-2.97)];if(t<4)oakLeaf(x,X,Math.min(182,Y),'#FFB7D0',t*4);for(let i=0;i<6;i++){const q=(t*.13+rnd(i+20))%1;oakLeaf(x,8+rnd(i)*90+8*Math.sin(t+i),96+q*90,'#F08AAE',t*3+i)}floorOff(x)},
 hat:band,mateProp:band,
 eyes:(e,t)=>{for(const h of[1.35,1.95,2.45]){e.y+=K(t,[h-.35,0],[h-.13,-14],[h,20],[h+.24,0]);e.open*=1-.4*hill(t,h-.12,h+.2)}e.x+=2.5*Math.sin((t-2.5)*34)*win(t,2.5,2.7,.05);e.y+=8*win(t,2.75,3,.15);e.open*=1+.15*win(t,2.98,3.1,.1);joyful(e,t,3.25,5,9)}});

// N9C video game: notes roll in along three lines, and the last one is a long one
const LY=[112,134,156],LC=['#2FD0C8','#FFC740','#EC4AA0'],NT=[[1.3,0],[1.9,2],[2.45,1]];
const note=(x,X,Y,c,r=6)=>{dsc(x,X,Y+1,r+1,'#0A0618');dsc(x,X,Y,r,bl(c,'#000000',.3));dsc(x,X,Y-1,r-1.4,c);bx(x,X-2,Y-r+2,3,1,'#fff')};
ann({n:'N9C',name:'Full Combo',when:'A voice routine has run',line:'One note for each step, right on the beat. The last one is a long one, so hold on.',cheer:3,keys:[.85,1.35,1.95,2.7,3.2,6.3],
 card:steps(1.32,1.92,2.97),
 pos:t=>[84,K(t,[.9,314],[1.4,314],[1.85,437],[2,437],[2.4,375],[5,375]),.5],spots:()=>[[196,502,.26],[290,502,.26],[384,502,.26]],
 art:(x,t)=>{st(x,'9c',x=>{grad(x,44,189,['#12082E','#2A1056','#4A1468']);for(let i=0;i<40;i++)bx(x,rnd(i)*160,96+rnd(i+50)*70,1,1,'#8A6AD0');LY.forEach((y,i)=>{bx(x,0,y-9,160,18,'#170A38');bx(x,0,y-9,160,1,bl(LC[i],'#170A38',.45));bx(x,0,y+8,160,1,bl(LC[i],'#170A38',.7));bx(x,0,y,160,1,'#3A2470')})});
  const bt=t/.6*Math.PI,pul=Math.abs(Math.cos(bt));for(let i=0;i<27;i++){const h=3+R_(17*Math.abs(Math.sin(i*1.7+R_(t*7)*.9))*(.45+.55*pul));bx(x,i*6,189-h,5,h,bl('#6A3AD0','#EC4AA0',i/27));bx(x,i*6,189-h,5,1,'#FFD0F0')}
  // beat lines
  for(let i=0;i<7;i++){const X=46+((i*30-t*50)%180+180)%180;bx(x,X,103,1,62,'#2E1A60')}
  LY.forEach((y,i)=>{const h=Math.max(0,...NT.map(([a,l])=>l==i&&t>a?(l==1?(t<2.97?1:1-(t-2.97)/.5):1-(t-a)/.5):0));rng(x,50,y,8,bl(LC[i],'#ffffff',.6*h),8,2);if(h>0)glowD2(x,50,y,17,LC[i],.8*h)});
  const V=50;NT.forEach(([a,l])=>{const X=50+(a-t)*V,c=LC[l];if(l==1){const X2=50+(2.97-t)*V+24*(1-clamp((t-a)/.52)),s=Math.max(50,X);if(t<2.97){bx(x,s,LY[1]-3,X2-s,7,bl(c,'#000000',.35));bx(x,s,LY[1]-2,X2-s,4,c);bx(x,s,LY[1]-2,X2-s,1,'#FFF1B8');note(x,s,LY[1],c);note(x,X2,LY[1],c,4);if(t>a)for(let i=0;i<5;i++){const q=(t*3+i/5)%1;bx(x,50+q*14*Math.cos(i*2.4),LY[1]+q*13*Math.sin(i*2.4),2,2,i%2?'#fff':c)}}}else if(t<a)note(x,X,LY[l],c);burst3(x,t,l==1?2.97:a,50,LY[l],l==1?46:22,l==1?80:55,[c,'#fff','#FFD0F0'],l==1?1:.6,30,l)});
  for(let i=0;i<7;i++){const a=3.6+i*.6,l=[2,0,1,0,2,1,0][i],X=50+(a-t)*V;if(X>50&&X<170&&t>2)note(x,X,LY[l],bl(LC[l],'#170A38',.35),3)}
  // the count
  const n=t<1.3?0:t<1.9?1:t<2.97?2:3;if(n){const a=[0,1.3,1.9,2.97][n],p=n==3?4:3,j=5*hill(t,a,a+.25);t3(x,'X'+n,n==3?112:128,(n==3?123:126)-j,p,n==3?'#FFC740':'#fff')}floorOff(x)},
 hat:phones('#EC4AA0'),mateProp:phones('#EC4AA0'),
 eyes:(e,t)=>{e.x+=10*win(t,.8,2.4,.3)*.6;for(const h of[1.3,1.9])e.x+=11*hill(t,h-.15,h+.2);const w=win(t,2.45,2.9,.12);e.x+=10*w+1.6*Math.sin(t*38)*w;e.open*=1-.45*w;e.y+=3*Math.sin(t/.6*TAU)*win(t,3.4,5,.3);joyful(e,t,3.02,5,9)}});

// N9D the job: say it once, and the valley passes it on
const alp=(x,t,c)=>{const T=tone(own(c,'#3E8A56'));plate4(x,80,63,[[-25,1],[-15,-4],[-12,-17],[-3,-21],[5,-17],[12,-19],[15,-4],[25,1]],T);bx(x,66,56,28,3,'#5A2C18');for(let i=0;i<13;i++)bx(x,92+i*.5+Math.sin(t*3)*i*.08,56-i*1.6,3,2,i%3?'#F4F5FA':'#E2483D')};
const goat=(x,X,Y,h,d=-1)=>{bx(x,X-6,Y-8,13,7,'#EDE6DA');bx(x,X-6,Y-3,13,2,'#C2B6A6');for(const q of[-5,-2,3,6])bx(x,X+q,Y-2,1,3,'#8A7C70');const hx=X+d*8,hy=Y-12-h;bx(x,hx-3,hy,6,6,'#EDE6DA');bx(x,hx+d*3-(d<0?1:0),hy+3,2,3,'#D8CABA');bx(x,hx+d,hy+2,1,1,'#1A1016');bx(x,hx-d*1,hy-4,1,4,'#B08A5A');bx(x,hx-d*3,hy-5,1,5,'#B08A5A');bx(x,hx,hy+6,1,3,'#C2B6A6');if(h>1)bx(x,hx+d*3-1,hy+5,2,2,'#7A2B2B');bx(x,X-d*7,Y-9,2,2,'#EDE6DA')};
const EC=[[62,140,1.35],[100,128,1.95],[142,142,2.6]];
ann({n:'N9D',name:'Echo Valley',when:'A voice routine has run',line:'Say it once and the mountain goats pass it on. Every hut puts its light out. More or less word for word.',cheer:2.9,keys:[1,1.6,2.2,2.9,4.3,6.3],
 card:steps(1.45,2.05,2.7),
 pos:t=>[62,414,.5],spots:()=>[[150,502,.28],[236,506,.28],[322,506,.28]],
 art:(x,t)=>{const dk=(K(t,[1.4,0],[1.7,1])+K(t,[2,0],[2.3,1])+K(t,[2.65,0],[2.95,1]))/3;
  st(x,'9d',x=>{grad(x,44,189,['#2A2A62','#6A4488','#C86A84','#F0A070']);const pk=(X,Y,w,c,s)=>{for(let j=0;j<100;j++){const q=j*w+1.2*Math.sin(j*.9)+Math.sin(j*2.3);for(let i=-q;i<q;i++){const L=i<Math.sin(j*.5)*3,sn=j<s+4*Math.sin(i*.9);bx(x,X+i,Y+j,1,1,sn?(L?'#F4F0FA':'#B8A8D0'):L?bl(c,'#ffffff',.12):bl(c,'#000000',.25))}}};pk(30,104,.8,'#7A5A9A',9);pk(118,98,.75,'#7A5A9A',9);pk(76,106,.9,'#6A4C8C',8);
   const hill_=(X,Y,w,c)=>{for(let i=-w;i<w;i++){const h=Y+Math.pow(Math.abs(i)/w,2)*50;bx(x,X+i,h,1,189-h,c);bx(x,X+i,h,1,2,bl(c,'#ffffff',.25))}};hill_(100,128,40,'#4C5A84');hill_(62,140,34,'#3E5A72');hill_(146,142,36,'#36506A');});
  if(dk>0){x.save();x.globalAlpha=.5*dk;x.fillStyle='#0A0E30';x.fillRect(0,44,160,145);x.restore();for(let i=0;i<26;i++)if(rnd(i)<dk)bx(x,rnd(i+5)*160,96+rnd(i+80)*24,1,1,Math.sin(t*3+i)>.6?'#fff':'#B9C4FF');dsc(x,150,103,5*dk,'#FFF1B8');}
  // huts and goats
  EC.forEach(([X,Y,a],i)=>{const hx=X+[8,6,-8][i],hy=Y+[16,18,16][i],on=t<a+.15;plate4(x,hx,hy,[[-7,0],[-7,-8],[7,-8],[7,0]],tone('#6B4226'));plate4(x,hx,hy-7,[[-10,0],[0,-7],[10,0]],tone('#A8503A'));bx(x,hx-3,hy-6,6,4,on?'#FFD34A':'#1C1830');bx(x,hx,hy-6,1,4,'#4A2C18');if(on)glowD2(x,hx,hy-4,12,'#FFC740',.45);
   goat(x,X,Y+1,3*hill(t,a,a+.3)+3*hill(t,a+.25,a+.5)+2*hill(t,4,4.3),-1)});
  // the shout runs across the valley
  const wv=(a,X0,Y0,n)=>{for(let i=0;i<n;i++){const u=(t-a-i*.12)/.7;if(u>0&&u<1)for(let q=-.75;q<.75;q+=.03){const r=6+52*u;bx(x,X0+Math.cos(q-.25)*r,Y0+Math.sin(q-.25)*r,1,1,bl('#FFF1B8','#6A4488',u))}}};wv(1,36,146,4);wv(1.5,64,132,2);wv(2.1,102,120,2);
  // the near bank
  st(x,'9dn',x=>{for(let i=0;i<160;i++){const h=i<44?158+Math.pow(i/44,3)*17:175+1.5*Math.sin(i*.15);bx(x,i,h,1,189-h,'#1F3A34');bx(x,i,h,1,2,'#4A8A5C');if(i%5==0)bx(x,i,h-2,1,2,'#4A8A5C')}for(let i=0;i<14;i++){const X=50+rnd(i)*108,Y=179+rnd(i+30)*8;bx(x,X,Y,2,2,['#F4F5FA','#FFC740','#EC6A8A'][i%3])}});floorOff(x)},
 top:t=>{const w=(a,b)=>Math.min(clamp((t-a)/.15),1-clamp((t-b)/.2));say('Power down!',82,352,w(.95,1.85));say('Power down!',174,322,w(1.4,2.3));say('Our town!',280,290,w(2,2.95));say('Brown!',378,330,w(2.65,3.7));say('Night night.',280,290,w(4,5.2))},
 hat:alp,mateProp:alp,
 eyes:(e,t)=>{e.x+=9*win(t,.8,4.9,.3);e.y-=7*hill(t,.85,1.2)+3*win(t,1.3,3,.3);e.open*=1-.3*hill(t,.9,1.25);e.open*=1-.45*win(t,3,3.7,.15);joyful(e,t,4.05,5.1,7)}});

// ======== N10: the internet drops, then comes back
const net=(a,b,c='The cloud AI can’t be reached')=>t=>t<2.95?({head:'NO INTERNET',lines:[c,'Local commands still work'],btn:['OK'],alert:1}):({head:'BACK ONLINE',lines:[a,b||'Claude is ready again'],btn:['Great']});
// N10B sci-fi: a dish on a far moon, and percussive maintenance
const bowl=(x,t,c)=>{const C=own(c,'#EC8A3A');for(let i=0;i<150;i++){const a=i/150*TAU,X=80+Math.cos(a)*33,Y=79+Math.sin(a)*28;bx(x,X-1,Y-1,3,3,'#8E9BB8');bx(x,X-1,Y-1,2,2,'#DCE6F6')}for(let i=0;i<22;i++){const a=3.5+i*.045;bx(x,80+Math.cos(a)*28,79+Math.sin(a)*23,2,2,'#fff')}plate4(x,80,103,[[-24,0],[24,0],[20,8],[-20,8]],tone(C));for(const d of[-1,1]){dsc(x,80+d*34,80,3,C,6)}lin(x,101,56,106,43,'#8E9BB8',2);dsc(x,106,42,3,Math.sin(t*5)>0?C:bl(C,'#ffffff',.4))};
const HB=2.3;
ann({n:'N10B',name:'Give It A Wallop',when:'The internet drops, then comes back',line:'The dish on the moon has drooped. A polite tap does nothing. There is another way, and it is not in the manual.',cheer:3,keys:[.85,1.4,2.32,2.6,3.6,6.3],
 card:net('That did it'),
 pos:t=>[K(t,[.9,196],[1.7,196],[2.1,140],[HB,228],[2.9,160]),K(t,[1.7,418],[2.1,424],[HB,404],[2.8,438]),.5],spots:()=>[[44,498,.27],[250,504,.26],[410,498,.27]],
 art:(x,t)=>{st(x,'10b',x=>{grad(x,44,170,['#05060F','#0A0E22','#1A1A3C']);for(let i=0;i<90;i++)bx(x,rnd(i)*160,46+rnd(i+44)*112,1,1,i%6?'#6E7AA8':'#fff');for(let i=0;i<160;i++){const a=158+5*Math.sin(i*.06)+2*Math.sin(i*.19);bx(x,i,a,1,40,'#4A4C68')}for(let i=0;i<160;i++){const h=169+2*Math.sin(i*.05+1);for(let y=R_(h);y<189;y++)bx(x,i,y,1,1,bl('#A6A8BC','#5C5E78',(y-h)/20+((i+y)%2)*.08));bx(x,i,h,1,1,'#DCDDE8')}for(const[X,Y,r]of[[20,178,9],[78,183,12],[142,184,9],[58,173,5]]){dsc(x,X,Y,r,'#6C6E88',r*.3);dsc(x,X,Y+1,r-1,'#84869E',r*.22)}
   const R=15;dsc(x,24,116,R+1,'#0E2C44');for(let j=-R;j<=R;j++)for(let i=-R;i<=R;i++)if(i*i+j*j<R*R){const q=Math.sin(i*.5+3)+Math.sin(j*.45+i*.2),sh=i+j>7;bx(x,24+i,116+j,1,1,sh?(q>.7?'#1E5A48':'#1A3C6E'):q>.7?'#4CB878':'#3C82D0')}});
  // the dish
  const ok=t>2.88,s=HB,a=K(t,[.3,-.9],[.75,2.1],[s,2.1],[2.88,-1.05-TAU])+(t>1.3&&t<1.75?.05*Math.sin(t*40):0)+(ok?.12*Math.exp(-(t-2.88)*5)*Math.sin((t-2.88)*30):0),X=118,Y=142;
  plate4(x,X,176,[[-4,-34],[4,-34],[12,0],[-12,0]],tone('#7D8AA0'));for(let j=0;j<3;j++)lin(x,X-5-j*2,152+j*8,X+5+j*2,158+j*8,'#3E4760');bx(x,X-15,175,30,4,'#5A6480');bx(x,X-3,163,6,4,ok?'#3DDC84':(t*1.5%1)<.5?'#FF5A4A':'#5A1A1A');
  const ca=Math.cos(a),sa=Math.sin(a),Rt=(p,q)=>[p*ca-q*sa,p*sa+q*ca];const P=[];for(let i=0;i<=12;i++){const u=Math.PI*i/12;P.push(Rt(Math.cos(u)*27,Math.sin(u)*13-4))}
  // a = 0 points straight up; the feed stands on three legs
  plate4(x,X,Y,P,tone('#D9DEEA'));for(let i=-26;i<=26;i++){const[p,q]=Rt(i,-4-2.5*Math.sqrt(1-i*i/27/27)),[u,v]=Rt(i,-4+2.5*Math.sqrt(1-i*i/27/27));lin(x,X+p,Y+q,X+u,Y+v,'#8A93AC',1);bx(x,X+p,Y+q,1,1,'#fff')}for(const i of[-20,0,20]){const[p,q]=Rt(i,-4),[u,v]=Rt(0,-23);lin(x,X+p,Y+q,X+u,Y+v,'#C6CBDA')}{const[u,v]=Rt(0,-23);dsc(x,X+u,Y+v,3,ok?'#3DDC84':'#EC6A58')}dsc(x,X,Y,5,'#5A6480');
  // taps, a bolt that falls off, and the wallop
  const B=(t-1.75)/.55;if(B>0)bx(x,X-10-6*Math.min(B,1.4),B<1.4?150+26*B*B-14*B:181,3,3,'#FFC740');burst3(x,t,1.32,98,146,6,24,['#fff','#C6CBDA'],.3,10,3);burst3(x,t,1.6,98,146,6,24,['#fff','#C6CBDA'],.3,10,4);
  burst3(x,t,HB,96,146,36,75,['#FFC740','#fff','#EC6A58'],.6,20,8);if(t>HB&&t<2.9)for(let i=0;i<2;i++)rng(x,X,Y,30+3*i,'#5A6480',30+3*i,1);
  if(t>HB+.05&&t<3.2)for(let i=0;i<14;i++){const u=(t-HB-.05)/.8;if(u<1)dsc(x,X+(rnd(i)-.5)*70*u,177-10*u*rnd(i+4),3*(1-u),'#C2C4D4')}
  // signals both ways
  if(ok)for(let i=0;i<5;i++){const u=((t-2.9)*.7+i/5)%1,X0=94,Y0=124,X1=42,Y1=112,q=t-2.9>u*.9?1:0;if(q){const p=mix(X0,X1,u),r=mix(Y0,Y1,u);for(let b=-.8;b<.8;b+=.12)bx(x,p-Math.cos(b)*7+7,r+Math.sin(b)*(5+4*u),2,1,i%2?'#3DDC84':'#9BF0BE')}}floorOff(x)},
 hat:bowl,mateProp:bowl,
 eyes:(e,t)=>{e.x+=9*win(t,.9,2,.3);for(const h of[1.32,1.6])e.x+=7*hill(t,h-.12,h+.12);e.open*=1-.4*win(t,1.75,2.2,.15);e.y-=7*win(t,2.45,2.85,.15);e.x-=12*win(t,3.6,4.9,.4);joyful(e,t,3.0,4.9,9)}});

// N10C video game: the arcade counts down, and there is one coin in the world
const bcap=(x,t,c)=>{const T=tone(own(c,'#4C86EA'));plate4(x,80,63,[[-20,0],[-19,-9],[-11,-17],[11,-17],[19,-9],[20,0]],T);plate4(x,80,64,[[-19,0],[-35,3],[-34,-2],[-19,-5]],T);bx(x,78,44,4,2,T[1]);plate4(x,86,62,[[-7,0],[-5,-5],[5,-5],[7,0]],['#171326','#171326','#171326','#171326','#171326'])};
const CT=[[1.5,22,196],[1.85,30,172],[2.1,44,184],[2.4,72,184],[2.86,103,170]],coinAt=t=>{let i=0;while(i<CT.length-2&&t>CT[i+1][0])i++;const[a,p,q]=CT[i],[b,r,s]=CT[i+1],u=clamp((t-a)/(b-a));return[mix(p,r,u),mix(q,s,u)-[0,3,0,16][i]*Math.sin(Math.PI*u)]};
ann({n:'N10C',name:'One More Coin',when:'The internet drops, then comes back',line:'Game over? The machine counts down, every pocket is empty, and then something rolls out of the text box.',cheer:3,keys:[.85,1.45,2.05,2.65,3.3,6.3],
 card:net('Player one is back in'),
 pos:t=>[K(t,[2.2,134],[2.9,150]),K(t,[2.2,404],[2.9,396]),.52],spots:()=>[[44,312,.27],[44,498,.27],[206,504,.27]],
 art:(x,t)=>{const ok=t>2.92;st(x,'10c',x=>{grad(x,44,170,['#130A28','#22103E','#341450']);for(let j=0;j<4;j++)bx(x,0,100+j*2,160,1,j%2?'#4A1C6A':'#EC4AA0');for(const X of[4,30,56]){plate4(x,X,172,[[0,0],[0,-48],[4,-56],[18,-56],[22,-48],[22,0]],['#0C0618','#150A28','#1E1038','#2A1850','#3A2468']);bx(x,X+4,125,14,14,'#2E4A78');bx(x,X+4,125,14,1,'#5A86C0');bx(x,X+3,144,16,3,'#3A2468')}
    grad(x,170,189,['#2A1450','#1A0C36']);for(let i=0;i<46;i++){const X=rnd(i)*160,Y=172+rnd(i+20)*16;bx(x,X,Y,3,1,['#2FD0C8','#EC4AA0','#FFC740'][i%3]);if(i%2)bx(x,X+1,Y-1,1,3,['#2FD0C8','#EC4AA0','#FFC740'][i%3])}
    plate4(x,86,186,[[0,0],[0,-32],[-3,-40],[3,-48],[3,-78],[0,-90],[62,-90],[59,-78],[59,-48],[65,-40],[62,-32],[62,0]],tone('#C2304A'));bx(x,92,109,50,34,'#0A0A12');plate4(x,86,147,[[-3,0],[2,-5],[60,-5],[65,0],[65,5],[-3,5]],tone('#3A3F52'));lin(x,98,147,96,139,'#C6CBDA',2);dsc(x,96,138,3,'#EC4A5A');for(const[X,c]of[[116,'#FFC740'],[125,'#2FD0C8'],[134,'#EC4AA0']]){dsc(x,X,147,3,c,2);bx(x,X-1,146,2,1,'#fff')}
    bx(x,94,158,18,22,'#4A1220');bx(x,95,159,16,20,'#8E2238');bx(x,101,166,4,8,'#0A0A12');bx(x,101,166,4,1,'#FFC740');for(let i=0;i<4;i++)bx(x,120,164+i*4,20,1,'#7A1A30')});
  // the marquee lights
  bx(x,90,98,54,8,ok?'#FFC740':'#5A3A20');for(let i=0;i<9;i++)bx(x,92+i*6,100,3,3,ok?((i+(t*4|0))%2?'#fff':'#EC4A5A'):'#8A5A30');
  const n=Math.max(1,6-Math.floor((t-.55)/.45));
  if(!ok){bx(x,94,111,46,30,'#160E34');t3(x,'CONTINUE?',117,113,1,'#fff',null);t3(x,String(n),117,121,3+(n<2?1:0),n<3?'#FF6A5A':'#FFC740',null)}
  else{bx(x,94,111,46,30,'#0E3A4C');for(let i=0;i<46;i++){const h=5+R_(3*Math.sin((i+t*24)*.17));bx(x,94+i,141-h,1,h,i%4?'#2E8B57':'#3DDC84')}const h=Math.abs(Math.sin(t*5))*7;mini(x,117,133-h*.5,'#fff',1,1,.7);for(let i=0;i<3;i++){const X=94+((i*17-t*24)%46+46)%46;if(Math.abs(X-117)>13)dsc(x,Math.min(137,X+1),119,1.6,'#FFC740',2.4)}t3(x,'GO!',117,113,2,'#fff',null)}
  for(let j=112;j<141;j+=3)bx(x,94,j,46,1,'rgba(0,0,0,.22)');lin(x,96,118,101,112,'rgba(255,255,255,.35)');
  // pockets out: a moth, a button
  if(t>.95&&t<2.4){const u=(t-.95)/1.45;for(const q of[0,1]){const X=54+18*Math.sin(u*7+q*2)+q*8,Y=128-26*u+q*7;if(!q){const f=Math.sin(t*26)>0?3:1;bx(x,X-f,Y-1,f,3,'#D9CDB8');bx(x,X+1,Y-1,f,3,'#D9CDB8');bx(x,X,Y-1,1,4,'#8A7C70')}}}
  if(t>1.5&&t<2.88){const[X,Y]=coinAt(t),w=Y<180?2.5+2*Math.abs(Math.cos(t*13)):4.5;dsc(x,X,Y,w+.6,'#A87410',5);dsc(x,X,Y-.5,w-.6,'#FFC740',4);bx(x,X-1,Y-3,1,3,'#FFF1B8')}
  burst3(x,t,2.88,103,168,24,40,['#FFC740','#fff'],.5,30,2);burst3(x,t,2.98,117,120,44,70,['#FFC740','#3DDC84','#EC4AA0','#2FD0C8'],.7,45,6);
  floorOff(x)},
 hat:bcap,mateProp:bcap,
 eyes:(e,t)=>{e.x+=13*win(t,.6,1,.2)-11*win(t,1.1,1.6,.2);e.y+=6*win(t,1.1,1.6,.2)+9*win(t,1.75,2.4,.25);e.x+=14*win(t,2.25,2.9,.35);e.open*=1+.16*win(t,1.7,2.8,.15);e.x+=11*win(t,3.05,4.9,.3);joyful(e,t,3,4.9,10)}});

// N10D the job: the web is down, so call the spider
const WX=98,WY=143,SP=11,RG=[9,17,26,35,44],wa=i=>-Math.PI/2+i/SP*TAU,spR=i=>[46,48,56,58,52,46,46,52,60,58,48][i%SP];
const wpt=(i,r)=>[WX+Math.cos(wa(i))*r*1.12,WY+Math.sin(wa(i))*r*.98];
const spider=(x,t,c)=>{const C=own(c,'#5B3A86'),D=bl(C,'#000000',.35);for(const d of[-1,1])for(let i=0;i<4;i++){const y=70+i*7,w=2*Math.sin(t*9+i*1.7+d);lin(x,80+d*20,y,80+d*(36+w),y-10+i*5,D,3);lin(x,80+d*(36+w),y-10+i*5,80+d*(44+w),y+4+i*7,C,3)}for(let i=0;i<70;i++){const a=i/70*TAU;dsc(x,80+Math.cos(a)*25,80+Math.sin(a)*21,2.5,C)}plate4(x,80,62,[[-13,0],[-10,-9],[10,-9],[13,0]],tone('#FFC740'));bx(x,65,61,30,3,'#A87410')};
const bugHat=(x,t,c)=>{const T=tone(c);plate4(x,80,63,[[-20,0],[-18,-9],[-9,-16],[9,-16],[18,-9],[20,0]],T);bx(x,79,48,2,15,T[0]);for(const[a,b]of[[-11,-6],[-5,-12],[7,-11],[12,-5]])dsc(x,80+a,63+b,2,T[0]);for(const d of[-1,1]){lin(x,80+d*5,47,80+d*11,38+Math.sin(t*5+d),T[0],2);dsc(x,80+d*11,37+Math.sin(t*5+d),2,T[3])}};
const fixA=t=>K(t,[1.35,0],[2.85,1]);
const webAt=t=>{const a=-1.3+fixA(t)*TAU*1.12,k=win(t,1.2,2.8,.35);return[(WX+Math.cos(a)*27*k)*2.8,(WY+6+Math.sin(a)*17*k)*2.8,.44]};
ann({n:'N10D',name:'The Web Is Down',when:'The internet drops, then comes back',line:'One gust, one leaf, and the whole web is down. Luckily there is somebody with eight hands and a hard hat.',cheer:3,keys:[.95,1.4,1.95,2.5,4.3,6.3],
 card:net('All the threads are joined up'),
 pos:webAt,spots:()=>[[48,318,.28],[40,408,.28],[48,498,.28]],
 art:(x,t)=>{st(x,'10d',x=>{grad(x,44,189,['#0E2A24','#1C4A34','#2E6A3C']);for(let i=0;i<26;i++){const r=4+rnd(i)*9;glowD2(x,R_(rnd(i+3)*160),R_(96+rnd(i+33)*90),R_(r),i%3?'#6FBF6A':'#D9E88A',.5)}
   const br=(P,w)=>{for(let i=0;i<P.length-1;i++){lin(x,...P[i],...P[i+1],'#3A2418',w);lin(x,P[i][0],P[i][1]-1,P[i+1][0],P[i+1][1]-1,'#7A5030',Math.max(1,w-3))}};br([[34,189],[30,160],[34,130],[30,96],[36,44]],6);br([[31,99],[70,92],[120,94],[160,88]],5);br([[158,189],[154,150],[157,110],[153,90]],6);br([[32,174],[52,184],[90,187],[156,184]],4);
   for(let i=0;i<26;i++){const[X,Y]=i<9?[30+rnd(i)*8,98+i*10]:i<17?[152+rnd(i)*8,98+(i-9)*11]:[40+(i-17)*13,185];const c=i%2?'#4CA858':'#7ACB5A',d=X<80?1:-1;for(let j=0;j<9;j++)bx(x,X+d*j*(i<9?-1:1)*(i<9?1:1),Y-j*.4-1.8*Math.sin(j/8*Math.PI),1,1+3.6*Math.sin(j/8*Math.PI),j%3?c:'#A8E07A')}});
  const f=fixA(t),torn=t>1&&f<1,hd=t-1.0,W=(p,q,c)=>lin(x,p[0],p[1],q[0],q[1],c);
  const good=i=>t<1||(i==0?f>0:i/SP<=f),sw=.6*Math.sin(t*2),col=f>=1?'#F0F6FF':'#B9CCD6';
  for(let i=0;i<SP;i++){const kept=i==3||i==8||i==9;if(good(i)||kept)W([WX,WY],wpt(i,spR(i)),col);else{const[a,b]=wpt(i,spR(i)),L=Math.min(1,hd*3);for(let j=0;j<20*L;j++)bx(x,a+Math.sin(j*.25+t*3+i)*1.5,Math.min(186,b+j),1,1,'#8AA2A8')}
   if(good(i)&&(t<1||f>=1||(i+1)/SP<=f||i==SP-1&&f>=1))for(const r of RG){const A=wpt(i,r),B=wpt(i+1,r),m=[(A[0]+B[0])/2*.94+WX*.06,(A[1]+B[1])/2*.94+WY*.06];W(A,m,col);W(m,B,col)}}
  // dew, and messages running home along the threads
  if(f>=1){for(let i=0;i<SP;i++)for(const r of[17,35]){const[a,b]=wpt(i,r);bx(x,a,b,2,2,'#9fd4f2');if(Math.sin(t*3+i*2+r)>.88)cr(x,a,b,2,'#fff')}for(let i=0;i<8;i++){const u=((t-2.9)*.8+i/8)%1,s=(i*4)%SP,[a,b]=wpt(s,mix(spR(s),6,u));bx(x,a-1,b-1,3,3,'#3DDC84')}const u=(t-2.9)/.8;if(u<1)for(let i=0;i<90;i++){const q=i/90*TAU;bx(x,WX+Math.cos(q)*54*u,WY+Math.sin(q)*46*u,2,1,'#9BF0BE')}}
  const bk=win(t,1.05,PR+.2,.2),[bX,bY]=webAt(t);if(bk>.1)dsc(x,bX/2.8,bY/2.8,12*bk,'#2A1840',10.5*bk);
  // the leaf: through the web, and later back for a second go
  const big=(X,Y,a)=>{const P=[[-9,0],[-4,-5],[3,-5],[10,0],[3,5],[-4,5]].map(([p,q])=>[p*Math.cos(a)-q*Math.sin(a),p*Math.sin(a)+q*Math.cos(a)]);plate4(x,X,Y,P,tone('#E08A2E'));lin(x,X+P[0][0],Y+P[0][1],X+P[3][0],Y+P[3][1],'#8A4A1C')};
  if(t<1.5){const u=clamp((t-.5)/.9);big(mix(168,20,u),mix(112,176,u)+8*Math.sin(u*9),u*9)}
  if(t>3.7){const u=ease((t-3.7)/.75);big(mix(172,132,u),mix(108,124,u)+5*Math.sin(u*6)*(1-u),mix(4,.5,u))}
  if(t>.55&&t<1.5)for(let i=0;i<7;i++){const u=(t-.55-i*.05)/.6;if(u>0&&u<1)bx(x,150-u*130,104+i*11,14*(1-u),1,'#CFE8D8')}floorOff(x)},
 hat:spider,mateProp:bugHat,
 eyes:(e,t)=>{e.open*=1-.2*win(t,1.4,2.8,.2);joyful(e,t,3,3.6,7);e.x+=13*win(t,3.85,4.7,.25);e.y-=7*win(t,3.85,4.7,.25);e.open*=1-.4*win(t,4,4.6,.15);joyful(e,t,4.85,5.2,4)}});
}
