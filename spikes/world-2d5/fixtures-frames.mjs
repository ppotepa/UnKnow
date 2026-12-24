// Whole frames of the ready scenes: each at three hours from above, with the starting styling and with the look "As it
// is", and with a house also through the first set camera of its first house. 320 x 200 points, nobody walking.
//   node fixtures-frames.mjs OUT [--small] [--stages] [--without=kind,kind...] [case ...]   (no case names: all of them)
// Compare with `cargo run --release -p scenery --example compare_frames -- OUT`. --small: one hour and the starting
// styling only. --stages: also what lies between the scene and the picture, to find where a case parts (large: give
// case names). --without: kinds taken out of the scenes, for a crate that does not have them yet.
// OUT/frames/index.json lists the cases, scene-<name>.json is a scene as it is described.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv;if(!OUT){console.error('usage: node fixtures-frames.mjs OUT [--small] [--stages] [--without=kind,kind] [case ...]');process.exit(2);}
const stages=rest.includes('--stages'),small=rest.includes('--small'),without=rest.filter(a=>a.startsWith('--without=')).flatMap(a=>a.slice(10).split(',')).filter(Boolean),names=rest.filter(a=>!a.startsWith('--'));
run(String.raw`
const STAGES=${stages},SMALL=${small},LEFT=${JSON.stringify(without)},W=320,H=200,dir=path.join(OUT,'frames');fs.mkdirSync(dir,{recursive:true});
const all=[];
for(const name of Object.keys(SCENES)){
  const told=SCENES[name](),scene={...told,things:told.things.filter(t=>!LEFT.includes(t.kind))};
  fs.writeFileSync(path.join(dir,'scene-'+name+'.json'),JSON.stringify(scene));
  const house=scene.things.findIndex(t=>t.kind==='house');
  for(const hour of SMALL?[17]:[9,17,22])for(const [view,look] of [['above','start'],...SMALL?[]:[['above','plain']],...house<0?[]:[['room','start']]])all.push({name:name+'-'+hour+'-'+view+'-'+look,scene:name,hour,view,look});
}
const index=[];
for(const c of all){if(!wants(c.name))continue;
  const s=JSON.parse(fs.readFileSync(path.join(dir,'scene-'+c.scene+'.json'),'utf8'));
  let camera=STREET_VIEW;
  if(c.view==='room'){const i=s.things.findIndex(t=>t.kind==='house'),house=wholeOf(s.things[i]);
    if(!s.things.some(t=>t.inside===i))s.things=[...s.things,...furnish(house,i).map(x=>({...x,inside:i}))];
    const cam=roomCameras(house)[0],{at,turn}=placeOf(s,s.things[i]),there=p=>add(at,app(ry(turn*RAD),p));
    camera={at:there(cam.at),eye:there(cam.eye),fov:cam.fov,roll:cam.roll};}
  const styling=freshStyling();
  if(c.look==='plain')for(const id in RENDERERS)styling.renderers[id]={from:null,profile:'plain',much:1,own:{}};
  setStyling(styling);
  const ids=[c.view+'.still',c.view+'.live'],light={hour:c.hour,weather:s.light.weather,haze:s.light.haze??1},V=new View(W,H),A=V.still,B=V.live;
  const styles={still:styleFor(ids[0]),live:styleFor(ids[1]),standOut:STYLING.standOut[c.view],palettes:ids.map(paletteFor)};
  V.styled(styles);
  const {list,without}=burning(s,0),F=worldOf(s,new World(),without);
  V.setWorld(F,light,{hide:[],inside:!!camera.eye});V.look(camera);
  const movers=using(styles.live,()=>moversAt(s,[],list,0));
  V.draw(movers);V.wind=.5;V.drawLive(movers,0);
  fs.writeFileSync(path.join(dir,c.name+'.rgba'),Buffer.from(V.compose().buffer));
  const entry={...c,camera,light,w:W,h:H,nt:F.nt,movers:movers.nt};
  if(STAGES){const b=bin(path.join(dir,c.name+'.bin')),put=(n,a)=>b.put(n,a);
    entry.stages={v:put('v',F.v.subarray(0,F.nv*8)),i:put('i',F.i.subarray(0,F.nt*3)),tm:put('tm',F.tm.subarray(0,F.nt)),tp:put('tp',F.tp.subarray(0,F.nt)),
      sun:put('sun',V.sunMap.key),sky:put('sky',V.skyMap.key),near:V.near?put('near',V.near.key):null,
      stillKey:put('stillKey',A.key),stillIds:put('stillIds',A.ids),liveKey:put('liveKey',B.key0),liveIds:put('liveIds',B.ids0),
      stillRaw:put('stillRaw',A.raw),liveRaw:put('liveRaw',B.raw),stillBase:put('stillBase',A.base),liveBase:put('liveBase',B.base)};
    b.done();}
  index.push(entry);console.log(c.name,F.nt,'triangles');}
fs.writeFileSync(path.join(dir,'index.json'),JSON.stringify(index));
`,OUT,names);
