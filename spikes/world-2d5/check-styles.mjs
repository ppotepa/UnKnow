// Does every control of a style do something? node check-styles.mjs. Each number is drawn at both its ends, in both layers and views, the choices one by one.
// Exit code 1 when one of them changes nothing that can be seen.
import {load} from './shot.mjs';
process.exit(load(`const W=300,H=200,bad=[];setStyling(freshStyling());
// what a number needs to be seen at all
const NEEDS={hatchGap:{hatch:1.2},hatchHue:{hatch:1.2},soft:{tones:4},ink:{outline:1,innerDark:.5},outerDark:{outline:1},step:{innerDark:.6},dither:{tones:4},facets:{lines:0},wobble:{lines:60},blur:{lines:0},samples:{lines:100},strands:{lines:0},folds:{lines:0},texture:{lines:0},brush:{lines:0}};
const cases={above:{...SCENES.street(),camera:{at:[1.2,.8,-.6],yaw:0,pitch:35,span:4.6,fov:0}},room:SCENES.room()};
for(const view in cases){const s=cases[view],F=worldOf(s),V=new View(W,H);if(view==='room'){const p=s.people[0],e=s.camera.eye;s.camera={...s.camera,at:[p.at[0],(p.y||0)+1,p.at[1]],fov:32};}
  const draw=(still,live)=>{V.styled({still,live,standOut:.3});if(!V.F){V.setWorld(F,view==='room'?{hour:18}:s.light,{inside:view==='room'});}V.look(s.camera);const P=using(live,()=>folkAt(s.people,0));V.draw(P);V.drawLive(P);return V.compose();};
  const apart=(a,b)=>{let d=0,n=0;for(let i=0;i<a.length;i++){const v=Math.abs(a[i]-b[i]);d+=v;if(v>6)n++;}return n/a.length*400;};
  for(const layer in LAYERS){const base=styleFor(view+'.'+layer),other=styleFor(view+'.'+(layer==='still'?'live':'still')),shot=x=>layer==='still'?draw({...base,edges:'smart',lines:200,samples:1,draw:'pixels',...x},other):draw({...other,lines:200,samples:1,draw:'pixels'},{...base,...x});
    for(const k in WORLD_NUMBERS){if(!forLayer(k,layer))continue;const [name,,a,b]=WORLD_NUMBERS[k],need=NEEDS[k]||{},most=k==='lines'?80:k==='tones'?2:a,d=apart(shot({...need,[k]:most}),shot({...need,[k]:b}));const least=layer==='live'?.12:.5;console.log((view+'.'+layer).padEnd(12),k.padEnd(11),d.toFixed(2)+' % of the points');if(d<least)bad.push(view+'.'+layer+' '+k+' ('+name+'): '+d.toFixed(2)+' %');}
    for(const k in WORLD_CHOICES){const seen=Object.keys(WORLD_CHOICES[k][1]).filter(v=>layer==='still'||v!=='fine').map(v=>[v,shot({[k]:v,outline:1,innerDark:.4,samples:2})]);for(let i=0;i<seen.length;i++)for(let j=0;j<i;j++)if(apart(seen[i][1],seen[j][1])<.03)bad.push(view+'.'+layer+' '+k+': '+seen[i][0]+' looks like '+seen[j][0]);}}}
console.log(bad.length?'\\nDO NOTHING TO SEE:\\n'+bad.join('\\n'):'\\nEvery control can be seen.');return bad.length?1:0;`)({}));
