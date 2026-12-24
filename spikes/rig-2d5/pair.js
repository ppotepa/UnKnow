'use strict';
// ---------------------------------------------------------------- two people: how they stand to each other and what their bodies say
// Places and turns stay put while the clock runs: the feet never slide, only the body drifts over them (bonded).
const bdSide=(f={})=>{const v=k=>(f[k]||0)/100,like=Math.max(0,v('liking')),trust=v('trust'),fam=v('familiarity');
  return {like,dislike:Math.max(0,-v('liking')),trust:Math.max(0,trust),doubt:Math.max(0,-trust),respect:Math.max(0,v('respect')),scorn:Math.max(0,-v('respect')),fear:v('fear'),host:v('hostility'),grudge:v('resentment'),fam,
    close:clamp(like*(.6+.4*fam)+.3*Math.max(0,trust)*fam,0,1)};};
// How far the clothes and what is carried reach from the middle: aside, ahead, behind.
const bdRoom=o=>{const t=OUTFITS[o.outfit]||{},g=.6+.4*shown(o,'build',TUNE.girth),full=(t.hem==='ankle'?.022:0)+(t.wide>1?.012:0)+(o.over==='cloak'?.022:0),pack=o.carry==='shield'?.05:o.carry&&o.carry!=='none'?.085:0;
  return {side:.158*g+full,front:.1*g+full*.7,back:.095*g+full+pack};};
const bdReach=(o,th)=>{const r=bdRoom(o),s=Math.sin(th);return Math.hypot(r.side*Math.cos(th),(s>0?r.front:r.back)*s);};
const bdBow=(o,th)=>Math.max(0,skeleton(o,poseOf({...o,phase:0,cycle:0,partner:null},0),BD_I).j.head[2])*Math.sin(Math.max(0,th));
const bdMoves=o=>ACTIONS[o.action].speed>0, bdWorks=o=>!!ACTIONS[o.action].tool;
const bdSoft=(x,y,k=.03)=>{const h=Math.max(0,k-Math.abs(x-y));return Math.max(x,y)+h*h/(4*k);}; // the larger of two, without a corner
function pairUp(a,b,bond,back,clock){const k=TUNE.bonds,A=bdSide(bond),B=bdSide(back),a2={...a},b2={...b};
  // the gap follows from both: the one who fears backs off, the hostile one presses nearer
  const push=s=>Math.max(.33*s.fear,.18*s.host,.1*s.dislike,.1*s.grudge),pa=push(A),pb=push(B);
  const want=.6-.092*(A.close+B.close)+Math.max(pa,pb)+.2*Math.min(pa,pb)-.07*(A.host*B.fear+B.host*A.fear);
  let d=clamp(.6+(want-.6)*k,.3,1.05);
  if(bdMoves(a)&&bdMoves(b)){ // side by side, one way, in one step
    b2.action=a.action;b2.cycle=a.cycle;b2.phase=a.phase;d=bdSoft(d,bdRoom(a).side+bdRoom(b).side+.115) /* room for swinging arms */;
    a2.at=[-d/2,-.11*A.fear*k];a2.turn=0;b2.at=[d/2,-.11*B.fear*k];b2.turn=0;}
  else if(bdWorks(a)||bdWorks(b)){ // one works, the other watches from where no tool reaches
    const both=bdWorks(a)&&bdWorks(b),aw=bdWorks(a),W=aw?a2:b2,O=aw?b2:a2,far=Math.max(ACTIONS[W.action].tool==='sword'?.95:.72,d);
    W.at=[-far/2,0];W.turn=.2;O.at=[far/2,-.08];O.turn=both?-.2:-1.1;}
  else{ // each turns by what they themselves hold: the hostile squarely, who dislikes or is ashamed away
    const way=(S,o)=>{const shame=(o.feel&&o.feel.shame||0)/100,away=clamp(Math.max(S.dislike,S.grudge,shame,.6*S.scorn),0,1);let t=45+7*S.close-10*S.fear;t=mix(t,-12,away);t=mix(t,86,S.host);return clamp(45+(t-45)*k,-30,86)*RAD;};
    const ta=way(A,a),tb=way(B,b);d=bdSoft(d,bdReach(a,ta)+bdReach(b,tb)+.035);d=bdSoft(d,bdBow(a,ta)+bdBow(b,tb)+.215); // bowed heads need room as well
    a2.at=[-d/2,0];a2.turn=ta;b2.at=[d/2,0];b2.turn=-tb;}
  a2.partner={o:b2,bond,back};b2.partner={o:a2,bond:back,back:bond};return [a2,b2];}

// ---------------------------------------------------------------- what the body does toward the other
const BD_I=[[1,0,0],[0,1,0],[0,0,1]];
const bdWrap=a=>a-TAU*Math.round(a/TAU);
// a on and off again, once in each spell: share is how much of the spell, soft the time to come and go
function bdSpell(o,ch,clock,every,share,soft=.4){const x=clock/every+(lot(o,ch)+1)*3,i=Math.floor(x),f=x-i,r=soft/every,s=Math.max(0,1-share-r)*(lot(o,ch+1,i)+1)/2;
  return step(s,s+r,f)*(1-step(s+share,s+share+r,f));}
// Where the head is, roughly: from the action alone, so that it asks nothing of the other's feelings toward us.
const bdHead=o=>{const t=o.phase||0,p=ACTIONS[o.action].at(t,o,(o.cycle||0)+t);if(!p.lie)return toScene(o,skeleton(o,p,BD_I).j.head);
  const M=layTurn(p),K=skeleton(o,p,M),h=sub(K.j.head,mul(M[1],K.hipY));return toScene(o,[h[0],K.h*.5,h[2]]);}; // of one who lies: near the ground, away from the hips
// The other as they stand, without any touch; with alone, without any thought of us.
const bdOther=(x,clock,alone)=>poseOf({...x,partner:alone?undefined:{...x.partner,quiet:true}},clock);
function bonded(p,o,b,clock){const k=TUNE.bonds;if(!(k>0)||!o.partner)return;
  const you=o.partner.o,me=you.partner.o,S=bdSide(o.partner.bond),A=ACTIONS[o.action],walks=bdMoves(o),free=!A.tool,w=x=>clamp(x*k,0,1);
  const dir=fromScene(o,[(you.at||[0,0])[0],0,(you.at||[0,0])[1]]),far=Math.hypot(dir[0],dir[2])||1,dx=dir[0]/far,dz=dir[2]/far,side=dx>0?1:-1,near=dx>0?'handL':'handR',off=dx>0?'handR':'handL';
  const plus=(n,i,x)=>{p[n]=p[n].slice();p[n][i]+=x;},go=(n,to,t)=>{if(t>0)p[n]=mixv(p[n],to,Math.min(1,t));};
  // in step, and with steps of one length, so that both walk over one ground
  if(walks&&bdMoves(you)&&me.at[0]>you.at[0]){const r=clamp(strideOf(you)*bodyOf(you).L*sizeOf(you)/(strideOf(o)*bodyOf(o).L*sizeOf(o)),.6,1.6),m=mix(1,r,w(1));plus('footL',2,p.footL[2]*(m-1));plus('footR',2,p.footR[2]*(m-1));}
  // known friends take on a little of each other's bearing, a moment later
  const mirror=.6*step(.2,.8,S.fam)*step(.15,.7,S.like)*w(1);
  if(mirror>0&&!walks&&free&&!bdWorks(you)){const late=1.3,T=ACTIONS[you.action].time/tempoOf(you),t=(you.cycle||0)+(you.phase||0)-late/T,q=bdOther({...you,cycle:Math.floor(t),phase:t-Math.floor(t)},clock-late,true);
    plus('spine',2,-mirror*q.spine[2]);plus('head',2,-mirror*q.head[2]);plus('hip',0,-mirror*.6*q.hip[0]);plus('spine',0,mirror*.5*(q.spine[0]));go('handL',q.handR,mirror*.6);go('handR',q.handL,mirror*.6);}
  // the weight drifts, and the trunk goes toward who is liked and away from who is feared
  const lean=k*(.085*S.like*(.5+.5*S.fam)-.14*S.fear+.055*S.host-.035*S.grudge-.02*S.dislike)*(walks?.4:1),sec=clock+17*(lot(o,300)+1);
  plus('spine',0,lean*dz);plus('spine',2,-lean*dx);plus('chest',0,.4*lean*dz);
  if(!walks){plus('hip',0,.25*lean*dx+.022*Math.min(1,k)*drift(o,301,sec/4.3));plus('hip',2,.25*lean*dz+.018*Math.min(1,k)*drift(o,302,sec/5.1));plus('chest',1,.06*Math.min(1,k)*drift(o,303,sec/3.7));}
  // the chest: put forward in anger, drawn in by fear, a shoulder turned in a grudge
  plus('spine',0,k*(-.06*S.host+.07*S.fear));plus('chest',0,k*(-.09*S.host+.05*S.fear));plus('chest',1,-k*side*(.2*S.grudge*(1-S.host)+.1*S.fear));
  if(!walks&&free){const f=w(S.host);plus('footL',0,.09*f);plus('footR',0,.09*f);plus('footL',2,.1*f);plus('footR',2,-.08*f);plus('hip',1,-.025*f);} // set to stand their ground
  // the arms
  if(free){const pace=walks?.4:1,open=S.trust*(.4+.6*S.like),shut=S.doubt*(1-S.host),cross=S.grudge*(1-S.host)*(1-S.fear);
    for(const n of['handL','handR']){if(!walks)go(n,[.26,-.86,.24],w(open)*.85);go(n,[-.12,-.7,.36],w(shut)*pace);}
    go(off,[.34,-.8,.02],w(S.host)*pace);go(near,[-.08,-.45,.46],w(S.host)*(walks?.5:1)); // one fist drawn up, the other elbow out
   
    // crossed: the hands go forward first and only then across, so that they never dip into the trunk
    const c=w(cross)*(walks?.6:1),round=clamp((7.5-o.heads)/3.5,0,1),bulk=shown(o,'build',TUNE.girth),deep=(.068*(1+.12*round)*bulk+.036*(1+.4*round)*(.55+.45*bulk)*TUNE.limbs)/.32+.03;
    for(const [n,y,z] of[['handL',-.36,deep],['handR',-.45,deep+.09]])if(c>0){const h=p[n];p[n]=[mix(h[0],-.54,c*c),mix(h[1],y,c),mix(h[2],Math.max(z,h[2]),Math.min(1,2.5*c))];}
    go(off,[-.14,-.66,.34],w(S.fear)*pace*.8);go(near,[.34*Math.abs(dx)-.1,-.2,.62],w(S.fear)*(walks?.6:1));}
  // where the eyes go
  let share=.24+.58*S.like+.1*S.fam;share=mix(share,.12,S.dislike);share=mix(share,.14,S.grudge);share=mix(share,.18,S.fear);share=mix(share,1,S.host);
  const see=Math.max(bdSpell(o,310,clock,5.6,share,.45),S.host*S.host),shy=Math.min(1,Math.max(S.fear,.7*S.grudge,.5*S.dislike)*(1-S.host)),seeing=w(see*(.92+.08*S.like)),away=w((1-see)*shy);
  const eye=fromScene(o,bdHead(you)),mine=fromScene(o,bdHead(o)),v=sub(eye,mine),past=S.scorn*(1-S.host);
  const now=n=>p.pelvis[n]+p.spine[n]+p.chest[n]+p.neck[n]+p.head[n];
  const wy=Math.atan2(v[0],v[2])+side*.5*past*Math.min(1,k),wx=-Math.atan2(v[1],Math.hypot(v[0],v[2]))-.12*past*k+.1*S.host*k;
  const cy=now(1),cx=now(0);
  let turnBy=bdWrap(wy-cy)*seeing+bdWrap(wy-side*1.25-cy)*away,nod=(wx-cx)*seeing+(.3-cx)*away;
  // the neck goes 65 degrees and no further; the chest takes the rest
  turnBy=clamp(turnBy,-2,2);{const rel=p.neck[1]+p.head[1]+turnBy*.82,most=1.13,knee=.85,m=Math.abs(rel),held=m<knee?rel:Math.sign(rel)*(knee+(most-knee)*Math.tanh((m-knee)/(most-knee)));
    plus('chest',1,turnBy*.18+.7*(rel-held));plus('spine',1,.3*(rel-held));plus('head',1,held-p.neck[1]-p.head[1]);}
  plus('head',0,clamp(nod,-.45,.45));
  // a small bow of respect, and the nods of one who listens
  plus('head',0,k*.2*S.respect*bdSpell(o,320,clock,9,.14,.5));
  if(you.talk&&!o.talk){const on=bdSpell(o,330,clock,4.1,.3,.25)*(1-.8*Math.max(S.host,S.scorn,S.grudge));if(on>0)plus('head',0,.13*Math.min(1,k)*on*Math.sin(clock*8.5));}
  if(!o.partner.quiet){const t=bondTouch(o,p,clock);if(t){p.grip={...p.grip,[t.hand]:t.at};}}}

// ---------------------------------------------------------------- a hand on the shoulder, a clasp of hands
// Both reckon the moment from the two gait numbers, the places and the clock, and so come to the same one.
const BD_EVERY=13;
function bondMoment(o,clock){const P=o.partner,you=P.o,me=you.partner.o,both=[bdSide(P.bond),bdSide(P.back)];let well=clamp(TUNE.bonds,0,1);
  for(const S of both)well*=step(.45,.7,S.like)*step(.45,.7,S.trust)*(1-step(.05,.4,Math.max(S.fear,S.host,S.grudge)));
  if(well<=0||bdWorks(o)||bdWorks(you))return null;
  const left=me.at[0]<you.at[0]?me:you,right=left===me?you:me,seed={gait:(left.gait||0)*1.31+(right.gait||0)*7.77},x=clock/BD_EVERY+(lot(seed,340)+1)*2,i=Math.floor(x),sec=(x-i)*BD_EVERY;
  if(lot(seed,341,i)>-.4)return null; // most spells pass without a touch
  const from=1+(lot(seed,342,i)+1)*2.5,hold=1.6+(lot(seed,343,i)+1),e=step(from,from+.8,sec)*(1-step(from+.8+hold,from+1.6+hold,sec));
  if(e<=0)return null;return {e:e*well,kind:lot(seed,344,i)>0?'clasp':'shoulder',giver:(lot(seed,345,i)>0?left:right)===me};}
// The hand and the place it goes to, in the figure's own space; miss is measured against at.
function bondTouch(o,p,clock){const m=bondMoment(o,clock);if(!m||m.kind==='shoulder'&&!m.giver)return null;
  const you=o.partner.o,me=you.partner.o,mine=skeleton(me,bdOther(me,clock),BD_I),theirs=skeleton(you,bdOther(you,clock),BD_I),
    sideOf=(x,y)=>fromScene(x,[y.at[0],0,y.at[1]])[0]>0?'L':'R',n=sideOf(me,you),yn=sideOf(you,me),
    s=toScene(me,mine.j['shoulder'+n]),ys=toScene(you,theirs.j['shoulder'+yn]),arm=.336*mine.k;
  let goal;
  if(m.kind==='shoulder'){ // on the upper arm, a little below the shoulder, on the side turned to us
    const bone=mixv(ys,toScene(you,theirs.j['elbow'+yn]),.22),out=unit(add(unit(sub(s,bone)),add(mul(app(ry(you.turn),[0,0,1]),.5),[0,.35,0]))),skin=add(bone,mul(out,.036*theirs.thick));goal=sub(skin,mul(unit(sub(skin,s)),.024));}
  else{ // the hands meet between the two, low and a little to the front
    const mid=mixv(s,ys,.5),front=unit(add(app(ry(me.turn),[0,0,1]),app(ry(you.turn),[0,0,1]))),meet=add(mid,add(mul(front,.07),[0,-.17,0]));goal=sub(meet,mul(unit(sub(meet,s)),.02));}
  const at=fromScene(me,goal),e=m.e*(1-step(arm*.97,arm*1.06,len(sub(goal,s)))); // out of reach: no touchif(e<=0)return null;
  // from where the hand would have been, along a way that rises a little on the way
  const q={...o},c=Object.fromEntries(Object.entries(p).map(([key,x])=>[key,Array.isArray(x)?x.slice():x]));layered(c,q,clock);
  const hand='hand'+n,from=skeleton(me,c,BD_I).j[hand],via=add(mixv(from,at,e),[0,(m.kind==='shoulder'?.035:.012)*Math.sin(Math.PI*e),0]);
  return {hand,at:via,goal:at,e,kind:m.kind,side:yn};}
