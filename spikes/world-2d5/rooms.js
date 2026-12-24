'use strict';(()=>{
// ---------------------------------------------------------------- what stands in a house, and where one looks at it from
// Everything is worked out from the house's description alone, in the house's own metres. Footprints are measured on the
// built solids, so that nothing is placed by a guessed size.
const EDGE=.015,TURN={back:0,front:180,left:90,right:-90},BODY=.24,CELL=.1;
const cap=(a,lo,hi)=>Math.max(lo,Math.min(hi,a));
const extents=new Map();
function extentOf(t){const {at,turn,inside,...d}=t,key=JSON.stringify(d);let e=extents.get(key);if(!e){const k=solidOf({...t,at:[0,0]}),lo=[1e9,1e9,1e9],hi=[-1e9,-1e9,-1e9];
    for(let n=0;n<k.nv;n++)for(let a=0;a<3;a++){const v=k.v[n*8+a];if(v<lo[a])lo[a]=v;if(v>hi[a])hi[a]=v;}extents.set(key,e={lo,hi});}return e;}
// the box a turned thing takes, its origin at x,z
function boxAt(e,x,z,turn){const c=Math.cos(turn*RAD),s=Math.sin(turn*RAD),X=[],Z=[];for(const a of[e.lo[0],e.hi[0]])for(const b of[e.lo[2],e.hi[2]]){X.push(x+a*c+b*s);Z.push(z+b*c-a*s);}
  return {x0:Math.min(...X),x1:Math.max(...X),z0:Math.min(...Z),z1:Math.max(...Z),y0:e.lo[1],y1:e.hi[1]};}
const meet=(a,b,gap=0)=>a.x0<b.x1+gap&&a.x1>b.x0-gap&&a.z0<b.z1+gap&&a.z1>b.z0-gap;

// ---- the ground floor: its inner faces, its windows by wall, the way in and the fire
function floorOf(d){const P=housePlan(d),R=P.rooms[0],windows=[];
  for(const side of['front','back','left','right'])for(const h of P.sides[side][0].holes)if(h.what==='window'){const [a,b]=side==='front'||side==='left'?[h.x0,h.x1]:[-h.x1,-h.x0];windows.push({wall:side,a,b,sill:h.y0-R.y});}
  return {P,R,windows,door:{x:P.door.x,wide:P.door.wide}};}

class Room{
  constructor(d,index){this.d=d;this.index=index;Object.assign(this,floorOf(d));this.r=drawing((d.seed||1)*29+11);this.things=[];this.boxes=[];this.n=0;
    const R=this.R,dx=this.door.x,w=this.door.wide/2+.06;this.keep=[{x0:dx-w,x1:dx+w,z0:R.z1-1.0,z1:R.z1}];this.gate=[dx,R.z1-.55];this.goals=[this.gate];}
  make(kind,opts={}){return {kind,seed:((this.d.seed||1)*37+(++this.n)*13)%997+1,...opts};}
  // whether a thing may stand in this box: inside the walls, on nothing, before no shutter, and the way stays open
  fits(B,{gap=.04,ignore=null,keep=true,wall=true,apart=null,hang=false}={}){const R=this.R;if(B.x0<R.x0+.008||B.x1>R.x1-.008||B.z0<R.z0+.008||B.z1>R.z1-.008||B.y1>R.h+.001)return false;
    if(keep&&this.keep.some(k=>meet(B,k)))return false;
    if(this.boxes.some(o=>o!==ignore&&B.y0<o.y1+.03&&B.y1>o.y0-.03&&meet(B,o,gap)))return false;
    if(apart&&Math.hypot((B.x0+B.x1)/2-apart[0],(B.z0+B.z1)/2-apart[1])<apart[2])return false;
    if(wall)for(const w of this.windows){const near={back:B.z0<R.z0+.35,front:B.z1>R.z1-.35,left:B.x0<R.x0+.35,right:B.x1>R.x1-.35}[w.wall],along=w.wall==='back'||w.wall==='front'?[B.x0,B.x1]:[B.z0,B.z1];
      if(near&&B.y1>w.sill+.03&&along[0]<w.b+.12&&along[1]>w.a-.12)return false;}
    return hang||this.open(B);}
  // the free cells a person's body fits in, and which of them are reached from the door
  grid(extra){const R=this.R,nx=Math.floor((R.x1-R.x0-2*BODY)/CELL)+1,nz=Math.floor((R.z1-R.z0-2*BODY)/CELL)+1,free=new Uint8Array(nx*nz).fill(1),all=extra?[...this.boxes,extra]:this.boxes;
    for(const B of all){if(B.hung||B.onwall||B.y0>1.45)continue;const i0=Math.max(0,Math.ceil((B.x0-BODY-R.x0-BODY)/CELL)),i1=Math.min(nx-1,Math.floor((B.x1+BODY-R.x0-BODY)/CELL)),j0=Math.max(0,Math.ceil((B.z0-BODY-R.z0-BODY)/CELL)),j1=Math.min(nz-1,Math.floor((B.z1+BODY-R.z0-BODY)/CELL));
      for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++)free[j*nx+i]=0;}
    return {nx,nz,free,x:i=>R.x0+BODY+i*CELL,z:j=>R.z0+BODY+j*CELL,near(p){let best=-1,b=1e9;for(let c=0;c<free.length;c++)if(free[c]){const q=(this.x(c%nx)-p[0])**2+(this.z(c/nx|0)-p[1])**2;if(q<b){b=q;best=c;}}return best;}};}
  search(g,from){const {nx,nz,free}=g,prev=new Int32Array(nx*nz).fill(-1),queue=[from];prev[from]=from;for(let h=0;h<queue.length;h++){const c=queue[h],i=c%nx,j=c/nx|0;for(const [a,b] of[[1,0],[-1,0],[0,1],[0,-1],[1,1],[-1,1],[1,-1],[-1,-1]]){const I=i+a,J=j+b;if(I<0||J<0||I>=nx||J>=nz||!free[J*nx+I]||prev[J*nx+I]>=0||a&&b&&(!free[j*nx+I]||!free[J*nx+i]))continue;prev[J*nx+I]=c;queue.push(J*nx+I);}}return prev;}
  // every goal (door, fire, work) stays reachable with this box added
  open(B){if(B.y0>1.45||this.goals.length<2)return true;const g=this.grid(B),from=g.near(this.gate);if(from<0)return false;const seen=this.search(g,from);
    return this.goals.every(p=>{const c=g.near(p);return c>=0&&seen[c]>=0&&Math.hypot(g.x(c%g.nx)-p[0],g.z(c/g.nx|0)-p[1])<.4;});}
  add(t,x,z,turn,more={}){const e=extentOf(t),B={...boxAt(e,x,z,turn),kind:t.kind,x,z,turn,...more};this.things.push({...t,at:[+x.toFixed(3),+(this.R.y+(more.lift||0)).toFixed(3),+z.toFixed(3)],turn,inside:this.index});if(!more.flat)this.boxes.push(B);return B;}
  // with its back against one of the walls; where: 'lo' | 'hi' | 'mid' | a place along the wall
  wall(t,walls,where='mid',opts={}){if(!KINDS_OF[t.kind])return null;const R=this.R,e=extentOf(t);
    for(const w of[].concat(walls)){const turn=TURN[w],o=boxAt(e,0,0,turn),across=w==='back'||w==='front';
      const lo=across?R.x0-o.x0+EDGE:R.z0-o.z0+EDGE,hi=across?R.x1-o.x1-EDGE:R.z1-o.z1-EDGE;if(hi<lo)continue;
      const aim=where==='lo'?lo:where==='hi'?hi:where==='mid'?(lo+hi)/2:where,list=[lo,hi];for(let s=lo+.1;s<hi;s+=.1)list.push(s);list.sort((a,b)=>Math.abs(a-aim)-Math.abs(b-aim));
      const fixed=w==='back'?R.z0-o.z0+EDGE:w==='front'?R.z1-o.z1-EDGE:w==='left'?R.x0-o.x0+EDGE:R.x1-o.x1-EDGE;
      for(const s of list){const x=across?s:fixed,z=across?fixed:s,B=boxAt(e,x,z,turn);if(this.fits(B,opts))return this.add(t,x,z,turn,{wallOf:w,onwall:!!opts.hang});}}
    return null;}
  // free standing, as near the wished place as it goes
  spot(t,[tx,tz],turns=[0],opts={}){if(!KINDS_OF[t.kind])return null;const R=this.R,e=extentOf(t),list=[];for(let x=R.x0+.1;x<R.x1;x+=.12)for(let z=R.z0+.1;z<R.z1;z+=.12)list.push([(x-tx)**2+(z-tz)**2,x,z]);list.sort((a,b)=>a[0]-b[0]);
    for(const [,x,z] of list)for(const turn of turns){const B=boxAt(e,x,z,turn);if(this.fits(B,opts))return this.add(t,x,z,turn,opts.more);}return null;}
  // at exactly this place, or not at all
  put(t,x,z,turn,opts={}){if(!KINDS_OF[t.kind])return null;return this.fits(boxAt(extentOf(t),x,z,turn),opts)?this.add(t,x,z,turn,opts.more):null;}
  // a table with its seats, by the light
  table(long,{target,seats=true,laid='supper',wealth=this.d.wealth,light='candle'}={}){const R=this.R,r=this.r,poor=wealth<60;let T=null,along=true;
    for(const L of[long,long-.3,.9]){const t=this.make('table',{long:+cap(L,.8,2.6).toFixed(1),wide:poor?.7:.85,wealth,laid,light,legs:poor?'trestle':'legs'});along=target.turn!==90;
      T=this.spot(t,target.at,[along?0:90,along?90:0],{gap:seats?.5:.3});if(!T){T=this.spot(t,target.at,[0,90],{gap:.15});}if(T){along=T.turn===0;break;}}
    if(!T||!seats)return T;
    const half=(along?T.z1-T.z0:T.x1-T.x0)/2,len=along?T.x1-T.x0:T.z1-T.z0,at=(a,b)=>along?[T.x+a,T.z+b]:[T.x+b,T.z-a],turn=b=>(b<0?0:180)+(along?0:90);
    for(const s of[-1,1]){const [x,z]=at(r.in(-.08,.08),s*(half+.22));
      if(wealth<70||s<0)this.put(this.make('benchIn',{long:+cap(len-.3,.7,2.4).toFixed(1),back:'none'}),x,z,turn(s),{gap:.01})||this.put(this.make('stool'),x,z,turn(s),{gap:.01});
      else for(const e of[-.28,.28]){const [cx,cz]=at(e*len,s*(half+.3));this.put(this.make('chair',{wealth}),cx,cz,turn(s)+r.in(-12,12),{gap:.005});}}
    const end=r.is(.5)?1:-1,[x,z]=at(end*(len/2+.3),0);this.put(this.make(wealth>55?'chair':'stool',wealth>55?{wealth}:{}),x,z,(along?-90*end:(end>0?0:180))+r.in(-9,9),{gap:.01});return T;}
  // loose small things in the corners
  corners(kinds){const R=this.R,list=[[R.x0,R.z0],[R.x1,R.z0],[R.x1,R.z1],[R.x0,R.z1]];let i=this.r()*4|0;for(const [kind,opts] of kinds){const c=list[i++%4];if(KINDS_OF[kind])this.spot(this.make(kind,opts),c,[this.r.in(-25,25)],{gap:.03});}}
  // a rug lies under things: only the fire's stones and the walls hold it off
  rug(x,z,long,wide,turn=0){const t=this.make('rug',{long:+long.toFixed(1),wide:+wide.toFixed(1),weave:this.d.wealth<45?'hide':this.r.of(['striped','bordered'])}),R=this.R,e=extentOf(t),o=boxAt(e,0,0,turn);
    x=cap(x,R.x0-o.x0+.05,R.x1-o.x1-.05);z=cap(z,R.z0-o.z0+.05,R.z1-o.z1-.05);const B=boxAt(e,x,z,turn);if(!this.boxes.some(q=>(q.fire||q.kind==='ladderIn')&&meet(B,q)))this.add(t,x,z,turn,{flat:true});}
  candles(x,z){if(this.R.h<2.4)return;const t=this.make('candles',{high:+this.R.h.toFixed(3),count:this.d.wealth>75?8:5});const B=boxAt(extentOf(t),x,z,0);if(!this.boxes.some(q=>B.y0<q.y1&&meet(B,q)))this.add(t,x,z,0,{hung:true});}
}

function build(d,index){const M=new Room(d,index),{R,P,r}=M,trade=d.trade,w=d.wealth,cx=P.hearth.x,side=cx<0?'left':'right',far=cx<0?'right':'left',farEnd=cx<0?'hi':'lo',nearEnd=cx<0?'lo':'hi',dx=M.door.x,wide=R.x1-R.x0,deep=R.z1-R.z0,mid=[(R.x0+R.x1)/2,(R.z0+R.z1)/2];M.wide=wide;M.deep=deep;
  // ---- the fire first: it stands where the chimney is
  const fireKind=trade==='smith'?'forge':trade==='baker'?'oven':'hearth',fireOpts=fireKind==='hearth'?{wide:+cap(P.chimney.wide+.5,1.2,1.35).toFixed(2),wealth:w,hood:d.walls==='stone'?'stone':'plaster'}:fireKind==='forge'?{wide:1.25,bellows:cx<0?'right':'left'}:{wide:1.25};
  const ch=P.chimney.wide,ft=M.make(fireKind,{...fireOpts,high:+R.h.toFixed(3),meets:'chimney of the house',ch}),fe=extentOf(ft),fx=cap(cx,R.x0-fe.lo[0]+EDGE,R.x1-fe.hi[0]-EDGE),F=M.add(ft,fx,R.z0-fe.lo[2]+EDGE,0,{fire:true});
  // the chimney's lip and stack: nothing is hung or stood where they are
  M.boxes.push({x0:cx-ch/2-.26,x1:cx+ch/2+.26,z0:R.z0,z1:R.z0+.55+ch/2+.1,y0:1.52,y1:R.h,kind:'chimney',hung:true,x:cx,z:R.z0+.4});
  M.goals.push([fx,F.z1+.42]);M.keep.push({x0:fx-.55,x1:fx+.55,z0:F.z1,z1:F.z1+.6});M.fire=F;
  // the window the day comes through best: the front, else a side; the table goes before it
  const byLight=()=>{const win=M.windows.find(q=>q.wall===far)||M.windows.find(q=>q.wall==='front')||M.windows.find(q=>q.wall===side);if(!win)return {at:[mid[0],mid[1]+.2],turn:0};
    const m=(win.a+win.b)/2,in1=Math.min(1.15,deep*.28);return win.wall==='front'?{at:[m,R.z1-in1],turn:0}:win.wall==='left'?{at:[R.x0+1.15,m],turn:90}:{at:[R.x1-1.15,m],turn:90};};
  // a way up stands along a side wall, its foot toward the room
  const ladder=()=>{if(P.storeys.length<2)return;const t=M.make('ladderIn',{high:+R.h.toFixed(3),wide:.7});M.wall({...t},[far],deep/2>0?R.z0+1.2:'lo',{keep:true})||0;};
  const ladderBack=()=>{if(P.storeys.length<2||!KINDS_OF.ladderIn)return;const t=M.make('ladderIn',{high:+R.h.toFixed(3),wide:.7,rail:'rope'}),e=extentOf(t);for(const x of cx<0?[R.x1-e.hi[0]-EDGE,R.x0-e.lo[0]+EDGE]:[R.x0-e.lo[0]+EDGE,R.x1-e.hi[0]-EDGE])for(let z=R.z0-e.lo[2]+EDGE;z<R.z1-e.hi[2];z+=.15)if(M.put(t,x,z,0,{gap:.05}))return;};
  ladderBack();
  if(trade==='smith'){
    M.anvil=M.spot(M.make('anvil',{big:1.05}),[fx+(cx<0?.55:-.55),F.z1+.95],[r.in(-12,12)],{gap:.3,keep:false});if(M.anvil)M.goals.push([M.anvil.x,M.anvil.z1+.38]);
    M.corners([['barrel',{}],['sack',{}],['crate',{}]]);
    M.wall(M.make('shelf',{load:'tools',long:1.4,rows:3}),[side,far],'mid');M.wall(M.make('table',{long:1.5,wide:.65,laid:'work',legs:'legs',wealth:w}),[far,'front'],'mid');
    M.wall(M.make('shelf',{load:'tools',long:1,rows:2}),['back',far,'front'],farEnd);M.wall(M.make('chest',{wealth:w,lid:'flat'}),['front',far],farEnd);M.spot(M.make('stool'),[fx,mid[1]+.8]);}
  else if(trade==='baker'){
    M.wall(M.make('counter',{wares:'food',long:1.6,light:'candle'}),['front'],farEnd,{wall:false})||M.wall(M.make('counter',{wares:'food',long:1.2,light:'candle'}),['front',far],farEnd,{wall:false});
    M.table(1.6,{target:{at:[fx+(cx<0?1.1:-1.1),mid[1]],turn:0},seats:false,laid:'bread'});
    M.wall(M.make('shelf',{load:'bread',long:1.5,rows:3}),['back',far],farEnd);M.wall(M.make('shelf',{load:'stores',long:1.2,rows:3}),[far,side],'mid');
    M.corners([['sack',{}],['sack',{}],['barrel',{}],['basket',{}]]);M.wall(M.make('chest',{wealth:w}),[side,'front'],'mid');M.spot(M.make('stool'),[fx+1,F.z1+.6]);}
  else if(trade==='tailor'){
    M.wall(M.make('loom',{wide:1.2,woven:r.in(25,75)|0,colour:r.of(['red','blue','ochre','green'])}),[far,side,'back'],'mid');
    M.table(1.6,{target:byLight(),seats:false,laid:'cloth'});M.wall(M.make('shelf',{load:'cloth',long:1.4,rows:3}),['back',side],farEnd);
    M.spot(M.make('spinning'),[fx+(cx<0?1:-1),F.z1+.5],[cx<0?-25:25]);M.spot(M.make('stool'),[fx+(cx<0?.9:-.9),F.z1+1.1]);M.wall(M.make('chest',{wealth:w}),['front',side],'mid');M.wall(M.make('cupboard',{wealth:w,long:.9}),[side,far,'back'],'mid');
    M.spot(M.make('chair',{wealth:w}),[byLight().at[0],byLight().at[1]-.7],[0,30]);M.rug(fx,F.z1+.7,1.5,1);if(w>55)M.candles(mid[0],mid[1]);}
  else if(trade==='tavern'){
    // the counter keeps a passage behind it, its casks and jugs at its back
    const cw=far,inward=cw==='left'?1:-1,wx=cw==='left'?R.x0:R.x1,len=+cap(deep*.45,1.2,2.4).toFixed(1),c=M.make('counter',{wares:'tavern',long:len,light:'candle'});
    M.counterSide=cw;M.counter=M.put(c,wx+inward*1.26,R.z0+len/2+.6,TURN[cw],{gap:0,wall:false})||M.wall(c,[cw,'back'],'mid',{wall:false});
    M.wall(M.make('shelf',{load:'crockery',long:+cap(len-.4,.9,1.8).toFixed(1),rows:3}),[cw],R.z0+len/2+.55);M.corners([['barrel',{}],['barrel',{}]]);M.wall(M.make('barrel'),[cw,'back'],'lo');M.wall(M.make('barrel'),[cw,'back'],'lo');
    for(const [i,t] of[[0,[mid[0]-inward*-.5,mid[1]+.3]],[1,[wx+inward*(wide-1.2),R.z1-1.3]],[2,[wx+inward*(wide-1.2),R.z0+1.2]]])if(i<1||wide*deep>22+i*8){const T=M.table(1.3,{target:{at:t,turn:i?90:0},laid:'supper',wealth:Math.min(w,55),light:i===2?'none':'candle'});if(T&&i<2)M.candles(T.x,T.z);}
    M.spot(M.make('stool'),[fx+(cx<0?1.1:-1.1),F.z1+.4]);M.wall(M.make('chest',{wealth:w}),['front',side],'mid');}
  else if(trade==='store'){
    M.counter=M.spot(M.make('counter',{wares:'goods',light:'candle',long:+cap(wide*.3,1.2,2.2).toFixed(1)}),[mid[0]+(dx>0?-.9:.9),mid[1]+.35],[0,90],{gap:.55});
    for(const [walls,load,at] of[[['back',side],'stores',farEnd],[[far,'back'],'crockery','mid'],[[side,'back'],'cloth','mid'],[[far,'front'],'stores',R.z0+.8]])M.wall(M.make('shelf',{load,long:1.5,rows:4}),walls,at);
    M.corners([['crate',{}],['sack',{}],['barrel',{}],['sack',{}],['basket',{}],['crate',{}]]);M.wall(M.make('chest',{wealth:w}),['front',side,far],farEnd);M.spot(M.make('stool'),[fx+1,F.z1+.6]);if(w>50)M.candles(mid[0],mid[1]);}
  else{
    // ---- a home: the bed in the corner farthest from the door, the table by the light
    const two=w>40&&wide*deep>22,bo={wealth:w,wide:two?'double':'single'};
    const bed=M.wall(M.make('bed',bo),['back'],farEnd)||M.wall(M.make('bed',bo),[far,'back'],'lo')||M.wall(M.make('bed',{wealth:w}),[far,side,'front','back'],'lo');M.bed=bed;
    M.table(cap(wide*.24,1.1,1.8),{target:byLight()});
    if(w>40)M.wall(M.make('cupboard',{wealth:w,long:w>70?1.3:1,tall:w>70?1.95:1.7}),['back',side,far],'mid');
    M.wall(M.make('shelf',{load:'crockery',long:1.1,rows:w>40?3:2}),[side,'back'],R.z0+1.6)||M.wall(M.make('shelf',{load:'crockery',long:.8,rows:2}),['back',far,'front'],'mid');
    const chest=bed&&M.put(M.make('chest',{wealth:w,long:.9}),bed.x,bed.z1+.32,0)||M.wall(M.make('chest',{wealth:w}),['front',far,side],farEnd);
    if((r.is(.6)||w>65)&&wide*deep>22)M.spot(M.make('cradle',{rock:r.in(-4,4)|0}),bed?[bed.x+(cx<0?-1.1:1.1),bed.z0+.7]:[mid[0],R.z0+.8],[cx<0?-12:12,90,0]);
    if(r.is(.7)&&wide*deep>19)M.spot(M.make('spinning'),[fx+(cx<0?1.15:-1.15),F.z1+.45],[cx<0?-30:30,0]);
    M.spot(M.make('stool'),[fx+(cx<0?.85:-.85),F.z1+.45],[r.in(-40,40)]);
    if(w<60&&r.is(.6))M.wall(M.make('benchIn',{long:1.2,back:'rail'}),[side,'front'],'mid');
    if(w<40)M.corners([['barrel',{}],['sack',{}],['bucket',{}],['basket',{}]]);else M.corners([['basket',{}],['bucket',{}]]);
    M.rug(fx,F.z1+.72,w>60?1.7:1.3,w>60?1.1:.9);if(w>65&&bed)M.rug(bed.x+(cx<0?-1:1)*.95,(bed.z0+bed.z1)/2,1.6,.8,90);
    if(w>55){const T=M.boxes.find(q=>q.kind==='table');M.candles(T?T.x:mid[0],T?T.z:mid[1]);}}
  // a large room gets more along its walls, so that none stands bare
  const extra={home:[['chest',{wealth:w,long:.8}],['benchIn',{long:1.5,back:'rail'}],['bed',{wealth:wide*deep>40?w:Math.min(w,25)}],['shelf',{load:'stores',long:1,rows:2}],['barrel',{}],['chair',{wealth:w}],['woodpile',{long:1}]],
    smith:[['shelf',{load:'tools',long:1.2,rows:2}],['benchIn',{long:1.3}],['barrel',{}],['woodpile',{long:1}],['chest',{wealth:w,lid:'flat'}],['crate',{}]],
    baker:[['shelf',{load:'bread',long:1,rows:3}],['sack',{}],['woodpile',{long:1.1}],['barrel',{}],['benchIn',{long:1.2}]],
    tailor:[['benchIn',{long:1.4,back:'rail'}],['shelf',{load:'cloth',long:1,rows:2}],['chest',{wealth:w}],['basket',{}],['chair',{wealth:w}]],
    tavern:[['barrel',{}],['benchIn',{long:1.8,back:'rail'}],['shelf',{load:'crockery',long:1.2,rows:2}],['benchIn',{long:1.6,back:'rail'}],['crate',{}]],
    store:[['shelf',{load:'stores',long:1.2,rows:3}],['crate',{}],['barrel',{}],['sack',{}]]}[trade]||[];
  let left=Math.max(0,Math.round((wide*deep-20)/4.5)+1);const walls=['front','left','right','back'];let k=r()*4|0;
  for(const [kind,o] of extra){if(left<=0)break;if(kind==='bed'&&(!M.bed||wide*deep<28))continue;const t=M.make(kind,o),at=r.is(.5)?'lo':'hi';if(M.wall(t,[walls[k%4],walls[(k+1)%4],walls[(k+2)%4],walls[(k+3)%4]],at,kind==='bed'?{apart:[M.bed.x,M.bed.z,2.9]}:{}))left--;k++;}
  decorate(M);people(M);return M;}

// ---- the walls: lanterns where they are bare, then what a household hangs up
const HANG={home:[['pegs',{hung:'coats'},'front'],['pegs',{hung:'herbs'}],['pegs',{hung:'pans'},'back'],['wallCloth',{}],['highShelf',{}],['pegs',{hung:'onions',long:.7}],['wallCloth',{long:1}],['highShelf',{long:.7}]],
  smith:[['pegs',{hung:'tools',long:1.4}],['pegs',{hung:'tools',long:1.2}],['pegs',{hung:'coats',long:.8},'front'],['highShelf',{long:1.1}],['pegs',{hung:'tools',long:.9}],['pegs',{hung:'onions',long:.6}],['highShelf',{}]],
  baker:[['pegs',{hung:'pans',long:1.2}],['pegs',{hung:'onions'}],['highShelf',{long:1.2}],['pegs',{hung:'herbs'}],['pegs',{hung:'coats',long:.8},'front'],['highShelf',{}],['pegs',{hung:'pans',long:.9}],['wallCloth',{long:.8}]],
  tailor:[['wallCloth',{long:1.3,weave:'checks'}],['pegs',{hung:'coats',long:1.4}],['wallCloth',{weave:'waves'}],['highShelf',{}],['pegs',{hung:'coats',long:1}],['wallCloth',{long:.9,weave:'bands'}],['pegs',{hung:'herbs',long:.7}]],
  tavern:[['highShelf',{long:1.3}],['pegs',{hung:'pans',long:1.2}],['pegs',{hung:'herbs'}],['pegs',{hung:'coats',long:1.3},'front'],['wallCloth',{long:1.5}],['pegs',{hung:'onions'}],['highShelf',{long:1}],['wallCloth',{}],['pegs',{hung:'coats'}]],
  store:[['pegs',{hung:'onions',long:1.1}],['pegs',{hung:'herbs',long:1.2}],['highShelf',{long:1.3}],['pegs',{hung:'coats'},'front'],['pegs',{hung:'tools'}],['pegs',{hung:'pans'}],['wallCloth',{}],['highShelf',{}]]};
function decorate(M){const {R,r,d}=M,walls=['back','left','right','front'],span=w=>w==='back'||w==='front'?[R.x0,R.x1]:[R.z0,R.z1];
  const hang=(kind,o,wall,at)=>{const [a,b]=span(wall);return M.wall(M.make(kind,{...o,on:'on a wall'}),[wall],at??mix(a+.5,b-.5,r()),{hang:true,gap:.06});};
  // how bare a stretch is: the distance from its middle to the next thing of that wall, window or door
  const taken=w=>{const i=w==='back'||w==='front'?0:1,near=B=>w==='back'?B.z0<R.z0+.5:w==='front'?B.z1>R.z1-.5:w==='left'?B.x0<R.x0+.5:B.x1>R.x1-.5;
    return [...M.boxes.filter(B=>near(B)&&B.y1>1.2).map(B=>i?[B.z0,B.z1]:[B.x0,B.x1]),...M.windows.filter(q=>q.wall===w).map(q=>[q.a,q.b]),...(w==='front'?[[M.door.x-M.door.wide/2,M.door.x+M.door.wide/2]]:[])];};
  for(let n=0;n<(M.wide*M.deep>19?2:1);n++){const list=[];for(const w of walls){const [a,b]=span(w),t=taken(w);for(let s=a+.3;s<b-.3;s+=.2){let room=Math.min(s-a+.3,b-s+.3);for(const [p,q] of t)room=Math.min(room,Math.max(p-s,s-q,0));for(const B of M.boxes)if(B.kind==='wallLamp')room=Math.min(room,Math.hypot(B.x-(w==='left'?R.x0:w==='right'?R.x1:s),B.z-(w==='back'?R.z0:w==='front'?R.z1:s))*.4);
          list.push({w,s,worth:room+(w==='front'?.15:0)+(w===M.counterSide?.3:0)});}}
    // the barest place first; where a shutter or a tall piece is in the way, the next
    list.sort((a,b)=>b.worth-a.worth);for(const q of list)if(hang('wallLamp',{},q.w,q.s))break;}
  const list=HANG[d.trade]||HANG.home;let left=Math.round(cap((M.wide+M.deep)*.55,4,8));
  for(const [kind,o,wish] of list){if(left<=0)break;if(kind==='wallCloth'&&d.trade==='home'&&d.wealth<60)continue;const first=wish||walls[r()*4|0];for(const w of[first,...walls.filter(q=>q!==first)])if(hang(kind,o,w)){left--;break;}}}

// ---- who is in the room: one at work, in a tavern the keeper and a guest; the walker goes round them
function people(M){const {R,d}=M,F=M.fire,g=M.grid(),from=g.near(M.gate),seen=M.search(g,from),spots=[];
  const cell=(want,score)=>{let best=null,b=1e9;for(let c=0;c<seen.length;c++)if(seen[c]>=0){const p=[g.x(c%g.nx),g.z(c/g.nx|0)];if(spots.some(q=>Math.hypot(p[0]-q.at[0],p[1]-q.at[1])<.9))continue;const s=Math.hypot(p[0]-want[0],p[1]-want[1])+(score?.(p)||0);if(s<b){b=s;best=p;}}return best||want;};
  const stand=(at,face,action)=>spots.push({at:[+at[0].toFixed(3),+at[1].toFixed(3)],turn:Math.round(Math.atan2(face[0]-at[0],face[1]-at[1])/RAD),action});
  const C=M.counter,a=M.anvil;
  if(d.trade==='tavern'){if(C){const left=C.x<(R.x0+R.x1)/2,x=left?(C.x0+R.x0+.36)/2:(C.x1+R.x1-.36)/2;// where nothing else stands behind the counter
      const taken=z=>M.boxes.some(B=>B.y0<1.4&&x>B.x0-.2&&x<B.x1+.2&&z>B.z0-.2&&z<B.z1+.2),z=[0,.2,-.2,.4,-.4,.6,-.6,.8,-.8].map(v=>C.z+v).find(z=>z>R.z0+.3&&z<R.z1-.3&&!taken(z));
      if(z!==undefined)stand([x,z],[x+(left?2:-2),z],'idle');else stand(cell([C.x1+.4,C.z]),[C.x,C.z],'idle');}
    const T=M.boxes.filter(B=>B.kind==='table').sort((p,q)=>Math.hypot(p.x-F.x,p.z-F.z1)-Math.hypot(q.x-F.x,q.z-F.z1))[0];if(T)stand(cell([T.x,T.z1+.45]),[T.x,T.z],'listen');}
  else if(a)stand(cell([a.x,a.z1+.3]),[a.x,a.z],'hammer');
  else stand(cell([F.x+(F.x<0?.35:-.35),F.z1+.45]),[F.x,F.z],'tend');
  M.spots=spots;for(const q of spots)M.boxes.push({x0:q.at[0]-.24,x1:q.at[0]+.24,z0:q.at[1]-.24,z1:q.at[1]+.24,y0:0,y1:1.75,kind:'person',x:q.at[0],z:q.at[1]});
  M.goals=[M.gate,[F.x,F.z1+.42]].map(p=>{const h=M.grid(),c=h.near(p);return [h.x(c%h.nx),h.z(c/h.nx|0)];});}

const made=new Map();
function roomOf(house,index){const d=wholeOf({kind:'house',...house}),{at,turn,kind,inside,...desc}=d,key=index+JSON.stringify(desc);let M=made.get(key);if(!M){if(made.size>30)made.clear();made.set(key,M=build(desc,index));}return M;}
globalThis.furnish=(house,index=0)=>roomOf(house,index).things.map(t=>({...t,at:t.at.slice()}));

// ---------------------------------------------------------------- where one walks: a round through the room
globalThis.walkIn=house=>{const M=roomOf(house,0);return (M.walk??=round(M)).map(p=>p.slice());};
function round(M){const R=M.R,g=M.grid(),from=g.near(M.gate),seen=M.search(g,from),{nx}=g,mid=[(R.x0+R.x1)/2,(R.z0+R.z1)/2];
  const cells=[];for(let c=0;c<seen.length;c++)if(seen[c]>=0)cells.push(c);const P=c=>[g.x(c%nx),g.z(c/nx|0)];
  const near=p=>cells.reduce((best,c)=>{const q=P(c),b=P(best);return Math.hypot(q[0]-p[0],q[1]-p[1])<Math.hypot(b[0]-p[0],b[1]-p[1])?c:best;},cells[0]);
  // one stop in each quarter, and the door and the fire, gone round in order
  const stops=[...new Set([...[[-.45,-.45],[.45,-.45],[.45,.45],[-.45,.45]].map(([a,b])=>near([mid[0]+a*(R.x1-R.x0)/2,mid[1]+b*(R.z1-R.z0)/2])),...M.goals.map(near)])].sort((a,b)=>Math.atan2(P(a)[1]-mid[1],P(a)[0]-mid[0])-Math.atan2(P(b)[1]-mid[1],P(b)[0]-mid[0]));
  const clear=(a,b)=>{const n=Math.ceil(Math.hypot(b[0]-a[0],b[1]-a[1])/.04);for(let i=0;i<=n;i++){const x=mix(a[0],b[0],i/n),z=mix(a[1],b[1],i/n),I=Math.round((x-R.x0-BODY)/CELL),J=Math.round((z-R.z0-BODY)/CELL);if(!g.free[J*nx+I])return false;}return true;};
  const out=[];stops.forEach((s,k)=>{const t=stops[(k+1)%stops.length],prev=M.search(g,t),path=[s];for(let c=s;c!==t&&prev[c]>=0;){c=prev[c];path.push(c);}
    // straightened: only the turns that are needed
    for(let i=0;i<path.length-1;){let j=path.length-1;while(j>i+1&&!clear(P(path[i]),P(path[j])))j--;out.push(P(path[i]).map(v=>+v.toFixed(3)));i=j;}});
  return out;}

// ---------------------------------------------------------------- the cameras of a room
const inBox=(p,B,m=0)=>p[0]>B.x0-m&&p[0]<B.x1+m&&p[2]>B.z0-m&&p[2]<B.z1+m&&p[1]>B.y0-m&&p[1]<B.y1+m;
// how many steps of the line from the eye pass through things (the last bit, near what is looked at, does not count)
function hidden(eye,at,boxes){let n=0;for(let i=1;i<=14;i++){const t=i/19,p=[mix(eye[0],at[0],t),mix(eye[1],at[1],t),mix(eye[2],at[2],t)];for(const B of boxes)if(inBox(p,B,.02)){n++;break;}}return n;}
// The share of the picture each box would fill: a coarse net of rays, each counted for the first box it meets.
const NX=16,NY=10,ASPECT=1.58;
function fills(eye,at,fov,boxes){const f=unit(sub(at,eye)),r=unit(cross(f,[0,1,0])),u=cross(r,f),k=Math.tan(fov*RAD/2),got=new Float64Array(boxes.length),[ex,ey,ez]=eye;
  for(let j=0;j<NY;j++)for(let i=0;i<NX;i++){const a=((i+.5)/NX*2-1)*k*ASPECT,b=(1-(j+.5)/NY*2)*k,dx=1/(f[0]+r[0]*a+u[0]*b),dy=1/(f[1]+r[1]*a+u[1]*b),dz=1/(f[2]+r[2]*a+u[2]*b);let near=1e9,hit=-1;
      for(let n=0;n<boxes.length;n++){const B=boxes[n];let p=(B.x0-ex)*dx,q=(B.x1-ex)*dx,lo=p<q?p:q,hi=p<q?q:p;p=(B.z0-ez)*dz;q=(B.z1-ez)*dz;if(p>q){const w=p;p=q;q=w;}if(p>lo)lo=p;if(q<hi)hi=q;if(hi<lo||lo>=near)continue;p=(B.y0-ey)*dy;q=(B.y1-ey)*dy;if(p>q){const w=p;p=q;q=w;}if(p>lo)lo=p;if(q<hi)hi=q;if(hi>=lo&&hi>0&&lo<near){near=lo;hit=n;}}
      if(hit>=0)got[hit]+=1/(NX*NY);}
  return got;}
// how far outside the picture a place falls, 0 when well inside
function outside(eye,at,fov,p){const f=unit(sub(at,eye)),r=unit(cross(f,[0,1,0])),u=cross(r,f),v=sub(p,eye),z=dot(v,f),k=Math.tan(fov*RAD/2);if(z<.3)return 2;return Math.max(0,Math.abs(dot(v,r))/z/(k*ASPECT)-.74)+Math.max(0,Math.abs(dot(v,u))/z/k-.85);}
globalThis.roomCameras=house=>{const M=roomOf(house,0);return (M.cams??=cameras(M)).map(c=>({...c,eye:c.eye.slice(),at:c.at.slice(),zone:{...c.zone}}));};
function cameras(M){const R=M.R,F=M.fire,y=R.y,cx=F.x<(R.x0+R.x1)/2?-1:1,mid=[(R.x0+R.x1)/2,(R.z0+R.z1)/2],deep=R.z1-R.z0;
  // what the eye must not be in or behind; heights are over the floor until the camera is made. Nothing walks above a person's head.
  const boxes=M.boxes.filter(B=>B.kind!=='rug'),walk=(M.walk??=round(M)),ex=R.x0+.27,ex1=R.x1-.27,ez=R.z0+.27,ez1=R.z1-.27,high=R.h-.27;
  // ring and beams are thin: they count less than a cupboard in the way
  const solid=boxes.filter(B=>B.kind!=='candles'&&!B.onwall&&B.kind!=='chimney'),
    trod=e=>walk.reduce((m,a,i)=>{const b=walk[(i+1)%walk.length],dx=b[0]-a[0],dz=b[1]-a[1],t=cap(((e[0]-a[0])*dx+(e[2]-a[1])*dz)/(dx*dx+dz*dz||1),0,1);return Math.min(m,Math.hypot(e[0]-a[0]-dx*t,e[2]-a[1]-dz*t));},9);
  const off=(a,b)=>Math.hypot(a[0]-b[0],a[2]-b[1]),taken=[];
  const choose=(name,ats,ys,score,fov,roll=0)=>{const list=[];for(const h of ys)for(let i=0;i<=11;i++)for(let j=0;j<=11;j++){const e=[mix(ex,ex1,i/11),Math.min(h,high),mix(ez,ez1,j/11)];if(boxes.some(B=>inBox(e,B,.27)))continue;
        list.push({e,s:score(e)+Math.max(0,1.25-trod(e))*2.2+taken.reduce((a,t)=>a+Math.max(0,1.6-off(e,[t[0],t[2]])),0)*.8});}
    list.sort((a,b)=>a.s-b.s);let best=null,b=1e9;
    // the likeliest places are looked through with the net of rays
    for(let n=0;n<list.length&&n<34;n++){const {e,s}=list[n];if(s>b)break;for(const at of ats){const d=Math.hypot(at[0]-e[0],at[2]-e[2]);if(d<1.4)continue;const got=fills(e,at,fov,boxes);let v=s+hidden(e,at,solid)*.2;
          for(let i=0;i<got.length;i++)v+=Math.max(0,got[i]-(boxes[i].kind==='person'?.09:.13))*(boxes[i].onwall?8:boxes[i].kind==='person'?70:30);
          let full=0;for(let i=0;i<got.length;i++)if(boxes[i].kind!=='person'&&!boxes[i].onwall)full+=got[i];v-=Math.min(full,.3)*(name==='fire'?6:2.5);
          if(name==='room'){for(const p of M.sights)v+=outside(e,at,fov,p)*4.5+hidden(e,p,solid)*.12;}
          if(v<b){b=v;best={e,at};}}}
    best=best||{e:[mid[0],high,mid[1]],at:ats[0]};taken.push(best.e);const p=q=>[+q[0].toFixed(3),+(y+q[1]).toFixed(3),+q[2].toFixed(3)];return {name,eye:p(best.e),at:p(best.at),fov,roll};};
  // 1: the one seen first: fire, table and door together, from a little over a standing head
  const table=M.boxes.find(B=>B.kind==='table'&&!B.wallOf)||M.counter||M.anvil||M.boxes.find(B=>B.kind==='table'||B.kind==='loom'||B.kind==='bed')||{x:mid[0],z:mid[1]};
  M.sights=[[F.x,.7,F.z1+.05],[table.x,.8,table.z],[M.door.x,1.2,R.z1-.02]];
  const centre=M.sights.reduce((a,p)=>[a[0]+p[0]/3,a[1]+p[2]/3],[0,0]),aim=[[mix(centre[0],mid[0],.3),.7,mix(centre[1],mid[1],.3)],[mix(F.x,table.x,.5),.7,mix(F.z1,table.z,.5)],[mid[0],.55,mid[1]]];
  const first=choose('room',aim,[2.05,2.2],e=>-Math.min(off(e,[F.x,F.z1]),4)*.12,66,cx*1.5);
  // 2: low, past the piece one works or eats at, to the fire
  const low=choose('low',[.4,.65].map(k=>[mix(table.x,F.x,k),.7,mix(table.z,F.z1,k)]),[1.25,1.45],e=>Math.abs(Math.hypot(e[0]-table.x,e[2]-table.z)-1.5)*.5+Math.max(0,table.z+.3-e[2])*.8,56);
  // 3: from beside the fire to the door
  const hearth=choose('fire',[...[.25,.7].map(k=>[mix(M.door.x,mid[0],k),.85,R.z1-.5]),[mix(table.x,mid[0],.3),.7,mix(table.z,R.z1,.35)]],[1.55,1.8],e=>off(e,[F.x-cx*((F.x1-F.x0)/2+.4),F.z1])*.35,62);
  // 4: along the length of the room, from the end away from the fire
  const long=choose('long',[[cx*(R.x1-R.x0)*.3+mid[0],.8,mid[1]-deep*.12],[cx*(R.x1-R.x0)*.25+mid[0],.7,mid[1]+deep*.05]],[1.65,1.9],e=>off(e,[cx<0?ex1:ex,mid[1]+deep*.12])*.3,52);
  const cams=[first,low,hearth,long];
  // four quarters of the floor, each to the camera that sees it best
  const zones=[0,1,2,3].map(i=>({x0:i&1?mid[0]:R.x0,x1:i&1?R.x1:mid[0],z0:i&2?mid[1]:R.z0,z1:i&2?R.z1:mid[1]})),world=solid.map(B=>({...B,y0:B.y0+y,y1:B.y1+y}));
  const worth=(c,z)=>{const p=[(z.x0+z.x1)/2,y+.9,(z.z0+z.z1)/2],v=unit(sub(c.at,c.eye)),to=sub(p,c.eye),dist=len(to),a=dot(v,unit(to));return a*4+Math.min(dist,3.5)*.5-hidden(c.eye,p,world)*.15-(dist<1.8?2.5:0);};
  const table4=cams.map(c=>zones.map(z=>worth(c,z)));let best=null,b=-1e9;const perms=(left,got)=>{if(!left.length){const s=got.reduce((a,c,i)=>a+table4[c][i],0);if(s>b){b=s;best=got;}return;}for(const c of left)perms(left.filter(q=>q!==c),[...got,c]);};perms([0,1,2,3],[]);
  return cams.map((c,i)=>({...c,zone:zones[best.indexOf(i)]}));}

// ---------------------------------------------------------------- one room to look at
globalThis.roomScene=(more={})=>{const house={kind:'house',at:[0,0],seed:3,wealth:55,wide:8,deep:6.5,...more},M=roomOf(house,0),R=M.R,walk=walkIn(house);
  const who=(n,q)=>({person:{...someone(n)},y:R.y,own:n*.13,...q}),people=M.spots.map((q,i)=>who([4,8][i],{at:q.at.slice(),turn:q.turn,action:q.action}));
  // one goes round the room, so that the cameras can follow; the picture starts them on the far side from the first camera
  const eye=roomCameras(house)[0].eye,far=walk.reduce((a,b)=>Math.hypot(b[0]-eye[0],b[1]-eye[2])>Math.hypot(a[0]-eye[0],a[1]-eye[2])?b:a);
  people.push(who(11,{at:far.slice(),turn:0,action:'walk',path:'room',inside:0}));
  return {ground:{},things:[house,...furnish(house,0)],people,camera:roomCameras(house)[0],light:{hour:17,weather:'clear'}};};
})();
