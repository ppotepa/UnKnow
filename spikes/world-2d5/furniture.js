'use strict';(()=>{
// ---------------------------------------------------------------- furniture: whole solids of the inside of a house
// Every piece stands on y=0 with its front toward +z, so that rooms.js can push its back against a wall.
const G='furniture';
// a choice as the kit wants it: the first named is the usual one, naming it twice makes it likelier in a list
const pick=(label,...v)=>[label,v[0],[...new Set(v)]];
// settings that change in play: how far open, and whether alight
const OPEN=['Open',0,0,1,.05],LIT=['Lit','yes',['yes','no']],FLICKER=['Flicker',0,0,7,1];
const wd=(k,c,o={})=>k.mat(c,'wood',TEX.wood(o));
const OAK=['#80593a','#66462f','#96714a','#5e4334','#9c7a52','#855a38'];
// some chests and cupboards were painted once, in quiet colours
const PAINT=['#7d4438','#4f6350','#46586e','#8a6a3a'];
const oak=(k,r)=>wd(k,r.of(OAK),{grain:1.2,seed:r()*9});
const iron=k=>k.mat('#4c4e55','metal',TEX.rough({size:.1,much:.08}));
const cloth=(k,c,o)=>k.mat(c,'cloth',TEX.cloth(o));
const goodsOn=(k,name,at,turn,r,o)=>{if(globalThis.goods)globalThis.goods(k,name,at,turn,r,o);};
const stick=(k,name,m,a,b,ra,rb=ra,sides=7)=>k.tube(name,m,[a,b],[ra,rb],{sides});
// Boards side by side along x, each a little its own: no top is one perfect slab.
function planks(k,name,m,[cx,y,cz],[L,th,D],n,r,{jit=.02}={}){const w=D/n;for(let i=0;i<n;i++)k.box(name,m,[cx+r.in(-jit,jit)*.5,y+r.in(-.003,.003),cz-D/2+w*(i+.5)],[L+r.in(-jit,jit),th,w-.007],{turn:r.in(-.35,.35),shift:r()*9});}
// A block between two levels whose top may be shifted and narrowed: hoods, anvils, bellows. [w,d,dz] at foot and top.
function frust(k,name,m,y0,y1,[w0,d0,z0],[w1,d1,z1],x=0){const P=(w,d,z,y)=>[[x-w/2,y,z+d/2],[x+w/2,y,z+d/2],[x+w/2,y,z-d/2],[x-w/2,y,z-d/2]],a=P(w0,d0,z0,y0),b=P(w1,d1,z1,y1);
  for(let i=0;i<4;i++){const j=(i+1)%4;k.face(name,m,[a[i],a[j],b[j],b[i]]);}k.face(name,m,b);k.face(name,m,[a[3],a[2],a[1],a[0]]);}
// A soft lump: pillows, sacks of straw, wool.
const soft=(k,name,m,p,s,seed,rows=5,sides=9,much=.16)=>k.ball(name,m,p,s,{rows,sides,bump:v=>1+much*(noise(v[0]*2.3+seed,v[2]*2.3+v[1])-.5)*2});
// A cover over a bed: flat and wrinkled on top, hanging in folds down both sides and a little over the foot.
function cover(k,name,m,{hw,top,z0,z1,drop,seed,rows=8,cols=18,wr=.018}){const span=2*hw+2*drop;
  k.sheet(name,m,rows,cols,(s,t)=>{const a=(t-.5)*span,side=Math.sign(a),o=Math.abs(a)-hw,end=Math.max(0,s-.9)*10,z=mix(z0,z1,Math.min(s/.9,1));
    if(o<=0)return [a,top+(noise(a*5+seed,z*5)-.5)*wr*2-end*drop*.55,z+end*.03];
    const fold=Math.sin(z*17+seed+side)*.022*Math.min(1,o/.12);return [side*(hw+.012+Math.min(o,.04)*.5+fold),top-o-end*drop*.3+(noise(z*6+seed,side)-.5)*.02,z+end*.02];},{out:[0,1,0]});}
// A flame: a bent drop that only shines, never throws a shadow.
// An unlit flame still takes its two draws, so that nothing else changes with it. flicker 0..7: eight shapes that follow one another round.
function flame(k,m,x,y,z,h,w,r,lit=true,flicker=0){const lean=r.in(-.25,.25),ph=r()*6,p=(flicker||0)/8*TAU,H=h*(1+.2*Math.sin(p+ph)+.1*Math.sin(2*p+ph*2.3)),bend=lean+.16*Math.sin(p+ph*1.7);
  if(lit)k.sheet('flame',m,5,5,(s,t)=>{const rad=w*Math.sin(Math.PI*Math.min(.98,s*.72+.14))*(1-s*s*.8)*(1+.22*Math.sin(s*7-p+ph)*s),a=t*TAU,sw=Math.sin(s*5+ph-p)*w*.75*s;return [x+Math.sin(a)*rad+bend*H*s*s+sw,y+H*s,z+Math.cos(a)*rad*.7];},{closed:true,uv:(s,t)=>[t,s]});}
const fireMats=k=>({hot:k.mat('#ffb44a','glow',null,{glow:.85,always:true}),red:k.mat('#d2552a','glow',null,{glow:.75,always:true}),yellow:k.mat('#ffd878','glow',null,{glow:1,always:true}),ember:k.mat('#8a2c1c','glow',null,{glow:.55,always:true}),char:k.mat('#2e2522','bark',TEX.rough({size:.05,much:.25}))});
// A bed of fire: ash, embers, crossed logs and flames.
function candleAt(k,x,y,z,r){const F=fireMats(k),h=r.in(.09,.15);k.lathe('holder',iron(k),[x,y,z],[[0,0],[.06,0],[.065,.014],[.018,.02],[.022,.04],[0,.04]],{sides:8});k.lathe('candle',cloth(k,'#ddd0aa'),[x,y+.036,z],[[.019,0],[.017,h],[0,h+.008]],{sides:7});flame(k,F.yellow,x,y+.042+h,z,.075,.019,r);k.lamp([x,y+h+.2,z],{color:[1.25,.84,.46],reach:5.4,strength:1.15,when:'always'});}
// ---- a fire: what lives in a hearth, a forge or a bread oven. The masonry round it is background (fire is a part of its own).
// Flames, embers that glow stronger and weaker, logs, ash and the kettle over them; unlit: ash, logs and the kettle.
const LAMPS={hearth:[[[0,.48,.35],[1.4,.74,.32],7,1.7],[[0,1.01,1.15],[1.15,.7,.4],6.5,.65]],forge:[[[0,.39,.34],[1.4,.66,.26],6.5,1.6],[[0,.52,1.15],[1.15,.62,.3],5,.45]],oven:[[[0,.2,.297],[1.4,.72,.3],6,1.5],[[0,.55,.872],[1.1,.66,.34],5,.45]]};
function fireMake(k,d,r){const F=fireMats(k),lit=d.lit!=='no',p=d.flicker/8*TAU,of=d.of,wide=d.wide,much=d.much,
    glow=(i)=>{const v=Math.sin(p+i*2.4)+.5*Math.sin(2*p+i*4.1);return !lit?F.char:v>.55?F.hot:v>-.35?F.red:F.ember;},
    tongue=(m,x,y,z,h,w)=>flame(k,m,x,y,z,h,w,r,lit,d.flicker);
  if(of==='oven'){for(let i=0;i<8;i++)k.ball('ember',glow(i),[r.in(-.14,.14),0,r.in(-.008,.012)],[.04,.028,.025],{rows:3,sides:6});
    for(let i=0;i<4;i++)tongue(i%2?F.hot:F.yellow,(i-1.5)*.07,0,-.005,r.in(.08,.17),.028);}
  else{const bark=k.mat('#5d432f','bark',TEX.rough({size:.06,much:.2}));
    soft(k,'ash',F.char,[0,0,0],[wide*.48,.045,.17],r()*9,4,12);
    for(let i=0;i<9;i++)k.ball('ember',glow(i),[r.in(-wide*.38,wide*.38),.04,r.in(-.1,.13)],[r.in(.025,.05),.025,r.in(.025,.045)],{rows:3,sides:6});
    for(let i=0;i<3;i++){const a=r.in(-.35,.35)+(i-1)*.5,l=wide*r.in(.6,.78),dx=Math.cos(a)*l/2,dz=Math.sin(a)*l/2*.5,yy=.07+i*.045,c=[(i-1)*.05,yy,(i-1)*.02];stick(k,'log',bark,[c[0]-dx,yy,c[2]-dz],[c[0]+dx,yy+r.in(-.02,.05),c[2]+dz],.042,.036);}
    for(let i=0;i<7;i++){const x=(i-3)*wide*.09+r.in(-.03,.03),h=(.34-Math.abs(i-3)*.05)*r.in(.7,1.15)*much;tongue(i%2?F.hot:F.red,x,.08,r.in(-.06,.04),h,r.in(.035,.06));}
    for(let i=0;i<3;i++)tongue(F.yellow,(i-1)*.08,.1,.055,r.in(.12,.2)*much,.028);
    // tongues that part from the others, rise and are gone
    if(lit)for(let i=0;i<3;i++){const t=((d.flicker+i*3)%8)/8,x=(i-1)*wide*.14+Math.sin(t*5+i)*.03;tongue(i%2?F.yellow:F.hot,x,.2+.24*t*much,0,.11*(1-t)+.02,.024*(1-t)+.006);}}
  if(d.pot==='yes'){const px=d.px||0,pot=k.mat('#41434a','metal'),fe=iron(k),ky=.29,z=.09;
    k.tube('bail',fe,[[px-.13,ky+.2,z],[px-.08,ky+.29,z],[px,ky+.315,z],[px+.08,ky+.29,z],[px+.13,ky+.2,z]],.008,{sides:5});
    k.lathe('kettle',pot,[px,ky,z],[[0,0],[.08,.01],[.14,.06],[.155,.13],[.13,.2],[.14,.23],[.12,.235],[.06,.26],[0,.265]],{sides:14});}
  if(lit)for(const [at,color,reach,strength] of LAMPS[of])k.lamp(at,{color,reach,strength,when:'always'});}
kindOf('fire',{label:'Fire',group:'parts',range:{wide:['Width',.8,.3,1.6,.02],much:['Height of the flames',1,.4,1.3,.05],flicker:FLICKER},choose:{lit:LIT,of:pick('In a','hearth','hearth','forge','oven'),pot:pick('Kettle','no','no','yes')},make:fireMake});
const firePart=(t,at,more)=>({kind:'fire',name:'fire',at,turn:0,seed:(t.seed||1)*7+2,lit:t.lit??'yes',flicker:t.flicker??0,...more});
// which side of the hearth the crane stands on
const craneSide=seed=>hash((seed||1)*5.7+1.3)<.5?1:-1;

kindOf('table',{label:'Table',group:G,range:{long:['Length',1.5,.8,2.8,.1],wide:['Width',.8,.55,1.1,.05],wealth:['Wealth',40,0,100,1]},choose:{light:pick('Candle','none','candle'),legs:pick('Legs','trestle','trestle','legs'),laid:pick('On it','supper','supper','bare','work','bread','cloth')},
make(k,d,r){const m=oak(k,r),dk=wd(k,'#5c4231',{grain:1,seed:4}),L=d.long,D=d.wide,H=.76,th=.068-d.wealth*.00025;
  planks(k,'top',m,[0,H-th,0],[L,th,D],Math.max(2,Math.round(D/(.18+d.wealth*.001))),r,{jit:.045-d.wealth*.0004});
  for(const s of[-1,1]){const x=s*(L/2-.2);k.box('batten',dk,[x,H-th-.05,0],[.09,.05,D*.86]);
    if(d.legs==='trestle'){for(const z of[-1,1])k.beam('leg',dk,[x,0,z*D*.42],[x,H-th-.04,z*D*.17],.085,.07,{up:[1,0,0]});k.box('foot',dk,[x,.18,0],[.06,.07,D*.66]);}
    else for(const z of[-1,1]){const t=r.in(-.012,.012);if(d.wealth>65)k.lathe('leg',dk,[x,0,z*(D/2-.1)],[[.035,0],[.05,.04],[.03,.1],[.055,.3],[.034,.55],[.045,.62],[.045,H-th]],{sides:9});else k.beam('leg',dk,[x+s*.04+t,0,z*(D/2-.07)],[x,H-th,z*(D/2-.11)],.075,.075);}}
  if(d.legs==='trestle')k.beam('stretcher',dk,[-L/2+.14,.3,0],[L/2-.14,.3+r.in(-.01,.01),0],.06,.08);
  else for(const z of[-1,1])k.box('apron',dk,[0,H-th-.11,z*(D/2-.11)],[L-.42,.1,.03]);
  const y=H+.003,at=(x,z)=>[x*L/2,y,z*D/2];
  if(d.laid==='supper'){const n=Math.min(2,Math.max(1,Math.round(L/.8)));for(let i=0;i<n;i++){const x=n>1?-.7+1.4*i/(n-1):-.35;goodsOn(k,'plate',at(x+r.in(-.08,.08),.45),r()*360,r);goodsOn(k,'mug',at(x+.22,.25+r.in(-.1,.2)),r()*360,r);}goodsOn(k,'jug',at(r.in(-.1,.2),-.3),r()*360,r);goodsOn(k,'loaf',at(r.in(.3,.6),-.2),r.in(-40,40),r);}
  if(d.light==='candle')candleAt(k,-L*.06,y,D*.06,r);
  if(d.laid==='work'){goodsOn(k,'bottle',at(.7,-.5),0,r);goodsOn(k,'book',at(-.5,.1),r.in(-30,30),r);k.box('board',dk,at(.05,.15),[.34,.025,.22],{turn:r.in(-20,20)});k.beam('knife',iron(k),[.12*L,y+.03,.1*D],[.12*L+.16,y+.03,.1*D+.05],.028,.008);}
  if(d.laid==='bread'){for(let i=0;i<Math.min(4,Math.round(L*3));i++)goodsOn(k,'loaf',at(r.in(-.8,.75),r.in(-.55,.5)),r.in(-60,60),r);soft(k,'dough',cloth(k,'#d9c9a0'),[L*.28,y+.05,0],[.17,.08,.14],r()*9);}
  if(d.laid==='cloth'){for(let i=0;i<3;i++)goodsOn(k,'cloth',at(-.5+i*.4,-.2+r.in(-.1,.1)),r.in(60,120),r);const c=cloth(k,r.of(['#8e4c42','#4c6584','#a4813f']));k.sheet('length',c,8,6,(s,t)=>{const u=s*.75-.05,z=(t-.5)*.34+D*.22+Math.sin(s*9)*.01;return u<.45?[L*.02+u,y+.006+.005*Math.sin(t*11+s*7),z]:[L*.02+u,y+.006,z];},{out:[0,1,0]});const s=iron(k);k.beam('shears',s,[-.2,y+.012,D*.25],[-.02,y+.012,D*.33],.014,.008);k.beam('shears',s,[-.2,y+.022,D*.33],[-.02,y+.022,D*.25],.014,.008);}
}});

kindOf('benchIn',{label:'Bench',group:G,range:{long:['Length',1.4,.7,2.6,.1]},choose:{back:pick('Back','none','none','rail')},make(k,d,r){const m=oak(k,r),L=d.long,H=r.in(.43,.47),slab=r.is(.5);
  planks(k,'seat',m,[0,H-.06,0],[L,.06,r.in(.27,.36)],r.of([1,2,2]),r);
  for(const s of[-1,1]){const x=s*(L/2-.16);
    if(slab){frust(k,'slab',m,0,H-.06,[.055,.3,0],[.055,.22,0],x);}else for(const z of[-1,1])stick(k,'leg',m,[x+s*.05,0,z*.13],[x,H-.05,z*.085],.028,.035);}
  k.beam('rail',m,[-L/2+.17,.17,0],[L/2-.17,.17,0],.035,.07);
  if(d.back==='rail'){for(const s of[-1,1])k.beam('post',m,[s*(L/2-.06),H-.06,-.13],[s*(L/2-.06),.92,-.19],.05,.05);k.beam('top',m,[-L/2,.86,-.2],[L/2,.86+r.in(-.01,.01),-.2],.03,.11);k.beam('mid',m,[-L/2+.05,.66,-.175],[L/2-.05,.66,-.175],.025,.05);}
}});

kindOf('stool',{label:'Stool',group:G,range:{tall:['Height',.45,.3,.7,.05]},choose:{seat:pick('Seat','round','round','square')},make(k,d,r){const m=oak(k,r),H=d.tall,n=d.seat==='round'?3:4,a0=r()*90,R=r.in(.14,.19),th=r.in(.04,.07),sp=r.in(.85,1.25);
  if(n===3)k.lathe('seat',m,[0,H-th,0],[[0,0],[R-.02,0],[R,.012],[R,th-.012],[R-.02,th],[0,th-.006]],{sides:12});else planks(k,'seat',m,[0,H-.05,0],[R*2.1,.05,R*1.8],2,r);
  const feet=[];for(let i=0;i<n;i++){const a=(a0+i*360/n)*RAD,c=n===4?[(i%3?1:-1),(i<2?1:-1)]:[Math.sin(a),Math.cos(a)];stick(k,'leg',m,[c[0]*.16*sp,0,c[1]*(n===4?.13:.16)*sp],[c[0]*.09,H-.045,c[1]*(n===4?.09:.09)],.022,.03);feet.push([c[0]*mix(.16*sp,.09,.3),H*.3,c[1]*mix((n===4?.13:.16)*sp,.09,.3)]);}
  for(let i=0;i<n;i++)if(H>.4)stick(k,'rung',m,feet[i],feet[(i+1)%n],.012,.012,5);}});

kindOf('chair',{label:'Chair',group:G,range:{wealth:['Wealth',45,0,100,1]},choose:{back:pick('Back','slats','slats','board','cross')},make(k,d,r){const m=oak(k,r),rich=d.wealth>65,H=.46,w=r.in(.41,.47)+(rich?.05:0),top=rich?r.in(1.1,1.22):r.in(.86,1.04),arch=r.in(-.01,.07),slats=r.of([[-.09,0,.09],[-.06,.06],[-.11,-.037,.037,.11]]);
  planks(k,'seat',m,[0,H-.04,0],[w,.04,.42],3,r,{jit:.008});
  for(const s of[-1,1]){const x=s*(w/2-.035);k.beam('leg',m,[x,0,.17],[x,H-.04,.17],.045,.045);k.beam('leg',m,[x,0,-.2],[x,H,-.18],.048,.048);k.beam('back',m,[x,H,-.18],[x*1.02,top,-.245],.045,.045);k.beam('side',m,[x,.18,.17],[x,.18,-.19],.025,.04);
    if(rich)k.lathe('knob',m,[x*1.02,top-.01,-.246],[[.02,0],[.035,.035],[.02,.065],[0,.075]],{sides:8});}
  k.beam('front',m,[-w/2+.05,.24,.17],[w/2-.05,.24,.17],.025,.035);
  const zAt=y=>-.18-.065*(y-H)/(top-H);
  k.sheet('crest',m,2,8,(s,t)=>{const x=(t-.5)*(w-.04),y=top-.11+s*(.09+arch*Math.sin(t*Math.PI));return [x,y,zAt(y)+.012];});
  if(d.back==='slats')for(const x of slats)k.beam('slat',m,[x,H,zAt(H)],[x,top-.09,zAt(top-.09)],slats.length>3?.035:.05,.018,{up:[0,0,1]});
  else if(d.back==='board')k.beam('splat',m,[0,H,zAt(H)],[0,top-.09,zAt(top-.09)],.17,.02,{up:[0,0,1]});
  else for(const s of[-1,1])k.beam('brace',m,[s*(w/2-.05),H+.08,zAt(H+.08)+s*.011],[-s*(w/2-.05),top-.13,zAt(top-.13)+s*.011],.035,.016,{up:[0,0,1]});
  if(d.wealth>55){const c=cloth(k,r.of(['#8e3f38','#3f5a74','#6d5a2e']));k.sheet('cushion',c,5,8,(s,t)=>{const x=(t-.5)*(w-.07),z=(s-.5)*.34+.015,puff=Math.pow(Math.sin(s*Math.PI)*Math.sin(t*Math.PI),.35);return [x,H+.004+puff*(.042+.008*noise(t*7,s*7)),z];},{out:[0,1,0]});}}});

kindOf('bed',{label:'Bed',group:G,range:{wealth:['Wealth',45,0,100,1]},choose:{wide:pick('Size','single','single','double')},make(k,d,r){
  const W=d.wide==='double'?1.45:.95,L=2.02,hw=W/2,linen=cloth(k,'#d5c8a8'),m=oak(k,r),seed=r()*9;
  if(d.wealth<34){const straw=k.mat('#c4a760','leaf',TEX.thatch({rows:.3,seed:2})),sack=cloth(k,'#a8946c'),wool=cloth(k,r.of(['#6e5c48','#73604f','#5f5a4c']),{stripe:.3,to:null});
    for(const x of[-1,1])k.box('rail',m,[x*(hw-.06),0,0],[.11,.09,L-.1],{turn:r.in(-1,1)});planks(k,'slat',m,[0,.09,0],[W,.035,L-.12],7,r,{jit:.05});
    soft(k,'tick',sack,[0,.2,.03],[hw*.97,.1,L/2-.07],seed,8,14,.2);soft(k,'bolster',sack,[0,.3,-L/2+.3],[hw*.66,.09,.17],seed+3);
    cover(k,'blanket',wool,{hw:hw*.8,top:.315,z0:-.3+r.in(-.1,.15),z1:L/2-.12,drop:.17,seed,wr:.04});
    k.box('patch',cloth(k,'#8a6d55'),[r.in(-.2,.1),.327,r.in(.2,.6)],[.24,.016,.2],{turn:r.in(-30,30)});
    for(let i=0;i<64;i++){const e=r.is(.5),x=e?(r.is(.5)?1:-1)*(hw*.9+r.in(-.05,.06)):r.in(-hw,hw),z=e?r.in(-.9,.95):(r.is(.5)?1:-1)*(L/2-.04+r.in(-.04,.05)),y=r.in(.12,.2);k.beam('straw',straw,[x,y,z],[x+r.in(-.13,.13),Math.max(.008,y+r.in(-.16,.05)),z+r.in(-.13,.13)],.011,.009);}
    return;}
  const rich=d.wealth>70,dyed=cloth(k,r.of(['#8e3d36','#3d5876','#4f6448','#7c5a7a','#9a6b32','#a8905e','#5d6f6e']),r.is(.4)?{stripe:.11,to:null}:{}),band=cloth(k,r.of(['#d0b06a','#cdbf9c','#a9503f']));
  const hb=rich?1.2:.85,fb=rich?.62:.56;
  for(const x of[-1,1]){k.box('side',m,[x*(hw-.025),.18,0],[.05,.24,L-.1],{shift:r()*5});for(const z of[-1,1]){const h=rich?2.02:z<0?hb+.06:fb+.06,p=[x*(hw-.02),0,z*(L/2-.04)];
      if(rich){k.box('block',m,[p[0],0,p[2]],[.11,.5,.11]);k.lathe('post',m,[p[0],.5,p[2]],[[.05,0],[.062,.05],[.032,.12],[.046,.55],[.034,1.05],[.052,1.1],[.036,1.18],[.036,h-.5]],{sides:10});k.lathe('knob',m,[p[0],h,p[2]],[[.02,0],[.055,.05],[.03,.09],[0,.13]],{sides:10});}
      else{k.box('post',m,p,[.09,h,.09],{turn:r.in(-2,2)});}}}
  const boards=(z,y0,y1,th)=>{const n=Math.round(W/.19),w=(W-.09)/n;for(let i=0;i<n;i++){const x=-hw+.045+w*(i+.5),lift=rich?Math.sin((i+.5)/n*Math.PI)*.2:r.in(-.012,.012);k.box('board',m,[x,y0,z],[w-.006,y1-y0+lift,th],{shift:r()*9});}};
  boards(-L/2+.04,.22,hb,.04);boards(L/2-.04,.14,fb,.04);
  if(rich){k.beam('cap',m,[-hw,hb+.02,-L/2+.04],[hw,hb+.02,-L/2+.04],.07,.05);k.beam('cap',m,[-hw,fb+.02,L/2-.04],[hw,fb+.02,L/2-.04],.07,.05);}
  soft(k,'mattress',linen,[0,.43,0],[hw-.03,.11,L/2-.07],seed,7,14,.05);
  for(const x of d.wide==='double'?[-.34,.34]:[0])soft(k,'pillow',linen,[x+r.in(-.03,.03),.58,-L/2+.3],[.29,.085,.18],seed+x,6,10,.14);
  cover(k,'blanket',dyed,{hw:hw+.015,top:.555,z0:-.42,z1:L/2-.11,drop:.3,seed,wr:.022});
  cover(k,'fold',linen,{hw:hw+.03,top:.578,z0:-.52,z1:-.36,drop:.24,seed,rows:2,cols:14,wr:.008});
  cover(k,'stripe',band,{hw:hw+.03,top:.578,z0:.45,z1:.58,drop:.27,seed,rows:2,cols:14,wr:.01});
  if(rich){const cur=cloth(k,r.of(['#7d2f2e','#2f4a66','#46592f']),{stripe:.16,to:null});
    for(const x of[-1,1])k.beam('rail',m,[x*(hw-.02),1.98,-L/2+.04],[x*(hw-.02),1.98,L/2-.04],.05,.08);for(const z of[-1,1])k.beam('rail',m,[-hw+.02,1.975,z*(L/2-.04)],[hw-.02,1.975,z*(L/2-.04)],.05,.08);
    k.sheet('canopy',cur,6,8,(s,t)=>[(t-.5)*(W+.02),2.03-.07*Math.sin(Math.PI*t)*Math.sin(Math.PI*s),(s-.5)*L],{out:[0,1,0]});
    // a valance in scallops all round, curtains gathered at the posts
    for(const [ax,az,bx,bz] of[[-1,1,1,1],[1,1,1,-1],[1,-1,-1,-1],[-1,-1,-1,1]])k.sheet('valance',cur,1,12,(s,t)=>{const x=mix(ax,bx,t)*(hw+.02),z=mix(az,bz,t)*(L/2+.01);return [x+Math.sin(t*40)*.008*s,2.03-s*(.17+.04*Math.abs(Math.sin(t*16))),z];});
    for(const x of[-1,1])for(const z of[-1,1]){const n=z<0?1:.6;k.sheet('curtain',cur,7,10,(s,t)=>{const tie=1-.62*Math.exp(-(((s-.62)/.2)**2)),wid=(.36*n)*tie*(1+s*.15),a=t*wid,f=Math.sin(t*19+x+z)*.035*(1.2-tie*.5);return [x*(hw+.045+f),1.9-s*1.72,z*(L/2-.02)-z*a];},{out:[x,0,0]});
      k.box('tie',band,[x*(hw+.05),.82,z*(L/2-.12)],[.05,.05,.2*n+.04]);}}
}});

kindOf('chest',{label:'Chest',group:G,range:{long:['Length',1,.6,1.5,.05],wealth:['Wealth',45,0,100,1],open:OPEN},choose:{lid:pick('Lid','domed','domed','flat')},make(k,d,r){const m=r.is(.3)?wd(k,r.of(PAINT),{grain:.8,seed:r()*9}):oak(k,r),fe=r.is(.6)?iron(k):k.mat('#3c3a3a','metal'),L=d.long,D=.48,H=r.in(.37,.48),rise=r.in(.1,.21),straps=r.of([[-.32,.32],[-.36,0,.36],[-.24,.24]]);
  for(const x of[-1,1])for(const z of[-1,1])k.box('foot',m,[x*(L/2-.05),0,z*(D/2-.05)],[.09,.07,.09]);
  // hollow: courses of boards on four sides round a floor; behind them a darker lining that shows in the gaps
  const core=wd(k,'#4a3526');k.box('bottom',core,[0,.06,0],[L-.07,.04,D-.07]);
  for(let i=0;i<3;i++){const y=.06+i*(H-.06)/3,h=(H-.06)/3-.006,w=L-.04+r.in(-.006,.006),s0=r()*9;for(const s of[-1,1]){k.box('body',m,[0,y,s*(D/2-.035)],[w,h,.03],{shift:s0});k.box('body',m,[s*(w/2-.015),y,0],[.03,h,D-.1],{shift:s0+s});}}
  for(const s of[-1,1]){k.box('core',core,[0,.07,s*(D/2-.058)],[L-.07,H-.09,.016]);k.box('core',core,[s*(L/2-.058),.07,0],[.016,H-.09,D-.132]);}
  if(d.open>0)chestLoad(k,d,drawing((d.seed||1)*13+5),L,D,H);
  // the lid and all that is fixed to it turn about the back edge of the body
  // (chests stand at walls, so the hinge arms bring the lid forward as it rises: it never goes more than 2 cm behind the back)
  const hy=H+.006,hz=-D/2,th=d.open*80,c=Math.cos(th*RAD),sn=Math.sin(th*RAD),slide=Math.max(0,d.lid==='domed'?Math.hypot((D/2+.015)*c,(rise+.012)*sn)-(D/2+.015)*c-.015:.062*sn-.015),
    lid=fn=>k.at([0,hy,hz+slide],[-th,0,0],()=>k.at([0,-hy,-hz],0,fn));
  lid(()=>{if(d.lid==='domed'){const R=D/2+.005,arc=(t)=>{const a=(t-.5)*Math.PI;return [Math.sin(a)*R,Math.cos(a)*rise];};
    k.sheet('lid',m,1,10,(s,t)=>{const [z,y]=arc(t);return [(s-.5)*L,H+.005+y,z];},{out:[0,1,0]});
    for(const s of[-1,1])k.face('end',m,Array.from({length:11},(_,i)=>{const [z,y]=arc(s>0?1-i/10:i/10);return [s*L/2,H+.005+y,z];}));
    k.face('under',m,[[-L/2,H+.005,-R],[L/2,H+.005,-R],[L/2,H+.005,R],[-L/2,H+.005,R]]);
    for(const x of straps)k.sheet('band',fe,1,10,(s,t)=>{const [z,y]=arc(t);return [x*L+(s-.5)*.05,H+.016+y,z*1.045];},{out:[0,1,0]});}
  else{planks(k,'lid',m,[0,H+.006,0],[L,.05,D],3,r,{jit:.005});for(const x of straps)k.box('band',fe,[x*L,H+.056,0],[.05,.012,D+.02]);}});
  // hinge knuckles at the back
  for(const x of straps){k.tube('hinge',fe,[[x*L-.035,hy,hz],[x*L+.035,hy,hz]],.011,{sides:6});if(slide>.005){k.beam('hinge',fe,[x*L,hy,hz],[x*L,hy,hz+slide],.04,.012);k.tube('hinge',fe,[[x*L-.028,hy,hz+slide],[x*L+.028,hy,hz+slide]],.01,{sides:6});}}
  for(const x of straps){k.box('strap',fe,[x*L,.07,D/2-.014],[.05,H-.07,.012]);for(const y of[.14,H-.14])k.box('nail',fe,[x*L,y,D/2-.005],[.02,.02,.012]);}
  k.box('lock',k.mat(d.wealth>65?'#b8964c':'#5b5c62','metal'),[0,H-.1,D/2+.004],[.1,.11,.018]);
  for(const s of[-1,1])k.tube('handle',fe,[[s*(L/2-.02),.3,-.07],[s*(L/2+.035),.26,-.05],[s*(L/2+.035),.26,.05],[s*(L/2-.02),.3,.07]],.012,{sides:5});}});

// What lies in a chest: the richer the house, the more and the finer.
function chestLoad(k,d,r,L,D,H){const rich=d.wealth>65,poor=d.wealth<34,y=.1,w=L-.14,dp=D-.15,dyes=['#8e4c42','#4c6584','#a4813f','#5c7050','#c9bb98','#6c4f6e'];
  const stack=(x,n,colour)=>{let h=y;for(let j=0;j<n;j++){const t=r.in(.04,.065);k.box('linen',cloth(k,colour||r.of(dyes)),[x+r.in(-.015,.015),h,r.in(-.015,.015)],[w*.3+r.in(-.02,.02),t-.004,dp-.03],{turn:r.in(-4,4)});h+=t-.004;}return h;};
  if(poor){soft(k,'rags',cloth(k,'#8d7b5e'),[-w*.18,y+.05,0],[w*.28,.075,dp*.45],r()*9,5,10,.35);k.box('rags',cloth(k,'#6e5c48'),[w*.22,y,0],[w*.34,.05,dp*.8],{turn:r.in(-10,10)});k.lathe('bowl',wd(k,'#8a6a44'),[w*.25,y+.048,0],[[0,0],[.045,0],[.075,.045],[.065,.045],[0,.015]],{sides:9});return;}
  const top=stack(-w*.3,rich?5:3,rich?null:'#c9bb98');stack(.02,rich?4:2);
  if(rich){const gold=k.mat('#d8b252','metal',TEX.rough({size:.012,much:.4})),silver=k.mat('#b9bcc0','metal');
    k.box('coffer',wd(k,'#5a3424'),[w*.32,y,0],[w*.3,.1,dp*.85]);for(let i=0;i<40;i++){const x=w*.32+r.in(-.4,.4)*w*.27,z=r.in(-.38,.38)*dp;k.lathe('coin',i%4?gold:silver,[x,y+.098+r()*.035*(1-Math.abs(z)/dp),z],[[0,0],[.019,0],[.019,.006],[0,.007]],{sides:7});}
    goodsOn(k,'jug',[-w*.3,top,0],r.in(-60,60),r,{tall:.2,glaze:'blue'});}
  else{goodsOn(k,'book',[w*.3,y,0],r.in(-15,15),r,{size:.85});goodsOn(k,'bottle',[w*.34,y+.06,.02],r()*360,r,{tall:.22,sort:'clay'});soft(k,'purse',cloth(k,'#7a5a3a'),[w*.2,y+.1,.05],[.055,.045,.05],3,4,8,.3);}}

kindOf('shelf',{label:'Shelf',group:G,range:{long:['Length',1.1,.6,2,.1],rows:['Boards',3,2,4,1]},choose:{load:pick('Load','crockery','crockery','books','stores','tools','cloth','bread')},make(k,d,r){const m=oak(k,r),dk=wd(k,'#5a4030'),L=d.long,n=Math.round(d.rows),D=.3,top=.55+n*.4;
  for(const s of[-1,1]){const x=s*(L/2-.04);k.beam('post',dk,[x,0,-.1],[x+r.in(-.008,.008),top+.04,-.1],.06,.06);k.beam('post',dk,[x,0,.1],[x,.6,.1],.05,.05);}
  k.beam('brace',dk,[-L/2+.05,.2,-.135],[L/2-.05,top-.25,-.135],.05,.02,{up:[0,0,1]});
  for(let i=0;i<n;i++){const y=.5+i*.4;planks(k,'board',m,[0,y,0],[L+.04,.035,D],2,r,{jit:.015});for(const s of[-1,1])k.beam('bracket',dk,[s*(L/2-.04),y-.17,-.07],[s*(L/2-.04),y-.005,.1],.03,.04);
    const yy=y+.018,row=k.nt;for(let x=-L/2+.16;x<L/2-.12;){const z=r.in(-.05,.05),p=[x,yy,z];let w=.24;
      const crock=()=>{const R=r.in(.055,.09),h=r.in(.12,.22),c=k.mat(r.of(['#9a6a46','#7c6a52','#5f6a5a','#b39a74','#53677a']),'stone');k.lathe('crock',c,[x,yy,z],[[0,0],[R*.75,0],[R,h*.42],[R*.9,h*.8],[R*.6,h*.9],[R*.72,h],[0,h*1.02]],{sides:7});};
      if(k.nt-row>1300/n&&d.load!=='books'&&d.load!=='cloth'){w=.27;crock();}
      else if(d.load==='crockery'){const what=r.of(['jug','mug','plate','mug','bottle','crock','crock']);/* no candles here: each would be one more lamp */if(what==='plate'){w=.26;goodsOn(k,'plate',p,r()*360,r);if(r.is(.5))goodsOn(k,'plate',[x,yy+.035,z],r()*360,r);}else{w=.2;if(what==='crock')crock();else goodsOn(k,what,p,r.in(-60,60),r);}}
      else if(d.load==='books'){if(r.is(.7)){const c=cloth(k,r.of(['#6e342c','#33475c','#4c5638','#7a5a30','#c4b490']));w=r.in(.035,.065);const h=r.in(.2,.28),lean=r.is(.12)?r.in(8,16):0;k.at([x+w/2,yy-.003,z],[0,0,lean],()=>{k.box('book',c,[0,0,0],[w,h,.19]);k.box('pages',cloth(k,'#d8ccaa'),[0,h,0.008],[w*.6,.006,.17]);});w+=lean?.06:.004;}else{w=.24;goodsOn(k,r.of(['book','mug','jug']),p,r.in(-30,30),r);}}
      else if(d.load==='tools'){w=.24;const fe=iron(k),t=r()*3|0;if(t===0){stick(k,'haft',m,[x-.08,yy+.02,z-.06],[x+.08,yy+.02,z+.08],.016);k.box('head',fe,[x+.08,yy,z+.08],[.1,.055,.05],{turn:40});}else if(t===1){for(const s of[-1,1])k.tube('tongs',fe,[[x-.09,yy+.008,z+s*.06],[x,yy+.008+(s+1)*.004,z-s*.01],[x+.09,yy+.008,z-s*.025]],.009,{sides:5});}else k.lathe('pot',fe,[x,yy,z],[[0,0],[.08,0],[.095,.07],[.07,.13],[.078,.145],[.06,.145]],{sides:10});}
      else if(d.load==='cloth'){w=.2;const c=cloth(k,r.of(['#8e4c42','#4c6584','#a4813f','#5c7050','#c9bb98','#6c4f6e']));if(r.is(.5))for(let j=0;j<3;j++)k.box('fold',c,[x+r.in(-.008,.008),yy+j*.045,0],[.17,.04,.22],{turn:r.in(-3,3)});else k.tube('bolt',c,[[x,yy+.06,-.12],[x,yy+.06,.12]],.062,{sides:10});}
      else if(d.load==='bread'){w=.26;goodsOn(k,r.is(.75)?'loaf':'cheese',p,r.in(-40,40),r);}
      else{const t=r()*3|0;w=.22;if(t===0){soft(k,'bag',cloth(k,'#a8946c'),[x,yy+.09,z],[.09,.1,.09],r()*9,6,9);k.lathe('neck',cloth(k,'#8d7a56'),[x,yy+.17,z],[[.035,0],[.025,.02],[.045,.06]],{sides:7});}else if(t===1){k.lathe('crock',k.mat(r.of(['#9a6a46','#7c6a52','#5f6a5a']),'stone'),[x,yy,z],[[0,0],[.07,0],[.095,.08],[.085,.17],[.06,.19],[.07,.21],[0,.215]],{sides:11});}else goodsOn(k,'cheese',p,r()*360,r);}
      x+=w+r.in(.005,.04);}}
}});

kindOf('cupboard',{label:'Cupboard',group:G,range:{long:['Width',1,.7,1.6,.05],tall:['Height',1.75,1.1,2.1,.05],wealth:['Wealth',50,0,100,1],open:OPEN},choose:{},make(k,d,r){const m=r.is(.3)?wd(k,r.of(PAINT),{grain:.7,seed:r()*9}):oak(k,r),dk=wd(k,r.of(['#543b2b','#4a3428','#66462f']),{seed:2}),fe=iron(k),L=d.long,H=d.tall,D=.45,rich=d.wealth>60,split=r.in(.36,.55);
  for(const x of[-1,1])for(const z of[-1,1])k.box('foot',dk,[x*(L/2-.05),0,z*(D/2-.05)],[.08,.1,.08]);
  for(const s of[-1,1])k.box('body',dk,[s*(L/2-.025),.1,-.012],[.03,H-.18,D-.05]);for(const y of[.1,H-.115])k.box('body',dk,[0,y,-.012],[L-.08,.035,D-.05]);k.box('plinth',m,[0,.09,0],[L+.03,.07,D+.02]);k.box('cornice',m,[0,H-.09,0],[L+.08,.055,D+.05]);k.box('crown',dk,[0,H-.035,0],[L+.13,.035,D+.08]);
  for(let i=0,n=Math.round(L/.2),w=(L-.04)/n;i<n;i++)k.box('back',m,[-L/2+.02+w*(i+.5),.14,-D/2+.004],[w-.012,H-.25,.016],{shift:r()*9});
  const mid=.2+(H-.3)*split,w=(L-.14)/2,z=D/2-.02;
  if(d.open>0)cupboardLoad(k,d,drawing((d.seed||1)*13+7),L,D,H,mid);
  for(const [y0,y1] of[[.18,mid-.04],[mid+.03,H-.11]]){for(const s of[-1,1]){const x=s*(w/2+.008),hx=s*(w+.008),hz=z+.009;
      // each door turns about its outer front edge and takes what is fixed to it along
      k.at([hx,0,hz],s*d.open*95,()=>k.at([-hx,0,-hz],0,()=>{k.box('door',m,[x,y0,z-.015],[w,y1-y0,.028],{shift:r()*9});
        const pw=w-.11,ph=y1-y0-.13;for(const e of[-1,1]){k.box('frame',dk,[x+e*(pw/2+.012),y0+.05,z+.002],[.022,ph+.03,.016]);k.box('frame',dk,[x,y0+.055+(e>0?ph:0),z+.003],[pw+.02,.022,.016]);}
        if(rich)frust(k,'panel',m,y0+.11,y1-.12,[pw*.55,.02,z+.006],[pw*.55,.02,z+.006],x);
        k.lathe('knob',fe,[s*.04,(y0+y1)/2-.015,z+.012],[[0,0],[.022,.008],[.022,.024],[0,.032]],{sides:8});
        for(const e of[y0+.07,y1-.09])k.box('hinge',fe,[x+s*(w/2-.05),e,z+.004],[.09,.022,.012]);}));}
    for(const x of[-L/2+.035,0,L/2-.035])k.box('stile',dk,[x,y0,z-.02],[x?.05:.012,y1-y0,.03]);}
  k.box('rail',dk,[0,mid-.035,z-.006],[L-.02,.06,.03]);
  if(H<1.6){goodsOn(k,'jug',[-L*.25,H,0],30,r);goodsOn(k,'plate',[L*.1,H,0],0,r);goodsOn(k,'bottle',[L*.33,H,0],0,r);}else if(r.is(.6))goodsOn(k,r.of(['jug','bottle','book']),[r.in(-.3,.3)*L,H,0],r()*360,r);}});

// Shelves and crockery behind the cupboard's doors; a poor house has little.
function cupboardLoad(k,d,r,L,D,H,mid){const rich=d.wealth>60,poor=d.wealth<34,m=wd(k,'#8a6a48',{seed:9}),in_=wd(k,'#6a4e38',{seed:4}),lo=.135,up=mid+.025;
  k.box('lining',in_,[0,.135,-D/2+.02],[L-.08,H-.25,.01]);k.box('shelf',m,[0,mid-.022,-.02],[L-.07,.03,D-.08]);
  const shelves=[[lo,mid-.022],[up,up+(H-.115-up)*.5],[up+(H-.115-up)*.5+.025,H-.115]];k.box('shelf',m,[0,shelves[1][1],-.02],[L-.07,.025,D-.08]);
  // cheap pots of its own: a shelf full of goods would be too many triangles
  const clay=['#9a6a46','#5f6a5a','#b39a74','#53677a'].map(c=>k.mat(rich?blendc(c,'#b8bcc0',.25):c,'stone'));
  for(const [y0,y1] of shelves){const room=y1-y0;for(let x=-L/2+.18;x<L/2-.13;x+=r.in(.2,.28)){if(poor&&r.is(.55))continue;const p=[x,y0,r.in(-.02,.08)],t=r()*4|0,m=r.of(clay),h=Math.min(r.in(.13,.24),room-.05);
    if(t===0){k.lathe('jug',m,p,[[0,0],[.05,0],[.08,h*.4],[.035,h*.75],[.047,h],[0,h*.96]],{sides:9});k.tube('handle',m,[add(p,[.04,h*.9,0]),add(p,[.1,h*.68,0]),add(p,[.065,h*.4,0])],.01,{sides:4,cap:false});}
    else if(t===1)k.lathe('crock',m,p,[[0,0],[.06,0],[.085,h*.3],[.065,h*.6],[.074,h*.66],[0,h*.7]],{sides:9});
    else if(t===2){const c=cloth(k,r.of(['#c9bb98','#8e4c42','#4c6584','#a4813f']));for(let j=0;j<(rich?3:2)&&j*.04<room-.05;j++)k.box('fold',c,add(p,[0,j*.04,0]),[.15,.036,.2],{turn:r.in(-4,4)});}
    else for(let j=0;j<(rich?4:2);j++)k.lathe('plate',m,add(p,[0,j*.014,0]),[[0,0],[.06,0],[.092,.018],[.078,.018],[0,.008]],{sides:11});}}}

kindOf('hearth',{parts:t=>{const open=(t.wide??1.4)-.44;return [firePart(t,[0,.14,-.05],{of:'hearth',wide:+(open*.88).toFixed(2),much:1,pot:'yes',px:+(craneSide(t.seed)*open*.2).toFixed(3)})];},label:'Hearth',group:G,range:{wide:['Width',1.4,1,1.8,.05],high:['Up to the ceiling',2.6,2.2,3.2,.05],wealth:['Wealth',45,0,100,1]},choose:{lit:LIT,hood:pick('Hood','plaster','plaster','stone'),meets:pick('Above','own hood','chimney of the house')},make(k,d,r){
  const W=d.wide,D=.68,H=d.high,rich=d.wealth>65,tint=r.of(['#8d8478','#948779','#857f76','#968474']),stones=[0,1,2].map(i=>k.mat(blendc(tint,i===0?'#6e6a66':i===1?'#a89880':'#8a7a70',.4),'stone',TEX.rough({size:.09,much:.16,seed:i*3}))),
    soot=k.mat('#2b2320','stone',TEX.rough({size:.07,much:.2,seed:7})),m=oak(k,r),dk=wd(k,'#4c3629'),fe=iron(k),plast=k.mat(d.hood==='stone'?'#8b8378':r.of(['#c2b294','#b79a78','#a9a08e','#bd9a7c']),'plaster',d.hood==='stone'?TEX.stone({long:.34,high:.2,uneven:.12}):TEX.plaster({stains:1.6}));
  const st=()=>r.of(stones),open=W-.44,back=-D/2,built=d.meets==='chimney of the house',pier=k.mat(tint,'stone',TEX.stone({long:.3,high:.2,gap:.016,ragged:.3,uneven:.13,seed:r()*9}));
  // the hearthstone: flags side by side, proud of the jambs
  for(let x=-W/2-.04,i=0;x<W/2+.03;i++){const w=Math.min(r.in(.26,.46),W/2+.04-x);k.box('flag',st(),[x+w/2,0,.05],[w-.012,.13+r.in(-.008,.008),D+.1],{taper:.985});x+=w;}
  k.box('back',soot,[0,.12,back+.06],[open+.06,1.05,.09]);
  // the cheeks inside are black with soot
  for(const s of[-1,1])k.box('cheek',soot,[s*(open/2-.008),.125,back+.1+(D-.2)/2],[.02,1.012,D-.2]);
  for(const s of[-1,1])k.box('jamb',pier,[s*(W/2-.11),.125,back+.02+(D-.1)/2],[.235,1.015,D-.1],{shift:s*3});
  const lin=r.is(.35),tw=r.in(.44,.7);
  if(lin)k.box('lintel',pier,[0,1.135,0],[W+.1,.175,D-.04],{taper:[1,.98]});else k.box('lintel',dk,[0,1.135,0],[W+.1,.175,D-.04],{turn:r.in(-.5,.5),taper:[.99,.97]});
  planks(k,'mantel',m,[0,1.31,.01],[W+.11,.05,D],3,r,{jit:.008});
  if(built){
    // one solid from the mantel to the underside of the chimney's lip, leaning out over the fire
    const ch=d.ch??W-.5,deep=.46+ch/2,z0=back-.03,z1=back-.025+deep+.085;
    frust(k,'breast',plast,1.36,1.534,[W+.02,.5,z0+.25],[ch+.485,z1-z0,(z0+z1)/2]);
    for(const [x,len] of[[-W/2+.1,.34],[W/2-.1,.28]]){stick(k,'hook',fe,[x,1.2,D/2-.05],[x,1.2,D/2+.01],.008);stick(k,'ladle',fe,[x,1.2,D/2],[x,1.2-len,D/2],.008);k.ball('bowl',fe,[x,1.19-len,D/2],[.05,.035,.035],{rows:4,sides:8});}
  }else{
    frust(k,'hood',plast,1.36,H-.004,[W+.02,D-.16,back+(D-.16)/2+.015],[W*tw,.34,back+.17+.015]);
    if(H-1.36>.7){const y=1.36+(H-1.36)*.55,t=.55;k.box('band',dk,[0,y,back+(D-.16)*(1-t)/2+.17*t+.015],[mix(W+.02,W*tw,t)+.05,.07,mix(D-.16,.34,t)+.05]);}
    const hz=back+(D-.16)+.05;goodsOn(k,'jug',[-W*.4,1.36,hz],40,r);k.lathe('crock',k.mat('#8a6a4c','stone'),[W*.38,1.36,hz],[[0,0],[.055,0],[.075,.07],[.045,.13],[.058,.15],[0,.15]],{sides:9});if(rich)goodsOn(k,'mug',[W*.16,1.36,hz+.02],r()*360,r);}
  for(const s of[-1,1]){const x=s*open*.3;k.beam('dog',fe,[x,.19,-.2],[x,.19,.18],.025,.025);k.beam('dog',fe,[x,.13,.17],[x,.34,.19],.028,.028);k.ball('knob',fe,[x,.36,.19],.028,{rows:4,sides:7});}
  // the crane with the kettle, swung to one side of the flames
  const s=craneSide(d.seed),px=s*(open/2-.05),kx=s*open*.2;
  k.beam('crane',fe,[px,.14,-.18],[px,1.04,-.18],.032,.032);k.beam('arm',fe,[px,.98,-.18],[kx,.99,.04],.026,.026);k.beam('brace',fe,[px,.74,-.18],[mix(px,kx,.6),.97,-.05],.018,.018);
  k.tube('chain',fe,[[kx,.98,.04],[kx,.74,.04]],.008,{sides:5});
  // fire irons leaning on the front of a jamb
  const tx=-s*(W/2-.11);stick(k,'poker',fe,[tx+s*.04,.14,.42],[tx,.98,D/2-.07],.011);stick(k,'peel',fe,[tx-s*.06,.14,.41],[tx-s*.03,.88,D/2-.07],.01);k.box('blade',fe,[tx-s*.06,.135,.42],[.09,.13,.012]);
}});

kindOf('forge',{parts:t=>[firePart(t,[0,.73,0],{of:'forge',wide:+((t.wide??1.35)*.46).toFixed(2),much:.75})],label:'Forge',group:G,range:{wide:['Width',1.35,1,1.7,.05],high:['Up to the ceiling',2.6,2.2,3.2,.05]},choose:{lit:LIT,bellows:pick('Bellows','left','left','right'),meets:pick('Above','own hood','chimney of the house')},make(k,d,r){
  const W=d.wide,H=d.high,D=.8,brick=k.mat(r.of(['#94583f','#8c6250','#7f6a5c']),'stone',TEX.stone({long:.24,high:.085,gap:.012,ragged:.2,uneven:.14})),stone=k.mat('#827a70','stone',TEX.rough({size:.1,much:.18})),fe=iron(k),m=oak(k,r),lea=k.mat('#6a4430','leather',TEX.rough({size:.12,much:.12})),soot=k.mat('#4a3e37','stone',TEX.rough({size:.25,much:.2}));
  k.box('base',brick,[0,0,0],[W,.7,D]);k.box('arch',soot,[0,.06,D/2-.02],[W*.36,.36,.06]);
  for(const [x,z,w,dp] of[[0,D/2-.05,W+.06,.13],[0,-D/2+.07,W+.06,.15],[-W/2+.04,0,.13,D-.2],[W/2-.04,0,.13,D-.2]])k.box('rim',stone,[x,.7,z],[w,.1,dp],{taper:.98});
  k.box('bed',soot,[0,.7,0],[W-.2,.03,D-.22]);
  // cold coal heaped round the fire's place
  for(let i=0;i<14;i++){const e=r.is(.5)?1:-1;k.ball('coal',soot,[e*r.in(W*.2,W*.36),.735,r.in(-D*.3,D*.3)],r.in(.025,.05),{rows:3,sides:5});}
  const built=d.meets==='chimney of the house';
  k.box('screen',brick,[0,.8,-D/2+.07],[W*.86,built?.734:.62,.13]);
  if(!built){
  frust(k,'hood',soot,1.55,2.0,[W*.95,D*.95,-.02],[.46,.36,-D/2+.2]);k.box('lip',fe,[0,1.5,-.02],[W*.97,.07,D*.97]);k.box('flue',soot,[0,2.0,-D/2+.2],[.44,H-2.004,.34]);
  for(const s of[-1,1])k.beam('strut',fe,[s*W*.4,1.1,-D/2+.14],[s*W*.44,1.52,D*.3],.024,.024);}
  // bellows on a stand, nose into the side of the hearth
  const s=d.bellows==='left'?-1:1,x0=s*(W/2+.02);
  for(const z of[-.16,.16])k.beam('stand',m,[x0+s*.34,0,z],[x0+s*.34,.62,z],.06,.06);k.beam('bar',m,[x0+s*.34,.6,-.2],[x0+s*.34,.6,.2],.06,.05);
  const shape=[[.07,.035],[.2,.12],[.36,.19],[.5,.18],[.58,.11],[.6,0],[.58,-.11],[.5,-.18],[.36,-.19],[.2,-.12],[.07,-.035]],lift=(u,a,b)=>mix(a,b,(u-.07)/.53),wood=wd(k,'#5a3d2a',{seed:3});
  const rim=(a,b,pinch=1)=>shape.map(([u,w])=>[x0+s*u,lift(u,a,b),w*pinch]),low=rim(.7,.66),up=rim(.76,.9),folds=[low,rim(.715,.72,.86),rim(.73,.76,1),rim(.745,.83,.86),up];
  for(let f=0;f<4;f++)for(let i=0;i<shape.length;i++){const j=(i+1)%shape.length;k.face('skin',lea,[folds[f][i],folds[f][j],folds[f+1][j]]);k.face('skin',lea,[folds[f][i],folds[f+1][j],folds[f+1][i]]);}
  for(const [a,b,c,e] of[[.675,.635,.7,.66],[.76,.9,.785,.925]]){const A=rim(a,b,1.06),B=rim(c,e,1.06);k.face('board',wood,B);k.face('board',wood,A.slice().reverse());for(let i=0;i<shape.length;i++){const j=(i+1)%shape.length;k.face('edge',wood,[A[i],A[j],B[j],B[i]]);}}
  stick(k,'nose',fe,[x0+s*.09,.735,0],[s*W*.34,.76,0],.03,.022);stick(k,'handle',m,[x0+s*.58,.9,0],[x0+s*.86,1.0,0],.022);
  for(let i=0;i<3;i++){const x=-s*(W*.27+i*.075);for(const e of[-1,1])k.tube('tongs',fe,[[x+e*.018,.0,D/2+.09],[x-e*.008,.56,D/2+.03],[x+e*.02,.79,D/2+.03]],.009,{sides:5});}
  k.box('hook',fe,[-s*W*.34,.72,D/2+.015],[.24,.03,.03]);}});

kindOf('anvil',{label:'Anvil',group:G,range:{big:['Size',1,.8,1.3,.05]},make(k,d,r){const bark=k.mat('#6a4c34','bark',TEX.rough({size:.07,much:.25})),ring=k.mat('#9a7750','wood',(u,w,q)=>{q.l+=Math.sin(Math.hypot(q.x%9,q.z%9)*120)*.02;}),fe=k.mat('#6a6e76','metal',TEX.rough({size:.08,much:.07})),dk=iron(k),b=d.big,H=.46,R=.23*b;
  k.lathe('stump',bark,[0,0,0],[[R*1.16,0],[R*1.02,.07],[R*.96,H*.6],[R,H],[R,H]],{sides:13});k.lathe('cut',ring,[0,H,0],[[R,0],[0,.008]],{sides:13});
  k.lathe('hoop',dk,[0,H-.1,0],[[R+.012,0],[R+.012,.045]],{sides:13});
  k.at([0,H,0],r.in(-12,12),()=>{frust(k,'base',fe,.004,.07*b,[.3*b,.19*b,0],[.24*b,.14*b,0]);frust(k,'waist',fe,.07*b,.15*b,[.18*b,.1*b,0],[.14*b,.085*b,0]);frust(k,'swell',fe,.15*b,.19*b,[.14*b,.085*b,0],[.36*b,.13*b,0]);
    k.box('face',fe,[.01*b,.19*b,0],[.38*b,.075*b,.135*b]);k.tube('horn',fe,[[.19*b,.227*b,0],[.29*b,.235*b,0],[.4*b,.252*b,0]],[.065*b,.038*b,.004],{sides:9});k.box('heel',fe,[-.22*b,.214*b,0],[.09*b,.05*b,.11*b]);
    stick(k,'haft',wd(k,'#8a6a44'),[-.12,.265*b+.02,.1],[.08,.265*b+.02,-.06],.017);k.box('hammer',dk,[.08,.265*b,-.06],[.06,.06,.12],{turn:-50});});}});

kindOf('oven',{parts:t=>[firePart(t,[0,.75,.95*.43-.03],{of:'oven'})],label:'Bread oven',group:G,range:{wide:['Width',1.4,1.1,1.8,.05],high:['Up to the ceiling',2.6,2.2,3.2,.05]},choose:{lit:LIT,clay:pick('Make','clay','clay','brick'),meets:pick('Above','own flue','chimney of the house')},make(k,d,r){
  const W=d.wide,H=d.high,D=.95,stone=k.mat('#877e72','stone',TEX.stone({long:.3,high:.17,uneven:.18,gap:.022})),dome=d.clay==='clay'?k.mat(r.of(['#ad7c58','#b0906c','#9c7254']),'plaster',TEX.plaster({stains:2})):k.mat('#96563d','stone',TEX.stone({long:.2,high:.085,gap:.012,uneven:.14})),brick=k.mat('#8a4e38','stone',TEX.rough({size:.06,much:.2})),soot=k.mat('#32241e','stone'),m=oak(k,r);
  k.box('base',stone,[0,0,0],[W,.66,D]);k.box('cave',soot,[0,.08,D/2-.025],[W*.3,.34,.065]);
  const bark=k.mat('#5d432f','bark',TEX.rough({size:.06,much:.2}));for(let i=0;i<5;i++){const x=(i%3-1)*.11+(i>2?.055:0),y=.135+(i>2?.085:0);stick(k,'log',bark,[x,y,D/2-.16],[x+r.in(-.02,.02),y,D/2+r.in(.04,.09)],.048,.046);}
  k.box('slab',m,[0,.66,.02],[W+.08,.07,D+.08]);
  k.ball('dome',dome,[0,.73,-.06],[W*.46,.66,D*.43],{rows:8,sides:20,to:.5,bump:v=>1+.04*(noise(v[0]*3,v[2]*3+v[1]*2)-.5)});
  // the mouth: an arch of bricks standing out of the dome, glowing within
  const z=D*.43-.02,R=.23;k.sheet('mouth',soot,1,10,(s,t)=>{const a=(t-.5)*Math.PI;return [Math.sin(a)*R*s,.74+Math.cos(a)*R*1.05*s,z-.03];});
  for(let i=0;i<9;i++){const a=(i/8-.5)*Math.PI*1.04;k.at([Math.sin(a)*(R+.045),.775+Math.cos(a)*(R+.045)*1.05-.045,z-.06],[0,0,-a/RAD],()=>k.box('voussoir',brick,[0,0,0],[.092,.105,.17+r.in(-.01,.01)]));}
  for(const s of[-1,1])k.box('jamb',brick,[s*(R+.045),.73,z-.06],[.1,.07,.17]);
  if(d.meets==='chimney of the house')k.box('flue',dome,[0,1.24,-.2],[.36,.294,.32]);else{k.box('flue',dome,[0,1.3,-.2],[.36,H-1.304,.32]);k.box('collar',m,[0,1.62,-.2],[.4,.07,.36]);}
  const x=(r.is(.5)?1:-1)*(W/2+.07);stick(k,'peel',m,[x,.02,.3],[x*.93,1.6,-.12],.02);k.at([x,0,.3],[-14,0,0],()=>k.box('blade',m,[0,0,0],[.02,.32,.24]));
  for(let i=0;i<3;i++)goodsOn(k,'loaf',[(i-1)*.27+(W*.3)*(i===1?.0:(i?1:-1))*.3,.73,D/2-.05],r.in(-30,30),r);}});

kindOf('counter',{label:'Counter',group:G,range:{long:['Length',1.8,1,3,.1]},choose:{wares:pick('Wares','tavern','tavern','food','cloth','goods'),light:pick('Candle','none','candle')},make(k,d,r){const m=oak(k,r),dk=wd(k,'#54392a',{seed:5}),L=d.long,H=1.02,D=.56;
  for(const x of[-L/2+.05,0,L/2-.05])for(const z of[-D/2+.08,D/2-.09])k.box('post',dk,[x,0,z],[.09,H-.06,.09]);
  const n=Math.round(L/.19),w=(L-.08)/n;for(let i=0;i<n;i++)k.box('plank',m,[-L/2+.04+w*(i+.5),.09,D/2-.075],[w-.008,H-.17+r.in(-.006,.006),.03],{shift:r()*9});
  for(const y of[.07,H-.15])k.box('rail',dk,[0,y,D/2-.04],[L+.01,.09,.04]);
  for(const s of[-1,1])k.box('side',m,[s*(L/2-.04),.09,-.005],[.035,H-.17,D-.16]);
  planks(k,'shelf',dk,[0,.45,-.04],[L-.14,.03,D-.18],2,r);planks(k,'top',m,[0,H-.065,.02],[L+.14,.065,D+.1],3,r);
  const clay=k.mat('#9a6a46','stone');for(let x=-L/2+.22;x<L/2-.18;x+=r.in(.24,.42)){const h=r.in(.12,.22);k.lathe('crock',clay,[x,.484,-.08],[[0,0],[.06,0],[.085,h*.45],[.05,h*.9],[.062,h],[0,h]],{sides:9});}
  const list={tavern:['jug','mug','mug','mug','bottle','loaf'],food:['loaf','cheese','loaf','loaf','cheese','jug'],cloth:['cloth','cloth','cloth','book','cloth'],goods:['bottle','cheese','cloth','jug','book','mug','bottle']}[d.wares];
  if(d.light==='candle')candleAt(k,L/2-.2,H,-.12,r);
  const m2=Math.round(L/.45);for(let i=0;i<m2;i++)goodsOn(k,list[(i+(r()*list.length|0))%list.length],[-L/2+.22+(L-.44)*i/Math.max(1,m2-1),H,r.in(-.1,.14)],r.in(-50,50),r);}});

kindOf('spinning',{label:'Spinning wheel',group:G,range:{big:['Wheel',.62,.45,.8,.01]},choose:{wool:pick('Wool','white','white','brown','grey')},make(k,d,r){const m=oak(k,r),dk=wd(k,'#54392a'),R=d.big/2,wx=-.22,wy=.22+R+.06,wool=cloth(k,{white:'#d6ccb4',brown:'#8a6c50',grey:'#8f8a82'}[d.wool]);
  // the sloping bench on three legs
  k.beam('bench',m,[-.46,.36,0],[.46,.52,0],.17,.05);
  for(const [a,b] of[[[-.5,0,.16],[-.38,.36,.04]],[[-.5,0,-.16],[-.38,.36,-.04]],[[.52,0,0],[.38,.5,0]]])stick(k,'leg',dk,a,b,.018,.028);
  for(const z of[-.065,.065])k.beam('upright',dk,[wx,.38,z],[wx,wy+.03,z],.04,.04);
  const rim=z=>k.tube('rim',m,Array.from({length:21},(_,i)=>[wx+Math.cos(i/20*TAU)*R,wy+Math.sin(i/20*TAU)*R,z]),.017,{sides:6,cap:false});rim(0);
  k.tube('band',cloth(k,'#c9bb98'),Array.from({length:21},(_,i)=>[wx+Math.cos(i/20*TAU)*(R+.018),wy+Math.sin(i/20*TAU)*(R+.018),.005]),.004,{sides:4,cap:false});
  const a0=r();for(let i=0;i<8;i++){const a=(i/8)*TAU+a0;stick(k,'spoke',m,[wx,wy,0],[wx+Math.cos(a)*(R-.01),wy+Math.sin(a)*(R-.01),0],.013,.009,6);}
  k.tube('hub',dk,[[wx,wy,-.09],[wx,wy,.09]],.038,{sides:9});
  // flyer with its bobbin, and the distaff with the wool
  for(const z of[-.08,.08])k.beam('maiden',dk,[.3,.49,z],[.3,.74,z],.035,.035);k.tube('spindle',iron(k),[[.3,.71,-.11],[.3,.71,.13]],.009,{sides:6});k.tube('bobbin',wool,[[.3,.71,-.035],[.3,.71,.035]],.033,{sides:9});
  stick(k,'distaff',m,[.42,.5,-.04],[.47,1.08,-.06],.016,.012);soft(k,'roving',wool,[.47,1.04,-.06],[.075,.14,.075],r()*9,7,10,.3);
  k.tube('yarn',wool,[[.45,.96,-.05],[.36,.78,0],[.3,.72,.02]],.004,{sides:4});
  const ex=[wx+R+.018,wy,.005];for(const s of[1,-1])k.tube('cord',cloth(k,'#c9bb98'),[[wx+R*.3,wy+s*R*.98,.005],[.3,.71+s*.033,.005]],.0035,{sides:4});
  k.box('treadle',m,[-.1,.04,.1],[.3,.025,.14],{turn:-10});k.beam('pitman',dk,[.02,.07,.1],[wx+.04,wy-.04,.1],.015,.015);stick(k,'bar',dk,[-.42,.12,.14],[-.1,.045,.14],.014);}});

kindOf('loom',{label:'Loom',group:G,range:{wide:['Width',1.3,.9,1.8,.05],woven:['Woven',45,10,90,5]},choose:{colour:pick('Cloth','red','red','blue','ochre','green')},make(k,d,r){
  const m=oak(k,r),dk=wd(k,'#54392a'),W=d.wide,H=1.75,c={red:'#8e4238',blue:'#44607e',ochre:'#a47c3a',green:'#58704c'}[d.colour],col=cloth(k,c),alt=k.mat('#cdbf9c','cloth',TEX.cloth()),
    weave=k.mat(c,'cloth',(u,w,q)=>{const y=q.y%9,band=(y/.11)%3;if(band>2.45)q.m=alt;q.l+=Math.sin(y*260)*.05*seenAt(.02,q.px)+(noise(u*30,w*30)-.5)*.1;}),yarn=cloth(k,'#cfc2a0');
  for(const s of[-1,1]){const x=s*(W/2);k.box('sill',dk,[x,0,0],[.11,.09,1.0]);k.beam('front',m,[x,.08,.36],[x,.92,.36],.09,.09);k.beam('rear',m,[x,.08,-.32],[x,H,-.32],.1,.09);k.beam('rail',m,[x,.86,.4],[x,.86,-.34],.07,.08);k.beam('brace',dk,[x,.09,.1],[x,.7,-.3],.05,.05);}
  const bar=(name,mm,y,z,rad,l=W+.12)=>k.tube(name,mm,[[-l/2,y,z],[l/2,y,z]],rad,{sides:9});
  bar('breast',dk,.9,.36,.045);bar('cloth beam',dk,.32,.26,.06,W+.2);bar('warp beam',dk,1.62,-.32,.07,W+.2);k.beam('cap',m,[-W/2-.04,H-.02,-.32],[W/2+.04,H-.02,-.32],.1,.08);k.beam('tie',dk,[-W/2,.28,-.32],[W/2,.28,-.32],.08,.05);
  bar('rolled',weave,.32,.26,.088,W-.22);
  const w=W-.24-.07*r(),f=d.woven/100;
  k.sheet('cloth',weave,6,12,(s,t)=>[(t-.5)*w,s<.4?mix(.4,.93,s/.4):.95+(s-.4)*.002,s<.4?mix(.33,.405,Math.min(1,s/.2)):mix(.4,.36-f*.45,(s-.4)/.6)],{out:[0,1,.4]});
  const zf=.36-f*.45;for(let i=0;i<28;i++){const x=(i/27-.5)*w;k.beam('warp',yarn,[x,.95,zf],[x,1.66,-.3],.006,.006);}
  for(let j=0;j<2;j++){const z=zf-.1-j*.08,y=.95+(zf-z)/(zf+.3)*.71;for(const e of[.2,-.2])k.beam('heddle',m,[-w/2-.04,y+e,z],[w/2+.04,y+e,z],.022,.035);for(const x of[-w/2,w/2])k.beam('cord',yarn,[x,y+.2,z],[x*1.05,H-.04,-.3],.008,.008);}
  for(const s of[-1,1])k.beam('batten arm',dk,[s*(W/2-.08),H-.06,-.24],[s*(W/2-.08),.9,zf-.03],.035,.05);k.beam('batten',m,[-W/2+.06,.94,zf-.035],[W/2-.06,.94,zf-.035],.04,.08);
  k.tube('shuttle',m,[[-.14,.975,zf+.14],[-.05,.975,zf+.14],[.06,.975,zf+.14],[.15,.975,zf+.14]],[.004,.024,.024,.004],{sides:7});
  for(const s of[-1,1]){k.box('treadle',m,[s*.16,.05,.16],[.09,.025,.6],{turn:s*3});k.beam('cord',yarn,[s*.17,.07,0],[s*.17,.78,zf-.1],.007,.007);}}});

kindOf('cradle',{label:'Cradle',group:G,range:{rock:['Tilt',4,-9,9,1]},choose:{hood:pick('Hood','boards','boards','none')},make(k,d,r){const m=oak(k,r),dk=wd(k,'#54392a'),linen=cloth(k,'#d5c8a8'),dyed=cloth(k,r.of(['#8e5a4a','#5a7088','#8a8050']));
  for(const z of[-.34,.34])k.tube('rocker',dk,Array.from({length:9},(_,i)=>{const x=(i/8-.5)*.66;return [x,.025+x*x*.9,z];}),.025,{sides:7});
  k.at([0,.05,0],[0,0,d.rock],()=>{planks(k,'floor',m,[0,0,0],[.34,.03,.78],2,r,{jit:.006});
    for(const s of[-1,1])k.face('side',m,[[s*.17,.0,.39],[s*.25,.32,.4],[s*.25,.32,-.4],[s*.17,.0,-.39]]),k.face('inner',dk,[[s*.15,.03,.37],[s*.23,.32,.39],[s*.23,.32,-.39],[s*.15,.03,-.37]]),k.beam('lip',dk,[s*.243,.325,-.41],[s*.243,.325,.41],.04,.03);
    for(const [z,h] of[[.4,.34],[-.4,.46]]){k.box('end',m,[0,0,z],[.36,.12,.03]);frust(k,'end',m,.12,h,[.39,.03,z],[.5,.03,z]);k.ball('knob',dk,[0,h+.015,z],[.045,.025,.022],{rows:4,sides:8});}
    soft(k,'bedding',linen,[0,.15,0],[.19,.07,.37],r()*9);soft(k,'pillow',linen,[0,.23,-.25],[.14,.05,.1],2);cover(k,'blanket',dyed,{hw:.17,top:.245,z0:-.14,z1:.33,drop:.07,seed:r()*9,rows:6,cols:12,wr:.02});
    if(d.hood==='boards'){for(const s of[-1,1])k.face('hoodside',m,[[s*.25,.32,-.4],[s*.25,.32,-.14],[s*.24,.56,-.3],[s*.25,.58,-.4]]);k.sheet('hood',m,2,6,(s,t)=>{const x=(t-.5)*.5;return [x,.57+.07*Math.cos((t-.5)*Math.PI)-s*.015,-.41+s*.13];},{out:[0,1,0]});k.box('back',m,[0,.45,-.4],[.47,.13,.025]);}});}});

kindOf('rug',{label:'Rug',group:G,range:{long:['Length',1.8,1,2.8,.1],wide:['Width',1.2,.6,1.9,.1]},choose:{weave:pick('Weave','striped','striped','bordered','hide')},make(k,d,r){const L=d.long,W=d.wide,a=r.of(['#8c463a','#4a5f78','#7a6436','#5e6a48','#74506a']),b=cloth(k,r.of(['#c4b38c','#b59a5e','#8a6a50'])),seed=r()*9;
  if(d.weave==='hide'){const h=k.mat(r.of(['#8a6a4e','#a48a6c','#6f5844']),'leather',TEX.rough({size:.09,much:.25,seed}));k.sheet('hide',h,4,24,(s,t)=>{const a2=t*TAU,legs=1+.22*Math.pow(Math.abs(Math.sin(a2*2)),6)+.12*(noise(a2*4+seed,1)-.5),R=s*legs;return [Math.sin(a2)*R*L*.4,.012+(1-s)*.006+(noise(a2*3,s*4)-.5)*.004,Math.cos(a2)*R*W*.42];},{closed:true,out:[0,1,0]});return;}
  const edge=cloth(k,'#3f342c'),m=k.mat(a,'cloth',(u,w,q)=>{const x=q.m,e=Math.min(u,L-u,w,W-w);if(d.weave==='striped'){const s=(u/.17+seed)%3;if(s<1)q.m=b;else if(s>2.7)q.m=edge;}else{if(e<.09)q.m=edge;else if(e<.17)q.m=b;else if((Math.abs((u-L/2)/.3)+Math.abs((w-W/2)/.3))%1.5<.3)q.m=b;}q.l+=(noise(u*14,w*14)-.5)*.14*seenAt(.05,q.px)+(noise(u*2+seed,w*2)-.5)*.1;});
  const pt=(s,t,y)=>[(s-.5)*L+(noise(t*3+seed,s*2)-.5)*.035,y+(noise(s*6+seed,t*5)-.5)*.004,(t-.5)*W+(noise(s*4,t*2+seed)-.5)*.035];
  k.sheet('rug',m,12,8,(s,t)=>pt(s,t,.012),{uv:(s,t)=>[s*L,t*W],out:[0,1,0]});
  for(const s of[0,1])for(let i=0;i<22;i++){const p=pt(s,(i+.5)/22,.007);k.beam('fringe',b,p,[p[0]+(s?1:-1)*r.in(.05,.09),.005,p[2]+r.in(-.015,.015)],.012,.006);}}});

kindOf('candles',{label:'Ring of candles',group:G,range:{flicker:FLICKER,high:['Ceiling',2.6,2.3,3.2,.05],count:['Candles',6,3,8,1]},choose:{lit:LIT,ring:pick('Ring','iron','iron','wood')},make(k,d,r){const fe=iron(k),m=d.ring==='iron'?fe:wd(k,'#5c4231'),H=d.high,R=.36,y=H-.52,n=Math.round(d.count),wax=cloth(k,'#ddd0aa'),F=fireMats(k);
  k.lathe('rose',wd(k,'#54392a'),[0,H-.04,0],[[0,0],[.08,0],[.1,.04],[0,.04]],{sides:10});
  k.tube('ring',m,Array.from({length:25},(_,i)=>[Math.sin(i/24*TAU)*R,y,Math.cos(i/24*TAU)*R]),d.ring==='iron'?.018:.032,{sides:7,cap:false});
  k.tube('chain',fe,[[0,H-.03,0],[0,H-.2,0]],.011,{sides:5});for(let i=0;i<3;i++){const a=i/3*TAU+.5;k.tube('chain',fe,[[0,H-.19,0],[Math.sin(a)*R*.55,y+.15,Math.cos(a)*R*.55],[Math.sin(a)*R,y+.012,Math.cos(a)*R]],.008,{sides:5});}
  for(let i=0;i<n;i++){const a=i/n*TAU,x=Math.sin(a)*R,z=Math.cos(a)*R,h=r.in(.07,.14);k.lathe('cup',fe,[x,y+.015,z],[[0,0],[.042,.008],[.048,.025],[.02,.02],[0,.02]],{sides:8});k.lathe('candle',wax,[x,y+.03,z],[[.018,0],[.017,h],[0,h+.008]],{sides:7});flame(k,F.yellow,x,y+.035+h,z,.065,.017,r,d.lit!=='no',d.flicker);}
  if(d.lit!=='no')k.lamp([0,y+.16,0],{color:[1.25,.86,.48],reach:7,strength:1.5,when:'always'});}});

kindOf('ladderIn',{label:'Ladder stair',group:G,range:{high:['Up to',2.6,2,3.4,.05],wide:['Width',.72,.55,1,.02]},choose:{rail:pick('Rail','rope','rope','none')},make(k,d,r){const m=oak(k,r),dk=wd(k,'#54392a'),H=d.high,W=d.wide,run=H*.48,n=Math.round(H/.25),zAt=y=>run/2-y/H*run;
  for(const s of[-1,1])k.beam('stringer',dk,[s*W/2,.06,zAt(.06)],[s*W/2,H-.04,zAt(H-.04)],.05,.14);
  for(let i=1;i<n;i++){const y=i*H/n;k.box('tread',m,[r.in(-.008,.008),y-.02,zAt(y)],[W+.02,.038,.19],{turn:r.in(-1,1),shift:r()*9});}
  if(d.rail==='rope'){const x=W/2+.02;for(const y of[.35,H*.6])k.beam('stanchion',dk,[x,y,zAt(y)],[x,y+.7,zAt(y)],.04,.04);k.tube('rope',cloth(k,'#a89468'),[[x,1.04,zAt(.35)],[x,mix(1.05,H*.6+.7,.5)-.08,(zAt(.35)+zAt(H*.6))/2],[x,H*.6+.69,zAt(H*.6)]],.016,{sides:6});}}});

// ---- what hangs on a wall: the wall is at z=0, the thing reaches toward +z. Shown alone it gets a panel of boards on two posts.
const wallThing=(name,label,range,choose,make)=>kindOf(name,{label,group:G,range,choose:{on:pick('Stands','alone','on a wall'),...choose},make(k,d,r){
  if(d.on==='alone'){const m=wd(k,'#6a503a',{seed:7}),w=(d.long??.6)+.2;for(const s of[-1,1])k.box('post',m,[s*w/2,0,-.05],[.07,2.12,.07]);for(let i=0;i<9;i++)k.box('board',m,[0,.6+i*.165,-.045],[w,.158,.028],{shift:r()*9});}
  make(k,d,r);}});
wallThing('wallLamp','Wall lantern',{flicker:FLICKER,high:['Height',1.8,1.5,2.1,.05]},{lit:LIT},(k,d,r)=>{const fe=iron(k),F=fireMats(k),y=d.high,z=.17;
  k.box('plate',fe,[0,y-.02,.012],[.09,.3,.02]);k.tube('arm',fe,[[0,y+.02,.02],[0,y+.2,.06],[0,y+.23,z],[0,y+.17,z]],.011,{sides:5});k.beam('stay',fe,[0,y+.02,.02],[0,y+.19,.1],.012,.012);
  k.lathe('cap',fe,[0,y+.08,z],[[0,0],[.095,0],[.02,.07],[0,.085]],{sides:8});k.lathe('foot',fe,[0,y-.14,z],[[0,0],[.045,.01],[.075,.035],[0,.04]],{sides:8});
  for(let i=0;i<4;i++){const a=(i+.5)*Math.PI/2;stick(k,'bar',fe,[Math.sin(a)*.066,y-.1,z+Math.cos(a)*.066],[Math.sin(a)*.078,y+.08,z+Math.cos(a)*.078],.007,.007,4);}
  k.lathe('wax',cloth(k,'#ddd0aa'),[0,y-.1,z],[[.02,0],[.018,.07],[0,.075]],{sides:7});flame(k,F.yellow,0,y-.025,z,.08,.026,r,d.lit!=='no',d.flicker);
  if(d.lit!=='no')k.lamp([0,y,z+.16],{color:[1.28,.82,.42],reach:6.8,strength:1.45,when:'always'});});

wallThing('pegs','Pegs',{long:['Length',1,.5,1.6,.05]},{hung:pick('Hung there','coats','coats','tools','herbs','onions','pans')},(k,d,r)=>{const m=oak(k,r),fe=iron(k),L=d.long,h=d.hung,y=h==='herbs'||h==='onions'?2.02:h==='coats'?1.72:1.68,n=Math.max(2,Math.round(L/(h==='coats'?.42:h==='pans'?.3:h==='onions'?.34:.24)));
  k.box('rail',m,[0,y-.035,.02],[L,.07,.035]);
  for(let i=0;i<n;i++){const x=-L/2+L*(i+.5)/n+r.in(-.02,.02),zp=h==='coats'?.1:.075;stick(k,'peg',m,[x,y,.03],[x,y+.012,zp],.013,.011,6);
    if(h==='coats'){if(r.is(.22)){const felt=cloth(k,r.of(['#6d5638','#5c4a3c','#7a6a52','#4f5a48']));k.at([x,y-.06,.11],[78,0,r.in(-15,15)],()=>{k.lathe('brim',felt,[0,0,0],[[0,0],[.17,0],[.17,.012],[.085,.016]],{sides:14});k.lathe('crown',felt,[0,.012,0],[[.088,0],[.07,.09],[0,.11]],{sides:12});});continue;}
        const c=cloth(k,r.of(['#5a3040','#33465e','#5c5438','#6b5a48','#8a4040','#4d6a52'])),fall=r.in(.7,.98),wide=r.in(.13,.19),ph=r()*9;
        k.sheet('coat',c,8,14,(s,t)=>{const a=t*TAU,w=mix(.035,wide,Math.pow(s,.55))*(1-.1*Math.exp(-(((s-.55)/.12)**2))),f=1+.3*s*Math.sin(a*5+ph);return [x+Math.sin(a)*w*(1+.08*s*Math.sin(a*3+ph)),y+.02-s*fall+(s>.99?Math.sin(a*3+ph)*.02:0),.095+Math.cos(a)*(.028+.045*s)*f];},{closed:true});
        k.ball('collar',c,[x,y-.04,.11],[.075,.05,.055],{rows:4,sides:8});}
    else if(h==='tools'){const t=(i+(r()*5|0))%5,wm=wd(k,'#8a6a44');
      if(t===0){k.box('grip',wm,[x,y-.14,.065],[.075,.13,.028]);k.face('saw',fe,[[x-.03,y-.14,.066],[x+.035,y-.14,.066],[x+.012,y-.6,.066],[x-.012,y-.6,.066]]);}
      else if(t===1){stick(k,'haft',wm,[x,y+.02,.065],[x,y-.34,.065],.017,.015);k.box('head',fe,[x,y-.4,.065],[.13,.065,.055]);}
      else if(t===2){for(const e of[-1,1])k.tube('tongs',fe,[[x+e*.012,y+.01,.065],[x+e*.035,y-.3,.065],[x-e*.012,y-.42,.065],[x+e*.016,y-.52,.065]],.009,{sides:5});}
      else if(t===3){stick(k,'haft',wm,[x,y+.02,.065],[x,y-.48,.065],.017,.019);k.face('axe',fe,[[x,y-.37,.068],[x+.12,y-.34,.068],[x+.12,y-.52,.068],[x,y-.46,.068]]);k.box('eye',fe,[x,y-.47,.066],[.045,.1,.04]);}
      else k.tube('coil',cloth(k,'#a89468'),Array.from({length:15},(_,j)=>{const a=j/14*TAU*2;return [x+Math.sin(a)*.09,y-.11+Math.cos(a)*.11,.06+j*.002];}),.011,{sides:5});}
    else if(h==='herbs'){const c=k.mat(r.of(['#6f7a48','#7d6c86','#8c7c48','#5f6b46','#9a8656','#8a5a48']),'leaf',TEX.rough({size:.035,much:.4,seed:r()*9})),len=r.in(.26,.42),ph=r()*9;
      stick(k,'string',cloth(k,'#b3a179'),[x,y,.07],[x,y-.09,.075],.005,.005,4);
      k.sheet('bunch',c,6,10,(s,t)=>{const a=t*TAU,w=(.014+.08*Math.sin(Math.PI*Math.min(.93,s*.85)))*(1+.55*(noise(t*11+ph,s*5)-.5));return [x+Math.sin(a)*w,y-.08-s*len-(s>.99?.02:0),.082+Math.cos(a)*w*.6];},{closed:true});
      for(let j=0;j<6;j++){const a=r.in(-1,1);k.beam('sprig',c,[x+a*.04,y-.08-len*r.in(.55,.8),.09],[x+a*.1,y-.08-len-r.in(0,.08),.1],.018,.006);}}
    else if(h==='onions'){const garlic=r.is(.4),c=k.mat(garlic?'#d3c6a8':r.of(['#a86a36','#b58a4a','#8e4a3e']),'leather',TEX.rough({size:.02,much:.14})),straw=cloth(k,'#b39a5c'),len=r.in(.34,.55),R=garlic?.033:.045;
      k.tube('braid',straw,[[x,y,.07],[x+r.in(-.02,.02),y-len*.5,.072],[x,y-len,.07]],.011,{sides:5});
      for(let j=0,q=.1;q<len;j++,q+=R*1.15){const a=j*2.4;k.ball('bulb',c,[x+Math.sin(a)*R*.9,y-q,.085+Math.cos(a)*R*.35],[R,R*.95,R],{rows:3,sides:6,bump:v=>1+Math.max(0,v[1])*v[1]*v[1]*.35});}}
    else{const copper=k.mat(r.of(['#9a6a48','#54565c','#8a5a40']),'metal'),R=r.in(.09,.14),deep=r.in(.03,.07),len=r.in(.15,.24);
      k.beam('handle',fe,[x,y+.004,.072],[x,y-len,.068],.026,.012,{up:[0,0,1]});
      k.at([x,y-len-R*.94,.04],[90,0,0],()=>k.lathe('pan',copper,[0,0,0],[[0,0],[R*.85,0],[R,deep],[R*.93,deep],[R*.8,.012],[0,.012]],{sides:16}));}}});

wallThing('wallCloth','Wall cloth',{long:['Width',1.2,.7,1.8,.05],tall:['Drop',1,.6,1.3,.05]},{weave:pick('Weave','bands','bands','checks','waves')},(k,d,r)=>{const L=d.long,T=d.tall,top=2.04,a=r.of(['#7a3f38','#3f5570','#6a5a34','#4f5f48','#63465a']),b=cloth(k,r.of(['#c4ad7c','#b48a4e','#9a5a44'])),edge=cloth(k,'#45372c'),seed=r()*9,
    m=k.mat(a,'cloth',(u,w,q)=>{if(Math.min(u,L-u)<.06||w<.07||T-w<.07)q.m=edge;else if(d.weave==='bands'){const s=((w/.29)+seed)%1;if(s<.16||s>.3&&s<.36)q.m=b;}else if(d.weave==='checks'){if((Math.floor(u/.14)+Math.floor(w/.14))%3===0)q.m=b;}else if(((w+Math.abs((u/.16)%1-.5)*.16)/.2)%1<.3)q.m=b;q.l+=(noise(u*22,w*22)-.5)*.14*seenAt(.03,q.px)+(noise(u*3+seed,w*3)-.5)*.1;});
  k.tube('rod',wd(k,'#54392a'),[[-L/2-.07,top,.045],[L/2+.07,top,.045]],.018,{sides:7});for(const s of[-1,1]){k.ball('knob',iron(k),[s*(L/2+.085),top,.045],.028,{rows:4,sides:7});k.box('bracket',iron(k),[s*(L/2+.03),top-.012,.022],[.018,.024,.045]);}
  const at=(s,t)=>[(t-.5)*L,top-.012-s*T+(s>.98?Math.sin(t*14+seed)*.01:0),.038+.014*Math.sin(t*L*19+seed)*Math.min(1,s*3)+.008];
  k.sheet('hanging',m,6,14,at,{uv:(s,t)=>[t*L,s*T],out:[0,0,1]});for(let i=0;i<=18;i++){const p=at(1,i/18);k.beam('tassel',b,p,[p[0]+r.in(-.01,.01),p[1]-r.in(.05,.08),p[2]],.012,.008);}});

wallThing('highShelf','High shelf',{long:['Length',.9,.5,1.5,.05],high:['Height',1.72,1.4,2,.02]},{},(k,d,r)=>{const m=oak(k,r),dk=wd(k,'#54392a'),L=d.long,y=d.high;
  planks(k,'board',m,[0,y,.115],[L,.035,.21],2,r,{jit:.008});for(const s of[-1,1]){const x=s*(L/2-.09);k.box('cleat',dk,[x,y-.2,.02],[.04,.2,.035]);k.beam('stay',dk,[x,y-.17,.03],[x,y-.008,.18],.032,.032);}
  for(let x=-L/2+.1;x<L/2-.07;x+=r.in(.17,.25)){const p=[x,y+.02,r.in(.09,.13)],t=r()*5|0;
    if(t===0)goodsOn(k,'bottle',p,r()*360,r);else if(t===1&&x>-L/2+.15){goodsOn(k,'mug',p,r.in(-40,40),r);}else{const R=r.in(.045,.075),h=r.in(.09,.2);k.lathe('crock',k.mat(r.of(['#9a6a46','#7c6a52','#5f6a5a','#b39a74','#53677a']),'stone'),p,[[0,0],[R*.75,0],[R,h*.42],[R*.9,h*.8],[R*.6,h*.9],[R*.72,h],[0,h*1.02]],{sides:8});}}});
})();
