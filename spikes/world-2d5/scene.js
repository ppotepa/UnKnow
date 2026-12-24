'use strict';
// ---------------------------------------------------------------- a scene: plain data, and the world made from it
// {ground:{...}, things:[{kind, at:[x,z] or [x,y,z], turn, seed, ...settings of its kind}], people:[...], camera:{...}, light:{hour,weather,haze}}
// A thing with `inside:n` stands in the house that is things[n]: its place is counted from the middle of that house.
const solids=new Map();
const wholeOf=t=>({...plainOf(t.kind),...t});
// The triangles of a thing; the same description is made once. A door is a part by itself, so whether it is open does not matter here.
function solidOf(t){const K=KINDS_OF[t.kind];if(!K)throw new Error('no kind '+t.kind);const {at,turn,inside,live,guest,...d}=wholeOf(t);if(typeof partsOf==='function'&&partsOf(t).length)delete d.open;const key=JSON.stringify(d);let k=solids.get(key);if(!k){k=new Kit();K.make(k,d,drawing(d.seed||1));if(solids.size>400)solids.delete(solids.keys().next().value);solids.set(key,k);}return k;}
function placeOf(scene,t){const p=t.at.length===3?t.at:[t.at[0],0,t.at[1]];if(t.inside==null)return {at:p,turn:t.turn||0};const h=scene.things[t.inside],a=placeOf(scene,h),q=app(ry(a.turn*RAD),p);return {at:add(a.at,q),turn:a.turn+(t.turn||0)};}
// Where things stand nothing grows: circles that cover the feet of all of them.
function feetOf(scene){const out=[];for(const t of scene.things){if(t.inside!=null||!KINDS_OF[t.kind]||KINDS_OF[t.kind].group==='nature')continue;const k=solidOf(t),{at,turn}=placeOf(scene,t);let x0=1e9,x1=-1e9,z0=1e9,z1=-1e9;for(let q=0;q<k.nv*8;q+=8)if(k.v[q+1]<.5){x0=Math.min(x0,k.v[q]);x1=Math.max(x1,k.v[q]);z0=Math.min(z0,k.v[q+2]);z1=Math.max(z1,k.v[q+2]);}
    if(x1<x0||x1-x0<.6)continue;const r=Math.max(.35,Math.min(x1-x0,z1-z0)/2),nx=Math.max(1,Math.ceil((x1-x0)/r/1.6)),nz=Math.max(1,Math.ceil((z1-z0)/r/1.6));for(let a=0;a<nx;a++)for(let b=0;b<nz;b++){const p=app(ry(turn*RAD),[nx>1?mix(x0+r*.8,x1-r*.8,a/(nx-1)):(x0+x1)/2,0,nz>1?mix(z0+r*.8,z1-r*.8,b/(nz-1)):(z0+z1)/2]);out.push({at:[+(p[0]+at[0]).toFixed(2),+(p[2]+at[2]).toFixed(2)],r:+r.toFixed(2)});}}return out;}
function worldOf(scene,into=new World(),without=null){into.clear();if(scene.ground&&KINDS_OF.ground){const d={...plainOf('ground'),...scene.ground,calm:[...(scene.ground.calm||[]),...feetOf(scene)]},key='ground'+JSON.stringify(d);let k=solids.get(key);if(!k){k=new Kit();KINDS_OF.ground.make(k,d,drawing(d.seed||1));solids.set(key,k);}into.take(k,{ground:true});}
  // what stands still first, then all that can be used (use.js), so that a renderer can tell them apart. without: a set of things that are left out now, '3', or for a part of one '3.door', or '3.' for one whose light stays
  const later=[],can=typeof usable==='function'?usable:()=>false;
  scene.things.forEach((t,i)=>{if(without?.has(i+''))return;const {at,turn}=placeOf(scene,t),set={at,turn,thing:i,airy:KINDS_OF[t.kind].group==='nature'};if(can(t))later.push([t,set]);
    else{const n=into.lamps.length;into.take(solidOf(t),set);
    // a house with things in it: they bring their own fire, and day comes in through each window
    if(t.kind==='house'&&scene.things.some(q=>q.inside===i)){into.lamps=into.lamps.filter((l,k)=>k<n||l.when!=='always');const P=housePlan(wholeOf(t));for(const s in P.sides)for(const h of P.sides[s][0].holes){if(h.what!=='window')continue;const q=holeAt(P,s,h),a=q.turn*RAD,p=[q.p[0]-Math.sin(a)*(P.wall+.3),(h.y0+h.y1)/2+.15,q.p[2]-Math.cos(a)*(P.wall+.3)];into.lamps.push({p:add(at,app(ry(turn*RAD),p)),color:[.72,.78,.9],reach:4.6,strength:.62,when:'day'});}}}
    for(const p of partsAt(scene,i))later.push([p.t,p.set]);});
  // what is left out still gives its light
  for(const [t,set] of later){const k=solidOf(t);into.take(without?.has(set.thing+'.'+set.part)||without?.has(set.thing+'.')&&!set.part?{lamps:k.lamps,nv:0,nt:0,v:k.v,i:k.i,mats:[],parts:[]}:k,{...set,use:true});}return into;}
// The parts of a thing that live by themselves, as its door: each with its place in the world.
function partsAt(scene,i){const t=scene.things[i];if(typeof partsOf!=='function')return [];const {at,turn}=placeOf(scene,t);return partsOf(t).map(({name,...p})=>({t:p,set:{at:add(at,app(ry(turn*RAD),p.at)),turn:turn+(p.turn||0),thing:i,part:name}}));}
// What moves at a moment: the people, and things that are just being used: [{thing, part, t}], t the thing as it is now.
// While a thing moves, or is being carried off, worldOf leaves it out (without) and it is drawn here.
function moversAt(scene,people,moving,clock){const W=folkAt(people,clock);for(const m of moving||[]){const parts=m.part?partsAt({...scene,things:scene.things.map((u,i)=>i===m.thing?m.t:u)},m.thing).filter(p=>p.set.part===m.part):[{t:m.t,set:{...placeOf(scene,m.t),thing:m.thing}}];for(const p of parts)W.take(solidOf(p.t),{...p.set,use:true,quiet:!!m.quiet});}return W;}
// Flames never stand still: all burning things as they are at a moment, for moversAt, and the names worldOf leaves out for them.
const FLICKER=8; // shapes a second
function burning(scene,clock){const list=[],without=new Set();scene.things.forEach((t,i)=>{if(typeof partsOf!=='function')return;const now=(Math.floor(clock*FLICKER)+i*3)%8,own=t.lit!=='no';
    if(own)for(const p of partsOf(t))if(p.kind==='fire'&&p.lit!=='no'){list.push({quiet:true,thing:i,part:p.name,t:{...t,flicker:now}});without.add(i+'.'+p.name);}
    if(own&&t.kind!=='fire'&&KINDS_OF[t.kind]?.range.flicker&&usable(t)&&!partsOf(t).length){list.push({quiet:true,thing:i,t:{...t,flicker:now}});without.add(i+'.');}});return {list,without};}
