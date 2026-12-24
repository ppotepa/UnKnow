'use strict';
// ---------------------------------------------------------------- people of the figure prototype (../rig-2d5) in the world
// One: {person:{...}, action, at:[x,z], turn (degrees, 0 looks south), tall (metres), y (height of the floor), own (0..1, out of step with others)}.
// How the people of the game are built; how they are drawn is a matter of the renderer (styles.js).
const theStyle=(()=>{const own={size:96,pitch:45,tones:3,lightX:.4,contrast:.3,corners:.75,saturation:1,soft:1,levels:16,dither:.25,hatchGap:1.1,hatchHue:1,outline:0,innerDark:.11,step:.03,joint:.15,ink:.3,texture:.45,strands:.3,folds:1.3};return {...DEFAULTS,...lookOf('console',1),...shapeOf('real',1),...own};})(); // the style of the game, crates/faces/src/figure-style.json
Object.assign(TUNE,theStyle);
const oneOf=(p,clock)=>{const o={...PLAIN,...p.person,colors:{...PLAIN.colors,...p.person?.colors},...TUNE,feel:{...CALM,...p.person?.feel},pitch:0,yaw:p.turn||0,cam:0,action:p.action||'idle',talk:!!p.talk},A=ACTIONS[o.action],per=A.time/tempoOf(o),t=clock/per+(p.own||0),f=TUNE.frames,at=f?Math.floor(t*f+1e-6)/f:t,cycle=Math.floor(at+1e-9);return {...o,cycle,phase:Math.max(0,at-cycle),now:f?Math.floor(clock*10)/10:clock};};
const kept=new Map(); // pictures of a pose are used again: a pose goes round
const folkWorld=new World();
// The people at a moment, as a world of their own for Picture.drawLive.
function folkAt(people,clock){folkWorld.clear();people.forEach((p,i)=>{const o=oneOf(p,clock),K=JSON.stringify([p.person,p.action,p.talk,o.cycle%4,o.phase,TUNE.shape,TUNE.folds,TUNE.strands,TUNE.heads,TUNE.facets,Math.floor(o.now*2)%2]);let m=kept.get(K);
    if(!m){const sc=new Scene(mix(.8,.5,TUNE.facets||0));figureAt(sc,{...o,yaw:0},poseOf({...o,yaw:0},o.now),o.now);m={v:V.slice(0,sc.nv*8),i:I3.slice(0,sc.nt*3),tm:TM.slice(0,sc.nt),tp:TP.slice(0,sc.nt),nv:sc.nv,nt:sc.nt,mats:sc.mats,parts:sc.parts};if(kept.size>240)kept.delete(kept.keys().next().value);kept.set(K,m);}
    folkWorld.take(m,{at:[p.at[0],p.y||0,p.at[1]],turn:p.turn||0,scale:p.tall||TALL,thing:i});});return folkWorld;}
