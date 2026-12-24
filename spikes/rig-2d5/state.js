'use strict';
// ---------------------------------------------------------------- what a person feels and suffers, seen in the body and the face
// Each feeling as a share 0..1 (more when the style asks for too much); nothing felt and nothing hurt: null.
function feelingsOf(o){const s=TUNE.feeling,F=o.feel;if(!s||!F)return null;const a={hurt:{}};let any=false;
  for(const k in FEEL){a[k]=clamp((F[k]||0)/100*s,0,1.4);if(a[k])any=true;}
  for(const w of F.wounds||[]){const d=clamp(w.depth*s,0,3.6),old=a.hurt[w.part];if(!old||d>old.d)a.hurt[w.part]={d,right:w.right};any=true;}
  return any?a:null;}
// How much each thing quickens or slows the cycle, and lengthens or shortens the step.
const FEEL_PACE={anger:.2,fear:.22,sadness:-.24,shame:-.1,anxiety:.12,tired:-.26,cold:.18,hungry:-.08},FEEL_STEP={anger:.16,fear:-.36,sadness:-.36,shame:-.22,anxiety:-.14,tired:-.3,cold:-.28,hungry:-.1};
function feltBy(o,table,leg,other,lo,hi){const a=feelingsOf(o);if(!a)return 1;let x=1;for(const k in table)x*=1+table[k]*a[k];for(const n in a.hurt)x*=1-(n==='leg'?leg:other)*a.hurt[n].d;return clamp(x,lo,hi);}
const feltTempo=o=>feltBy(o,FEEL_PACE,.07,.04,.58,1.4), feltStride=o=>feltBy(o,FEEL_STEP,.1,.04,.42,1.12);
// How the legs themselves go, the same at every moment: time on the ground, how the knee gives in landing, how the heel meets the ground, a hurt leg.
function moodOf(o){const a=feelingsOf(o);if(!a)return null;const {anger,fear,sadness:sad,shame,tired,cold,hungry}=a,leg=a.hurt.leg;
  return {duty:.05*tired+.055*sad+.025*shame+.015*hungry-.025*anger-.03*fear,give:clamp(1+1.6*tired+.5*hungry-.3*sad-.6*cold-.4*fear+.7*anger-.3*shame,.2,3),
    heel:.2*tired+.16*sad+.1*shame+.08*hungry-.22*anger+.12*fear,stiff:clamp(.22*cold+.1*shame,0,.4),side:leg&&(leg.right?'R':'L'),d:leg?leg.d:0};}
function felt(p,o,b,clock){const a=feelingsOf(o);if(!a)return;
  const A=ACTIONS[o.action],moving=!!A.speed,busy=!!A.tool,run=o.action==='run',sec=clock+40*(lot(o,200)+1),w=k=>Math.min(1,a[k]);
  const own=n=>p[n]=p[n].slice();for(const n of['hip','pelvis','spine','chest','neck','head','footL','footR','handL','handR','toes'])own(n);
  const {anger,fear,sadness:sad,shame,anxiety:worry,tired,cold,hungry}=a;
  // turns of the body: summed, then held within what a back and a neck can do
  const T={spine:0,chest:0,neck:0,head:0},bow=(spine,chest,neck,head,k)=>{T.spine+=spine*k;T.chest+=chest*k;T.neck+=neck*k;T.head+=head*k;};
  bow(-.07,-.13,.26,.04,anger);bow(-.17,-.07,.3,-.08,fear);bow(.09,.2,.2,.1,sad);if(moving)bow(0,.02,.06,.14,sad);bow(.06,.12,.34,.38,shame);bow(.05,.04,.1,-.04,worry);bow(.29,.16,.14,-.2,tired);bow(.1,.17,.3,-.08,cold);bow(.23,.1,-.02,-.05,hungry);
  let hipY=-.012*anger-.085*fear-.022*sad-.018*shame-.075*tired-.045*cold-.02*hungry,hipZ=-.07*fear-.02*shame,hipX=0,wide=.14*anger+.035*fear-.028*shame-.035*cold+.05*tired-.012*sad-(moving?.022*sad:0),toes=.12*anger-.3*shame-.12*fear-.1*cold+.14*tired;
  // the head that will not turn, or will not stop turning
  if(!busy){const still=1-.85*w('anger');p.head[1]*=still;p.chest[1]*=1-.5*w('anger');p.head[1]*=1-.6*w('sadness');}
  p.head[1]+=(moving?1.15:.9)*fear*stay(o,202,sec*(moving?2.3:1.5),moving?.22:.3)+.45*worry*stay(o,203,sec*1.15,.3)+(busy?.15:.62)*shame*(lot(o,204)>0?1:-1);p.head[2]+=.14*sad*(lot(o,205)>0?1:-1)+.1*shame;p.chest[1]+=.12*fear*stay(o,202,sec*1.5-.15,.4);
  if(tired){const x=sec/4.3+.09*drift(o,206,sec*.2),f=x-Math.floor(x),nod=step(.05,.72,f)*(1-step(.74,.94,f));T.neck+=.2*tired*nod;T.head+=.4*tired*nod;p.head[2]+=.12*tired*nod*(lot(o,207,Math.floor(x))>0?1:-1);}
  if(worry){hipX+=.042*worry*drift(o,208,sec*1.6);p.spine[2]+=.035*worry*drift(o,209,sec*1.3);if(!moving&&!busy)p.pelvis[1]+=.1*worry*drift(o,210,sec*.9);}
  // the weary stand on one leg and hang to that side
  if(tired&&!moving&&!busy){const s=lot(o,218)>0?1:-1;hipX+=.05*s*tired;p.spine[2]+=.05*s*tired;p.pelvis[2]-=.04*s*tired;p.head[2]+=.08*s*tired;}
  if(cold){const q=Math.min(1,cold)*(1+.5*drift(o,211,sec*2.3));p.chest[2]+=.018*q*Math.sin(sec*47);p.head[2]+=.022*q*Math.sin(sec*53+1);hipX+=.006*q*Math.sin(sec*44);
    if(!moving&&!busy){const x=sec*(1.25+.2*lot(o,212))+lot(o,221),i=Math.floor(x),f=x-i,up=lot(o,212,i)<.5?Math.sin(Math.PI*step(.2,.8,f))*w('cold'):0,n=i%2?'footL':'footR';p[n][1]+=.17*up;p[n][3]+=.3*up;hipX+=(i%2?-.04:.04)*up;hipY-=.012*up;}}
  // nobody stands still with a feeling: rage throws its weight from foot to foot and pushes the chin out; sorrow sighs
  if(!moving&&!busy){if(anger){const s=stay(o,219,sec*(1.15+.15*lot(o,222)),.4),k=w('anger');hipX+=.125*k*s;p.pelvis[2]-=.06*k*s;p.spine[2]+=.07*k*s;p.pelvis[1]+=.16*k*stay(o,220,sec*.8,.3);T.neck+=.16*k;T.head-=.2*k;hipY-=.012*k*Math.abs(s);
      p.hands={L:{curl:mix(.2,clamp(.62+1.3*stay(o,223,sec*1.7,.35),.1,1),k)},R:{curl:mix(.2,clamp(.62+1.3*stay(o,224,sec*1.6,.35),.1,1),k)}};}
    if(sad){const x=sec/(5.4+1.3*lot(o,225))+lot(o,226),f=x-Math.floor(x),up=step(.02,.2,f)*(1-step(.24,.36,f)),fall=step(.24,.36,f)*(1-step(.5,.8,f)),k=w('sadness');
      for(const n of['shoulderL','shoulderR'])p[n]=[p[n][0]+(.13*up-.04*fall)*k,p[n][1]-.03*up*k];
      T.chest-=.16*up*k-.07*fall*k;T.head+=(.16*fall-.14*up)*k;T.spine+=.04*fall*k;hipY+=(.008*up-.012*fall)*k;hipX+=.03*k*stay(o,227,sec*.3,.5);}}
  // ------------------------------------------------ hands: each thing asks for a place; they meet at the weighted middle
  const swing=[p.handL[2]-.1,p.handR[2]-.1],ask={handL:[],handR:[]};
  const want=(n,at,k,keep=0)=>{if(k>0&&!(busy&&n==='handR'))ask[n].push([at,Math.min(1,k)*(busy?.25:run?.55:1),keep]);},both=(at,k,keep)=>{want('handL',at,k,keep);want('handR',at,k,keep);};
  const lean=()=>clamp(T.spine+T.chest,-.3,.6); // arms that hang go down, not along a bent chest
  both(moving?[.24,-.97,.06]:[.4,-.86,.08],(moving?.8:.92)*anger,moving?1.3:.3);both([.08,-.98,.04+.9*lean()],.9*sad,.12);both([.12,-.96,.02+.9*lean()],.85*tired,.6);
  if(fear){const q=.012*Math.sin(sec*17)*fear;want('handR',[-.13,-.36+q,.53],.95*fear,.1);want('handL',[-.1,-.46-q,.52],.95*fear,.1);}
  want('handR',[-.02,-.89,.44],.95*shame,.06);want('handL',[-.04,-.86,.46],.95*shame,.06);
  if(worry){const on=Math.min(1,worry*1.25)*step(-.6,.3,drift(o,213,sec*.3)+.5*(worry-.6)),r=sec*5.5+drift(o,214,sec);
    want('handR',[-.24+.04*Math.sin(r),-.45+.04*Math.cos(r),.58],on,.1);want('handL',[-.24-.04*Math.sin(r),-.53-.04*Math.cos(r),.53],on,.1);}
  if(cold){const rub=.085*Math.sin(sec*(9+lot(o,215)))*step(-.5,0,drift(o,215,sec*.4));want('handR',[-.3,-.16+rub,.55],1.6*cold);want('handL',[-.25,-.4-rub,.52],1.6*cold);}
  if(hungry){const n=lot(o,216)>0?'handL':'handR',on=step(-.8,-.35,drift(o,217,sec*.33)+.6*(hungry-.6)),r=sec*3.1;want(n,[-.14+.03*Math.sin(r),-.63+.03*Math.cos(r),.65],Math.min(1,hungry*1.2)*on*1.3);want(n==='handL'?'handR':'handL',[.3,-.89,.18],.8*hungry*on,.6);}
  if(shame&&!busy)for(const n of['shoulderL','shoulderR'])p[n]=[p[n][0]+.09*shame,p[n][1]+.03*shame]; // elbows out, clear of the sides
  // ------------------------------------------------ wounds
  const hold={}; // places that win over every feeling
  const {leg,arm,body,head:crown,face:cheek}=a.hurt;let flung=0; // the weight thrown on a hurt leg
  if(leg){const d=leg.d,n=leg.right?'footR':'footL',s=leg.right?1:-1;let load=.25; // s: toward the sound side
    if(moving&&GAITS[o.action]){const l=gaitLeg(o.action,leg.right?'R':'L',b,moodOf(o));// the weight on it, as a smooth swell round the middle of its short time down
      load=((1+Math.cos(TAU*(l.u-l.D/2)))/2)**3*paceSize(o,b)*(run?.6:1);// the step itself is shorter from the start (moodOf)
      // the body drops onto the hurt leg and the trunk is thrown over it, to take the weight off the hip
      hipY-=.064*d*load;hipX-=s*.038*d*load;T.spine+=.11*d*load;T.head+=.05*d*load;p.spine[2]+=s*.22*d*load;p.head[2]-=s*.09*d*load;flung=load*d*paceSize(o,b)*(o.over==='cloak'?.3:1); /* a cloak holds the arm in */}
    else{hipX+=s*.045*d;hipY-=.007*d;p[n][0]+=.028*d;p[n][2]+=(busy?0:.075*d);p[n][3]+=busy?0:.13*d;p[n][1]+=busy?0:.006*d;}
    p.pelvis[2]+=s*.035*d;p.spine[2]-=s*.04*d;p.head[2]+=s*.025*d;
    if(!busy){const free=leg.right?'handR':'handL',other=leg.right?'handL':'handR';if(d>1.5){want(free,[.06,-.86,.22],(d-1)*.4);want(other,[.45,-.8,.1],(d-1)*.3,.4);}}}
  if(arm){const d=arm.d,n=arm.right?'handR':'handL',k=Math.min(1,.45+.2*d),s=arm.right?1:-1;
    if(busy){p[n][1]-=.06*d;p[n][2]-=.035*d;}else{hold[n]=[[-.24,-.73+.055*d,.53+.012*d],k];if(d>1.5)want(arm.right?'handL':'handR',[-.23,-.8,.5],(d-1.5)*.7);} // badly hurt, the other hand bears it up
    T.spine+=.035*d;T.head+=.04*d;p.spine[2]+=s*.03*d;p.head[1]-=s*.07*d;}
  if(body){const d=body.d,s=body.right?1:-1,side=body.right?'handR':'handL',n=arm&&arm.right===body.right?(body.right?'handL':'handR'):side;
    T.spine+=.07*d;T.chest+=.045*d;T.head+=.03*d;hipY-=.012*d;p.spine[2]+=s*.085*d;p.chest[2]+=s*.04*d;p.neck[2]-=s*.06*d;
    if(!busy)hold[n]=[n===side?[-.1,-.6,.42]:[-.66,-.57,.5],Math.min(1,.4+.22*d)];}
  for(const [wound,face] of[[crown,false],[cheek,true]])if(wound){const d=wound.d,s=wound.right?1:-1;let n=wound.right?'handR':'handL';
    p.head[2]+=s*.09*d;p.head[1]*=1-.2*d;T.neck+=.05*d;T.head+=.05*d;
    if(arm&&(arm.right?'handR':'handL')===n)n=n==='handR'?'handL':'handR';
    // the hand goes to the place, stays a while and comes back; never aimed straight against the elbow's lean, or it flips over
    const x=sec/(7.4-.9*d)+(face?.5:0),f=x-Math.floor(x),on=step(.02,.28,f)*(1-step(.34+.1*d,.62+.1*d,f));
    if(!busy&&on>0){const own=(n==='handR')===wound.right,at=face?[own?0:-.52,.46,own?.22:.3]:[own?.06:-.62,.54,own?.1:.3];if(!hold[n]||on>.001)hold[n]=[hold[n]?mixv(hold[n][0],at,on):at,hold[n]?mix(hold[n][1],1,on):on,true];T.head+=.1*on*(d/3);p.head[2]+=s*.08*on;}}
  // ------------------------------------------------ put together
  [['handL',0],['handR',1]].forEach(([n,i])=>{let sum=0,rest=1,keep=0,at=[0,0,0];for(const [t,k,kp] of ask[n]){sum+=k;rest*=1-k;at=add(at,mul(t,k));keep+=kp*k;}
    const base=p[n];let out=base;if(sum>0){at=mul(at,1/sum);at[2]+=swing[i]*keep/sum;const k=1-rest;out=mixv(base,at,k);out[2]+=.16*Math.sin(Math.PI*k)*clamp((base[0]-at[0])*2,0,1);} // out in front on the way across
    if(hold[n]){const [t,k,up]=hold[n],from=out;out=mixv(from,t,k);const arc=Math.sin(Math.PI*k);if(up){out[0]+=.38*arc;out[2]+=.1*arc;}else out[2]+=.14*arc; }
    p[n]=out;});
  // the arm on the sound side flies out to keep the balance as the bad step lands
  if(flung&&!busy){const n=leg.right?'handL':'handR';if(!(arm&&arm.right!==leg.right)){p[n][0]+=.17*flung;p[n][1]+=.085*flung;p[n][2]+=.03*flung;}}
  // every footfall is felt: arms held to the breast jolt, the weary drop onto each foot and their loose arms swing late
  if(moving){const j=Math.max(0,Math.cos(2*TAU*(b-.09)))**2*paceSize(o,b),held=Math.min(1,fear+shame+cold),late=Math.cos(TAU*(b-.2))*paceSize(o,b);
    hipY-=.055*tired*j;T.head+=.11*tired*j;T.spine+=.04*tired*j;
    for(const [n,s] of[['handL',1],['handR',-1]]){if(busy)break;p[n][1]-=.15*held*j+.07*tired*j;p[n][2]+=.1*held*j-s*.07*held*late+s*.2*Math.min(1,tired)*late;}
    for(const n of['shoulderL','shoulderR'])p[n]=[p[n][0]+.09*held*j-.03*Math.min(1,tired),p[n][1]];}
  // a walking arm that is angry, sad or ashamed swings less even where nothing else moves it
  if(moving){const k=1-clamp(.65*sad+.2*shame+.2*fear,0,.75);for(const [n,m] of[['handL',arm&&!arm.right],['handR',arm&&arm.right]])p[n][2]=.1+(p[n][2]-.1)*(m?1:mix(1,k,run?.5:1));}
  // a hand that crosses the body goes in front of it, never through
  if(!busy)for(const n of['handL','handR']){const q=p[n];q[2]=mix(q[2],Math.max(q[2],.5),step(.02,.22,-q[0])*step(-1.02,-.85,q[1])*(1-step(.3,.45,q[1])));}
  const lim=(x,lo,hi)=>x<0?lo*Math.tanh(x/lo):hi*Math.tanh(x/hi),sum=lim(T.spine,-.24,.46);
  const chest=lim(T.chest,-.22,.38),neck=lim(T.neck,-.25,.55),head=lim(T.head,-.35,.6),over=sum+chest+neck+head,room=over>.8?(.8+.5*Math.tanh((over-.8)/.5)-sum-chest)/(neck+head):1; // all together still no doubling up
  p.spine[0]+=sum;p.chest[0]+=chest;p.neck[0]+=neck*room;p.head[0]+=head*room;
  p.hip[0]+=hipX;p.hip[1]+=lim(hipY,-.13,.02)*(moving?.7:1);p.hip[2]+=hipZ-.05*clamp(sum,0,.5); // a bent back pushes the seat behind
  wide=lim(wide,-.045,.14);for(const n of['footL','footR']){p[n][0]+=wide;if(moving)p[n][1]*=1-clamp(.8*tired+.25*sad+.2*hungry+.15*cold,0,.8);}
  p.toes[0]+=toes;p.toes[1]+=toes;
  if(moving){p.spring=1+.6*w('anger')-.45*w('sadness')+.25*w('tired')-.3*w('fear')-.3*w('cold');
    // anger swings straight arms with clenched fists
    if(anger&&p.hands&&!busy)p.hands={L:{curl:mix(p.hands.L.curl,.95,w('anger'))},R:{curl:mix(p.hands.R.curl,.95,w('anger'))}};}} // anger treads hard, sorrow and weariness have no spring
// What the face shows. browIn: inner ends up (+) or down; lid: shut (+) or wide; curve: corners of the mouth up (+) or down.
function moodFace(o){const a=feelingsOf(o),m={browIn:0,browUp:0,lid:0,curve:0,open:0,pale:0,flush:0};if(!a)return m;
  const put=(k,v)=>{if(k)for(const n in v)m[n]+=v[n]*Math.min(1,k);};
  put(a.anger,{browIn:-1,browUp:-.35,lid:.2,curve:-.6,flush:1});put(a.fear,{browIn:.6,browUp:1,lid:-.9,curve:-.3,open:.8,pale:.9});
  put(a.sadness,{browIn:1,browUp:-.1,lid:.4,curve:-1,pale:.25});put(a.shame,{browIn:.45,browUp:-.3,lid:.65,curve:-.35,flush:.85});
  put(a.anxiety,{browIn:.75,browUp:.35,lid:-.2,curve:-.45,open:.1,pale:.25});put(a.tired,{browUp:-.45,lid:.75,curve:-.2,open:.25,pale:.45});
  put(a.cold,{browIn:.3,lid:.3,curve:-.35,open:.3,pale:.7});put(a.hungry,{browIn:.35,lid:.25,curve:-.3,open:.12,pale:.6});
  for(const n in a.hurt){const d=a.hurt[n].d/3;put(d,{browIn:.55,browUp:-.3,lid:.55,curve:-.6,open:.25,pale:.55});}
  for(const k in m)m[k]=clamp(m[k],-1,1);return m;}
