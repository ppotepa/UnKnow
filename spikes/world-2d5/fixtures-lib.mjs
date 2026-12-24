// What the scripts that write fixtures share. A fixture is what the mock-up makes, written out so that the Rust crates
// `solid` and `scenery` can be compared with it: numbers kept in 32 bits are written as they are kept, and a `.json`
// beside each `.bin` says what lies where. Each script is `node fixtures-<what>.mjs OUT [names]`, OUT a folder outside
// the repository. To add fixtures, add a script of your own beside this one; do not grow another script.
import fs from 'node:fs';import path from 'node:path';import {load} from './shot.mjs';

// One file of arrays: put(name, typedArray) appends and gives the slot {at, n, as}; done() writes the file.
export function bin(file){const parts=[],index={};let at=0;return {put(name,a){const b=Buffer.from(a.buffer,a.byteOffset,a.byteLength);index[name]={at,n:a.length,as:a.constructor.name};parts.push(b);at+=b.length;return index[name];},
  done(){fs.writeFileSync(file,Buffer.concat(parts));return index;}};}

// Source put before a script's own: how a mesh is written, and the yard (the scene of plain solids that the parts of
// `solid` are compared on; the same yard is built in Rust in crates/solid/src/yard.rs, change both together).
export const HELP=String.raw`
const {fs,path,OUT,wants,bin}=want;
// Where a texture is asked: places on the surface, two sizes of a point.
const ASK=[];for(let i=0;i<24;i++)ASK.push([hash(i*3.3+1)*3-1,hash(i*7.7+2)*3-1,i%2?.02:.002]);
const texOf=(k,n)=>{const m=k.mats[n];if(!m.tex)return null;return ASK.map(([u,w,px])=>{const q={m:n,l:0,px,x:u*1.3,y:.2,z:w*.7};m.tex(u,w,q);return [q.l,q.m];});};
// A kit as plain data, its arrays into the file b.
const meshOf=(k,b,name)=>({nv:k.nv,nt:k.nt,v:b.put(name+'.v',k.v.subarray(0,k.nv*8)),i:b.put(name+'.i',k.i.subarray(0,k.nt*3)),tm:b.put(name+'.tm',k.tm.subarray(0,k.nt)),tp:b.put(name+'.tp',k.tp.subarray(0,k.nt)),
  mats:k.mats.map((m,n)=>({c:m.c,kind:m.kind,weight:m.weight??1,glow:m.glow||0,always:!!m.always,through:!!m.through,tex:texOf(k,n)})),parts:k.parts,tagOf:k.parts.map((_,i)=>k.tagOf[i]||''),lamps:k.lamps});

// A yard of plain solids: every tool of the kit and every texture once, small enough to read. The same yard is built
// in Rust (crates/solid/src/yard.rs); change both together.
function yard(k){const wood=k.mat('#80593a','wood',TEX.wood({board:.14,long:1.1,seed:2})),joint=k.mat('#5b574f','stone'),stone=k.mat('#958e80','stone',TEX.stone({joint,seed:3})),plaster=k.mat('#cdbf9f','plaster',TEX.plaster({seed:1})),tile=k.mat('#9a4f38','tile',TEX.tiles({seed:4})),straw=k.mat('#b59a52','thatch',TEX.thatch({seed:5})),
    dye=k.mat('#46648a','cloth'),cloth=k.mat('#9a463c','cloth',TEX.cloth({stripe:.12,to:dye,seed:6})),leaf=k.mat('#4f7a3a','leaf',TEX.rough({size:.09,much:.3,seed:7})),iron=k.mat('#59585a','metal'),glass=k.mat('#9fc4d8','glass'),flame=k.mat('#ffc860','glow',null,{glow:1,always:true}),pane=k.mat('#f2d27a','glass',null,{glow:.8}),
    both2=k.mat('#7a6a55','earth',both(TEX.rough({size:.3,seed:8}),TEX.plaster({stains:.5,seed:9})));
  k.box('floor',stone,[0,-.2,0],[9,.2,7]);
  k.at([-2.5,0,-2],0,()=>{k.tag('front',()=>k.wall('wall',plaster,-2,2,0,2.6,.3,[{x0:-1.4,x1:-.5,y0:0,y1:2},{x0:.4,x1:1.3,y0:1,y1:1.9}],{mats:{back:both2,edge:wood}}));
    k.face('pane',pane,[[.4,1,-.15],[1.3,1,-.15],[1.3,1.9,-.15],[.4,1.9,-.15]]);
    k.tag('roof',()=>k.sheet('roof',tile,4,6,(s,t)=>[mix(-2.2,2.2,t),2.6+Math.sin(s*Math.PI)*.9,mix(.4,-1.6,s)],{out:[0,1,0]}));
    k.tag('roof',()=>k.sheet('thatch',straw,3,5,(s,t)=>[mix(-2.2,2.2,t),2.62+s*.3,mix(.45,.9,s)],{uv:(s,t)=>[t*4.4,s*.6]}));});
  k.at([1.5,0,-1],[0,30,0],()=>{k.box('chest',wood,[0,0,0],[.9,.5,.5],{taper:[1,.8],mats:{top:iron},shift:.3});k.beam('rail',wood,[-.6,.7,0],[.6,.9,.2],.06,.1,{over:.05,up:[0,0,1],mats:{end:iron}});});
  k.at([2.6,0,1.4],[10,-20,5],()=>k.lathe('pot',stone,[0,0,0],[[0,0],[.2,0],[.26,.2],[.26,.2],[.18,.42],[.2,.46],[0,.44]],{sides:10}));
  k.lathe('half',cloth,[-.5,0,1.8],[[.3,0],[.3,.5],[.1,.8]],{sides:6,from:30,to:210});
  k.tube('rope',cloth,[[-3,.9,1.5],[-2,.6,1.9],[-1,.7,1.6],[0,1,1.7]],[.03,.05,.04,.02],{sides:6});
  k.tube('pole',iron,[[3.4,0,-2.4],[3.4,2.4,-2.4]],.05,{sides:7,cap:false});
  k.ball('bush',leaf,[3.2,.6,2.2],[.7,.6,.65],{rows:6,sides:9,bump:d=>1+.25*(noise(d[0]*3+1,d[2]*3+d[1])-.5)});
  k.ball('dome',glass,[-3.4,0,2.4],.5,{rows:4,sides:8,from:0,to:.5});
  k.ball('flame',flame,[3.4,2.5,-2.4],[.08,.14,.08],{rows:4,sides:6});
  k.lamp([3.4,2.5,-2.4],{reach:7,when:'always',strength:.9});k.at([-2.5,0,-2],0,()=>k.lamp([.85,1.45,-.6],{color:[1.2,.9,.5],reach:5}));}
// Who walks in the yard: a body of cloth and a head of skin, and a flame that throws no shadow.
function walker(k){const coat=k.mat('#6e4a68','cloth',TEX.cloth({seed:11})),skin=k.mat('#d9a27c','skin'),hair=k.mat('#3b2a1e','hair');k.tube('body',coat,[[0,.05,0],[0,.8,0],[0,1.35,.02]],[.2,.24,.16],{sides:8});k.ball('head',skin,[0,1.56,.02],[.11,.13,.12],{rows:6,sides:8});k.ball('hair',hair,[0,1.6,0],[.12,.11,.13],{rows:4,sides:8,from:0,to:.55});}
function spark(k){const f=k.mat('#ffd070','glow',null,{glow:1,always:true});k.ball('spark',f,[0,.1,0],[.06,.1,.06],{rows:3,sides:5});}
// The still world of the yard: ground, the yard, a walker taken in as a thing to use, the yard's lamps once more from afar.
function yardWorld(){const ky=new Kit();yard(ky);const kw=new Kit();walker(kw);const F=new World();const slab=new Kit();slab.box('ground',slab.mat('#6f7d4f','grass'),[0,-.25,0],[40,.05,40]);
  F.take(slab,{ground:true});F.take(ky,{at:[.5,0,-.5],turn:15,thing:0});F.take(kw,{at:[1,0,1.5],turn:200,scale:1.1,thing:1,use:true});F.take({lamps:ky.lamps,nv:0,nt:0,v:ky.v,i:ky.i,mats:[],parts:[]},{at:[20,0,20],thing:2});return F;}
// The cameras the yard is looked at with: three flat ones, two with an eye.
const YARD_CAMERAS={flat:{at:[.5,.6,0],yaw:25,pitch:45,span:9,fov:0},low:{at:[.5,.8,0],yaw:-40,pitch:18,span:7,fov:0,roll:4},far:{at:[.5,1,0],yaw:150,pitch:30,span:8,fov:35},room:{eye:[1.2,1.5,2.6],at:[-1.5,1.2,-2],fov:62},close:{eye:[1.6,1.1,-.2],at:[1.5,.3,-1],fov:70,roll:-6}};
want.yard={yard,walker,spark};

`;

// Runs a script's source inside the mock-up, after HELP. `names` are the words after OUT on the command line.
export function run(code,OUT,names=[]){fs.mkdirSync(OUT,{recursive:true});const wants=n=>!names.length||names.includes(n);return load(HELP+code+'\nreturn want;')({fs,path,OUT,wants,bin},'',false);}
