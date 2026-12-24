// The yard with someone walking in it, stage by stage: every buffer of both layers, every map of the light, the finished
// frame, and what a place of the screen answers. Then the yard in whole stylings (looks, palettes, three hours), from above
// and in a room: the painted colours, both layers after their finish and palette, the frame, and two frames with someone
// walking and wind in the leaves.
//   node fixtures-scene.mjs OUT [--small] [case ...]      (--small: one hour, the starting styling only; no names: all of them; some names: into an empty folder, for the shared files are written anew)
// Compare with `cargo run -p solid --example compare_scene -- OUT`. OUT/scene/index.json lists the cases, each a
// <case>.json. Many arrays are the same for several cases, so all of them lie in files that the cases share: stages.bin
// and maps-*.bin; a slot {in, at, n, as} says where. The finer map of the sun (near) is large: it is written at one hour
// for each camera, elsewhere its key is null and only its lens is told, as with the large maps of the small pictures.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv,small=rest.includes('--small'),names=rest.filter(a=>a!=='--small');if(!OUT){console.error('usage: node fixtures-scene.mjs OUT [case ...]');process.exit(2);}
run(String.raw`
const SMALL=${small};
const dir=path.join(OUT,'scene');fs.mkdirSync(dir,{recursive:true});
const W=160,H=100,F=yardWorld(),kw=new Kit();walker(kw);const ks=new Kit();spark(ks);
// where the walker stands so that each camera sees them and their shadow, at two moments
const STANDS={flat:[[-.4,1.1],[1.9,.9]],room:[[-1.2,.2],[-.3,.5]],close:[[1.1,-1.3],[2.1,-.9]],low:[[-.5,1.2],[1.8,.9]],far:[[0,1],[1.5,-1]]};
const moversOf=(cam,n)=>{const [x,z]=STANDS[cam][n],P=new World();return P.take(kw,{at:[x,0,z],turn:35+n*50,scale:n?1.05:1,thing:0}).take(ks,{at:[x+.35,.8,z+.1],quiet:true,thing:1,part:'flame'});};
const plain={...WORLD_PLAIN,samples:2},STYLES_OF={plain:{},lines:{edges:'all',outline:1.6,ink:.4},soft:{blur:2}};
// name, camera, hour, weather, what differs from the plain style in both layers and in each, and the rest
const cases=[],NEAR_KEPT={flat:12,room:6,close:21};for(const cam of['flat','room','close'])for(const hour of SMALL?[12]:[6,12,21])for(const style in STYLES_OF)cases.push({name:cam+'-'+hour+'-'+style,cam,hour,weather:'clear',both:STYLES_OF[style],hide:cam==='room'?['roof']:[],near:hour===NEAR_KEPT[cam]});
// larger points, a background made fine and then small, corners that jump, rain, a wall left out, a quick look
cases.push({name:'fine',cam:'room',hour:9,weather:'cloudy',both:{},still:{draw:'fine',lines:50},live:{lines:34,wobble:.5},hide:['front'],standOut:.4},
  {name:'large',cam:'flat',hour:19.5,weather:'rain',both:{lines:50,samples:3},hide:['roof'],standOut:.2},{name:'rough',cam:'flat',hour:15,weather:'fog',both:{},rough:true,hide:[],standOut:0});
// small pictures of what the others do not hold: one and four finer points, a camera with a turn, few lamps, light through
// a window, a world without ground and lamps, and nothing at all
const small=(name,cam,hour,weather,both,more={})=>cases.push({name,cam,hour,weather,both,hide:[],size:[37,23],...more});
small('one-point','flat',15,'cloudy',{samples:1});small('four-points','far',2,'fog',{samples:4},{standOut:1});small('fine-of-four','room',12,'rain',{samples:4},{still:{draw:'fine'},hide:['roof'],size:[41,29]});
small('few-lamps','flat',22,'clear',{},{most:1});small('window','room',10,'cloudy',{blur:1.5},{world:'window',size:[64,40]});small('bare','low',17.5,'clear',{samples:3},{world:'bare',size:[64,40]});small('nothing','room',3,'rain',{},{world:'nothing'});
const bareYard=new Kit();yard(bareYard);bareYard.lamps=[];
const WORLDS={yard:F,bare:new World().take(bareYard,{at:[.5,0,-.5],turn:15,thing:0}),nothing:new World(),window:yardWorld().take({lamps:[{p:[-1.6,1.5,-1.2],color:[1.1,1.15,1.25],reach:6,strength:1.2,when:'day'}],nv:0,nt:0,v:[],i:[],mats:[],parts:[]})};
const shared={},bytes=a=>Buffer.from(a.buffer,a.byteOffset,a.byteLength);
// one array of a map, written once however many cases have it
const mapped=(file,a)=>{const S=shared[file]||(shared[file]={b:bin(path.join(dir,file)),have:[]});let e=S.have.find(e=>e.b.length===a.byteLength&&Buffer.compare(e.b,bytes(a))===0);if(!e){const copy=a.slice();e={b:bytes(copy),slot:{in:file,...S.b.put('m'+S.have.length,copy)}};S.have.push(e);}return e.slot;};
const sizes=L=>({W:L.W,H:L.H,point:L.point,q:L.q,K:L.K,GW:L.GW,GH:L.GH,w:L.w,h:L.h,lens:lensData(L.T)});
const lensData=T=>({R:T.R,at:T.at,S:T.S,cx:T.cx,cy:T.cy,dist:T.dist,flat:T.flat,near:T.near,eye:T.eye,toEye:T.toEye,jump:T.jump||0,grid:T.grid||1});
const shadeData=(S,file,kept=true)=>S?{n:S.n,lens:lensData(S.T),key:kept?mapped(file,S.key):null}:null;
if(SMALL)cases.splice(0,cases.length,...cases.filter(c=>c.hour===12||['fine','window','bare','nothing'].includes(c.name)));
for(const c of cases){if(!wants(c.name))continue;const [W,H]=c.size||[160,100],F=WORLDS[c.world||'yard'],few=!c.size,stages={},lampMap=S=>shadeData(S,'maps-lamps.bin',few||S.n<=160);
  // a stage: the buffers named, as they are now
  const stage=(name,arrays,more={})=>{stages[name]=JSON.parse(JSON.stringify(more));for(const k in arrays)stages[name][k]=mapped('stages.bin',arrays[k]);};
  const still={...plain,...c.both,...c.still},live={...plain,...c.both,...c.live},standOut=c.standOut??.3,camera=YARD_CAMERAS[c.cam],inside=!!camera.eye,V=new View(W,H),A=V.still,B=V.live;
  V.styled({still,live,standOut,palettes:[{use:'none'},{use:'none'}]},{rough:!!c.rough});V.setWorld(F,{hour:c.hour,weather:c.weather},{hide:c.hide,inside,most:c.most});V.look(camera);
  // the steps of draw.js tell when a stage is reached
  A.outline=function(...a){const used=a.length>4;if(used)stage('still.used',{key:a[4],ids:a[5]});else stage('still.fill',{key:this.key,ids:this.ids});Layer.prototype.outline.apply(this,a);if(!used)stage('still.outline',{z:this.Z,part:this.part});};
  B.outline=function(...a){stage('live.fill',{key0:this.key0,ids0:this.ids0},{boxes:this.boxes});Layer.prototype.outline.apply(this,a);stage('live.outline',{z:this.Z,part:this.part});};
  V.draw(null);stage('still.corners',{zn:A.Zn});
  stage('still.paint',{raw:A.raw});if(A.K>1)stage('still.shrink',{col:A.col});stage('live.paint',{raw:B.raw});stage('still.develop',{base:A.base});stage('live.develop',{base:B.base});
  delete A.outline;delete B.outline;
  const moments=[];for(let m=0;m<2;m++){const P=moversOf(c.cam,m),at='moment'+m+'.',seenStages=new Set(),once=(name,f)=>{if(!seenStages.has(name)){seenStages.add(name);f();}};
    // what moves is filled in before the first outline that knows of it
    B.outline=function(...a){if(V.P)once('fill',()=>stage(at+'live.fill',{key:this.key,ids:this.ids}));Layer.prototype.outline.apply(this,a);};
    B.markBodies=function(...a){once('outline',()=>stage(at+'live.areas',{mask:this.mask}));Layer.prototype.markBodies.apply(this,a);};
    const marks=()=>once('marks',()=>stage(at+'marks',{stillMask:A.mask,liveMask:B.mask,z:B.Z,part:B.part}));
    A.shade=function(...a){marks();Layer.prototype.shade.apply(this,a);};B.shade=function(...a){marks();Layer.prototype.shade.apply(this,a);};
    B.bodyPaint=function(...a){marks();once('body',()=>stage(at+'live.shade',{out:this.out}));Layer.prototype.bodyPaint.apply(this,a);};
    V.drawLive(P,m*.7);marks();stage(at+'end',{stillOut:A.out,liveOut:B.out,frame:V.compose()});
    for(const k of['outline','markBodies','shade','bodyPaint'])delete B[k];delete A.shade;
    const asked=[];for(let i=0;i<24;i++){let x=hash(i*3.1+m)*W,y=hash(i*5.7+m+.5)*H;const p=[hash(i*2.3)*6-2.5,hash(i*4.9)*2.4,hash(i*8.3)*6-3];
      // every third point is asked at a body, so that what moves is met too
      if(i%3===0){const all=[];for(let j=0;j<B.ids.length;j++)if(B.ids[j]>=P0)all.push(j);if(all.length){const j=all[hash(i)*all.length|0];x=(j%B.w+.5)*B.point/B.q;y=((j/B.w|0)+.5)*B.point/B.q;}}
      asked.push({x,y,at:V.at(x,y),p,see:V.see(p)});}
    // what the maps answer about places on what is seen, a hand before it and behind it: [place, spin, answers]; side: which map of a lamp
    const answers=[];for(let i=0;i<48;i++){const j=hash(i*6.1+m*3)*B.ids.length|0;if(B.ids[j]<0)continue;const p=B.T.place(j%B.w+.5,(j/B.w|0)+.5,B.key[j],[0,0,0]).map((v,a)=>v+(hash(i*3.7+a)-.5)*.2),[x,y,z]=p,spin=hash(i)*TAU,of=[V.sunMap.open(x,y,z,.05),V.sunMap.open(x,y,z,.02,2),V.sunMap.soft(x,y,z,.03,.11,spin),V.sunMap.soft(x,y,z,.03,.01,spin),V.skyMap.wide(x,y,z,.12),+V.own.meets(x,y,z,.03),V.own.open(x,y,z,.03)];
      if(V.near)of.push(+V.near.holds(x,y,z),V.near.open(x,y,z,.01),V.near.soft(x,y,z,.01,.11,spin),+V.near.meets(x,y,z,.01));
      const sides=[];for(const l of V.lamps){if(!l.maps)continue;const d=sub(l.p,p),b=d.map(Math.abs),side=b[0]>=b[1]&&b[0]>=b[2]?(d[0]<0?0:1):b[1]>=b[2]?(d[1]<0?2:3):(d[2]<0?4:5),M=l.maps[side];sides.push(side);of.push(M.open(x,y,z,.07,1),M.open(x,y,z,.07,1.5),M.soft(x,y,z,.07,.06,spin),+M.meets(x,y,z,.07));for(const S of l.live||[])of.push(S.open(x,y,z,.05),+S.meets(x,y,z,.05));}
      answers.push({p,spin,sides,of});}
    moments.push({answers,own:lampMap(V.own),touchedStill:A.touched,touchedLive:B.touched,bodies:B.bodies,sunny:P.lumps.map(L=>!!L.sun),stand:STANDS[c.cam][m],turn:35+m*50,scale:m?1.05:1,clock:m*.7,asked,
      lamps:V.lamps.map(l=>l.live?{bit:l.bit,live:l.live.map(S=>({who:P.lumps.indexOf(S.who),...lampMap(S)}))}:null)});}
  const seen=seenIn([A,B],moversOf(c.cam,0));stage('seen',{still:seen.pictures[0],live:seen.pictures[1],movers:seen.pictures[2]},{skins:seen.skins});
  const out={...c,W,H,camera,inside,rough:!!c.rough,styles:{still,live},standOut,span:V.span,light:V.light,sizes:{still:sizes(A),live:sizes(B)},
    lamps:V.lamps.map(l=>({p:l.p,color:l.color,reach:l.reach,strength:l.strength,when:l.when,k:l.k,maps:l.maps?l.maps.map(lampMap):null})),
    sunMap:shadeData(V.sunMap,'maps-sun.bin',few),skyMap:shadeData(V.skyMap,'maps-sun.bin',few),near:shadeData(V.near,'maps-near.bin',!!c.near),stages,moments};
  fs.writeFileSync(path.join(dir,c.name+'.json'),JSON.stringify(out));console.log(c.name,V.lamps.length,'lamps, bodies',JSON.stringify(moments.map(m=>[m.bodies,m.lamps.map(l=>l?l.live.length:0).join('')])));}
// ---- whole stylings, as the page hands them to a view: name -> what differs from what the page starts with
const all=(s,still,live)=>{for(const v in WORLD_VIEWS){Object.assign(s.renderers[v+'.still'],{from:null,own:{},...still});Object.assign(s.renderers[v+'.live'],{from:null,own:{},...live});}},pal=(use,count,mixing)=>({use,count,mixing,own:[]});
const STYLINGS={start(){},
  // large points in a ready palette, much mixed
  console(s){all(s,{profile:'console',own:{lines:50}},{from:'above.still'});s.palette.of.all=pal('evening',64,.8);},
  // broad strokes under black lines, a small palette for each renderer out of what is seen
  painting(s){all(s,{profile:'painting'},{profile:'cartoon'});s.palette={scope:'renderer',of:{'above.still':pal('scene',48,.3),'above.live':pal('scene',12,1),room:pal('scene',20,0)}};s.standOut={above:.6,room:0};},
  // light that spills far over a dark border, in all colours; what lives is smooth and takes some of the light
  glow(s){all(s,{profile:'old',own:{bloom:1.7,vignette:.8,lines:34}},{profile:'comic',own:{vignette:.6,warmth:.7,deep:.3}});s.renderers['room.still'].own.lines=0;s.palette.of.all=pal('none',64,.5);s.standOut={above:0,room:.4};}};
const looks=[];for(const styling in STYLINGS)for(const [view,cam,hours] of[['above','flat',[6.5,15,20.2]],['room','room',[6.5,11,22]]])for(const hour of hours)looks.push({name:'look-'+styling+'-'+view+'-'+hour,styling,view,cam,hour});
if(SMALL)looks.splice(0,looks.length,...looks.filter(c=>c.styling==='start'&&[15,11].includes(c.hour)));
for(const c of looks){if(!wants(c.name))continue;const s=freshStyling();STYLINGS[c.styling](s);const given=structuredClone(s),wrong=wrongStyling(s);if(wrong)throw new Error(c.name+': '+wrong);setStyling(s);
  const ids=[c.view+'.still',c.view+'.live'],camera=YARD_CAMERAS[c.cam],inside=!!camera.eye,hide=inside?['roof']:[],V=new View(W,H),A=V.still,B=V.live,put=a=>mapped('stages.bin',a);
  V.styled({still:styleFor(ids[0]),live:styleFor(ids[1]),standOut:STYLING.standOut[c.view],palettes:ids.map(paletteFor)});V.setWorld(F,{hour:c.hour,weather:'clear'},{hide,inside});V.look(camera);V.draw(moversOf(c.cam,0));
  const still={col:put(A.raw),liveCol:put(B.raw),base:put(A.base),liveBase:put(B.base),frame:put(V.compose())},frames=[];
  V.wind=.7;for(let m=0;m<2;m++){const clock=.7+m*1.9;V.drawLive(moversOf(c.cam,m),clock);frames.push({stand:STANDS[c.cam][m],turn:35+m*50,scale:m?1.05:1,clock,still:put(A.out),live:put(B.out),frame:put(V.compose())});}
  const out={...c,styling:given,W,H,camera,inside,hide,weather:'clear',stand:STANDS[c.cam][0],turn:35,scale:1,sizes:{still:sizes(A),live:sizes(B)},spills:!!A.finish.glow,palettes:[A,B].map(L=>L.palette&&L.palette.colours.flat()),...still,wind:V.wind,frames};
  fs.writeFileSync(path.join(dir,c.name+'.json'),JSON.stringify(out));console.log(c.name,A.W+'x'+A.H,'spills',out.spills,'colours',out.palettes.map(p=>p?p.length/3:'all').join());}
for(const f in shared)shared[f].b.done();
if(wants(''))fs.writeFileSync(path.join(dir,'index.json'),JSON.stringify([...cases,...looks].map(c=>c.name)));
`,OUT,names);
