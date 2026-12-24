// A check of every kind of thing and every ready scene, without a browser. node check.mjs [faults.txt]
// One line for each kind, then the faults and the notes. Exit code 1 when there is a fault. A path given: the lists are written there too.
import fs from 'node:fs';import os from 'node:os';import {load} from './shot.mjs';

// is something else keeping the machine busy? then slow making is only noted
const ticks=()=>os.cpus().reduce((a,c)=>{const t=Object.values(c.times).reduce((x,y)=>x+y,0);return [a[0]+c.times.idle,a[1]+t];},[0,0]);
const a=ticks();await new Promise(r=>setTimeout(r,500));const b=ticks(),busy=1-(b[0]-a[0])/(b[1]-a[1]||1)>.35;

const run=load(`const {busy}=want,SEEDS=12,faults=[],notes=[],lines=[],started=performance.now();
const SPECIAL={beehive:6500,stall:6500,crate:7500,fence:7500,well:6500,cart:6500,pots:6500},TREES=['oak','birch','pine','apple','tree'],OUT=['nature','houses','things'];
const budget=(n,K,d)=>n==='ground'?30000:n==='hedge'?Math.max(3000,1200*d.long):TREES.includes(n)?14000:K.group==='houses'?40000:SPECIAL[n]??4500;
// settings drawn at random from a kind's own lists, the same on every run
function settings(n,seed){const K=KINDS_OF[n],d={...plainOf(n),seed},r=drawing(seed*101+[...n].reduce((s,c)=>s*31+c.charCodeAt(0)|0,7)%9973);
  for(const k in K.range){const [,,min,max,step]=K.range[k],m=Math.round((max-min)/step);d[k]=+(min+step*Math.min(m,r()*(m+1)|0)).toFixed(4);}
  for(const k in K.choose)d[k]=r.of(K.choose[k][2]);
  if(n==='ground')Object.assign(d,{paths:[{pts:[[-30,2],[0,r.in(0,3)],[30,1]],wide:r.in(1,3),kind:r.of(['earth','cobble'])}],yards:[{at:[r.in(-6,6),r.in(-6,0)],r:r.in(1,4),kind:r.of(['earth','cobble','flags'])}],calm:[{at:[r.in(-5,5),r.in(-5,5)],r:r.in(.3,1.5)}]});
  return d;}
const build=(n,d)=>{const k=new Kit(),t=performance.now();KINDS_OF[n].make(k,d,drawing(d.seed||1));return [k,performance.now()-t];};
const differs=(p,q)=>{if(p.nv!==q.nv||p.nt!==q.nt)return true;for(let i=0;i<p.nv*8;i++)if(p.v[i]!==q.v[i]&&!(p.v[i]!==p.v[i]&&q.v[i]!==q.v[i]))return true;for(let i=0;i<p.nt*3;i++)if(p.i[i]!==q.i[i])return true;for(let i=0;i<p.nt;i++)if(p.tm[i]!==q.tm[i])return true;return false;};
function broken(k){for(let i=0;i<k.nv*8;i++)if(!Number.isFinite(k.v[i]))return 'NaN or infinite number in vertex '+(i>>3)+(i%8>2&&i%8<6?' (normal)':'');
  for(let i=0;i<k.nt*3;i++)if(!(k.i[i]>=0&&k.i[i]<k.nv))return 'index out of range in triangle '+(i/3|0);
  for(let t=0;t<k.nt;t++){const m=k.mats[k.tm[t]];if(!m||m.c.length!==3||!m.c.every(Number.isFinite))return 'bad material on triangle '+t+' of part '+k.parts[k.tp[t]];if(k.tp[t]>=k.parts.length)return 'bad part on triangle '+t;}return '';}
// parts that neither stand on the ground nor touch (boxes within 2 cm) a part that does
function loose(k){const B=k.parts.map(()=>[1e9,1e9,1e9,-1e9,-1e9,-1e9]);for(let t=0;t<k.nt;t++){const b=B[k.tp[t]];for(let c=0;c<3;c++){const o=k.i[t*3+c]*8;for(let j=0;j<3;j++){const v=k.v[o+j];if(v<b[j])b[j]=v;if(v>b[j+3])b[j+3]=v;}}}
  const held=B.map(b=>b[1]<=.02),todo=held.map((h,i)=>h?i:-1).filter(i=>i>=0);while(todo.length){const p=B[todo.pop()];B.forEach((q,i)=>{if(!held[i]&&q[0]<=1e8&&[0,1,2].every(j=>q[j]<=p[j+3]+.02&&q[j+3]>=p[j]-.02)){held[i]=true;todo.push(i);}});}
  return k.parts.filter((n,i)=>!held[i]&&B[i][0]<1e8).map(n=>n.replace(/\\|$/,''));}
const told=d=>{const {kind,seed,paths,yards,calm,...rest}=d;return 'seed '+seed+' '+JSON.stringify(rest);};
for(const n in KINDS_OF){const K=KINDS_OF[n],times=[],seen=new Map();let most=0,low=1e9,high=-1e9,count=0,floating=new Set();
  const fault=(what,d)=>{const s=seen.get(what.kind);if(s){s.n++;return;}seen.set(what.kind,{n:1,text:what.text,d});};
  for(let seed=1;seed<=SEEDS;seed++){const d=settings(n,seed);try{
      const [k,ms]=build(n,d),[again]=build(n,d);times.push(ms);most=Math.max(most,k.nt);count++;
      const bad=broken(k);if(bad){fault({kind:'broken',text:bad},d);continue;}
      if(!k.nt)fault({kind:'empty',text:'no triangles'},d);
      if(differs(k,again))fault({kind:'unstable',text:'the same description gives other triangles'},d);
      if(seed<=3&&K.group!=='goods'){const [other]=build(n,{...d,seed:seed+100});if(!differs(k,other))fault({kind:'same',text:'another seed (+100) gives the same triangles'},d);}
      const top=budget(n,K,d);if(k.nt>top)fault({kind:'budget',text:k.nt+' triangles, budget '+Math.round(top)},d);
      if(OUT.includes(K.group)){let y=1e9;for(let q=1;q<k.nv*8;q+=8)if(k.v[q]<y)y=k.v[q];low=Math.min(low,y);high=Math.max(high,y);
        if(y>.01)fault({kind:'floats',text:'lowest point '+(y*100).toFixed(1)+' cm over the ground'},d);if(y<-.35)fault({kind:'sunk',text:'lowest point '+(-y*100).toFixed(1)+' cm under the ground'},d);}
      if(n!=='ground')for(const p of loose(k))floating.add(p);
    }catch(e){fault({kind:'error',text:'error: '+e.message+' | '+String(e.stack).split('\\n')[1]?.trim()},d);}}
  times.sort((x,y)=>x-y);const med=times[times.length>>1]||0;
  if(med>150)(busy?notes:faults).push(n+': median making time '+Math.round(med)+' ms');
  for(const s of seen.values())faults.push(n+': '+s.text+' ('+s.n+' of '+SEEDS+' draws; first: '+told(s.d)+')');
  if(floating.size)notes.push(n+': parts touching nothing that stands: '+[...floating].slice(0,8).join(', ')+(floating.size>8?' and '+(floating.size-8)+' more':''));
  lines.push(n.padEnd(14)+String(K.group).padEnd(11)+String(count).padStart(3)+' draws  most '+String(most).padStart(6)+' triangles  '+med.toFixed(0).padStart(4)+' ms'+(low<1e8?'  lowest '+(low*100).toFixed(0)+'..'+(high*100).toFixed(0)+' cm':'')+(seen.size?'  FAULTS '+seen.size:''));}
// ---- the ready scenes: they build, survive being saved as text, and their people do known things
for(const name in SCENES){try{const s=SCENES[name]();solids.clear();const t=performance.now(),A=worldOf(s),ms=performance.now()-t,copy=JSON.parse(JSON.stringify(s));solids.clear();const B=worldOf(copy);
    if(differs(A,B))faults.push('scene '+name+': saved as text and read back it gives other triangles');
    const bad=broken({...A,parts:A.partTag});if(bad)faults.push('scene '+name+': '+bad);
    for(const p of s.people||[])if(!ACTIONS[p.action||'idle'])faults.push('scene '+name+': unknown action '+p.action);
    lines.push(('scene '+name).padEnd(25)+String(A.nt).padStart(8)+' triangles  '+ms.toFixed(0).padStart(5)+' ms  '+(s.people?.length||0)+' people');}
  catch(e){faults.push('scene '+name+': error: '+e.message+' | '+String(e.stack).split('\\n')[1]?.trim());}}
return {lines,faults,notes,seconds:(performance.now()-started)/1000};`);

const {lines,faults,notes,seconds}=run({busy});
const lists=['FAULTS ('+faults.length+')',...faults,'','NOTES ('+notes.length+')',...notes].join('\n');
console.log(lines.join('\n')+'\n\n'+lists+'\n\n'+seconds.toFixed(1)+' s'+(busy?' (machine busy: slow making is only noted)':''));
if(process.argv[2])fs.writeFileSync(process.argv[2],lists+'\n');
process.exit(faults.length?1:0);
