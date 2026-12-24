'use strict';(()=>{
// ---------------------------------------------------------------- houses: the outside and the shell of the inside, all read from housePlan(d)
// Each side is built in its own frame: x left to right for who looks at it from outside, z = 0 the outer face of the wall, +z outward.
const TURN={front:0,back:180,left:-90,right:90};
// colours come as '#rrggbb' or as [r,g,b]
const hex=c=>typeof c==='string'?rgb(c):c,tone=(c,k)=>hex(c).map(x=>clamp(x*k,0,255));
const LIME=['#d8c8a4','#c9a466','#c4ab9b','#a9b097','#dcd8cc','#b98a68','#b9b3a6'],STONE=['#9a9184','#a39a86','#8d8a84','#a89880'],LOGS=['#8a6a48','#76593d','#93775a'],BRICK=['#a4604a','#955744','#ad7458'],
  BEAMS=['#5a4a3a','#4b4239','#66533f','#544a3f','#6b5b48'],PAINT=['#5f7760','#8a574a','#56687c','#96803f','#6d5a6e','#47696a','#8d8570','#7c4a3c','#3f5a50'],BLOOM=['#b8574f','#d2a24c','#b77f9a','#d8cfc0','#8b7bb0'];
// What the house is made of, and how well it is kept.
function materials(k,d,P,rnd){const rich=P.rich,wear=P.wear,dirty=c=>hex(c).map((x,i)=>mix(x,[122,110,92][i],wear*.28*(1-rich*.5))),beam=dirty(rnd.of(BEAMS)),stoneC=rnd.of(STONE),M={};
  M.beam=k.mat(beam,'wood',TEX.wood());M.beam2=k.mat(tone(beam,1.05),'wood',TEX.wood({seed:3}));M.carve=k.mat(tone(beam,1.55),'wood',TEX.wood());
  M.stone=k.mat(dirty(stoneC),'stone',TEX.stone({long:.46,high:.24,gap:.024,ragged:.6,uneven:.2}));M.cut=k.mat(tone(stoneC,1.14),'stone',TEX.rough({size:.12,much:.12}));M.foot=k.mat(tone(stoneC,.82),'stone',TEX.stone({long:.34,high:.2,gap:.026,ragged:.8,uneven:.22}));
  // the stones of a wall in three tones, the joints deep and dark
  M.tones=[.84,1,1.15].map(f=>k.mat(dirty(tone(stoneC,f)),'stone',TEX.rough({size:.07,much:.14})));const joint=k.mat(dirty(tone(stoneC,.56)),'stone');k.mats[M.stone].tex=courses(M.tones,joint);
  M.brickShow=k.mat(dirty(rnd.of(BRICK)),'stone',TEX.stone({long:.25,high:.09,gap:.01,ragged:.15,uneven:.11}));const clay=rnd.of(BRICK);M.mortar=k.mat(tone(clay,1.16),'stone');
  const lime=dirty(rnd.of(LIME)),spot=rnd()*50;
  // old plaster falls off and shows the brick behind it
  const fallen=(u,w,q)=>{if(wear>.45&&noise(u*1.3+spot,w*1.7)+noise(u*5+spot,w*5)*.22>1.2-wear*.35*(1-rich*.6))q.m=M.brickShow;};
  const plain=both(TEX.plaster({stains:.5+wear*1.6,seed:spot}),fallen);M.lime=k.mat(lime,'plaster',plain);
  M.wall=d.walls==='stone'?M.stone:d.walls==='brick'?k.mat(dirty(clay),'stone',TEX.stone({long:.27,high:.095,gap:.01,ragged:.12,uneven:.11,seed:spot,joint:M.mortar})):d.walls==='log'?k.mat('#a2937a','plaster',TEX.rough({size:.05})):M.lime;
  M.log=[0,1,2].map(i=>k.mat(dirty(tone(rnd.of(LOGS),.9+i*.09)),'wood',TEX.wood({grain:1.5,seed:i*5})));M.ends=k.mat('#b39268','wood',(u,w,q)=>{q.l+=(noise(u*30,w*30)-.5)*.2;});
  M.inside=k.mat(d.walls==='log'?tone('#9a7a55',.95+rich*.15):d.walls==='stone'&&rich<.4?tone(stoneC,1.1):tone('#cfc2a6',.92+rich*.12),d.walls==='log'?'wood':'plaster',d.walls==='log'?TEX.wood({board:.24}):d.walls==='stone'&&rich<.4?TEX.stone():TEX.plaster({seed:4}));
  M.boards=k.mat(dirty(rich>.6?'#8d6842':'#8a7253'),'wood',TEX.wood({board:.22,long:2.4,gap:.02,uneven:.17}));M.ceil=k.mat(tone(beam,1.5),'wood',TEX.wood({board:.18}));
  M.earth=k.mat('#7d6a52','earth',TEX.rough({size:.18,much:.18}));M.flags=k.mat(tone(stoneC,.9),'stone',TEX.stone({long:.55,high:.42,gap:.04,ragged:.7,uneven:.24}));
  M.plank=['#8a7253','#75603f','#9b8262','#826646'].map((c,i)=>k.mat(dirty(tone(c,.9+rich*.2)),'wood',TEX.wood({grain:1.4,seed:i*11})));
  M.slabs=[.82,.96,1.08].map(f=>k.mat(tone(stoneC,f),'stone',TEX.rough({size:.16,much:.18})));M.under=k.mat('#3b3129','earth');
  M.snow=k.mat('#bcc6d0','plaster',TEX.rough({size:.35,much:.07}));
  M.iron=k.mat('#46423f','metal');M.dark=k.mat('#3a302a','wood');
  const coat=rnd.of(PAINT),painted=rich>.55||rich>.25&&rnd.is(.55);M.painted=painted;M.door=[0,1,2].map(i=>k.mat(dirty(tone(painted?coat:'#7c5c3e',.92+i*.08)),'wood',TEX.wood({grain:painted?.5:1.3,seed:i*9})));
  const shut=rich>.35&&rnd.is(.75)?rnd.of(PAINT):'#80664a';M.shutter=[0,1].map(i=>k.mat(dirty(tone(shut,.95+i*.1)),'wood',TEX.wood({grain:.8,seed:i*4})));
  M.frame=k.mat(rich>.55?dirty('#c9bda2'):tone(beam,1.15),'wood',TEX.wood({grain:.6}));
  // panes: the warm ones are lit at night, the others dark
  M.lead=k.mat('#4f4c48','metal');const came=diamond=>(u,w,q)=>{const s=diamond?.15:.17,a=diamond?(u+w)/s:u/s,b=diamond?(u-w)/s:w/s,fa=Math.abs(a-Math.round(a))*s,fb=Math.abs(b-Math.round(b))*s;if(Math.min(fa,fb)<Math.max(.008,q.px*.35))q.m=M.lead;else q.l+=(hash(Math.floor(a)*7.1+Math.floor(b)*3.3)-.5)*.22;};
  const lattice=came(rich<.55);M.lit=k.mat('#b79256','glass',lattice,{glow:.88});M.unlit=k.mat('#6d7674','glass',lattice);
  M.leaf=k.mat('#657444','leaf',TEX.rough({size:.04,much:.25}));M.bloom=k.mat(rnd.of(BLOOM),'cloth');M.cloth=k.mat(dirty(rnd.of(['#a0503f','#5d7287','#99803f','#6f7f55'])),'cloth',TEX.cloth({stripe:.22,to:null}));
  // the smithy's smoke has blackened what is round its door
  if(d.trade==='smith'){const D=P.sides.front[0].holes.find(h=>h.what==='door'),cx=(D.x0+D.x1)/2,cy=D.y1+.15,cz=P.d/2;for(const i of[M.wall,M.lime,M.stone,M.cut,M.beam,M.beam2,...M.log]){const m=k.mats[i],was=m.tex;if(m.sooted)continue;m.sooted=true;m.tex=(u,w,q)=>{was?.(u,w,q);const near=1-Math.hypot((q.x-cx)*.42,(q.y-cy)*.55,(q.z-cz)*.8);if(near>0)q.l-=Math.min(.42,near*(.5+.9*noise(q.x*2.5,q.y*2.5))*.8);};}}
  return M;}
// Stone courses: row r, stone n runs between two uneven joints (the drawing and the standing stones share them).
const COURSE=.25,STONE_LONG=.44;
const stoneSpan=(r,n)=>[0,1].map(i=>(n+i+(r&1)*.5+(hash((n+i)*7.3+r*13.1)-.5)*.55)*STONE_LONG);
function courses(tones,joint){return (u,w,q)=>{const r=Math.floor(w/COURSE);let n=Math.floor(u/STONE_LONG-(r&1)*.5),[a,b]=stoneSpan(r,n);if(u<a)[a,b]=stoneSpan(r,--n);else if(u>=b)[a,b]=stoneSpan(r,++n);
  const low=w-r*COURSE,edge=Math.min(u-a,b-u,low,COURSE-low),gap=.017+.008*noise(u*11,w*11);
  if(edge<Math.max(gap,q.px*.55)){q.m=joint;return;}const h=hash(n*12.9+r*78.2);q.m=tones[h*3|0];q.l+=(low>COURSE-.065?.1:low<.075?-.1:0)+(noise(u*9,w*9)-.5)*.16*seenAt(.1,q.px);};}
// ---------------------------------------------------------------- small helpers of one side
const slab=(k,name,mat,x0,x1,y0,y1,z0,z1,o)=>k.box(name,mat,[(x0+x1)/2,y0,(z0+z1)/2],[x1-x0,y1-y0,z1-z0],o);
// A timber laid on the face: from (x0,y0) to (x1,y1), its outer side at z.
const timber=(k,name,mat,x0,y0,x1,y1,wide,z,deep=.09,over=0)=>k.beam(name,mat,[x0,y0,z-deep/2],[x1,y1,z-deep/2],wide,deep,{up:[0,0,1],over});
const inFrame=(k,s,dist,fn)=>k.at(app(ry(TURN[s]*RAD),[0,0,dist]),TURN[s],fn);
// The parts of [a,b] that no hole of the list takes at the height band y0..y1.
function clear(a,b,y0,y1,holes,pad=0){let out=[[a,b]];for(const h of holes){if(y1<h.y0-pad||y0>h.y1+pad)continue;out=out.flatMap(([p,q])=>[[p,Math.min(q,h.x0-pad)],[Math.max(p,h.x1+pad),q]].filter(([m,n])=>n-m>.05));}return out;}
// A soft heap of snow on a ledge.
const heap=(k,c,x,y,z,rx,high,rz)=>k.ball('snow heap',c.M.snow,[x,y-.006,z],[rx,high,rz],{rows:2,sides:8,to:.5,bump:v=>.82+.36*noise(v[0]*2.5+x*7,v[2]*2.5+z*5)});
// Boards of unlike width and tone, or flags, laid piece by piece over a dark bed.
function floorBoards(k,M,rnd,x,z,y,flags){slab(k,'floor bed',M.under,-x-.02,x+.02,y-.06,y-.018,-z-.02,z+.02);
  for(let a=-z;a<z-.02;){const w=Math.min(z-a,flags?rnd.in(.42,.66):rnd.in(.16,.34));let from=-x;while(from<x-.02){const l=Math.min(x-from,flags?rnd.in(.4,.85):rnd.in(1.6,4.2)),m=flags?M.slabs[rnd()*3|0]:M.plank[rnd()*4|0],g=flags?.014:.006;
      const x0=from+g*.7,x1=from+l-g*.7,h=y-rnd()*.004,o=rnd()*9;k.face(flags?'flag':'floor board',m,[[x0,h,a+w],[x1,h,a+w],[x1,h,a+g],[x0,h,a+g]],[[o,a+w],[o+x1-x0,a+w],[o+x1-x0,a+g],[o,a+g]]);from+=l;}a+=w;}}
// A climbing plant: stems up the wall, leaves by the season.
function climber(k,c,x,top){const {M,rnd,holes,proud,y0,season}=c,z=proud+.055,open=(u,v)=>holes.some(h=>u>h.x0-.12&&u<h.x1+.12&&v>h.y0-.15&&v<h.y1+.15);
  const green=season==='autumn'?['#a4502f','#b98a3c','#7d6a35']:season==='spring'?['#7f9450','#6d8446','#c59aa0']:['#56703c','#687f42','#4a6038'],mats=green.map(g=>k.mat(g,'leaf')),stem=k.mat('#5b4a38','wood');
  for(let s=0;s<4;s++){const pts=[[x+(s-1.5)*.09,0,z]];let u=pts[0][0];const lean=(s-1.5)*.17;for(let v=.3;v<top*(1-.16*Math.abs(s-1));v+=.28){const to=u+lean*.5+rnd.in(-.13,.13);if(open(to,v))break;u=to;pts.push([u,v,z-.02+rnd()*.02]);}
    if(pts.length<3)continue;k.tube('stem',stem,pts,pts.map((p,i)=>.024*(1-i/pts.length*.75)),{sides:4,cap:false});
    for(const [u0,v0] of pts.slice(1)){const m=season==='winter'?0:c.walls==='log'?8:12;for(let i=0;i<m;i++){const a=u0+rnd.in(-.24,.24),b=v0+rnd.in(-.2,.2),r=.045+rnd()*.035,g=rnd()*TAU,q=Math.cos(g)*r,w=Math.sin(g)*r,d=z+rnd()*.07;if(open(a,b)||b<.06)continue;
        k.face('ivy leaf',mats[rnd()*3|0],[[a+q,b+w,d],[a-w*.7,b+q*.7,d+.02],[a-q,b-w,d+.005],[a+w*.7,b-q*.7,d-.012]]);}}}}
// What hangs or stands by a wall: a rain butt, herbs drying, a coil of rope, a bucket on a hook.
function byWall(k,c,x,what){const {M,rnd,proud,y0}=c,z=proud;
  if(what==='butt'){const cz=z+.33,wood=M.plank[1];slab(k,'butt stone',M.foot,x-.24,x+.24,0,.09,cz-.24,cz+.24);k.lathe('butt',wood,[x,.085,cz],[[0,0],[.22,0],[.27,.3],[.25,.68],[.225,.68],[.22,.62],[0,.62]],{sides:11});for(const y of[.14,.56])k.lathe('hoop',M.iron,[x,.085+y,cz],[[.256+(y<.3?0:.003),0],[.268+(y<.3?0:-.002),.035]],{sides:11});if(c.season==='winter')heap(k,c,x,.71,cz,.19,.06,.19);return;}
  const y=Math.max(y0+1.6,1.75);k.beam('hook',M.iron,[x,y,z-.02],[x,y,z+.12],.025,.025);
  if(what==='herbs'){const m=k.mat(rnd.of(['#7c7f4e','#8b7a4c','#6f7a58']),'leaf',TEX.rough({size:.03,much:.3}));for(const d of[-.09,0,.09]){k.tube('twine',M.dark,[[x,y,z+.09],[x+d,y-.16,z+.09]],.007,{sides:3,cap:false});k.lathe('bunch',m,[x+d,y-.42-Math.abs(d),z+.09],[[0,0],[.06,.04],[.045,.18],[.012,.27],[0,.27]],{sides:7});}}
  else if(what==='rope'){const m=k.mat('#a08a62','cloth');for(let r=0;r<3;r++){const ring=[];for(let i=0;i<=12;i++){const g=i/12*TAU;ring.push([x+Math.sin(g)*(.14+r*.012),y-.17+Math.cos(g)*.18,z+.035+r*.024]);}k.tube('rope',m,ring,.016,{sides:4,cap:false});}}
  else{k.tube('bail',M.iron,[[x-.12,y-.24,z+.1],[x,y,z+.1],[x+.12,y-.24,z+.1]],.009,{sides:4,cap:false});k.lathe('bucket',M.plank[2],[x,y-.48,z+.13],[[0,0],[.1,0],[.13,.25],[.11,.25],[0,.22]],{sides:10});}}
// ---------------------------------------------------------------- the faces of the walls
function framing(k,c){const {L,y0,y1,holes,M,rnd,wob,style}=c,w=.15-.02*c.rich,j=()=>(rnd()-.5)*wob,x0=-L/2+w/2,x1=L/2-w/2,gap=[1.45,1.6,.74,1.35,1.15][style];
  // posts: the corners, beside every opening, and between them where the span is long
  let marks=[x0,x1,...holes.flatMap(h=>[h.x0-.1,h.x1+.1])].sort((a,b)=>a-b);const posts=[marks[0]];for(let i=1;i<marks.length;i++){const a=marks[i-1],b=marks[i],inHole=holes.some(h=>(a+b)/2>h.x0&&(a+b)/2<h.x1),n=inHole?1:Math.max(1,Math.round((b-a)/gap));for(let q=1;q<=n;q++)if(q===n||!inHole)posts.push(a+(b-a)*q/n);}
  const P=posts.filter((x,i)=>!i||x-posts[i-1]>w*.8);
  for(const x of P)if(!holes.some(h=>x>h.x0-.02&&x<h.x1+.02))timber(k,'post',M.beam,x+j(),y0+.009,x+j(),y1-.009,w*(.85+rnd()*.3),.043);
  const H=y1-y0,rail=y0+H*c.railAt,upper=y0+H*.74,rails=[[y0+.078,.14,.053],[y1-.078,.14,.053],[rail,.11,.033]];if(style===3)rails.push([upper,.1,.033]); // levels: braces .017 and .025, inner rails .033, posts .043, sill and plate .053
  for(const [y,wide,z] of rails)for(const [a,b] of clear(-L/2,L/2,y-wide/2,y+wide/2,holes,.0))timber(k,'rail',M.beam,a,y+j()*.7,b,y+j()*.7,wide,z);
  const free=(a,b)=>!holes.some(h=>a<h.x1-.05&&b>h.x0+.05&&y0<h.y1&&y1>h.y0),brace=(ax,ay,bx,by,z=.017)=>timber(k,'brace',M.beam2,ax+j(),ay,bx+j(),by,.1,z);
  for(let i=0;i+1<P.length;i++){const a=P[i],b=P[i+1],wide=b-a;if(wide<.45)continue;const first=i===0,last=i===P.length-2,end=first||last,mid=(a+b)/2,[p,q]=(first||!last&&mid<0)?[a,b]:[b,a];
    if(free(a,b)){
      if(style===0){if(end)brace(p,y0+.1,q,y1-.1);else if(rnd.is(.35+c.rich*.3))brace(p,rail,q,y1-.1);}
      else if(style===1){if(end){brace(p,rail-.5,q,rail);brace(p,y1-.55,q,y1-.1);brace(p,rail+.5,q,rail,.025);}else{brace(a,y0+.1,b,rail);brace(b,y0+.1,a,rail,.025);}}
      else if(style===2){if(end)brace(p,y1-.1,q,y0+.1);}
      else if(style===3){if(end)brace(p,y0+.1,q,upper);else brace(i&1?a:b,upper,i&1?b:a,y1-.1);}
      else{brace(p,y0+.1,q,rail);brace(p,y1-.1,q,rail,.025);}}
    else{const h=holes.find(h=>a<h.x1-.05&&b>h.x0+.05&&h.what==='window');if(h&&h.y0-y0>.55){if(style===1){brace(a,y0+.1,b,h.y0-.06);brace(b,y0+.1,a,h.y0-.06,.025);}else if(style===3)brace(mid,y0+.1,mid,h.y0-.02);else if(style===4){brace(a,y0+.1,mid,h.y0-.06);brace(b,y0+.1,mid,h.y0-.06,.025);}else if(style===0&&c.rich>.5)brace(p,y0+.1,q,h.y0-.06);}}}}
// Logs lie on one another and cross at the corners.
function logs(k,c){const {L,y0,y1,holes,M,rnd,odd}=c,r=c.many?.158:.146,step=r*1.86;let i=0;
  for(let y=y0+r*(odd?1.9:1);y<y1-r*.4;y+=step,i++){const over=.17+rnd()*.1,a=-L/2-over,b=L/2+(.17+rnd()*.1),m=M.log[rnd()*3|0],rad=r*(.93+rnd()*.13),sag=(rnd()-.5)*.025;
    for(const [p,q] of clear(a,b,y-r*.7,y+r*.7,holes,.05)){const n=Math.max(2,Math.ceil((q-p)/(c.many?4:3.4))),pts=[];for(let s=0;s<=n;s++){const x=mix(p,q,s/n);pts.push([x,y+sag*Math.sin(s/n*Math.PI)+(s&&s<n?(rnd()-.5)*.012:0),-.045]);}k.tube('log',m,pts,rad,{sides:5,cap:false});
      for(const [e,dir] of[[p,-1],[q,1]]){const ring=[];for(let s=0;s<5;s++){const g=dir*s/5*TAU;ring.push([e,y+Math.sin(g)*rad,-.045+Math.cos(g)*rad]);}k.face('log end',M.ends,ring);}}}}
function quoins(k,c){const {L,y0,y1,M,rnd,side}=c,long=side==='front'||side==='back';
  for(let y=y0,i=0;y<y1-.1;i++){const h=Math.min(y1-y,.24+rnd()*.08),E=long?.048:.058;for(const s of[-1,1]){const l=((i&1)===(long?0:1)?.52:.3)+rnd()*.07;slab(k,'quoin',M.cut,s<0?-L/2-E:L/2-l,s<0?-L/2+l:L/2+E,y+.012,y+h-.012,-.12,(long?.032:.018)+rnd()*.008);}y+=h;}
  // single stones of the courses stand out from the face
  for(let r=Math.ceil(y0/COURSE);(r+1)*COURSE<y1-.02;r++)for(let n=Math.floor(-L/2/STONE_LONG);n*STONE_LONG<L/2;n++){if(!rnd.is(.16))continue;const [a,b]=stoneSpan(r,n),p=a+.016,q=b-.016,e=r*COURSE+.016,f=(r+1)*COURSE-.016,z=.01+rnd()*.012;
    if(p<-L/2+.6||q>L/2-.6||c.holes.some(h=>p<h.x1+.18&&q>h.x0-.18&&e<h.y1+.24&&f>h.y0-.14))continue;const m=M.tones[rnd()*3|0];
    k.face('proud stone',m,[[p,e,z],[q,e,z],[q,f,z],[p,f,z]],[[p,e],[q,e],[q,f],[p,f]]);
    for(const [u,v,s,t] of[[p,f,q,f],[q,e,p,e],[p,e,p,f],[q,f,q,e]])k.face('proud stone',m,[[u,v,0],[s,t,0],[s,t,z],[u,v,z]]);}}
// ---------------------------------------------------------------- openings
function shutterLeaf(k,c,x,y0,y1,wide,dir,angle){const {M,rnd}=c,z=c.proud+.045;
  // hinge at x; dir +1: the leaf swings from over the opening to the right of the hinge
  k.at([x,y0,z],[0,0,0],()=>k.at([0,0,0],dir>0?-angle:180+angle,()=>{const h=y1-y0,m=M.shutter[rnd()*2|0],n=c.many?1:c.walls==='log'?2:3;for(let i=0;i<n;i++)slab(k,'shutter',m,.008+i*wide/n,(i+1)*wide/n-.002,0,h-rnd()*.015,-.018,.018);
    // (on a house with very many windows only the upper bar)
    for(const y of c.many?[h*.78]:[h*.16,h*.78])slab(k,'shutter bar',M.dark,.02,wide-.03,y,y+.08,-.032,.032);}));}
function windowAt(k,c,h){const {M,rnd,rich,proud,L}=c,{x0,x1,y0,y1}=h,w=x1-x0,H=y1-y0,shop=h.kind==='shop',z=proud+.022,lit=rnd.is(.72),tilt=(rnd()-.5)*.025*(1-rich);
  if(!shop){k.face('glass',lit?M.lit:M.unlit,[[x0,y0,-.11],[x1,y0,-.11],[x1,y1,-.11],[x0,y1,-.11]],[[0,0],[w,0],[w,H],[0,H]]);
    // the casement: a border, a post in the middle and a bar
    if(c.many){for(const [a,b,e,f,g] of[[x0-.008,x0+.045,y0,y1,-.08],[x1-.045,x1+.008,y0,y1,-.08],[x0,x1,y0-.008,y0+.045,-.072],[x0,x1,y1-.045,y1+.008,-.072]])k.face('casement',M.frame,[[a,e,g],[b,e,g],[b,f,g],[a,f,g]]);}
    else{for(const x of[x0+.018,x1-.018])timber(k,'casement',M.frame,x,y0-.016,x,y1+.016,.05,-.072,.05);for(const y of[y0+.018,y1-.018])timber(k,'casement',M.frame,x0-.008,y,x1+.008,y,.05,-.08,.05);}
    timber(k,'mullion',M.frame,(x0+x1)/2,y0-.009,(x0+x1)/2,y1+.009,.06,-.055,.06);timber(k,'mullion',M.frame,x0,y0+H*.62,x1,y0+H*.62,.04,-.066,.04);}
  const stoneish=c.walls==='stone'||c.walls==='brick';
  // jambs, lintel and sill
  for(const x of[x0-.04,x1+.04])timber(k,'jamb',stoneish?M.beam2:M.beam,x,y0-.02,x,y1+.02,.085,z,z+.1);
  if(c.walls==='stone'){slab(k,'lintel',M.cut,x0-.16,x1+.16,y1,y1+.2,-.1,z+.014);}
  else if(c.walls==='brick'){const n=Math.round((w+.2)/.095);for(let i=0;i<n;i++){const x=x0-.1+(i+.5)*(w+.2)/n,a=(x-(x0+x1)/2)*.22;const f=z+(i&1?.012:.004),l=.037;k.face('arch',M.brickShow,[[x-a*.3-l,y1+.005,f],[x-a*.3+l,y1+.005,f],[x+a*.3+l,y1+.24,f],[x+a*.3-l,y1+.24,f]]);}}
  else timber(k,'lintel',M.beam2,x0-.12,y1+.055+tilt,x1+.12,y1+.055-tilt,.13,z+.014,.14);
  slab(k,'sill',stoneish?M.cut:M.beam2,x0-.11,x1+.11,y0-.09,y0+.004,-.1,proud+.11);
  if(c.season==='winter')heap(k,c,(x0+x1)/2,y0+.004,proud+.035,w*.56,.07,.085);
  if(shop)return shopAt(k,c,h);
  // inside: a deep sill board, a lintel and boards down the sides, the casement's cross
  const b=-c.wall;slab(k,'inner sill',M.boards,x0-.09,x1+.09,y0-.055,y0+.003,b-.11,-.12);
  if((c.many||c.walls==='log')&&!c.ground)return dress(k,c,h);
  timber(k,'inner lintel',M.beam,x0-.13,y1+.065,x1+.13,y1+.065,.13,b+.004,.035);for(const x of[x0-.035,x1+.035])timber(k,'inner jamb',M.beam,x,y0,x,y1,.07,b-.002,.025);
  timber(k,'inner bar',M.frame,(x0+x1)/2,y0-.009,(x0+x1)/2,y1+.009,.045,-.118,.035);
  dress(k,c,h);}
// Outside a window: shutters, where there is room beside it, and a flower box.
function dress(k,c,h){const {M,rnd,rich,proud,L}=c,{x0,x1,y0,y1}=h,w=x1-x0;
  // shutters, where there is room beside the window
  const sw=w/2+.02,room=x0-sw-.05>-L/2&&x1+sw+.05<L/2&&c.holes.every(o=>o===h||o.x1<x0-sw-.1||o.x0>x1+sw+.1);
  if(c.storeyShut&&rich>.02){for(const [x,dir] of[[x0-.015,-1],[x1+.015,1]]){const half=rnd.is(.16+c.wear*.14);const a=room?(half?rnd.in(35,105):180-rnd()*(3+9*c.wear)):rnd.in(75,100);
      // hinged on the jamb: shut lies over the glass, 180 lies back on the wall
      shutterLeaf(k,c,x,y0,y1,sw,dir,180-a);}}
  if(c.season!=='winter'&&(c.ground&&rnd.is(rich*.55)&&c.side!=='back'||c.side==='front'&&!c.ground&&rnd.is(.25+rich*.4))){const zb=proud+.11;slab(k,'flower box',M.beam2,x0+.02,x1-.02,y0-.25,y0-.09,proud,zb+.08);
    for(let x=x0+.09;x<x1-.07;x+=c.many?.2:.13){k.ball('leaves',M.leaf,[x,y0-.06,zb+rnd()*.03],[.09,.08+rnd()*.04,.08],{rows:2,sides:5,bump:v=>.7+.6*noise(v[0]*4+x*9,v[1]*4)});if(rnd.is(c.season==='autumn'?.2:c.season==='spring'?.95:.7))k.ball('bloom',M.bloom,[x+rnd.in(-.04,.04),y0+.015+rnd()*.06,zb+.05],[.035,.03,.035],{rows:2,sides:4});}
    for(const x of[x0+.12,x1-.12])k.beam('bracket',M.iron,[x,y0-.36,proud],[x,y0-.25,zb+.03],.025,.025);}}
// The shop: a counter board let down on chains and a shutter propped above it.
function shopAt(k,c,h){const {M,rnd,proud,trade}=c,{x0,x1,y0,y1}=h,z=proud;
  k.face('glass',M.unlit,[[x0,y0,-.2],[x1,y0,-.2],[x1,y1,-.2],[x0,y1,-.2]],[[0,0],[x1-x0,0],[x1-x0,y1-y0],[0,y1-y0]]);k.lamp([(x0+x1)/2,y1-.25,-.04],{color:[1.1,.72,.36],reach:2.6,strength:.55});
  slab(k,'counter',M.boards,x0-.08,x1+.08,y0-.02,y0+.045,z-.05,z+.46);for(const x of[x0+.04,x1-.04])k.beam('strut',M.beam,[x,y0-.5,z-.01],[x,y0-.03,z+.36],.06,.07);
  k.at([(x0+x1)/2,y1+.02,z+.07],[-24,0,0],()=>{const w=x1-x0+.1,n=5;for(let i=0;i<n;i++)slab(k,'awning',M.shutter[i&1],-w/2+i*w/n+.004,-w/2+(i+1)*w/n-.004,-.015,.02,0,.55+(i&1)*.012);});
  for(const x of[x0+.03,x1-.03])k.beam('prop',M.beam2,[x,y0+.04,z+.34],[x,y1+.2,z+.5],.035,.035);
  for(let x=x0+.2;x<x1-.1;x+=.26){const m=k.mat(trade==='baker'?'#b98a52':rnd.of(['#9c8a63','#86603f','#7f8b84']),trade==='baker'?'leather':'cloth');
    if(trade==='baker')k.ball('loaf',m,[x,y0+.1,z+.2+rnd()*.1],[.11,.065,.09],{rows:4,sides:6});else if(rnd.is(.5))k.lathe('jar',m,[x,y0+.044,z+.2],[[.06,0],[.1,.08],[.05,.18],[.065,.22],[0,.22]],{sides:9});else slab(k,'bale',m,x-.1,x+.1,y0+.044,y0+.13+rnd()*.08,z+.08,z+.3);}}
function doorAt(k,c,h){const {M,rnd,rich,proud,trade,wear}=c,{x0,x1,y0,y1}=h,w=x1-x0,z=proud+.03,wide=h.kind==='wide';
  const stoneFrame=c.walls==='stone'||c.walls==='brick'&&rich>.5;
  for(const x of[x0-.065,x1+.065])if(stoneFrame){for(let y=y0,i=0;y<y1-.05;i++){const s=Math.min(y1-y,.3+rnd()*.12),o=(i&1)*.08;slab(k,'door stone',M.cut,x-.075-(x<x0?o:0),x+.075+(x>x1?o:0),y+.008,y+s-.008,-.1,z+.008);y+=s;}}else timber(k,'door post',M.beam,x,y0,x,y1,.14,z+.008,z+.12);
  timber(k,'door head',stoneFrame?M.cut:M.beam2,x0-.2,y1+.085,x1+.2,y1+.085,.19,z+.028,.17);
  if(rich>.6){slab(k,'hood',M.beam,x0-.22,x1+.22,y1+.2,y1+.27,-.02,z+.2);if(c.season==='winter')heap(k,c,(x0+x1)/2,y1+.27,proud+.1,w*.62,.1,.13);for(const x of[x0-.1,x1+.1])k.beam('hood brace',M.beam2,[x,y1-.15,proud],[x,y1+.2,z+.17],.06,.07);}
  // the leaves are things of their own (see doorParts); their draws are still taken here, so that the rest of the house stays as it was
  for(let i=wide?2:1,n=Math.max(3,Math.round((wide?w/2-.02:w-.024)/.2));i>0;i--)for(let q=0;q<n*3;q++)rnd();
  if(wide)rnd();else if(!(trade==='tavern'&&rnd.is(.4)))rnd();
  slab(k,'threshold',M.cut,x0-.02,x1+.02,y0-.06,y0+.018,-c.wall-.02,proud+.09);
  // steps down to the street
  const n=Math.max(1,Math.round(y0/.17));for(let i=0;i<n;i++){const top=y0-i*y0/n-.012,out=.3+i*.29,half=w/2+.18+i*.07+rnd()*.05;if(top<.04)break;slab(k,'step',i&1?M.foot:M.cut,(x0+x1)/2-half,(x0+x1)/2+half+rnd()*.06,0,top,proud,proud+out);if(c.season==='winter')for(const s of[-1,1])heap(k,c,(x0+x1)/2+s*(half-.13),top,proud+out-.15,.15,.07,.13);}}
// ---------------------------------------------------------------- signs: an iron arm and a shape, no words
function sign(k,c,x,y){const {M,rnd,trade,proud}=c,big=trade==='tavern'?1.3:1,z=proud+.6,w=.34*big,h=.3*big,cy=y-.14-h;
  k.beam('sign arm',M.iron,[x,y+.02,proud-.05],[x,y+.02,z+.05],.04,.045);k.beam('sign arm',M.iron,[x,y-.42,proud],[x,y,z-.2],.03,.03);k.beam('sign bar',M.iron,[x-w-.06,y,z],[x+w+.06,y,z],.035,.035);
  const curl=[];for(let i=0;i<=12;i++){const g=i/12*TAU*1.2,r=.11*(1-i/16);curl.push([x,y-.14+Math.cos(g)*r,proud+.16+Math.sin(g)*r]);}k.tube('curl',M.iron,curl,.012,{sides:4});
  for(const s of[-1,1])k.tube('chain',M.iron,[[x+s*w*.7,y,z],[x+s*w*.7,cy+h-.01,z]],.01,{sides:4});
  const board=k.mat(rnd.of(['#cdbb92','#6c4a34','#54665a','#86483c']),'wood',TEX.wood({grain:.5})),light=k.mat(c.signLight,'wood'),mark=(c2)=>k.mat(c2,'metal');
  k.at([x,cy,z],(rnd()-.5)*14,()=>{
    // the board: an eight-sided plank with a rim
    const pts=[[-w*.7,h],[w*.7,h],[w,h*.55],[w,-h*.55],[w*.7,-h],[-w*.7,-h],[-w,-h*.55],[-w,h*.55]];
    for(const q of[.028,-.028])k.face('sign',board,(q>0?pts:[...pts].reverse()).map(([a,b])=>[a,b,q]));
    for(let i=0;i<8;i++){const a=pts[i],b=pts[(i+1)%8];k.face('sign rim',M.beam,[[a[0],a[1],.028],[b[0],b[1],.028],[b[0],b[1],-.028],[a[0],a[1],-.028]]);k.beam('sign rim',M.beam,[a[0],a[1],0],[b[0],b[1],0],.04,.085,{up:[0,0,1]});}
    for(const f of[1,-1])k.at([0,0,0],f>0?0:180,()=>{const zf=.05,s=big;
      if(trade==='smith'){const m=mark('#454240');slab(k,'emblem',m,-.2,.14,.0,.09,.025,zf+.02);k.face('emblem',m,[[.14,.09,zf+.02],[.14,.02,zf+.02],[.27,.075,zf+.02]]);slab(k,'emblem',m,-.08,.04,-.1,0,.025,zf+.012);slab(k,'emblem',m,-.15,.11,-.17,-.1,.025,zf+.016);}
      else if(trade==='baker'){const loaf=k.mat('#c08f52','leather',TEX.rough({size:.05}));k.ball('emblem',loaf,[0,-.02,.04],[.23,.15,.055],{rows:6,sides:12});for(const a of[-.1,0,.1])k.beam('emblem',light,[a-.04,-.1,.092],[a+.04,.07,.092],.022,.012,{up:[0,0,1]});}
      else if(trade==='tailor'){const m=mark('#4a4846');for(const d of[-1,1]){k.beam('emblem',m,[-.11*d,-.01,zf-.005+d*.006],[.15*d,.2,zf-.005+d*.006],.035,.02,{up:[0,0,1]});const ring=[];for(let i=0;i<=8;i++){const g=i/8*TAU;ring.push([-.11*d+Math.sin(g)*.06-.035*d,-.09+Math.cos(g)*.06,zf]);}k.tube('emblem',m,ring,.017,{sides:4,cap:false});}k.box('emblem',light,[0,.065,zf+.01],[.03,.03,.02]);}
      else if(trade==='tavern'){const m=k.mat('#d0a152','metal');slab(k,'emblem',m,-.16,.1,-.2,.13,.025,zf+.03);for(const y2 of[-.14,.05])slab(k,'emblem',M.iron,-.17,.11,y2,y2+.035,.025,zf+.037);const ear=[];for(let i=0;i<=8;i++){const g=i/8*Math.PI;ear.push([.1+Math.sin(g)*.1,-.04+Math.cos(g)*.1,zf]);}k.tube('emblem',m,ear,.025,{sides:6});for(let i=0;i<4;i++)k.ball('emblem',light,[-.145+i*.078,.15+(i&1)*.035,zf],[.05,.045,.035],{rows:3,sides:5});}
      else{const sack=k.mat('#b59a6c','cloth',TEX.cloth());k.ball('emblem',sack,[0,-.07,.045],[.17,.15,.06],{rows:7,sides:12,bump:v=>1+(v[1]<-.6?-.18:0)});k.lathe('emblem',sack,[0,.05,.045],[[.06,0],[.04,.05],[.09,.13],[0,.12]],{sides:8});slab(k,'emblem',M.iron,-.065,.065,.07,.1,.03,.11);}});});}
function lantern(k,c,x,y){const {M,proud}=c,z=proud+.24,glow=k.mat('#e0b060','glow',null,{glow:1});
  k.beam('lamp arm',M.iron,[x,y+.3,proud-.04],[x,y+.3,z],.03,.035);k.beam('lamp arm',M.iron,[x,y+.1,proud],[x,y+.28,z-.08],.022,.022);k.tube('lamp chain',M.iron,[[x,y+.3,z],[x,y+.22,z]],.01,{sides:4});
  k.box('lamp glass',glow,[x,y-.06,z],[.13,.2,.13],{taper:1.2});for(const a of[-1,1])for(const b of[-1,1])k.beam('lamp frame',M.iron,[x+a*.066,y-.07,z+b*.066],[x+a*.082,y+.15,z+b*.082],.018,.018);
  k.box('lamp cap',M.iron,[x,y+.14,z],[.2,.1,.2],{taper:.25});k.box('lamp foot',M.iron,[x,y-.09,z],[.16,.035,.16]);k.lamp([x,y+.04,z+.16],{reach:5,strength:.9});}
// ---------------------------------------------------------------- the triangle of wall under the roof, at the two ends of the ridge
function gable(k,c,R){const {H,tan,foot}=R,{M,rnd,rich,wob,walls}=c,rise=tan*H,top=x=>foot+rise*(1-Math.abs(x)/H),j=()=>(rnd()-.5)*wob,boards=c.wear>.3&&rich<.35&&walls!=='stone'&&walls!=='brick';
  const tri=(z,m,name)=>k.face(name,m,[[-H,foot,z],[H,foot,z],[0,foot+rise,z]],[[-H,foot],[H,foot],[0,foot+rise]]);
  tri(0,walls==='log'?M.log[0]:M.wall,'gable');tri(-c.wall,M.inside,'gable back');
  if(boards){for(let x=-H+.02;x<H-.1;x+=.22){const a=x+.006,b=Math.min(H,x+.214),low=foot-.06-rnd()*.07;k.face('gable board',M.log[rnd()*3|0],[[a,low,.035],[b,low,.035],[b,top(b)-.02,.035],[a,top(a)-.02,.035]],[[low,0],[low,b-a],[top(b),b-a],[top(a),0]]);}timber(k,'gable rail',M.beam,-H,foot,H,foot,.13,.066);return;}
  if(walls==='timber'){const w=.13;timber(k,'rail',M.beam,-H,foot+.05,H,foot+.05,.14,.063);timber(k,'gable beam',M.beam,-H+.05,foot+.04,-.02,foot+rise-.06,w,.043);timber(k,'gable beam',M.beam,H-.05,foot+.04,.02,foot+rise-.06,w,.051);
    const collar=foot+rise*.52;timber(k,'collar',M.beam,-H*.48,collar+j(),H*.48,collar+j(),.12,.035);timber(k,'king post',M.beam,j(),foot,j(),foot+rise-.1,w,.025);
    for(const s of[-1,1]){const x=s*H*.48;timber(k,'post',M.beam,x+j(),foot,x+j(),top(x)-.05,w,.025);if(rich>.4||rnd.is(.5))timber(k,'brace',M.beam2,x,foot+.1,s*.06,collar-.06,.1,.017);}}
  else if(walls==='log'){const r=.12;for(let y=foot+r;y<foot+rise-.25;y+=r*1.86){const half=H*(1-(y+r*.5-foot)/rise);if(half<.15)break;k.tube('log',M.log[rnd()*3|0],[[-half,y,-.045],[half,y+j()*.3,-.045]],r*(.93+rnd()*.12),{sides:7});}}
  else{ // a coping under the roof and, on masonry, a round breathing hole
    for(const s of[-1,1])timber(k,'gable edge',walls==='plaster'?M.beam:M.cut,s*(H-.02),foot+.02,s*.02,foot+rise-.03,.13,.03+(s>0?.011:0));
    if(walls!=='plaster'||rich>.3){const y=foot+rise*.42;k.face('vent',M.dark,Array.from({length:10},(_,i)=>[Math.sin(-i/10*TAU)*.16,y+Math.cos(i/10*TAU)*.16,.012]));const ring=[];for(let i=0;i<=12;i++){const g=i/12*TAU;ring.push([Math.sin(g)*.19,y+Math.cos(g)*.19,.012]);}k.tube('vent ring',M.cut,ring,.045,{sides:5,cap:false});}}}
// ---------------------------------------------------------------- the house
function house(k,d,rnd){const P=housePlan(d),M=materials(k,d,P,rnd),{rich,wear,wall}=P,n=P.storeys.length,walls=d.walls,proud=walls==='log'?.075:walls==='timber'?.053:walls==='stone'?.03:0,
    base=P.storeys[0].y,many=Object.values(P.sides).flat().reduce((a,s)=>a+s.holes.length,0)>22,footed=walls!=='stone',wob=(.012+.07*wear)*(1-rich*.75),signLight=rnd.of(['#d8c9a2','#cfb37a']),season=P.season||'summer',style=rnd()*5|0,railAt=rnd.in(.36,.5),
    ivy=rnd.is(.2+wear*.2)?rnd.of(['front','left','right','back']):null,hung=rnd.of(['butt','herbs','rope','bucket',null]),hungOn=rnd.of(['left','right','front']);
  // ---- floors, ceilings and the beams that carry them
  P.storeys.forEach((S,i)=>{const o=P.out*i,x=P.w/2+o-wall,z=P.d/2+o-wall,last=i===n-1,above=S.y+S.h;
        k.tag(i?'upper':'',()=>{const earth=!i&&rich<.18;slab(k,'floor bed',earth?M.earth:M.under,-x-.03,x+.03,i?S.y-.2:0,earth?S.y:S.y-.062,-z-.03,z+.03);if(!earth)floorBoards(k,M,rnd,x,z,S.y,!i&&rich<.4);});
    k.tag(last?'roof':'upper',()=>{if(last)slab(k,'ceiling',M.ceil,-x-.02,x+.02,above,above+.05,-z-.02,z+.02);
      else k.face('ceiling',M.ceil,[[-x,above,-z],[x,above,-z],[x,above,z],[-x,above,z]]);
      const m=Math.max(2,Math.round(x*2/.95));for(let q=1;q<m;q++){const at=-x+q*2*x/m+(rnd()-.5)*wob;k.beam('joist',M.beam,[at,above-.07,-z-.03],[at,above-.07,z+.03],.11,.14);}
      k.beam('summer beam',M.beam2,[-x-.03,above-.21,.13],[x+.03,above-.21,.13],.17,.15);});});
  // ---- the stone foot
  if(footed)for(const s in TURN){const front=s==='front'||s==='back',L=front?P.w:P.d,dist=(front?P.d:P.w)/2,out=proud+.035,half=front?L/2+out:L/2-.12;
    inFrame(k,s,dist,()=>{const door=s==='front'?P.sides[s][0].holes.find(h=>h.what==='door'):null;slab(k,'footing',M.foot,-half,half,0,base-.02,-.12,out-(front?0:.008));
      // stones of the foot, one by one
      for(let x=-L/2;x<L/2-.1;){const l=Math.min(L/2-x,.24+rnd()*.36);if(!door||x+l<door.x0-.15||x>door.x1+.15){const high=Math.min(base-.033,.12+rnd()*.14+base*.3);slab(k,'foot stone',rnd.is(.6)?M.foot:M.stone,x+.012,x+l-.012,0,high,out-.06,out+.012+rnd()*.035);}x+=l;}});}
  // ---- walls, storey by storey, side by side
  P.storeys.forEach((S,i)=>{const o=P.out*i,last=i===n-1,y0=i?S.y:footed?base-.02:0,y1=last?P.roof.foot:S.y+S.h;
    for(const s in TURN){const front=s==='front'||s==='back',L=(front?P.w:P.d)+2*o,dist=(front?P.d:P.w)/2+o,holes=P.sides[s][i].holes,
        c={k,side:s,L,y0,y1,holes,M,rnd,rich,wear,wob,walls,wall,proud,many,season,style,railAt,trade:d.trade,signLight,storeyShut:walls!=='brick'||rich<.75,ground:!i,odd:!front};
      const tag=i?'upper':s==='front'?'front':'';
      k.tag(tag,()=>inFrame(k,s,dist,()=>{const inner=front?L/2:L/2-wall;
        const m=M.wall;
        k.wall('wall',m,-inner,inner,y0,y1,wall,holes,{mats:{back:M.inside,edge:walls==='stone'?M.stone:M.inside,end:m}});
        if(walls==='timber')framing(k,c);else if(walls==='log')logs(k,c);else if(walls==='stone')quoins(k,c);
        else if(walls==='plaster'){for(const x of[-L/2+.06,L/2-.06])timber(k,'corner board',M.beam2,x,y0+.009,x,y1-.009,.12,.022-(front?0:.01),.1);timber(k,'wall plate',M.beam,-L/2,y1-.069,L/2,y1-.069,.12,.033);}
        else{ // brick: pilasters at the corners and a dentil row under the eaves
          for(const a of[-1,1])slab(k,'pilaster',M.brickShow,a<0?-L/2-(front?.044:.012):L/2-.3,a<0?-L/2+.3:L/2+(front?.044:.012),y0,y1-.17,-.1,front?.03:.022);
          slab(k,'course',M.brickShow,-L/2,L/2,y1-.08,y1-.01,-.08,front?.055:.048);for(let x=-L/2+.05;x<L/2-.11;x+=.2){k.face('dentil',M.brickShow,[[x,y1-.17,.045],[x+.1,y1-.17,.045],[x+.1,y1-.08,.045],[x,y1-.08,.045]]);k.face('dentil',M.brickShow,[[x,y1-.17,0],[x+.1,y1-.17,0],[x+.1,y1-.17,.045],[x,y1-.17,.045]]);for(const e of[x,x+.1])k.face('dentil',M.brickShow,[[e,y1-.17,0],[e,y1-.17,.045],[e,y1-.08,.045],[e,y1-.08,0]]);}}
        for(const h of holes){if(h.what==='door')doorAt(k,c,h);else windowAt(k,c,h);}
        // a climber up one wall, something hung or stood by another; both keep to free wall
        const free=(a,b,lo,hi)=>a>-L/2+.12&&b<L/2-.12&&!holes.some(h=>a<h.x1+.1&&b>h.x0-.1&&lo<h.y1&&hi>h.y0);
        if(!i&&s===ivy){const at=[-L/2+.5,L/2-.5].find(x=>free(x-.3,x+.3,0,1.4));if(at!==undefined)climber(k,c,at,Math.min(y1,P.roof.foot)-.25);}
        if(!i&&s===hungOn&&hung){const far=hung==='butt'?.45:.22,at=[L/2-.55,-L/2+.55,L/2-1.15,-L/2+1.15].find(x=>free(x-far,x+far,.3,1.9)&&!(s===ivy&&x<-L/2+1.3));if(at!==undefined)byWall(k,c,at,hung);}
        // old or poor walls are patched with boards
        if(!i&&wear>.5&&rich<.4&&walls!=='stone'&&s!=='front'){const x=rnd.in(-L/2+.7,L/2-1),y=y0+rnd.in(.15,.5);if(clear(x-.45,x+.45,y,y+.8,holes,.1).length===1&&!holes.some(h=>x>h.x0-.5&&x<h.x1+.5&&y+.8>h.y0))for(let q=0;q<4;q++)k.at([x+q*.17,y+rnd()*.08,proud+.02],[0,0,(rnd()-.5)*12],()=>slab(k,'patch',M.log[rnd()*3|0],-.075,.075,0,.62+rnd()*.2,-.015,.012));}
      }));
      // the upper storey stands out on the ends of its floor beams
      if(i)k.tag('upper',()=>inFrame(k,s,dist,()=>{const half=front?L/2+.02:L/2-wall+.002;
        const z=proud+(front?.012:.02);timber(k,'bressummer',M.beam,-half,S.y-.102,half,S.y-.102,.22,z,wall+z+.008);
        if(P.out){const m=Math.max(2,Math.round((L-P.out*2)/.72));for(let q=0;q<=m;q++){const x=-L/2+P.out+.1+q*(L-2*P.out-.2)/m+(rnd()-.5)*wob,y=S.y-.3;
          k.beam('beam end',M.beam2,[x,y,-P.out-.08],[x,y,proud-.01],.13,.16);
          if(rich>.6&&(q&1)===0){k.beam('carving',M.carve,[x,y-.02,proud-.03],[x,y-.02,proud+.04],.09,.09);k.beam('knee',M.beam,[x,y-.5,-P.out+.01],[x,y-.08,-.07],.1,.11);}
          else if(q===0||q===m)k.beam('knee',M.beam,[x,y-.45,-P.out+.01],[x,y-.07,-.06],.11,.12);}}}));}});
  // ---- the roof, its gables, dormer and chimney
  const R=roofShape(P);let built;
  k.tag('roof',()=>{k.at([0,0,0],R.turn,()=>{built=roofBuild(k,d,P,rnd);});
    const ends=P.roof.ridge==='x'?['left','right']:['front','back'];
    for(const s of ends){const front=s==='front'||s==='back',L=(front?P.w:P.d)+2*R.o,dist=(front?P.d:P.w)/2+R.o;inFrame(k,s,dist,()=>gable(k,{k,M,rnd,rich,wear,wob,walls,wall,proud,L},R));}
    if(rich>.64&&d.pitch>=40&&d.roof!=='thatch'){const [cu,cv]=R.local(P.chimney.x,P.chimney.z),side=P.roof.ridge==='x'?1:cv>0?-1:1,sameSide=Math.sign(cv)===side,
          u=sameSide||P.roof.ridge==='x'?-Math.sign(cu||1)*R.A*.3:R.A*.1;
      // a long roof takes two
      if(Math.tan(d.pitch*RAD)*R.H*.66>1.3)for(const at of R.A>5&&!sameSide?[u,-u]:[u])k.at([0,0,0],R.turn,()=>roofDormer(k,built,at,side,{wall:walls==='timber'||walls==='plaster'?M.lime:M.log[0],wood:M.beam,glass:M.lit},rnd));}});
  roofChimney(k,d,P,built,rnd);
  // ---- the fire's light, and what tells the trade
  k.lamp([P.hearth.x,base+.95,-P.d/2+wall+.95],{color:[1.3,.74,.36],reach:6,strength:d.trade==='smith'?1.2:.85,when:'always'});
  // the forge's red light falls out of the smith's open door
  if(d.trade==='smith')k.lamp([P.door.x+.4,base+1.3,P.d/2-1.1],{color:[1.35,.62,.26],reach:4.5,strength:1.1,when:'night'});
  const door=P.sides.front[0].holes.find(h=>h.what==='door'),c={k,M,rnd,proud,season,trade:d.trade,signLight};
  k.tag('front',()=>k.at([0,0,P.d/2],0,()=>{
    if(d.trade!=='home'){const w=d.trade==='tavern'?.5:.4,right=door.x1+w+.16<P.w/2,x=right?door.x1+.16+w:door.x0-.16-w;sign(k,c,x,base+2.5+(d.trade==='tavern'?.12:0));
      if(d.trade==='tavern')lantern(k,c,right?door.x0-.3:door.x1+.3,door.y1-.35);}
    if(d.trade==='smith')forgeYard(k,c,door,P,base);
    else if(rich>.2&&rnd.is(.5)&&door.x0-.9>-P.w/2){ // a bench by the door
      const x=door.x0-.62,z=proud+.34;slab(k,'bench',M.boards,x-.4,x+.4,.42,.48,z-.14,z+.14);if(season==='winter')heap(k,c,x,.48,z,.36,.08,.13);for(const a of[-.32,.32])slab(k,'bench leg',M.beam,x+a-.04,x+a+.04,0,.43,z-.11,z+.11);}
  }));}
// Coal and bar iron by the smith's door.
function forgeYard(k,c,door,P,base){const {M,rnd,proud}=c,coal=k.mat('#3d3936','stone'),x=door.x0-.55;if(x-.4<-P.w/2)return;
  for(let i=0;i<14;i++){const r=.07+rnd()*.07,a=rnd()*TAU,q=rnd()*.3;k.ball('coal',coal,[x+Math.sin(a)*q,r*.6+(.3-q)*.4,proud+.45+Math.cos(a)*q*.7],r,{rows:3,sides:5,bump:v=>.75+.5*noise(v[0]*3+i,v[2]*3)});}
  for(let i=0;i<5;i++){const bx=door.x1+.2+i*.07;if(bx>P.w/2-.1)break;k.beam('bar iron',M.iron,[bx+rnd()*.05,0,proud+.3+rnd()*.12],[bx,1.3+rnd()*.5,proud+.04],.028,.028);}}
// ---------------------------------------------------------------- a door: one leaf that turns on its hinge
// The origin is the foot of the hinge. House and gate leaves open inward (away from +z), a shed's outward: none cuts its frame, wall or step.
const SWING={house:92,shed:-100,gate:95};
function door(k,d,rnd){const dir=d.hinge==='right'?-1:1,lw=d.wide,h=d.high,wear=d.wear??.35,rich=d.rich??.45,style=d.style,
    coats=d.coats||[0,1,2].map(i=>tone('#7c5c3e',.92+i*.08)),wood=coats.map((c,i)=>k.mat(c,'wood',TEX.wood({grain:d.grain??1.3,seed:i*9}))),iron=k.mat('#46423f','metal'),dark=k.mat(tone(coats[0],.7),'wood',TEX.wood({seed:5}));
  const X=(a,b)=>[Math.min(dir*a,dir*b),Math.max(dir*a,dir*b)],plank=(name,m,a,b,y0,y1,z0,z1)=>{const [p,q]=X(a,b);slab(k,name,m,p,q,y0,y1,z0,z1);};
  // knuckles of the hinges, on the axis
  const knuckle=(y,z)=>k.tube('hinge',iron,[[0,y,z],[0,y+.11,z]],.011,{sides:6});
  k.tag(style==='gate'?'':'front',()=>k.at([0,0,0],dir*(SWING[style]??92)*(d.open||0),()=>{
    const n=Math.max(style==='house'?3:4,Math.round(lw/(style==='gate'?.22:.2)));
    if(style==='shed'){for(let i=0;i<n;i++)plank('door board',wood[i%3],i*lw/n+.004,(i+1)*lw/n-.004,rnd()*.03,h-rnd()*.03,-.057,-.027);
      for(const y of[.25,h-.3]){plank('door rail',dark,.02,lw-.03,y,y+.09,-.03,0);knuckle(y-.01,-.012);}
      k.beam('door brace',dark,[dir*.06,.33,-.014],[dir*(lw-.08),h-.3,-.014],.07,.028,{up:[0,0,1]});k.box('latch',iron,[dir*(lw-.1),h*.52,-.012],[.12,.035,.03]);
      k.box('latch',iron,[dir*(lw-.12),h*.52,-.065],[.04,.12,.02]);return;}
    if(style==='gate'){for(let i=0;i<n;i++){const a=i*lw/n+.01,b=(i+1)*lw/n+.002,y=h+Math.sin((i+.5)/n*Math.PI/2)*.3-rnd()*.04,m=wood[rnd()*3|0];
        plank('leaf board',m,a,b,rnd()*.05*wear,y,.036,.091+(i&1)*.007);
        for(const [z,s] of[[.086,1],[.046,-1]]){const [p,q]=X(a,b);k.face('leaf tip',dark,[[s>0?p:q,y-.005,z],[s>0?q:p,y-.005,z],[(p+q)/2,y+.08,z]]);}}
      for(const y of[.28,h-.3]){plank('leaf rail',dark,0,lw-.02,y,y+.13,0,.038);plank('band',iron,0,lw*.8,y+.03,y+.1,.096,.114);knuckle(y+.01,.012);}
      k.beam('leaf brace',dark,[dir*.08,.4,.021],[dir*(lw-.12),h-.3,.021],.11,.03,{up:[0,0,1]});
      k.box('latch',iron,[dir*(lw-.14),1.15,.104],[.22,.05,.02]);k.box('latch',iron,[dir*(lw-.14),1.15,.024],[.06,.12,.03]);return;}
    // the house's door: upright boards, iron straps and a ring outside, ledges, a brace and a wooden latch inside
    for(let i=0;i<n;i++){const gap=rnd()*.03*wear*(1-rich),m=wood[rnd()*3|0];plank('door board',m,i*lw/n+.004,(i+1)*lw/n-.004,gap,h-rnd()*.012,.02,.068+(i&1)*.006);}
    const rails=[.28,h-.34];
    for(const y of rails){plank('ledge',dark,.02,lw-.03,y-.02,y+.085,0,.022);plank('band',iron,0,lw*.86,y,y+.065,.062,.086);for(let q=.14;q<lw*.86;q+=d.nails??.19)k.box('nail',iron,[dir*q,y+.015,.09],[.035,.035,.012]);knuckle(y-.025,.012);}
    k.beam('brace',dark,[dir*.07,rails[0]+.09,.01],[dir*(lw-.1),rails[1]-.03,.01],.1,.02,{up:[0,0,1]});
    plank('latch',dark,lw-.28,lw-.02,1.04,1.09,-.008,.022);plank('latch',iron,lw-.11,lw-.07,1,1.15,-.012,.022);
    if(rich<.35&&wear>.45)k.at([dir*lw*.45,.75,.08],[0,0,9*dir],()=>slab(k,'patch',dark,-.26,.26,0,.2,0,.016));
    const ring=[];for(let i=0;i<=8;i++){const g=i/8*TAU;ring.push([dir*(lw-.13)+Math.sin(g)*.055,1.02+Math.cos(g)*.055,.09]);}k.tube('handle',iron,ring,.012,{sides:5,cap:false});k.box('handle',iron,[dir*(lw-.13),1.055,.078],[.05,.05,.024]);}));}
kindOf('door',{label:'Door',group:'parts',range:{wide:['Width',1,.6,2.3,.01],high:['Height',1.96,1.3,2.8,.01],open:['Open',0,0,1,.05]},
  choose:{hinge:['Hung on the','left',['left','right']],style:['Make','house',['house','shed','gate']]},make:door});
// The leaves of a house's doorway, in the house's metres. A smithy stands open unless told otherwise.
function doorParts(t){const d={...plainOf('house'),...t},P=housePlan(d),k=new Kit(),M=materials(k,d,P,drawing(d.seed||1)),h=P.sides.front[0].holes.find(q=>q.what==='door'),wide=h.kind==='wide',w=h.x1-h.x0;
  const one=(name,x,lw,hinge)=>({kind:'door',name,at:[x,h.y0+.022,P.d/2-.12],turn:0,seed:(d.seed||1)*13+(hinge==='left'?1:2),wide:+lw.toFixed(3),high:+(h.y1-h.y0-.04).toFixed(3),hinge,style:'house',open:t.open??(d.trade==='smith'?1:0),
    coats:M.door.map(i=>k.mats[i].c.map(v=>Math.round(v))),grain:M.painted?.5:1.3,wear:P.wear,rich:P.rich,nails:d.walls==='log'?.36:.19});
  return wide?[one('door',h.x0+.012,w/2-.02,'left'),one('door right',h.x1-.012,w/2-.02,'right')]:[one('door',h.x0+.012,w-.024,'left')];}
kindOf('house',{label:'House',group:'houses',...HOUSE,range:{...HOUSE.range,open:['Door open',0,0,1,.05]},make:house,parts:doorParts});
// ---------------------------------------------------------------- a shed: a lean-to of boards, high at the back
function shed(k,d,rnd){const w=d.wide,dp=d.deep,wear=d.age/100,front=d.high,back=d.high+dp*.34,e=.28,
    wood=[0,1,2].map(i=>k.mat(tone(['#866a4c','#77624d','#8d7a62'][i],1-wear*.08),'wood',TEX.wood({grain:1.5,seed:i*7}))),post=k.mat('#5a4a3a','wood',TEX.wood()),iron=k.mat('#46423f','metal'),earth=k.mat('#75634c','earth',TEX.rough({size:.15,much:.2})),stone=k.mat('#8f877a','stone',TEX.rough({size:.1,much:.15})),ends=k.mat('#b39268','wood',TEX.rough({size:.03,much:.2})),
    pitch=Math.atan((back-front)/dp),cos=Math.cos(pitch),sin=Math.sin(pitch),x0=-w/2,x1=w/2,z0=-dp/2,z1=dp/2,topAt=z=>back-(z-z0)*(back-front)/dp;
  slab(k,'floor',earth,x0,x1,0,.04,z0,z1);
  for(const x of[x0+.07,x1-.07])for(const z of[z0+.07,z1-.07]){k.beam('post',post,[x+(rnd()-.5)*.03*wear,.08,z],[x,topAt(z),z],.13,.13,{up:[0,0,1]});slab(k,'pad',stone,x-.12,x+.12,0,.1,z-.12,z+.12);}
  for(const z of[z0+.07,z1-.07])k.beam('plate',post,[x0-.05,topAt(z)-.07,z],[x1+.05,topAt(z)-.07,z],.11,.12);
  // boards one by one, none as long or as straight as its neighbour
  const boards=(from,len,place,high)=>{for(let x=from;x<from+len-.03;){const b=Math.min(from+len-x,.14+rnd()*.1),h=high(x+b/2)-rnd()*.05-.03,low=.02+rnd()*.07*wear;place(x+.006,x+b-.004,low,h,wood[rnd()*3|0],(rnd()-.5)*.012);x+=b;}};
  boards(x0,w,(a,b,l,h,m,j)=>slab(k,'board',m,a,b,l,h,z0-.03+j,z0+j),()=>back-.08);
  for(const s of[-1,1])boards(z0,dp,(a,b,l,h,m,j)=>{const x=s*(w/2)+j;k.at([x,0,0],90,()=>slab(k,'board',m,-b,-a,l,h-.04,s<0?-.03:0,s<0?0:.03));},z=>topAt(z));
  for(const s of[-1,1]){const x=s*(w/2+.045);k.beam('rail',post,[x,.5,z0],[x,.5,z1],.035,.1);k.beam('rail',post,[x,.55,z0+.05],[x,topAt(z1)-.3,z1-.05],.028,.09);}
  if(d.front==='door'){const dw=Math.min(1,w-.7),h=front-.2;
    boards(x0,w,(a,b,l,hh,m,j)=>{for(const [p,q] of[[a,Math.min(b,-dw/2-.02)],[Math.max(a,dw/2+.02),b]])if(q-p>.03)slab(k,'board',m,p,q,l,hh,z1+j,z1+.03+j);},()=>front-.08);
    slab(k,'door head',post,-dw/2-.06,dw/2+.06,h+.05,front-.08,z1-.01,z1+.034);
    for(let i=0;i<9;i++)rnd();} // the leaf is its own thing (shedParts); the draws stay
  else{ // open: firewood stacked at the back
    const r=.075;for(let row=0;row<6;row++)for(let x=x0+.18+(row&1)*r;x<x0+w*.62;x+=r*2.02){if(row>2&&rnd.is(.18*(row-2)))continue;const y=.04+r+row*r*1.76,l=.42+rnd()*.14,m=wood[rnd()*3|0],rr=r*(.85+rnd()*.14);k.tube('wood',m,[[x,y,z0+.04],[x,y,z0+.04+l]],rr,{sides:7,cap:false});k.face('wood end',ends,Array.from({length:7},(_,i)=>[x+Math.sin(i/7*TAU)*rr,y+Math.cos(i/7*TAU)*rr,z0+.04+l]));}
    k.lathe('block',post,[w*.26,.04,.1],[[.2,0],[.17,.36],[0,.37]],{sides:10});}
  const M=roofMats(k,d.roof,d,rnd),L=(dp+e*2)/cos,n=[0,cos,sin],sag=wear*.05,lift=.02;
  const at=(u,a)=>[u,topAt(z0-e)+lift-a*sin-sag*Math.sin(Math.PI*clamp((u-x0)/w,0,1))*.6,z0-e+a*cos];
  roofSlope(k,{at,n,u0:x0-.22,u1:x1+.22,L,mats:M,rnd,moss:wear,worn:wear,t:d.roof==='thatch'?.2:.06});
  for(let u=x0+.2;u<x1;u+=.6)k.beam('rafter',post,add(at(u,.05),mul(n,-.045)),add(at(u,L-.08),mul(n,-.045)),.07,.09,{up:n});}
function shedParts(t){const d={...plainOf('shed'),...t};if(d.front!=='door')return [];const dw=Math.min(1,d.wide-.7),wear=d.age/100;
  return [{kind:'door',name:'door',at:[-dw/2,.04,d.deep/2+.082],turn:0,seed:(d.seed||1)*13+3,wide:dw,high:+(d.high-.2).toFixed(3),hinge:'left',style:'shed',open:t.open??0,
    coats:['#866a4c','#77624d','#8d7a62'].map(c=>tone(c,1-wear*.08).map(v=>Math.round(v))),grain:1.5,wear}];}
kindOf('shed',{parts:shedParts,label:'Shed',group:'houses',range:{open:['Door open',0,0,1,.05],wide:['Width',2.6,1.6,5,.1],deep:['Depth',1.8,1.2,3.5,.1],high:['Height at the front',2,1.7,2.8,.05],age:['Age and wear',45,0,100,1]},
  choose:{season:['Season','summer',['summer','autumn','winter','spring']],front:['Front','open',['open','door']],roof:['Roof','shingles',['shingles','thatch','tiles','slate']]},make:shed});
// ---------------------------------------------------------------- a gateway of the town's fence: two posts, two leaves and a little roof
function gate(k,d,rnd){const w=d.wide,h=d.high,wear=d.age/100,stone=d.posts==='stone',px=w/2+(stone?.27:.14),
    post=k.mat('#57473a','wood',TEX.wood()),wood=[0,1,2].map(i=>k.mat(tone(['#806548','#725e4b','#877058'][i],1-wear*.08),'wood',TEX.wood({grain:1.4,seed:i*5}))),iron=k.mat('#46423f','metal'),
    rock=k.mat('#948b7c','stone',TEX.stone({long:.34,high:.22,ragged:.7})),cut=k.mat('#a89f8e','stone',TEX.rough({size:.1,much:.12}));
  for(const s of[-1,1]){const x=s*px;if(stone){slab(k,'pillar',rock,x-.25,x+.25,0,h,-.25,.25);for(let y=0,i=0;y<h-.2;i++){const q=.24+rnd()*.07,l=i&1?.3:.22;slab(k,'quoin',cut,x+s*(.262-l),x+s*.262,y+.01,Math.min(h,y+q)-.01,.19,.265);y+=q;}slab(k,'capital',cut,x-.31,x+.31,h,h+.12,-.31,.31);}
    else{k.beam('post',post,[x,0,0],[x+(rnd()-.5)*.04*wear,h+.12,0],.26,.26,{up:[0,0,1]});slab(k,'base',cut,x-.2,x+.2,0,.2,-.2,.2);}}
  const top=h+(stone?.12:.1),half=px+(stone?.34:.3);
  slab(k,'lintel',post,-half,half,top,top+.22,-.15,.15);for(const s of[-1,1]){const x=s*(w/2-.02);k.beam('brace',post,[x,h-.62,0],[x-s*.55,h+.14,0],.12,.14,{up:[0,0,1]});}
  // the leaves are their own things (gateParts); the draws stay
  for(let s=0,n=Math.max(4,Math.round((w/2-.02)/.22));s<2;s++)for(let i=0;i<n*3+1;i++)rnd();
  const M=roofMats(k,d.roof,d,rnd),pitch=38*RAD,H=.55,cos=Math.cos(pitch),sin=Math.sin(pitch),ridge=top+.22+H*Math.tan(pitch),L=H/cos,sag=wear*.05,ends=half+.14;
  for(const s of[1,-1]){const n=[0,cos,s*sin],at=(u,a)=>[u,ridge-a*sin-sag*Math.sin(Math.PI*clamp((u+ends)/(2*ends),0,1)),s*a*cos];roofSlope(k,{at,n,u0:-ends,u1:ends,L,mats:M,rnd,moss:wear*(s<0?1:.5),worn:wear,t:d.roof==='thatch'?.16:.05});}
  k.tube('ridge',M.ridge,[[-ends,ridge+.07-sag*.1,0],[0,ridge+.07-sag,0],[ends,ridge+.07-sag*.1,0]],d.roof==='thatch'?.14:.075,{sides:8});
  for(const s of[-1,1]){const x=s*(half-.06);k.face('gable',wood[1],[[x,top+.22,H-.02],[x,top+.22,-H+.02],[x,ridge-sag*.4,0]]);k.beam('king post',post,[x+s*.02,top+.2,0],[x+s*.02,ridge-.06,0],.09,.09,{up:[0,0,1]});}}
function gateParts(t){const d={...plainOf('gate'),...t},wear=d.age/100,lw=d.wide/2-.02,lh=Math.min(d.high-.95,2.4);
  return [-1,1].map(s=>({kind:'door',name:s<0?'left leaf':'right leaf',at:[s*d.wide/2,.07,-.066],turn:0,seed:(d.seed||1)*13+4+(s>0),wide:+lw.toFixed(3),high:+lh.toFixed(3),hinge:s<0?'left':'right',style:'gate',open:d.open,
    coats:['#806548','#725e4b','#877058'].map(c=>tone(c,1-wear*.08).map(v=>Math.round(v))),grain:1.4,wear}));}
kindOf('gate',{parts:gateParts,label:'Gate',group:'houses',range:{wide:['Opening',3,2.2,4.5,.1],high:['Height',3,2.6,4,.1],open:['Open',.35,0,1,.05],age:['Age and wear',40,0,100,1]},
  choose:{season:['Season','summer',['summer','autumn','winter','spring']],posts:['Posts','timber',['timber','stone']],roof:['Roof','shingles',['shingles','tiles','thatch','slate']]},make:gate});
})();
