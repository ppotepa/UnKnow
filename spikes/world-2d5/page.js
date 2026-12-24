'use strict';
(()=>{
// ---------------------------------------------------------------- the page: a scene, how it is seen, and the controls of both
const $=q=>document.querySelector(q),el=(tag,text,props={})=>Object.assign(document.createElement(tag),{textContent:text,...props});
const button=(text,on,props)=>el('button',text,{type:'button',onclick:on,...props});
const words=s=>String(s).replace(/[A-Z]/g,x=>' '+x.toLowerCase()).replace(/^./,x=>x.toUpperCase());
const frozen=location.hash.includes('frozen'),SEASONS=['spring','summer','autumn','winter'];
const P0ID=1<<28; // draw.js: ids from here on are people

// ---- a kind that builds nothing stands in for one that fails, so that the others keep their places in the list
if(!KINDS_OF.nothing)kindOf('nothing',{label:'Nothing',group:'hidden',make(){}});
const shownKinds=()=>Object.values(KINDS_OF).filter(K=>K.group!=='hidden'&&K.group!=='ground');
const groupsOf=()=>[...new Set(shownKinds().map(K=>K.group||'other'))];
const inGroup=g=>shownKinds().filter(K=>(K.group||'other')===g);
const sceneNames=()=>typeof SCENES==='object'?Object.keys(SCENES):[];

// ---------------------------------------------------------------- state
const S={scene:{ground:{},things:[],people:[]},cam:{at:[0,1,0],yaw:0,pitch:45,span:14,fov:0,roll:0},light:{hour:15,weather:'clear',haze:1,season:'summer',wind:.5},
  mode:'street',sel:-1,who:0,points:1,hide:{roof:false,front:false,upper:false},people:true,lampShadows:true,follow:false,dayPassing:false,insideAt:0,inHouse:-1,back:null,failed:[]};
const num=(v,or)=>Number.isFinite(v)?v:or;
// A camera as the page keeps it; one that names its eye is turned into turn, height and metres seen.
function camOf(c={}){const at=(c.at||[0,1,0]).slice();if(c.eye){const d=sub(c.eye,at),l=len(d)||1,fov=c.fov||40;return {at,yaw:Math.atan2(d[0],d[2])/RAD,pitch:Math.asin(clamp(d[1]/l,-1,1))/RAD,span:2*l*Math.tan(fov*RAD/2),fov,roll:c.roll||0,...c.shift&&{shift:c.shift}};}
  return {...c.shift&&{shift:c.shift},at,yaw:num(c.yaw,0),pitch:num(c.pitch,45),span:num(c.span,14),fov:num(c.fov,0),roll:num(c.roll,0)};}

// ---------------------------------------------------------------- what has changed since the last picture
let mapsInside=false,worldDirty=true,lightDirty=true,viewDirty=true,needSharp=true,lastTouch=0,held=false,glide=null,listsDirty=true,job=null; // job: the sharp picture being worked out in strips
const touched=()=>{job=null;lastTouch=performance.now();needSharp=true;viewDirty=true;};
const redo=()=>{worldDirty=true;touched();};          // things changed
const relight=()=>{lightDirty=true;touched();};       // hour, weather, what is hidden
const moved=()=>{touched();};                         // only the camera
const changed=()=>{redo();refresh();};

// ---------------------------------------------------------------- the world from the scene
const seasoned=K=>K&&(['nature','ground','houses'].includes(K.group)||'season' in K.choose||'season' in K.range);
let F=new World(),built=0;
function buildWorld(){const season=S.light.season,failed=[];
  const things=S.scene.things.map((t,i)=>{let u=seasoned(KINDS_OF[t.kind])?{...t,season}:t;try{solidOf(u);return u;}catch(e){failed.push(`${i+1} ${t.kind}: ${e.message}`);return {...t,kind:'nothing'};}});
  let ground=S.scene.ground&&{...S.scene.ground,season};const view={...S.scene,ground,things};
  try{worldOf(view,F);}catch(e){failed.push('ground: '+e.message);worldOf({...view,ground:null},F);}S.failed=failed;built++;}

// ---------------------------------------------------------------- people: standing, or going round a path
const stageBox=$('#box'),stage=$('#stage'),marks=$('#marks'),g=stage.getContext('2d'),mg=marks.getContext('2d');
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
let pic=null,mapsRough=true,cost={still:0,people:0},nextPeople=0,lastRough=false;
const boxSize=()=>[Math.max(64,stageBox.clientWidth),Math.max(64,stageBox.clientHeight)];
// W by H points of the picture, each from q by q finer ones. Very large pictures take one, or they would take seconds.
function sizeFor(rough){const [bw,bh]=boxSize(),by=S.points*(rough?2:1),W=Math.max(32,Math.round(bw/by)),H=Math.max(32,Math.round(bh/by));return [W,H,rough||W*H>900000?1:2];}
const hidden=()=>Object.keys(S.hide).filter(k=>S.hide[k]);
// Does the eye stand in a room? Then the daylight of the windows counts, and they do not glow.
function inRoom(){if(S.mode==='inside')return true;const c=S.cam;if(c.fov<1)return false;const d=c.span/2/Math.tan(c.fov*RAD/2),y=c.yaw*RAD,p=c.pitch*RAD,eye=add(c.at,[d*Math.sin(y)*Math.cos(p),d*Math.sin(p),d*Math.cos(y)*Math.cos(p)]);
  return houses().some(([t,i])=>{try{const P=housePlan(wholeOf(t)),q=toHouse(i,eye);return Math.abs(q[0])<P.w/2&&Math.abs(q[2])<P.d/2&&q[1]>0&&q[1]<P.roof.foot;}catch{return false;}});}
function sizePicture(rough){const [W,H,q]=sizeFor(rough);if(!pic)pic=new Picture(W,H,q);else if(pic.W!==W||pic.H!==H||pic.q!==q)pic.size(W,H,q);}
function freshWorld(){if(!worldDirty)return false;buildWorld();worldDirty=false;lightDirty=true;listsDirty=true;return true;}
// the light and its shadow maps, only when something they depend on has changed
function freshLight(rough){const inside=inRoom();if(!(lightDirty||!rough&&mapsRough||inside!==mapsInside))return false;
  pic.setWorld(F,S.light,{hide:hidden(),rough,inside,most:S.lampShadows?8:0});mapsRough=rough;mapsInside=inside;lightDirty=false;return true;}
// what moves over the still picture: the people and the leaves in the wind
function drawMoving(){if(!S.people)shownPeople=[];pic.wind=S.light.wind??.5;pic.drawLive(folkAt(S.people?peopleNow():[],clock),clock);}
// the still picture is whole: the people go in and it is put on the screen
function finishStill(rough){drawMoving();
  lastRough=rough;present();if(fading==='wait'){fading='';$('#fade').style.opacity=0;}drawMarks();showTime();document.body.dataset.drawn=rough?'rough':'sharp';if(listsDirty){listsDirty=false;fillThings();}}
// half size, and a third or a quarter only while half is too slow to follow the hand; the shadows are not counted
function drawRough(){const began=performance.now();job=null;sizePicture(true);
  const moving=!!drag?.far||!!glide||held;if(moving&&!mapsRough)lightDirty=true; // the coarse maps have no lamp shadows and no fine sun map
  // with no hand on the page the world and its shadows take a frame each, so that loading a scene does not freeze it
  if((freshWorld()||freshLight(true))&&!held&&!drag&&!glide&&!S.dayPassing)return;
  if(lightDirty)freshLight(true);peopleShadows(!moving);pic.look(S.cam);pic.drawStill();viewDirty=false;cost.still=performance.now()-began;finishStill(true);}
// without their map the people cast nothing from the sun
function peopleShadows(on){if(pic.own)pic.own.draw=on?Shade.prototype.draw:function(){return this;};}
// The sharp one while the rough one stays on the screen: the world in one frame, its shadows in the next, then a few strips a frame.
function sharpen(){const began=performance.now();
  if(!job){sizePicture(false);peopleShadows(true);if(freshWorld()||freshLight(false))return false;pic.look(S.cam);job={parts:pic.stillParts(24),spent:0};viewDirty=false;document.body.dataset.drawn='working';}
  let part;do part=job.parts.next();while(!part.done&&performance.now()-began<12);
  job.spent+=performance.now()-began;if(!part.done)return false;cost.still=job.spent;job=null;needSharp=false;finishStill(false);return true;}
// rain and snow fall over the picture, in the open only
function present(){if(stage.width!==pic.W||stage.height!==pic.H){stage.width=pic.W;stage.height=pic.H;}pic.show(g);
  if(globalThis.falling&&!mapsInside)falling(g,stage.width,stage.height,S.light,S.light.season,clock,S.light.wind??.5);}
function showTime(){$('#time').textContent=`${lastRough?'rough ':''}picture ${Math.round(cost.still)} ms · moving ${Math.round(cost.people)} ms · ${Math.round(F.nt/100)/10}k triangles · ${pic.W}×${pic.H}`+(S.failed.length?' · could not build '+S.failed.join('; '):'');}
// a thin mark: the ground the chosen thing stands on, and a small wedge over it
function drawMarks(){const [bw,bh]=boxSize(),d=Math.min(2,devicePixelRatio||1);if(marks.width!==Math.round(bw*d)||marks.height!==Math.round(bh*d)){marks.width=Math.round(bw*d);marks.height=Math.round(bh*d);}
  mg.setTransform(d,0,0,d,0,0);mg.clearRect(0,0,bw,bh);if(!pic?.T)return;const sx=bw/pic.w,sy=bh/pic.h,see=p=>{const s=pic.T.see(p);return s&&[s[0]*sx,s[1]*sy];};
  const line=(pts,closed)=>{const q=pts.map(see);if(q.some(x=>!x))return;mg.beginPath();q.forEach((x,i)=>i?mg.lineTo(...x):mg.moveTo(...x));if(closed)mg.closePath();for(const [w,c] of[[3.5,'rgba(30,22,10,.75)'],[1.5,'#f0c46a']]){mg.lineWidth=w;mg.strokeStyle=c;mg.stroke();}};
  const pin=p=>{const s=see(p);if(!s)return;mg.beginPath();mg.moveTo(s[0],s[1]-3);mg.lineTo(s[0]-6,s[1]-13);mg.lineTo(s[0]+6,s[1]-13);mg.closePath();mg.fillStyle='#f0c46a';mg.strokeStyle='#1e160a';mg.lineWidth=1.5;mg.fill();mg.stroke();};
  if(open.left==='people'){const p=shownPeople[S.who];if(p){const y=(p.y||0)+.02,r=.35;line(Array.from({length:16},(_,i)=>[p.at[0]+Math.cos(i/16*TAU)*r,y,p.at[1]+Math.sin(i/16*TAU)*r]),true);pin([p.at[0],y+(p.tall||TALL)+.1,p.at[1]]);}return;}
  const L=F.lumps.find(l=>l.thing===S.sel&&!l.ground);if(!L||S.mode==='inside'&&S.sel===houseNow()||L.lo[0]>L.hi[0])return;const y=Math.max(0,L.lo[1])+.02,[a,b,c,e]=[L.lo[0],L.hi[0],L.lo[2],L.hi[2]];
  // only the corners: a whole frame would cross the picture round a house
  const tx=Math.min(.5,(b-a)*.3),tz=Math.min(.5,(e-c)*.3);for(const [x,dx] of[[a,tx],[b,-tx]])for(const [z,dz] of[[c,tz],[e,-tz]])line([[x+dx,y,z],[x,y,z],[x,y,z+dz]]);pin([(a+b)/2,L.hi[1]+.1,(c+e)/2]);}

// ---------------------------------------------------------------- tabs
const TABS={left:{scene:'Scene',settings:'Settings',catalogue:'Catalogue',people:'People'},right:{camera:'Camera',light:'Light',style:'Style',file:'File'},style:{light:'Light',colour:'Colour',strokes:'Strokes',edges:'Edges'}};
const open={left:'scene',right:'camera',style:'light'};
try{const v=JSON.parse(localStorage.getItem('world-2d5-tabs'));for(const k in TABS)if(v?.[k] in TABS[k])open[k]=v[k];}catch{}
document.querySelectorAll('[data-tabs]').forEach(n=>{const group=n.dataset.tabs,go=k=>{open[group]=k;tabs();};
  for(const k in TABS[group]){const b=button(TABS[group][k],()=>go(k),{role:'tab'});b.dataset.tab=group+':'+k;n.append(b);}
  n.onkeydown=e=>{const all=Object.keys(TABS[group]),d={ArrowRight:1,ArrowLeft:-1}[e.key];if(d){e.preventDefault();go(all[(all.indexOf(open[group])+d+all.length)%all.length]);n.querySelector('.on').focus();}};});
function tabs(){const live=k=>{const [a,b]=k.split(':');return open[a]===b;};document.querySelectorAll('[data-pane]').forEach(p=>p.classList.toggle('on',live(p.dataset.pane)));
  document.querySelectorAll('[data-tab]').forEach(b=>{const on=live(b.dataset.tab);b.classList.toggle('on',on);b.setAttribute('aria-selected',on);b.tabIndex=on?0:-1;});
  try{localStorage.setItem('world-2d5-tabs',JSON.stringify(open));}catch{}refresh();if(pic)drawMarks();}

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
function addThing(kind,seed=1){const t={kind,seed};let k;try{k=solidOf(seasoned(KINDS_OF[kind])?{...t,season:S.light.season,at:[0,0]}:{...t,at:[0,0]});}catch(e){$('#time').textContent=`Could not build ${kind}: ${e.message}`;return;}
  S.scene.things.push({...t,at:freeSpot(k),turn:0});S.sel=S.scene.things.length-1;buildWorld();redo();fillThings();fillSettings();cameraPanel();}
// removing a house takes what is in it with it
function removeThing(i){prune(new Set([i,...insideOf(i)]));S.sel=-1;changed();}
const insideOf=i=>S.scene.things.map((t,k)=>t.inside===i?k:-1).filter(k=>k>=0);
// takes things out of the list and counts the others anew
function prune(gone){const to=[];let n=0;S.scene.things.forEach((t,k)=>to[k]=gone.has(k)?-1:n++);
  S.scene.things=S.scene.things.filter((t,k)=>!gone.has(k));for(const t of S.scene.things)if(t.inside!=null)t.inside=to[t.inside];
  S.scene.people=S.scene.people.filter(p=>p.inside==null||!gone.has(p.inside));for(const p of S.scene.people)if(p.inside!=null)p.inside=to[p.inside];
  S.sel=to[S.sel]??-1;S.inHouse=to[S.inHouse]??-1;S.who=Math.min(S.who,Math.max(0,S.scene.people.length-1));}
function furnished(i,guest){try{return globalThis.furnish(wholeOf(thingOf(i)),i).map(x=>({...x,inside:i,...guest&&{guest:true}}));}catch(e){$('#time').textContent='Could not furnish: '+e.message;return [];}}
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
  S.cam=widened(camOf(s.camera));S.mode=s.camera?.eye||(s.camera?.fov>1)?'free':'street';glide=null;S.hide={roof:false,front:false,upper:false};for(const h of s.hide||[])S.hide[h]=true;asInside();changed();}
// a scene that starts at one of a house's set cameras is shown as Inside, with that camera pressed
function asInside(){const h=houseNow(),n=roomCamsOf(h).findIndex(c=>len(sub(c.cam.at,S.cam.at))<.05&&Math.abs(c.cam.span-S.cam.span)<.05);if(n>=0){S.mode='inside';S.insideAt=n;S.inHouse=h;}}
// a flat view is widened until the box, whatever its shape, shows a street: 27 metres across, both houses whole and the well
function widened(c){const [W,H]=boxSize();return c.fov>=1?c:{...c,span:Math.max(c.span,+(27*H/W).toFixed(2))};}
function setScene(s){S.scene={...s,ground:s.ground??{},things:(s.things||[]).map(t=>({...t,at:t.at.slice()})),people:(s.people||[]).map(p=>({...p,at:(p.at||[0,0]).slice()}))};delete S.scene.camera;delete S.scene.light;delete S.scene.hide;S.sel=-1;S.who=0;S.inHouse=-1;S.back=null;S.follow=false;S.dayPassing=false;}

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
const cat={group:'',seeds:false,kind:'',cells:[],queue:[],built:'',size:[132,112],store:new Map(),pic:null,stamp:0};
const CAT_LIGHT={hour:14,weather:'clear'},floors=new Map();
function floorOf(r){const R=Math.ceil(r*2)/2;let k=floors.get(R);if(!k){k=new Kit();const m=k.mat('#7d8a62','earth',(u,w,q)=>{q.l+=(noise(u*2,w*2)-.5)*.1;});k.sheet('floor',m,1,24,(s,t)=>[Math.sin(t*TAU)*R*s,-.005,Math.cos(t*TAU)*R*s],{out:[0,1,0]});floors.set(R,k);}return k;}
// the whole thing in a small picture, seen from before and a little aside
function portrait(kind,seed){const [W,H]=cat.size,k=solidOf({kind,seed,at:[0,0],...seasoned(KINDS_OF[kind])?{season:S.light.season}:{}});
  const lo=[1e9,1e9,1e9],hi=[-1e9,-1e9,-1e9];for(let n=0;n<k.nv*8;n+=8)for(let a=0;a<3;a++){lo[a]=Math.min(lo[a],k.v[n+a]);hi[a]=Math.max(hi[a],k.v[n+a]);}
  if(!k.nv)return null;const at=mul(add(lo,hi),.5),yaw=28,pitch=28,R=mm(rx(pitch*RAD),ry(-yaw*RAD));let ex=.05,ey=.05;
  for(let c=0;c<8;c++){const v=app(R,sub([c&1?hi[0]:lo[0],c&2?hi[1]:lo[1],c&4?hi[2]:lo[2]],at));ex=Math.max(ex,Math.abs(v[0]));ey=Math.max(ey,Math.abs(v[1]));}
  const w=new World();w.take(floorOf(Math.max(hi[0]-lo[0],hi[2]-lo[2],.3)*.62),{ground:true});w.take(k,{thing:0});
  const P=cat.pic||(cat.pic=new Picture(W,H,2));P.setWorld(w,CAT_LIGHT,{rough:true});P.look({at,yaw,pitch,span:2.1*Math.max(ey,ex*H/W),fov:0});P.drawStill();return new ImageData(new Uint8ClampedArray(P.out),W,H);}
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
  S.scene.people.push({person:someone(n),action:'idle',at:[+(S.cam.at[0]+(spot%5-2)*.7).toFixed(2),+(S.cam.at[2]+2).toFixed(2)],turn:0,own:hash(n)});S.who=spot;S.people=true;toggle(showButtons.people,true);redo();fillPeople();};
$('#removePerson').onclick=()=>{S.scene.people.splice(S.who,1);S.who=Math.max(0,S.who-1);touched();fillPeople();};
$('#otherPerson').onclick=onPerson(p=>{p.who=(p.who??S.who*31)+1;p.person=someone(p.who);});
$('#stand').onclick=onPerson(stopWalking);
$('#walkAlong').onclick=onPerson(p=>{if(p.path)return;walkRound(p);p.action='walk';});
$('#personLeft').onclick=onPerson(p=>{stopWalking(p);p.turn=(p.turn||0)-30;});$('#personRight').onclick=onPerson(p=>{stopWalking(p);p.turn=(p.turn||0)+30;});
$('#actions').replaceChildren(...Object.keys(ACTIONS).map(a=>{const b=button(words(a),onPerson(p=>{if(p.path&&!ACTIONS[a].speed)stopWalking(p);p.action=a;}));b.dataset.v=a;return b;}));

// ---------------------------------------------------------------- the camera
const houses=()=>S.scene.things.map((t,i)=>[t,i]).filter(([t])=>t.kind==='house');
const houseNow=()=>thingOf(S.inHouse)?.kind==='house'?S.inHouse:thingOf(S.sel)?.kind==='house'?S.sel:thingOf(thingOf(S.sel)?.inside)?.kind==='house'?thingOf(S.sel).inside:houses()[0]?.[1]??-1;
// the set cameras of a house, in the world
function roomCamsOf(i){const t=thingOf(i);if(!t||!globalThis.roomCameras)return [];try{return globalThis.roomCameras(wholeOf(t)).map((c,n)=>({name:c.name||`Camera ${n+1}`,zone:c.zone,
  cam:camOf({eye:toWorld(i,c.eye),at:toWorld(i,c.at),fov:c.fov,roll:c.roll})}));}catch(e){$('#time').textContent='Room cameras failed: '+e.message;return [];}}
function glideTo(to,cut){const from=S.cam;if(cut||frozen){glide=null;S.cam=to;}else glide={from:structuredClone(from),to,began:performance.now()};moved();cameraPanel();}
const STREET={yaw:0,pitch:45,span:14,fov:0,roll:0};
// the near side of the chosen thing, else the chosen person, else where the camera looks already; at eye height
function closeAt(){const L=F.lumps.find(l=>l.thing===S.sel&&!l.ground),p=shownPeople[S.who]||S.scene.people[S.who],a=S.cam.yaw*RAD;
  if(L&&L.lo[0]<=L.hi[0]){const hx=(L.hi[0]-L.lo[0])/2,hz=(L.hi[2]-L.lo[2])/2,r=Math.hypot(hx*Math.sin(a),hz*Math.cos(a));return [L.lo[0]+hx+Math.sin(a)*r,Math.max(0,L.lo[1])+1.3,L.lo[2]+hz+Math.cos(a)*r];}
  return p?[p.at[0],(p.y||0)+1.3,p.at[1]]:[S.cam.at[0],1.3,S.cam.at[2]];}
// through a door: dark, the change, and light again when the new picture is there
let fading='',cutAt=0;
function throughDark(fn){if(frozen){fn();return;}if(fading==='out')return;fading='out';$('#fade').style.opacity=1;setTimeout(()=>{fn();fading='wait';doorButton();},125);}
const indoors=()=>S.mode==='inside'||S.inHouse>=0;
function goInside(h){if(thingOf(h)?.kind!=='house'||!globalThis.roomCameras)return;throughDark(()=>{if(!indoors())S.back={cam:structuredClone(S.cam),mode:S.mode};stopFollow();
  if(S.inHouse>=0&&S.inHouse!==h){const t=thingOf(h);dropGuests();h=S.scene.things.indexOf(t);}
  // an empty house is furnished for the visit; the furniture goes again with the visitor
  if(!insideOf(h).length&&globalThis.furnish){S.scene.things.push(...furnished(h,true));redo();}
  S.sel=S.inHouse=h;S.mode='inside';S.insideAt=0;inside(0);moved();fillThings();if(open.left==='settings')fillSettings();});}
function dropGuests(){const gone=new Set(S.scene.things.map((t,k)=>t.guest?k:-1).filter(k=>k>=0));if(gone.size){prune(gone);redo();}}
function leaveNow(){const h=houseNow(),t=thingOf(h);stopFollow();const back=S.back,at=t?placeOf(S.scene,t).at:S.cam.at;dropGuests();S.inHouse=-1;S.back=null;
  S.mode=back?.mode??'street';glide=null;S.cam=back?.cam??widened({...STREET,at:[at[0],1,at[2]]});moved();cameraPanel();fillThings();if(open.left==='settings')fillSettings();if(open.left==='people')fillPeople();}
function doorButton(){const b=$('#door'),in_=indoors(),h=thingOf(S.sel)?.kind==='house'?S.sel:-1;b.hidden=!globalThis.roomCameras||!in_&&h<0;b.textContent=in_?'Back to the street':'Go inside';b.classList.toggle('on',in_);}
$('#door').onclick=()=>{if(indoors())throughDark(leaveNow);else goInside(S.sel);};
function mode(m){
  if(m==='inside'){if(S.mode==='inside')return;const h=houseNow();if(h<0)$('#time').textContent='There is no house to go into.';else goInside(h);return;}
  // Free stays where it is, also in a room; the street and the near view are outside
  if(m!=='free'&&indoors()){throughDark(()=>{leaveNow();if(m==='close')modeNow(m);});return;}
  modeNow(m);}
function modeNow(m){S.mode=m;stopFollow();const at=S.cam.at;
  if(m==='street')glideTo(widened({...STREET,at:[at[0],1,at[2]]}));
  else if(m==='close')glideTo({yaw:S.cam.yaw,pitch:7,span:4.2,fov:58,roll:0,at:closeAt()});
  else{if(S.cam.fov<1)glideTo({...S.cam,fov:30});else cameraPanel();}}
function inside(n){const h=houseNow(),cams=roomCamsOf(h);if(!cams.length){cameraPanel();return;}S.insideAt=clamp(n,0,cams.length-1);cutAt=performance.now();glideTo(cams[S.insideAt].cam,true);}
// one who walks the room while the cameras follow: a person who already does, else one the page adds and takes away again
function startFollow(){const h=houseNow();if(!roomPath(h))return;S.follow=true;if(!S.scene.people.some(p=>p.path==='room'&&p.inside===h)){const first=roomPath(h)[0];S.scene.people.push({person:someone(11),action:'walk',at:[first[0],first[1]],y:first[2],path:'room',inside:h,turn:0,guest:true});}
  S.people=true;toggle(showButtons.people,true);redo();fillPeople();cameraPanel();}
function stopFollow(){if(!S.follow&&!S.scene.people.some(p=>p.guest))return;S.follow=false;S.scene.people=S.scene.people.filter(p=>!p.guest);touched();fillPeople();}
function followWalker(){const h=houseNow(),i=S.scene.people.findIndex(p=>p.path==='room'&&p.inside===h);if(i<0)return;const p=standing(S.scene.people[i],clock),q=toHouse(h,[p.at[0],p.y||0,p.at[1]]),cams=roomCamsOf(h);
  const within=(z,m=0)=>z&&q[0]>=z.x0-m&&q[0]<=z.x1+m&&q[2]>=z.z0-m&&q[2]<=z.z1+m;if(job||needSharp||performance.now()-cutAt<1200||within(cams[S.insideAt]?.zone,.15))return;const n=cams.findIndex(c=>within(c.zone));if(n>=0&&n!==S.insideAt)inside(n);}
$('#follow').onclick=()=>{if(S.follow)stopFollow();else startFollow();cameraPanel();};
document.querySelectorAll('[data-mode]').forEach(b=>b.onclick=()=>mode(b.dataset.mode));

const camSliders=[];
const setCam=(k,v)=>{glide=null;S.cam={...S.cam,[k]:v};if(S.mode!=='free'&&(k!=='span'&&k!=='yaw')){S.mode='free';stopFollow();cameraPanel();}moved();};
for(const [k,label,min,max,step] of[['yaw','Turn',-180,180,1],['pitch','Height of view',0,90,1],['span','Metres seen',1,60,.1],['fov','Perspective',0,80,1],['roll','Tilt',-30,30,1]])
  camSliders.push(slider($('#cameraSliders'),label,min,max,step,()=>S.cam[k],v=>setCam(k,v)));
function cameraPanel(){doorButton();document.querySelectorAll('[data-mode]').forEach(b=>toggle(b,b.dataset.mode===S.mode));camSliders.forEach(s=>s.sync());
  const isIn=S.mode==='inside';$('#inside').hidden=!isIn;if(!isIn)return;const h=houseNow(),cams=roomCamsOf(h);
  $('#insideName').textContent=cams.length?`Cameras of the house ${h+1}`:globalThis.roomCameras?'There is no house with a room here.':'The rooms are not built yet.';
  const row=$('#roomCams');row.replaceChildren(...cams.map((c,n)=>{const b=button(words(c.name),()=>{S.insideAt=n;stopFollow();inside(n);});toggle(b,n===S.insideAt);return b;}));
  $('#follow').disabled=!cams.length||!globalThis.walkIn;toggle($('#follow'),S.follow);}

// ---------------------------------------------------------------- light and season
const hourSlider=slider($('#hourSlider'),'Hour of the day',0,24,.25,()=>S.light.hour,v=>{S.light.hour=v;relight();});
const hazeSlider=slider($('#hazeSlider'),'Haze',0,3,.05,()=>S.light.haze??1,v=>{S.light.haze=v;relight();});
// the wind moves only what is drawn live, so the still picture stays
const windSlider=slider($('#windSlider'),'Wind',0,1,.05,()=>S.light.wind??.5,v=>{S.light.wind=v;nextPeople=0;if(!v)moved();}); // at rest the leaves go back
choices($('#weathers'),Object.keys(WEATHER),()=>S.light.weather,v=>{S.light.weather=v;press($('#weathers'),v);relight();},v=>v==='rain'?'Rain or snow':WEATHER[v][0]);
choices($('#seasons'),SEASONS,()=>S.light.season,v=>{S.light.season=v;press($('#seasons'),v);redo();queueCells();});
$('#day').onclick=()=>{S.dayPassing=!S.dayPassing;toggle($('#day'),S.dayPassing);$('#day').textContent=S.dayPassing?'Stop the day':'Let the day pass';touched();};
function lightPanel(){hourSlider.sync();hazeSlider.sync();windSlider.sync();press($('#weathers'),S.light.weather);press($('#seasons'),S.light.season);toggle($('#day'),S.dayPassing);$('#day').textContent=S.dayPassing?'Stop the day':'Let the day pass';}

// ---------------------------------------------------------------- style: one for people and world
const styleSliders=[],GROUPS=['light','colour','strokes','edges'];
// the people are built again when the style changes, and the small pictures are drawn again
function restyled(){kept.clear();cat.stamp++;cat.store.clear();queueCells();touched();stylePanel();}
for(const group of GROUPS)for(const k in STYLE[group]){const [name,,min,max,step]=STYLE[group][k];styleSliders.push(slider($('#st-'+group),name,min,max,step,()=>TUNE[k],v=>{TUNE[k]=v;kept.clear();cat.stamp++;queueCells();touched();stylePanel();}));}
choices($('#looks'),Object.keys(LOOKS),()=>TUNE.look,v=>{Object.assign(TUNE,lookOf(v,1));restyled();},v=>LOOKS[v][0]);
for(const b of $('#looks').children)b.title=LOOKS[b.dataset.v][1];
choices($('#edgeModes'),Object.keys(EDGES),()=>TUNE.edges,v=>{TUNE.edges=v;restyled();});
choices($('#drawModes'),['pixels','smooth'],()=>TUNE.draw,v=>{TUNE.draw=v;restyled();});
$('#gameStyle').onclick=()=>{Object.assign(TUNE,theStyle);restyled();};
function stylePanel(){styleSliders.forEach(s=>s.sync());press($('#looks'),TUNE.look);press($('#edgeModes'),TUNE.edges);press($('#drawModes'),TUNE.draw);const game=STYLE_KEYS().every(k=>TUNE[k]===theStyle[k]),look=LOOKS[TUNE.look],own=Object.entries(lookOf(TUNE.look,1)).some(([k,v])=>TUNE[k]!==v);toggle($('#gameStyle'),game);
  $('#styleNow').textContent=game?'In use: the style of the game.':`In use: ${look?look[0]:'own'}${own?', changed by hand':''}. Not the style of the game.`;}
// all that a look can set, so that a saved file brings the same picture back
const STYLE_KEYS=()=>[...KINDS.look.groups.flatMap(x=>Object.keys(STYLE[x])),'look','draw','edges'];

// ---------------------------------------------------------------- the file
const jsonBox=$('#json'),say=s=>{$('#said').textContent=s;};let typing=false;
// numbers are written whole: a rounded camera would give another picture
const written=()=>JSON.stringify({scene:{...S.scene,hide:hidden()},camera:camOf(S.cam),light:S.light,style:Object.fromEntries(STYLE_KEYS().map(k=>[k,TUNE[k]]))},null,1);
function fileText(){if(!typing)jsonBox.value=written();}
jsonBox.oninput=()=>{typing=true;say('Changed by hand: press Apply.');};
const numbers=(a,...n)=>Array.isArray(a)&&n.includes(a.length)&&a.every(Number.isFinite);
// gives the first thing that is wrong, in plain words; nothing is changed then
function wrongIn(x){if(!x||typeof x!=='object')return 'the text is not an object';const s=x.scene;if(s){if(!Array.isArray(s.things))return 'scene.things must be a list';
    for(const [i,t] of s.things.entries()){if(!t||!KINDS_OF[t.kind])return `thing ${i+1} has an unknown kind "${t?.kind}"`;if(!numbers(t.at,2,3))return `thing ${i+1} needs "at": [x, z] or [x, y, z]`;if(t.inside!=null&&(!s.things[t.inside]||s.things[t.inside].inside!=null))return `thing ${i+1} is inside a thing that is not there`;}
    for(const [i,p] of(s.people||[]).entries()){if(!p||!numbers(p.at,2))return `person ${i+1} needs "at": [x, z]`;if(p.action&&!ACTIONS[p.action])return `person ${i+1} has an unknown action "${p.action}"`;}}
  const c=x.camera;if(c){if(c.at&&!numbers(c.at,3))return 'camera.at needs three numbers';if(c.eye&&!numbers(c.eye,3))return 'camera.eye needs three numbers';for(const k of['yaw','pitch','span','fov','roll'])if(k in c&&!Number.isFinite(c[k]))return `camera.${k} must be a number`;if(c.span<=0)return 'camera.span must be more than 0';if(c.fov<0||c.fov>120)return 'camera.fov must be between 0 and 120';}
  const l=x.light;if(l){if('hour' in l&&!(l.hour>=0&&l.hour<=24))return 'light.hour must be between 0 and 24';if(l.weather&&!WEATHER[l.weather])return `light.weather must be one of ${Object.keys(WEATHER).join(', ')}`;if(l.season&&!SEASONS.includes(l.season))return `light.season must be one of ${SEASONS.join(', ')}`;if('haze' in l&&!(l.haze>=0))return 'light.haze must be 0 or more';if('wind' in l&&!(l.wind>=0&&l.wind<=1))return 'light.wind must be between 0 and 1';}
  for(const [k,v] of Object.entries(x.style||{})){const range=KINDS.look.groups.map(g=>STYLE[g][k]).find(Boolean);if(range){if(!(v>=range[2]&&v<=range[3]))return `style.${k} must be between ${range[2]} and ${range[3]}`;}else if(!CHOICES[k]||!CHOICES[k][1].includes(v))return `style.${k} is not known or has a wrong value`;}
  return '';}
function applyText(text){let x;try{x=JSON.parse(text);}catch(e){say('Not applied, this is not valid JSON: '+e.message);return;}const bad=wrongIn(x);if(bad){say('Not applied: '+bad+'.');return;}
  if(x.scene){setScene(x.scene);for(const k in S.hide)S.hide[k]=!!x.scene.hide?.includes(k);showPanel();}if(x.light)S.light={...S.light,...x.light};if(x.camera){S.cam=camOf(x.camera);S.mode=S.cam.fov>1?'free':'street';asInside();}if(x.style)Object.assign(TUNE,x.style);
  typing=false;kept.clear();cat.stamp++;glide=null;changed();say('Applied.');}
$('#apply').onclick=()=>applyText(jsonBox.value);
$('#copy').onclick=async()=>{try{await navigator.clipboard.writeText(jsonBox.value);say('Copied.');}catch{jsonBox.select();say('Press Ctrl+C to copy.');}};
$('#save').onclick=()=>{const a=el('a','',{href:URL.createObjectURL(new Blob([jsonBox.value],{type:'application/json'})),download:'world.json'});a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);say('Saved as world.json.');};
$('#load').onchange=async e=>{const f=e.target.files[0];if(f){jsonBox.value=await f.text();applyText(jsonBox.value);e.target.value='';}};
$('#reset').onclick=()=>{typing=false;Object.assign(TUNE,theStyle);kept.clear();cat.stamp++;loadScene(sceneNames()[0]);say('Reset to the first ready scene.');};

// ---------------------------------------------------------------- what is shown
const showButtons={};
for(const [k,label] of[['roof','Roof'],['front','Front wall'],['upper','Upper floor'],['people','People'],['lamps','Shadows of lamps']]){
  const isHide=k in S.hide,b=button(label,()=>{if(isHide)S.hide[k]=!S.hide[k];else if(k==='people')S.people=!S.people;else S.lampShadows=!S.lampShadows;showPanel();relight();});showButtons[k]=b;$('#shows').append(b);}
function showPanel(){for(const k in showButtons)toggle(showButtons[k],k in S.hide?!S.hide[k]:k==='people'?S.people:S.lampShadows);}
document.querySelectorAll('[data-points]').forEach(b=>b.onclick=()=>{S.points=+b.dataset.points;pointsPanel();moved();});
function pointsPanel(){document.querySelectorAll('[data-points]').forEach(b=>toggle(b,+b.dataset.points===S.points));stage.classList.toggle('x2',S.points===2);}

// ---------------------------------------------------------------- the mouse on the picture
let drag=null;
// which thing or person is at a place of the picture
function pick(e){const r=stage.getBoundingClientRect(),x=clamp(Math.floor((e.clientX-r.left)/r.width*pic.w),0,pic.w-1),y=clamp(Math.floor((e.clientY-r.top)/r.height*pic.h),0,pic.h-1),id=pic.ids[y*pic.w+x];
  const lumpAt=(W,t)=>W.lumps.find(l=>t>=l.t0&&t<l.t1);
  const person=i=>{S.who=i;open.left='people';tabs();};
  if(id>=P0ID&&pic.live){const L=lumpAt(pic.live,id-P0ID);if(L)return person(L.thing);}
  // while the sharp picture is being worked out the people are not in it yet: their places on the screen are asked instead
  if(job){const n=shownPeople.findIndex(p=>{const foot=pic.T.see([p.at[0],p.y||0,p.at[1]]),head=pic.T.see([p.at[0],(p.y||0)+(p.tall||TALL),p.at[1]]);return foot&&head&&y>=head[1]&&y<=foot[1]&&Math.abs(x-foot[0])<(foot[1]-head[1])*.25;});if(n>=0)return person(n);}
  const L=id>=0&&lumpAt(F,id);select(L&&!L.ground?L.thing:-1);if(S.sel>=0&&(open.left==='scene'||open.left==='people')){open.left='settings';tabs();}else if(open.left==='people'){open.left='scene';tabs();}}
stage.onpointerdown=e=>{e.preventDefault();stage.focus();drag={x:e.clientX,y:e.clientY,sx:e.clientX,sy:e.clientY,pan:e.button===2||e.shiftKey,far:false};stage.setPointerCapture(e.pointerId);};
stage.onpointermove=e=>{if(!drag)return;const dx=e.clientX-drag.x,dy=e.clientY-drag.y;if(!drag.far&&Math.hypot(e.clientX-drag.sx,e.clientY-drag.sy)<4)return;drag.far=true;drag.x=e.clientX;drag.y=e.clientY;glide=null;const c=S.cam;
  if(drag.pan){const m=c.span/boxSize()[1],a=c.yaw*RAD,right=[Math.cos(a),0,-Math.sin(a)],near=[Math.sin(a),0,Math.cos(a)],k=m/Math.max(.35,Math.sin(Math.abs(c.pitch)*RAD));S.cam={...c,at:add(c.at,add(mul(right,-dx*m),mul(near,-dy*k)))};}
  else S.cam={...c,yaw:((c.yaw-dx*.4+540)%360)-180,pitch:clamp(c.pitch+dy*.3,0,90)};
  if(S.mode==='inside'||!drag.pan&&S.mode!=='free'){if(S.mode==='inside')stopFollow();S.mode='free';}moved();cameraPanel();};
stage.onpointerup=e=>{if(drag&&!drag.far&&!drag.pan&&pic)pick(e);drag=null;};stage.onpointercancel=()=>drag=null;
stage.oncontextmenu=e=>e.preventDefault();
stage.ondblclick=e=>{if(!pic||indoors())return;const r=stage.getBoundingClientRect(),x=Math.floor((e.clientX-r.left)/r.width*pic.w),y=Math.floor((e.clientY-r.top)/r.height*pic.h),id=pic.ids[y*pic.w+x];
  const L=id>=0&&id<P0ID&&F.lumps.find(l=>id>=l.t0&&id<l.t1);if(L&&thingOf(L.thing)?.kind==='house')goInside(L.thing);};
stage.addEventListener('wheel',e=>{e.preventDefault();glide=null;S.cam={...S.cam,span:clamp(S.cam.span*(e.deltaY>0?1.12:1/1.12),1,60)};moved();cameraPanel();},{passive:false});
// while a button of the mouse is down anywhere (a slider dragged), the picture stays rough
addEventListener('pointerdown',()=>held=true,true);for(const k of['pointerup','pointercancel','blur'])addEventListener(k,()=>{held=false;lastTouch=performance.now();},true);

// ---------------------------------------------------------------- keys
addEventListener('keydown',e=>{const t=e.target;if(t.matches('input,textarea,select,[role=tab]')||e.ctrlKey||e.altKey||e.metaKey)return;
  const d={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key],people=open.left==='people',p=S.scene.people[S.who];
  if(d){if(people?!p:!thingOf(S.sel))return;e.preventDefault();const a=Math.round(S.cam.yaw/90)*90*RAD,m=e.shiftKey?1:.25,dx=(Math.cos(a)*d[0]+Math.sin(a)*d[1])*m,dz=(-Math.sin(a)*d[0]+Math.cos(a)*d[1])*m;
    if(people){stopWalking(p);p.at=[+(p.at[0]+dx).toFixed(2),+(p.at[1]+dz).toFixed(2)];touched();fillPeople();}else nudge(S.sel,dx,dz);}
  else if(e.key==='Delete'&&!people&&thingOf(S.sel))removeThing(S.sel);else if(e.key==='Escape'){select(-1);}});
$('#add').onclick=()=>addThing($('#kindToAdd').value);$('#copyThing').onclick=()=>copyThing(S.sel);$('#removeThing').onclick=()=>removeThing(S.sel);
$('#turnLeft').onclick=()=>turnThing(S.sel,-15);$('#turnRight').onclick=()=>turnThing(S.sel,15);

// ---------------------------------------------------------------- what the panels say
function refresh(){if(open.left==='catalogue')fillCatalogue();else if(open.left==='people')fillPeople();else if(open.left==='settings')fillSettings();else fillThings();
  if(open.right==='camera')cameraPanel();else if(open.right==='light')lightPanel();else if(open.right==='style')stylePanel();else fileText();}
function fillStatic(){$('#kindToAdd').replaceChildren(...groupsOf().map(x=>{const o=el('optgroup','',{label:words(x)});o.append(...inGroup(x).map(K=>el('option',K.label||K.name,{value:K.name})));return o;}));
  $('#ready').replaceChildren(...sceneNames().map(n=>button(words(n),()=>{try{loadScene(n);}catch(e){$('#time').textContent=`Scene ${n} failed: ${e.message}`;}})));}

// ---------------------------------------------------------------- the clock
let last=performance.now(),dayAt=0,fileAt=0;
function tick(now){const dt=Math.min(.1,(now-last)/1000);last=now;if(!frozen)clock+=dt*(TUNE.speed??1);
  if(glide){const k=clamp((now-glide.began)/600,0,1),e=ease(k),a=glide.from,b=glide.to,turn=((b.yaw-a.yaw+540)%360)-180;
    S.cam={at:a.at.map((v,i)=>mix(v,b.at[i],e)),yaw:a.yaw+turn*e,pitch:mix(a.pitch,b.pitch,e),span:a.span*(b.span/a.span)**e,fov:mix(a.fov,b.fov,e),roll:mix(a.roll,b.roll,e)};
    if(k>=1){S.cam=structuredClone(b);glide=null;}moved();cameraPanel();}
  if(S.dayPassing&&!frozen&&now>dayAt){S.light.hour=+((S.light.hour+.25)%24).toFixed(2);relight();if(open.right==='light')hourSlider.sync();dayAt=now+Math.max(120,cost.still*1.5);}
  if(S.follow&&S.mode==='inside'&&!frozen)followWalker();
  const busy=held||!!drag||!!glide||S.dayPassing,[W,H]=boxSize();
  try{
    if(viewDirty&&!frozen)drawRough();
    else if(needSharp&&!busy&&(job||frozen||now-lastTouch>200)){if(sharpen()){nextPeople=performance.now()+90;if(open.right==='file')fileText();}}
    else if(!frozen&&!needSharp&&!busy&&now>=nextPeople){const b=performance.now();drawMoving();present();cost.people=performance.now()-b;if(S.follow||open.left==='people')drawMarks();showTime();nextPeople=now+Math.max(88,cost.people*2.2);}
    else if(cat.queue.length&&open.left==='catalogue'&&!busy)drawCell();
  }catch(e){needSharp=viewDirty=false;job=null;$('#time').textContent='The picture could not be drawn: '+e.message;console.error(e);}
  requestAnimationFrame(tick);}
new ResizeObserver(()=>{moved();if(pic)drawMarks();}).observe(stageBox);new ResizeObserver(()=>fit()).observe($('#catalogue'));
fillStatic();showPanel();pointsPanel();if(sceneNames().length)loadScene(sceneNames()[0]);tabs();requestAnimationFrame(tick);
})();
