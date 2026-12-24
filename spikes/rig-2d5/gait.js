'use strict';
// ---------------------------------------------------------------- how legs carry a body: the step, walking, running, tempo and length of step
// A foot on the ground only goes back, at one speed. How much the knee bends over it decides how high the hips are (strode, at the end);
// a foot in the air follows a curve of the knee and of its own place forward. A cycle starts where the right heel lands.
// duty: share of the cycle on the ground; front, back: where the foot lands and leaves, in leg lengths; knee: degrees, while down [share of that
// time, angle] and in the air [share of that time, angle]; give: how much more the knee bends in taking the weight; air: the foot's way forward;
// pitch: heel up (+) or toes up (-) at landing and in the air, rise from where the heel starts to come up to toe-off; arc: the body flies.
const GAITS={
  walk:{duty:.6,time:1.08,front:.4,back:.5,land:-.22,flat:.12,heel:.6,off:.95,air:[[.3,-.24],[.62,.23],[.86,.43]],tip:[[.25,.55],[.62,-.08]],
    knee:[[0,4],[.17,7],[.54,6],[.76,8],[.9,19],[1,38]],give:[.17,12],swing:[[.28,62],[.55,48],[.85,9]],arc:false,lo:0,hi:.37},
  run:{duty:.335,time:.7,front:.22,back:.495,land:.14,flat:.25,heel:.45,off:1.15,air:[[.18,-.6],[.45,-.22],[.74,.35],[.9,.4]],tip:[[.25,1.25],[.55,.55],[.82,0]],
    knee:[[0,22],[.2,33],[.45,38],[.75,28],[1,15]],give:[.4,9],swing:[[.14,62],[.42,94],[.64,90],[.83,46]],arc:true,bulge:.052,lo:.16,hi:.43,float:.11},
  haul:{duty:.64,time:1.3,front:.2,back:.22,land:-.08,flat:.12,heel:.65,off:.55,air:[[.45,-.02]],tip:[[.4,.2],[.8,-.05]],
    knee:[[0,15],[.55,17],[.85,19],[1,30]],give:[.18,10],swing:[[.35,48],[.65,38],[.86,20]],arc:false,lo:0,hi:.37}};
// A smooth curve through knots [x,y] or [x,y,slope]; where no slope is given it follows the neighbours.
const spline=(x,K)=>{let i=1;while(i<K.length-1&&x>K[i][0])i++;const a=K[i-1],b=K[i],h=b[0]-a[0],t=clamp((x-a[0])/h,0,1),m=j=>K[j][2]??(j&&j<K.length-1?(K[j+1][1]-K[j-1][1])/(K[j+1][0]-K[j-1][0]):0);
  return (2*t**3-3*t*t+1)*a[1]+(t**3-2*t*t+t)*h*m(i-1)+(3*t*t-2*t**3)*b[1]+(t**3-t*t)*h*m(i);};
const part1=x=>x-Math.floor(x);
// ---------------------------------------------------------------- changing speed
// o.pace={from,to,at,over}: shares of full speed, from the time `at` (in cycles, the scale of cycle+phase) on, over `over` cycles; missing: 1.
// paceSum is its integral, exact: the ground has gone by paceSum cycles' worth of full speed. Nothing is remembered.
const paceOf=(o,t)=>{const P=o.pace;return P?mix(P.from,P.to,ease(clamp((t-P.at)/P.over,0,1))):1;};
const paceSum=(o,t)=>{const P=o.pace;if(!P)return t;const x=(t-P.at)/P.over;return P.from*t+(P.to-P.from)*P.over*(x<=0?0:x<1?x*x*x-x*x*x*x/2:x-.5);};
const paceMean=(o,a,b)=>(paceSum(o,b)-paceSum(o,a))/(b-a);
const paceSize=(o,t)=>o.pace?step(0,.8,paceMean(o,t-.3,t+.3)):1; // how much of a walker is in the body
// A natural time to get from one speed to another, in cycles, and the phase at which setting out looks best.
const paceTime=(o,from,to)=>clamp((.95+.35*Math.abs(to-from))*(1+.12*trait(o,59)+.25*oldOf(o)),.9,1.7);
const startPhase=action=>(GAITS[action].duty+.42)%1; // a foot leaves a moment after the body has begun to fall forward
// ---------------------------------------------------------------- one leg
// One leg at moment b: where in its own cycle it is (u, from its landing) and the shape of its step. mood, from what is felt (state.js): duty added
// to the time on the ground, give, heel, stiff, and a hurt leg (side, d) that is down for a shorter time while the sound one stays longer.
// The way on the ground is always as long as the time on it asks, so that it goes at the speed of the ground and does not slide.
function gaitLeg(action,side,b,mood){const G=GAITS[action],M=mood||{},d=Math.min(3,M.d||0),hurt=M.side===side,cut=hurt?G.duty*.15*d:0,
  D=clamp(G.duty-cut+(M.duty||0)+(d&&!hurt?.05*d:0),G.duty*.58,G.duty+.15),more=(G.front+G.back)*(D/G.duty-1);
  return {G,u:part1(b+(side==='R'?0:.5)-.6*cut),D,front:G.front+.45*more,back:G.back+.55*more,give:(M.give??1)*(hurt?.4:1),heel:M.heel||0,
    stiff:hurt?.2*d:M.stiff||0,soft:hurt?d:0};}
// The foot by the plain pattern: [forward, lift as a marker for the air (stepped and felt raise or lower it), pitch, size of this step].
// With a changing pace (o, at time t): on the ground it goes back exactly with the ground, where it lands follows from the speed over its time
// there, and in the air it goes from where it left to where it will land; at pace 0 both stand side by side.
function footAt(l,u,o,t){const {G,D,front,back}=l,soft=1-.18*l.soft,down=v=>((G.land+l.heel)*(1-step(0,G.flat,v))+G.off*clamp((v-G.heel)/(1-G.heel),0,1)**2)*soft,
    way=front+back,rate=way/D,paced=o&&o.pace,t0=paced?t-u:0,over=c=>paced?paceMean(o,c,c+D):1,m0=over(t0);
  if(u<D){const v=u/D;return [paced?front*m0-rate*(paceSum(o,t)-paceSum(o,t0)):front-way*v,0,down(v)*m0,m0];}
  const w=(u-D)/(1-D),dz=-rate*(1-D),dp=Math.min(2,2*G.off/(1-G.heel)*(1-D)/D),m1=over(t0+1);
  let z=spline(w,[[0,-back,dz],...G.air,[1,front,dz]]),size=1,gate=1;
  if(paced){ // the full step, made as big as this one is, and bent at both ends to meet the ground
    const ms=(m0+m1)/2,w2=w*w,w3=w2*w,from=-back*m0,to=front*m1;size=mix(m0,m1,w);gate=clamp(Math.max(m0,m1,Math.abs(to-from)/way)/.6,0,1);
    z=ms*z+(2*w3-3*w2+1)*(from+ms*back)+(3*w2-2*w3)*(to-ms*front)+(w3-2*w2+w)*(dz*(paceOf(o,t0+D)-ms))+(w3-w2)*(dz*(paceOf(o,t0+1)-ms));}
  return [z,.1*Math.sin(Math.PI*w)*(1-.2*l.soft),spline(w,[[0,down(1),dp],...G.tip.map(([x,y])=>[x,y*soft]),[1,down(0),0]])*size,size,gate];}
// How far the knee is bent at u, in radians: one curve round the whole cycle.
function kneeAt(l,u){const {G,D}=l,w=TUNE.weight,[at,more]=G.give,K=[...G.knee.map(([v,a])=>[v*D,a]),...G.swing.map(([v,a])=>[D+v*(1-D),a])];
  const last=K[K.length-1],K2=[[last[0]-1,last[1]],...K,[1,K[0][1]],[1+K[1][0],K[1][1]]];
  return Math.max(4,6+(spline(u,K2)-6)*(1-l.stiff)+more*w*l.give*bump(u/D-at,at*.9))*RAD;}
Object.assign(ACTIONS,{
  walk:{time:GAITS.walk.time,duty:GAITS.walk.duty,speed:(GAITS.walk.front+GAITS.walk.back)/GAITS.walk.duty/GAITS.walk.time,at(t,o,b){const p=rest(),c=Math.cos(TAU*t),s=Math.sin(TAU*t);
    legsAt(p,'walk',t,o,b);
    // over the standing leg; the pelvis goes with the forward leg and sinks a little on the side of the free one, the chest turns against it, the head stays
    p.hip=[-.024*s,0,0];p.pelvis=[.01,.09*c,-.085*s];p.spine=[.035,-.09*c,.055*s];p.chest=[0,-.09*c,.03*s];p.head=[-.04,.09*c,0];
    // a hanging arm swings against the leg: nearly straight behind, bent in front
    const f=Math.cos(TAU*(t-.04)),fw=.5-.5*f;
    for(const [n,q] of[['R',fw],['L',1-fw]]){p['hand'+n]=[.08-.03*q,mix(-1.04,-.87,q)-.015*Math.sin(Math.PI*q),mix(-.52,.4,q)];p['shoulder'+n]=[0,.035*(q-.5)];}
    p.hands={R:{curl:.25},L:{curl:.25}};return paced(p,o,b);}},
  run:{time:GAITS.run.time,duty:GAITS.run.duty,speed:(GAITS.run.front+GAITS.run.back)/GAITS.run.duty/GAITS.run.time,at(t,o,b){const p=rest(),c=Math.cos(TAU*t),s=Math.sin(TAU*t);
    legsAt(p,'run',t,o,b);
    // the whole body leans from the ankles (the feet land little ahead and leave far behind), the back stays straight
    p.hip=[-.012*s,0,0];p.pelvis=[.155,.15*c,-.05*s];p.spine=[.045,-.12*c,.035*s];p.chest=[0,-.21*c,.015*s];p.head=[-.15,.18*c,0];
    // bent arms drive: the hand from beside the hip up to before the breast, a little across, the elbow far back
    const f=Math.cos(TAU*(t-.04)),fw=.5-.5*f;
    for(const [n,q] of[['R',fw],['L',1-fw]]){p['hand'+n]=[mix(.14,-.04,q),mix(-.74,-.24,q)-.12*Math.sin(Math.PI*q),mix(-.12,.69,q)];p['shoulder'+n]=[.03*(q-.5),.11*(q-.5)];}
    p.hands={R:{curl:.65},L:{curl:.65}};return paced(p,o,b);}}});
function legsAt(p,action,t,o,b){p.beat=b??t;const mood=o&&moodOf(o);for(const side of['L','R']){const l=gaitLeg(action,side,t,mood),f=footAt(l,l.u);p['foot'+side]=[0,f[1],f[0],f[2]];}}
// Slow or standing, the arms hang and the trunk is still.
function paced(p,o,b){if(!o||!o.pace)return p;const g=paceSize(o,b),r=rest();
  for(const n of['hip','pelvis','spine','chest','head','handL','handR','shoulderL','shoulderR'])p[n]=mixv(r[n],p[n],g);
  p.hands={R:{curl:mix(.2,p.hands.R.curl,g)},L:{curl:mix(.2,p.hands.L.curl,g)}};return p;}
// The legs under a load carried before the chest: short heavy steps on knees that stay bent.
function haulStep(t,o,b){const p=rest(),c=Math.cos(TAU*t),s=Math.sin(TAU*t);
    legsAt(p,'haul',t,o,b);
    p.hip=[-.028*s,0,0];p.pelvis=[0,.08*c,-.06*s];p.spine=[.02,-.04*c,.05*s];p.chest=[0,-.08*c,.02*s];p.head=[0,.04*c,0];
    if(o&&o.pace){const g=paceSize(o,b);for(const n of['hip','pelvis','spine','chest','head'])p[n]=mul(p[n],g);}return p;}
const tempoOf=o=>feltTempo(o)*burdenTempo(o)*clamp(1+.09*trait(o,1)-.2*oldOf(o)-.25*TUNE.manner*(o.build-1)+mannerOf(o).tempo,.55,1.5);
// A long skirt shortens the step and keeps the feet low.
const strideOf=o=>{const k=feltStride(o)*burdenStride(o)*TUNE.stride*(OUTFITS[o.outfit].hem==='ankle'?.62:1)*clamp(1+.1*trait(o,2)-.3*oldOf(o)+mannerOf(o).stride,.4,1.4);return k>1.15?1.15+.2*Math.tanh((k-1.15)/.2):k;}; // legs are only so long
// The time of a cycle runs a little ahead and a little behind; the ground runs with it, so that feet do not slide.
// Two who walk side by side keep the time of the first (pair.js puts the second at the greater x).
const beatOf=(o,t)=>{const walks=ACTIONS[o.action].speed,you=walks&&o.partner&&o.partner.o,lead=you&&o.at&&you.at&&o.at[0]>you.at[0]?you:o;return t+(walks?.022:.03)*TUNE.vary*drift(lead,3,t*1.3);};
// How far the ground has gone by under a body at time t (in cycles), in body heights. Whoever moves the ground asks here.
const travel=(o,t)=>{const A=ACTIONS[o.action];return A.speed?A.speed*A.time*strideOf(o)*paceSum(o,beatOf(o,t))*bodyOf(o).L*sizeOf(o):0;};
// What differs from person to person and from step to step.
function stepped(p,o,b,plus){const M=mannerOf(o),v=TUNE.vary*M.vary,A=ACTIONS[o.action];
  const sway=(1+.45*trait(o,16))*M.sway,c=Math.cos(TAU*b);p.hip[0]*=sway;p.pelvis=[p.pelvis[0],p.pelvis[1]*(1+.3*trait(o,17)),p.pelvis[2]*sway];
    // each step has its own length, place and height; it is chosen while the foot is in the air
    for(const [n,h,k] of[['footL',.5,20],['footR',0,21]]){const far=A.duty+.16,x=b+h,i=Math.floor(x),t=step(far,1,x-i), /* after the longest a foot can stay down */ off=q=>mix(lot(o,k+q,i)*paceSize(o,i-h),lot(o,k+q,i+1)*paceSize(o,i+1-h),t); /* none while standing */ plus(n,2,.045*v*off(0));plus(n,0,.02*v*off(10));p[n][1]*=1+.3*v*lot(o,k+20,i);}
    for(const [n,k,s] of[['handL',50,1],['handR',51,-1]]){const few=A.time<.8?.4:1,g=(1+.25*few*trait(o,k))*(1+.22*few*v*drift(o,k+2,b));p[n]=p[n].slice();p[n][2]=.1+(p[n][2]-.1)*g+.04*trait(o,k+4);p[n][1]+=.05*trait(o,57)+.03*v*drift(o,k+6,b);p[n][0]+=.05*Math.abs(trait(o,58))+M.arms;}}
// The body in a curve and in a change of speed; before the legs are placed, which then reach for it.
function curving(p,o,m,t){const own=n=>p[n]=p[n].slice();for(const n of['hip','pelvis','spine','chest','neck','head','handL','handR'])own(n);
  if(o.pace){ // the body leads the change: it falls forward before the first foot leaves and leans far back to stop
    const a=accel(o,t),run=o.action==='run',lean=clamp(a*(a>0?.19:.34),-.27,.2)*(run?1.1:1),dec=clamp(-a,0,1),w=gathered(o,t),side=firstStep(o).side;
    p.pelvis[0]+=lean+.11*w;p.head[0]-=.65*lean+.05*w;p.hip[2]+=.35*lean-.025*w;
    // before the first step the weight goes over the leg that stays
    p.hip[0]+=side*.075*w;p.pelvis[2]+=side*.035*w;p.spine[2]-=side*.05*w;
    for(const n of['handL','handR']){p[n][2]+=.3*dec-.16*w;p[n][0]+=.07*dec;}} // the arms come forward to stop and go back to start
  const veer=o.veer||0;if(!veer)return;
  // into the curve from the feet, as far as speed and turning ask (a body of 1.7 m); the eyes first and most, then shoulders, then hips
  const v=ACTIONS[o.action].speed*tempoOf(o)*strideOf(o)*m.L*paceOf(o,t)*1.7,lean=clamp(Math.atan(v*veer/9.81),-.31,.31),s=1.1*Math.tanh(veer/1.8);
  p.pelvis[2]-=lean;p.hip[0]+=Math.sin(lean)*m.hipY/m.L*.85;p.head[2]+=.55*lean;
  p.pelvis[1]+=.08*s;p.spine[1]+=.06*s;p.chest[1]+=.12*s;p.neck[1]+=.16*s;p.head[1]+=.3*s;
  for(const [n,side] of[['handL',1],['handR',-1]]){p[n][2]=.1+(p[n][2]-.1)*(1-.14*side*s);p[n][0]+=.07*Math.max(0,-side*s);}} // the outer arm swings wider
const accel=(o,t)=>(paceSum(o,t+.65)-2*paceSum(o,t+.25)+paceSum(o,t-.15))/.16;
// The first foot to leave the ground of one who sets out, and on which side the other one stays (+1: left).
function firstStep(o){const P=o.pace,D=GAITS[o.action].duty,from=P.at+.2*P.over,r=part1(D-from),l=part1(D-.5-from);return {at:from+Math.min(r,l),side:r<l?1:-1};}
// How far a body that is about to set out has gathered itself (0 to 1).
function gathered(o,t){const P=o.pace;if(!P||P.to<=P.from+.1)return 0;const f=firstStep(o).at;return Math.min(1,P.to-P.from)*step(f-.85,f-.25,t)*(1-step(f-.05,f+.5,t));}
// What stands the body down as it gathers itself to set out, as it brakes, and the settling after it has stopped: the knees give twice, the second time less.
function braking(o,t){const P=o.pace;if(!P)return 0;const gather=.045*gathered(o,t);if(P.to>=P.from)return TUNE.weight*gather;
  const x=(t-P.at-P.over)/.9,a=accel(o,t-.25);
  return TUNE.weight*((P.from-P.to)*(x>-.4&&x<1?.05*Math.sin(Math.PI*(x+.4)/1.4)**2:0)+.085*clamp(-a,0,1)+gather);}
// The legs as they are at last: length of step, the swing of the arms, and from the knees the height of the hips and the way of the foot in the air.
// p.hip[1] comes in as what sinks the body (0 or less), p.spring as how much it bounces, p.limp as a hurt leg.
function strode(p,o){const G=GAITS[o.action],m=bodyOf(o),L=m.L,k=strideOf(o),b=o.phase,mood=moodOf(o),t0=p.beat??b,M=mannerOf(o),sink=Math.min(0,p.hip[1])*L,bounce=TUNE.bounce*M.bounce*(p.spring??1);
  delete p.spring;delete p.beat;curving(p,o,m,t0);
  for(const n of['handL','handR'])p[n][2]=.1+(p[n][2]-.1)*TUNE.swing*M.swing;
  const R=turn(p.pelvis),tame=.45+.55*Math.min(1,k),legs=['L','R'].map(side=>{const s=side==='L'?1:-1,n='foot'+side,l=gaitLeg(o.action,side,b,mood),was=footAt(l,l.u);
    return {...l,n,s,x:p[n][0],dz:p[n][2]-was[0],up:p[n][1]-was[1],tilt:p[n][3]-was[2],out:.14+p.toes[s>0?0:1],hip:mul(R[0],s*.047*m.w)};});
  // the foot of a leg at u: its pattern, carried over with what this person and this step add
  const foot=(l,u,t)=>{const f=footAt(l,u,o,t),size=Math.min(1,f[3]);return [l.x,0,(f[0]+l.dz*size)*k,(f[2]+l.tilt*size)*tame];};
  // the ankle beside its hip joint: [height, what of the leg's length is left for up and down with this knee]
  const reach=(l,ft,knee)=>{const a=ankleOf(m,ft,l.s,l.out).at,dx=a[0]-p.hip[0]*L-l.hip[0],dz=a[2]-p.hip[2]*L-l.hip[2],r=legSpan(knee)*L;return [a[1],Math.sqrt(Math.max(.3*L*L,r*r-dx*dx-dz*dz))];};
  const ask=(l,u,t,knee)=>{const [y,v]=reach(l,foot(l,u,t),knee??kneeAt(l,u));return y+v-l.hip[1];}; // height of the pelvis that leg asks for
  // the height of the pelvis at moment b+d
  const gait=d=>{const t=t0+d,at=legs.map(l=>({l,u:part1(l.u+d)}));
    if(!G.arc){const soft=.006*L,far=.25*L,all=[];
      for(const {l,u} of at){const D=l.D,v=u<D?u:u>(1+D)/2?0:D,w=Math.min(u,D);all.push(ask(l,v,t+(v===0&&u>D?1-u:v-u))+far*(u<D?step(D-.12,D,u):u>.8?1-step(.84,1,u):1));
        if(u<D+.08)all.push(ask(l,w,t+w-u,.14)+far*step(D,D+.08,u));} // never further than the leg is long
      const low=Math.min(...all);return low-soft*Math.log(all.reduce((a,h)=>a+Math.exp((low-h)/soft),0));}
    const on=at.find(x=>x.u<x.l.D);if(on)return ask(on.l,on.u,t);
    // in the air: from the leg that left to the leg that will land, as a thrown thing goes
    const A=at.reduce((a,x)=>x.u-x.l.D<a.u-a.l.D?x:a),C=at.reduce((a,x)=>x.u>a.u?x:a),since=A.u-A.l.D,T=since+1-C.u,tau=since/T,D=A.l.D,h=.02,
      left=t-since,lands=t+1-C.u,h0=ask(A.l,D,left),h1=ask(C.l,0,lands),s0=clamp((h0-ask(A.l,D-h,left-h))/h,-1.5*L,1.5*L)*T,s1=clamp((ask(C.l,h,lands+h)-h1)/h,-1.5*L,1.5*L)*T;
    return (2*tau**3-3*tau*tau+1)*h0+(tau**3-2*tau*tau+tau)*s0+(3*tau*tau-2*tau**3)*h1+(tau**3-tau*tau)*s1+G.bulge*L*16*(tau*(1-tau))**2*paceSize(o,t);};
  // standing, the hips are where a stander has them
  const high=d=>{const h=gait(d);return o.pace?mix(m.hipY-.014*L,h,paceSize(o,t0+d)):h;};
  const R0=legs[1],start=-R0.u,ref=bounce>1?Math.max:Math.min,edge=bounce===1?0:ref(high(start+G.lo),high(start+G.hi)),
    hips=d=>{const h=high(d);return (bounce===1?h:edge+(h-edge)*bounce)+sink-braking(o,t0+d)*L;},now=hips(0);
  p.hip[1]=(now-m.hipY)/L;
  for(const l of legs){const {u,D,n}=l,ft=foot(l,u,t0),now4=footAt(l,u,o,t0);
    if(u>=D){const w=(u-D)/(1-D),lf=clamp(1+l.up/.1,.3,1.5)*(.4+.6*Math.min(1,k))*(.15+.85*Math.min(1,now4[3])),a=kneeAt(l,D),z=kneeAt(l,0);
      // the height the foot comes to if the knee is bent as the curve says; at toe-off and landing it is on the ground
      const at=(v,d,h)=>{const q=foot(l,v,t0+d),x=v<D?0:(v-D)/(1-D),base=mix(a,z,x),[y,r]=reach(l,[q[0],0,q[2],q[3]],Math.max(.07,base+(kneeAt(l,v%1)-base)*lf));return (h+l.hip[1]-r-y)/L;};
      const from=at(D,D-u,hips(D-u)),to=at(.99999999,1-u,hips(1-u)),gate=now4[4]??1,
        y=at(u,0,now)-from*(1-step(0,.4,w))-to*step(.55,1,w)+(G.float||0)*step(0,.34,w)*(1-step(.7,1,w))*Math.min(1,now4[3])**2,e=.04*Math.sin(Math.PI*w);
      ft[1]=Math.max(0,(y+Math.hypot(y,e))/2)*gate+.012*clamp(gate*12,0,1)*Math.sin(Math.PI*w)**2;} // even the smallest step leaves the ground
    p[n]=ft;}}
