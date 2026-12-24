// node check.mjs [people] [first]: draws many people without a screen and names what shows through what lies over it.
// SHAPE=small before it: people of that kind of character.
// ONLY=chop,sleep before it: these actions alone, without the pairs.
// node check.mjs motion [people]: how even the moving is, the biggest move of a joint in 1/60 s and whether standing feet slide.
// node check.mjs body: the build of a plain person beside measured people.
// node check.mjs gait|order|still|contact|arms [people]: angles of the legs against those of people; which part of a blow comes when; how long a body is quite still;
// node check.mjs float [people] [first]: what touches neither the figure nor the ground, how far a load stands off the back, and straps that miss it.
// whether tools reach what they strike; whether an arm runs inside the trunk. !! marks what is out of its range.
import fs from 'node:fs';import vm from 'node:vm';import {fileURLToPath} from 'node:url';
const dir=fileURLToPath(new URL('.',import.meta.url)),box0=vm.createContext({console,Math,performance});
// the page says which files there are and in what order
for(const [,f] of fs.readFileSync(dir+'index.html','utf8').matchAll(/src="(\w+)\.js"/g))if(f!=='page')vm.runInContext(fs.readFileSync(dir+f+'.js','utf8'),box0,{filename:f+'.js'});
const mode=/^[a-z]+$/.test(process.argv[2]||'')?process.argv[2]:'';
if(process.env.SHAPE)vm.runInContext(`Object.assign(TUNE,shapeOf(${JSON.stringify(process.env.SHAPE)}))`,box0);
box0.wanted=(process.env.ONLY||'').split(',').filter(Boolean);box0.people=+(process.argv[mode?3:2]||(mode?6:60));box0.first=+(process.argv[mode?4:3]||1);
// people by number: what they feel and suffer, and what two hold toward each other, all follow from the number
vm.runInContext(`const feelsOf=n=>{const f={...CALM,wounds:[]},k=Object.keys(FEEL);if(n%4){f[k[n%8]]=Math.round(40+60*hash(n*3.3));if(n%3===0)f[k[(n*5+3)%8]]=75;}
  if(n%3===1)f.wounds=[{part:WOUND_PARTS[n%5],right:n%2===0,depth:1+n%3}];if(n%7===2)f.wounds=[...f.wounds,{part:'leg',right:n%2===1,depth:3}];return f;};
const ties=o=>({...STRANGER,...o}),friend={familiarity:85,liking:75,trust:65,respect:35},foe={familiarity:70,liking:-80,trust:-70,hostility:85,resentment:60};
const TIES=[[friend,friend],[{},{}],[{familiarity:40,liking:-20,fear:90},{familiarity:40,respect:-40,hostility:40}],[foe,foe],[{familiarity:60,liking:90,trust:50},{familiarity:60,liking:-30}],[{familiarity:70,liking:-40,resentment:90},{familiarity:70,liking:15}]].map(([a,b])=>[ties(a),ties(b)]);
// two people as the page poses them
const sceneOf=(a,b,s,clock,cam)=>{const [x,y]=pairUp(a,b,...TIES[s%TIES.length],clock);for(const q of[x,y]){q.cam=cam;q.yaw=cam+(q.turn||0)/RAD;}return [x,y];};`,box0);

const looks=`(()=>{const S=260,H=340,gy=310,sum=new Map();let n=0,bad=0,W=300,N=W*H,cx=W/2;
// under: what must stay beneath; over: what covers it; a third number: only that much of the lower one, along it. A leak is a place where the lower one is nearest, yet the cover lies close behind it.
const PAIRS=[[/^(leg|boot|cuff boot|strap boot)/,/^trunk$/],[/^trunk$/,/^(apron|tabard|waistcoat|collar)$/],[/^trunk$/,/^belt$/,.13] /* a bent belly hangs over it */,[/^(arm|pauldron)/,/^collar$/,.08],[/^(trunk|belt|arm|apron|tabard|waistcoat|leg|boot)/,/^cloak$/],[/^(head|ear|hair)$/,/^hat( band| roll)?$/],[/^(trunk|arm|cloak|hair)/,/^(pack|pack flap|bedroll)$/],[/^trunk$/,/^(hat wrap|fur)$/],[/^hat wrap$/,/^cloak$/],[/^arm/,/^cuff /],[/^(trunk|collar|fur|arm|cloak|hat wrap)/,/^hair( tail| plait)?$/],[/^(trunk|collar|cloak|hat wrap)/,/^beard$/],[/^hair/,/^bandage$/]];
// solid things that must not go into each other: a body into what stands or is held, and one body into another
const BODY=/^(trunk|head|arm [LR]|leg [LR]|boot [LR])$/,SOLID=/^(anvil|block|table|trestle|board|log|hot iron)$/,TOOL=/^(hammer|hoe|axe|saw|blade)$/,CORE=/^(trunk|head|leg [LR]|boot [LR])$/,TWO=/^2:(trunk|head|arm [LR]|leg [LR]|boot [LR])$/;
const VOL=[[BODY,SOLID],[CORE,TOOL],[CORE,/^sack load$/],[BODY,TWO],[TOOL,TWO]];
const note=(id,c,where)=>{const s=sum.get(id)||[0,0,''];s[0]++;if(c>s[1]){s[1]=c;s[2]=where;}sum.set(id,s);};
const look=(sc,where)=>{n++;let worst=0;for(let k=0;k<sc.nv*8;k++)if(V[k]!==V[k]){note('NOT A NUMBER',999,where);break;}
  raster(sc,W,H,S,cx,gy);const top=pb.slice(0,N),z=zb.slice(0,N),along=Float32Array.from({length:N},(_,k)=>ub[k*2+1]),keepI=I3.slice(0,sc.nt*3),keepT=TP.slice(0,sc.nt),keepM=TM.slice(0,sc.nt),of=sc.parts.map(()=>[]);for(let t=0;t<sc.nt;t++)of[keepT[t]].push(t);
  // only the parts named by want, into the depth buffer
  const only=want=>{let m=0;for(let p=0;p<of.length;p++)if(want[p])for(const t of of[p]){I3[m*3]=keepI[t*3];I3[m*3+1]=keepI[t*3+1];I3[m*3+2]=keepI[t*3+2];TP[m]=p;TM[m]=keepM[t];m++;}raster({nt:m},W,H,S,cx,gy);};
  const found=(id,c)=>{c=Math.round(c/7.3);if(c>=3){worst=Math.max(worst,c);note(id,c,where);}};
  for(const [u,v,most=9] of PAIRS){const low=sc.parts.map(x=>u.test(x)),up=sc.parts.map(x=>v.test(x));if(!up.includes(true)||!low.includes(true))continue;only(up);let c=0;
    for(let k=0;k<N;k++)if(z[k]>-8&&low[top[k]]&&along[k]<most&&zb[k]>-8&&nb[k*3+2]>.25&&z[k]-zb[k]<.02&&z[k]-zb[k]>.0008)c++;found(u.source.slice(0,30)+' through '+v.source.slice(0,30),c);}
  // one part takes the depth from its back to its front; two parts that share much of it are inside each other
  const depth=new Map(),span=p=>{let d=depth.get(p);if(d)return d;const want=sc.parts.map((_,i)=>i===p);only(want);const front=zb.slice(0,N);for(let q=2;q<sc.nv*8;q+=8)V[q]=-V[q];only(want);const back=zb.slice(0,N);for(let q=2;q<sc.nv*8;q+=8)V[q]=-V[q];const at=[];for(let k=0;k<N;k++)if(front[k]>-8)at.push(k);d={front,back,at};depth.set(p,d);return d;};
  for(const [u,v] of VOL){const a=sc.parts.map((x,i)=>u.test(x)?i:-1).filter(i=>i>=0),b=sc.parts.map((x,i)=>v.test(x)?i:-1).filter(i=>i>=0);if(!b.length)continue;
    for(const i of a)for(const j of b){const P=span(i),Q=span(j);let c=0;for(const k of P.at)if(Q.front[k]>-8&&Math.min(P.front[k],Q.front[k])-Math.max(-P.back[k],-Q.back[k])>.012)c++;found(sc.parts[i]+' into '+sc.parts[j],c);}}
  I3.set(keepI);TP.set(keepT);TM.set(keepM);if(worst)bad++;};
const EVERY=['idle','walk','run','strike'];
for(let i=0;i<people;i++){const who=first+i,p={...someone(who),feel:feelsOf(who)};if(i%3===0)p.over='cloak';if(who%7===5)p.age=3+who%12;const worn=[p.cut,p.hat,p.outfit,p.over,p.beard,p.carry].join('/');
  Object.keys(ACTIONS).forEach((action,a)=>{if(wanted.length&&!wanted.includes(action))return;for(let q=0;q<2;q++)for(const d of EVERY.includes(action)?[0,2,4,6].map(x=>x+q):[0,3,5].map(x=>(x+who+a+q)%8)){const at=(q+hash(i))/2%1,o={...TUNE,...p,action,yaw:d*45,phase:at,cycle:(i*7+q*3)%11,talk:i%5===0},now=at*2+i*1.7,pose=poseOf(o,now),sc=new Scene(1);figureAt(sc,o,pose,now);
    look(sc,'person '+who+' '+action+' '+at.toFixed(2)+' yaw '+d*45+' '+worn);}});
  // two of them: walking together, standing, and one who works while the other stands by
  if(wanted.length)continue;W=420;N=W*H;cx=W/2;const other={...someone(who+500),feel:feelsOf(who+500)},works=Object.keys(ACTIONS).filter(x=>!EVERY.includes(x));
  for(let s=0;s<6;s++){const action=s%3===0?'walk':s===4&&works.length?works[who%works.length]:'idle',cam=((who+s*3)%8)*45,at=(hash(who*5+s)+s/6)%1,now=at*3+who,a={...TUNE,...p,action,phase:at,cycle:s,talk:s===1},b={...TUNE,...other,action:ACTIONS[action].speed?action:'idle',phase:(at+.37)%1,cycle:s+1,talk:false},[x,y]=sceneOf(a,b,who+s,now,cam),sc=new Scene(1);
    figureAt(sc,x,poseOf(x,now),now);sc.prefix='2:';figureAt(sc,y,poseOf(y,now),now);sc.prefix='';look(sc,'persons '+who+'+'+(who+500)+' '+action+' tie '+(who+s)%6+' '+at.toFixed(2)+' cam '+cam);}
  W=300;N=W*H;cx=W/2;}
return n+' pictures, '+bad+' with a fault\\n'+[...sum].sort((a,b)=>b[1][0]*b[1][1]-a[1][0]*a[1][1]).slice(0,26).map(([k,s])=>String(s[0]).padStart(5)+' times, up to '+String(s[1]).padStart(3)+' cells: '+k+'   ('+s[2]+')').join('\\n');})()`;

const moving=`(()=>{const out=[],I=[[1,0,0],[0,1,0],[0,0,1]],J=['head','chest','handL','handR','footL','footR','kneeL','kneeR','elbowL','elbowR'];
const joints=(o,t,clock)=>{const q={...o,phase:((t%1)+1)%1,cycle:Math.floor(t)};return skeleton(q,poseOf(q,clock),I);},gap=(a,b)=>Math.max(...J.map(n=>len(sub(a.j[n],b.j[n]))))*100;
const man=(n,action)=>({...TUNE,...someone(n),age:35,build:1,outfit:'tunic',action,talk:false,feel:feelsOf(n),pitch:0});
for(const action in ACTIONS){const A=ACTIONS[action];let c=0,p=0,n=0,m=0,slide=0,far=0,where='';
  for(let i=first;i<first+people;i++){const o=man(i,action),tempo=tempoOf(o);for(let k=0;k<16;k++){const t=2+k/16;c+=gap(joints(o,t,t*A.time),joints(o,t+1,(t+1)*A.time));n++;p+=gap(joints(o,t,t*A.time),joints(man(i+1,action),t,t*A.time));}
    let last=null;for(let f=0;f<900;f++){const s=f/60,t=1+s*tempo/A.time,K=joints(o,t,s+5);if(last){for(const q of J){const g=len(sub(K.j[q],last.K.j[q]))*100;if(g>far){far=g;where=q+' of '+i+' at '+t.toFixed(2);}}
      const move=travel(o,t)-travel(o,last.t);
      for(const q of['L','R']){const a=K.tread[q],b=last.K.tread[q],low=A.speed?1e-5:.002;if(a[1]<low&&b[1]<low)slide=Math.max(slide,Math.hypot(a[0]-b[0],a[2]-b[2]+move)*100);}}
      last={K,t};}}
  out.push(action.padEnd(7)+' next cycle differs '+(c/n).toFixed(2)+'%  next person '+(p/n).toFixed(2)+'%  biggest move in 1/60 s '+far.toFixed(2)+'% ('+where+')  foot slide in 1/60 s '+slide.toFixed(3)+'%');}
// two together: the same, in the scene, with the ground carried by the first
for(const action of['walk','idle','hammer'].filter(x=>x in ACTIONS)){const A=ACTIONS[action];let far=0,slide=0,where='';
  for(let i=first;i<first+people;i++){const a=man(i,action),b=man(i+500,A.speed?action:'idle'),tempo=tempoOf(a),other=tempoOf(b)/ACTIONS[b.action].time;let last=null;
    for(let f=0;f<600;f++){const s=f/60,t=1+s*tempo/A.time,u=1.37+s*other,now=s+5,[x,y]=sceneOf({...a,phase:t%1,cycle:Math.floor(t)},{...b,phase:u%1,cycle:Math.floor(u)},i,now,0),Ks=[x,y].map(o=>{const K=skeleton(o,poseOf(o,now),I);for(const q of J)K.j[q]=toScene(o,K.j[q]);for(const q in K.tread)K.tread[q]=toScene(o,K.tread[q]);return K;});
      if(last)Ks.forEach((K,w)=>{const o=[x,y][w];for(const q of J){const g=len(sub(K.j[q],last.Ks[w].j[q]))*100;if(g>far){far=g;where=q+' of '+(w?'second':'first')+' '+i+' at '+s.toFixed(2)+' s';}}
        const move=travel(x,t)-travel(x,last.t);
        for(const q of['L','R']){const a=K.tread[q],b=last.Ks[w].tread[q],low=A.speed?1e-5:.002;if(a[1]<low&&b[1]<low)slide=Math.max(slide,Math.hypot(a[0]-b[0],a[2]-b[2]+move)*100);}});
      last={Ks,t};}}
  out.push('two '+action.padEnd(7)+' biggest move in 1/60 s '+far.toFixed(2)+'% ('+where+')  foot slide in 1/60 s '+slide.toFixed(3)+'%');}
return out.join('\\n')+'\\n(percent of body height)';})()`;
// ---- measures of movement, on a calm grown person without anything left to chance
const tools=`const I=[[1,0,0],[0,1,0],[0,0,1]],deg=x=>x/RAD,angle=(a,b)=>deg(Math.acos(clamp(dot(unit(a),unit(b)),-1,1))),plain={...someone(2),age:30,build:1,outfit:'tunic',over:'none',carry:'none',talk:false,skill:80,feel:{...CALM,wounds:[]},yaw:0,pitch:0};
const within=(v,a,b,n=0)=>(v<a-1e-9||v>b+1e-9?'!! ':'')+v.toFixed(n)+' ['+a+'..'+b+']';`;
const gait=`(()=>{${tools}TUNE.manner=TUNE.vary=0;const out=[],N=200;
for(const action of['walk','run','haul']){const o={...TUNE,...plain,action},A=ACTIONS[action],D=A.duty,R=[];for(let i=0;i<N;i++){const q={...o,cycle:3,phase:i/N},t=(3+i/N)*A.time/tempoOf(o),K=skeleton(q,poseOf(q,t),I),j=K.j;R.push({u:i/N,down:K.tread.R[1]<1e-5,other:K.tread.L[1]<1e-5,knee:180-angle(sub(j.hipR,j.kneeR),sub(j.footR,j.kneeR)),hip:deg(Math.atan2(j.kneeR[2]-j.hipR[2],j.hipR[1]-j.kneeR[1])),elbow:180-angle(sub(j.shoulderR,j.elbowR),sub(j.handR,j.elbowR)),arm:deg(Math.atan2(j.elbowR[2]-j.shoulderR[2],j.shoulderR[1]-j.elbowR[1])),y:j.pelvis[1]*100,lean:deg(Math.atan2(j.neck[2]-j.pelvis[2],j.neck[1]-j.pelvis[1]))});}
 const at=u=>R[Math.min(N-1,Math.round(u*N))],over=(k,a,b,f)=>f(...R.filter(r=>r.u>=a&&r.u<=b).map(r=>r[k])),when=(k,f)=>R.reduce((a,r)=>f(r[k],a[k])?r:a).u,run=action==='run',half=u=>u%.5,down=R.filter(r=>r.down).length/N*100;
 const low=half(when('y',(a,b)=>a<b)),high=half(when('y',(a,b)=>a>b)),rise=over('y',0,1,Math.max)-over('y',0,1,Math.min);
 const say=run?['knee at contact '+within(at(0).knee,20,30),'most in support '+within(over('knee',0,D,Math.max),36,48),'at push-off '+within(at(D-.005).knee,10,32),'most in the air '+within(over('knee',D,1,Math.max),85,115),'thigh behind the hip '+within(-over('hip',0,1,Math.min),5,12),'elbow '+within(over('elbow',0,1,Math.min),70,110)+' to '+within(over('elbow',0,1,Math.max),70,110),'foot down % '+within(down,33,38),'hips lowest at '+within(low,D*.3,D*.65,2),'highest at '+within(high,D,.5,2),'hips rise % '+within(rise,3.5,5.5,1),'lean '+within(over('lean',0,1,(...v)=>v.reduce((a,b)=>a+b)/v.length),5,14)]
  :action==='walk'?['knee at contact '+within(at(0).knee,0,10),'loading '+within(over('knee',.04,.25,Math.max),15,20),'mid support '+within(over('knee',.25,.5,Math.min),0,10),'most in the air '+within(over('knee',D,1,Math.max),55,65),'thigh behind the hip '+within(-over('hip',0,1,Math.min),10,15),'step in leg lengths '+within(A.speed*A.time*strideOf(o)/2,.7,.8,2),'foot down % '+within(down,58,64),'hips highest at '+within(high,.25,.36,2),'hips rise % '+within(rise,1.5,3.2,1),'elbow '+within(over('elbow',0,1,Math.min),5,30)+' to '+within(over('elbow',0,1,Math.max),15,50)]
  :['knee '+over('knee',0,1,Math.min).toFixed(0)+' to '+over('knee',0,1,Math.max).toFixed(0),'thigh behind the hip '+(-over('hip',0,1,Math.min)).toFixed(0),'hips rise % '+rise.toFixed(1)];
 out.push(action+': '+say.join(' | ')+' | '+(120*tempoOf(o)/A.time).toFixed(0)+' steps a minute, '+(A.speed*tempoOf(o)*strideOf(o)*bodyOf(o).L).toFixed(2)+' heights/s, both feet up '+(R.filter(r=>!r.down&&!r.other).length/N*100).toFixed(0)+'%');
 for(const [k,n] of[['knee',0],['hip',0],['elbow',0],['arm',0],['y',1]])out.push('   '+k.padEnd(6)+' by twentieths '+Array.from({length:20},(_,i)=>at(i/20)[k].toFixed(n)).join(' '));}
return out.join('\\n');})()`;
const order=`(()=>{${tools}TUNE.manner=TUNE.vary=0;const out=['when each part turns fastest on the way down, in seconds before the hit; head: its top speed as a part of the top speed of the hand'];
for(const action of['strike','hammer','dig','chop','tend'].filter(x=>x in ACTIONS)){const o={...TUNE,...plain,action},A=ACTIONS[action],blow=A.blow??.54,T=A.time/tempoOf(o),dt=1/240;
 const at=t=>{const u=t/T,q={...o,cycle:Math.floor(u),phase:u-Math.floor(u)},K=skeleton(q,poseOf(q,t),I);return {pelvis:K.f.pelvis,chest:K.f.chest,'upper arm':unit(sub(K.j.elbowR,K.j.shoulderR)),forearm:unit(sub(K.j.handR,K.j.elbowR)),tool:K.tool,head:K.j.head,hand:K.j.handR};};
 const spin=(a,b)=>Array.isArray(a[0])?Math.hypot(...[0,1,2].map(i=>len(sub(a[i],b[i])))):len(sub(a,b)),best={},top={head:0,hand:0},hit=(3+blow)*T;let last=at(2*T+hit-3*T-.45);
 for(let t=(3*T);t<4*T;t+=dt){const x=at(t),y=at(t+dt);for(const k in top)top[k]=Math.max(top[k],len(sub(y[k],x[k]))/dt);if(t>hit-.45&&t<hit+.02)for(const k of['pelvis','chest','upper arm','forearm','tool']){const v=spin(x[k],y[k])/dt;if(!best[k]||v>best[k][0])best[k]=[v,hit-t];}}
 const P=['pelvis','chest','upper arm','forearm','tool'],s=P.map(k=>best[k][1]),wrong=action!=='tend'&&(s[0]<s[1]||s[1]<Math.min(s[2],s[3])||Math.max(s[2],s[3])<s[4]);
 out.push(action.padEnd(7)+(wrong?' !! order':' order   ')+'  '+P.map(k=>k+' '+best[k][1].toFixed(3)+' ('+deg(best[k][0]).toFixed(0)+'°/s)').join(', ')+' | head '+within(top.head/top.hand*100,0,35)+'% of the hand, which makes '+top.hand.toFixed(2)+' heights/s');}
return out.join('\\n');})()`;
const still=`(()=>{${tools}const out=['speed in % of the height a second: mean (top); and how long the whole body is still'],calm={idle:15,listen:15,sleep:100,death:100},J=['head','chest','pelvis','handR','handL','footL'];
for(const action in ACTIONS){const A=ACTIONS[action],top={},sum={};let all=0,n=0;for(const w of[2,5,9,14]){const o={...TUNE,...plain,...someone(w),age:35,build:1,outfit:'tunic',carry:'none',action};let last=null;for(let i=0;i<600;i++){const t=i/60,u=t*tempoOf(o)/A.time,q={...o,cycle:Math.floor(u),phase:u%1},K=skeleton(q,poseOf(q,t),I);if(last){n++;let calm=0;for(const j of J){const g=len(sub(K.j[j],last[j]))*6000;sum[j]=(sum[j]||0)+g;top[j]=Math.max(top[j]||0,g);if(g<1.5)calm++;}if(calm===J.length)all++;}last=K.j;}}
 out.push(action.padEnd(7)+' '+J.map(j=>j+' '+(sum[j]/n).toFixed(0)+' ('+top[j].toFixed(0)+')').join('  ')+' | still % '+within(all/n*100,0,calm[action]||5));}
return out.join('\\n');})()`;
const contact=`(()=>{${tools}const out=['how far a tool ends from what it strikes, and a hand from what it holds, in body heights'];
for(const action of Object.keys(ACTIONS).filter(a=>ACTIONS[a].work)){const A=ACTIONS[action],miss={90:0,10:0};let off=0;for(const skill of[90,10])for(let i=first;i<first+people;i++){const o={...TUNE,...someone(i),action,skill,talk:false,feel:{...CALM,wounds:[]}},m=wkMeasures(o),q=BENCH[action](m),blow=A.blow??.3;
 for(let c=2;c<8;c++){let t=c+blow;for(let k=0;k<12;k++)t+=c+blow-beatOf(o,t);const S=(u,s)=>{const a={...o,cycle:Math.floor(u),phase:u-Math.floor(u)},p=poseOf(a,s);return [p,skeleton(a,p,I)];},s=t*A.time/tempoOf(o),[p,K]=S(t,s),T=K.tool,face=unit(cross([1,0,0],T)),h=K.j.handR;let x=0;
  if(['hammer','dig','chop','sew'].includes(action))x=len(sub(add(add(h,mul(T,p.toolA)),mul(face,p.toolF)),action==='hammer'?q.piece:action==='sew'?q.stitch:q.spot));
  if(action==='saw'){const v=sub(q.cut,add(h,mul(face,p.toolF))),along=dot(v,T);x=len(sub(v,mul(T,along)))+(along<.03||along>p.toolA+.12?1:0);}
  if(action==='tend')for(const n of['handR','handL'])x=Math.max(x,Math.abs(K.j[n][1]-.014*m.hand-p.dough.top));miss[skill]=Math.max(miss[skill],x);
  for(let f=0;f<8;f++){const [p2,K2]=S(c+f/8,(c+f/8)*A.time/tempoOf(o)),G=p2.grip||{},to={handR:G.handR,handL:G.handL||(p2.both!=null&&G.handR?add(K2.j.handR,mul(K2.tool,p2.both)):null)};for(const n in to)if(to[n])off=Math.max(off,len(sub(K2.j[n],to[n])));}}}
 out.push(action.padEnd(7)+' skilled '+within(miss[90],0,.012,4)+'  beginner '+within(miss[10],0,.04,4)+'  hand off its hold '+within(off,0,.002,4));}
return out.join('\\n');})()`;
const arms=`(()=>{${tools}const out=[],inv=(M,v)=>M.map(c=>dot(c,v)),T={calm:{},cold:{cold:90},fear:{fear:90},anger:{anger:90},shame:{shame:90},hungry:{hungry:90}};
for(const action in ACTIONS)for(const k in ACTIONS[action].tool||ACTIONS[action].work?{calm:{}}:T){let n=0,up=0,low=0,deep=0;for(let w=first;w<first+people;w++)for(let i=0;i<150;i++){const t=2+i/19,o0={...TUNE,...someone(w),action,talk:false,feel:{...CALM,...T[k],wounds:[]}},u=t*tempoOf(o0)/ACTIONS[action].time,o={...o0,cycle:Math.floor(u),phase:u-Math.floor(u)},K=skeleton(o,poseOf(o,t),I),W=.092*K.w+.018*K.thick,D=.068*K.w+.02*K.thick;
 for(const s of['L','R']){const at=x=>inv(K.f.chest,sub(x,K.j.chest)),a=at(K.j['shoulder'+s]),b=at(K.j['elbow'+s]),h=at(K.j['hand'+s]),inn=(p,q,k)=>{const m=mixv(p,q,k);return Math.abs(m[1])<K.T*.3?1-(m[0]/W)**2-(m[2]/D)**2:-1;},x=Math.max(inn(a,b,.6),inn(a,b,1)),y=Math.max(inn(b,h,.25),inn(b,h,.5),inn(b,h,.75));n++;if(x>0)up++;if(y>0)low++;deep=Math.max(deep,x,y);}}
 out.push((action+' '+k).padEnd(14)+' upper arm in the trunk % '+within(up/n*100,0,2,1)+'  forearm % '+within(low/n*100,0,2,1)+'  deepest '+deep.toFixed(2));}
return out.join('\\n');})()`;
const float=`(()=>{const sum=new Map(),note=(id,g,where)=>{const s=sum.get(id)||[0,0,''];s[0]++;if(g>s[1]||!s[2]){s[1]=g;s[2]=where;}sum.set(id,s);},G=.012,NEAR=.0095;let n=0,loads=0;const gaps=[];
const look=(o,now,where)=>{n++;const pose=poseOf(o,now),sc=new Scene(.8),K=figureAt(sc,o,pose,now),up=Int32Array.from({length:sc.nv},(_,i)=>i),root=i=>{while(up[i]!==i)i=up[i]=up[up[i]];return i;},name=new Map();
  for(let t=0;t<sc.nt;t++){const a=root(I3[t*3]);up[root(I3[t*3+1])]=a;up[root(I3[t*3+2])]=a;}
  // each sheet as points close together, by place
  const cell=new Map(),ids=new Map(),key=(x,y,z)=>(x+512)*1048576+(y+512)*1024+z+512,put=(id,x,y,z)=>{const k=key(Math.floor(x/G),Math.floor(y/G),Math.floor(z/G));let c=cell.get(k);if(!c)cell.set(k,c=[]);if(!c.some(q=>q[0]===id&&(q[1]-x)**2+(q[2]-y)**2+(q[3]-z)**2<1.6e-5))c.push([id,x,y,z]);};
  const low=[];for(let t=0;t<sc.nt;t++){const q=[0,1,2].map(e=>I3[t*3+e]*8),r=root(I3[t*3]);let id=ids.get(r);if(id===undefined){ids.set(r,id=ids.size);name.set(id,sc.parts[TP[t]]);low[id]=9;}const P=q.map(e=>[V[e],V[e+1],V[e+2]]),m=Math.min(12,Math.ceil(Math.max(len(sub(P[0],P[1])),len(sub(P[1],P[2])),len(sub(P[2],P[0])))/.0065));for(let i=0;i<=m;i++)for(let j=0;j<=m-i;j++){const u=i/(m||1),v=j/(m||1),w=1-u-v,x=[0,1,2].map(e=>P[0][e]*w+P[1][e]*u+P[2][e]*v);low[id]=Math.min(low[id],x[1]);put(id,...x);}}
  const N=ids.size,g=Int32Array.from({length:N+1},(_,i)=>i),top=i=>{while(g[i]!==i)i=g[i]=g[g[i]];return i;},touch=new Set();
  for(const [k,c] of cell){const X=Math.floor(k/1048576)-512,Y=Math.floor(k%1048576/1024)-512,Z=k%1024-512;for(let a=-1;a<=1;a++)for(let b=-1;b<=1;b++)for(let d=-1;d<=1;d++){const e=cell.get(key(X+a,Y+b,Z+d));if(e)for(const p of c)for(const q of e)if(p[0]<q[0]&&!touch.has(p[0]*4096+q[0])&&(p[1]-q[1])**2+(p[2]-q[2])**2+(p[3]-q[3])**2<NEAR*NEAR){touch.add(p[0]*4096+q[0]);g[top(p[0])]=top(q[0]);}}}
  // a body is one: its limbs begin inside it\n  for(let i=0;i<N;i++)if(low[i]<.012||/^(trunk|leg|boot|arm|hand|neck|head|ear|hair$)/.test(name.get(i)))g[top(i)]=top(N);
  const lost=new Map();for(let i=0;i<N;i++)if(top(i)!==top(N)&&name.get(i)!=='spark'){const k=top(i);if(!lost.has(k))lost.set(k,new Set());lost.get(k).add(name.get(i));}for(const x of new Set([...lost.values()].map(q=>[...q].sort().slice(0,4).join(', '))))note('floats: '+x,0,where);
  if(o.carry!=='none'&&!pose.bench&&!pose.laid){loads++;const M=K.f.chest,C=.012,front=new Map(),back=new Map(),is=x=>/^(pack|bedroll)/.test(x);for(const c of cell.values())for(const [id,x,y,z] of c){const v=sub([x,y,z],K.j.chest),k=Math.round(dot(v,M[0])/C)*999+Math.round(dot(v,M[1])/C),d=dot(v,M[2]),p=is(name.get(id));if(!p&&!/^(trunk|cloak|arm [LR]|collar|fur|apron|tabard|waistcoat|hat wrap|hair.*)$/.test(name.get(id)))continue;const m=p?front:back,h=m.get(k);if(h===undefined||(p?d>h:d<h))m.set(k,d);}
    const all=[...front].filter(([k])=>back.has(k)).map(([k,d])=>back.get(k)-d).sort((a,b)=>a-b),mid=all.length?all[all.length>>1]:9;gaps.push(mid);if(mid>.03)note('stands off the back: '+o.carry+(o.over==='cloak'?' over a cloak':''),mid,where);if(!all.length||all[all.length>>2]>.012)note('hardly leans on the back: '+o.carry+(o.over==='cloak'?' over a cloak':''),all[all.length>>2]||9,where);
    if(o.carry!=='sack'){const on=new Set();for(const e of touch){const a=Math.floor(e/4096),b=e%4096;for(const [p,q] of[[a,b],[b,a]])if(name.get(p)==='strap'&&is(name.get(q)))on.add(p);}let grew=true;while(grew){grew=false;for(const e of touch){const a=Math.floor(e/4096),b=e%4096;if(name.get(a)==='strap'&&name.get(b)==='strap'&&on.has(a)!==on.has(b)){on.add(a);on.add(b);grew=true;}}}for(let i=0;i<N;i++)if(name.get(i)==='strap'&&!on.has(i)){note('strap misses the load: '+o.carry,0,where);break;}}}};
const LOADS=['backpack','basket','sack','shield'];for(let i=0;i<people;i++){const who=first+i,p={...someone(who),feel:feelsOf(who)};for(const action in ACTIONS)for(let q=0;q<2;q++){const carry=q||!LOADS.includes(p.carry)?LOADS[(i+q)%4]:p.carry,over=(i+q)%2?'cloak':p.over,at=(q+hash(who*3+q))/2,o={...TUNE,...p,carry,over,action,yaw:0,pitch:0,phase:at,cycle:who%7,talk:false};look(o,at*2+i*1.7,'person '+who+' '+action+' '+at.toFixed(2)+' '+[p.outfit,over,carry].join('/')+' age '+Math.round(p.age));}}
gaps.sort((a,b)=>a-b);return n+' pictures, '+loads+' with a load on the back; middle gap '+((gaps[gaps.length>>1]||0)*100).toFixed(1)+'% of the height, worst tenth '+((gaps[Math.floor(gaps.length*.9)]||0)*100).toFixed(1)+'%\\n'+[...sum].sort((a,b)=>b[1][0]-a[1][0]).map(([k,s])=>String(s[0]).padStart(5)+' times'+(s[1]?', up to '+(s[1]*100).toFixed(1)+'%':'')+': '+k+'   ('+s[2]+')').join('\\n');})()`;
const body=`(()=>{const out=['a plain grown person beside the average of 6068 measured ones (ANSUR II), in heights of the body; clothes add up to a tenth'];Object.assign(TUNE,DEFAULTS,{heads:7.5,folds:0,drag:0,wind:0,pitch:0,vary:0,manner:0});
const o={...TUNE,...PLAIN,action:'idle',yaw:0,pitch:0,phase:0,cycle:0,feel:{...CALM,wounds:[]}},p=rest(),K=skeleton(o,p,mm(rx(0),ry(0))),j=K.j,sc=new Scene(1),own={},surf=sc.surf.bind(sc);sc.surf=(n,...a)=>{const s=surf(n,...a);(own[n]=own[n]||[]).push([s,sc.nv]);return s;};figure(sc,o,p,0);
const span=(names,h,axis=0,d=.012)=>{let a=9,b=-9;for(const n of names)for(const [s,e] of own[n]||[])for(let q=s*8;q<e*8;q+=8)if(Math.abs(V[q+1]-h)<d){a=Math.min(a,V[q+axis]);b=Math.max(b,V[q+axis]);}return b-a;},
  top=(names,x)=>{let t=0;for(const n of names)for(const [s,e] of own[n]||[])for(let q=s*8;q<e*8;q+=8)if(Math.abs(Math.abs(V[q])-x)<.007)t=Math.max(t,V[q+1]);return t;},Y=y=>j.pelvis[1]+y*K.T,L=(a,b)=>len(sub(j[a],j[b]));
const say=(n,v,a,b,mean)=>out.push(n.padEnd(34)+(v<a||v>b?'!! ':'   ')+v.toFixed(3)+' ['+a+'..'+b+']  people '+mean);
say('height of the shoulder',top(['arm L','arm R'],.1),.8,.835,.82);say('height of the hip joint',j.hipL[1],.49,.53,.516);say('height of the knee',j.kneeL[1],.262,.29,.277);say('height of the wrist',j.handL[1],.465,.505,.486);
say('upper arm',L('shoulderL','elbowL'),.17,.2,.191);say('forearm',L('elbowL','handL'),.143,.165,.151);
say('width over both arms',span(['arm L','arm R'],Y(.72)),.27,.32,.284);say('chest, width',span(['trunk'],Y(.6)),.155,.185,.165);say('chest, depth',span(['trunk'],Y(.6),2),.125,.16,.148);say('waist, width',span(['trunk'],Y(.3)),.155,.2,.185);
say('elbow to elbow',span(['arm L','arm R'],j.elbowL[1]),.3,.365,.317);say('foot',K.sole[0],.125,.16,.152);
let step=0;const line=[];for(let x=.045;x<.125;x+=.01)line.push(top(['trunk','collar','arm L','arm R'],x));for(let i=1;i<line.length;i++)step=Math.max(step,line[i]-line[i-1]);say('rise of the line neck to arm',step,0,.004,0);
return out.join('\\n');})()`;
console.log(vm.runInContext({body,float,motion:moving,gait,order,still,contact,arms}[mode]||looks,box0));
