// The first fixtures: the shared arithmetic, every kind of thing as a solid, and the yard seen through a lens.
//   node fixtures.mjs OUT [--small] [math] [kinds] [yard]      (no names: all of them; --small: 3 seeds of each kind only)
// Compare with `cargo run -p solid --example compare_yard -- OUT` and `cargo run -p scenery --example compare -- OUT`.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv,small=rest.includes('--small'),names=rest.filter(a=>a!=='--small');if(!OUT){console.error('usage: node fixtures.mjs OUT [math] [kinds] [yard]');process.exit(2);}
run(String.raw`
const SMALL=${small};
if(wants('math')){const out=[];
  for(let i=0;i<4000;i++){const n=i<2000?i*.37-200:hash(i)*2e5-1e5;out.push(['hash',n,hash(n)]);}
  for(let i=0;i<4000;i++){const x=hash(i*1.1)*400-200,y=hash(i*2.3+5)*400-200;out.push(['noise',x,y,noise(x,y)]);}
  for(const seed of[1,2,3,7,12,40.5]){const r=drawing(seed);for(let i=0;i<40;i++)out.push(['draw',seed,i,r()]);}
  for(let i=0;i<400;i++){const x=hash(i*9.1)*40-20;out.push(['sin',x,Math.sin(x)],['cos',x,Math.cos(x)],['tan',x*.07,Math.tan(x*.07)],['exp',x*.3,Math.exp(x*.3)],['pow',Math.abs(x)+.01,hash(i)*3,Math.pow(Math.abs(x)+.01,hash(i)*3)],['atan2',x,hash(i)*4-2,Math.atan2(x,hash(i)*4-2)],['hypot',x,hash(i)*9,Math.hypot(x,hash(i)*9)],['log2',Math.abs(x)+.01,Math.log2(Math.abs(x)+.01)],['round',x,Math.round(x)],['fixed',x,+x.toFixed(2)]);}
  for(const x of[-2.5,-1.5,-.5,.5,1.5,2.5,.125,-.125,1.005,2.675])out.push(['round',x,Math.round(x)],['fixed',x,+x.toFixed(2)]);
  fs.writeFileSync(path.join(OUT,'math.txt'),out.map(l=>l.join(' ')).join('\n')+'\n');console.log('math',out.length,'lines');}

if(wants('kinds')){const dir=path.join(OUT,'kinds');fs.mkdirSync(dir,{recursive:true});let total=0;const list=[];
  for(const K of Object.values(KINDS_OF)){const plain=plainOf(K.name),ds=[];
    for(let s=1;s<=(SMALL?3:12);s++)ds.push({...plain,seed:s});
    for(const c in SMALL?{}:K.choose)for(const v of K.choose[c][2])if(v!==plain[c])for(const s of[1,2])ds.push({...plain,[c]:v,seed:s});
    for(const c in SMALL?{}:K.range)for(const v of[K.range[c][2],K.range[c][3]])if(v!==plain[c])ds.push({...plain,[c]:v,seed:1});
    const b=bin(path.join(dir,K.name+'.bin')),cases=[];
    ds.forEach((d,n)=>{const k=new Kit();try{K.make(k,d,drawing(d.seed||1));}catch(e){cases.push({d,error:e.message});return;}cases.push({d,...meshOf(k,b,'c'+n),...(K.parts?{partsOf:K.parts(d)}:{})});});
    b.done();fs.writeFileSync(path.join(dir,K.name+'.json'),JSON.stringify({kind:K.name,group:K.group,label:K.label,range:K.range,choose:K.choose,parts:!!K.parts,bareParts:K.parts?[1,2,3].map(s=>K.parts({kind:K.name,seed:s})):null,cases}));total+=cases.length;list.push(K.name);}
  fs.writeFileSync(path.join(dir,'index.json'),JSON.stringify(list));console.log('kinds',list.length,'cases',total);}

if(wants('yard')){const dir=path.join(OUT,'yard');fs.mkdirSync(dir,{recursive:true});const b=bin(path.join(dir,'mesh.bin')),out={};
  for(const [name,f] of Object.entries(want.yard)){const k=new Kit();f(k);out[name]=meshOf(k,b,name);}
  // the world of the yard and what a lens sees of it
  const F=yardWorld();
  out.world={nv:F.nv,nt:F.nt,v:b.put('world.v',F.v.subarray(0,F.nv*8)),i:b.put('world.i',F.i.subarray(0,F.nt*3)),tm:b.put('world.tm',F.tm.subarray(0,F.nt)),tp:b.put('world.tp',F.tp.subarray(0,F.nt)),partTag:F.partTag,lamps:F.lamps,lo:F.lo,hi:F.hi,useFrom:F.useFrom>=1e9?-1:F.useFrom,
    lumps:F.lumps.map(L=>({t0:L.t0,t1:L.t1,v0:L.v0,v1:L.v1,lo:L.lo,hi:L.hi,ground:L.ground,thing:L.thing,airy:L.airy,use:L.use,part:L.part,quiet:L.quiet})),bases:F.mats.map(m=>m.base)};
  const cams=YARD_CAMERAS;
  out.fills=[];const W=160,H=100;
  for(const [name,c] of Object.entries(cams))for(const jump of[0,.5]){if(jump&&name!=='room')continue;const T=lens(c,W,H,2);if(jump){T.jump=jump;T.grid=2;}const key=new Float32Array(W*2*H*2).fill(-1e9),ids=new Int32Array(W*2*H*2).fill(-1),hide=p=>F.partTag[p]==='roof';
    const t=fill(F,T,W*2,H*2,key,ids,0,name==='low'?hide:null),id=name+(jump?'-jump':'');
    out.fills.push({name:id,camera:c,w:W*2,h:H*2,k:2,jump,grid:jump?2:1,hideRoof:name==='low',touched:t,key:b.put(id+'.key',key),ids:b.put(id+'.ids',ids),lens:{R:T.R,at:T.at,S:T.S,cx:T.cx,cy:T.cy,dist:T.dist,flat:T.flat,eye:T.eye,toEye:T.toEye},
      probe:[[10.5,20.5],[160.5,100.5],[300.5,180.5]].map(([x,y])=>{const o=[0,0,0],kk=key[(y|0)*W*2+(x|0)];return kk<-1e8?null:[x,y,kk,...T.place(x,y,kk,o),T.depth(kk)];})});}
  out.index=b.done();fs.writeFileSync(path.join(dir,'mesh.json'),JSON.stringify(out));console.log('yard',Object.keys(out).length-1,'parts,',out.fills.length,'fills');}
`,OUT,names);
