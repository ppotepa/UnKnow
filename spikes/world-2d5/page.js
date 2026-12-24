'use strict';
(()=>{
// ---------------------------------------------------------------- the page: a scene, how it is seen, and the controls of both
const $=q=>document.querySelector(q),el=(tag,text,props={})=>Object.assign(document.createElement(tag),{textContent:text,...props});
const button=(text,on,props)=>el('button',text,{type:'button',onclick:on,...props});
const words=s=>String(s).replace(/[A-Z]/g,x=>' '+x.toLowerCase()).replace(/^./,x=>x.toUpperCase());
const frozen=location.hash.includes('frozen'),SEASONS=['spring','summer','autumn','winter'];

// ---- a kind that builds nothing stands in for one that fails, so that the others keep their places in the list
if(!KINDS_OF.nothing)kindOf('nothing',{label:'Nothing',group:'hidden',make(){}});
const shownKinds=()=>Object.values(KINDS_OF).filter(K=>K.group!=='hidden'&&K.group!=='ground');
const groupsOf=()=>[...new Set(shownKinds().map(K=>K.group||'other'))];
const inGroup=g=>shownKinds().filter(K=>(K.group||'other')===g);
const sceneNames=()=>typeof SCENES==='object'?Object.keys(SCENES):[];

// ---------------------------------------------------------------- state
const S={scene:{ground:{},things:[],people:[]},cam:{at:[0,1,0],yaw:0,pitch:45,span:14,fov:0,roll:0},light:{hour:15,weather:'clear',haze:1,season:'summer',wind:.5},
  mode:'street',sel:-1,who:0,hide:{roof:false,front:false,upper:false},people:true,lampShadows:true,follow:false,dayPassing:false,insideAt:0,inHouse:-1,back:null,failed:[],doorScene:true};
try{S.doorScene=localStorage.getItem('world-2d5-doorscene')!=='0';}catch{}
const num=(v,or)=>Number.isFinite(v)?v:or;
setStyling(freshStyling());
// A camera as the page keeps it; one that names its eye is turned into turn, height and metres seen.
function camOf(c={}){const at=(c.at||[0,1,0]).slice();if(c.eye){const d=sub(c.eye,at),l=len(d)||1,fov=c.fov||40;return {at,yaw:Math.atan2(d[0],d[2])/RAD,pitch:Math.asin(clamp(d[1]/l,-1,1))/RAD,span:2*l*Math.tan(fov*RAD/2),fov,roll:c.roll||0,...c.shift&&{shift:c.shift}};}
  return {...c.shift&&{shift:c.shift},at,yaw:num(c.yaw,0),pitch:num(c.pitch,45),span:num(c.span,14),fov:num(c.fov,0),roll:num(c.roll,0)};}

// ---------------------------------------------------------------- what has changed since the last picture
// ver: the things of the world. stale: what is wanted must be asked anew. fading: the next picture comes over the old one softly.
// urgent: nothing of this scene is on the screen yet, so a rough picture first.
let ver=1,stale=true,fading=false,urgent=true,lastTouch=0,held=false,glide=null,listsDirty=true,drag=null,using_=null,chosen=null;
const touched=()=>{stale=true;lastTouch=performance.now();};
const redo=()=>{ver++;fading=true;touched();};        // things changed
const relight=()=>{fading=true;touched();};          // hour, weather, what is hidden, styles
const moved=()=>{fading=false;touched();};           // only the camera
const changed=()=>{redo();refresh();};

// ---------------------------------------------------------------- the world from the scene
const seasoned=K=>K&&(['nature','ground','houses'].includes(K.group)||'season' in K.choose||'season' in K.range);
let F=new World(),built='';
// Flames never stand still (burning, scene.js): all that burns is drawn over the picture, save what is being used itself.
const inHand=(thing,part)=>!!using_&&using_.thing===thing&&(using_.part||'')===(part||'');
function flames(){const {list,without}=burning(S.scene,frozen?0:clock);if(using_){const k=using_.thing+'.'+(using_.part||'');without.delete(k);return {list:list.filter(m=>!inHand(m.thing,m.part)),without};}return {list,without};}
// what is being used is left out of the world while it moves: then it, too, is drawn over the picture
function without(){const gone=flames().without;if(using_&&!using_.done)gone.add(using_.part?using_.thing+'.'+using_.part:''+using_.thing);return gone;}
const worldKey=()=>ver+'|'+[...without()];
function freshWorld(){if(built===worldKey())return;const season=S.light.season,failed=[],gone=without();
  const things=S.scene.things.map((t,i)=>{let u=seasoned(KINDS_OF[t.kind])?{...t,season}:t;try{solidOf(u);return u;}catch(e){failed.push(`${i+1} ${t.kind}: ${e.message}`);return {...t,kind:'nothing'};}});
  let ground=S.scene.ground&&{...S.scene.ground,season};const view={...S.scene,ground,things},W=new World();
  try{worldOf(view,W,gone);}catch(e){failed.push('ground: '+e.message);worldOf({...view,ground:null},W,gone);}F=W;S.failed=failed;built=worldKey();listsDirty=true;}

// ---------------------------------------------------------------- people: standing, or going round a path
const box=$('#box'),frame=$('#frame'),stage=$('#stage'),living=$('#living'),ghost=$('#ghost'),marks=$('#marks'),sg=stage.getContext('2d'),lg=living.getContext('2d'),gg=ghost.getContext('2d'),mg=marks.getContext('2d');
const thingOf=i=>S.scene.things[i];
const toWorld=(i,p)=>{const a=placeOf(S.scene,thingOf(i));return add(a.at,app(ry(a.turn*RAD),p));};
const toHouse=(i,p)=>{const a=placeOf(S.scene,thingOf(i));return app(ry(-a.turn*RAD),sub(p,a.at));};
function roomPath(i){const t=thingOf(i);if(!t||!globalThis.walkIn)return null;try{const h=wholeOf(t),y=housePlan(h).rooms[0].y;return globalThis.walkIn(h).map(([x,z])=>{const p=toWorld(i,[x,y,z]);return [p[0],p[2],p[1]];});}catch{return null;}}
const pathOf=p=>p.path==='room'?roomPath(p.inside):Array.isArray(p.path)&&p.path.length>1?p.path:null;
// metres a second, from the gait itself so that the feet do not slide
function speedOf(p){try{const o=oneOf(p,0),per=ACTIONS[o.action].time/tempoOf(o),v=(travel(o,1)-travel(o,0))*(p.tall||TALL)/per;return v>.05?v:1.1;}catch{return 1.1;}}
// where a person is at a moment
function standing(p,clock){const path=pathOf(p);if(!path)return p;const action=ACTIONS[p.action]?.speed?p.action:'walk',q={...p,action};
  const legs=path.map((a,i)=>{const b=path[(i+1)%path.length];return {a,b,l:Math.hypot(b[0]-a[0],b[1]-a[1])};}),all=legs.reduce((s,x)=>s+x.l,0);if(all<.01)return q;
  const t=TUNE.frames?Math.floor(clock*10)/10:clock;let d=(t*speedOf(q))%all;
  for(const {a,b,l} of legs){if(d<=l&&l>0){const k=d/l;return {...q,at:[mix(a[0],b[0],k),mix(a[1],b[1],k)],y:a[2]??p.y,turn:Math.atan2(b[0]-a[0],b[1]-a[1])/RAD};}d-=l;}return q;}
let clock=0,shownPeople=[];
// an action the figures do not have would stop the picture: such a one stands
const known=p=>p.action&&!ACTIONS[p.action]?{...p,action:'idle'}:p;
const peopleNow=()=>shownPeople=S.scene.people.map(p=>standing(known(p),clock));
const personName=(p,i)=>`${i+1}. ${words(p.action||'idle')}${p.path?' (walking)':''}, age ${p.person?.age??30}`;

// ---------------------------------------------------------------- the picture
// shown: the picture on the screen. An entry is two layers for one camera; the light and its maps belong to a View that the cameras of
// one place share, so an entry is put into its view before the view is asked anything.
let shown=null,maps=null,job=null,wanted=null,allAhead=false,cost={still:0,live:0,cut:0},nextLive=0;
const stills=new Map(),KEPT=12; // finished pictures of cameras, oldest first
const FINISH=['bloom','vignette','deep','warmth','noise','saturation']; // numbers that need no new painting
const hidden=()=>Object.keys(S.hide).filter(k=>S.hide[k]);
// The picture fills the box, or is 4:3 with dark bands beside it.
function frameSize(){let w=Math.max(64,box.clientWidth),h=Math.max(64,box.clientHeight);if(STYLING.frame==='4:3'){if(w*3>h*4)w=Math.round(h*4/3);else h=Math.round(w*3/4);}return [w,h];}
function layoutFrame(){const [w,h]=frameSize();frame.style.width=w+'px';frame.style.height=h+'px';}
// Does the eye stand in a room? Then the daylight of the windows counts, and they do not glow.
function eyeInRoom(c){if(c.fov<1)return false;const d=c.span/2/Math.tan(c.fov*RAD/2),y=c.yaw*RAD,p=c.pitch*RAD,eye=add(c.at,[d*Math.sin(y)*Math.cos(p),d*Math.sin(p),d*Math.cos(y)*Math.cos(p)]);
  return houses().some(([t,i])=>{try{const P=housePlan(wholeOf(t)),q=toHouse(i,eye);return Math.abs(q[0])<P.w/2&&Math.abs(q[2])<P.d/2&&q[1]>0&&q[1]<P.roof.foot;}catch{return false;}});}
const viewNow=()=>S.mode==='inside'||eyeInRoom(S.cam)?'room':'above';
const stylesFor=v=>{const ids=[v+'.still',v+'.live'];return {still:styleFor(ids[0]),live:styleFor(ids[1]),standOut:STYLING.standOut[v],palettes:ids.map(paletteFor)};};
// the picture that ought to be on the screen, for a camera
function wants(cam,where){freshWorld();const styles=stylesFor(where),size=frameSize(),inside=where==='room',hide=hidden(),L=S.light;
  const base=JSON.stringify([built,L.hour,L.weather,L.haze,L.season,hide,S.lampShadows,inside]);
  const c=camOf(cam),plain=s=>Object.fromEntries(Object.entries(s).filter(([k])=>!FINISH.includes(k)));
  return {cam:c,styles,size,inside,hide,base,key:JSON.stringify([base,c,size,styles]),shape:JSON.stringify([base,c,size,plain(styles.still),plain(styles.live),styles.standOut])};}
// the light and its maps; made anew only when what they depend on has changed, never for another camera
function viewFor(w,rough){if(maps&&maps.base===w.base&&(rough||!maps.rough))return maps.view;
  if(maps?.base!==w.base)stills.clear();
  const v=new View(...w.size).styled(w.styles,{rough});v.setWorld(F,S.light,{hide:w.hide,most:S.lampShadows?8:0,inside:w.inside});maps={base:w.base,rough,view:v};return v;}
// puts an entry into its view
function into(e){const v=e.view;v.still=e.still;v.live=e.live;v.camera=e.camera;v.span=e.span;v.standOut=e.standOut;v.palettes=e.palettes;v.rough=e.rough;v.F=e.F;v.bw=e.size[0];v.bh=e.size[1];
  v.near=e.nearKey&&v.nearFor===e.nearKey?v.nearMap:null;return v;}
function entryFor(w,rough){const v=viewFor(w,rough),e={view:v,F:v.F,still:new Layer(v,false),live:new Layer(v,true),camera:w.cam,standOut:w.styles.standOut,palettes:w.styles.palettes,size:w.size,rough,nearKey:'',key:w.key+(rough?'~':''),shape:w.shape,base:w.base,whole:!using_||using_.done};
  into(e);v.styled(w.styles,{rough});v.look(w.cam);e.span=v.span;return e;}
// who and what is drawn over the still picture now
function movers(e,standingOnly=false){if(!S.people)shownPeople=[];const list=flames().list;if(using_)list.push(moverOf());const folk=S.people?peopleNow():[];return using(e.live.style,()=>moversAt(S.scene,standingOnly?folk.filter((p,i)=>!S.scene.people[i].path):folk,list,clock));}
// the painting of an entry, a few rows at a time
function painting(e){return {e,it:null,spent:0};}
function step(j,ms){const began=performance.now(),v=into(j.e);for(const l of v.lamps)l.live=null; // no shadows of people in the still picture
  if(!j.it)j.it=v.parts(24,movers(j.e));let part;do part=j.it.next();while(!part.done&&performance.now()-began<ms);
  j.spent+=performance.now()-began;if(!part.done)return false;const e=j.e;e.nearKey=v.near?v.nearFor:'';if(e.still.K>1)e.still.raw=null;e.live.now=null;e.cost=j.spent;
  // what a cut back to this camera shows at once: the picture with those who stay where they are; the next frame brings the walkers
  if(!e.rough){v.wind=S.light.wind??.5;v.drawLive(movers(e,true),clock);e.rest=[e.still.out.slice(),e.live.out.slice()];}return true;}
function keep(e){stills.delete(e.key);stills.set(e.key,e);while(stills.size>KEPT)stills.delete(stills.keys().next().value);}
function put(canvas,g,L,out=L.out){if(canvas.width!==L.W||canvas.height!==L.H){canvas.width=L.W;canvas.height=L.H;}canvas.style.width=L.W*L.point+'px';canvas.style.height=L.H*L.point+'px';g.putImageData(new ImageData(out,L.W,L.H),0,0);}
// the moving things, then both layers on the screen
function drawFrame(){const began=performance.now(),e=shown,v=into(e);v.wind=S.light.wind??.5;v.drawLive(movers(e),clock);put(stage,sg,e.still);put(living,lg,e.live);
  if(globalThis.falling&&!v.inside)falling(lg,living.width,living.height,S.light,S.light.season,clock,S.light.wind??.5); // rain and snow, in the open only
  cost.live=performance.now()-began;}
// how: 'fade' from the old picture, else a hard cut
function show(e,how,kept=false){const began=performance.now();
  if(how==='fade'&&shown&&!frozen){ghost.width=shown.size[0];ghost.height=shown.size[1];for(const c of[stage,living])gg.drawImage(c,0,0,parseFloat(c.style.width),parseFloat(c.style.height));ghost.style.transition='none';ghost.style.opacity=1;ghost.offsetWidth;ghost.style.transition='opacity .25s';ghost.style.opacity=0;}
  else{ghost.style.transition='none';ghost.style.opacity=0;}
  shown=e;if(e.whole&&using_?.done)using_=null;
  if(kept&&e.rest&&!frozen){put(stage,sg,e.still,e.rest[0]);put(living,lg,e.live,e.rest[1]);nextLive=performance.now()+30;}else drawFrame(); // the screen shows it before anything movesif(!e.rough&&e.cost)cost.still=e.cost;cost.cut=performance.now()-began;
  dark.arrived();drawMarks();placeAct();showTime();document.body.dataset.drawn=e.rough?'rough':'sharp';
  if(listsDirty){listsDirty=false;fillThings();}if(open.right==='palette')swatches();if(open.right==='style')styleLine();if(open.right==='file')fileText();}
// only finish or palette has changed: the colours are worked out anew, nothing is painted
function develop(w){const e=shown,v=into(e);stills.delete(e.key);e.still.style=w.styles.still;e.live.style=w.styles.live;v.palettes=e.palettes=w.styles.palettes;v.develop(movers(e));e.key=w.key;keep(e);show(e,'cut');}
function showTime(){$('#time').textContent=shown?`${shown.rough?'rough ':''}picture ${Math.round(cost.still)} ms · moving ${Math.round(cost.live)} ms · cut ${Math.round(cost.cut)} ms · ${Math.round(F.nt/100)/10}k triangles · ${shown.still.W}×${shown.still.H}`+(S.failed.length?' · could not build '+S.failed.join('; '):''):'';$('#time').title=$('#time').textContent;}
const say1=s=>{$('#time').textContent=s;};
// a thin mark: the ground the chosen thing stands on, and a small wedge over it
function drawMarks(){const [bw,bh]=frameSize(),d=Math.min(2,devicePixelRatio||1);if(marks.width!==Math.round(bw*d)||marks.height!==Math.round(bh*d)){marks.width=Math.round(bw*d);marks.height=Math.round(bh*d);}
  mg.setTransform(d,0,0,d,0,0);mg.clearRect(0,0,bw,bh);if(!shown)return;const v=into(shown),see=p=>v.see(p);
  const line=(pts,closed)=>{const q=pts.map(see);if(q.some(x=>!x))return;mg.beginPath();q.forEach((x,i)=>i?mg.lineTo(...x):mg.moveTo(...x));if(closed)mg.closePath();for(const [w,c] of[[3.5,'rgba(30,22,10,.75)'],[1.5,'#f0c46a']]){mg.lineWidth=w;mg.strokeStyle=c;mg.stroke();}};
  const pin=p=>{const s=see(p);if(!s)return;mg.beginPath();mg.moveTo(s[0],s[1]-3);mg.lineTo(s[0]-6,s[1]-13);mg.lineTo(s[0]+6,s[1]-13);mg.closePath();mg.fillStyle='#f0c46a';mg.strokeStyle='#1e160a';mg.lineWidth=1.5;mg.fill();mg.stroke();};
  if(open.left==='people'){const p=shownPeople[S.who];if(p){const y=(p.y||0)+.02,r=.35;line(Array.from({length:16},(_,i)=>[p.at[0]+Math.cos(i/16*TAU)*r,y,p.at[1]+Math.sin(i/16*TAU)*r]),true);pin([p.at[0],y+(p.tall||TALL)+.1,p.at[1]]);}return;}
  const L=F.lumps.find(l=>l.thing===S.sel&&!l.ground);if(!L||S.mode==='inside'&&S.sel===houseNow()||L.lo[0]>L.hi[0])return;const y=Math.max(0,L.lo[1])+.02,[a,b,c,e]=[L.lo[0],L.hi[0],L.lo[2],L.hi[2]];
  // only the corners: a whole frame would cross the picture round a house
  const tx=Math.min(.5,(b-a)*.3),tz=Math.min(.5,(e-c)*.3);for(const [x,dx] of[[a,tx],[b,-tx]])for(const [z,dz] of[[c,tz],[e,-tz]])line([[x+dx,y,z],[x,y,z],[x,y,z+dz]]);pin([(a+b)/2,L.hi[1]+.1,(c+e)/2]);}

// the still picture of a small thing alone: where nothing is, the point is clear (else the sky would be there)
function cutout(v){const L=v.still,d=new Uint8ClampedArray(L.out),m=L.q>>1;for(let y=0;y<L.H;y++)for(let x=0;x<L.W;x++)if(L.ids0[(y*L.q+m)*L.w+x*L.q+m]<0)d[(y*L.W+x)*4+3]=0;return new ImageData(d,L.W,L.H);}
// ---------------------------------------------------------------- using things
const canUse=()=>typeof useOf==='function';
// the thing, or the part of a thing that lives by itself (its door)
function subjectOf(thing,part){const t=thingOf(thing);if(!t)return null;if(!part)return t;if(typeof partsOf!=='function')return null;return partsOf(wholeOf(t)).find(p=>p.name===part)||null;}
function useFor(thing,part){const s=canUse()&&subjectOf(thing,part);if(!s||!part&&typeof usable==='function'&&!usable(s))return null;return useOf(s)||null;}
// what stands at a place of the picture: {person} or {thing, part, use}
function hitAt(x,y){if(!shown)return null;const h=into(shown).at(x,y);if(!h)return null;if(h.moving&&!h.use)return {person:h.thing};return {thing:h.thing,part:h.part,use:useFor(h.thing,h.part)};}
function moverOf(){const u=using_,t=thingOf(u.thing),k=u.done?1:u.began?clamp((performance.now()-u.began)/(u.time*1000),0,1):0,e=ease(k);
  const now={...t,...seasoned(KINDS_OF[t.kind])&&{season:S.light.season}};
  if(u.take){now.at=t.at.slice();const up=.35*e;if(now.at.length===3)now.at[1]+=up;else now.at=[now.at[0],up,now.at[1]];}else now[u.key]=+(u.from+(u.to-u.from)*(Math.round(e*10)/10)).toFixed(3);
  return {thing:u.thing,part:u.part,t:now};}
// The picture without the thing, made at once: only what lives is painted anew, on the still picture that is there.
function quickLive(){const e=shown,v=into(e);freshWorld();v.F=F;const L=new Layer(v,true);L.size(v.bw,v.bh,e.live.style,e.rough);L.look(v.camera,v.bw,v.bh);
  const skip=v.hide.size?p=>v.hide.has(F.partTag[p]):null;L.key0.fill(-1e9);L.ids0.fill(-1);fill(F,L.T,L.w,L.h,L.key0,L.ids0,0,skip,null,l=>!l.use);let boxes=[];
  for(const l of F.lumps)if(l.use){const b=fill(F,L.T,L.w,L.h,L.key0,L.ids0,0,skip,null,m=>m===l);if(b[1]>=0)boxes.push(L.box(b[0],b[2],b[1],b[3],3));}
  L.key.set(L.key0);L.ids.set(L.ids0);boxes=joined(boxes);v.live=L;v.P=null;L.boxes=boxes;L.outline(0,0,L.W-1,L.H-1);L.raw.fill(0);L.touched=L.bodies=null;for(const l of v.lamps)l.live=null;
  for(const b of boxes)using(L.style,()=>L.paint(...b,L.raw));L.finish=e.live.finish;L.palette=e.live.palette;L.develop(L.base);L.out.set(L.base);
  const w=wants(v.camera,viewNow());show({...e,live:L,F,key:w.key+'~',shape:w.shape+'~',rough:true,whole:false,cost:0},'cut');}
function setValue(thing,key,v){thingOf(thing)[key]=v;redo();fillThings();if(open.left==='settings')fillSettings();}
function act(){const c=chosen;if(!c||using_&&!using_.done)return;const u=useFor(c.thing,c.part);if(!u)return;
  const take=u.does==='take';
  if(!take&&u.key==null){flash(u.label);return;} // there is no game behind it
  if(frozen||!take&&(typeof u.to!=='number'||!u.time)){if(take)gone(c.thing);else{setValue(c.thing,u.key,u.to);placeAct();}return;}
  using_={thing:c.thing,part:c.part,key:u.key,from:u.from,to:u.to,take,time:u.time||.5,began:0,done:false};$('#act').hidden=true;
  if(shown){quickLive();}using_.began=performance.now();nextLive=0;}
// what has moved stays where it has got to
function finishUse(){const u=using_;if(!u||u.done||!u.began||performance.now()-u.began<u.time*1000)return;
  if(u.take){using_=null;gone(u.thing);chosen=null;placeAct();return;}u.done=true;setValue(u.thing,u.key,u.to);placeAct();}
function gone(i){prune(new Set([i]));chosen=null;S.sel=-1;changed();}
let flashing=0;
function flash(word){const b=$('#actUse');b.textContent=word+' …';clearTimeout(flashing);flashing=setTimeout(placeAct,900);}
// the label by the thing: its name and what can be done with it
function placeAct(){const n=$('#act'),c=chosen;n.hidden=true;if(!c||!shown||using_&&!using_.done)return;const u=useFor(c.thing,c.part);if(!u)return;
  // a flame is not in the still world: it is looked for among what moves, too
  const v=into(shown),its=l=>l.thing===c.thing&&(l.part||'')===(c.part||'')&&l.use&&l.lo[0]<=l.hi[0],L=shown.F.lumps.find(its)||v.P?.lumps.find(its);if(!L)return;
  const p=v.see([(L.lo[0]+L.hi[0])/2,L.hi[1]+.1,(L.lo[2]+L.hi[2])/2]);if(!p)return;const [bw,bh]=shown.size;
  const s=subjectOf(c.thing,c.part),K=KINDS_OF[s.kind];$('#actName').textContent=c.part?words(c.part):K?.label||words(s.kind);$('#actUse').textContent=u.label;
  $('#actGo').hidden=!(c.part==='door'&&u.from>u.to&&!indoors()&&thingOf(c.thing)?.kind==='house');
  n.hidden=false;const w=n.offsetWidth,h=n.offsetHeight;n.style.left=clamp(p[0]-w/2,4,bw-w-4)+'px';n.style.top=clamp(p[1]-h-6,4,bh-h-4)+'px';}
$('#actUse').onclick=act;$('#actGo').onclick=()=>goInside(chosen?.thing);

// ---------------------------------------------------------------- through a door: dark, a door that opens, then the room
const dark=(()=>{const n=$('#dark'),g=n.getContext('2d'),frames=[],N=8,SIZE=[260,400];let go=null,waiting=false,timer=0,view=null,away=false;
  // the frames of the door are painted beforehand, one while nothing else is to do
  function prepare(){if(away||frames.length>N||!KINDS_OF.door)return false;const i=frames.length;try{const plain=solidOf({kind:'door',at:[0,0]});const lo=[1e9,1e9],hi=[-1e9,-1e9];for(let q=0;q<plain.nv*8;q+=8)for(let a=0;a<2;a++){lo[a]=Math.min(lo[a],plain.v[q+a]);hi[a]=Math.max(hi[a],plain.v[q+a]);}
      const ajar=i/N*.75,key=(canUse()&&useOf({kind:'door'})?.key)||'open',W=new World(); // seen from the front, a leaf wide open would be a thin edge
      W.take(solidOf({kind:'door',at:[0,0],[key]:ajar}),{thing:0});view??=new View(...SIZE);
      const style={...styleFor('above.still'),lines:0,samples:2};view.styled({still:style,live:style});view.setWorld(W,{hour:17,weather:'clear'},{most:0});view.look({at:[(lo[0]+hi[0])/2,(lo[1]+hi[1])/2,0],yaw:0,pitch:0,span:(hi[1]-lo[1])*1.12,fov:0});view.draw();
      const c=el('canvas','',{width:view.still.W,height:view.still.H});c.getContext('2d').putImageData(cutout(view),0,0);frames.push(c);}catch(e){away=true;console.error('door scene: '+e.stack);}return true;}
  function draw(k){n.width=box.clientWidth;n.height=box.clientHeight;g.fillStyle='#08070a';g.fillRect(0,0,n.width,n.height);const f=frames[Math.round(k*(frames.length-1))];if(!f)return;const h=Math.min(n.height*.7,f.height*2),w=f.width*h/f.height;g.imageSmoothingEnabled=false;
    // the doorway: a dim warm light behind the leaf, and the posts round it
    const x=(n.width-w)/2,y=(n.height-h)/2,dx=w*.06,dy=h*.05,glow=g.createLinearGradient(0,y,0,y+h);glow.addColorStop(0,'#1c130d');glow.addColorStop(1,'#4a2f18');g.fillStyle=glow;g.fillRect(x+dx,y+dy,w-2*dx,h-2*dy);g.strokeStyle='#2b2420';g.lineWidth=Math.max(6,w*.05);g.strokeRect(x+dx-g.lineWidth/2,y+dy-g.lineWidth/2,w-2*dx+g.lineWidth,h-2*dy+g.lineWidth);g.drawImage(f,x,y,w,h);}
  function enter(){const fn=go;if(!fn)return;go=null;cancelAnimationFrame(timer);waiting=true;fn();doorButton();}
  n.onclick=enter;
  return {prepare,arrived(){if(!waiting)return;waiting=false;n.classList.remove('on','scene');},
    // fn: the change of place. The dark stays until the new picture is there.
    through(fn){if(frozen){fn();return;}if(go)return;go=fn;const scene=S.doorScene;n.classList.add('on');n.classList.toggle('scene',scene);
      if(!scene){draw(0);g.fillStyle='#08070a';g.fillRect(0,0,n.width,n.height);setTimeout(enter,125);return;}
      while(prepare());const began=performance.now(),run=()=>{const k=(performance.now()-began)/700;draw(frames.length?ease(clamp((k-.15)/.75,0,1)):0);if(k<1&&go)timer=requestAnimationFrame(run);else enter();};run();}};})();

// ---------------------------------------------------------------- tabs
const TABS={left:{scene:'Scene',settings:'Settings',catalogue:'Catalogue',people:'People'},right:{camera:'Camera',light:'Light',style:'Style',palette:'Palette',file:'File'},style:{picture:'Picture',light:'Light',colour:'Colour',strokes:'Strokes',edges:'Edges',finish:'Finish'}};
const open={left:'scene',right:'camera',style:'picture'};
try{const v=JSON.parse(localStorage.getItem('world-2d5-tabs'));for(const k in TABS)if(v?.[k] in TABS[k])open[k]=v[k];}catch{}
document.querySelectorAll('[data-tabs]').forEach(n=>{const group=n.dataset.tabs,go=k=>{open[group]=k;tabs();};
  for(const k in TABS[group]){const b=button(TABS[group][k],()=>go(k),{role:'tab'});b.dataset.tab=group+':'+k;n.append(b);}
  n.onkeydown=e=>{const all=Object.keys(TABS[group]),d={ArrowRight:1,ArrowLeft:-1}[e.key];if(d){e.preventDefault();go(all[(all.indexOf(open[group])+d+all.length)%all.length]);n.querySelector('.on').focus();}};});
function tabs(){const live=k=>{const [a,b]=k.split(':');return open[a]===b;};document.querySelectorAll('[data-pane]').forEach(p=>p.classList.toggle('on',live(p.dataset.pane)));
  document.querySelectorAll('[data-tab]').forEach(b=>{const on=live(b.dataset.tab);b.classList.toggle('on',on);b.setAttribute('aria-selected',on);b.tabIndex=on?0:-1;});
  try{localStorage.setItem('world-2d5-tabs',JSON.stringify(open));}catch{}refresh();drawMarks();}

// ---------------------------------------------------------------- sliders and rows of buttons
function slider(box,label,min,max,step,get,set){const l=el('label','',{className:'s'}),name=el('span',label,{title:label}),i=el('input','',{type:'range',min,max,step,value:get()}),o=el('output','');
  i.setAttribute('aria-label',label);const tell=()=>{const v=get();o.textContent=Math.abs(v)>=10?Math.round(v*10)/10:Math.round(v*100)/100;};tell();i.oninput=()=>{set(+i.value);tell();};l.append(name,o,i);box.append(l);
  l.sync=()=>{if(document.activeElement!==i)i.value=get();tell();};return l;}
function choices(box,list,get,set,label=words){box.replaceChildren(...list.map(v=>{const b=button(label(v),()=>{set(v);});b.dataset.v=v;b.classList.toggle('on',get()===v);b.setAttribute('aria-pressed',get()===v);return b;}));}
const press=(box,value)=>[...box.children].forEach(b=>{if(b.dataset.v===undefined)return;const on=b.dataset.v===String(value);b.classList.toggle('on',on);b.setAttribute('aria-pressed',on);});
const toggle=(b,on)=>{b.classList.toggle('on',!!on);b.setAttribute('aria-pressed',!!on);};

// ---------------------------------------------------------------- left: the things of the scene
const labelOf=t=>KINDS_OF[t.kind]?.label||t.kind;
function fillThings(){const box=$('#things'),list=S.scene.things,order=[];list.forEach((t,i)=>{if(t.inside!=null)return;order.push(i);list.forEach((u,k)=>{if(u.inside===i)order.push(k);});});
  box.replaceChildren(...order.map(i=>{const t=list[i],b=button(`${i+1}. ${labelOf(t)}${t.seed>1?' · '+t.seed:''}`,()=>select(i),{role:'option'});b.className=(t.inside!=null?'in ':'')+(i===S.sel?'on':'');b.setAttribute('aria-selected',i===S.sel);return b;}));
  $('#count').textContent=`(${list.length})`;box.querySelector('.on')?.scrollIntoView({block:'nearest'});
  for(const id of['copyThing','removeThing','turnLeft','turnRight'])$('#'+id).disabled=!thingOf(S.sel);}
function select(i){S.sel=i;fillThings();fillSettings();drawMarks();cameraPanel();doorButton();}
// a spot near where the camera looks that nothing else stands on
function freeSpot(k){let lo=[0,0],hi=[0,0];for(let n=0;n<k.nv;n++){const x=k.v[n*8],z=k.v[n*8+2];lo=[Math.min(lo[0],x),Math.min(lo[1],z)];hi=[Math.max(hi[0],x),Math.max(hi[1],z)];}
  const taken=F.lumps.filter(l=>!l.ground&&l.thing>=0),c=S.cam.at;
  for(let n=0;n<300;n++){const a=n*2.4,r=.35*Math.sqrt(n),x=Math.round((c[0]+Math.cos(a)*r*1.6)*4)/4,z=Math.round((c[2]+Math.sin(a)*r*1.6)*4)/4;
    if(!taken.some(l=>x+lo[0]<l.hi[0]+.1&&x+hi[0]>l.lo[0]-.1&&z+lo[1]<l.hi[2]+.1&&z+hi[1]>l.lo[2]-.1))return [x,z];}return [c[0],c[2]];}
function addThing(kind,seed=1){const t={kind,seed};let k;try{k=solidOf(seasoned(KINDS_OF[kind])?{...t,season:S.light.season,at:[0,0]}:{...t,at:[0,0]});}catch(e){say1(`Could not build ${kind}: ${e.message}`);return;}
  S.scene.things.push({...t,at:freeSpot(k),turn:0});S.sel=S.scene.things.length-1;redo();freshWorld();fillThings();fillSettings();cameraPanel();}
// removing a house takes what is in it with it
function removeThing(i){prune(new Set([i,...insideOf(i)]));S.sel=-1;changed();}
const insideOf=i=>S.scene.things.map((t,k)=>t.inside===i?k:-1).filter(k=>k>=0);
// takes things out of the list and counts the others anew
function prune(gone){const to=[];let n=0;S.scene.things.forEach((t,k)=>to[k]=gone.has(k)?-1:n++);
  S.scene.things=S.scene.things.filter((t,k)=>!gone.has(k));for(const t of S.scene.things)if(t.inside!=null)t.inside=to[t.inside];
  S.scene.people=S.scene.people.filter(p=>p.inside==null||!gone.has(p.inside));for(const p of S.scene.people)if(p.inside!=null)p.inside=to[p.inside];
  S.sel=to[S.sel]??-1;S.inHouse=to[S.inHouse]??-1;S.who=Math.min(S.who,Math.max(0,S.scene.people.length-1));}
function furnished(i,guest){try{return globalThis.furnish(wholeOf(thingOf(i)),i).map(x=>({...x,inside:i,...guest&&{guest:true}}));}catch(e){say1('Could not furnish: '+e.message);return [];}}
// the house's furniture is taken out and put in anew, after its shape has changed
function refurnish(i){const t=thingOf(i),had=insideOf(i);if(!had.length||!globalThis.furnish)return;const guest=thingOf(had[0]).guest;prune(new Set(had));const h=S.scene.things.indexOf(t);S.scene.things.push(...furnished(h,guest));S.sel=h;}
// every setting and the seed, drawn anew
function randomise(t){const K=KINDS_OF[t.kind];for(const k in K.range){const [,,min,max,step]=K.range[k];t[k]=+(min+Math.round(Math.random()*(max-min)/step)*step).toFixed(4);}
  for(const k in K.choose)if(k!=='season'){const list=K.choose[k][2];t[k]=list[Math.floor(Math.random()*list.length)];}t.seed=1+Math.floor(Math.random()*999);
  if(t.kind==='house')refurnish(S.scene.things.indexOf(t));redo();fillThings();fillSettings();}
function copyThing(i){const t=thingOf(i),n=S.scene.things.length,at=t.at.slice(),x=at.length===3?[0,2]:[0,1];at[x[0]]+=1;at[x[1]]+=1;S.scene.things.push({...structuredClone(t),at});
  S.scene.things.forEach((u,k)=>{if(k<n&&u.inside===i)S.scene.things.push({...structuredClone(u),inside:n});});S.sel=n;changed();}
function turnThing(i,by){const t=thingOf(i);if(!t)return;t.turn=(((t.turn||0)+by+540)%360)-180;changed();}
// dx, dz in the world; a thing inside a house is kept in the house's own metres
function nudge(i,dx,dz){const t=thingOf(i);if(!t)return;const d=t.inside!=null?app(ry(-placeOf(S.scene,thingOf(t.inside)).turn*RAD),[dx,0,dz]):[dx,0,dz],z=t.at.length===3?2:1;t.at=t.at.slice();t.at[0]=+(t.at[0]+d[0]).toFixed(3);t.at[z]=+(t.at[z]+d[2]).toFixed(3);redo();}
function loadScene(name){const s=SCENES[name]();setScene(s);S.light={hour:15,weather:'clear',haze:1,season:s.ground?.season||'summer',wind:S.light.wind??.5,...s.light};
  S.cam=widened(camOf(s.camera));S.mode=s.camera?.eye||(s.camera?.fov>1)?'free':'street';glide=null;S.hide={roof:false,front:false,upper:false};for(const h of s.hide||[])S.hide[h]=true;asInside();urgent=true;showPanel();changed();}
// a scene that starts at one of a house's set cameras is shown as Inside, with that camera pressed
function asInside(){const h=houseNow(),n=roomCamsOf(h).findIndex(c=>len(sub(c.cam.at,S.cam.at))<.05&&Math.abs(c.cam.span-S.cam.span)<.05);if(n>=0){S.mode='inside';S.insideAt=n;S.inHouse=h;}}
// a flat view is widened until the box, whatever its shape, shows a street: 19 metres across
function widened(c){const [W,H]=frameSize();return c.fov>=1?c:{...c,span:Math.max(c.span,+(19*H/W).toFixed(2))};}
function setScene(s){using_=null;chosen=null;$('#act').hidden=true;S.scene={...s,ground:s.ground??{},things:(s.things||[]).map(t=>({...t,at:t.at.slice()})),people:(s.people||[]).map(p=>({...p,at:(p.at||[0,0]).slice()}))};delete S.scene.camera;delete S.scene.light;delete S.scene.hide;S.sel=-1;S.who=0;S.inHouse=-1;S.back=null;S.follow=false;S.dayPassing=false;}

function fillSettings(){const box=$('#settings'),t=thingOf(S.sel);box.replaceChildren();
  if(!t){box.append(el('p','Choose a thing: click it in the picture or in the list of the Scene tab.',{className:'noted'}));return;}
  const K=KINDS_OF[t.kind];if(!K){box.append(el('p',`There is no kind "${t.kind}".`,{className:'noted'}));return;}
  box.append(el('h2',`${S.sel+1}. ${K.label||K.name}`));
  const two=el('div','',{className:'two'});box.append(two);
  const set=(k,v)=>{t[k]=v;redo();fillThings();};
  for(const k in K.range){const [name,def,min,max,step]=K.range[k];slider(two,name,min,max,step,()=>t[k]??def,v=>set(k,v));}
  slider(two,'Turned',-180,180,5,()=>t.turn||0,v=>set('turn',v));
  for(const k in K.choose){if(k==='season')continue;const [name,def,list]=K.choose[k],row=el('div','',{className:'row'});row.setAttribute('role','group');row.setAttribute('aria-label',name);box.append(el('h2',name),row);
    const get=()=>t[k]??def,paint=()=>choices(row,list,get,v=>{set(k,v);paint();});paint();}
  const seeds=el('div','',{className:'row'}),seed=el('span',`Seed ${t.seed||1}`);
  seeds.append(seed,button('Another one',()=>{set('seed',(t.seed||1)+1);seed.textContent=`Seed ${t.seed}`;}),button('The one before',()=>{set('seed',Math.max(1,(t.seed||1)-1));seed.textContent=`Seed ${t.seed}`;}),button(t.kind==='house'?'Random house':'Random',()=>randomise(t)),button('See 8 like it',()=>{cat.seeds=true;cat.kind=t.kind;cat.group=K.group||'other';open.left='catalogue';tabs();}));
  box.append(el('h2','Which one'),seeds);
  if(t.kind!=='house')return;const row=el('div','',{className:'row'});box.append(row);row.append(button('Go inside',()=>goInside(S.scene.things.indexOf(t))));
  if(globalThis.furnish)row.append(button('Furnish the inside',()=>{prune(new Set(insideOf(S.scene.things.indexOf(t))));const h=S.scene.things.indexOf(t);S.scene.things.push(...furnished(h));S.sel=h;changed();}));}

// ---------------------------------------------------------------- left: the catalogue, one small picture a frame
const cat={group:'',seeds:false,kind:'',cells:[],queue:[],built:'',size:[132,112],store:new Map(),view:null,stamp:0};
const CAT_LIGHT={hour:14,weather:'clear'},floors=new Map();
function floorOf(r){const R=Math.ceil(r*2)/2;let k=floors.get(R);if(!k){k=new Kit();const m=k.mat('#7d8a62','earth',(u,w,q)=>{q.l+=(noise(u*2,w*2)-.5)*.1;});k.sheet('floor',m,1,24,(s,t)=>[Math.sin(t*TAU)*R*s,-.005,Math.cos(t*TAU)*R*s],{out:[0,1,0]});floors.set(R,k);}return k;}
// the whole thing in a small picture, seen from before and a little aside
function portrait(kind,seed){const [W,H]=cat.size,k=solidOf({kind,seed,at:[0,0],...seasoned(KINDS_OF[kind])?{season:S.light.season}:{}});
  const lo=[1e9,1e9,1e9],hi=[-1e9,-1e9,-1e9];for(let n=0;n<k.nv*8;n+=8)for(let a=0;a<3;a++){lo[a]=Math.min(lo[a],k.v[n+a]);hi[a]=Math.max(hi[a],k.v[n+a]);}
  if(!k.nv)return null;const at=mul(add(lo,hi),.5),yaw=28,pitch=28,R=mm(rx(pitch*RAD),ry(-yaw*RAD));let ex=.05,ey=.05;
  for(let c=0;c<8;c++){const v=app(R,sub([c&1?hi[0]:lo[0],c&2?hi[1]:lo[1],c&4?hi[2]:lo[2]],at));ex=Math.max(ex,Math.abs(v[0]));ey=Math.max(ey,Math.abs(v[1]));}
  const w=new World();w.take(floorOf(Math.max(hi[0]-lo[0],hi[2]-lo[2],.3)*.62),{ground:true});w.take(k,{thing:0});
  const P=cat.view||(cat.view=new View(W,H)),style={...styleFor('above.still'),lines:0,samples:2,bloom:0};P.styled({still:style,live:style});P.setWorld(w,CAT_LIGHT,{most:0});P.look({at,yaw,pitch,span:2.1*Math.max(ey,ex*H/W),fov:0});P.draw();return cutout(P);}
function fillCatalogue(){const groups=groupsOf();if(!groups.includes(cat.group))cat.group=groups.includes('things')?'things':groups[0];
  const kinds=inGroup(cat.group);if(!kinds.some(K=>K.name===cat.kind))cat.kind=kinds[0]?.name||'';
  choices($('#groups'),groups,()=>cat.group,v=>{cat.group=v;fillCatalogue();});toggle($('#byKinds'),!cat.seeds);toggle($('#bySeeds'),cat.seeds);
  const sel=$('#seedKind');sel.hidden=!cat.seeds;sel.replaceChildren(...kinds.map(K=>el('option',K.label||K.name,{value:K.name})));sel.value=cat.kind;
  const want=cat.seeds?Array.from({length:8},(_,i)=>({kind:cat.kind,seed:i+1,label:`${words(cat.kind)} ${i+1}`})):kinds.map(K=>({kind:K.name,seed:1,label:K.label||K.name}));
  const key=JSON.stringify([cat.group,cat.seeds,want.map(c=>c.kind)]);
  if(key!==cat.built){cat.built=key;cat.cells=want.map(c=>{const f=el('figure','',{className:'pick',tabIndex:0,title:`Put ${c.label} into the scene`}),cv=el('canvas','',{width:cat.size[0],height:cat.size[1]}),cap=el('figcaption',c.label);f.append(cv,cap);f.setAttribute('role','button');
      f.onclick=()=>addThing(c.kind,c.seed);f.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();addThing(c.kind,c.seed);}};return {...c,f,cv,done:''};});$('#catalogue').replaceChildren(...cat.cells.map(c=>c.f));}
  fit();queueCells();}
function queueCells(){cat.queue=cat.cells.filter(c=>c.done!==`${S.light.season} ${cat.stamp}`);}
// as many columns as let all be seen without scrolling, if they stay large enough to read
function fit(){const b=$('#catalogue'),n=cat.cells.length,W=b.clientWidth,H=b.clientHeight;if(!n||!W||!H)return;const shape=cat.size[0]/cat.size[1];let best=0,cols=2;
  for(let k=2;k<=7;k++){const rows=Math.ceil(n/k),w=Math.min((W-4*(k-1))/k-4,((H-4*(rows-1))/rows-31)*shape,190);if(w>best){best=w;cols=k;}}
  if(best<56){cols=Math.max(2,Math.floor(W/66));best=(W-14-4*(cols-1))/cols-4;}b.style.gridTemplateColumns=`repeat(${cols},${Math.floor(best)+4}px)`;}
function drawCell(){const c=cat.queue.shift();if(!c)return;const stamp=`${S.light.season} ${cat.stamp}`,key=`${c.kind}|${c.seed}|${stamp}`;let img=cat.store.get(key);
  if(img===undefined){try{img=portrait(c.kind,c.seed);}catch(e){img=null;c.f.title=`${c.label} could not be built: ${e.message}`;}if(cat.store.size>300)cat.store.clear();cat.store.set(key,img);}
  if(img)c.cv.getContext('2d').putImageData(img,0,0);c.done=stamp;}
$('#byKinds').onclick=()=>{cat.seeds=false;fillCatalogue();};$('#bySeeds').onclick=()=>{cat.seeds=true;fillCatalogue();};$('#seedKind').onchange=e=>{cat.kind=e.target.value;fillCatalogue();};

// ---------------------------------------------------------------- left: people
function fillPeople(){const list=S.scene.people,box=$('#people');S.who=clamp(S.who,0,Math.max(0,list.length-1));
  box.replaceChildren(...list.map((p,i)=>{const b=button(personName(p,i),()=>{S.who=i;fillPeople();drawMarks();},{role:'option'});b.className=i===S.who?'on':'';b.setAttribute('aria-selected',i===S.who);return b;}));
  const p=list[S.who];for(const id of['removePerson','otherPerson','stand','walkAlong','personLeft','personRight'])$('#'+id).disabled=!p;
  toggle($('#stand'),p&&!p.path);toggle($('#walkAlong'),p?.path);press($('#actions'),p?.action||'idle');box.querySelector('.on')?.scrollIntoView({block:'nearest'});}
const onPerson=fn=>()=>{const p=S.scene.people[S.who];if(!p)return;fn(p);touched();fillPeople();};
// a round in front of where they stand: out, a step aside, and back
function walkRound(p){const t=(p.turn||0)*RAD,f=[Math.sin(t),Math.cos(t)],r=[f[1],-f[0]],at=(a,b)=>[+(p.at[0]+f[0]*a+r[0]*b).toFixed(2),+(p.at[1]+f[1]*a+r[1]*b).toFixed(2)];p.path=[at(0,0),at(3.5,0),at(3.5,1.2),at(0,1.2)];}
const stopWalking=p=>{if(!p.path)return;const now=standing(p,clock);p.at=now.at.slice();p.turn=now.turn;p.y=now.y;delete p.path;if(ACTIONS[p.action]?.speed)p.action='idle';};
$('#addPerson').onclick=()=>{const n=1+Math.floor(hash(S.scene.people.length*7.7+S.cam.at[0])*900),spot=S.scene.people.length;
  S.scene.people.push({person:someone(n),action:'idle',at:[+(S.cam.at[0]+(spot%5-2)*.7).toFixed(2),+(S.cam.at[2]+2).toFixed(2)],turn:0,own:hash(n)});S.who=spot;S.people=true;toggle(showButtons.people,true);touched();fillPeople();};
$('#removePerson').onclick=()=>{S.scene.people.splice(S.who,1);S.who=Math.max(0,S.who-1);touched();fillPeople();};
$('#otherPerson').onclick=onPerson(p=>{p.who=(p.who??S.who*31)+1;p.person=someone(p.who);});
$('#stand').onclick=onPerson(stopWalking);
$('#walkAlong').onclick=onPerson(p=>{if(p.path)return;walkRound(p);p.action='walk';});
$('#personLeft').onclick=onPerson(p=>{stopWalking(p);p.turn=(p.turn||0)-30;});$('#personRight').onclick=onPerson(p=>{stopWalking(p);p.turn=(p.turn||0)+30;});
$('#actions').replaceChildren(...Object.keys(ACTIONS).map(a=>{const b=button(words(a),onPerson(p=>{if(p.path&&!ACTIONS[a].speed)stopWalking(p);p.action=a;}));b.dataset.v=a;return b;}));

let cutAt=0;
// ---------------------------------------------------------------- the camera
const houses=()=>S.scene.things.map((t,i)=>[t,i]).filter(([t])=>t.kind==='house');
const houseNow=()=>thingOf(S.inHouse)?.kind==='house'?S.inHouse:thingOf(S.sel)?.kind==='house'?S.sel:thingOf(thingOf(S.sel)?.inside)?.kind==='house'?thingOf(S.sel).inside:houses()[0]?.[1]??-1;
// the set cameras of a house, in the world
function roomCamsOf(i){const t=thingOf(i);if(!t||!globalThis.roomCameras)return [];try{return globalThis.roomCameras(wholeOf(t)).map((c,n)=>({name:c.name||`Camera ${n+1}`,zone:c.zone,
  cam:camOf({eye:toWorld(i,c.eye),at:toWorld(i,c.at),fov:c.fov,roll:c.roll})}));}catch(e){say1('Room cameras failed: '+e.message);return [];}}
function glideTo(to,cut){const from=S.cam;if(cut||frozen){glide=null;S.cam=to;}else glide={from:structuredClone(from),to,began:performance.now()};moved();cameraPanel();}
const STREET={yaw:0,pitch:45,span:14,fov:0,roll:0};
// the near side of the chosen thing, else the chosen person, else where the camera looks already; at eye height
function closeAt(){const L=F.lumps.find(l=>l.thing===S.sel&&!l.ground),p=shownPeople[S.who]||S.scene.people[S.who],a=S.cam.yaw*RAD;
  if(L&&L.lo[0]<=L.hi[0]){const hx=(L.hi[0]-L.lo[0])/2,hz=(L.hi[2]-L.lo[2])/2,r=Math.hypot(hx*Math.sin(a),hz*Math.cos(a));return [L.lo[0]+hx+Math.sin(a)*r,Math.max(0,L.lo[1])+1.3,L.lo[2]+hz+Math.cos(a)*r];}
  return p?[p.at[0],(p.y||0)+1.3,p.at[1]]:[S.cam.at[0],1.3,S.cam.at[2]];}
const indoors=()=>S.mode==='inside'||S.inHouse>=0;
function goInside(h){if(thingOf(h)?.kind!=='house'||!globalThis.roomCameras)return;dark.through(()=>{chosen=null;urgent=true;if(!indoors())S.back={cam:structuredClone(S.cam),mode:S.mode};stopFollow();
  if(S.inHouse>=0&&S.inHouse!==h){const t=thingOf(h);dropGuests();h=S.scene.things.indexOf(t);}
  // an empty house is furnished for the visit; the furniture goes again with the visitor
  if(!insideOf(h).length&&globalThis.furnish){S.scene.things.push(...furnished(h,true));redo();}
  S.sel=S.inHouse=h;S.mode='inside';S.insideAt=0;glide=null;inside(0);moved();fillThings();if(open.left==='settings')fillSettings();});}
function dropGuests(){const gone=new Set(S.scene.things.map((t,k)=>t.guest?k:-1).filter(k=>k>=0));if(gone.size){prune(gone);redo();}}
function leaveNow(){const h=houseNow(),t=thingOf(h);stopFollow();const back=S.back,at=t?placeOf(S.scene,t).at:S.cam.at;dropGuests();S.inHouse=-1;S.back=null;
  S.mode=back?.mode??'street';glide=null;chosen=null;urgent=true;S.cam=back?.cam??widened({...STREET,at:[at[0],1,at[2]]});moved();cameraPanel();fillThings();if(open.left==='settings')fillSettings();if(open.left==='people')fillPeople();}
function doorButton(){const b=$('#door'),in_=indoors(),h=thingOf(S.sel)?.kind==='house'?S.sel:-1;b.hidden=!globalThis.roomCameras||!in_&&h<0;b.textContent=in_?'Back to the street':'Go inside';b.classList.toggle('on',in_);}
$('#door').onclick=()=>{if(indoors())dark.through(leaveNow);else goInside(S.sel);};
function mode(m){
  if(m==='inside'){if(S.mode==='inside')return;const h=houseNow();if(h<0)say1('There is no house to go into.');else goInside(h);return;}
  // Free stays where it is, also in a room; the street and the near view are outside
  if(m!=='free'&&indoors()){dark.through(()=>{leaveNow();if(m==='close')modeNow(m);});return;}
  modeNow(m);}
function modeNow(m){S.mode=m;stopFollow();const at=S.cam.at;
  if(m==='street')glideTo(widened({...STREET,at:[at[0],1,at[2]]}));
  else if(m==='close')glideTo({yaw:S.cam.yaw,pitch:7,span:4.2,fov:58,roll:0,at:closeAt()});
  else{if(S.cam.fov<1)glideTo({...S.cam,fov:30});else cameraPanel();}}
function inside(n){const h=houseNow(),cams=roomCamsOf(h);if(!cams.length){cameraPanel();return;}S.insideAt=clamp(n,0,cams.length-1);cutAt=performance.now();chosen=null;$('#act').hidden=true;glideTo(cams[S.insideAt].cam,true);}
// one who walks the room while the cameras follow: a person who already does, else one the page adds and takes away again
function startFollow(){const h=houseNow();if(!roomPath(h))return;S.follow=true;if(!S.scene.people.some(p=>p.path==='room'&&p.inside===h)){const first=roomPath(h)[0];S.scene.people.push({person:someone(11),action:'walk',at:[first[0],first[1]],y:first[2],path:'room',inside:h,turn:0,guest:true});}
  S.people=true;toggle(showButtons.people,true);touched();fillPeople();cameraPanel();}
function stopFollow(){if(!S.follow&&!S.scene.people.some(p=>p.guest))return;S.follow=false;S.scene.people=S.scene.people.filter(p=>!p.guest);touched();fillPeople();}
function followWalker(){const h=houseNow(),i=S.scene.people.findIndex(p=>p.path==='room'&&p.inside===h);if(i<0)return;const p=standing(S.scene.people[i],clock),q=toHouse(h,[p.at[0],p.y||0,p.at[1]]),cams=roomCamsOf(h);
  const within=(z,m=0)=>z&&q[0]>=z.x0-m&&q[0]<=z.x1+m&&q[2]>=z.z0-m&&q[2]<=z.z1+m;if(!shown||shown.rough||performance.now()-cutAt<1200||within(cams[S.insideAt]?.zone,.15))return;const n=cams.findIndex(c=>within(c.zone));if(n>=0&&n!==S.insideAt)inside(n);}
$('#follow').onclick=()=>{if(S.follow)stopFollow();else startFollow();cameraPanel();};
document.querySelectorAll('[data-mode]').forEach(b=>b.onclick=()=>mode(b.dataset.mode));

const camSliders=[];
const setCam=(k,v)=>{glide=null;S.cam={...S.cam,[k]:v};if(S.mode!=='free'&&(k!=='span'&&k!=='yaw')){S.mode='free';stopFollow();cameraPanel();}moved();};
for(const [k,label,min,max,step] of[['yaw','Turn',-180,180,1],['pitch','Height of view',0,90,1],['span','Metres seen',1,60,.1],['fov','Perspective',0,80,1],['roll','Tilt',-30,30,1]])
  camSliders.push(slider($('#cameraSliders'),label,min,max,step,()=>S.cam[k],v=>setCam(k,v)));
function cameraPanel(){doorButton();if(open.right==='style')stylePanel();document.querySelectorAll('[data-mode]').forEach(b=>toggle(b,b.dataset.mode===S.mode));camSliders.forEach(s=>s.sync());
  const isIn=S.mode==='inside';$('#inside').hidden=!isIn;if(!isIn)return;const h=houseNow(),cams=roomCamsOf(h);
  $('#insideName').textContent=cams.length?`Cameras of the house ${h+1}`:globalThis.roomCameras?'There is no house with a room here.':'The rooms are not built yet.';
  const row=$('#roomCams');row.replaceChildren(...cams.map((c,n)=>{const b=button(`${n+1}. ${words(c.name)}`,()=>{S.insideAt=n;stopFollow();inside(n);});toggle(b,n===S.insideAt);return b;}));
  $('#follow').disabled=!cams.length||!globalThis.walkIn;toggle($('#follow'),S.follow);}

// ---------------------------------------------------------------- light and season
const hourSlider=slider($('#hourSlider'),'Hour of the day',0,24,.25,()=>S.light.hour,v=>{S.light.hour=v;relight();});
const hazeSlider=slider($('#hazeSlider'),'Haze',0,3,.05,()=>S.light.haze??1,v=>{S.light.haze=v;relight();});
// the wind moves only what is drawn live, so the still picture stays
const windSlider=slider($('#windSlider'),'Wind',0,1,.05,()=>S.light.wind??.5,v=>{S.light.wind=v;nextLive=0;}); // at rest the leaves go back
choices($('#weathers'),Object.keys(WEATHER),()=>S.light.weather,v=>{S.light.weather=v;press($('#weathers'),v);relight();},v=>v==='rain'?'Rain or snow':WEATHER[v][0]);
choices($('#seasons'),SEASONS,()=>S.light.season,v=>{S.light.season=v;press($('#seasons'),v);urgent=true;redo();queueCells();});
$('#day').onclick=()=>{S.dayPassing=!S.dayPassing;toggle($('#day'),S.dayPassing);$('#day').textContent=S.dayPassing?'Stop the day':'Let the day pass';touched();};
function lightPanel(){hourSlider.sync();hazeSlider.sync();windSlider.sync();press($('#weathers'),S.light.weather);press($('#seasons'),S.light.season);toggle($('#day'),S.dayPassing);$('#day').textContent=S.dayPassing?'Stop the day':'Let the day pass';}

// ---------------------------------------------------------------- style: two views, a renderer for what stands still and one for what lives
const pick={layer:'still',pal:'room.still',built:''};
const rid=()=>viewNow()+'.'+pick.layer,restyle=()=>{fading=true;touched();};
const styleSliders=[];
// the picture follows the camera, and choosing the other view takes the camera there
function takeTo(v){if(v===viewNow())return;if(v==='room'){const h=houseNow();if(h<0)say1('There is no house to go into.');else goInside(h);}else mode('street');}
choices($('#viewPick'),Object.keys(WORLD_VIEWS),viewNow,takeTo,v=>WORLD_VIEWS[v]);
choices($('#layerPick'),Object.keys(LAYERS),()=>pick.layer,v=>{pick.layer=v;stylePanel();},v=>LAYERS[v]);
$('#follows').onchange=e=>{const id=rid();STYLING.renderers[id].from=e.target.value||null;pick.built='';stylePanel();restyle();};
$('#profiles').replaceChildren(...Object.entries(WORLD_LOOKS).map(([k,[name,about]])=>{const b=button(name,()=>{const R=STYLING.renderers[rid()];R.from=null;R.profile=k;pick.built='';stylePanel();restyle();},{title:about});b.dataset.v=k;return b;}));
const muchSlider=slider($('#much'),'How strong',0,1.5,.05,()=>STYLING.renderers[rid()].much,v=>{STYLING.renderers[rid()].much=v;syncStyle();restyle();});
const standSlider=slider($('#standOut'),'How much live things stand out',0,1,.05,()=>STYLING.standOut[viewNow()],v=>{STYLING.standOut[viewNow()]=v;restyle();});
$('#forget').onclick=()=>{STYLING.renderers[rid()].own={};pick.built='';stylePanel();restyle();};
// the numbers of one renderer: built when another one is chosen, else only their values change
function buildStyle(){const id=rid(),layer=pick.layer;styleSliders.length=0;
  for(const [group,list] of Object.entries(WORLD_STYLE)){const to=$('#st-'+group);to.replaceChildren();
    for(const [k,[name,,min,max,step]] of Object.entries(list)){if(!forLayer(k,layer))continue;const l=slider(to,name,min,max,step,()=>styleFor(id)[k],v=>{setStyle(id,k,v);syncStyle();restyle();});l.dataset.k=k;
      l.firstChild.onclick=e=>{if(!(k in STYLING.renderers[id].own))return;e.preventDefault();delete STYLING.renderers[id].own[k];syncStyle();restyle();};styleSliders.push(l);}}
  for(const [k,[,list]] of Object.entries(WORLD_CHOICES)){const row=$('#ch-'+k);row.replaceChildren(...Object.entries(list).filter(([v])=>v!=='fine'||layer==='still').map(([v,label])=>{const b=button(label,()=>{setStyle(id,k,v);syncStyle();restyle();});b.dataset.v=v;return b;}));}
  pick.built=id;}
function syncStyle(){const id=rid(),R=STYLING.renderers[id],now=styleFor(id),root=STYLING.renderers[followed(id)[0]],follows=R.from!=null;
  for(const l of styleSliders){const k=l.dataset.k,own=k in R.own;l.sync();l.classList.toggle('own',own);l.firstChild.title=l.firstChild.textContent+(own?' — changed here; a click gives it back':'');}
  for(const k in WORLD_CHOICES){press($('#ch-'+k),now[k]);$('#lb-'+k).classList.toggle('own',k in R.own);}
  press($('#profiles'),root.profile);$('#much').hidden=follows;muchSlider.sync();standSlider.sync();$('#forget').disabled=!Object.keys(R.own).length;styleLine();}
for(const k in WORLD_CHOICES)$('#lb-'+k).onclick=()=>{const R=STYLING.renderers[rid()];if(k in R.own){delete R.own[k];syncStyle();restyle();}};
function styleLine(){const id=rid(),R=STYLING.renderers[id],root=STYLING.renderers[followed(id)[0]],n=Object.keys(R.own).length;
  const tall=shown?Math.round(TALL*shown.size[1]/shown.span/shown[pick.layer].point):0;
  $('#styleNow').textContent=`${RENDERERS[id]}: ${WORLD_LOOKS[root.profile][0]}${R.from?', as '+RENDERERS[R.from].toLowerCase():''}${n?`, ${n} of its own`:''}. A person here is ${tall} points tall.`;}
function stylePanel(){const id=rid(),sel=$('#follows');press($('#viewPick'),viewNow());press($('#layerPick'),pick.layer);
  sel.replaceChildren(el('option','Its own style',{value:''}),...Object.keys(RENDERERS).filter(k=>k!==id).map(k=>el('option',RENDERERS[k],{value:k})));sel.value=STYLING.renderers[id].from||'';
  if(pick.built!==id)buildStyle();syncStyle();}

// ---------------------------------------------------------------- palettes: what colours there are
const scopeKey=()=>paletteKey(pick.pal),palette=()=>paletteFor(pick.pal),stripOf=new Map();
choices($('#scope'),Object.keys(PALETTE_SCOPES),()=>STYLING.palette.scope,v=>{STYLING.palette.scope=v;palettePanel();restyle();},v=>PALETTE_SCOPES[v]);
const palSet=()=>{palettePanel();restyle();};
function strip(colours){const s=el('span','',{className:'strip'});s.append(...colours.map(c=>{const i=el('i','');i.style.background=c;return i;}));return s;}
$('#palettes').replaceChildren(...['none','scene','own',...Object.keys(PALETTES)].map(k=>{const label={none:'None',scene:'From the scene',own:'Own'}[k]||PALETTES[k][0],b=button('',()=>{const p=palette();
    // an own palette starts from the colours in use
    if(k==='own'&&p.own.length<2){const used=inUse();p.own=used.length>=2?used.slice(0,256):paletteStrip(makePalette({use:'town16'}));}p.use=k;palSet();},{title:PALETTES[k]?.[1]||label});
  b.dataset.v=k;b.append(el('span',label));if(PALETTES[k])b.append(strip(paletteStrip(makePalette({use:k}))));return b;}));
const countSlider=slider($('#count2'),'Colours',2,256,1,()=>palette().count,v=>{palette().count=v;restyle();});
const mixSlider=slider($('#mixing'),'Mixing of neighbours',0,1,.05,()=>palette().mixing,v=>{palette().mixing=v;restyle();});
// the colours the palette at hand gives the picture now
function inUse(){const layer=pick.pal.endsWith('.live')?'live':'still',p=shown?.[layer].palette;return p?paletteStrip(p):[];}
function swatches(){const p=palette(),box_=$('#swatches'),own=p.use==='own';
  if(own&&box_.contains(document.activeElement))return;
  const used=own?p.own:inUse();$('#usedName').textContent=used.length?`Colours in use (${used.length})`:p.use==='none'?'All colours: no palette':'Colours in use: in the next picture';
  box_.replaceChildren(...used.map((c,i)=>{if(!own){const s=el('i','',{title:c});s.style.background=c;return s;}const w=el('span','',{className:'sw'}),inp=el('input','',{type:'color',value:c});inp.setAttribute('aria-label','Colour '+(i+1));inp.oninput=()=>{p.own[i]=inp.value;restyle();};
    const x=button('×',()=>{p.own.splice(i,1);palSet();},{disabled:p.own.length<=2});x.setAttribute('aria-label','Remove colour '+(i+1));w.append(inp,x);return w;}));
  box_.classList.toggle('edit',own);$('#addColour').hidden=!own;$('#addColour').disabled=p.own.length>=256;}
$('#addColour').onclick=()=>{const p=palette();p.own.push(p.own[p.own.length-1]||'#808080');palSet();};
function palettePanel(){const scope=STYLING.palette.scope,which=$('#which');
  const ids=scope==='view'?Object.keys(WORLD_VIEWS).map(v=>[v+'.still',WORLD_VIEWS[v]]):scope==='renderer'?Object.entries(RENDERERS):[];
  if(ids.length&&!ids.some(([k])=>k===pick.pal))pick.pal=scope==='view'?viewNow()+'.still':rid();
  if(!ids.length)pick.pal=rid();
  which.replaceChildren(...ids.map(([k,label])=>{const b=button(label,()=>{pick.pal=k;palettePanel();});toggle(b,k===pick.pal);return b;}));which.hidden=!ids.length;
  press($('#scope'),scope);press($('#palettes'),palette().use);$('#count2').hidden=palette().use!=='scene';$('#mixing').hidden=palette().use==='none';countSlider.sync();mixSlider.sync();swatches();}

// ---------------------------------------------------------------- the file
const jsonBox=$('#json'),say=s=>{$('#said').textContent=s;};let typing=false;
// numbers are written whole: a rounded camera would give another picture
const written=()=>JSON.stringify({scene:{...S.scene,hide:hidden()},camera:camOf(S.cam),light:S.light,styling:STYLING},null,1);
function fileText(){if(!typing)jsonBox.value=written();}
jsonBox.oninput=()=>{typing=true;say('Changed by hand: press Apply.');};
const numbers=(a,...n)=>Array.isArray(a)&&n.includes(a.length)&&a.every(Number.isFinite);
// gives the first thing that is wrong, in plain words; nothing is changed then
function wrongIn(x){if(!x||typeof x!=='object')return 'the text is not an object';const s=x.scene;if(s){if(!Array.isArray(s.things))return 'scene.things must be a list';
    for(const [i,t] of s.things.entries()){if(!t||!KINDS_OF[t.kind])return `thing ${i+1} has an unknown kind "${t?.kind}"`;if(!numbers(t.at,2,3))return `thing ${i+1} needs "at": [x, z] or [x, y, z]`;if(t.inside!=null&&(!s.things[t.inside]||s.things[t.inside].inside!=null))return `thing ${i+1} is inside a thing that is not there`;}
    for(const [i,p] of(s.people||[]).entries()){if(!p||!numbers(p.at,2))return `person ${i+1} needs "at": [x, z]`;if(p.action&&!ACTIONS[p.action])return `person ${i+1} has an unknown action "${p.action}"`;}}
  const c=x.camera;if(c){if(c.at&&!numbers(c.at,3))return 'camera.at needs three numbers';if(c.eye&&!numbers(c.eye,3))return 'camera.eye needs three numbers';for(const k of['yaw','pitch','span','fov','roll'])if(k in c&&!Number.isFinite(c[k]))return `camera.${k} must be a number`;if(c.span<=0)return 'camera.span must be more than 0';if(c.fov<0||c.fov>120)return 'camera.fov must be between 0 and 120';}
  const l=x.light;if(l){if('hour' in l&&!(l.hour>=0&&l.hour<=24))return 'light.hour must be between 0 and 24';if(l.weather&&!WEATHER[l.weather])return `light.weather must be one of ${Object.keys(WEATHER).join(', ')}`;if(l.season&&!SEASONS.includes(l.season))return `light.season must be one of ${SEASONS.join(', ')}`;if('haze' in l&&!(l.haze>=0))return 'light.haze must be 0 or more';if('wind' in l&&!(l.wind>=0&&l.wind<=1))return 'light.wind must be between 0 and 1';}
  if('styling' in x){const bad=wrongStyling(x.styling);if(bad)return bad;}
  return '';}
function applyText(text){let x;try{x=JSON.parse(text);}catch(e){say('Not applied, this is not valid JSON: '+e.message);return;}const bad=wrongIn(x);if(bad){say('Not applied: '+bad+'.');return;}
  if(x.scene){setScene(x.scene);for(const k in S.hide)S.hide[k]=!!x.scene.hide?.includes(k);showPanel();}if(x.light)S.light={...S.light,...x.light};if(x.camera){S.cam=camOf(x.camera);S.mode=S.cam.fov>1?'free':'street';asInside();}if(x.styling)setStyling(x.styling);
  typing=false;restyled();changed();say('Applied.');}
$('#apply').onclick=()=>applyText(jsonBox.value);
$('#copy').onclick=async()=>{try{await navigator.clipboard.writeText(jsonBox.value);say('Copied.');}catch{jsonBox.select();say('Press Ctrl+C to copy.');}};
$('#save').onclick=()=>{const a=el('a','',{href:URL.createObjectURL(new Blob([jsonBox.value],{type:'application/json'})),download:'world.json'});a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);say('Saved as world.json.');};
$('#load').onchange=async e=>{const f=e.target.files[0];if(f){jsonBox.value=await f.text();applyText(jsonBox.value);e.target.value='';}};
$('#reset').onclick=()=>{typing=false;setStyling(freshStyling());restyled();loadScene(sceneNames()[0]);say('Reset to the first ready scene.');};

// after a whole styling has come in
function restyled(){pick.built='';cat.stamp++;glide=null;layoutFrame();framePanel();}

// ---------------------------------------------------------------- what is shown
const showButtons={};
for(const [k,label] of[['roof','Roof'],['front','Front wall'],['upper','Upper floor'],['people','People'],['lamps','Shadows of lamps']]){
  const isHide=k in S.hide,b=button(label,()=>{if(isHide)S.hide[k]=!S.hide[k];else if(k==='people')S.people=!S.people;else S.lampShadows=!S.lampShadows;showPanel();if(k==='people')touched();else relight();});showButtons[k]=b;$('#shows').append(b);}
function showPanel(){for(const k in showButtons)toggle(showButtons[k],k in S.hide?!S.hide[k]:k==='people'?S.people:S.lampShadows);}
choices($('#frames'),['whole','4:3'],()=>STYLING.frame,v=>{STYLING.frame=v;framePanel();layoutFrame();restyle();},v=>v==='whole'?'Whole':v);
function framePanel(){press($('#frames'),STYLING.frame);}
$('#doorScene').checked=S.doorScene;$('#doorScene').onchange=e=>{S.doorScene=e.target.checked;try{localStorage.setItem('world-2d5-doorscene',S.doorScene?'1':'0');}catch{}};

// ---------------------------------------------------------------- the mouse on the picture
const spotOf=e=>{const r=frame.getBoundingClientRect();return [clamp(e.clientX-r.left,0,r.width-1),clamp(e.clientY-r.top,0,r.height-1)];};
function pickAt(e){const h=hitAt(...spotOf(e));chosen=null;
  if(h?.person!=null){S.who=h.person;open.left='people';tabs();placeAct();return;}
  // a thing that can be used shows its label; the settings shown stay as they are
  if(h?.use){chosen={thing:h.thing,part:h.part};S.sel=h.thing;fillThings();drawMarks();cameraPanel();if(open.left==='settings')fillSettings();placeAct();return;}
  select(h?h.thing:-1);placeAct();if(S.sel>=0&&(open.left==='scene'||open.left==='people')){open.left='settings';tabs();}else if(open.left==='people'){open.left='scene';tabs();}}
let hoverAt=0;
living.onpointerdown=e=>{e.preventDefault();living.focus();drag={x:e.clientX,y:e.clientY,sx:e.clientX,sy:e.clientY,pan:e.button===2||e.shiftKey,far:false};living.setPointerCapture(e.pointerId);};
living.onpointermove=e=>{if(!drag){const now=performance.now();if(now-hoverAt>60){hoverAt=now;living.style.cursor=hitAt(...spotOf(e))?.use?'pointer':'';}return;}
  const dx=e.clientX-drag.x,dy=e.clientY-drag.y;if(!drag.far&&Math.hypot(e.clientX-drag.sx,e.clientY-drag.sy)<4)return;drag.far=true;drag.x=e.clientX;drag.y=e.clientY;glide=null;chosen=null;$('#act').hidden=true;const c=S.cam;
  if(drag.pan){const m=c.span/frameSize()[1],a=c.yaw*RAD,right=[Math.cos(a),0,-Math.sin(a)],near=[Math.sin(a),0,Math.cos(a)],k=m/Math.max(.35,Math.sin(Math.abs(c.pitch)*RAD));S.cam={...c,at:add(c.at,add(mul(right,-dx*m),mul(near,-dy*k)))};}
  else S.cam={...c,yaw:((c.yaw-dx*.4+540)%360)-180,pitch:clamp(c.pitch+dy*.3,0,90)};
  if(S.mode==='inside'||!drag.pan&&S.mode!=='free'){if(S.mode==='inside')stopFollow();S.mode='free';}moved();cameraPanel();};
living.onpointerup=e=>{if(drag&&!drag.far&&!drag.pan&&shown)pickAt(e);drag=null;};living.onpointercancel=()=>drag=null;
living.oncontextmenu=e=>e.preventDefault();
living.ondblclick=e=>{if(indoors())return;const h=hitAt(...spotOf(e));if(h&&h.thing!=null&&thingOf(h.thing)?.kind==='house')goInside(h.thing);};
living.addEventListener('wheel',e=>{e.preventDefault();glide=null;chosen=null;$('#act').hidden=true;S.cam={...S.cam,span:clamp(S.cam.span*(e.deltaY>0?1.12:1/1.12),1,60)};moved();cameraPanel();},{passive:false});
// while a button of the mouse is down anywhere (a slider dragged), the picture stays rough
addEventListener('pointerdown',()=>held=true,true);for(const k of['pointerup','pointercancel','blur'])addEventListener(k,()=>{held=false;lastTouch=performance.now();},true);

// ---------------------------------------------------------------- keys
addEventListener('keydown',e=>{const t=e.target;if(t.matches('input,textarea,select,[role=tab]')||e.ctrlKey||e.altKey||e.metaKey)return;
  const d={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key],people=open.left==='people',p=S.scene.people[S.who];
  if(d){if(people?!p:!thingOf(S.sel))return;e.preventDefault();const a=Math.round(S.cam.yaw/90)*90*RAD,m=e.shiftKey?1:.25,dx=(Math.cos(a)*d[0]+Math.sin(a)*d[1])*m,dz=(-Math.sin(a)*d[0]+Math.cos(a)*d[1])*m;
    if(people){stopWalking(p);p.at=[+(p.at[0]+dx).toFixed(2),+(p.at[1]+dz).toFixed(2)];touched();fillPeople();}else nudge(S.sel,dx,dz);}
  else if(e.key==='Delete'&&!people&&thingOf(S.sel))removeThing(S.sel);else if(e.key==='Escape'){chosen=null;placeAct();select(-1);}else if(e.key==='e'||e.key==='E'){if(chosen&&!$('#act').hidden)act();}});
$('#add').onclick=()=>addThing($('#kindToAdd').value);$('#copyThing').onclick=()=>copyThing(S.sel);$('#removeThing').onclick=()=>removeThing(S.sel);
$('#turnLeft').onclick=()=>turnThing(S.sel,-15);$('#turnRight').onclick=()=>turnThing(S.sel,15);

// ---------------------------------------------------------------- what the panels say
function refresh(){if(open.left==='catalogue')fillCatalogue();else if(open.left==='people')fillPeople();else if(open.left==='settings')fillSettings();else fillThings();
  if(open.right==='camera')cameraPanel();else if(open.right==='light')lightPanel();else if(open.right==='style')stylePanel();else if(open.right==='palette')palettePanel();else fileText();}
function fillStatic(){$('#kindToAdd').replaceChildren(...groupsOf().map(x=>{const o=el('optgroup','',{label:words(x)});o.append(...inGroup(x).map(K=>el('option',K.label||K.name,{value:K.name})));return o;}));
  $('#ready').replaceChildren(...sceneNames().map(n=>button(words(n),()=>{try{loadScene(n);}catch(e){say1(`Scene ${n} failed: ${e.message}`);}})));}

// ---------------------------------------------------------------- the clock
let last=performance.now(),dayAt=0;
// while nothing else is to do: the other cameras of the room, so that going round it cuts at once
function ahead(){if(S.mode!=='inside')return false;for(const c of roomCamsOf(houseNow())){const w=wants(c.cam,'room');if(!stills.has(w.key)){job=painting(entryFor(w,false));job.ahead=true;return true;}}return false;}
function paintNext(now){const busy=held||!!drag||!!glide||S.dayPassing,inUse_=!!using_&&!using_.done;
  if(stale){const w=wants(S.cam,viewNow());stale=false;allAhead=false;wanted=w;if(job&&job.e.key!==w.key)job=null;else if(job)job.ahead=false;}
  const w=wanted;
  if(shown?.key!==w.key){const made=stills.get(w.key);
    if(made){keep(made);show(made,fading?'fade':'cut',true);return;}
    if(shown&&!shown.rough&&shown.shape===w.shape){develop(w);return;}
    if(!frozen&&(urgent||busy||!shown)){if(shown?.key!==w.key+'~'){const j=painting(entryFor(w,true));while(!step(j,1e9));j.e.cost=j.spent;show(j.e,'cut');cost.still=j.spent;showTime();}urgent=false;return;}
    if(inUse_||now-lastTouch<(frozen?0:150))return;
    if(!job){job=painting(entryFor(w,false));document.body.dataset.drawn='working';}
    if(step(job,14)){const e=job.e;job=null;keep(e);urgent=false;show(e,fading||shown?.rough?'fade':'cut');fading=false;}return;}
  if(busy||inUse_||frozen||now-lastTouch<400)return;
  if(job?.ahead){if(step(job,10)){keep(job.e);job=null;}return;}
  if(job)job=null;if(cat.queue.length&&open.left==='catalogue'){drawCell();return;}if(!allAhead&&!(allAhead=!ahead()))return;dark.prepare();}
function tick(now){const dt=Math.min(.1,(now-last)/1000);last=now;if(!frozen)clock+=dt*(TUNE.speed??1);
  if(glide){const k=clamp((now-glide.began)/600,0,1),e=ease(k),a=glide.from,b=glide.to,turn=((b.yaw-a.yaw+540)%360)-180;
    S.cam={at:a.at.map((v,i)=>mix(v,b.at[i],e)),yaw:a.yaw+turn*e,pitch:mix(a.pitch,b.pitch,e),span:a.span*(b.span/a.span)**e,fov:mix(a.fov,b.fov,e),roll:mix(a.roll,b.roll,e)};
    if(k>=1){S.cam=structuredClone(b);glide=null;}moved();cameraPanel();}
  if(S.dayPassing&&!frozen&&now>dayAt){S.light.hour=+((S.light.hour+.25)%24).toFixed(2);relight();if(open.right==='light')hourSlider.sync();dayAt=now+Math.max(250,cost.still*1.5);}
  if(S.follow&&S.mode==='inside'&&!frozen)followWalker();
  try{
    finishUse();paintNext(now);
    // the live layer of the picture that is there goes on while the next one is painted
    const inUse_=!!using_&&!using_.done;
    if(shown&&!frozen&&!held&&!drag&&!glide&&now>=nextLive){drawFrame();if(S.follow||open.left==='people')drawMarks();showTime();nextLive=now+(inUse_?50:Math.max(88,cost.live*(job?4:2.2)));}
  }catch(e){job=null;stale=false;if(wanted)shown={...shown,key:wanted.key};say1('The picture could not be drawn: '+e.message);console.error(e);}
  requestAnimationFrame(tick);}
new ResizeObserver(()=>{layoutFrame();moved();drawMarks();}).observe(box);new ResizeObserver(()=>fit()).observe($('#catalogue'));
layoutFrame();fillStatic();showPanel();framePanel();if(sceneNames().length)loadScene(sceneNames()[0]);tabs();requestAnimationFrame(tick);
})();
