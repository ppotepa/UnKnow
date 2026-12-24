'use strict';
// ---------------------------------------------------------------- vectors; a matrix is its three columns
const add=(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]], sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]], mul=(a,k)=>[a[0]*k,a[1]*k,a[2]*k];
const dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2], len=a=>Math.hypot(a[0],a[1],a[2]), unit=a=>{const l=len(a)||1;return mul(a,1/l);};
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const mix=(a,b,t)=>a+(b-a)*t, mixv=(a,b,t)=>a.map((x,i)=>mix(x,b[i],t)), clamp=(x,a,b)=>Math.min(b,Math.max(a,x));
const ease=t=>t*t*(3-2*t), step=(a,b,x)=>ease(clamp((x-a)/(b-a),0,1)), RAD=Math.PI/180, TAU=Math.PI*2;
const app=(M,v)=>[M[0][0]*v[0]+M[1][0]*v[1]+M[2][0]*v[2],M[0][1]*v[0]+M[1][1]*v[1]+M[2][1]*v[2],M[0][2]*v[0]+M[1][2]*v[1]+M[2][2]*v[2]];
const mm=(A,B)=>[app(A,B[0]),app(A,B[1]),app(A,B[2])];
const rx=a=>{const c=Math.cos(a),s=Math.sin(a);return [[1,0,0],[0,c,s],[0,-s,c]];};
const ry=a=>{const c=Math.cos(a),s=Math.sin(a);return [[c,0,-s],[0,1,0],[s,0,c]];};
const rz=a=>{const c=Math.cos(a),s=Math.sin(a);return [[c,s,0],[-s,c,0],[0,0,1]];};
const turn=([x,y,z])=>mm(ry(y),mm(rx(x),rz(z)));

// ---------------------------------------------------------------- poses
// Feet are in leg lengths from where they stand: [outward, height of the lowest point of the sole, forward, pitch]; the sole rolls over heel and ball.
// Hands are in arm lengths from the shoulder at rest (x is outward), shoulders [up, forward] in arm lengths, wrists [toward the palm, toward the thumb]
// and all turns in radians.
const rest=()=>({hip:[0,-.012,0],pelvis:[0,0,0],spine:[0,0,0],chest:[0,0,0],neck:[0,0,0],head:[0,0,0],
  footL:[0,0,0,0],footR:[0,0,0,0],toes:[0,0],shoulderL:[0,0],shoulderR:[0,0],wristL:[0,0],wristR:[0,0],handL:[.07,-.96,.08],handR:[.07,-.96,.08],tool:[0,.2,1]});
const blend=(a,b,t)=>Object.fromEntries(Object.keys(a).map(k=>[k,mixv(a[k],b[k],t)]));
const keys=(t,list)=>{for(let i=1;i<list.length;i++)if(t<=list[i][0]){const [a,A]=list[i-1],[b,B]=list[i];return blend(A,B,ease((t-a)/(b-a)));}return list[list.length-1][1];};
const ACTIONS={}; // what a body can do: gait.js, flow.js and work.js put their own here
// ---------------------------------------------------------------- no two people and no two steps are alike
// Nothing here is drawn anew at each picture: all follows from the person's number (gait), the count of cycles and the time,
// so the same moment always gives the same pose. Two sources: manner, what a person always does, and vary, what differs each time.
const lot=(o,ch,n=0)=>hash((o.gait||0)*1.713+ch*37.7+n*7.31)*2-1, trait=(o,ch)=>TUNE.manner*lot(o,ch);
const drift=(o,ch,x)=>{const i=Math.floor(x);return mix(lot(o,ch,i),lot(o,ch,i+1),ease(x-i));}; // wanders without a stop
const stay=(o,ch,x,move=.2)=>{const i=Math.floor(x);return mix(lot(o,ch,i),lot(o,ch,i+1),step(1-move,1,x-i));}; // rests, then goes to another place
const oldOf=o=>TUNE.manner*step(50,82,o.age);
// How people of a calling carry themselves, beside what is their own. tempo, stride, swing (of the arms), bounce, sway (of the hips) and vary (how
// unlike two steps are) are shares of the usual; back, chest and head bend forward and toes turn out, in radians; wide sets the feet apart, in leg lengths.
const BEARINGS={plain:{},guard:{tempo:-.04,stride:.1,chest:-.08,sway:-.4,vary:-.5,toes:.05},labourer:{tempo:-.07,stride:.04,back:.06,head:-.03,swing:.2,sway:.35,wide:.035,toes:.06},trader:{tempo:.08,chest:-.03,swing:.15,bounce:.15},
  scholar:{tempo:-.06,stride:-.15,back:.04,head:.06,swing:-.45,sway:-.2,bounce:-.2},proud:{tempo:-.1,stride:.07,chest:-.1,head:-.05,swing:-.1,sway:.15,toes:.1}};
// All of it for one person: the calling, the years (a child steps fast and springy and never twice alike, the old keep the arms still) and the build
// (broad shoulders carry the arms further out, broad hips sway more, a heavy body stands wider).
function mannerOf(o){const m=TUNE.manner,c=BEARINGS[o.bearing]||{},q=k=>c[k]||0,young=youngOf(o),old=step(50,82,o.age),d=(o.hips??1)-(o.shoulders??1),fat=Math.max(0,o.build-1.05);
  return {tempo:m*(q('tempo')+.22*young),stride:m*q('stride'),back:m*q('back'),chest:m*q('chest'),head:m*q('head'),toes:m*q('toes'),wide:m*(q('wide')+.12*fat),arms:m*(.35*Math.max(0,-d)+.1*fat),
    swing:1+m*(q('swing')+.25*young-.4*old),bounce:Math.max(.2,1+m*(q('bounce')+.5*young-.5*old)),sway:1+m*(q('sway')+3*d+.6*fat),vary:1+m*(q('vary')+.7*young+.3*old)};}
// All but the last layer; flow (flow.js) asks for it at other moments to let one part come before or after another.
// steps: false leaves out what strode does to the feet, for the moments that flow asks for, where only the upper body counts.
function plainPose(o,clock,steps=true){const A=ACTIONS[o.action],b=beatOf(o,(o.cycle||0)+(o.phase||0)),q={...o,phase:b-Math.floor(b)},p=A.at(q.phase,q,b);
  if(A.lies)return laidDown(p,q,clock);livened(p,q,b,clock);felt(p,q,b,clock);if(q.partner)bonded(p,q,b,clock);
  if(steps||!A.speed)layered(p,q,clock);else for(const n of['handL','handR']){p[n]=p[n].slice();p[n][2]=.1+(p[n][2]-.1)*TUNE.swing*mannerOf(q).swing;}
  worked(p,q,b,clock);return p;}
function poseOf(o,clock){const p=plainPose(o,clock);if(TUNE.flow&&!ACTIONS[o.action].lies)flow(p,o,clock);return p;}
// The same person d seconds later (before: d<0).
const momentAt=(o,d)=>{const t=(o.cycle||0)+(o.phase||0)+d*tempoOf(o)/ACTIONS[o.action].time,n=Math.floor(t);return {...o,cycle:n,phase:t-n};};
// Where a figure stands in a scene of several: o.at is [x,z] in heights of a grown person (its own space counts in its own height), o.turn the way it faces in radians (0: to the front).
const toScene=(o,v)=>{const p=mul(app(ry(o.turn||0),v),sizeOf(o)),at=o.at||[0,0];return [p[0]+at[0],p[1],p[2]+at[1]];},fromScene=(o,v)=>{const at=o.at||[0,0];return mul(app(ry(-(o.turn||0)),[v[0]-at[0],v[1],v[2]-at[1]]),1/sizeOf(o));};
function layered(p,o,clock){for(const n of['footL','footR','handL','handR'])p[n]=p[n].slice();p.hip=p.hip.slice();
  if(ACTIONS[o.action].speed)strode(p,o);
  if(o.talk){const a=clock*3.1,r=TUNE.vary,g=[.12+.12*Math.sin(a)+.08*r*drift(o,90,clock*.9),-.42+.1*Math.sin(a*1.7)+.12*r*drift(o,91,clock*.7),.62];const sore=side=>Math.max(0,...((o.feel&&o.feel.wounds)||[]).map(x=>x.part==='arm'&&x.right===side?x.depth:0)),n=sore(true)>sore(false)?'handL':'handR';if(!ACTIONS[o.action].tool)p[n]=mixv(p[n],g,.9); // the hand that hurts less speaks
    p.head[0]+=.05*Math.sin(a*1.3);p.head[1]+=.07*Math.sin(a*.7);}
  return p;}

// ---------------------------------------------------------------- the skeleton: nineteen bones from a body and a pose
// The measures of a body, in its own heights: L the leg from hip to ankle, T the trunk, sole [length of the boot, heel behind the ankle, ball before it],
// broad and wide its width at the shoulders and at the hips, fall how long the legs are beside the trunk against the body the clothes were cut for.
// The proportions are those of grown people (means of 6068 measured ones), apart from the head, which the style chooses.
function bodyOf(b){const [,,few,leg]=grownOf(b.age),h=1/Math.max(b.heads*few,Math.min(b.heads,2.8)),neck=(1-h)*.045*TUNE.neck,bulk=shown(b,'build',TUNE.girth),trunk=1-h-neck,hipY=trunk*.615*leg*TUNE.legs,T=trunk-hipY,k=trunk/.83,ankle=.04*k,fat=clamp((7.5-b.heads)/3.5,0,1),thick=(1+.4*fat)*(.55+.45*bulk)*TUNE.limbs,w=(1+.12*fat)*bulk,boot=(.122*k+.012*thick)*TUNE.feet;
  return {h,neck,hipY,T,k,ankle,L:hipY-ankle,thick,w,arm:.336*k,broad:w*shown(b,'shoulders',TUNE.broad),wide:w*shown(b,'hips',TUNE.hipWide),fall:hipY/T/1.312,sole:[boot,-.28*boot,.42*boot]};}
// The shoulder joint from the middle of the chest: outward in body widths, up in trunk lengths.
const SOCKET=[.114,.39],socketOf=(m,s)=>[s*SOCKET[0]*m.broad,SOCKET[1]*m.T-.03*(m.thick-1),0]; // a thick arm hangs from the same height of the shoulder
// Thigh and shin are each LEG leg lengths. Near its full length a leg gives a little, so that a knee never snaps straight.
const LEG=.51,GIVE=[.985,.9995];
// How far apart hip and ankle are, in leg lengths, when the knee is bent by so much (radians; .07 is as straight as it gets).
const legSpan=flex=>{const [r,R]=GIVE,m=Math.min(Math.cos(flex/2),R-1e-5);return 2*LEG*(m>r?r-(R-r)*Math.log(1-(m-r)/(R-r)):m);};
// Where the ankle is, in body heights, for a foot of the pose; s: 1 left, -1 right; out: how far the toes point outward. Returns the place and how far the toes bend up.
function ankleOf(m,ft,s,out){const [boot,heel,ball]=m.sole,a=ft[3],z=a>0?ball:heel,c=Math.cos(a),q=Math.sin(a),up=m.ankle*c+z*q,on=z+m.ankle*q-z*c,O=s*out,toe=a>0?Math.max(0,a-Math.asin(clamp(ft[1]*m.L/(.28*boot),0,1))):0;
  return {at:[s*.05*m.w+s*ft[0]*m.L+Math.sin(O)*on,ft[1]*m.L+up,ft[2]*m.L+Math.cos(O)*on],tread:[s*.05*m.w+s*ft[0]*m.L,ft[1]*m.L,ft[2]*m.L],toe};}
// An arm at ease and the way its elbow points then, across it: [outward, up, forward].
const ELBOW=(arm=>({arm,out:(v=>unit(sub(v,mul(arm,dot(v,arm)))))([.56,-.6,-.7])}))(unit([.4,-.5,.8]));
function skeleton(b,p,view){
  const m=bodyOf(b),{h,neck,hipY,T,ankle,L,k,thick,w}=m,tread={},toe={},palm={};
  const j={},f={}; // joints and frames
  f.pelvis=turn(p.pelvis);j.pelvis=[p.hip[0]*L,hipY+p.hip[1]*L,p.hip[2]*L];
  f.spine=mm(f.pelvis,turn(p.spine));j.spine=add(j.pelvis,app(f.pelvis,[0,T*.12,0]));
  f.chest=mm(f.spine,turn(p.chest));j.chest=add(j.spine,app(f.spine,[0,T*.4,0]));
  f.neck=mm(f.chest,turn(p.neck));j.neck=add(j.chest,app(f.chest,[0,T*.48,0]));
  f.head=mm(f.neck,turn(p.head));j.skull=add(j.neck,app(f.neck,[0,neck,0]));j.head=add(j.skull,app(f.head,[0,h*.5,h*.04]));
  const bend=(a,to,l1,l2,pole,soft)=>{let d=sub(to,a),n=len(d);if(soft){const r=(l1+l2)*.86,R=(l1+l2)*.985;if(n>r){const m=r+(R-r)*(1-Math.exp((r-n)/(R-r)));to=add(a,mul(d,m/n));d=sub(to,a);n=m;}} // an arm never snaps straight
    const reach=(l1+l2)*.999;if(n>reach){to=add(a,mul(d,reach/n));d=sub(to,a);n=reach;}n=Math.max(n,Math.abs(l1-l2)+1e-4);
    const dir=unit(d),x=(l1*l1-l2*l2+n*n)/(2*n),y=Math.sqrt(Math.max(0,l1*l1-x*x)),side=unit(sub(pole,mul(dir,dot(pole,dir))));return [add(a,add(mul(dir,x),mul(side,y))),to];};
  const arm=[.178*k,.158*k];let tool=unit(app(f.chest,[-p.tool[0],p.tool[1],p.tool[2]]));
  for(const [n,s] of [['R',-1],['L',1]]){
    j['hip'+n]=add(j.pelvis,app(f.pelvis,[s*.049*m.wide,0,0]));const ft=p['foot'+n];
    const out0=.14+p.toes[s>0?0:1],step0=ankleOf(m,ft,s,out0),to=step0.at;f['foot'+n]=mm(ry(s*out0),rx(ft[3]));tread[n]=step0.tread;toe[n]=step0.toe;
    const far=len(sub(to,j['hip'+n]))/(2*LEG*L),[g0,g1]=GIVE,give=far>g0?Math.min(1.03,far/(g0+(g1-g0)*(1-Math.exp((g0-far)/(g1-g0))))):1;
    [j['knee'+n],j['foot'+n]]=bend(j['hip'+n],to,L*LEG*give,L*LEG*give,app(f.pelvis,[s*.12,0,1]));
    const hd=p['hand'+n],A=arm[0]+arm[1],lift=p['shoulder'+n],at=socketOf(m,s);j['shoulder'+n]=add(j.chest,app(f.chest,[at[0],at[1]+lift[0]*A,lift[1]*A]));
    const q=[at[0]+s*hd[0]*A,at[1]+hd[1]*A,hd[2]*A],W=.1*m.wide+.03*thick,D=.068*w+.036*thick,in2=(q[0]/W)**2+(q[2]/D)**2; // a hand stays outside the trunk
    if(q[1]<T*.4&&in2<1)q[0]=s*W*Math.sqrt(1-(q[2]/D)**2);
    // a hand that holds on to a place: p.grip.handR/handL is a point of the figure's own space, p.both how far along the tool the left hand is
    const held=p.grip&&p.grip['hand'+n]||(n==='L'&&p.both!=null?add(j.handR,mul(tool,p.both)):null);
    // The elbow turns with the arm: from an arm that hangs a little before the body, elbow back and out, by the shortest turn to where the hand is.
    // So it is behind a hanging arm, below one that reaches out, before one that is raised, and flips only for a hand behind the neck.
    const goal=held||add(j.chest,app(f.chest,q)),d=unit(f.chest.map((e,i)=>dot(e,sub(goal,j['shoulder'+n]))*(i?1:s))),a=ELBOW.arm,e0=ELBOW.out,pole=sub(e0,mul(add(a,d),dot(d,e0)/Math.max(1e-3,1+dot(a,d))));
    const from=j['shoulder'+n],elbow=()=>[j['elbow'+n],j['hand'+n]]=bend(from,goal,arm[0],arm[1],app(f.chest,[s*pole[0],pole[1],pole[2]]),!held);elbow();
    // an upper arm that would go into the trunk turns its elbow outward, round the line from shoulder to hand
    for(let i=0;i<3;i++){let x=0;for(const k of[.6,1]){const v=sub(mixv(from,j['elbow'+n],k),j.chest),[a,b,c]=f.chest.map(e=>dot(e,v));x=Math.max(x,(1-(a/W)**2-(c/D)**2)*(1-step(T*.3,T*.42,Math.abs(b))));}if(x<=0)break;pole[0]+=1.6*x;pole[1]-=.4*x;elbow();}
    // the hand goes on from the forearm, bent at the wrist
    const fore=unit(sub(j['hand'+n],j['elbow'+n])),off=v=>unit(sub(v,mul(fore,dot(v,fore)))),bow=p['wrist'+n];palm[n]=unit(add(fore,add(mul(off(mul(f.chest[0],-s)),Math.tan(bow[0])),mul(off(f.chest[2]),Math.tan(bow[1])))));
    if(n==='R'&&p.aim)tool=unit(sub(p.aim,j.handR));}
  for(const q in j)j[q]=app(view,j[q]);for(const q in f)f[q]=mm(view,f[q]);tool=app(view,tool);for(const n in tread){tread[n]=app(view,tread[n]);palm[n]=app(view,palm[n]);}
  return {...m,j,f,tool,tread,toe,palm};}
const BONES=[['pelvis','spine'],['spine','chest'],['chest','neck'],['neck','skull'],['skull','head'],...['L','R'].flatMap(n=>[['chest','shoulder'+n],['shoulder'+n,'elbow'+n],['elbow'+n,'hand'+n],['pelvis','hip'+n],['hip'+n,'knee'+n],['knee'+n,'foot'+n]])];

// ---------------------------------------------------------------- colours
const rgb=h=>[1,3,5].map(i=>parseInt(h.slice(i,i+2),16));
const toward=(c,d,t)=>c.map((x,i)=>Math.round(mix(x,d[i],t)));
const screen=(R,v)=>[R.cx+v[0]*R.S,R.gy-v[1]*R.S];
const blendc=(a,b,t)=>'#'+toward(rgb(a),rgb(b),t).map(x=>x.toString(16).padStart(2,'0')).join('');
const hash=n=>{const x=Math.sin(n*127.1+11.7)*43758.5453;return x-Math.floor(x);};
