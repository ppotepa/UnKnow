'use strict';
// ---------------------------------------------------------------- work: what hands do with things, and what weighs on a body
// Where the end of each tool is, from the hand: a along the tool, f off it to the side that strikes (down for a level tool, forward for a raised one).
const TOOLS={hammer:{a:.15,f:.036},hoe:{a:.44,f:.068},axe:{a:.3,f:.052},saw:{a:.2,f:.038},needle:{a:.05,f:0}};
const wkSide=d=>unit(cross([1,0,0],d)); // the striking side of a tool that lies along d
const wkHandFor=(spot,d,a,f)=>sub(spot,add(mul(d,a),mul(wkSide(d),f)));
const WK_I=[[1,0,0],[0,1,0],[0,0,1]];
// The body's measures, the same as the skeleton's.
function wkMeasures(o){const {h,T,hipY,k,w,thick,L,arm}=bodyOf(o);
  const D=.068*w+.036*thick;return {h,T,hipY,k,w,thick,D,L,arm,hand:thick*TUNE.hands,z:Math.max(0,D-.1)+(OUTFITS[o.outfit].hem==='ankle'?.025:0)};}

// ---------------------------------------------------------------- the swing: one movement that each part of the body reads at its own moment
const wkSkill=o=>1-clamp((o.skill??60)/100,0,1);
// A smooth line through points [x, value, slope]; where a slope is not given it follows from the neighbours.
function wkCurve(K,x){let i=1;while(i<K.length-1&&x>K[i][0])i++;const slope=j=>{const [X,v,m]=K[j];if(m!=null)return m;const a=K[j-1],c=K[j+1];return !a||!c||(v-a[1])*(c[1]-v)<=0?0:(c[1]-a[1])/(c[0]-a[0]);},
  [x0,a]=K[i-1],[x1,c]=K[i],w=x1-x0,t=clamp((x-x0)/w,0,1),t2=t*t,t3=t2*t;return (2*t3-3*t2+1)*a+(t3-2*t2+t)*w*slope(i-1)+(3*t2-2*t3)*c+(t3-t2)*w*slope(i);}
// The parts on the way down: [starts, ends] in seconds before the hit and how the speed gathers. Hips lead, the trunk, the upper arm, the forearm; the wrist snaps last.
const WK_CHAIN={hips:[.26,.07,0],trunk:[.22,.035,0],arm:[.16,0,.8],fore:[.12,0,1.2],tool:[.14,0,1.4]};
const wkShape=(k,x)=>k<=1?mix(ease(x),x*x,k):Math.pow(x,1.2+k);
// b cycles and phase, T the time of one, blow the phase of the hit, keys the way up after a hit (x: part of the time to the top; 1: the top).
// s: seconds since the last hit, n: which blow, give: how far the body still gives under it, v(part): 0 at the hit, 1 wound up.
function wkChain(o,b,T,blow,keys,quick,clock,weigh=1){const h=b-blow,n=Math.floor(h),s=(h-n)*T,bad=wkSkill(o),top=(1+.09*lot(o,401,n)*(.3+TUNE.vary*.7))*(1-.2*bad)+.14*bad*lot(o,400,n);
  const v=part=>{let [A,B,k]=WK_CHAIN[part];const AT=WK_CHAIN.tool[0];A=mix(A,AT,.75*bad)*quick*(part==='hips'||part==='trunk'?weigh:1)*(1+.05*lot(o,403,n))*(1-.12*bad*lot(o,404,n));B*=quick*(1-bad);const e=s-T;
    if(e>-B)return 0;if(e>-A)return top*(1-wkShape(k,(e+A)/(A-B)));
    const x=s/(T-A);return top*wkCurve(keys,x)+bad*(-.07*bump(x-.9,.05)+.012*Math.sin(clock*23)*bump(x-.95,.05));};
  const g=s/(.085*quick);return {s,n,T,bad,v,give:g*Math.exp(1-g)*TUNE.weight};}
// Something chosen anew for every cycle, changed while the tool is on its way up.
const wkOwn=(o,ch,b)=>{const n=Math.floor(b),t=b-n;return mix(lot(o,ch,n-1),lot(o,ch,n),step(.12,.42,t));};
// A beginner strikes beside the spot, never more than .03 from it; a master hits it again and again.
const wkStray=(o,b)=>{const r=.03*Math.pow(wkSkill(o),1.6)*wkOwn(o,402,b),a=Math.PI*wkOwn(o,403,b);return [r*Math.cos(a),0,r*Math.sin(a)*.6];};

// ---------------------------------------------------------------- the stations: what stands on the ground, from the body's measures
// Each gives the places the hands, tools and pictures are built from, in the figure's own space.
const BENCH={
  hammer(m){const s=m.k,z=m.z+.31*s,top=.41*s;return {top,z,piece:[-.035*s,top+.016*s,z],grip:[.12*s,top+.1*s,z-.13*s]};},
  dig(m){const s=m.k,z=m.z+.56*s;return {at:[-.04*s,0,z],spot:[-.05*s,.02*s,z]};},
  chop(m){const s=m.k,z=m.z+.67*s-Math.max(0,m.h-.28);/* under a very big head the arms reach less far */return {z,stump:.17*s,top:.36*s,spot:[-.01*s,.357*s,z]};},
  saw(m){const s=m.k,z=m.z+.36*s,top=.4*s;return {z,top,cut:[-.07*s,top,z]};},
  tend(m){const s=m.k,z=m.z+.32*s;return {z,top:.465*s,dough:[0,.465*s,z+.005]};},
  sew(m){const s=m.k;return {stitch:[.012,m.hipY+m.T*.5,m.D+.085*s]};},
  haul(){return {};}};

// A filled sack: narrow at the neck, sagging wide and flat below. v from the top down, a round it (0: the front); r its half sizes.
const wkSackRows=[[0,.2],[.14,.42],[.34,.76],[.62,1.02],[.82,1.06],[.94,.82],[1,0]].map(q=>[-q[0],q[1]]);
function wkSackAt(r,v,a){const w=curve(wkSackRows)(-v)[0],q=x=>Math.sign(x)*Math.pow(Math.abs(x),.82);return [q(Math.sin(a))*w*r[0],r[1]*(1-2*Math.pow(v,1.15)),q(Math.cos(a))*w*r[2]];}

// ---------------------------------------------------------------- what each work does with the body and the hands
// p is changed; returns nothing. u: how high the tool is, b: the cycle and phase counted together.
const wkAdd=(p,n,i,x)=>{p[n]=p[n].slice();p[n][i]+=x;};
const wkStance=(p,l,r)=>{p.footL=[l[0],0,l[1],0];p.footR=[r[0],0,r[1],0];};
const wkBody=(p,{hip=0,fwd=0,side=0,spine=0,chest=0,turn=0,head=0,look=0})=>{wkAdd(p,'hip',1,hip);wkAdd(p,'hip',2,fwd);wkAdd(p,'hip',0,side);wkAdd(p,'spine',0,spine);wkAdd(p,'chest',0,chest);wkAdd(p,'chest',1,turn);wkAdd(p,'head',0,head);wkAdd(p,'head',1,look);};
const wkHold=(p,o,m,tool,q)=>{p.grip={...p.grip,handR:q.g};p.aim=add(q.g,mul(q.d,.5));p.toolA=q.a;p.toolF=q.f;p.toolS=m.k;};
// Eyes on a place: neck and head turn against whatever the trunk does.
function wkLook(p,o,m,at){const K=skeleton(o,p,WK_I),d=sub(at,K.j.skull),[x,y,z]=K.f.chest.map(e=>dot(e,d)),yaw=clamp(Math.atan2(x,Math.max(z,.05)),-1,1),pitch=clamp(Math.atan2(-y,Math.hypot(x,z)),-.5,1.2);
  p.neck=[.32*pitch+.3*p.neck[0],.45*yaw,p.neck[2]];p.head=[.28*pitch+.3*p.head[0],.45*yaw+.3*p.head[1],p.head[2]];}

// Hands that would have to go further than an arm does stay nearer, and the tool with them.
function wkNear(p,o,m){const K=skeleton(o,p,WK_I),d=unit(sub(p.aim,p.grip.handR));let g=p.grip.handR;
  for(let i=0;i<4;i++)for(const [n,at] of[['R',0],['L',p.both]]){if(at==null)continue;const to=sub(K.j['shoulder'+n],add(g,mul(d,at))),e=len(to)-.96*m.arm;if(e>0)g=add(g,mul(unit(to),e));}
  p.grip={...p.grip,handR:g};p.aim=add(g,mul(d,.5));}

// Haft and hands go past the right side of the head and its hat, never through it and not across the face. Grows from nothing, so nothing jumps.
function wkClear(p,o,m){for(let i=0;i<3;i++){const K=skeleton(o,p,WK_I),R=K.h*(o.hat==='none'?.5:.62),c=K.j.head,g=p.grip.handR,t=unit(sub(p.aim,g)),A=p.toolA,lo=p.toolButt??-.19*p.toolS;let need=0;
  const see=q=>{const d=sub(q,c),face=step(0,.6*R,d[2])*(1-step(2.4*R,3.4*R,d[2]))*step(-1.5*R,-.7*R,d[1])*(1-step(R,1.7*R,d[1]));need=Math.max(need,(R+.012-len(d))*1.3,(d[0]+1.1*R)*face*.8);};
  for(let k=0;k<=8;k++)see(add(g,mul(t,mix(lo,A,k/8))));see(K.j.handL);
  if(need<=1e-4)break;const to=[-need,0,0];p.grip={...p.grip,handR:add(g,to)};p.aim=add(p.aim,to);}}

// ---------------------------------------------------------------- the three blows at a station: how the body is at the hit and wound up
// hip [side,up,forward] in leg lengths; pelvis, spine, chest [bow, turn]; hand: where the right hand is wound up and over what it goes there,
// in arm lengths from the middle of the right and left shoulders; angle: the tool wound up (0 forward, 1.57 up); both: the left hand along the haft.
const WK_BLOW={
  hammer:{tool:'hammer',time:1.1,blow:.66,quick:1,give:.7,feet:[[.12,.19],[.15,-.19]],heel:.18,
    keys:[[0,0,2.6],[.11,.17],[.24,.08],[.56,.58],[.84,.96],[1,1,0]],
    hit:{hip:[0,-.085,.0],pelvis:[.08,.08],spine:[.25,.06],chest:[.1,.08]},top:{hip:[-.045,-.04,-.045],pelvis:[.03,-.22],spine:[.14,-.14],chest:[0,-.24]},
    dir:[.1,-.22,1],angle:2.35,lean:-.12,hand:[-.86,.46,-.02],via:[-.68,.2,.82],slide:0},
  dig:{tool:'hoe',thrown:.35,open:2,time:1.8,blow:.56,quick:1.45,give:1,feet:[[.17,.26],[.18,-.22]],heel:.22,
    keys:[[0,0,0],[.27,0,0],[.47,.24],[.56,.17],[.78,.66],[.93,.97],[1,1,0]],
    hit:{hip:[0,-.14,-.03],pelvis:[.14,.1],spine:[.3,.05],chest:[.12,.08]},top:{hip:[-.06,-.09,-.035],pelvis:[.08,-.34],spine:[.19,-.18],chest:[.06,-.28]},
    dir:[-.16,-.72,.68],angle:2.6,lean:-.3,hand:[-.45,.66,.34],via:[-.26,.36,.92],slide:.05,both:[-.09,-.13],haft:.63},
  chop:{tool:'axe',time:2,blow:.66,quick:1.5,weigh:1.45,give:1,feet:[[.21,.24],[.24,-.23]],heel:.26,
    keys:[[0,0,0],[.13,0,0],[.28,.2],[.39,.11],[.64,.6],[.86,.95],[1,1,0]],
    hit:{hip:[0,-.17,-.11],pelvis:[.24,.09],spine:[.2,.06],chest:[.02,.08]},top:{hip:[-.07,-.06,-.04],pelvis:[.03,-.3],spine:[.05,-.18],chest:[-.05,-.24]},
    dir:[.06,-.14,.99],angle:2.95,lean:-.4,hand:[-1,.9,.1],via:[-.9,.66,.85],slide:.1,both:[-.055,-.11],haft:.38}};
const wkBez=(a,c,b,v)=>a*(1-v)*(1-v)+2*c*v*(1-v)+b*v*v;
function wkBlow(p,o,b,m,q,kind,spot,clock){const S=WK_BLOW[kind],s=m.k,C=wkChain(o,b,S.time,S.blow,S.keys,S.quick,clock,S.weigh),bad=C.bad,raw=step(.45,.92,bad) /* what shows: nothing in a practised hand */,V=n=>clamp(C.v(n),-.1,1.25),vh=V('hips'),vt=V('trunk'),va=V('arm'),vf=V('fore'),vw=V('tool');
  wkStance(p,...S.feet);const give=C.give*S.give,at=(n,i,v)=>mix(S.hit[n][i],S.top[n][i],v),more=1+.18*raw;
  const body=(p,vh,vt,give)=>{for(const n of['hip','pelvis','spine','chest'])p[n]=p[n].slice();for(let i=0;i<3;i++)p.hip[i]+=at('hip',i,vh);p.hip[1]-=.04*give;
    for(const [n,v] of[['pelvis',vh],['spine',vt],['chest',vt]]){p[n][0]+=at(n,0,v)*(n==='pelvis'?1:more);p[n][1]+=at(n,1,v)*(1-.8*raw*clamp(v,0,1));}p.spine[0]+=.05*give;p.chest[0]+=.07*give;
    // a beginner still opens the trunk and straightens the knees on the way up, the weight going back before it drops
    const open=raw*clamp(vt,0,1)*(S.open??1),legs=raw*clamp(vh,0,1)*(S.open??1);p.spine[0]-=.13*open;p.chest[0]-=.1*open;p.hip[1]+=.06*legs;p.hip[2]-=.045*legs;
    const thrown=raw*(1-clamp(vt,0,1));const far=S.thrown??1;p.spine[0]+=.1*far*thrown;p.chest[0]+=.08*far*thrown;p.hip[2]+=.05*far*thrown;p.hip[1]-=.02*thrown;};
  // the tool: its length from the hand, where it lies at the hit, and where the hand is then
  const full=(TOOLS[S.tool].a+.022*bad*wkOwn(o,404,b))*s,f=TOOLS[S.tool].f*s,d0=unit(S.dir),sp=add(spot,wkStray(o,b)),g0=wkHandFor(sp,d0,full,f);
  // at the hit the knees and hips bring the hands to their place: what that asks is found once and fades as the body winds up
  const low={...p};body(low,0,0,0);low.grip={...p.grip,handR:g0};low.aim=add(g0,mul(d0,.5));if(S.both)low.both=S.both[0]*s;wkReach(low,o,m,.4);
  const ref={...p};body(ref,0,0,0);const need=1-clamp(vt,0,1),extra=n=>low[n].map((x,i)=>(x-ref[n][i])*need);const add4=['hip','spine','chest','head'].map(n=>[n,extra(n)]);
  body(p,vh,vt,give);for(const [n,d] of add4)p[n]=p[n].map((x,i)=>x+d[i]);
  // the front heel comes up as the weight goes back
  p.footL=p.footL.slice();p.footL[3]+=S.heel*clamp(vh,0,1);
  // hand and tool: the height of the hand goes with the upper arm, its reach with the forearm, the lie of the tool with the wrist
  const K=skeleton(o,p,WK_I),mid=mul(add(K.j.shoulderR,K.j.shoulderL),.5),here=v=>add(mid,app(K.f.chest,mul(v,m.arm))),U=here(add(S.hand,[.06*lot(o,405,C.n)*TUNE.vary+-raw*(.08+.14*lot(o,407,C.n)),.07*lot(o,406,C.n)*TUNE.vary-.55*raw,.5*raw])),via=here(add(S.via,[-.2*raw,-.4*raw,0]));
  const g=g0.map((x,i)=>wkBez(x,via[i],U[i],i===1?va:vf));
  const th0=Math.atan2(d0[1],d0[2]),wrist=mix(vw,va,raw),th=th0+(S.angle*(1-.62*raw)-th0)*wrist,x=mix(d0[0],S.lean-raw*(.2+.2*lot(o,408,C.n)),clamp(wrist,0,1)),r=Math.sqrt(1-x*x),d=[x,Math.sin(th)*r,Math.cos(th)*r];
  const a=full-S.slide*s*clamp(va,0,1);wkHold(p,o,m,S.tool,{g,d,a,f});if(S.haft){p.both=(mix(S.both[0],S.both[1],clamp(va,0,1))-.01*bad*wkOwn(o,408,b))*s;p.toolButt=a-S.haft*s;p.hands={L:{on:true}};}
  // a beginner looks for their balance after the blow
  const sway=raw*step(.02,.14,C.s)*(1-step(.5,.95,C.s))*Math.sin(TAU*(C.s-.02)/.55)*TUNE.weight;p.hip[0]+=.09*sway;p.spine[2]+=.2*sway;p.chest[2]+=.1*sway;p.spine[0]-=.16*Math.abs(sway);
  // and the front foot is lifted and set down again
  p.footL=p.footL.slice();p.footL[1]+=.07*raw*Math.sin(Math.PI*clamp((C.s-.16)/.4,0,1));
  wkNear(p,o,m);return C;}

const WORK={
  hammer(p,o,b,m,u,q,clock){const s=m.k,bad=wkSkill(o),C=wkBlow(p,o,b,m,q,'hammer',q.piece,clock);
    // the tongs hand: holds still, turns the piece a little every few blows
    const turnIt=step(.0,.5,wkOwn(o,406,b)*.5+.5);p.grip.handL=add(q.grip,[0,.008*s*turnIt*clamp(1-C.v('tool'),0,1)+.006*bad*wkOwn(o,407,b),.004*s*C.give]);
    const end=add(q.piece,[.075*s,-.008*s,0]);p.tongs=end;p.hands={L:{grip:sub(end,p.grip.handL)}};wkReach(p,o,m,.3);wkLook(p,o,m,q.piece);},
  dig(p,o,b,m,u,q,clock){const s=m.k,C=wkBlow(p,o,b,m,q,'dig',q.spot,clock),
      // the blade is in the ground: a pull toward the body drags the earth, then it is levered out
      pull=step(.04,.36,C.s)*(1-step(.4,.72,C.s));p.grip.handR=add(p.grip.handR,[-.01*s*pull,.008*s*pull,-.085*s*pull]);p.aim=add(p.aim,[-.01*s*pull,.008*s*pull,-.085*s*pull]);
    p.hip=p.hip.slice();p.hip[2]-=.05*pull;p.hip[1]-=.015*pull;p.spine=p.spine.slice();p.spine[0]-=.1*pull;wkNear(p,o,m);wkLook(p,o,m,q.spot);},
  chop(p,o,b,m,u,q,clock){wkBlow(p,o,b,m,q,'chop',q.spot,clock);wkLook(p,o,m,q.spot);},
  saw(p,o,b,m,u,q,clock){const s=m.k,bad=wkSkill(o),x=b-Math.floor(b),n=Math.floor(b);wkStance(p,[.14,.2],[.16,-.2]);
    // pushed from the shoulder, strong and slower; drawn back light and quicker. Now and then the dust is blown off or the saw is set anew.
    const r=lot(o,440,n),blow=r>.45?step(.56,.68,x)*(1-step(.86,.98,x)):0,set=r<-.45?step(.6,.72,x)*(1-step(.84,.97,x)):0,
      v=wkCurve([[0,.03,.4],[.08,.09],[.25,.5],[.45,.93],[.57,1,0],[.74,.62],[.9,.08],[1,.03,.4]],x),lead=wkCurve([[0,.1,1.2],[.12,.4],[.4,1,0],[.62,.75],[.82,.05],[1,.1,1.2]],x),
      jerk=bad*.02*Math.sin(TAU*x*3)*bump(x-.3,.14),reach=1-.16*bad*(.5+.5*lot(o,409,n));
    wkBody(p,{hip:-.09-.025*lead,fwd:-.07+.16*lead,spine:.36+.24*lead+.12*blow,chest:.1+.11*lead+.06*blow,turn:-.34+.5*lead,head:-.02+.1*bad,look:-.06});
    p.shoulderR=[.03-.08*v,-.11+.22*v];const d=unit([.15+.05*bad*wkOwn(o,410,b),-.66,.74]),A=(.2+(.16-.32*v)*reach+jerk)*s,a=.2*s,f=TOOLS.saw.f*s,
      g=add(wkHandFor(add(q.cut,[.012*bad*wkOwn(o,411,b),0,0]),d,A,f),[-.02*s*set,.07*s*set,0]);
    wkHold(p,o,m,'saw',{g,d,a,f});p.grip.handL=[.1*s,q.top+.016*m.hand+.004+.012*s*blow,q.z-.035*s+.02*s*blow];p.hands={L:{flat:[[-.3,0,1],[0,-1,0]]}};
    wkReach(p,o,m,.6);wkLook(p,o,m,add(q.cut,[0,.05*s*(1-blow),0]));p.neck=add(p.neck,[.25*blow,0,0]);},
  tend(p,o,b,m,u,q,clock){const s=m.k,bad=wkSkill(o),x=b-Math.floor(b),n=Math.floor(b);wkStance(p,[.1,.16],[.12,-.18]);
    // the heels of the hands press down and away with straight arms, then fold the far edge back with bent elbows and give the dough a quarter turn
    const K=[[0,.3,-2],[.14,.04],[.3,.06],[.48,.55],[.66,1,0],[.76,.92],[.9,.55],[1,.3,-2]],at=d=>wkCurve(K,((x+d)%1+1)%1),v=[at(-.04-.07*bad),at(.04+.07*bad)],push=(v[0]+v[1])/2,
      rock=at(.05),uneven=v[0]-v[1],side=wkOwn(o,412,b)*.4,
      // some rounds the dough is lifted and slapped down, in others a hand goes for flour
      r=lot(o,421,n),beat=r>.4||r<-.4?wkCurve([[0,0,0],[.06,0,0],[.26,1,0],[.34,.92],[.46,0,0],[1,0,0]],x):0,slap=r>.4?beat:0,dust=r<-.4?beat:0;
    wkBody(p,{hip:-.07-.004*rock,fwd:-.035+.012*rock-.008*slap,side:.006*uneven+.004*side,spine:.25+.007*rock-.04*slap,chest:.1+.004*rock,turn:.3*uneven+side*.14+.2*dust,head:.02*bad,look:0});
    p.shoulderL=[.02*(1-v[1]),.09*(v[1]-.5)];p.shoulderR=[.02*(1-v[0]),.09*(v[0]-.5)];
    const off=wkStray(o,b),lift=.15*s*slap,top=q.top+s*(.05-.018*clamp(push,0,1))+lift,y=top+.014*m.hand;
    p.dough={at:add(q.dough,[0,0,-.03*s*(1-push)]),top,press:clamp(push,0,1),up:lift,turn:(n+step(.08,.36,x))*Math.PI/2};
    p.grip={...p.grip};for(const [w,sx] of[[0,-1],[1,1]]){const hand=w?'handL':'handR',u=clamp(v[w],0,1),fold=(1-u)*(1-u);
      p.grip[hand]=[sx*(.06*s+.04*s*fold)+off[0]*.5,y+.085*s*fold*(1-step(0,.22,slap))*step(.2,.9,1-push),q.z-.155*s+.14*s*u+off[2]*.5-.02*s*slap];}
    // slapped, the dough goes up with the hands that hold it
    const held=clamp(slap*9,0,1),mean=(p.grip.handR[2]+p.grip.handL[2])/2;p.dough.at=[p.dough.at[0],p.dough.at[1],mix(p.dough.at[2],mean+.02*s,held)];
    if(dust>0){const pile=[-.17*s,q.top+.04*s,q.z+.06*s],g=p.grip.handR;p.grip.handR=add(mixv(g,pile,dust),[0,.05*s*Math.sin(Math.PI*clamp(dust,0,1))+.012*s*dust*Math.sin(TAU*x*9),0]);}
    p.hands={R:{flat:[[.18,-.14-.5*slap,1],[0,-1,-.12]]},L:{flat:[[-.18,-.14-.5*slap,1],[0,-1,-.12]]}};if(dust>.5)p.hands.R={curl:.6};
    wkReach(p,o,m,0);wkLook(p,o,m,add(q.dough,[0,0,-.03*s]));},
  sew(p,o,b,m,u,q,clock){const s=m.k,bad=wkSkill(o),h=b-ACTIONS.sew.blow,n=Math.floor(h),x=h-n,sec=clock+30*(lot(o,4)+1);wkStance(p,[.07,.07],[.08,-.05]);
    // the needle goes through, the arm draws the thread out to its length, comes back slower and seeks the place; the thread gets shorter until a new one is taken
    const w=wkCurve([[0,0,0],[.07,.04],[.36,1,0],[.47,.94],[.76,.16],[.88,.09],[1,0,0]],x),seek=bump(x-.86,.07)*(1+bad),
      len=mix(.48,.22,((n+Math.floor((lot(o,430)+1)*3))%6+6)%6/5)*(1-.25*bad*(lot(o,431,n)+1)/2),
      // now and then the work is held away to be looked at
      see=lot(o,432,n)>.45?step(.2,.46,x)*(1-step(.66,.93,x)):0,away=[0,.09*s*see,.09*s*see],breath=Math.sin(sec*1.9);
    wkBody(p,{spine:.05+.014*breath-.06*see,chest:.06+.04*bad+.02*breath,turn:-.15*w+.02*drift(o,433,sec*.7),side:-.022*w+.012*drift(o,434,sec*.45),hip:-.006*breath-.008*w,fwd:-.012*w});
    p.shoulderR=[.045*w+.006*breath,-.03*w];p.shoulderL=[.006*breath,0];
    const sp=add(add(q.stitch,away),mul(wkStray(o,b),.55)),d=unit(mixv([.72,-.34,.3],[.9,.2,-.1],clamp(w,0,1))),a=TOOLS.needle.a*s,
      arc=add(mul([-.58,.56,.6],len*s*w),[.006*s*seek*Math.sin(TAU*x*7),.006*s*seek*Math.cos(TAU*x*7),.35*len*s*Math.sin(Math.PI*clamp(w,0,1))]),g=add(wkHandFor(sp,d,a,0),arc);
    wkHold(p,o,m,'needle',{g,d,a,f:0});
    // the left hand turns the cloth on between the stitches
    const roll=drift(o,435,h*.9)+.5*Math.sin(TAU*x);p.grip.handL=add([.085*s+.012*s*roll*Math.sin(Math.PI*x),q.stitch[1]-.018*s+.014*s*Math.sin(Math.PI*x)**2+.006*bad*wkOwn(o,413,b),q.stitch[2]-.008],away);
    p.stitch={at:add(q.stitch,away),need:sp,slack:1-w};p.hands={L:{grip:[-.9,.25+.3*roll,.2]},R:{grip:d}};
    wkNear(p,o,m);wkLook(p,o,m,mixv(add(q.stitch,away),add(g,mul(d,a)),.6*clamp(w,0,1)));p.neck=add(p.neck,[.14+.1*bad-.1*see,0,0]);p.head=add(p.head,[.1-.1*see,.04*drift(o,436,sec*.5),.05*see]);},
  haul(p,o,b,m,u,q,clock){const s=m.k,t=o.phase,w=TUNE.weight,n=Math.floor(b),x=b-n,
    // now and then the sack is hitched up with a jerk from the knees
    on=lot(o,441,n)>.2?1:0,dip=on*bump(x-.3,.1),jerk=on*bump(x-.52,.09);
    wkBody(p,{spine:-.21+.02*Math.cos(4*Math.PI*(t-.12))-.07*jerk,chest:-.14,head:.3,hip:-.012+(-.05*dip+.025*jerk)*w});wkAdd(p,'pelvis',0,-.06);for(const n of['footL','footR']){p[n]=p[n].slice();p[n][0]+=.055;}
    p.shoulderL=[-.08,.01];p.shoulderR=[-.08,.01];
    const K=skeleton(o,p,WK_I),r=[.108*s*Math.min(1.25,m.w),.108*s,.062*s],stout=(OUTFITS[o.outfit].plate?.03:OUTFITS[o.outfit].mail?.022:.008)+.012*Math.max(0,m.w-1);
    // the sack comes a moment after the body: it sinks as each step lands and swings a little to the side
    let at=add(add(K.j.chest,app(K.f.chest,[0,-.27*m.T,m.D+.096*s+stout+.07*Math.max(0,K.wide-m.w)])),[.012*s*w*Math.sin(TAU*(t-.2)),s*w*(-.017*Math.cos(4*Math.PI*(t-.17))-.012*dip+.055*jerk),.008*s*jerk]);
    // hands under the bottom of the sack, on its outer side
    for(const [e,sx] of[['handR',-1],['handL',1]]){const shy=len(sub(K.j['shoulder'+e.slice(-1)],add(at,app(K.f.chest,wkSackAt(r,.93,sx*1.15)))))-.9*m.arm,at0=wkSackAt(r,.93,sx*(1.15+Math.min(.75,14*Math.max(0,shy)))),out=unit([at0[0]/r[0]**2,-.7/r[1],at0[2]/r[2]**2]);p.grip={...p.grip,[e]:add(at,app(K.f.chest,add(at0,mul(out,.018*m.hand))))};}
    // short arms hold the sack closer
    let near=[0,0,0];const z=K.f.chest[2];for(let i=0;i<5;i++)for(const e of['R','L']){const d=sub(K.j['shoulder'+e],add(p.grip['hand'+e],near)),over=Math.max(0,len(d)-.98*m.arm);near=add(near,add(mul(unit(d),.8*over),mul(K.f.chest[1],.5*over)));
      near=sub(near,mul(z,Math.min(0,dot(near,z)+.006)));} // never back into the body: up instead
    at=add(at,near);for(const e of['handR','handL'])p.grip[e]=add(p.grip[e],near);p.load={at,f:K.f.chest,r};
    p.hands={R:{flat:[app(K.f.chest,[.75,.25,.6]),app(K.f.chest,[.55,.8,-.2])]},L:{flat:[app(K.f.chest,[-.75,.25,.6]),app(K.f.chest,[-.55,.8,-.2])]}};}};

// Bends the knees, and the back up to `most`, until both arms reach what they hold; smooth, as it only adds what is missing.
function wkReach(p,o,m,most=1.1){const R=p.grip&&p.grip.handR;if(!R)return;const L=p.grip.handL||(p.both!=null&&p.aim?add(R,mul(unit(sub(p.aim,R)),p.both)):null);
  for(const n of['hip','spine','chest','head'])p[n]=p[n].slice();let bent=0;const deep=most<1?1:.4,on=most<1?.55:.25;
  for(let i=0;i<9;i++){const K=skeleton(o,p,WK_I),e=Math.max(len(sub(K.j.shoulderR,R))-.95*m.arm,L?len(sub(K.j.shoulderL,L))-.95*m.arm:0);if(e<=0)break;const add1=Math.min(most-bent,e*(most<1?1.6:3));if(add1>0){bent+=add1;p.spine[0]+=add1*.7;p.chest[0]+=add1*.3;p.head[0]-=add1*.35;}p.hip[1]=Math.max(Math.min(p.hip[1],-.34),p.hip[1]-e*deep);p.hip[2]=Math.min(Math.max(p.hip[2],.16),p.hip[2]+e*on);}}

// ---------------------------------------------------------------- weight: what is carried bends the back and shortens the breath
const LOAD={backpack:{w:1,fwd:.23},basket:{w:.8,fwd:.19},sack:{w:1.2,fwd:.12,side:1,right:1},shield:{w:.45,fwd:.05}};
const burdenTempo=o=>o.action==='haul'?.86:ACTIONS[o.action].speed&&LOAD[o.carry]?1-.1*LOAD[o.carry].w:1;
// The step under a load is shorter too; the walking code has to multiply the stride by this.
const burdenStride=o=>ACTIONS[o.action].speed&&LOAD[o.carry]?1-.14*LOAD[o.carry].w:1;
function wkCarry(p,o,clock){const l=LOAD[o.carry];if(!l)return;for(const n of['hip','spine','chest','head','handL','handR','pelvis'])p[n]=p[n].slice();
  const moving=!!ACTIONS[o.action].speed,m=moving?1:.55;p.spine[0]+=l.fwd*.75*m;p.chest[0]+=l.fwd*.35*m;p.head[0]-=l.fwd*.6*m;p.hip[1]-=.014*l.w*m;
  if(l.side){p.spine[2]-=.09*m;p.chest[2]-=.05*m;p.head[2]+=.07*m;p.hip[0]+=.012*m;}
  if(moving)for(const [n,k] of[['handL',l.side?.85:.8],['handR',l.side?.45:.8]])p[n][2]=.1+(p[n][2]-.1)*(1-(1-k)*Math.min(1,l.w));
  // now and then a hand goes to the strap and hitches it up
  if(!ACTIONS[o.action].tool&&!o.talk){const x=clock/6.3+lot(o,420),i=Math.floor(x),f=x-i,on=step(.05,.2,f)*(1-step(.32,.48,f))*step(-.1,.4,lot(o,421,i))*Math.min(1,TUNE.vary),hand=l.right||lot(o,422,i)<0?'handR':'handL';
    if(on>0){const tug=.07*bump(f-.26,.035);p[hand]=mixv(p[hand],[-.16,-.14+tug,.34],on);p.spine[0]-=.05*bump(f-.27,.05)*on;}}}

// One limit for the bow of the back, whatever feelings, load and work add up to: what is over it the hips and knees do, and the neck keeps the head up.
const wkSoft=(x,a,b)=>x>a?a+(b-a)*(1-Math.exp((a-x)/(b-a))):x;
function wkUpright(p,o,m){const bow=p.pelvis[0]+p.spine[0]+p.chest[0],over=bow-wkSoft(bow,.85,1.05),neck=bow-over+p.neck[0]+p.head[0],high=neck-wkSoft(neck,.6,1);
  if(over>0){const all=['pelvis','spine','chest'].reduce((a,n)=>a+Math.max(0,p[n][0]),0);for(const n of['pelvis','spine','chest'])if(p[n][0]>0){p[n]=p[n].slice();p[n][0]-=over*p[n][0]/all;}p.hip=p.hip.slice();p.hip[1]-=.14*over;}
  if(high>0){p.neck=p.neck.slice();p.neck[0]-=high*.7;p.head=p.head.slice();p.head[0]-=high*.3;}
  if(over>0)wkReach(p,o,m,0);}
function worked(p,o,b,clock){const A=ACTIONS[o.action],kind=o.action;
  if(!A.work){wkCarry(p,o,clock);if(LOAD[o.carry]&&A.speed)wkUpright(p,o,bodyOf(o));return;}
  const m=wkMeasures(o),q=BENCH[kind](m);p.bench={kind,...q};p.hands=null;WORK[kind](p,o,b,m,0,q,clock);wkUpright(p,o,m);if(WK_BLOW[kind]){wkClear(p,o,m);wkNear(p,o,m);}}

// ---------------------------------------------------------------- a blow with a sword: from guard over the shoulder, a step into it, through past the body, back by a lower way
const STRIKE_T=1.25,STRIKE_AT=.5,
  // the swing: 0 guard, 1 wound up, -1 the end of the follow-through; time in seconds from the hit, each part reads it that much early
  STRIKE_SWING=[[-.625,0],[-.52,-.04],[-.26,.97],[-.15,1.07,0],[0,-.3,-10],[.13,-1.04],[.2,-.82],[.31,-.56],[.43,-.2],[.55,0],[.625,0]],
  STRIKE_LEAD={hips:.085,trunk:.055,arm:.02,fore:0,tool:-.02},
  STRIKE_POSE={ // [guard, wound up, through]
    hip:[[0,-.065,0],[-.07,-.04,-.1],[.05,-.12,.2]],pelvis:[[0,0,0],[.02,-.34,0],[.1,.3,0]],spine:[[.05,-.05,0],[-.04,-.2,0],[.24,.08,0]],chest:[[.02,-.12,0],[-.08,-.38,0],[.1,.14,0]],
    handR:[[.14,-.5,.5],[.5,.34,-.08],[-.36,-.42,.9]],handL:[[.14,-.55,.45],[.12,-.3,.66],[.4,-.7,.2]],tool:[[.1,.8,.5],[.25,.5,-.8],[-.5,-.34,.8]]};
Object.assign(ACTIONS,{
  strike:{time:STRIKE_T,tool:'sword',blow:STRIKE_AT,at(t){const p=rest(),s=(((t-STRIKE_AT)%1+1.5)%1-.5)*STRIKE_T; // -.5 T .. .5 T
    const u=part=>{let x=s+STRIKE_LEAD[part];x=((x+STRIKE_T/2)%STRIKE_T+STRIKE_T)%STRIKE_T-STRIKE_T/2;return wkCurve(STRIKE_SWING,x);},
      pose=(n,v)=>{const [g,up,low]=STRIKE_POSE[n];return mixv(g,v>0?up:low,Math.abs(v));};
    const h=u('hips'),tr=u('trunk');for(const n of['hip','pelvis'])p[n]=pose(n,h);for(const n of['spine','chest'])p[n]=pose(n,tr);
    p.handR=pose('handR',u('arm'));p.handR[2]=mix(p.handR[2],pose('handR',u('fore'))[2],.6);p.handL=pose('handL',u('arm'));p.tool=unit(pose('tool',u('tool')));
    // the hand goes over the shoulder and passes in front of the body; on the way back it takes a lower way
    const v=u('arm'),over=v>0?Math.sin(Math.PI*clamp(v,0,1)):0,across=v<0?Math.sin(Math.PI*clamp(-v,0,1)):0,back=s>.2?Math.sin(Math.PI*step(.2,.55,s)):0;
    p.handR=add(p.handR,[.16*over-.0*across,.22*over-.12*back,.22*over+.3*across+.1*back]);
    // the trunk gives after the cut
    const g=s>0?s/.09*Math.exp(1-s/.09)*TUNE.weight:0;p.hip[1]-=.015*g;p.chest=add(p.chest,[.07*g,0,0]);
    // the front foot steps into the blow and later back, the rear heel turns up with the hips
    const go=(a,b)=>clamp((s-a)/(b-a),0,1),fwd=go(-.3,-.06),home=go(.26,.5),lift=x=>Math.sin(Math.PI*x);
    p.footL=[.07,.085*lift(fwd)+.05*lift(home),.16+.27*(ease(fwd)-ease(home)),-.18*lift(fwd)];
    p.footR=[.11,0,-.18,.55*clamp(-h,0,1)+.12*clamp(h,0,1)];
    // the eyes stay on the one who is struck at
    const yaw=p.pelvis[1]+p.spine[1]+p.chest[1],bow=p.pelvis[0]+p.spine[0]+p.chest[0];p.neck=[-.3*bow,-.48*yaw,0];p.head=[-.35*bow,-.48*yaw,0];return p;}}});
// No blow falls quite where the last one did.
function unlike(p,o,b,plus){const v=TUNE.vary;
    plus('handR',0,.07*v*drift(o,60,b));plus('handR',1,.06*v*drift(o,61,b));plus('handL',1,.05*v*drift(o,62,b*1.4));plus('tool',0,.12*v*drift(o,63,b));plus('spine',0,.05*v*drift(o,64,b));plus('hip',1,-.015*v*(1+drift(o,65,b)));}

// ---------------------------------------------------------------- the works as actions
const wkAct=(time,tool,blow,more)=>({time,tool,blow,work:true,at(){return rest();},...more});
Object.assign(ACTIONS,{
  ...Object.fromEntries(Object.entries(WK_BLOW).map(([k,S])=>[k,wkAct(S.time,S.tool,S.blow)])),
  saw:wkAct(1.35,'saw',.25),
  tend:wkAct(2,'dough',.66),
  sew:wkAct(1.6,'needle',.66),
  haul:wkAct(1.3,'load',null,{duty:.64,speed:2*.21/.64/1.3,at:haulStep})});

// ---------------------------------------------------------------- what stands on the ground or lies in the hands
// A box with sharp edges: the middle and the three half sides, in the figure's own space.
function wkBox(B,name,mat,c,ax,ay,az){const sc=B.sc,faces=[[ax,ay,az],[mul(ax,-1),ay,az],[ay,az,ax],[mul(ay,-1),az,ax],[az,ax,ay],[mul(az,-1),ax,ay]];
  // cut into pieces no longer than a hand, so that what lies on a board meets it in the middle too
  for(const [n,u,v] of faces){const n0=sc.nv,N=B.put(unit(n)),lu=len(u),lv=len(v),nu=Math.max(2,Math.ceil(lu/.03)),nv=Math.max(1,Math.ceil(lv/.03));sc.surf(name,mat,0,0,(y,x,r,k)=>B.put(add(add(c,n),add(mul(u,k/nu*2-1),mul(v,r/nv*2-1)))),{rowsAt:Array.from({length:nv+1},(_,i)=>i/nv*lv*1000),colsAt:Array.from({length:nu+1},(_,i)=>i/nu*lu*1000)});for(let q=n0*8;q<sc.nv*8;q+=8){V[q+3]=N[0];V[q+4]=N[1];V[q+5]=N[2];}}}
// A round block from a to b, closed at both ends; `end` draws the cut faces.
function wkPost(B,name,mat,end,a,b,r0,r1,seg=18,lumpy=0){const sc=B.sc,d=unit(sub(b,a)),x=unit(cross(Math.abs(d[1])<.9?[0,1,0]:[1,0,0],d)),y=cross(d,x),ring=(t,r,A)=>{const k=r*(1+lumpy*(noise(A*5+t*3,a[0]*40+3)-.5));return B.put(add(mixv(a,b,t),add(mul(x,Math.cos(A)*k),mul(y,Math.sin(A)*k))));};
  sc.surf(name,mat,4,seg,(v,A)=>ring(v,mix(r0,r1,v),A));for(const [t,r,n] of[[0,r0,mul(d,-1)],[1,r1,d]]){const n0=sc.nv,N=B.put(n);sc.surf(name,end,3,seg,(v,A)=>ring(t,r*v*(t?1:1),A));for(let q=n0*8;q<sc.nv*8;q+=8){V[q+3]=N[0];V[q+4]=N[1];V[q+5]=N[2];}}}
const wkBlob=(B,name,mat,c,r,axes=WK_I,lump=0,rows=16,cols=24)=>B.sc.surf(name,mat,rows,cols,(v,a)=>{const s=Math.sin(v*Math.PI),y=Math.cos(v*Math.PI),x=Math.sin(a)*s,z=Math.cos(a)*s,k=1+lump*(noise(a*2.2+9,v*7)-.5);return B.put(add(c,add(add(mul(axes[0],x*r[0]*k),mul(axes[1],y*r[1]*k)),mul(axes[2],z*r[2]*k))));});
function wkMats(B){const {sc,c}=B,M=(col,kind,tx,wt)=>sc.mat(col,kind||'cloth',tx,wt),grain=(k,s)=>(u,v,h)=>{h.l+=(noise(u*.05*k,v*.5*k)-.5)*.3+(noise(u*.4,v*.03)-.5)*.12*s;};
  return {wood:M(c.wood,'cloth',grain(1,1)),dark:M(blendc(c.wood,'#241208',.35),'cloth',grain(1,1)),
    cut:M(blendc(c.wood,'#e8c890',.45),'cloth',(u,v,h)=>{const r=(v*11)%1;h.l+=r<.28?-.2:.05;h.l+=(noise(u*.03,v*9)-.5)*.2;}),
    bark:M(blendc(c.wood,'#3a2418',.45),'cloth',(u,v,h)=>{h.l+=(noise(u*.09,v*3)-.5)*.45-(((u/21+noise(u*.02,v*6))%1)<.16?.22:0);}),
    iron:M('#565866','metal',(u,v,h)=>{h.l+=(noise(u*.1,v*9)-.5)*.16;}),steel:M(c.steel,'metal',(u,v,h)=>{h.l+=(noise(u*.05,v*20)-.5)*.1;}),
    hot:M('#ff8a24','cloth',(u,v,h)=>{h.l+=.6+(noise(u*.2,v*30)-.5)*.3;},3),
    earth:M('#6a4a30','cloth',(u,v,h)=>{h.l+=(noise(u*.13,v*40)-.5)*.6;}),clod:M('#4e3424','cloth',(u,v,h)=>{h.l+=(noise(u*.2,v*30)-.5)*.3;}),
    dough:M('#e6cf9c','skin',(u,v,h)=>{h.l+=(noise(u*.03,v*9)-.5)*.14;}),
    flour:M('#efe6cf','cloth',(u,v,h)=>{h.l+=(noise(u*.3,v*30)-.5)*.2;}),
    sacking:M(blendc(c.linen,'#8a6a40',.45),'cloth',(u,v,h)=>{h.l+=(noise(u*.5,v*55)-.5)*.2+(((u+720)%9)<2?-.07:0);}),
    cord:M(c.leather,'leather'),linen:M(blendc(c.linen,c.cloth,.3),'cloth',(u,v,h)=>{h.l+=(noise(u*.05,v*18)-.5)*.12;},1.6),thread:M(c.ribbon,'cloth',null,2)};}
function station(B){const P=B.pose,q=P&&P.bench;if(!q||q.kind==='dig'&&!q.spot)return;const m=wkMeasures(B.o),s=m.k,M=wkMats(B),X=[1,0,0],Y=[0,1,0],Z=[0,0,1],box=(n,mat,c,x,y,z)=>wkBox(B,n,mat,c,[x,0,0],[0,y,0],[0,0,z]);
  if(q.kind==='hammer'){const z=q.z,bh=q.top-.11*s,at=-.02*s;
    wkPost(B,'block',M.bark,M.cut,[at,0,z],[at,bh,z],.1*s,.088*s,22,.14);
    box('anvil',M.iron,[at,bh+.012*s,z],.06*s,.012*s,.046*s);box('anvil',M.iron,[at,bh+.044*s,z],.036*s,.022*s,.028*s);box('anvil',M.iron,[at+.008*s,q.top-.022*s,z],.092*s,.022*s,.04*s);
    wkPost(B,'anvil',M.iron,M.iron,[at-.083*s,q.top-.02*s,z],[at-.17*s,q.top-.012*s,z],.02*s,.004*s,14);
    box('anvil',M.dark,[at+.075*s,q.top+.001,z],.009*s,.0012,.009*s);
    box('hot iron',M.hot,[q.piece[0]+.015*s,q.top+.008*s,q.piece[2]],.062*s,.008*s,.011*s);
    // sparks fly at the blow
    const t=B.o.phase-ACTIONS.hammer.blow;if(t>=0&&t<.09)for(let i=0;i<7;i++){const a=i*2.4+lot(B.o,430,i)*2,r=(.04+.22*t/.09*(.6+.4*hash(i)))*s,v=[Math.cos(a),0,Math.sin(a)*.8],p0=add(q.piece,add(mul(v,r),[0,r*.55-t*t*3,0])),p1=add(p0,mul(add(v,[0,.5,0]),.022*(1-t/.09)*s));B.sc.lock('spark',M.hot,[B.put(p0),B.put(p1)],[B.view[2],B.view[2]],()=>.0028,i,.3);}}
  else if(q.kind==='dig'){const at=q.at;
    wkBlob(B,'earth',M.earth,[at[0],0,at[2]+.01*s],[.12*s,.042*s,.09*s],WK_I,.3);wkBlob(B,'earth',M.earth,[at[0]-.15*s,0,at[2]+.03*s],[.085*s,.045*s,.07*s],WK_I,.4);
    for(let i=0;i<11;i++){const a=i*2.4,r=(.07+.09*hash(i))*s;wkBlob(B,'earth',M.clod,[at[0]+Math.cos(a)*r*1.2,.008*s,at[2]+Math.sin(a)*r*.7+.03*s],[.014*s*(.6+hash(i+2)),.011*s,.013*s],WK_I,.5,6,8);}}
  else if(q.kind==='chop'){const z=q.z;wkPost(B,'block',M.bark,M.cut,[0,0,z],[0,q.stump,z],.105*s,.095*s,24,.12);
    wkPost(B,'log',M.bark,M.cut,[q.spot[0]+.01*s,q.stump,z],[q.spot[0]+.01*s,q.top,z],.057*s,.054*s,18,.18);
    box('log',M.dark,[q.spot[0],q.top+.0005,z],.003,.0014,.04*s);
    for(const [x,dz,a] of[[.17,-.02,.5],[.2,.09,-.4],[-.18,.07,1.1]]){const c=[x*s,.022*s,z+dz*s],d=[Math.cos(a),0,Math.sin(a)];wkPost(B,'log',M.bark,M.cut,sub(c,mul(d,.06*s)),add(c,mul(d,.06*s)),.022*s,.022*s,10,.25);}}
  else if(q.kind==='saw'){const z=q.z,top=q.top,bz=.05*s;
    box('board',M.cut,[.03*s,top-.016*s,z+.005*s],.36*s,.016*s,bz);box('board',M.dark,[q.cut[0],top-.0005,z+.005*s],.004*s,.0014,bz*.8);
    for(const x of[-.24,.3]){const xs=x*s,h=top-.032*s;box('trestle',M.wood,[xs,h-.014*s,z],.018*s,.016*s,.09*s);
      for(const dz of[-1,1])for(const dx of[-1,1])wkPost(B,'trestle',M.wood,M.cut,[xs+dx*.05*s,0,z+dz*.105*s],[xs+dx*.008*s,h-.025*s,z+dz*.065*s],.012*s,.011*s,8);
      for(const dz of[-1,1])wkPost(B,'trestle',M.wood,M.cut,[xs-.033*s,h*.4,z+dz*.092*s],[xs+.033*s,h*.4,z+dz*.092*s],.007*s,.007*s,6);}
    for(let i=0;i<14;i++)wkBlob(B,'earth',M.flour,[q.cut[0]+(hash(i)-.5)*.09*s,.002,z+(hash(i+3)-.5)*.11*s],[.011*s*(.4+hash(i+1)),.004,.009*s],WK_I,.5,4,6);}
  else if(q.kind==='tend'){const z=q.z,top=q.top,d=P.dough;
    box('table',M.wood,[0,top-.014*s,z+.042*s],.24*s,.014*s,.113*s);box('table',M.dark,[0,top-.043*s,z+.042*s],.2*s,.016*s,.08*s);
    for(const dx of[-1,1])for(const dz of[-1,1])box('table',M.wood,[dx*.205*s,(top-.06*s)/2,z+.042*s+dz*.085*s],.016*s,(top-.06*s)/2,.016*s);
    box('table',M.flour,[0,top+.0004,z+.0*s],.15*s,.0009,.09*s);
    const h=d.top-top-d.up;wkBlob(B,'dough',M.dough,[d.at[0],top+d.up+h*.12,d.at[2]],[(.09+.022*d.press)*s,h*.95,(.064+.01*d.press)*s],ry(d.turn),.2);
    wkBlob(B,'dough',M.dough,[-.17*s,top+.012*s,z+.07*s],[.034*s,.028*s,.034*s],WK_I,.15,10,14);
    wkPost(B,'table',M.cut,M.cut,[.135*s,top+.012*s,z-.06*s],[.21*s,top+.012*s,z+.09*s],.012*s,.012*s,10);}
  else if(q.kind==='sew'){const L=B.pose.grip.handL,at=q.stitch,R=add(at,[-.085*s,-.01*s,.004]);
    // the cloth hangs from the left hand past the stitch, in folds, toward the front
    const top=[add(L,[.022*s,.004,.012]),add(L,[-.012*s,.008,.012]),add(at,[.012,0,0]),R],edge=t=>{const x=t*3,i=Math.min(2,Math.floor(x));return mixv(top[i],top[i+1],x-i);};
    for(const [n,off] of[[0,0],[1,-.004]])B.sc.surf('work cloth',M.linen,18,26,(v,a)=>{const t=(a/Math.PI+1)/2,e=edge(t),low=[mix(.075,-.075,t)*s,-.15*s*(1-.25*Math.abs(t-.45)),.055*s];return B.put(add(add(e,mul(low,v)),[0,0,(Math.sin(t*19)*.012+Math.sin(t*7+2)*.006)*v*TUNE.folds+off]));});
    const tail=add(at,mul(sub(P.grip.handR,at),.45));B.sc.lock('thread',M.thread,[B.put(at),B.put(add(tail,[0,-.035*s*P.stitch.slack,0])),B.put(add(P.grip.handR,mul(unit(sub(P.aim,P.grip.handR)),.04*s)))],[B.view[2],B.view[2],B.view[2]],()=>.0016,0,.3);
    for(let i=0;i<5;i++)wkBlob(B,'work cloth',M.thread,add(at,[.012+i*.011*s,-.012-i*.002,.006]),[.0035,.0025,.002],WK_I,0,4,6);}
  else if(q.kind==='haul'&&P.load){const {at,f,r}=P.load,n0=B.sc.nv;
    B.sc.surf('sack load',M.sacking,30,40,(v,a)=>{const e=wkSackAt(r,v,a),k=1+.11*(noise(a*2.6+4,v*7)-.5)+.07*Math.sin(a*11+noise(a*2,v*4)*3)*TUNE.folds*step(.42,.06,v)-.035*bump(v-.5,.05)*noise(a*3,2);return B.put(add(at,app(f,[e[0]*k,e[1],e[2]*k])));});
    // the neck of the sack, gathered and tied, the cloth standing out above the cord
    const neck=add(at,app(f,[0,r[1]*.93,0])),up=(y,x=0)=>add(neck,app(f,[x,y*s,0]));wkPost(B,'sack load',M.sacking,M.sacking,neck,up(.026),.024*s,.015*s,16,.3);
    wkPost(B,'sack load',M.cord,M.cord,up(.019),up(.031),.018*s,.018*s,14);wkPost(B,'sack load',M.sacking,M.sacking,up(.029),up(.066,.012*s),.014*s,.037*s,18,.7);
    wkPost(B,'sack load',M.cord,M.cord,add(up(.024),app(f,[.005,0,.018*s])),add(up(-.03),app(f,[.02*s,0,.04*s])),.0035*s,.0028*s,6)}}
