// Pictures without a browser. node shot.mjs OUT.png [scene | kind | sheet] [json]
//   node shot.mjs out.png scene '{"camera":{"yaw":20},"light":{"hour":21}}'     the scene of town.js, with what the json changes
//   node shot.mjs out.png house '{"walls":"stone","camera":{"pitch":20},"seeds":4}'  one kind of thing on plain ground: settings of the kind and seed, camera, light, seeds (how many side by side), hide:["roof"], person:false, size:[W,H]
//   node shot.mjs out.png sheet '{"of":"things"}'                              all kinds of a group, side by side
// TIMES=1 tells how long each step took.
import fs from 'node:fs';import zlib from 'node:zlib';import {fileURLToPath} from 'node:url';
const dir=fileURLToPath(new URL('.',import.meta.url));
// All files as one function, for speed; gives back a way to run a line inside it.
export function load(more=''){globalThis.ImageData=class{constructor(a,b,c){if(typeof a==='number'){this.width=a;this.height=b;this.data=new Uint8ClampedArray(a*b*4);}else{this.data=a;this.width=b;this.height=c;}}};let src='';
  for(const [,f] of fs.readFileSync(dir+'index.html','utf8').matchAll(/<script src="([^"]+)\.js"/g))if(!/(^|\/)page$/.test(f)){const p=dir+f+'.js';if(!fs.existsSync(p)){console.error('missing',f);continue;}src+='\n//# '+f+'\n'+fs.readFileSync(p,'utf8').replace("'use strict';",'');}
  return new Function('want','what','times',`'use strict';${src}\n${more}`);}
export function png(data,W,H){const raw=Buffer.alloc((W*4+1)*H);for(let y=0;y<H;y++){raw[y*(W*4+1)]=0;Buffer.from(data.buffer,data.byteOffset+y*W*4,W*4).copy(raw,y*(W*4+1)+1);}
  const crc=b=>zlib.crc32(b)>>>0,chunk=(t,d)=>{const n=Buffer.alloc(4),e=Buffer.alloc(4),b=Buffer.concat([Buffer.from(t),d]);n.writeUInt32BE(d.length);e.writeUInt32BE(crc(b));return Buffer.concat([n,b,e]);},h=Buffer.alloc(13);h.writeUInt32BE(W,0);h.writeUInt32BE(H,4);h[8]=8;h[9]=6;return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk('IHDR',h),chunk('IDAT',zlib.deflateSync(raw,{level:6})),chunk('IEND',Buffer.alloc(0))]);}
if(process.argv[1]&&fileURLToPath(import.meta.url)===fs.realpathSync(process.argv[1])){const [,,out,what='scene',json='{}']=process.argv;
  const r=load(`const t0=performance.now(),q=want,size=q.size||(what==='scene'?[1200,760]:[960,640]);let s;Object.assign(TUNE,q.style||{});
    const who=(x,z,o={})=>({person:{...someone(4)},action:'idle',at:[x,z],turn:20,...o});
    if(what==='scene'){s={...SCENES[q.scene||'street']()};}
    else{const own=Object.fromEntries(Object.entries(q).filter(([k])=>!['camera','light','seeds','hide','size','person','of','style','gap'].includes(k)));
      const list=what==='sheet'?Object.values(KINDS_OF).filter(K=>K.group===(q.of||'things')).map(K=>({kind:K.name})):Array.from({length:q.seeds||1},(_,i)=>({kind:what,...own,seed:(own.seed||1)+i}));
      const boxes=list.map(t=>{const k=solidOf(t);let lo=[1e9,1e9],hi=[-1e9,-1e9],top=0;for(let n=0;n<k.nv;n++){lo[0]=Math.min(lo[0],k.v[n*8]);hi[0]=Math.max(hi[0],k.v[n*8]);lo[1]=Math.min(lo[1],k.v[n*8+2]);hi[1]=Math.max(hi[1],k.v[n*8+2]);top=Math.max(top,k.v[n*8+1]);}return {lo,hi,top};});
      const gap=q.gap??.7,cols=what==='sheet'?Math.ceil(Math.sqrt(list.length*1.8)):list.length>5?Math.ceil(list.length/2):list.length;let z=0,wide=0,high=0;const things=[];for(let r=0;r*cols<list.length;r++){const row=list.slice(r*cols,r*cols+cols),bx=boxes.slice(r*cols,r*cols+cols),W=bx.reduce((a,b)=>a+b.hi[0]-b.lo[0]+gap,-gap);let x=-W/2,d=0;row.forEach((t,i)=>{things.push({...t,at:[x-bx[i].lo[0],z-bx[i].hi[1]]});x+=bx[i].hi[0]-bx[i].lo[0]+gap;d=Math.max(d,bx[i].hi[1]-bx[i].lo[1]);high=Math.max(high,bx[i].top);});wide=Math.max(wide,W);z+=d+gap+1.2;}
      s={ground:{},things,people:q.person===false?[]:[who(-wide/2-.6,.35)],camera:{at:[-.4,high*.4,(z-1.2)/2-1],yaw:0,pitch:45,span:Math.max((wide+2.6)*size[1]/size[0],high+z*.75+1.4),fov:0},light:{hour:15,weather:'clear'}};}
    Object.assign(s.camera,q.camera||{});s.light={...s.light,...q.light};const P=new Picture(...size),t1=performance.now(),F=worldOf(s),t2=performance.now();P.setWorld(F,s.light,{hide:q.hide||s.hide||[],inside:!!s.camera.eye});const t3=performance.now();P.look(s.camera);P.drawStill();const t4=performance.now();if(s.people?.length)P.drawLive(folkAt(s.people.map(p=>({...p,at:p.at})),q.clock||0));const t5=performance.now();
    if(times)console.log('triangles',F.nt,'things ms',Math.round(t2-t1),'shadows',Math.round(t3-t2),'picture',Math.round(t4-t3),'people',Math.round(t5-t4));return {d:P.out,w:P.W,h:P.H};`)(JSON.parse(json),what,!!process.env.TIMES);
  fs.writeFileSync(out,png(new Uint8Array(r.d),r.w,r.h));}
