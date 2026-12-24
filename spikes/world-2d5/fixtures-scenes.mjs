// Houses furnished, walked through and looked at; the ready scenes and their worlds; what burns and moves in them.
//   node fixtures-scenes.mjs OUT [--small] [rooms] [scenes] [moving] [--without=kind,kind...]      (no names: all of them;
// --small: eight houses and one moment of what moves)
// Compare with `cargo run -p scenery --example compare_scenes -- OUT`. --without: kinds that are taken out of the mock-up
// first, for a crate that does not have them yet; the name of a group stands for its kinds (`things`: those of the street).
// Rooms do without them, scenes lose the things of these kinds. OUT/scenes/index.json says what was left out.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv;if(!OUT){console.error('usage: node fixtures-scenes.mjs OUT [rooms] [scenes] [moving] [--without=kind,kind]');process.exit(2);}
const without=rest.filter(a=>a.startsWith('--without=')).flatMap(a=>a.slice(10).split(',')).filter(Boolean),names=rest.filter(a=>!a.startsWith('--')),small=rest.includes('--small');
run(String.raw`
const SMALL=${small};
const NAMED=${JSON.stringify(without)},LEFT_OUT=Object.values(KINDS_OF).filter(K=>NAMED.includes(K.name)||NAMED.includes(K.group)).map(K=>K.name);const dir=path.join(OUT,'scenes');fs.mkdirSync(dir,{recursive:true});
// the ready scenes as they are described, with everything in them
const TOLD=Object.fromEntries(['street','market','farm','winter'].map(n=>[n,SCENES[n]()]));
for(const k of LEFT_OUT)delete KINDS_OF[k];
fs.writeFileSync(path.join(dir,'index.json'),JSON.stringify({without:LEFT_OUT,kinds:Object.keys(KINDS_OF)}));
const save=(name,v)=>fs.writeFileSync(path.join(dir,name+'.json'),JSON.stringify(v));

if(wants('rooms')){const trades=['home','smith','baker','tailor','tavern','store'],walls=['timber','plaster','stone','log','brick'],houses=[];
  // every trade small, middling and large, poor to rich, one to three storeys
  for(let n=0;n<40;n+=SMALL?5:1){const size=n%3,r=drawing(n*7.7+3),half=x=>Math.round(x*2)/2;houses.push({kind:'house',at:[0,0],seed:1+(r()*900|0),trade:trades[n<4*6?n%6:n<34?0:n%6],wide:half([r.in(5,7),r.in(7,10),r.in(10,14)][(n/6|0)%3]),deep:half([r.in(4.5,5.5),r.in(5.5,7.5),r.in(7,10)][(n/6|0)%3]),storeys:1+size,wealth:Math.round(r()*100),walls:r.of(walls),gable:r.of(['side','front']),age:Math.round(r()*100)});}
  // the least and the most of everything
  if(!SMALL){Object.assign(houses[36],{wide:5,deep:4.5,wealth:0,trade:'home'});Object.assign(houses[37],{wide:14,deep:10,wealth:100,trade:'home'});Object.assign(houses[38],{wide:5,deep:4.5,wealth:20,trade:'tavern'});Object.assign(houses[39],{wide:14,deep:10,wealth:90,trade:'tavern'});}
  save('rooms',houses.map((house,n)=>({house,index:n%4,things:furnish(house,n%4),walk:walkIn(house),cameras:roomCameras(house),scene:roomScene(house)})));console.log('rooms',houses.length);}

// a world as plain data, its arrays into the file b
const worldData=(F,b,name)=>({nv:F.nv,nt:F.nt,v:b.put(name+'.v',F.v.slice(0,F.nv*8)),i:b.put(name+'.i',F.i.slice(0,F.nt*3)),tm:b.put(name+'.tm',F.tm.slice(0,F.nt)),tp:b.put(name+'.tp',F.tp.slice(0,F.nt)),partTag:F.partTag.slice(),lamps:F.lamps.map(l=>({...l})),lo:F.lo.slice(),hi:F.hi.slice(),useFrom:F.useFrom>=1e9?-1:F.useFrom,
  lumps:F.lumps.map(L=>({t0:L.t0,t1:L.t1,v0:L.v0,v1:L.v1,lo:L.lo,hi:L.hi,ground:!!L.ground,thing:L.thing,airy:!!L.airy,use:!!L.use,part:L.part||'',quiet:!!L.quiet})),bases:F.mats.map(m=>m.base)});
const sceneOf=n=>{const s=TOLD[n]||SCENES[n]();return {...s,things:s.things.filter(t=>KINDS_OF[t.kind])};};
if(wants('scenes'))for(const name of Object.keys(SCENES)){const told=TOLD[name]||SCENES[name](),s=sceneOf(name),b=bin(path.join(dir,name+'.bin')),F=worldOf(s);
  save(name,{name,told,left:told.things.length-s.things.length,feet:feetOf(s),world:worldData(F,b,'world')});b.done();console.log(name,s.things.length,'things of',told.things.length,F.nt,'triangles');}

if(wants('moving'))for(const name of['room','tavern','market']){const s=sceneOf(name),b=bin(path.join(dir,name+'-moving.bin')),cases=[];
  for(const clock of SMALL?[.7]:[0,.13,.7,2.31,11.9]){const {list,without}=burning(s,clock);cases.push({clock,moving:list,without:[...without],movers:worldData(moversAt(s,[],list,clock),b,'movers'+clock)});}
  // a door half open, a thing carried off, and the world without them and without what burns
  const free=s.things.findIndex(usable),moving=[{thing:0,part:'door',t:{...s.things[0],open:.5}},...free<0?[]:[{thing:free,t:{...s.things[free],at:[.5,.8,.3],turn:33}}]],gone=new Set(['0.door',...free<0?[]:[free+''],...burning(s,.7).without]);
  cases.push({clock:.7,moving,without:[...gone],movers:worldData(moversAt(s,[],moving,.7),b,'used'),world:worldData(worldOf(s,new World(),gone),b,'rest')});
  save(name+'-moving',{name,cases});b.done();console.log(name,'moving',cases.map(c=>c.moving.length).join(' '));}
`,OUT,names);
