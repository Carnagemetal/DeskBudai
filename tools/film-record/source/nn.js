// ---- the first option of N1 to N10
{const{ann,win,lay,fade,cap,flag,PR,OUT,HC}=N;
// N1 Running Low: the bot's battery
const batt=t=>K(t,[0,.08],[1.4,.06],[PR,.12],[6.2,1]);
ann({n:'N1',name:'Pedal Power',when:'A bot’s battery is low',line:'A giant battery drops in nearly empty. The eyes pedal like mad to hold the charge until you plug it in.',
 card:t=>({head:'BATTERY LOW · KITCHEN BOT',lines:['10% left','Plug it in soon'],btn:['OK','Remind Me Later'],alert:1}),
 pos:t=>[150,452+3*Math.sin(t*14),.62],spots:()=>[[60,480,.36],[392,300,.34],[60,320,.34]],
 art:(x,t)=>{const b=batt(t),X=108,Y=112;plate4(x,X,Y,[[0,0],[40,0],[40,68],[0,68]],tone('#4A5268'));bx(x,X+13,Y-5,14,5,'#C6CBDA');bx(x,X+4,Y+4,32,60,'#0B0C10');const h=R_(56*b),c=b<.3?'#FF5A4A':'#3DDC84';bx(x,X+6,Y+62-h,28,h,c);if(t<PR&&(t*1.6%1)<.5)t3(x,'!',X+20,Y+26,3,'#FFC740');
  const a=t*9,CX=54,CYy=176;rng(x,CX,CYy,10,'#C6CBDA',10,2);for(const q of[0,3.14]){const px_=CX+Math.cos(a+q)*9,py_=CYy+Math.sin(a+q)*9;lin(x,CX,CYy,px_,py_,'#8E93A8',2);bx(x,px_-4,py_-1,8,3,'#FFC740')}lin(x,CX+10,CYy,X,Y+50,'#2B2E38',3);lin(x,CX+10,CYy-1,X,Y+49,'#565B6C')},
 hat:(x,t,c)=>{bx(x,62,60,36,6,c=='#F4F5FA'?'#E2483D':c);bx(x,62,60,36,1,'#fff')},
 eyes:(e,t)=>{e.open*=1-.3*win(t,1.2,4.6);joyful(e,t,PR+.2,6.2,6)}});

// N2 Strike: checks passed
ann({n:'N2',name:'Strike',when:'Your pull request’s checks pass',line:'Three pins, one for each check. One good roll down the chat and they all go flying.',cheer:2.6,keys:[.8,1.7,2.25,2.6,3.9,6.3],
 card:t=>({head:'GITHUB · PULL REQUEST 12',lines:t<2.3?['Checks running…','3 to go']:['All checks passed','Ready for you to merge'],btn:['Open It','Later']}),
 pos:t=>[K(t,[0,90],[4,90]),450,.55],spots:()=>[[64,330,.34],[384,330,.34],[224,322,.32]],
 art:(x,t)=>{for(let y=170;y<189;y++)bx(x,0,y,160,1,y%5==0?'#8a5528':'#B57A3E');bx(x,0,170,160,1,'#E3AE6A');
  const roll=clamp((t-1.6)/.65),bx_=mix(48,128,ease(roll*.9+roll*roll*.1)),u=t-2.25;
  [[122,0],[134,1],[146,2]].forEach(([X,i])=>{let dx=0,dy=0,a=0;if(u>0){const v=Math.min(u,1.3);dx=v*(10+22*i)-18*v*(i==0);dy=-v*(70-14*i)+v*v*62;a=v*(5+2*i)}x.save();x.translate(X+dx,160+Math.min(9,dy));x.rotate(a);dsc(x,0,-9,4,'#F4F5FA');bx(x,-2,-6,4,5,'#F4F5FA');dsc(x,0,3,6,'#F4F5FA',8);bx(x,-3,-5,6,2,'#E2483D');x.restore()});
  if(t<2.35){const R=9;dsc(x,bx_,161,R,'#4b2fd8');dsc(x,bx_-2,158,R-4,'#8f74ff');const a=roll*14;for(const q of[0,1.1,2.2])bx(x,bx_+Math.cos(a+q)*4,161+Math.sin(a+q)*4,2,2,'#14102a')}
  burst3(x,t,2.28,132,152,40,70,['#FFC740','#3DDC84','#fff'],.9,60,2);if(u>.3)t3(x,'STRIKE!',80,118,3,'#FFC740')},
 hat:(x,t,c)=>cap(x,c=='#F4F5FA'?'#4C86EA':c,8),
 eyes:(e,t)=>{e.x+=K(t,[.9,0],[1.45,-13],[1.65,15],[2,12],[2.6,0]);joyful(e,t,2.6,4.6,9)}});

// N3 Hush: focus time starts
ann({n:'N3',name:'Library Hush',when:'Focus time starts',line:'A green lamp clicks on, a shelf slides in and the chat is put away as books. Sssh, you are working.',
 card:t=>({head:'FOCUS TIME',lines:['25 minutes, starting now','Only alarms and meetings get through'],btn:['Start','Not Now']}),
 pos:()=>[260,440,.7],spots:()=>[[74,330,.34],[384,330,.34],[74,470,.36]],
 back:(x,t)=>{for(const y of[118,148]){bx(x,6,y+24,148,4,'#6b3f1d');bx(x,6,y+24,148,1,'#b07a40');let X=10;for(let i=0;X<146;i++){const w=5+(rnd(i+y)*5|0),h=16+(rnd(i*3+y)*7|0),c=['#7a2b3a','#2f4c9c','#2E8B7A','#A87410','#5b3a86'][i%5],s=K(t,[.5+i*.07,0],[.75+i*.07,1],[OUT,1],[OUT+.4,0]);if(s>0){bx(x,X,y+24-h*s,w,h*s,c);bx(x,X,y+24-h*s+3,w,1,'#E9B63A')}X+=w+1}}
  if(t>1.2&&t<OUT+.2){x.fillStyle='rgba(255,220,140,.13)';for(let j=0;j<34;j++)x.fillRect(46-j*.9|0,153+j,28+j*1.8|0,1)}},
 art:(x,t)=>{bx(x,28,184,40,5,'#3B3E49');bx(x,32,157,3,27,'#D9A32A');lin(x,33,158,56,147,'#D9A32A',3);plate4(x,60,152,[[-17,0],[-11,-12],[11,-12],[17,0]],tone(t>1.2?'#23a86a':'#1d5a44'));},
 hat:(x,t,c)=>{for(const d of[-1,1]){rng(x,80+d*13,77,10,'#E9B63A',10,1.5)}bx(x,77,75,6,2,'#E9B63A')},
 eyes:(e,t)=>{e.open*=K(t,[1.4,1],[1.8,.6],[4.6,.6],[5,1]);e.y+=3*win(t,1.6,4.6)}});

// N4 Ring The Bell: focus done
ann({n:'N4',name:'Ring The Bell',when:'A focus session ends',line:'A fairground high striker stands up in the chat. One swing and the puck flies to the bell. Well done.',cheer:2.3,keys:[.8,1.6,1.98,2.4,3.9,6.3],
 card:t=>({head:'FOCUS TIME OVER',lines:['25 minutes done','Stretch your legs'],btn:['5 Minute Break','Go Again']}),
 pos:()=>[196,462,.55],spots:()=>[[70,460,.34],[384,460,.34],[60,330,.32]],
 art:(x,t)=>{const X=128,hit=1.7,u=clamp((t-hit)/.55),Y=mix(178,100,ease(u));bx(x,X-6,96,12,88,'#B8324A');bx(x,X-1,96,2,88,'#2a0f18');for(let j=0;j<8;j++)bx(x,X-6,104+j*10,4,1,'#fff');plate4(x,X,188,[[-16,0],[-12,-6],[12,-6],[16,0]],tone('#A5683A'));
  const ring=t>2.25?Math.exp(-(t-2.25)*2)*Math.sin((t-2.25)*40):0;dsc(x,X+3*ring,89,9,'#A87410');dsc(x,X+3*ring-1,88,7,'#FFC740');bx(x,X+3*ring-10,95,20,2,'#A87410');bx(x,X-7,Y-4,14,5,'#C6CBDA');
  if(t>2.25){for(let i=0;i<3;i++){const v=(t-2.25-i*.2)/.9;if(v>0&&v<1)rng(x,X,89,10+28*v,'#FFE39A',10+28*v,1)}}burst3(x,t,2.3,X,90,46,75,['#FFC740','#8f74ff','#3DDC84','#fff'],1.2,55,5);
  const a=K(t,[.9,-.4],[1.45,-2.3],[1.7,.62],[2.2,.62],[2.8,-.2]);const hx=96,hy=170;lin(x,hx,hy,hx+Math.cos(a)*26,hy+Math.sin(a)*26,'#b07a40',3);dsc(x,hx+Math.cos(a)*28,hy+Math.sin(a)*28,7,'#5a1826');dsc(x,hx+Math.cos(a)*28-1,hy+Math.sin(a)*28-1,5,'#B8324A')},
 hat:(x,t,c)=>{const C=c=='#F4F5FA'?'#D9A32A':c;bx(x,62,57,36,5,C);plate4(x,80,58,[[-13,0],[-13,-11],[13,-11],[13,0]],tone('#E9E3C8'));bx(x,67,53,26,3,C)},
 eyes:(e,t)=>{e.roll+=K(t,[1,0],[1.45,-.18],[1.7,.16],[2.1,0]);e.y-=K(t,[1.7,0],[2,6],[2.3,0]);joyful(e,t,2.35,4.8,10)}});

// N5 Sand Timer: a deadline is due today
ann({n:'N5',name:'Running Sand',when:'A deadline is due today',line:'A great hourglass turns over in the chat. The eyes watch the last grains, then tip it back for more time.',keys:[.7,1.5,2.8,4.0,5.3,6.3],
 card:t=>({head:'DUE TODAY',lines:['Send the tax return','By 5 pm'],btn:['Done','Remind Me At 3'],alert:1}),
 pos:t=>[K(t,[0,340],[4,340]),450,.55],spots:()=>[[82,330,.32],[82,470,.36],[388,320,.32]],
 art:(x,t)=>{const X=66,Y=144,a=K(t,[.5,Math.PI],[1.2,0],[PR+.25,0],[PR+.85,Math.PI]),f=K(t,[1.2,0],[PR,.85]);x.save();x.translate(X,Y);x.rotate(a);for(const s of[-1,1]){bx(x,-28,s*40-3,56,6,'#A5683A');bx(x,-28,s*40-3,56,1,'#E3AE6A');bx(x,s*26-2,-38,4,76,'#8a5528')}
  for(let j=-36;j<36;j++){const w=R_(2+20*Math.pow(Math.abs(j)/36,1.3));bx(x,-w,j,2*w,1,'rgba(150,200,255,.16)');bx(x,-w,j,1,1,'#BFE0FF');bx(x,w-1,j,1,1,'#7FA8D0');const top=j<0&&j>-34+34*f&&j<-1,bot=j>0&&j>36-34*f;if(top||bot)bx(x,-w+2,j,2*w-4,1,j%3?'#FFC740':'#E9A91C')}
  if(f>0&&f<.85)for(let j=0;j<30;j+=3)bx(x,-1+((j+t*40|0)%2),j,2,2,'#FFDA6E');x.restore()},
 hat:(x,t,c)=>cap(x,c=='#F4F5FA'?'#B8324A':c,7),
 eyes:(e,t)=>{e.x-=13*win(t,1.2,PR+.8);e.y+=K(t,[1.2,-7],[PR,9],[PR+.6,0]);joyful(e,t,PR+.8,6.4,5)}});

// N6 Special Delivery: a new bot or Companion joins
ann({n:'N6',name:'Special Delivery',when:'A new bot or Companion is added',line:'A parcel drops into the chat, wobbles, and bursts open. A new pair of eyes blinks hello.',cheer:2.4,keys:[.8,1.5,2.25,2.7,3.9,6.3],
 card:t=>({head:'NEW ARRIVAL',lines:t<2.2?['A parcel for you','Something is moving in it']:['Say hello to Juno','Added in the Study'],btn:['Say Hello','Later']}),
 pos:()=>[92,452,.55],spots:()=>[[376,452,.38],[64,320,.32],[384,320,.32]],
 art:(x,t)=>{const open=t>2.1,y=K(t,[.5,20],[1,150],[1.15,142],[1.3,150]),wob=t>1.35&&!open?3*Math.sin(t*30)*hill(t,1.35,2.1):0,X=80;
  if(open){const u=t-2.1;x.save();x.translate(X-22-60*u,150-60*u+60*u*u);x.rotate(-4*u);bx(x,-22,-5,44,9,'#C9955A');bx(x,-22,-5,44,2,'#E3B47A');bx(x,-4,-5,8,9,'#E2483D');x.restore();
   const r=K(t,[2.1,0],[2.5,1]);for(const d of[-1,1]){dsc(x,X+d*8,150-22*r,5,'#fff',(t>3&&t<3.15)||(t>2.55&&t<2.7)?1:8)}}
  plate4(x,X,Y_(y),[[-26+wob,0],[26+wob,0],[24,36],[-24,36]],tone('#B57A3E'));bx(x,X-4,Y_(y),8,36,'#E2483D');if(!open){bx(x,X-28+wob,y-7,56,8,'#C9955A');bx(x,X-4+wob,y-7,8,8,'#E2483D');for(const d of[-1,1]){rng(x,X+wob+d*7,y-11,6,'#E2483D',4,2)}}
  burst3(x,t,2.12,X,146,40,70,['#FFC740','#8f74ff','#3DDC84','#EC6A58'],1.1,55,9);if(t<1.05)for(let j=0;j<4;j++)bx(x,X-20+j*13,y-16-rnd(j)*14,1,10,'#565B6C')},
 hat:(x,t,c)=>{plate4(x,80,62,[[-12,0],[0,-24],[12,0]],tone(c=='#F4F5FA'?'#8f74ff':c));dsc(x,80,37,3,'#FFC740')},
 eyes:(e,t)=>{e.x+=10*win(t,1.3,5);e.y-=K(t,[2.1,0],[2.3,7],[2.7,0]);joyful(e,t,2.6,4.8,7)}});
const Y_=v=>v;
// N7 Photo Booth: a backup was saved
ann({n:'N7',name:'Photo Booth',when:'A backup has been saved',line:'A curtain swishes across, the camera counts down, and a strip of snapshots feeds out. Kept safe.',keys:[.8,1.6,2.35,3.2,4.4,6.3],
 card:t=>({head:'BACKUP',lines:t<2.4?['Saving your settings…','Hold still']:['Backup saved','Settings, notes and faces'],btn:['OK','Open Folder']}),
 pos:t=>[150,436,.62],spots:()=>[[82,392,.3],[210,390,.3],[150,505,.3]],
 back:(x,t)=>{const s=K(t,[.3,0],[1,1],[OUT,1],[OUT+.5,0]);bx(x,4,98,108,91,'#241233');for(let i=0;i<104*s;i++){const q=Math.sin(i*.45);bx(x,6+i,104,1,85,q>.4?'#C0374F':q>-.4?'#9C2740':'#6E1626')}bx(x,4,98,108,7,'#3B3E49');t3(x,'PHOTOS',58,99,1,'#FFC740',null)},
 art:(x,t)=>{plate4(x,118,104,[[0,0],[36,0],[36,85],[0,85]],tone('#4A5268'));dsc(x,136,122,11,'#15171D');dsc(x,136,122,7,'#4C86EA');dsc(x,133,119,2,'#fff');const n=t<1.4?3:t<1.7?2:t<2?1:0;if(t<2&&t>1.1)t3(x,String(n),136,140,3,'#FFC740');
  if(t>2&&t<2.1){x.fillStyle='rgba(255,255,255,.5)';x.fillRect(6,104,106,85)}bx(x,126,150,20,3,'#0B0C10');const h=R_(K(t,[2.4,0],[4,36]));if(h>0){bx(x,128,152,16,h,'#F5F3EA');for(let j=0;j<3;j++){const y=152+h-(j+1)*12;if(y>=152){bx(x,129,y+1,14,10,'#2b2760');for(const d of[-1,1])dsc(x,136+d*3,y+6,1.4,'#fff',j==1?.5:2.4)}}}},
 hat:(x,t,c)=>{plate4(x,80,64,[[-20,0],[-15,-9],[10,-11],[20,-3],[10,1]],tone(c=='#F4F5FA'?'#2E8B7A':c))},
 eyes:(e,t)=>{joyful(e,t,1.9,2.6,3);e.x+=K(t,[2.6,0],[3,14],[4.6,14],[5,0]);joyful(e,t,4.1,5.2,6)}});

// N8 Drawbridge: a security warning
ann({n:'N8',name:'Raise The Drawbridge',when:'Security Posture finds something to fix',line:'Stone walls rise and the gate drops. A small guard with a torch points out the one gap.',keys:[.7,1.3,2.4,3.6,5.3,6.3],
 card:t=>t<PR+.3?({head:'SECURITY CHECK',lines:['One thing needs fixing','The app has no PIN yet'],btn:['Fix It','Later'],alert:1}):({head:'SECURITY CHECK',lines:['Opening Security Posture','Walls up in the meantime'],btn:['OK']}),
 pos:t=>[K(t,[1.3,224],[2.2,150],[3.2,300],[4.4,224]),368,.55],spots:()=>[[62,372,.3],[386,372,.3],[62,300,.28]],
 art:(x,t)=>{const r=K(t,[.3,70],[.9,0]),Y=150+r;for(let j=Y;j<189;j++)for(let i=0;i<160;i++){const row=(j-Y)/8|0,c=((i+row*7)%15==0||(j-Y)%8==0)?'#2B2E38':rnd((i+row*7)/15|0+row*31)<.5?'#6B7080':'#7A8096';bx(x,i,j,1,1,c)}for(let i=0;i<160;i+=20)bx(x,i,Y-8,11,8,'#7A8096');
  bx(x,58,Y+4,44,39-r,'#0B0C10');const gy=K(t,[.9,-34],[1.15,0],[1.25,-4],[1.35,0]);for(let i=62;i<100;i+=8)bx(x,i,Y+4,2,Math.max(0,36+gy),'#C6CBDA');for(let j=8;j<36+gy;j+=10)bx(x,58,Y+4+j,44,2,'#9DA3B5');
  for(const X of[24,136]){bx(x,X-1,Y-2,3,14,'#8a5528');for(let i=0;i<5;i++){const u=(t*2+i/5)%1;dsc(x,X+Math.sin(u*9+i)*2,Y-4-9*u,3*(1-u),i%2?'#FFC740':'#FF6A2A')}}},
 hat:(x,t,c)=>{const C=c=='#F4F5FA'?'#9DA3B5':c;plate4(x,80,64,[[-20,0],[-17,-12],[-7,-18],[7,-18],[17,-12],[20,0]],tone(C));bx(x,78,38,4,9,'#E2483D');bx(x,58,62,44,3,tone(C)[1])},
 eyes:(e,t)=>{e.x+=13*Math.sin(t*2.6)*win(t,1.5,4.4);e.open*=1-.25*win(t,1.4,PR)}});

// N9 Domino Run: a voice routine has finished
ann({n:'N9',name:'Domino Run',when:'A voice routine has run',line:'One nudge and the dominoes go. Each step of the routine lights up as its tile falls.',cheer:3.5,keys:[.8,1.5,2.2,3.0,3.9,6.3],
 card:t=>({head:'ROUTINE · POWER DOWN',lines:[t<3.3?'Running 3 steps…':'All 3 steps done',t<1.9?'Starting':t<2.6?'Saved your work':t<3.3?'Saved, closed':'Saved, closed, lights off'],btn:['OK','Run Again']}),
 pos:t=>[K(t,[1,44],[1.5,50],[3.6,50],[4.4,224]),K(t,[3.6,444],[4.4,362]),.45],spots:()=>[[150,362,.3],[264,362,.3],[380,362,.3]],
 art:(x,t)=>{bx(x,0,178,160,3,'#3B3E49');for(let i=0;i<11;i++){const X=38+i*10,a=K(t,[1.5+i*.17,0],[1.75+i*.17,1])*(i<10?1.1:1.45);x.save();x.translate(X+2,178);x.rotate(a);bx(x,-3,-22,5,22,'#F5F3EA');bx(x,-3,-22,1,22,'#fff');bx(x,-3,-12,5,1,'#565B6C');dsc(x,0,-17,1.3,'#23252C');dsc(x,0,-6,1.3,i%3==0?'#E2483D':'#23252C');x.restore()}
  [['SAVE',1.95],['CLOSE',2.65],['OFF',3.35]].forEach(([s,a],i)=>{const X=58+i*40,on=t>a;dsc(x,X,146,6,on?'#3DDC84':'#3B3E49');if(on)bx(x,X-3,146,2,2,'#fff'),bx(x,X-1,147,4,1,'#fff');t3(x,s,X,155,1,on?'#fff':'#8E93A8',null)})},
 hat:(x,t,c)=>cap(x,c=='#F4F5FA'?'#E58E2A':c,9),
 eyes:(e,t)=>{e.x+=K(t,[1.15,0],[1.35,-8],[1.55,14],[3.4,14],[3.8,0]);joyful(e,t,3.6,5,9)}});

// N10 Gone Fishing: the internet drops
ann({n:'N10',name:'Gone Fishing',when:'The internet drops, then comes back',line:'The chat floods into a quiet pond. The eyes fish for the signal until they land it.',cheer:4.2,keys:[.9,1.8,2.9,3.9,4.5,6.3],
 card:t=>t<4.1?({head:'NO INTERNET',lines:['The cloud AI can’t be reached','Local commands still work'],btn:['OK'],alert:1}):({head:'BACK ONLINE',lines:['Caught it','Claude is ready again'],btn:['Great']}),
 pos:t=>[316,388+2*Math.sin(t*2),.52],spots:()=>[[96,370,.3],[170,350,.28],[400,300,.28]],
 art:(x,t)=>{const w=150;for(let j=w;j<189;j++){bx(x,0,j,160,1,bl('#2a5d8a','#10243d',(j-w)/39))}for(let i=0;i<160;i+=13)bx(x,(i+t*5)%160,w+3+(i*7)%30,5,1,'#5fa0cc');
  bx(x,94,147,62,6,'#8a5528');bx(x,94,147,62,1,'#E3AE6A');for(const X of[98,148])bx(x,X,153,3,36,'#5F3818');const pull=K(t,[3.6,0],[4.2,1]),tx_=62,ty=mix(172,116,ease(pull))+(pull?0:2*Math.sin(t*3));lin(x,104,138,66,110-6*hill(t,3.5,4.2),'#C98A4B',2);lin(x,66,110-6*hill(t,3.5,4.2),tx_,ty,'#C9CBDA');
  if(pull>0){const c=pull>.6?'#3DDC84':'#8E93A8';dsc(x,tx_,ty+14,3,c);for(const r of[8,13,18]){for(let a=-2.3;a<-.8;a+=.04)bx(x,tx_+Math.cos(a)*r,ty+14+Math.sin(a)*r,2,2,c)}}else{dsc(x,tx_,ty+2,3,'#E2483D');rng(x,tx_,ty+4,5+3*((t*1.5)%1),'#7FB8DF',2,1)}
  burst3(x,t,3.65,62,150,26,40,['#9fd4f2','#fff'],.8,70,3)},
 hat:(x,t,c)=>{const C=c=='#F4F5FA'?'#7a8a3a':c;plate4(x,80,62,[[-24,2],[-13,-4],[-10,-15],[10,-15],[13,-4],[24,2]],tone(C));bx(x,68,55,24,3,tone(C)[1])},
 eyes:(e,t)=>{e.x-=12*win(t,1.2,3.6);e.y+=6*win(t,1.2,3.4);e.open*=K(t,[1.8,1],[2.4,.45],[3.4,.45],[3.55,1]);joyful(e,t,4.3,5.6,9)}});
}
