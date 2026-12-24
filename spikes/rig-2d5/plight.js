'use strict';
// ---------------------------------------------------------------- what befalls a body, and what it does with its whole self: listening, on guard, struck, dazed, asleep, dead
// own: the action moves the whole body itself, without the small habits of one who waits. lies: the body is on the ground.
// p.lie is [how far it has tipped back, how far it is rolled to its left side] in radians; figure (dress.js) lays it down so that it touches the ground.
const HIT_T=1.15, // a blow taken: how far the body is thrown by it, by seconds after the blow; each part answers a little later
  HIT=[[0,0],[.1,1],[.17,1.06],[.34,.62],[.6,.2],[.85,.02],[1.15,0]],HIT_LATE={hip:.02,pelvis:.02,spine:0,chest:0,head:.05,handL:.07,handR:.06};
Object.assign(ACTIONS,{
  // turned a little to the one who speaks, the head to one side, a nod now and then
  listen:{time:3.2,at(t,o,b){const p=ACTIONS.idle.at(t),s=lot(o,600)>0?1:-1,x=b*.8+lot(o,601),i=Math.floor(x),n=(x-i)*4,nod=lot(o,602,i)>-.5?step(0,.3,n)*(1-step(.9,1.5,n))*Math.abs(Math.sin(n*4.4)):0;
    p.spine[0]=.05;p.chest[0]+=.03;p.head=[p.head[0]+.02+.17*nod,.06*s,.11*s];p.neck[0]=.05*nod;return p;}},
  // the sword across before the body, the free arm up, the weight low between the feet; it gives and comes up again
  defend:{time:1.8,tool:'sword',at(t){const p=rest(),b=Math.sin(TAU*t),c=Math.sin(TAU*t*2+.6);p.hip=[.02*b,-.1-.012*c,-.03];p.pelvis=[.05,-.3,0];p.spine=[.1,.03,0];p.chest=[.1,-.05,0];p.neck=[0,.12,0];p.head=[-.06,.18,0];
    p.footL=[.08,0,.2,0];p.footR=[.12,0,-.2,.08];p.handR=[-.04+.02*b,-.34+.02*c,.62];p.handL=[.08,-.12+.03*c,.6-.02*b];p.tool=[-.62+.05*b,.74,.26];p.hands={L:{curl:.75}};return p;}},
  hit:{time:HIT_T,own:true,at(t){const p=rest(),x=n=>{const s=((t*HIT_T-HIT_LATE[n])%HIT_T+HIT_T)%HIT_T;return wkCurve(HIT,s);},h=x('hip'),c=x('chest'),a=x('head');
    p.hip=[-.02*h,-.05*h,-.16*h];p.pelvis=[-.08*h,.14*h,0];p.spine=[-.16*c,.16*c,.05*c];p.chest=[-.2*c,.24*c,.06*c];p.neck=[-.16*a,.1*a,0];p.head=[-.3*a,.22*a,.12*a];
    const l=x('handL'),r=x('handR');p.handL=[.07+.5*l,-.96+.42*l,.08+.36*l];p.handR=[.07+.42*r,-.96+.52*r,.08+.3*r];for(const n of['shoulderL','shoulderR'])p[n]=[.12*c,-.05*c];
    // one foot goes back to catch the fall and comes home again
    const s=t*HIT_T,u=(s-.03)/.28,v=(s-.64)/.44,up=x=>Math.sin(Math.PI*quint(x)),away=quint((u-.18)/.64)-quint((v-.18)/.64);p.footR=[.05*away,.09*(up(u)+up(v)),-.34*away,.2*(quint(u)-quint(v))];p.footL=[0,0,0,-.12*h];
    p.shut=s<.32;p.open=.8*c;p.hands={L:{curl:mix(.2,.02,l)},R:{curl:mix(.2,.02,r)}};return p;}},
  // the head hangs and rolls, the arms dangle, the knees give; round and round, nearly falling
  stunned:{time:2.6,own:true,at(t,o,b){const p=rest(),q=b+.06*drift(o,610,b*1.7),s=Math.sin(TAU*q),c=Math.cos(TAU*q),d=Math.sin(TAU*q*2+1);
    p.hip=[.075*s,-.075-.02*d,.05*c-.02];p.pelvis=[.04,.05*c,-.05*s];p.spine=[.13-.06*c,.04*s,-.09*s];p.chest=[.13-.03*c,.05*s,-.03*s];p.neck=[.24,0,.05*c];p.head=[.24+.07*Math.cos(TAU*q-.9),.1*c,.24*Math.sin(TAU*q-.9)];
    p.footL=[.13,0,.05,0];p.footR=[.13,0,-.06,0];const w=Math.sin(TAU*q-1.1),v=Math.cos(TAU*q-1.1);p.handL=[.14+.07*w,-.95,.22-.05*v];p.handR=[.14-.07*w,-.95,.2-.06*v];for(const n of['shoulderL','shoulderR'])p[n]=[-.03,.05];
    p.lid=.75;p.open=.3;p.hands={L:{curl:.12},R:{curl:.12}};return p;}},
  // on the side, the knees drawn up, a hand under the cheek
  sleep:{time:4.4,own:true,lies:true,at(t,o){const p=rest(),b=t<.42?ease(t/.42):1-ease((t-.42)/.58),k=.5+.5*lot(o,620);p.lie=[-Math.PI/2,-1.2];
    p.hip=[0,-.24,.09];p.pelvis=[.2,0,0];p.spine=[.16,0,0];p.chest=[.16-.035*b,0,0];p.neck=[.12,0,.1];p.head=[.12+.012*b,-.12,.1];
    p.footL=[-.02,.3+.08*k,.02,.5];p.footR=[0,.22,-.08,.5];p.handR=[-.3,.2,.6];p.handL=[-.26,-.42,.62];p.shoulderL=[.05*b,.02];p.shut=true;p.hands={L:{curl:.35},R:{curl:.1}};return p;}},
  // on the back as they fell, the arms away from the body, the head to one side
  death:{time:4,own:true,lies:true,at(t,o){const p=rest(),r=n=>lot(o,630+n),s=r(0)>0?1:-1;p.lie=[-Math.PI/2,.1*r(1)];p.hip=[0,-.03,0];p.spine=[0,0,.06*s];p.chest=[-.03,0,.04*s];p.neck=[0,.2*s,0];p.head=[-.04,.55*s,.1*s];
    p.footL=[.13+.04*r(2),s>0?.12:0,s>0?.05:0,.55];p.footR=[.13+.04*r(3),s>0?0:.12,s>0?0:.05,.55];p.toes=[.25,.25];
    const fling=(a,b)=>{const x=.75+.3*a;return [.985*Math.sin(x),-.985*Math.cos(x),-.1+.04*b];};p.handL=fling(r(4),r(5));p.handR=fling(r(6),r(7));p.shut=r(8)>-.4;p.open=.25;p.hands={L:{curl:.3},R:{curl:.25}};return p;}}});
// Whoever lies has put the load down, and nothing is left of what they felt but the breath.
function laidDown(p,o,clock){p.act=o.action;p.laid=1;return p;}
// How far a body has been laid down, 0 to 1, and the turn that lays it.
const lying=p=>p.lie?clamp(-p.lie[0]/(Math.PI/2),0,1):0,layTurn=p=>mm(rx(p.lie[0]),ry(p.lie[1]));

// ---------------------------------------------------------------- children: how tall at an age beside a grown person, how many heads tall beside one, length of the legs
const GROWN=[[3,.55,.7,.92],[6,.66,.79,.96],[10,.79,.88,.99],[14,.92,.95,1.01],[17,1,1,1]];
function grownOf(age){if(!(age<17))return GROWN[4];let i=0;while(i<3&&age>GROWN[i+1][0])i++;return mixv(GROWN[i],GROWN[i+1],clamp((age-GROWN[i][0])/(GROWN[i+1][0]-GROWN[i][0]),0,1));}
const sizeOf=o=>grownOf(o.age)[1],youngOf=o=>1-step(6,17,o.age);
