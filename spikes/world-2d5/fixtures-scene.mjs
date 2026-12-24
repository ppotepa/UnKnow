// The yard with someone walking in it, stage by stage: every buffer of both layers, every map of the light, the finished
// frame, and what a place of the screen answers.
//   node fixtures-scene.mjs OUT [case ...]      (no names: all of them; some names: into an empty folder, for the maps are written anew)
// Compare with `cargo run -p solid --example compare_scene -- OUT`. OUT/scene/index.json lists the cases; each has
// <case>.json and <case>.bin. A map of a light is the same for several cases, so the maps lie in files of their own,
// OUT/scene/maps-*.bin, and a slot that lies in one of them names it: {in, at, n, as}. The finer map of the sun (near) is
// large: it is written at one hour for each camera, elsewhere its key is null and only its lens is told.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...names]=process.argv;if(!OUT){console.error('usage: node fixtures-scene.mjs OUT [case ...]');process.exit(2);}
run(String.raw`
const dir=path.join(OUT,'scene');fs.mkdirSync(dir,{recursive:true});
const W=160,H=100,F=yardWorld(),kw=new Kit();walker(kw);const ks=new Kit();spark(ks);
// where the walker stands so that each camera sees them and their shadow, at two moments
const STANDS={flat:[[-.4,1.1],[1.9,.9]],room:[[-1.2,.2],[-.3,.5]],close:[[1.1,-1.3],[2.1,-.9]]};
const moversOf=(cam,n)=>{const [x,z]=STANDS[cam][n],P=new World();return P.take(kw,{at:[x,0,z],turn:35+n*50,scale:n?1.05:1,thing:0}).take(ks,{at:[x+.35,.8,z+.1],quiet:true,thing:1,part:'flame'});};
const plain={...WORLD_PLAIN,samples:2},STYLES_OF={plain:{},lines:{edges:'all',outline:1.6,ink:.4},soft:{blur:2}};
// name, camera, hour, weather, what differs from the plain style in both layers and in each, and the rest
const cases=[];for(const cam of['flat','room','close'])for(const hour of[6,12,21])for(const style in STYLES_OF)cases.push({name:cam+'-'+hour+'-'+style,cam,hour,weather:'clear',both:STYLES_OF[style],hide:cam==='room'?['roof']:[]});
// larger points, a background made fine and then small, corners that jump, rain, a wall left out, a quick look
cases.push({name:'fine',cam:'room',hour:9,weather:'cloudy',both:{},still:{draw:'fine',lines:50},live:{lines:34,wobble:.5},hide:['front'],standOut:.4},
  {name:'large',cam:'flat',hour:19.5,weather:'rain',both:{lines:50,samples:3},hide:['roof'],standOut:.2},{name:'rough',cam:'flat',hour:15,weather:'fog',both:{},rough:true,hide:[],standOut:0});
const shared={},bytes=a=>Buffer.from(a.buffer,a.byteOffset,a.byteLength);
// one array of a map, written once however many cases have it
const mapped=(file,a)=>{const S=shared[file]||(shared[file]={b:bin(path.join(dir,file)),have:[]});let e=S.have.find(e=>e.b.length===a.byteLength&&Buffer.compare(e.b,bytes(a))===0);if(!e){const copy=a.slice();e={b:bytes(copy),slot:{in:file,...S.b.put('m'+S.have.length,copy)}};S.have.push(e);}return e.slot;};
const lensData=T=>({R:T.R,at:T.at,S:T.S,cx:T.cx,cy:T.cy,dist:T.dist,flat:T.flat,near:T.near,eye:T.eye,toEye:T.toEye,jump:T.jump||0,grid:T.grid||1});
const shadeData=(S,file,kept=true)=>S?{n:S.n,lens:lensData(S.T),key:kept?mapped(file,S.key):null}:null,NEAR_KEPT={flat:12,room:6,close:21};
for(const c of cases){if(!wants(c.name))continue;const b=bin(path.join(dir,c.name+'.bin')),stages={};
  // a stage: the buffers named, as they are now
  const stage=(name,arrays,more={})=>{stages[name]=JSON.parse(JSON.stringify(more));for(const k in arrays)stages[name][k]=b.put(name+'.'+k,arrays[k].slice());};
  const still={...plain,...c.both,...c.still},live={...plain,...c.both,...c.live},standOut=c.standOut??.3,camera=YARD_CAMERAS[c.cam],inside=!!camera.eye,V=new View(W,H),A=V.still,B=V.live;
  V.styled({still,live,standOut,palettes:[{use:'none'},{use:'none'}]},{rough:!!c.rough});V.setWorld(F,{hour:c.hour,weather:c.weather},{hide:c.hide,inside});V.look(camera);
  const sizes=L=>({W:L.W,H:L.H,point:L.point,q:L.q,K:L.K,GW:L.GW,GH:L.GH,w:L.w,h:L.h,lens:lensData(L.T)});
  // the steps of draw.js tell when a stage is reached
  A.outline=function(...a){const used=a.length>4;if(used)stage('still.used',{key:a[4],ids:a[5]});else stage('still.fill',{key:this.key,ids:this.ids});Layer.prototype.outline.apply(this,a);if(used)stage('still.corners',{zn:this.Zn});else stage('still.outline',{z:this.Z,part:this.part});};
  B.outline=function(...a){stage('live.fill',{key0:this.key0,ids0:this.ids0},{boxes:this.boxes});Layer.prototype.outline.apply(this,a);stage('live.outline',{z:this.Z,part:this.part});};
  V.draw(null);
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
    moments.push({answers,own:shadeData(V.own,'maps-lamps.bin'),touchedStill:A.touched,touchedLive:B.touched,bodies:B.bodies,sunny:P.lumps.map(L=>!!L.sun),stand:STANDS[c.cam][m],turn:35+m*50,scale:m?1.05:1,clock:m*.7,asked,
      lamps:V.lamps.map(l=>l.live?{bit:l.bit,live:l.live.map(S=>({who:P.lumps.indexOf(S.who),...shadeData(S,'maps-lamps.bin')}))}:null)});}
  const seen=seenIn([A,B],moversOf(c.cam,0));stage('seen',{still:seen.pictures[0],live:seen.pictures[1],movers:seen.pictures[2]},{skins:seen.skins});
  const out={...c,W,H,camera,inside,rough:!!c.rough,styles:{still,live},standOut,span:V.span,light:V.light,sizes:{still:sizes(A),live:sizes(B)},
    lamps:V.lamps.map(l=>({p:l.p,color:l.color,reach:l.reach,strength:l.strength,when:l.when,k:l.k,maps:l.maps?l.maps.map(S=>shadeData(S,'maps-lamps.bin')):null})),
    sunMap:shadeData(V.sunMap,'maps-sun.bin'),skyMap:shadeData(V.skyMap,'maps-sun.bin'),near:shadeData(V.near,'maps-near.bin',NEAR_KEPT[c.cam]===c.hour),stages,moments};
  b.done();fs.writeFileSync(path.join(dir,c.name+'.json'),JSON.stringify(out));console.log(c.name,V.lamps.length,'lamps, bodies',JSON.stringify(moments.map(m=>[m.bodies,m.lamps.map(l=>l?l.live.length:0).join('')])));}
for(const f in shared)shared[f].b.done();
if(wants(''))fs.writeFileSync(path.join(dir,'index.json'),JSON.stringify(cases.map(c=>c.name)));
`,OUT,names);
