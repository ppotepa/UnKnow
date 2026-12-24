'use strict';
// ---------------------------------------------------------------- how a body lives: standing, breath, gaze, and how movement runs through it
Object.assign(ACTIONS,{
  idle:{time:3.2,at(t){const p=rest(),b=Math.sin(TAU*t);p.hip[1]=.004+.0015*b;p.chest[0]=.015*b;p.head=[-.01*b,0,0];return p;}}}); // the knees are near straight
// ---------------------------------------------------------------- how a mood moves: it changes not only how a body is held but how it goes
// [lag, how far past the goal, speed of its own moves, size of its sway, share of the sway that is quick and small]
const QUALITY={tired:[1.6,1.3,.65,1.5,0],sadness:[1.45,.8,.65,1.1,0],shame:[1.2,.6,.75,.9,0],fear:[.55,.35,1.5,.8,.7],anxiety:[.75,.8,1.35,1.2,.4],cold:[.6,.3,1.25,.7,.8],anger:[.5,.15,1.35,.7,.25],hungry:[1.2,1,.85,1.1,0]};
function quality(o){const a=feelingsOf(o),q={lag:1,over:1,pace:1,size:1,quick:0};if(!a)return q;
  for(const k in QUALITY){const w=Math.min(1,a[k]),[lag,over,pace,size,quick]=QUALITY[k];if(!w)continue;q.lag*=1+(lag-1)*w;q.over*=1+(over-1)*w;q.pace*=1+(pace-1)*w;q.size*=1+(size-1)*w;q.quick+=(1-q.quick)*quick*w;}
  for(const n in a.hurt){q.lag*=1+.1*a.hurt[n].d;q.pace*=1-.07*a.hurt[n].d;}return q;}
// ---------------------------------------------------------------- standing: never quite still
const quint=x=>{const t=clamp(x,0,1);return t*t*t*(t*(6*t-15)+10);}; // a move that sets out and ends without a jolt
const STAND={sway:[.005,.0085],tremor:.0008, // aside and fore-and-aft, in body heights
  late:[.35,.7], // the hips, then the head answer what the ankles do
  shift:5.3,over:1.7,lift:.045, // seconds from one leg to the other; how long the going over takes; how high a foot is lifted (leg lengths)
  look:2.9,habit:6};
function standing(p,o,sec,plus){const v=TUNE.vary,q=quality(o),old=oldOf(o),H=bodyOf(o),dm=1/q.pace;
  // the sway: two slow waves and, in fear and cold, a quick one, with a fine tremor on them; never the same for two people
  const f=[.21+.03*lot(o,500),.44+.05*lot(o,501),.95+.1*lot(o,502)],wave=(t,i)=>Math.sin(TAU*f[i]*t+9*lot(o,503,i)),
    size=v*q.size*(1+.5*old)*(1+.25*drift(o,504,sec*.13)),sway=(t,k)=>size*STAND.sway[k]*mix(.65*wave(t+3.1*k,0)+.35*wave(t+1.7*k,1),.5*wave(t+k,2),q.quick),
    shake=k=>v*STAND.tremor*(1+old+q.quick)*Math.sin(TAU*(1.6+.5*lot(o,505,k))*sec+3*drift(o,506+k,sec*.7)),[hipLate,headLate]=STAND.late;
  plus('hip',0,(sway(sec,0)+shake(0))/H.L);plus('hip',2,(sway(sec,1)+shake(1))/H.L);
  plus('spine',0,1.4*sway(sec-hipLate,1));plus('spine',2,-1.4*sway(sec-hipLate,0));plus('head',0,-1.2*sway(sec-headLate,1));plus('head',2,1.1*sway(sec-headLate,0));
  // the weight from leg to leg: a foot that was out comes back, the hips go over, then the other one is set out
  const x=sec/STAND.shift+7*lot(o,507),i=Math.floor(x),D=STAND.over*Math.min(1.5,dm),u=clamp(((x-i-1)*STAND.shift+D)/D,0,1),to=n=>{const r=lot(o,70,n);return Math.sign(r+(n&1?.6:-.6)+.2*trait(o,71))*(.5+.5*Math.abs(r))*Math.min(1,v);},a=to(i),b=to(i+1),
    weight=late=>mix(a,b,1.07*quint((u-.15-late)/.55)-.07*quint((u-.65-late)/.3)),w=weight(0),w2=weight(.05);
  plus('hip',0,.095*w);plus('hip',1,-.012*Math.abs(w));plus('pelvis',2,-.1*w);plus('pelvis',1,.08*w);plus('spine',2,.1*w2);plus('chest',2,.045*w2);plus('head',2,-.035*w2); // the shoulders lie against the hips
  for(const [n,s] of[['footL',-1],['footR',1]]){const A=Math.max(0,s*a),B=Math.max(0,s*b),back=B<A,uf=(u-(back?0:.64))/.36,e=quint(uf),at=mix(A,B,quint((uf-.18)/.64)); /* off the ground first, then away */
    plus(n,2,.13*at);plus(n,0,.06*at);plus(n,1,STAND.lift*Math.min(1,5*Math.abs(B-A))*Math.sin(Math.PI*e));plus(n,3,.34*mix(A,B,quint((u-(back?0:.45))/.3)));} // the free knee lets go
  gazing(p,o,sec,plus,dm);habits(p,o,sec,plus,dm);}
// The eyes go first and are quick, then the head, the neck, the chest, and the hips only if it is far; then a long rest. Back is slower.
function gazing(p,o,sec,plus,dm){const v=TUNE.vary,x=sec/STAND.look+5*lot(o,72),i=Math.floor(x),t=(x-i)*STAND.look,start=.2+.3*(lot(o,514,i)+1),
    yaw=n=>.75*lot(o,72,n)*Math.abs(lot(o,72,n))**.3*v,pitch=n=>.13*lot(o,73,n)*v,A=yaw(i-1),B=yaw(i),slow=Math.abs(B)<Math.abs(A)?1.45:1,
    k=(delay,dur)=>quint((t-start-delay*dm)/(dur*dm*slow)),head=k(.04,.45),far=x=>x*step(.35,.65,Math.abs(x)),
    small=.035*v*stay(o,515,sec/.8,.14),smallY=.02*v*stay(o,516,sec/1.1,.14),P=pitch(i-1),Q=pitch(i);
  plus('head',1,.62*mix(A,B,head)+small);plus('neck',1,.18*mix(A,B,k(.1,.55)));plus('chest',1,.18*mix(A,B,k(.2,.7)));plus('pelvis',1,.12*mix(far(A),far(B),k(.32,.9)));
  plus('head',0,mix(P,Q,head)+smallY);plus('neck',0,.4*mix(P,Q,k(.1,.55)));
  // where the eyes look past where the head has come: [to the person's left, up], radians
  const lead=quint((t-start)/(.11*dm))-head;p.eyes=[clamp((B-A)*.8*lead-small,-.5,.5),clamp((P-Q)*1.2*lead,-.3,.3)];}
// Small things a body does while it waits. Each begins with a glance, goes at a person's pace, ends softly; never the same twice running.
function habits(p,o,sec,plus,dm){const v=Math.min(1,TUNE.vary);if(!v)return;
  const x=sec/STAND.habit+11*lot(o,510),i=Math.floor(x),t=(x-i)*STAND.habit,kind=((i*3+Math.floor((lot(o,511,i)+1)*1.499))%7+7)%7,start=.5+.45*(lot(o,512,i)+1),
    quick=kind===0?.72:1,go=.72*quick*dm*(1+.15*lot(o,513,i)),back=.95*quick*dm,hold=kind===0?.4:clamp(STAND.habit-start-go-back-.2,.2,1.4+.6*(lot(o,517,i)+1)/2), /* a scratch is short */
    out=quint(Math.pow(clamp((t-start)/go,0,1),.85)),on=v*(out-quint((t-start-go-hold)/back)),glance=v*(quint((t-start+.4)/.4)-quint((t-start-.7*go)/.6)),
    side=lot(o,518,i)>0?1:-1,n=side>0?'handL':'handR',during=step(start+go,start+go+.3,t)-step(start+go+hold-.3,start+go+hold,t),
    reach=(hand,to,aside,ahead)=>{const bow=Math.sin(Math.PI*on);p[hand]=mixv(p[hand],to,on);p[hand][0]+=aside*bow;p[hand][2]+=ahead*bow;};
  p.habit=Math.min(1,on); // a passing lets go of it first
  if(o.talk&&(kind<3||kind===6))return;
  if(kind===0){reach(n,[-.02,.49,.04],.34,.2);const rub=during*Math.sin(t*17);p[n][0]+=.035*rub;p[n][1]+=.03*during*Math.cos(t*17); // scratches the head: it comes to the hand, the fingers work
    if(on>0){const hand=n.slice(4);p.hands={...p.hands,[hand]:{curl:mix(.25,.55+.25*rub,on)}};}plus('head',2,-.24*side*on);plus('neck',2,-.08*side*on);plus('head',0,.1*on);}
  else if(kind===1){reach(n,[.03,-.6,.13],.05,.05);plus('head',0,.24*glance);plus('head',1,.2*side*glance);} // a hand to the belt
  else if(kind===2){reach('handL',[-.2,-.62,.44],0,.08);reach('handR',[-.2,-.69,.47],0,.08);plus('head',0,.16*glance);} // folds the hands
  else if(kind===3){const look=side*on*(1-2*quint((t-start-go-.3*hold)/(1.2*go)));plus('head',1,.62*look);plus('neck',1,.16*look);plus('chest',1,.16*look);p.eyes[0]+=.2*side*glance;} // looks round
  else if(kind===4){const a=TAU*quint((t-start)/(2.1*dm)),up=v*(1-Math.cos(a))/2;for(const sh of['shoulderL','shoulderR']){plus(sh,0,.11*up);plus(sh,1,.08*v*Math.sin(a));}plus('chest',0,-.07*up);plus('head',0,.1*glance);} // rolls the shoulders
  else if(kind===5){plus('spine',0,-.16*on);plus('chest',0,-.15*on);plus('head',0,-.04*on);plus('hip',2,.02*on);for(const sh of['shoulderL','shoulderR']){plus(sh,0,.03*on);plus(sh,1,-.07*on);}
    for(const hand of['handL','handR'])reach(hand,[.24,-.88,-.1],.08,0);} // stretches the back
  else {const rub=.035*during*Math.sin(t*11);reach('handL',[-.3,-.45+rub,.52],0,.1);reach('handR',[-.33,-.47-rub,.55],0,.1);plus('head',0,.14*glance);}} // rubs the hands
function livened(p,o,b,clock){const v=TUNE.vary,A=ACTIONS[o.action],sec=clock+50*(lot(o,4)+1),old=oldOf(o),M=mannerOf(o),plus=(n,i,x)=>{p[n]=p[n].slice();p[n][i]+=x;};
  // how this person carries themselves
  plus('spine',0,.035*trait(o,10)+.13*old+M.back);plus('chest',0,.03*trait(o,11)+.1*old+M.chest);plus('chest',2,.035*trait(o,12));plus('head',0,-.03*trait(o,10)-.17*old+M.head);plus('head',2,.045*trait(o,13));p.toes=[.14*trait(o,14)+.1*old+M.toes,.14*trait(o,15)+.1*old+M.toes];
  for(const [n,k] of[['footL',20],['footR',21]])plus(n,0,.035*trait(o,19)+.03*old+M.wide);
  p.act=o.action; // what this pose is of: a passing needs to know which tool is in the hand
  // breath and a gaze that wanders, whatever else is done
  plus('chest',0,.012*v*Math.sin(sec*1.7+Math.sin(sec*.31)));plus('head',1,.1*v*drift(o,30,sec*.45));plus('head',0,.035*v*drift(o,31,sec*.6));plus('spine',2,.014*v*drift(o,32,sec*.5));
  if(A.speed)stepped(p,o,b,plus);else if(A.tool)unlike(p,o,b,plus);
  else if(A.own){}
  else {standing(p,o,sec,plus);for(const [n,k] of[['handL',74],['handR',75]]){plus(n,2,.04*v*drift(o,k,sec*.35));plus(n,1,.02*v*drift(o,k+2,sec*.3));}}}
// ---------------------------------------------------------------- the last layer: one part before another, a little past the goal and back
// No springs with a memory: a part takes its place from the plain pose at a few other moments, as a weighted sum. plainPose(momentAt(o,d),clock+d)
// is the pose d seconds from now. All times are in seconds at the walk's tempo and shrink or grow together (lagScale), so the weights are constants.
const LAG={at:[0,-.1,-.23], // the moments asked for; 0 is the pose itself, a little ahead is read off the first two
  settle:.09, // from going past the goal to coming back
  // part: [seconds behind the pose (before 0: ahead of it), how far past the goal]
  hip:[-.045,0],pelvis:[-.022,0],spine:[.004,0],chest:[.045,.1],shoulder:[.055,.2],arm:[.07,.2],elbow:[.11,.3],head:[-.035,0],
  walkTime:1.05,stand:2.2, // tempo of a walker against the walk's; a stander's parts follow one another more slowly
  level:.8,eyes:.55,most:.22, // share of the gait's turning taken out of the head; of a worker's or fighter's; the most the head is turned (rad)
  breath:1.7,wave:[0,.35,.65,.9], // breath goes up: belly, chest, shoulders, head (seconds behind)
  bend:.1,side:.05,wrist:.35, // wrist drag per arm length a second, its most
  flex:.1}; // a walker's elbow folds as the arm comes forward, a moment after it
// Weights of the moments for a value taken `back` seconds ago (before 0: ahead), straight between neighbours.
const lagTap=back=>{const d=LAG.at,x=Math.max(-back,d[2]),i=x<d[1]?1:0,t=(d[i]-x)/(d[i]-d[i+1]),w=[0,0,0];w[i]=1-t;w[i+1]=t;return w;};
// Behind by lag and past by over: (1+over)·then − over·(a little before then). `keep` of the going past, 1 as written.
const lagWeights=(n,keep)=>{const [lag,o]=LAG[n],k=o*keep,a=lag+k*LAG.settle,x=lagTap(a),y=lagTap(a+LAG.settle);return x.map((v,i)=>(1+k)*v-k*y[i]);};
const LAG_W=Object.fromEntries(['hip','pelvis','spine','chest','shoulder','arm','elbow','head'].map(n=>[n,lagWeights(n,1)]));
const lagSum=(w,S,get)=>w[0]*get(S[0])+w[1]*get(S[1])+w[2]*get(S[2]);
const lagSoft=(x,m)=>m*Math.tanh(x/m);
const lagScale=(o,A)=>A.speed?clamp(A.time/tempoOf(o)/LAG.walkTime,.6,1.2):A.tool||A.own?1:LAG.stand;
// The turns of the gait alone, head in space, against their mean over a cycle: what a walker takes out to keep the head level.
function lagGait(A,o,b){const [a,c,d,e]=[0,.25,.5,.75].map(x=>{const t=b+x,q=A.at(t-Math.floor(t),o,t);return [0,1,2].map(i=>q.pelvis[i]+q.spine[i]+q.chest[i]+q.neck[i]+q.head[i]);});
  return a.map((x,i)=>x-(x+c[i]+d[i]+e[i])/4);}
function flow(p,o,clock){const f=TUNE.flow,A=ACTIONS[o.action],walks=!!A.speed,busy=!!A.tool,mood=quality(o),s=lagScale(o,A)*clamp(mood.lag,.4,2),alone=o.partner?{...o,partner:undefined}:o;
  // the moments this body needs: hands that hold a work follow nothing, so only the head asks, and less
  const need=!A.work?[0,1,2]:walks?[0,1]:[0,2],S=[];
  for(const i of need){const d=LAG.at[i]*s;S[i]=!walks&&!d&&!o.partner?{...p}:plainPose(momentAt(alone,d),clock+d,false);}
  for(let i=0;i<3;i++)S[i]??=S[0];const now=S[0],W_=Object.fromEntries(Object.keys(LAG_W).map(n=>[n,mood.over===1?LAG_W[n]:lagWeights(n,mood.over)]));
  const own=n=>p[n]=p[n].slice(),add3=(n,i,x)=>{own(n);p[n][i]+=f*x;};
  const plainHand=o.partner&&p.grip?skeleton(o,{...p,grip:null},BD_I):null;
  // the trunk: each part as it stands in space, so that hips and chest that turn against each other each keep their own time
  const up=[0,0,0];
  if(!busy)for(let i=0;i<3;i++){const W=[q=>q.pelvis[i],q=>q.pelvis[i]+q.spine[i],q=>q.pelvis[i]+q.spine[i]+q.chest[i]],d=['pelvis','spine','chest'].map((n,k)=>lagSum(W_[n],S,W[k])-W[k](now));
    add3('pelvis',i,d[0]);add3('spine',i,d[1]-d[0]);add3('chest',i,d[2]-d[1]);up[i]=d[2];}
  if(!walks&&!busy)add3('hip',0,lagSum(W_.hip,S,q=>q.hip[0])-now.hip[0]);
  // the head: eyes first, level and steady; what the trunk does under it is taken out
  const hurt=(feelingsOf(o)||{hurt:{}}).hurt,held=hurt.head||hurt.face?.3:1,gait=walks?lagGait(A,o,beatOf(o,(o.cycle||0)+(o.phase||0))):null;
  for(let i=0;i<3;i++){const H=q=>q.pelvis[i]+q.spine[i]+q.chest[i]+q.neck[i]+q.head[i];
    const goal=walks?lagSum(W_.head,S,H)-LAG.level*gait[i]:busy?mix(H(now),need.reduce((a,i)=>a+H(S[i]),0)/need.length,LAG.eyes):lagSum(W_.head,S,H);
    add3('head',i,held*lagSoft(goal-H(now)-up[i],LAG.most));}
  if(walks&&o.veer)p.eyes=[.25*Math.tanh(o.veer),0]; // the eyes are first into a turn
  // breath runs up from the belly to the head, one part after another
  if(!walks&&!busy){const sec=clock+50*(lot(o,4)+1),r=k=>Math.sin(LAG.breath*(sec-LAG.wave[k])+Math.sin(sec*.31));
    add3('spine',0,-.009*r(0));add3('chest',0,-.016*r(1));for(const n of['shoulderL','shoulderR'])add3(n,0,.016*r(2));add3('neck',0,.012*r(2));add3('head',0,.01*r(3));}
  // the arms: the upper arm after the chest, the forearm after the upper arm, the hand last
  const hands=p.hands;
  for(const [n,k] of[['L',0],['R',1]]){const hand='hand'+n,h=hands&&hands[n],fixed=h&&(h.flat||h.grip||h.on)||A.work&&(p.grip&&p.grip[hand])||n==='L'&&p.both!=null||n==='R'&&busy;
    if(fixed)continue;
    if(!busy){const sh='shoulder'+n;for(let i=0;i<2;i++)add3(sh,i,lagSum(W_.shoulder,S,q=>q[sh][i])-now[sh][i]);}
    // where the arm points and how far it is bent keep their own times; summed as places alone, a swing would cut its arc short
    const dir=[0,1,2].map(i=>lagSum(W_.arm,S,q=>q[hand][i])),fore=lagSum(W_.elbow,S,q=>q[hand][2])-.1,long=lagSum(W_.elbow,S,q=>len(q[hand]))*(walks?1-LAG.flex*.5*(fore+Math.hypot(fore,.1)-.1):1),to=mul(unit(dir),long);
    // a hand that is close before or across the body keeps nearer to its place, or its elbow would go into the trunk
    // (and where the other has taken the hand elsewhere, its own way of getting about counts for little)
    const own=o.partner&&!walks?1-.9*step(0,.16,len(sub(p[hand],now[hand]))):1,close=own*(1-.8*step(-.08,.14,-now[hand][0]));for(let i=0;i<3;i++)add3(hand,i,close*lagSoft(to[i]-now[hand][i],.22));
    // the hand is loose: it drags behind the way the arm has just gone, and the fingers with it
    const v=mul(sub(now[hand],S[1][hand]),1/(-LAG.at[1]*s)),w='wrist'+n;
    add3(w,0,own*lagSoft(LAG.side*v[0],LAG.wrist));add3(w,1,own*lagSoft(-LAG.bend*v[2],LAG.wrist));
    if(!busy&&!A.work&&!h)p.hands={...p.hands,[n]:{curl:clamp(.2+f*(.09*drift(o,500+k,clock*.8)+.07*Math.tanh(len(v)/3)),.04,.55)}};}
  if(o.partner&&!walks&&!busy)talking(o,clock,add3);
  // a hand on its way to the other sets out from where it now is
  if(plainHand){const m=bondMoment(o,clock);if(m){const K=skeleton(o,{...p,grip:null},BD_I);for(const n in p.grip)p.grip={...p.grip,[n]:add(p.grip[n],mul(sub(K.j[n],plainHand.j[n]),1-m.e))};}}}
// Two who stand together keep living: a look away and back, a hand that will not stay still, a nod while the other speaks.
function talking(o,clock,add3){const v=Math.min(1,TUNE.vary),sec=clock+50*(lot(o,4)+1),heard=o.partner.o.talk&&!o.talk,
    slot=(ch,every,from,take,give)=>{const x=sec/every+9*lot(o,ch),i=Math.floor(x),t=(x-i)*every-from-(every-from-take-give)*(lot(o,ch+1,i)+1)/2;
      return {i,t,on:v*quint(t/give)*(1-quint((t-take)/give))};};
  const look=slot(520,7.3,.3,1.1,.5),way=lot(o,522,look.i)>0?1:-1;
  add3('head',1,.42*way*look.on);add3('neck',1,.12*way*look.on);add3('head',0,.07*lot(o,523,look.i)*look.on);
  const move=slot(524,4.1,.2,1.2,.6),n=lot(o,526,move.i)>0?'L':'R',h=move.on*(o.talk?.4:1),beat=Math.sin(move.t*7);
  add3('hand'+n,1,(.16+.04*beat)*h);add3('hand'+n,2,(.12+.03*beat)*h);add3('hand'+n,0,.07*lot(o,527,move.i)*h);add3('wrist'+n,0,-.3*h);add3('chest',1,.05*(n==='L'?1:-1)*h);
  if(heard){const nod=slot(528,2.9,.1,.55,.2);add3('head',0,.13*nod.on*Math.abs(Math.sin(nod.t*7.5)));}}
// ---------------------------------------------------------------- from one thing to another
// Seconds from action a to action b (a===b: a change of mood, wound or company).
const passTime=(a,b)=>{const A=ACTIONS[a],B=ACTIONS[b];return a===b?1:A.lies||B.lies?1.8:b==='hit'?.25:a==='hit'?.7:!A.work!==!B.work?1.5 /* a load is put down or taken up */:seenTool(a)!==seenTool(b)?1.5:a==='strike'||b==='strike'?.8:A.tool||B.tool?1.2:A.speed&&B.speed?.8:.95;};
// Each part has its own share of the time: hips first, then the trunk, the arms, the head. [from, to] of t.
const PASS={hip:[0,.65],pelvis:[0,.7],spine:[.08,.8],chest:[.15,.85],neck:[.2,.92],head:[.24,.98],eyes:[0,.5],shoulderL:[.15,.9],shoulderR:[.15,.9],
  handL:[.2,.96],handR:[.2,.96],wristL:[.3,1],wristR:[.3,1],tool:[.2,1],lie:[.12,.92],footL:[0,.54],footR:[.46,1],
  lift:.11}; // how high a foot goes on its way to another place (leg lengths)
// A hand goes round the shoulder, not through it: it keeps `near` of an arm's length away, and before the chest where it passes trunk or head.
// Where the tool changes, both hands come down empty beside the hips half way, the right one as to the belt; [outward, up, forward] from the shoulder.
const ARC={near:.55,front:.55,hipR:[.22,-.78,.16],hipL:[.14,-.82,.1],laid:[0,-1,.35], // and the way the tool lies there
  right:[[.04,.48],[.54,.96]],left:[[.04,.48],[.64,.99]],look:[.2,.8]}; // when each hand goes there and on again; when the head looks
// The tools that are seen in a hand.
const SEEN_TOOLS=['hammer','hoe','axe','saw','needle','sword'],seenTool=a=>{const t=ACTIONS[a]?.tool;return SEEN_TOOLS.includes(t)?t:null;};
// From place a to place b of a hand, both seen from its shoulder: the way it points and how far it is are mixed apart.
function passArc(a,b,k){if(k<=0)return a;if(k>=1)return b;const bow=Math.sin(Math.PI*k),v=mixv(unit(a),unit(b),k),m=1-Math.min(1,len(v));
  let long=mix(len(a),len(b),k);long+=bow*Math.max(0,ARC.near-long);
  const h=mul(unit(add(v,[.5*m*bow,0,m*bow])),long);h[2]+=bow*step(.3,-.05,h[0])*Math.max(0,ARC.front-h[2]);return h;}
// How much too high the hips are for the leg to reach its foot, in leg lengths.
function passHigh(o,p){const m=bodyOf(o),R=turn(p.pelvis),r=legSpan(.07)*m.L;let over=-1;
  for(const [n,s] of[['L',1],['R',-1]]){const a=ankleOf(m,p['foot'+n],s,.14+p.toes[s>0?0:1]).at,h=mul(R[0],s*.049*m.wide),dx=a[0]-p.hip[0]*m.L-h[0],dz=a[2]-p.hip[2]*m.L-h[2];
    over=Math.max(over,(m.hipY+p.hip[1]*m.L+h[1]-a[1]-Math.sqrt(Math.max(.3*m.L*m.L,r*r-dx*dx-dz*dz)))/m.L);}return over;}
// Between the old action, STILL GOING ON (from), and the new (to), t from 0 to 1 in even time. Exactly from at 0 and to at 1, and as fast as each there.
function passOver(o,from,to,t){if(t<=0)return from;if(t>=1)return to;
  const e=k=>{const [a,b]=PASS[k]||[0,1];return quint((t-a)/(b-a));},out={},none={eyes:[0,0],lie:[0,0],shoulderL:[0,0],shoulderR:[0,0],wristL:[0,0],wristR:[0,0]};
  const side=t<.5?from:to; /* what is not a place or a measure changes with the picture, half way */
  for(const k of new Set([...Object.keys(from),...Object.keys(to)])){if(k==='grip'||k==='both'||k==='aim'||k==='hands')continue;const x=from[k]??none[k],y=to[k]??none[k];
    if(Array.isArray(x)&&Array.isArray(y))out[k]=mixv(x,y,e(k));else if(side[k]!==undefined)out[k]=side[k];}
  const hands={...(from.hands||{})};if(t>=.5)for(const n of['L','R'])hands[n]=to.hands?.[n];if(from.hands||to.hands)out.hands=hands;
  // the load travels from the back to the ground, or back: 0 on the back, 1 laid down
  const lay=q=>q.laid??(q.bench?1:0),was=lay(from),will=lay(to),off=was===will?0:Math.sin(Math.PI*quint((t-.2)/.6));out.laid=mix(was,will,quint((t-.2)/.6));
  // the eyes and the left hand go with it
  if(off){for(const [k,i,x] of[['head',1,.4],['head',0,.12],['eyes',1,.2]]){out[k]=(out[k]??none[k]).slice();out[k][i]+=x*off;}}
  // a foot that stands elsewhere is lifted and set, one after the other
  for(const n of['footL','footR']){const [a,b]=PASS[n],d=Math.hypot(to[n][0]-from[n][0],to[n][2]-from[n][2]),away=quint(((t-a)/(b-a)-.18)/.64);
    for(const i of[0,2])out[n][i]=mix(from[n][i],to[n][i],away);out[n][1]+=PASS.lift*(1-Math.exp(-6*d))*Math.sin(Math.PI*e(n));} /* off the ground first, then away */
  // who goes down, or gets up, does it with bent knees
  if(from.lie||to.lie){out.hip=out.hip.slice();out.hip[1]-=.42*Math.sin(Math.PI*e('lie'));}
  // never higher than the legs reach, beyond what the two ends themselves ask
  const tall=passHigh(o,out)-mix(Math.max(0,passHigh(o,from)),Math.max(0,passHigh(o,to)),e('hip'));if(tall>0){out.hip=out.hip.slice();out.hip[1]-=tall;}
  // the hands, round the shoulders; a hand that holds, at either end, goes from where it really is to where it really will be
  const tools=seenTool(from.act),other=seenTool(to.act),swap=tools!==other,held=(q,n)=>!!(q.grip&&q.grip['hand'+n]||n==='L'&&q.both!=null||n==='R'&&q.aim),
    skel=tools||other||['L','R'].some(n=>held(from,n)||held(to,n)),A=skel&&skeleton(o,from,BD_I),B=skel&&skeleton(o,to,BD_I),inv=(M,v)=>M.map(c=>dot(c,v)),
    shoulder=(K,s)=>add(K.j.chest,app(K.f.chest,socketOf(K,s))),grips={};
  for(const [n,s] of[['L',1],['R',-1]]){const hand='hand'+n,seen=(q,K)=>{if(!held(q,n))return q[hand];const v=inv(K.f.chest,sub(K.j[hand],shoulder(K,s)));return mul([s*v[0],v[1],v[2]],1/K.arm);},
      a=seen(from,A),b=seen(to,B);
    let at,grip=held(from,n)||held(to,n);
    if(swap){const way=ARC[n==='R'?'right':'left'],hip=ARC['hip'+n],[u,v]=way[t<.5?0:1],k=quint((t-u)/(v-u));at=t<.5?passArc(a,hip,k):passArc(hip,b,k);grip=held(side,n);}
    else{const h=from.habit||0,[u,v]=PASS[hand];at=passArc(a,b,quint((t-mix(u,0,h))/(mix(v,.6,h)-mix(u,0,h))));} // a habit in the old pose lets go first
    if(n==='L'&&off)at=add(at,[.3*off,.05*off,-.22*off]);
    out[hand]=at;if(grip)grips[hand]=[s,at];}
  if(swap){const g=Math.sin(Math.PI*clamp((t-ARC.look[0])/(ARC.look[1]-ARC.look[0]),0,1))**2,lean=(k,i,x)=>{out[k]=(out[k]??none[k]).slice();out[k][i]+=x*g;}; // they look where the hand goes
    lean('head',0,.3);lean('head',1,-.32);lean('neck',0,.1);lean('eyes',0,-.2);lean('eyes',1,-.22);}
  if(skel){const lies=K=>{const v=inv(K.f.chest,K.tool);return [-v[0],v[1],v[2]];},d=passArcTool(lies(A),lies(B),swap?t:-1,e('tool'));out.tool=d;
    if(Object.keys(grips).length){const K=skeleton(o,out,BD_I);out.grip={};for(const n in grips){const [s,v]=grips[n];out.grip[n]=add(shoulder(K,s),app(K.f.chest,[s*v[0]*K.arm,v[1]*K.arm,v[2]*K.arm]));}}}
  return out;}
// The way the tool lies: it goes over before the body; where it changes (t>=0), by way of hanging down at the hip.
function passArcTool(a,b,t,k){const go=(x,y,k)=>{const v=mixv(x,y,k);return unit(add(v,[0,0,(1-Math.min(1,len(v)))*1.2]));};
  if(t<0)return go(a,b,k);const [u,v]=ARC.right[t<.5?0:1],q=quint((t-u)/(v-u)),laid=unit(ARC.laid);return t<.5?go(a,laid,q):go(laid,b,q);}
