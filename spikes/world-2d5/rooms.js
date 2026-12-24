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
// The floor is cut into as many parts as the room has cameras: 4, 5 (three by the fire, two by the door) or 6.
// The cuts move a little so that there is somewhere to walk in every part.
function zonesOf(M){if(M.zones)return M.zones;const R=M.R,wx=R.x1-R.x0,dz=R.z1-R.z0,area=wx*dz,along=wx>=dz*.85,n=area<30?4:area<48?5:6,g=M.grid(),seen=M.search(g,g.near(M.gate)),free=[];for(let c=0;c<seen.length;c++)if(seen[c]>=0)free.push([g.x(c%g.nx),g.z(c/g.nx|0)]);
  const layouts=n===4?[[2,2],[3,1],[1,3]]:n===5?[[3,2],[2,3]]:[[3,3]],lo=[R.x0,R.z0],hi=[R.x1,R.z1];let best=null,b=-1e9;
  for(const rows of layouts)for(const A of along?[0,1]:[1,0])for(const s of[.5,.43,.57,.36,.64,.3,.7])for(const k of[1,.8,1.2]){const B=1-A,out=[],cut=mix(lo[B],hi[B],s);let least=1e9;rows.forEach((m,j)=>{for(let i=0;i<m;i++){const p=Math.pow(i/m,k),q=Math.pow((i+1)/m,k),a=[0,0],z=[0,0];a[A]=mix(lo[A],hi[A],p);z[A]=mix(lo[A],hi[A],q);a[B]=j?cut:lo[B];z[B]=j?hi[B]:cut;
          out.push({x0:a[0],x1:z[0],z0:a[1],z1:z[1]});least=Math.min(least,free.filter(f=>f[0]>=a[0]&&f[0]<=z[0]&&f[1]>=a[1]&&f[1]<=z[1]).length);}});
    const v=Math.min(least,12)-Math.abs(s-.5)*6-Math.abs(k-1)*5-(A===(along?0:1)?0:3)-(rows===layouts[0]?0:2);if(v>b){b=v;best=out;}}
  return M.zones=best;}
globalThis.walkIn=house=>{const M=roomOf(house,0);return (M.walk??=round(M)).map(p=>p.slice());};
function round(M){const R=M.R,g=M.grid(),from=g.near(M.gate),seen=M.search(g,from),{nx}=g,mid=[(R.x0+R.x1)/2,(R.z0+R.z1)/2];
  const cells=[];for(let c=0;c<seen.length;c++)if(seen[c]>=0)cells.push(c);const P=c=>[g.x(c%nx),g.z(c/nx|0)];
  const near=p=>cells.reduce((best,c)=>{const q=P(c),b=P(best);return Math.hypot(q[0]-p[0],q[1]-p[1])<Math.hypot(b[0]-p[0],b[1]-p[1])?c:best;},cells[0]);
  // one stop in each camera's part of the floor, and the door and the fire, gone round in order
  const stops=[...new Set([...zonesOf(M).map(z=>near([mix((z.x0+z.x1)/2,mid[0],.15),mix((z.z0+z.z1)/2,mid[1],.15)])),...M.goals.map(near)])].sort((a,b)=>Math.atan2(P(a)[1]-mid[1],P(a)[0]-mid[0])-Math.atan2(P(b)[1]-mid[1],P(b)[0]-mid[0]));
  const clear=(a,b)=>{const n=Math.ceil(Math.hypot(b[0]-a[0],b[1]-a[1])/.04);for(let i=0;i<=n;i++){const x=mix(a[0],b[0],i/n),z=mix(a[1],b[1],i/n),I=Math.round((x-R.x0-BODY)/CELL),J=Math.round((z-R.z0-BODY)/CELL);if(!g.free[J*nx+I])return false;}return true;};
  const out=[];stops.forEach((s,k)=>{const t=stops[(k+1)%stops.length],prev=M.search(g,t),path=[s];for(let c=s;c!==t&&prev[c]>=0;){c=prev[c];path.push(c);}
    // straightened: only the turns that are needed
    for(let i=0;i<path.length-1;){let j=path.length-1;while(j>i+1&&!clear(P(path[i]),P(path[j])))j--;out.push(P(path[i]).map(v=>+v.toFixed(3)));i=j;}});
  return out;}

// ---------------------------------------------------------------- the cameras of a room
// Each part of the floor gets a camera of its own kind, searched among the places an eye may be: a walker there must be seen
// from head to foot, large enough and uncovered; something dark stands near, something bright far off. Heights over the floor.
const TALL=1.74,WIDE_43=4/3,WIDE_169=16/9;
const inBox=(p,B,m=0)=>p[0]>B.x0-m&&p[0]<B.x1+m&&p[2]>B.z0-m&&p[2]<B.z1+m&&p[1]>B.y0-m&&p[1]<B.y1+m;
// kinds of camera: heights of the eye, tilt, and what makes a place right for one
const LEGS={table:.7,stool:.6,chair:.3,benchIn:.5,ladderIn:0,loom:.2,spinning:.3,cradle:.3,anvil:.3},SHOTS={low:{hs:[.5,.68,.86],roll:2},corner:{hs:[9],roll:-3},over:{hs:[1.55,1.75],roll:0},wall:{hs:[1.15,1.35],roll:0},fire:{hs:[.95,1.2],roll:1.5},high:{hs:[1.95,2.2],roll:-1}};
// whether the straight way from a to b goes through box B
function crosses(a,b,B){let lo=0,hi=1;for(let k=0;k<3;k++){const o=a[k],d=b[k]-o,u=k===0?B.x0:k===1?B.y0:B.z0,v=k===0?B.x1:k===1?B.y1:B.z1;if(Math.abs(d)<1e-9){if(o<u||o>v)return false;continue;}let p=(u-o)/d,q=(v-o)/d;if(p>q){const w=p;p=q;q=w;}if(p>lo)lo=p;if(q<hi)hi=q;if(lo>hi)return false;}return true;}
// the eye as three axes; see(p) gives the place in the picture in units of half its height, or null behind the eye
function eyeOf(e,yaw,pitch,fov,roll){const cp=Math.cos(pitch),f=[Math.sin(yaw)*cp,-Math.sin(pitch),Math.cos(yaw)*cp],r0=unit(cross(f,[0,1,0])),u0=cross(r0,f),c=Math.cos(roll*RAD),s=Math.sin(roll*RAD),
    r=[r0[0]*c+u0[0]*s,u0[1]*s,r0[2]*c+u0[2]*s],u=[u0[0]*c-r0[0]*s,u0[1]*c,u0[2]*c-r0[2]*s],k=Math.tan(fov*RAD/2);
  return {e,f,r,u,k,fov,roll,see(p){const x=p[0]-e[0],y=p[1]-e[1],z=p[2]-e[2],d=f[0]*x+f[1]*y+f[2]*z;return d<.2?null:[(r[0]*x+r[1]*y+r[2]*z)/(d*k),(u[0]*x+u[1]*y+u[2]*z)/(d*k),d];}};}
const whole=(C,p)=>{const a=C.see([p[0],.02,p[1]]),b=C.see([p[0],TALL,p[1]]);return !!a&&!!b&&Math.abs(a[0])<WIDE_43*.97&&Math.abs(b[0])<WIDE_43*.97&&a[1]>-.98&&b[1]<.98;};
const tallIn=(C,p)=>{const a=C.see([p[0],0,p[1]]),b=C.see([p[0],TALL,p[1]]);return a&&b?Math.hypot(b[0]-a[0],b[1]-a[1])/2:9;};
// whether more than a fifth of the upper body of one standing at p is covered
function covered(eye,p,boxes){const dx=p[0]-eye[0],dz=p[1]-eye[2],l=Math.hypot(dx,dz)||1,sx=-dz/l,sz=dx/l;let n=0;
  for(const [o,y] of[[0,1.66],[-.17,1.38],[.17,1.38],[-.13,1.08],[.13,1.08],[0,1.25],[0,1.5]]){const q=[p[0]+sx*o,y,p[1]+sz*o];for(const B of boxes)if(crosses(eye,q,B)){n++;break;}}return n>1;}
// a net of rays: what share is bare floor, ceiling, each box; and which boxes the border cuts
function netOf(C,boxes,R){const NX=24,NY=12,H=R.h,out={floor:[0,0],ceil:[0,0],got:new Float64Array(boxes.length),front:0,close:0,edge:new Uint8Array(boxes.length)},[ex,ey,ez]=C.e;
  for(let j=0;j<NY;j++)for(let i=0;i<NX;i++){const a=((i+.5)/NX*2-1)*C.k*WIDE_169,b=(1-(j+.5)/NY*2)*C.k,d=[C.f[0]+C.r[0]*a+C.u[0]*b,C.f[1]+C.r[1]*a+C.u[1]*b,C.f[2]+C.r[2]*a+C.u[2]*b],ix=1/d[0],iy=1/d[1],iz=1/d[2];
    let near=Math.min(((d[0]>0?R.x1:R.x0)-ex)*ix,((d[2]>0?R.z1:R.z0)-ez)*iz),what=0;const fl=((d[1]>0?H:0)-ey)*iy;if(fl<near){near=fl;what=d[1]>0?2:1;}let hit=-1;
    for(let n=0;n<boxes.length;n++){const B=boxes[n];let p=(B.x0-ex)*ix,q=(B.x1-ex)*ix,lo=p<q?p:q,hi=p<q?q:p;p=(B.z0-ez)*iz;q=(B.z1-ez)*iz;if(p>q){const w=p;p=q;q=w;}if(p>lo)lo=p;if(q<hi)hi=q;if(hi<lo||lo>=near)continue;p=(B.y0-ey)*iy;q=(B.y1-ey)*iy;if(p>q){const w=p;p=q;q=w;}if(p>lo)lo=p;if(q<hi)hi=q;if(hi>=lo&&hi>0&&lo<near){near=lo;hit=n;}}
    const mid=i>=3&&i<NX-3;if(hit<0&&what===0&&ey+near*d[1]>H-.25){out.ceil[0]+=1/(NX*NY);if(mid)out.ceil[1]+=1/((NX-6)*NY);}
    if(hit>=0){out.got[hit]+=1/(NX*NY);if(near<1.8&&i>=6&&i<NX-6&&j>1)out.front+=1/(NX*NY);if(near<1.3)out.close+=1/(NX*NY);if(!j||j===NY-1||i<4||i>=NX-4)out.edge[hit]=1;}else if(what){const t=what===1?out.floor:out.ceil;t[0]+=1/(NX*NY);if(mid)t[1]+=1/((NX-6)*NY);}}
  return out;}

globalThis.roomCameras=house=>{const M=roomOf(house,0);return (M.cams??=cameras(M)).map(c=>({...c,eye:c.eye.slice(),at:c.at.slice(),zone:{...c.zone}}));};
function cameras(M){const R=M.R,F=M.fire,walk=(M.walk??=round(M)),mid=[(R.x0+R.x1)/2,(R.z0+R.z1)/2],H=R.h,zones=zonesOf(M);
  const boxes=M.boxes,shut=boxes.filter(B=>B.kind!=='candles'&&B.kind!=='chimney'),
    // what the net of rays meets: no people, and of things on legs only the upper part, for the floor shows under them
    block=boxes.filter(B=>B.kind!=='candles'&&B.kind!=='chimney'&&B.kind!=='person').map(B=>({...B,x0:B.x0+.04,x1:B.x1-.04,z0:B.z0+.04,z1:B.z1-.04,y0:B.y0+(B.y1-B.y0)*(LEGS[B.kind]||0),y1:B.y1-.03})),door=[M.door.x,R.z1];
  const g=M.grid(),seen=M.search(g,g.near(M.gate)),free=[];for(let c=0;c<seen.length;c++)if(seen[c]>=0)free.push([g.x(c%g.nx),g.z(c/g.nx|0)]);
  // the bright things: the fire, the windows, the lamps
  const bright=[[F.x,.55,F.z1,1.5],...M.windows.map(w=>{const m=(w.a+w.b)/2;return w.wall==='back'?[m,w.sill+.45,R.z0,1]:w.wall==='front'?[m,w.sill+.45,R.z1,1]:w.wall==='left'?[R.x0,w.sill+.45,m,1]:[R.x1,w.sill+.45,m,1];}),...boxes.filter(B=>B.kind==='wallLamp'||B.kind==='candles').map(B=>[B.x,(B.y0+B.y1)/2,B.z,.6])];
  // where an eye may be: off the walls, off every thing
  const M_=.42,eyes=[],steps=(a,b)=>{const n=Math.min(9,Math.max(6,Math.round((b-a)/.45)));return Array.from({length:n+1},(_,i)=>mix(a,b,i/n));},xs=steps(R.x0+M_,R.x1-M_),zs=steps(R.z0+M_,R.z1-M_);
  // not up against a thing, and well back from who stands there
  const freeEye=e=>!boxes.some(B=>B.kind==='person'?Math.hypot(e[0]-B.x,e[2]-B.z)<1.15:inBox(e,B,B.onwall||B.hung?.27:B.y1>1.6&&B.kind==='bed'?.8:.36));
  const trod=e=>walk.reduce((m,a,i)=>{const b=walk[(i+1)%walk.length],dx=b[0]-a[0],dz=b[1]-a[1],t=cap(((e[0]-a[0])*dx+(e[2]-a[1])*dz)/(dx*dx+dz*dz||1),0,1);return Math.min(m,Math.hypot(e[0]-a[0]-dx*t,e[2]-a[1]-dz*t));},9);
  for(const name in SHOTS)for(const h0 of SHOTS[name].hs){const h=Math.min(h0,H-.45);for(const x of xs)for(const z of zs){const e=[x,h,z];
      const wx=Math.min(x-R.x0,R.x1-x),wz=Math.min(z-R.z0,R.z1-z),fire=Math.hypot(x-F.x,z-F.z1);
      if(name==='corner'&&(wx>1||wz>1))continue;if(name==='wall'&&wx>.65&&wz>.65)continue;if(name==='fire'&&fire>1.7)continue;if(!freeEye(e))continue;const t=trod(e);if(h<1.9&&t<.3)continue;
      // what is right for this kind: a piece close by, of the right height
      const by=(lo,hi,from,to)=>boxes.some(B=>{if(B.onwall||B.hung||B.y1<lo||B.y1>hi)return false;const d=Math.hypot(Math.max(B.x0-x,0,x-B.x1),Math.max(B.z0-z,0,z-B.z1));return d>from&&d<to;});
      const fit=name==='low'?(by(.3,1,0,1.1)?2:0)+(h<.6?1:0):name==='over'?(by(1,h-.05,0,.9)?2.5:0):name==='corner'?2.5-wx-wz:name==='wall'?1.2:name==='fire'?2-fire:1;
      eyes.push({e,name,fit:fit+Math.min(t,1.2)*.5});}}
  // the best cameras of each kind for each part of the floor
  const best=zones.map(z=>{const zm=[(z.x0+z.x1)/2,(z.z0+z.z1)/2],all=free.filter(p=>p[0]>=z.x0&&p[0]<=z.x1&&p[1]>=z.z0&&p[1]<=z.z1),step=Math.max(1,Math.round(Math.sqrt(all.length/22))),spread=all.filter(p=>Math.round((p[0]-R.x0)/CELL)%step===0&&Math.round((p[1]-R.z0)/CELL)%step===0),places=spread.length?spread:all.length?all:[zm];
    const rough={};for(const q of eyes){const {e,name}=q,dx=zm[0]-e[0],dz=zm[1]-e[2],d=Math.hypot(dx,dz);if(d<1.7)continue;const yaw=Math.atan2(dx,dz),p0=(Math.atan2(e[1],d)+Math.atan2(e[1]-TALL,d))/2;
      for(const fov of[42,48,54]){const k=Math.tan(fov*RAD/2),tall=TALL/(2*d*k);if(tall<.34||tall>.8)continue;let pick=null;
        for(const dy of[-.3,-.15,0,.15,.3])for(const dp of[-.17,-.1,-.03,.04,.11]){const C=eyeOf(e,yaw+dy,cap(p0+dp,-.2,.75),fov,SHOTS[name].roll);let inside=0;for(const p of places)if(whole(C,p))inside++;inside/=places.length;
          let lit=0;for(const b of bright){const s=C.see(b);if(s&&Math.abs(s[0])<1.2&&Math.abs(s[1])<.9&&s[2]>d*.85)lit=Math.max(lit,b[3]);}
          const v=-70*Math.max(0,.9-inside)+inside*4+lit*1.6;if(!pick||v>pick.v)pick={v,C,inside,lit};}
        const bare=netOf(pick.C,[],R),size=tallIn(pick.C,zm),v=-25*Math.max(0,Math.max(...bare.floor)-.38)-30*Math.max(0,Math.max(...bare.ceil)-.2)+pick.v+q.fit-40*Math.max(0,.38-size,size-.72)-Math.abs(size-.52)*3;(rough[name]??=[]).push({...pick,v,size,name,d,zm,h:e[1]});}}
    const out={};for(const name in SHOTS){const list=(rough[name]||[]).sort((a,b)=>b.v-a.v),some=[];
      // not all from one spot
      for(const c of list){if(some.length>=60)break;if(some.filter(o=>Math.hypot(o.C.e[0]-c.C.e[0],o.C.e[2]-c.C.e[2])<.5).length<3)some.push(c);}
      let n=0;const done=[];for(const c of some){const C=c.C;let hid=0;for(const p of places)if(covered(C.e,p,shut))hid++;hid/=places.length;c.hid=hid;c.v-=60*Math.max(0,hid-.12)+hid*5+(hid>.18?25:0);if(hid<.4)done.push(c);else continue;
        let inside=0;for(const p of all)if(whole(C,p))inside++;c.inside=all.length?inside/all.length:c.inside;
        // nor someone's head right before the eye
        for(const B of boxes)if(B.kind==='person'){const q=C.see([B.x,1.5,B.z]);if(q&&q[2]<2.4&&Math.abs(q[0])<WIDE_169&&q[1]>-1.3&&q[1]<1.1)c.v-=(2.4-q[2])*40;}
        // nor the ring of candles
        for(const B of boxes)if(B.kind==='candles'||B.kind==='wallLamp'){const q=C.see([B.x,(B.y0+B.y1)/2,B.z]);if(q&&q[2]<2.2&&Math.abs(q[0])<WIDE_169*1.1&&Math.abs(q[1])<1.5)c.v-=(2.2-q[2])*60;}c.v-=90*Math.max(0,.9-c.inside)+(c.inside<.83?30:0);
        const net=netOf(C,block,R),floor=Math.max(...net.floor),ceil=Math.max(...net.ceil);let near=0,big=0,clutter=0;
        net.got.forEach((s,i)=>{const B=block[i],d=Math.hypot((B.x0+B.x1)/2-C.e[0],(B.z0+B.z1)/2-C.e[2]);if(d<Math.min(2,c.d*.7)&&net.edge[i]&&!B.hung){near+=Math.min(s,.14);}big=Math.max(big,s);clutter+=s;});
        c.floor=floor;c.ceil=ceil;c.near=near;if(c.size<.37||c.size>.72)c.v-=20;
        // what stands close by belongs to the border of the picture, not to its middle
        c.v-=80*Math.max(0,net.front-.025)+110*Math.max(0,net.close-.11);c.v+=-110*Math.max(0,floor-.25)-floor*6-90*Math.max(0,ceil-.16)-(floor>.3?22:0)-(ceil>.17?20:0)+Math.min(near,.2)*14-30*Math.max(0,big-.24)+Math.min(clutter,.35)*4;
        // the door seen from along a wall
        if(name==='wall'){const s=C.see([door[0],1.1,door[1]]);if(s&&Math.abs(s[0])<1.2&&Math.abs(s[1])<.8)c.v+=2.5;}
        if(++n>=22)break;}
      done.sort((a,b)=>b.v-a.v);if(done.length)out[name]=done.slice(0,8);else if(list.length)out[name]=list.slice(0,1).map(c=>({...c,v:c.v-80}));}
    return out;});
  // one kind for each part (a sixth part may repeat none), and neighbours unlike each other
  const at=p=>zones.findIndex(z=>p[0]>=z.x0&&p[0]<=z.x1&&p[1]>=z.z0&&p[1]<=z.z1),cuts=[];
  for(let i=0,last=at(walk[0]),turns=0;i<walk.length&&turns<1;i++){const a=walk[i],b=walk[(i+1)%walk.length],n=Math.ceil(Math.hypot(b[0]-a[0],b[1]-a[1])/.15);for(let j=1;j<=n;j++){const p=[mix(a[0],b[0],j/n),mix(a[1],b[1],j/n)],z=at(p);if(z!==last&&z>=0){cuts.push({a:last,b:z,p,dir:unit([b[0]-a[0],0,b[1]-a[1]])});last=z;}}}
  const apart=(p,q)=>{const y=c=>Math.atan2(c.C.f[0],c.C.f[2]),d=Math.abs(Math.atan2(Math.sin(y(p)-y(q)),Math.cos(y(p)-y(q))))/RAD,h=Math.abs(p.h-q.h);return d>=32||h>=.7?0:4;};
  const flip=(p,q,dir)=>{const a=dot(p.C.r,dir),b=dot(q.C.r,dir);return a*b<0?Math.min(Math.abs(a),Math.abs(b))*5:0;};
  const pair=(i,p,j,q)=>{let s=0;for(const c of cuts)if(c.a===i&&c.b===j||c.a===j&&c.b===i)s+=apart(p,q)+flip(p,q,c.dir)/2;return s;};
  const N=zones.length,pools=best.map((o,i)=>{const l=Object.values(o).flatMap(l=>l.slice(0,5));if(l.length)return l;
    // no place found for this part: from high by the far corner
    const z=zones[i],zm=[(z.x0+z.x1)/2,(z.z0+z.z1)/2],e=[zm[0]<mid[0]?R.x1-.42:R.x0+.42,H-.45,zm[1]<mid[1]?R.z1-.42:R.z0+.42],d=Math.hypot(zm[0]-e[0],zm[1]-e[2]),C=eyeOf(e,Math.atan2(zm[0]-e[0],zm[1]-e[2]),Math.atan2(e[1]-.9,d),55,0);return [{C,name:'corner',v:-200,d,h:e[1]}];});let top=null,topV=-1e9;
  // a set of cameras wants one low by the floor, one under the beams and one by the fire
  const by=c=>[c.h<.9,c.h>2.1,Math.hypot(c.C.e[0]-F.x,c.C.e[2]-F.z1)<2],roles=list=>[9,6,13].reduce((a,w,k)=>a+(list.some(c=>c&&by(c)[k])?w:0),0);
  const gain=(pick,i,c)=>{let v=c.v+roles(pick.map((q,j)=>j===i?c:q));for(let j=0;j<N;j++)if(j!==i&&pick[j])v-=pair(i,c,j,pick[j])*1.5+(pick[j].name===c.name?7:0);return v;};
  for(let first=0;first<N;first++){const pick=Array(N).fill(null),take=i=>{pick[i]=pools[i].reduce((a,c)=>gain(pick,i,c)>gain(pick,i,a)?c:a);};
    for(let k=0;k<N;k++)take((first+k)%N);for(let turn=0;turn<3;turn++)for(let i=0;i<N;i++)take(i);
    let v=roles(pick);for(let i=0;i<N;i++){v+=pick[i].v;for(let j=i+1;j<N;j++)v-=pair(i,pick[i],j,pick[j])*1.5+(pick[i].name===pick[j].name?7:0);}if(v>topV){topV=v;top=pick;}}
  const y=R.y,p3=q=>[+q[0].toFixed(3),+(y+q[1]).toFixed(3),+q[2].toFixed(3)];
  const cams=top.map((c,i)=>{const C=c.C;return {name:c.name,eye:p3(C.e),at:p3(add(C.e,mul(C.f,c.d))),fov:C.fov,roll:C.roll,zone:zones[i],worth:c.v};});
  // the one seen first: a good picture with the fire in it, then as the walker comes to them
  const fireIn=c=>{const f=unit(sub(c.at,c.eye)),to=unit(sub([F.x,y+.55,F.z1],c.eye));return dot(f,to)>Math.cos(c.fov*RAD*.55)?1:0;},value=c=>c.worth+fireIn(c)*6-(c.name==='low'||c.name==='corner'?2:0);
  const first=cams.reduce((a,c)=>value(c)>value(a)?c:a),order=[zones.indexOf(first.zone)];for(const c of cuts)if(!order.includes(c.b))order.push(c.b);for(let i=0;i<N;i++)if(!order.includes(i))order.push(i);
  const had={};return order.map(i=>{const {worth,...c}=cams[i],n=had[c.name]=(had[c.name]||0)+1;return n>1?{...c,name:c.name+' '+n}:c;});}

// ---------------------------------------------------------------- one room to look at
globalThis.roomScene=(more={})=>{const house={kind:'house',at:[0,0],seed:3,wealth:55,wide:8,deep:6.5,...more},M=roomOf(house,0),R=M.R,walk=walkIn(house),cam=roomCameras(house)[0],y=R.y;
  const who=(n,q)=>({person:{...someone(n)},y,own:n*.13,...q}),people=M.spots.map((q,i)=>who([4,8][i],{at:q.at.slice(),turn:q.turn,action:q.action}));
  // one goes round the room, so that the cameras can follow; the picture starts them in the middle ground of the first camera, uncovered
  const eye=[cam.eye[0],cam.eye[1]-y,cam.eye[2]],d=sub(cam.at,cam.eye),C=eyeOf(eye,Math.atan2(d[0],d[2]),Math.atan2(-d[1],Math.hypot(d[0],d[2])),cam.fov,cam.roll),z=cam.zone,boxes=M.boxes.filter(B=>B.kind!=='candles');
  let start=walk[0],best=-1e9;walk.forEach((a,i)=>{const b=walk[(i+1)%walk.length];for(let j=0;j<8;j++){const p=[mix(a[0],b[0],j/8),mix(a[1],b[1],j/8)],s=C.see([p[0],.9,p[1]]);if(!s)continue;
    const v=(whole(C,p)?4:0)-(covered(eye,p,boxes)?5:0)+(p[0]>=z.x0&&p[0]<=z.x1&&p[1]>=z.z0&&p[1]<=z.z1?3:0)-Math.abs(tallIn(C,p)-.5)*4-Math.abs(s[0])*1.5-M.spots.reduce((a,q)=>a+Math.max(0,.9-Math.hypot(p[0]-q.at[0],p[1]-q.at[1])),0)*3;if(v>best){best=v;start=p;}}});
  people.push(who(11,{at:start.map(v=>+v.toFixed(3)),turn:0,action:'walk',path:'room',inside:0}));
  return {ground:{},things:[house,...furnish(house,0)],people,camera:cam,light:{hour:17,weather:'clear'}};};
})();
