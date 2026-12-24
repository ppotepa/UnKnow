'use strict';
// ---------------------------------------------------------------- the state of the page
const state={...PLAIN,colors:{...PLAIN.colors},view:'figure',action:'walk',feel:{...CALM,wounds:[]},other:null,who:0,bond:{...STRANGER},back:{...STRANGER},talk:false,turning:true,bones:false,flesh:true,angles:false,yaw:30};
const hashed=new URLSearchParams(location.hash.slice(1)),frozen=hashed.get('at');
// What a key names: 'age', 'heads' or, with a dot, a feeling of the chosen person ('feel.anger', 'feel2.anger') or a bond ('bond.liking', 'back.fear').
const target=key=>{const [g,n]=key.split('.');if(n===undefined)return [key in TUNE?TUNE:state,key];return [g==='feel'?(state.who&&state.other?state.other:state).feel:g==='feel2'?state.other.feel:state[g],n];};
const makeOther=n=>({...PLAIN,...someone(n),feel:{...CALM,wounds:[]}});
const hurts=text=>String(text).split(',').map(w=>{const [part,side,depth]=w.split(':');return {part,right:side==='right',depth:+depth};}).filter(w=>WOUND_PARTS.includes(w.part)&&[1,2,3].includes(w.depth));
let viewing='figure';const takeStyle=()=>{viewing=state.view;Object.assign(TUNE,styleOf(viewing));state.much=STYLES[viewing].much;state.shapeMuch=STYLES[viewing].shapeMuch;};
let kept=null;try{kept=!frozen&&localStorage.getItem('rig-2d5');if(kept)readSettings(kept,state,LISTS);}catch{}
if(hashed.has('view'))state.view=hashed.get('view')==='portrait'?'portrait':'figure';takeStyle();
if(hashed.has('other'))state.other=+hashed.get('other')?makeOther(+hashed.get('other')):null;
for(const [k,v] of hashed){if(k==='wounds')state.feel.wounds=hurts(v);else if(k==='wounds2'&&state.other)state.other.feel.wounds=hurts(v);else if(!['other','feel','bond','back','colors','view'].includes(k)&&(!k.startsWith('feel2.')||state.other)){const [o,n]=target(k);if(o&&n in o)o[n]=v==='true'?true:v==='false'?false:isNaN(v)?v:+v;}}
const $=q=>document.querySelector(q),button=(text,on)=>{const b=document.createElement('button');b.textContent=text;b.onclick=on;return b;},words=s=>s.replace(/[A-Z]/g,x=>' '+x.toLowerCase());
// the buttons that stand in the page itself
document.querySelectorAll('button[data-is]').forEach(b=>{const [k,v]=b.dataset.is.split(':');b.onclick=()=>{state[k]=isNaN(v)?v:+v;show();};});
for(const v of Object.keys(ACTIONS))$('#actions').append(Object.assign(button(words(v),()=>act(v)),{title:words(v)}));
[...$('#actions').children].forEach((b,i)=>b.dataset.is='action:'+Object.keys(ACTIONS)[i]);
document.querySelectorAll('[data-of]').forEach(d=>(d.dataset.of?d.dataset.of.split(','):LISTS[d.dataset.key]).forEach(v=>{const b=button(words(v),()=>{const [o,n]=target(d.dataset.key);o[n]=v;show();});b.dataset.is=d.dataset.key+':'+v;d.append(b);}));
document.querySelectorAll('[data-flags]').forEach(d=>d.dataset.flags.split(',').forEach(v=>{const b=button(words(v),()=>{state[v]=!state[v];show();});b.dataset.flag=v;d.append(b);}));
const slider=(box,k,[name,a,b,s])=>{const l=document.createElement('label');l.className='s';l.innerHTML=`<span>${name}</span><input type="range" min="${a}" max="${b}" step="${s}"><output></output>`;const i=l.querySelector('input');i.oninput=()=>{if(/^(bond|back)\./.test(k)&&!state.other)together(true);const [o,n]=target(k);o[n]=+i.value;if(k==='yaw')state.turning=false;show();};i.dataset.slide=k;box.append(l);};
slider($('#turn'),'yaw',['Turn',-180,180,1]);for(const k in PEOPLE_RANGE)slider($('#sliders'),k,PEOPLE_RANGE[k]);
for(const k in FEEL)slider($('#feels'),'feel.'+k,[FEEL[k],0,100,1]);
for(const [g,box] of[['bond','#toward'],['back','#fro']])for(const k in BOND){const [name,a,b]=BOND[k];slider($(box),g+'.'+k,[name,a,b,1]);}
const pick=(box,k,name,say)=>{const h=document.createElement('h2'),d=document.createElement('div');h.textContent=name;d.className='row';for(const v of CHOICES[k][1]){const b=button(say(v),()=>{TUNE[k]=v;show();});b.dataset.is=k+':'+v;d.append(b);}box.append(h,d);};
const PLACE={picture:'picture',light:'picture',colour:'colour',strokes:'colour',edges:'edges',detail:'detail',body:'shape:body',face:'shape:face',motion:'motion'};
for(const g in STYLE){const d=document.createElement('div'),h=document.createElement('h2');d.className='group';h.textContent=g[0].toUpperCase()+g.slice(1);d.append(h);for(const k in STYLE[g]){const [name,,...range]=STYLE[g][k];slider(d,k,[name,...range]);}const p=$(`[data-pane="${PLACE[g].includes(':')?'':'right:'}${PLACE[g]}"]`);g==='edges'?p.prepend(d):p.append(d);if(g==='strokes')h.textContent='Marks of the hand';if(PLACE[g].includes(':'))d.classList.add('two');if(g==='face')pick(p,'eyeKind','Eyes',v=>v==='dots'?'dots':'drawn');if(g==='picture')pick(d,'directions','Ways it can face',v=>v||'any');if(g==='motion')pick(d,'frames','Frames in one action',v=>v||'smooth');}
for(const kind in KINDS){const k=KINDS[kind].much;slider($('#'+k),k,['How strong',0,1.5,.05]);$(`[data-slide=${k}]`).addEventListener('input',()=>{Object.assign(TUNE,presetOf(kind,TUNE[kind],state[k]));show();});}
const jsonBox=$('#json'),say=s=>{$('#said').textContent=s;};let typing=false;jsonBox.oninput=()=>{typing=true;say('Changed by hand: press Apply.');};
$('#apply').onclick=()=>{try{const bad=readSettings(jsonBox.value,state,LISTS);typing=false;takeStyle();for(const k in KINDS)ownCells(k);show();say(bad.length?'Applied, but these were not understood: '+bad.join(', '):'Applied.');}catch(e){say('This is not valid JSON: '+e.message);}};
$('#copy').onclick=async()=>{try{await navigator.clipboard.writeText(jsonBox.value);say('Copied.');}catch{jsonBox.select();say('Press Ctrl+C to copy.');}};
$('#save').onclick=()=>{const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([jsonBox.value],{type:'application/json'}));a.download='rig.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);say('Saved as rig.json.');};
$('#load').onchange=async e=>{const f=e.target.files[0];if(f){jsonBox.value=await f.text();$('#apply').onclick();e.target.value='';}};
$('#reset').onclick=()=>{STYLES[viewing]=freshStyle(viewing);takeStyle();typing=false;show();say(VIEWS[viewing]+': the style is back as it was; the rest stays.');};
function act(v){state.action=v;show();}
const chosen=()=>state.who&&state.other?state.other:state;
let gone=null;
function together(on){if(on===!!state.other)return;if(on)state.other=gone||makeOther(8);else{gone=state.other;state.other=null;state.who=0;}show();}
$('#two').onclick=()=>together(!state.other);
$('#else').onclick=()=>{const feel=state.other?state.other.feel:{...CALM,wounds:[]};gone=null;state.other={...makeOther(Math.floor(Math.random()*1e4)),feel};show();};
const whole=p=>Object.fromEntries([...PERSON,'feel'].map(k=>[k,p[k]]));
$('#swap').onclick=()=>{if(!state.other)return together(true);const mine=whole(state);Object.assign(state,whole(state.other));state.other=mine;[state.bond,state.back]=[state.back,state.bond];show();};
$('#calm').onclick=()=>{change();chosen().feel={...CALM,wounds:[]};show();};
const DEEP=['none','light','middling','heavy'];
for(const part of WOUND_PARTS){const name=document.createElement('span');name.textContent=part[0].toUpperCase()+part.slice(1);$('#hurts').append(name);
  for(const right of[true,false]){const b=button('',()=>{change();const feel=chosen().feel,was=(feel.wounds||[]).find(w=>w.part===part&&w.right===right),depth=was?(was.depth+1)%4:1,rest=(feel.wounds||[]).filter(w=>w!==was);feel.wounds=depth?[...rest,{part,right,depth}]:rest;show();});b.dataset.wound=part+':'+right;$('#hurts').append(b);}}
let crowd=1;$('#random').onclick=()=>{Object.assign(state,someone(Math.random()*1e4));show();};
function show(){if(state.view!==viewing)takeStyle();else keepStyle(viewing,TUNE,state.much,state.shapeMuch);const other=Object.keys(VIEWS).find(v=>v!==viewing);for(const kind in KINDS){const K=KINDS[kind],named=allOf(kind)[TUNE[kind]],its=[...numbersOf(kind).map(([k])=>k),...K.words],mine=Object.keys(STYLES[viewing].own).filter(k=>its.includes(k)).length;$(`#${kind}Note`).textContent=named[0]+': '+named[1]+'. '+(mine?mine+' of its own numbers beside it. ':'')+VIEWS[other]+' follows '+allOf(kind)[STYLES[other][K.name]][0]+'.';$(`#${kind}Drop`).hidden=!(TUNE[kind] in K.mine);$('#'+K.much).hidden=TUNE[kind]===K.base;}$('#note').textContent=TUNE.edges+': '+EDGES[TUNE.edges]+'.';document.querySelectorAll('[data-is]').forEach(b=>{const [k,v]=b.dataset.is.split(':'),[o,n]=target(k);b.classList.toggle('on',String(o[n])===v);});document.querySelectorAll('[data-flag]').forEach(b=>b.classList.toggle('on',!!state[b.dataset.flag]));document.querySelectorAll('[data-wound]').forEach(b=>{const [part,right]=b.dataset.wound.split(':'),w=(chosen().feel.wounds||[]).find(w=>w.part===part&&String(w.right)===right),d=w?w.depth:0;b.textContent=DEEP[d];b.className=d?'d'+d:'';});
  if(!state.other)state.who=0;$('#whose').hidden=!state.other;document.querySelectorAll('#whose [data-is]').forEach(b=>b.classList.toggle('on',b.dataset.is==='who:'+state.who));$('#two').classList.toggle('on',!!state.other);$('#else').disabled=$('#swap').disabled=!state.other;slides();if(!typing){jsonBox.value=writeSettings(state);if(!frozen)try{localStorage.setItem('rig-2d5',jsonBox.value);}catch{}}}
function slides(){document.querySelectorAll('[data-slide]').forEach(i=>{const [o,n]=target(i.dataset.slide),v=o[n]??0;if(document.activeElement!==i)i.value=v;i.nextElementSibling.textContent=Math.abs(v)>=10?Math.round(v):Math.round(v*100)/100;});}
// What the people on the stage are doing: {action,turns,pace}; turns counts cycles, pace is the share of full speed (gait.js).
// The action picked is what they go over to: who walks first comes to a stand, who stands sets out from a stand.
// When anything picked changes (action, state, wound, bond), what went on before goes on for a while and is passed over from, so nothing jumps.
let clock=0,join=0,ground=[0,0],now1={a:{action:state.action,turns:0},b:{action:'idle',turns:.37}},old=null,since=0,span=.3,drawn1=null,veer=0,yawWas=null;
const feelsNow=()=>({feel:state.feel,feelB:state.other&&state.other.feel,bond:state.bond,back:state.back}),copied=x=>JSON.parse(JSON.stringify(x));
function change(long){if(!drawn1)return;old=old?{still:drawn1}:{...copied(now1),...copied(feelsNow())};since=clock;span=long||.4;}
const runs=n=>!!ACTIONS[n].speed;
// Brings one of them nearer to what is wanted; true when a new action begins.
function follow(d,want,o,start){const P=d.pace,t=d.turns;
  if(d.action===want){if(P&&P.to<1){change(.6);d.pace={from:paceOf({pace:P},t),to:1,at:t+.3,over:paceTime(o,0,1)};}else if(P&&t>P.at+P.over+2)delete d.pace;return false;}
  if(runs(d.action)&&!runs(want)){ // first to a stand
    if(!P||P.to>0){const from=paceOf({pace:P},t);if(P)change(.6);d.pace={from,to:0,at:t+.3,over:paceTime(o,from,0)};}
    if(t<d.pace.at+d.pace.over+.4)return false;}
  const was=d.action;change(passTime(was,want));d.action=want;
  if(runs(want)&&runs(was)){delete d.pace;if(P&&P.to<1)d.pace={from:paceOf({pace:P},t),to:1,at:t,over:paceTime(o,0,1)};}
  else if(runs(want)){d.turns=startPhase(want);d.pace={from:0,to:1,at:d.turns+.35,over:paceTime(o,0,1)};}
  else{delete d.pace;d.turns=start;}return true;}
// Two people as pair.js places them, the whole scene turned by cam.
function pairOf(a,b,bond,back,now,cam){const two=pairUp(a,b,bond,back,now);for(const x of two){x.cam=cam;x.yaw=cam+(x.turn||0)/RAD;}return two;}
const stage=$('#stage'),sg=stage.getContext('2d');let drag=null;
stage.onpointerdown=e=>{drag=[e.clientX,state.yaw];state.turning=false;stage.setPointerCapture(e.pointerId);show();};stage.onpointermove=e=>{if(drag){state.yaw=((drag[1]+(e.clientX-drag[0])*.6+540)%360)-180;slides();}};stage.onpointerup=()=>drag=null;

// ---------------------------------------------------------------- small pictures: each frame draws as many as fit in its time
const cell=(box,label,over,o={})=>{const f=document.createElement('figure'),c=document.createElement('canvas'),t=document.createElement('figcaption');t.textContent=label;f.append(c,t);$(box).append(f);const s={c,g:c.getContext('2d'),over,...o};c.width=s.w;c.height=s.hh;if(o.pick){f.className='pick';f.tabIndex=0;f.onclick=o.pick;f.onkeydown=e=>{if(e.key==='Enter')o.pick();};}s.f=f;return s;};
const body=(n,k=1.06)=>({w:Math.ceil(n*k/2)*2,hh:Math.ceil(n*1.3),tall:n});
const moving=[...Array.from({length:8},(_,i)=>{const {cut,...p}=someone(i+3);if(i>5)p.age=i===6?5:11;return cell('#folk',`${p.age} years`,{cut,...p,feel:CALM},{...body(80,.86),own:hash(i*3.7)+.01});}),...[0,45,90,135,180,-135,-90,-45].map((a,i)=>cell('#ways',['front','front right','right','back right','back','back left','left','front left'][i],{yaw:a},body(96,.9))),...Array.from({length:8},(_,i)=>cell('#steps',`${i} of 8`,{yaw:90,pitch:4},{...body(112,.96),still:i/8})),...Object.keys(EDGES).map(k=>cell('#edges',k,{edges:k},{...body(96,.86),pick(){TUNE.edges=k;show();}})),...[48,64,96,128].map(n=>cell('#sizes',n+' pixels',{},body(n,.86))),...[4,5.5,7].map(n=>cell('#heads',n+' heads',{heads:n},body(96,.86))),...[['front',0],['half turned',40],['side',90]].map(([n,yaw],i)=>cell('#closeup',n,{action:'idle',yaw},{w:150,hh:160,face:160,close:.52,own:.3+i*.01,make:()=>({feel:CALM})})),...[['front',0],['half turned',40],['side',90],['back',180]].map(([n,yaw],i)=>cell('#whole',n,{yaw},{...body(128,.8),own:.1,make:()=>({feel:CALM})}))];
// each work, moving
const idled=['idle','walk','run'];
const works=Object.keys(ACTIONS).filter(n=>!idled.includes(n)).map((n,i)=>cell('#work',words(n),{action:n,yaw:40},{w:144,hh:156,tall:96,own:i*.13+.01,pick(){act(n);}}));
// ready-made states of the chosen person, moving
const MOODS={calm:{},angry:{anger:90},afraid:{fear:90,anxiety:30},sad:{sadness:90},ashamed:{shame:90},worried:{anxiety:90},'worn out':{tired:90},freezing:{cold:95},hungry:{hungry:90}};
const look=()=>state.who&&state.other?state.other:{feel:state.feel};
const moods=Object.entries(MOODS).map(([name,m],i)=>cell('#moods',name,{action:'idle',yaw:30},{...body(96,.8),own:i*.37+.01,m,make:()=>({...look(),feel:{...CALM,...m}}),pick(){change();chosen().feel={...CALM,...m,wounds:chosen().feel.wounds||[]};show();}}));
const mirror=[cell('#mirror','face',{action:'idle',yaw:0},{w:96,hh:104,tall:270,close:.52,own:.3,make:look}),cell('#mirror','front',{action:'idle',yaw:0},{...body(96,.8),own:.3,make:look}),cell('#mirror','walking',{action:'walk',yaw:50},{...body(96,.9),own:.1,make:look})];
// ready-made bonds: two people as they stand to each other
const bondOf=(o={})=>({...STRANGER,...o}),friend={familiarity:85,liking:75,trust:65,respect:35},foe={familiarity:70,liking:-80,trust:-70,hostility:85,resentment:60};
const BONDS={friends:[friend,friend],strangers:[{},{}],'one fears':[{familiarity:40,liking:-20,fear:90},{familiarity:40,respect:-40,hostility:40}],enemies:[foe,foe],'unrequited liking':[{familiarity:60,liking:90,trust:50,respect:40},{familiarity:60,liking:-30}],grudge:[{familiarity:70,liking:-40,trust:-45,resentment:90},{familiarity:70,liking:15}]};
const bonds=Object.entries(BONDS).map(([name,[x,y]],i)=>cell('#bonds',name,{},{w:164,hh:126,tall:96,own:i*.29+.01,pair:[bondOf(x),bondOf(y)],pick(){change();together(true);state.bond=bondOf(x);state.back=bondOf(y);show();}}));
moving.push(...works,...moods,...mirror,...bonds);
// each way to draw and each kind of character, with its own numbers; the smooth ones get more points
const ready={look:[],shape:[]},pointsOf=style=>style.draw==='smooth'?230:style.size;
const sizeShape=(s,n)=>{const b=body(n,.7);s.w=b.w;s.hh=b.hh;s.tall=n;s.beside=Math.round(b.hh*.72);s.c.width=s.w+s.beside;s.c.height=s.hh;}; // the whole figure, and the face beside it
const readyCell=(kind,k)=>{const style=presetOf(kind,k),n=kind==='look'?pointsOf(style):230;return cell(`#${kind}s`,allOf(kind)[k][0],{},{...body(n,.8),style,pick(){state[KINDS[kind].much]=1;Object.assign(TUNE,presetOf(kind,k));show();}});};
function ownCells(kind){ready[kind].splice(0).forEach(s=>s.f.remove());ready[kind].push(...Object.keys(allOf(kind)).map(k=>readyCell(kind,k)));if(kind==='shape')for(const s of ready.shape)sizeShape(s,pointsOf(TUNE));drawn='';fit();}
for(const kind in KINDS){const K=KINDS[kind],field=$(`#${kind}Name`);
  $(`#${kind}Keep`).onclick=()=>{const name=field.value.trim();if(!name||name in K.ready){$(`#${kind}Note`).textContent=name?'That name belongs to a ready one.':'Give it a name first.';return;}nameIt(kind,name,TUNE);state[K.much]=1;TUNE[kind]=name;field.value='';ownCells(kind);show();};
  $(`#${kind}Drop`).onclick=()=>{const name=TUNE[kind];for(const v in VIEWS)if(STYLES[v][K.name]===name){const now=styleOf(v);now[kind]=K.base;keepStyle(v,now,...kind==='look'?[1]:[undefined,1]);}delete K.mine[name];takeStyle();ownCells(kind);show();};}
let still=[],drawn='',turnAt=0,queue=[],kind='';

// ---------------------------------------------------------------- tabs: the person on the left, the style on the right
const TABS={left:{people:'People',head:'Head',face:'Face & body',clothes:'Clothes',state:'State',with:'With'},state:{feel:'Feelings',wounds:'Wounds'},with:{ready:'Ready-made bonds',detail:'In detail'},head:{cut:'Hair',hat:'Headwear',beard:'Beard'},clothes:{outfit:'Outfit',over:'Worn over',weave:'Cloth',carry:'On the back'},
  right:{look:'Drawing',shape:'Character',views:'Views',picture:'Light',colour:'Colour',edges:'Edges',detail:'Detail',motion:'Motion',file:'File'},shape:{kinds:'Kinds',body:'Body',face:'Face'},views:{ways:'Eight ways',steps:'Step by step',work:'Work',folk:'Together',sizes:'Sizes',heads:'Heads tall',sight:'Seen'}},open={},HEADS=['cut','hat','beard'];
for(const g in TABS){open[g]=Object.keys(TABS[g])[g==='left'?1:0];const v=hashed.get(g);if(v in TABS[g])open[g]=v;}
if(!frozen)try{const v=JSON.parse(localStorage.getItem('rig-2d5-tabs'));for(const g in TABS)if(v[g] in TABS[g]&&!hashed.has(g))open[g]=v[g];}catch{}
document.querySelectorAll('[data-tabs]').forEach(n=>{const g=n.dataset.tabs,go=k=>{open[g]=k;tabs();};for(const k in TABS[g]){const b=button(TABS[g][k],()=>go(k));b.dataset.tab=g+':'+k;b.setAttribute('role','tab');n.append(b);}
  n.onkeydown=e=>{const all=Object.keys(TABS[g]),d={ArrowRight:1,ArrowLeft:-1}[e.key];if(d){go(all[(all.indexOf(open[g])+d+all.length)%all.length]);n.querySelector('.on').focus();}};});
function tabs(){const live=k=>k.split(' ').some(x=>{const [g,v]=x.split(':');return open[g]===v;});document.querySelectorAll('[data-pane]').forEach(p=>p.classList.toggle('on',live(p.dataset.pane)));
  document.querySelectorAll('[data-tab]').forEach(b=>{const on=live(b.dataset.tab);b.classList.toggle('on',on);b.setAttribute('aria-selected',on);b.tabIndex=on?0:-1;});
  for(const [g,side] of[['head','left'],['clothes','left'],['state','left'],['with','left'],['shape','right'],['views','right']])$(`[data-tabs=${g}]`).hidden=open[side]!==g;$('#crowd').hidden=open.left!=='people';if(!frozen)try{localStorage.setItem('rig-2d5-tabs',JSON.stringify(open));}catch{}
  const want=open.left==='people'?'crowd':open.left==='head'||open.left==='clothes'?open[open.left]:'';if(want&&want!==kind){kind=want;fill();}fit();}
$('#more').onclick=()=>{crowd+=24;fill();fit();};
function fill(){const k=kind;$('#catalogue').replaceChildren();still=k==='crowd'?Array.from({length:24},(_,i)=>{const p=someone(crowd+i);return cell('#catalogue',`${words(p.cut)}, ${p.age}`,p,{...body(96,.84),pick(){Object.assign(state,p);show();}});}):LISTS[k].map(v=>cell('#catalogue',words(v),{[k]:v},{...(HEADS.includes(k)?{w:84,hh:84,tall:250,close:k==='beard'?.44:.5}:body(112,.8)),pick(){state[k]=v;show();}}));for(const s of still)s.full=[s.w,s.hh,s.tall];}
// As many columns as let every picture be seen without scrolling, and as large as that allows.
function fit(){document.querySelectorAll('.fit').forEach(b=>{const n=b.children.length,W=b.clientWidth,H=b.clientHeight;if(!n||!W||!H)return;const shape=b.id==='catalogue'?still[0].full[0]/still[0].full[1]:Math.min(...[...b.querySelectorAll('canvas')].map(c=>c.width/c.height));let best=0,cols=1;for(let k=1;k<=n;k++){const rows=Math.ceil(n/k),w=Math.min((W-6*(k-1))/k-4,((H-6*(rows-1))/rows-20)*shape);if(w>best+.5){best=w;cols=k;}}
    best=Math.max(36,Math.floor(best));b.style.gridTemplateColumns=`repeat(${cols},${best+4}px)`;if(b.id==='catalogue'){const d=best*Math.min(2,devicePixelRatio||1);for(const s of still){const k=d/Math.max(1,Math.round(d/s.full[0]))/s.full[0];const w=Math.round(s.full[0]*k);if(s.fit===w)continue;s.fit=w;s.w=s.c.width=w;s.hh=s.c.height=Math.round(s.full[1]*k);s.tall=s.full[2]*k;drawn='';}}});}
const resized=new ResizeObserver(()=>{fit();if(frozen)requestAnimationFrame(tick);});for(const q of['#catalogue','#looks','#shapes','#left','#right','#box'])resized.observe($(q));
const drawCell=(s,o,pose)=>{if(s.face)s.tall=s.face*.55*TUNE.heads;const keep=s.style&&{...TUNE};if(keep)Object.assign(TUNE,s.style);try{let q={...o,...s.style,...s.over,...s.make?.()};
  if(s.still!=null){q={...q,cycle:3,phase:s.still,now:(3+s.still)*ACTIONS[q.action].time/tempoOf(q)};pose=poseOf(q,q.now);}
  if(s.own){q=momentOf(q,(frozen?+frozen:clock*tempoOf(q)/ACTIONS[q.action].time)+s.own);
    if(s.pair){const a={...q,action:'idle',feel:state.feel,yaw:0},other=state.other||gone||FRIEND,[x,y]=pairOf(a,{...a,...other,talk:false},...s.pair,a.now,0);x.others=[{o:y,pose:poseOf(y,a.now)}];q=x;}
    pose=poseOf(q,q.now);}
  s.g.putImageData(render(q,pose,q.now??clock,s.w,s.hh,s.tall,s.close,q.draw==='smooth'),0,0);if(s.beside)s.g.putImageData(render({...q,yaw:18},pose,q.now??clock,s.beside,s.hh,s.hh*.5*TUNE.heads,.5,q.draw==='smooth'),s.w,0);}finally{if(keep)Object.assign(TUNE,keep);}};
const FRIEND=makeOther(8);
const FACE=[['right eye',-25,-3],['left eye',25,-3],['nose',0,-13],['mouth',0,-41],['scar',44,-22],['right ear',-95,-6],['left ear',95,-6]];
function dial(yaw){const c=$('#dial'),g=c.getContext('2d');g.clearRect(0,0,300,300);g.lineWidth=3;g.strokeStyle='#6d667a';g.beginPath();g.arc(150,140,92,0,TAU);g.stroke();g.fillStyle='rgba(224,168,78,.16)';g.beginPath();g.arc(150,140,92,0,Math.PI);g.fill();
  g.fillStyle='#a49daf';g.font='20px Segoe UI, sans-serif';g.textAlign='center';g.fillText('viewer',150,290);g.beginPath();g.moveTo(150,250);g.lineTo(141,266);g.lineTo(159,266);g.fill();let html='';
  for(const [name,lon] of FACE){const a=(lon+yaw)*RAD,x=150+92*Math.sin(a),y=140+92*Math.cos(a),off=Math.round(Math.acos(Math.cos(a))/RAD),see=off<87;g.beginPath();g.arc(x,y,9,0,TAU);g.fillStyle=see?'#e0a84e':'#28252f';g.fill();g.strokeStyle=see?'#e0a84e':'#756e80';g.stroke();html+=`<tr class="${see?'':'no'}"><td>${name}</td><td style="text-align:right">${off}°</td><td>${see?'seen':'hidden'}</td></tr>`;}
  $('#seen').innerHTML=html;}
let last=performance.now(),frame=0,cost=0;
// The moment shown: with a set number of frames all moves in steps, the slow things ten times a second.
// `pace` runs on the same scale of cycles, so it needs no stepping of its own.
const momentOf=(o,t)=>{const at=TUNE.frames?Math.floor(t*TUNE.frames+1e-6)/TUNE.frames:t,cycle=Math.floor(at+1e-9);return {...o,cycle,phase:Math.max(0,at-cycle),now:TUNE.frames&&!frozen?Math.floor(clock*10)/10:clock};};
// The people as they are at this moment in what one record (now1 or old) says they do.
function sceneNow(rec,yaw){if(rec.still)return rec.still;const mine={...state,...TUNE,yaw,feel:rec.feel||state.feel,action:rec.a.action,pace:rec.a.pace,veer:runs(rec.a.action)?veer:0},solo=momentOf(mine,rec.a.turns),alone=poseOf(solo,solo.now);
  if(join<=0)return {a:solo,pose:alone,b:null,poseB:null,solo,alone};
  // the other walks or runs along; while the first works or strikes, the other stands by
  let o2={...solo,...(state.other||gone),talk:false};if(rec.feelB)o2.feel=rec.feelB;if(!runs(rec.a.action)){o2.action=rec.b.action;delete o2.pace;o2=momentOf(o2,rec.b.turns);}
  // the second one comes in from the side of the picture while the first steps to their place
  let [a,b]=pairOf(solo,o2,rec.bond||state.bond,rec.back||state.back,solo.now,yaw);const k=ease(join),side=app(ry(-yaw*RAD),[(app(ry(yaw*RAD),[b.at[0],0,b.at[1]])[0]<0?-1:1)*1.3*(1-k),0,0]);
  a={...a,at:[a.at[0]*k,a.at[1]*k],turn:a.turn*k};a.yaw=yaw+a.turn/RAD;b={...b,at:[b.at[0]+side[0],b.at[1]+side[2]]};
  return {a,pose:passOver(a,alone,poseOf(a,a.now),join),b,poseB:poseOf(b,b.now),solo,alone};}
function tick(now){const dt=frozen?0:Math.min(.05,(now-last)/1000)*TUNE.speed,real=frozen?0:Math.min(.05,(now-last)/1000);last=now;clock=frozen?+frozen*ACTIONS[state.action].time+.5:clock+dt;
  if(state.turning&&!frozen){state.yaw=((state.yaw+dt*28+540)%360)-180;slides();}
  // how fast the walker turns, evened out over a moment
  const swung=yawWas===null?0:((state.yaw-yawWas+540)%360)-180;yawWas=state.yaw;if(dt>0)veer=mix(veer,clamp(swung*RAD/dt,-2.5,2.5),1-Math.exp(-dt/.3));if(Math.abs(veer)<1e-3)veer=0;
  const was=now1.a.turns,wasOld=old&&!old.still?old.a.turns:0;
  if(frozen){now1={a:{action:state.action,turns:+frozen},b:{action:'idle',turns:+frozen+.37}};old=null;veer=0;}
  else{const on=(rec,d,o)=>d.turns+=dt*tempoOf({...o,action:d.action})/ACTIONS[d.action].time;for(const r of[now1,old])if(r&&!r.still){on(r,r.a,{...state,feel:r.feel||state.feel});on(r,r.b,state.other||gone||state);}}
  const before=old;let base=was;if(!frozen&&follow(now1.a,state.action,state,0))base=now1.a.turns;const oldBase=old===before?wasOld:was;
  const A=ACTIONS[now1.a.action],part=TUNE.directions&&360/TUNE.directions,yaw=part?Math.round(state.yaw/part)*part:state.yaw,t=old?clamp((clock-since)/span,0,1):1,e=ease(t);if(t>=1)old=null;
  join=frozen?+!!state.other:clamp(join+(state.other?1:-1)*real*1.4,0,1);if(state.other)gone=state.other;
  let {a,pose,b,poseB,solo,alone}=sceneNow(now1,yaw);const soloPose=alone;
  if(old){const q=sceneNow(old,yaw),to={at:a.at||[0,0],turn:a.turn||0};pose=passOver(a,q.pose,pose,t);a={...a,at:mixv(q.a.at||[0,0],to.at,e),turn:mix(q.a.turn||0,to.turn,e)};a.yaw=yaw+a.turn/RAD;
    if(b&&q.b){poseB=passOver(b,q.poseB,poseB,t);b={...b,at:mixv(q.b.at,b.at,e),turn:mix(q.b.turn,b.turn,e)};b.yaw=yaw+b.turn/RAD;}}
  if(old&&t<.5){a={...a,action:old.still?old.still.a.action:old.a.action};if(b)b={...b,action:old.still?.b?.action??old.b?.action??b.action};} // what is held or stands there changes half way
  drawn1={a,pose,b,poseB,solo,alone};
  // how far the ground has gone by
  const gone1=(o,rec,d,from)=>travel({...o,action:d.action,pace:d.pace,feel:rec.feel||state.feel},d.turns)-travel({...o,action:d.action,pace:d.pace,feel:rec.feel||state.feel},from),went=mix(old&&!old.still?gone1(a,old,old.a,oldBase):0,gone1(a,now1,now1.a,base),old?e:1);
  const began=performance.now(),dpr=Math.min(2,devicePixelRatio||1),wide=Math.max(1,stage.clientWidth),high=Math.max(1,stage.clientHeight);if(stage.width!==Math.round(wide*dpr)||stage.height!==Math.round(high*dpr)){stage.width=Math.round(wide*dpr);stage.height=Math.round(high*dpr);}
  const W=stage.width,Hh=stage.height,g=sg;g.setTransform(1,0,0,1,0,0);g.fillStyle='#8fa27a';g.fillRect(0,0,W,Hh);
  // near the face the same figure is drawn larger, so that a head takes the pixels a whole body had
  const near=state.view==='portrait',tall=near?Math.round(TUNE.size*2.6):TUNE.size,cw=near?Math.ceil(tall/TUNE.heads*1.2)*2:Math.ceil(tall*(b?.85:.75))*2,ch=near?Math.ceil(tall/TUNE.heads*2.1):Math.ceil(tall*1.44),z=Math.max(1,Math.floor(Math.min(W/cw,Hh/ch))),S=tall*z,gx=Math.round(W/2),gy=Math.round(Hh/2+ch*z/2)-Math.round(ch*.1)*z,pit=a.pitch*RAD,squash=Math.max(.08,Math.sin(pit));
  // where a figure stands on the screen, as render places it
  const place=o=>o.at?app(rx(pit),app(ry(yaw*RAD),[o.at[0],0,o.at[1]])):[0,0,0];
  if(!near){const v=went,step=.22;ground[0]+=Math.sin(a.yaw*RAD)*v;ground[1]+=Math.cos(a.yaw*RAD)*v;g.fillStyle='#7d9069';for(let i=-9;i<=9;i++)for(let k=-14;k<=14;k++){const x=(i-((ground[0]/step)%1))*step,y=(k-((ground[1]/step)%1))*step;g.fillRect(gx+x*S-z*2,gy+y*S*squash-z*.5,z*4,z);}
    g.fillStyle='rgba(30,40,30,.28)';for(const o of b?[a,b]:[a]){const d=place(o);g.beginPath();g.ellipse(gx+d[0]*S,gy-d[1]*S,S*.17*o.build,S*Math.max(.03,.13*squash),0,0,TAU);g.fill();}}
  const K=skeleton(a,pose,mm(rx(pit),ry(a.yaw*RAD))),shift=place(a),V={S,cx:gx,gy};for(const q in K.j)K.j[q]=add(K.j[q],shift);if(near){V.cx=gx-K.j.head[0]*S;V.gy=Hh/2+K.j.head[1]*S;}
  // near the face only the first is drawn: the other would stand in the way
  a.others=b&&!near?[{o:b,pose:poseB}]:[];
  if(state.flesh){const c=tick.c||(tick.c=document.createElement('canvas')),top=near?Math.round(Hh/2-ch*z/2):gy-(ch-Math.round(ch*.1))*z,smooth=TUNE.draw!=='pixels',k=smooth?Math.min(z,Math.max(1,Math.round((near?1150:460)/tall))):1,w=cw*k,h=ch*k;
    const image=render(a,pose,a.now,w,h,tall*k,near?.5:0,smooth);c.width=w;c.height=h;c.getContext('2d').putImageData(image,0,0);g.imageSmoothingEnabled=smooth;if(smooth)g.imageSmoothingQuality='high';g.drawImage(c,gx-cw/2*z,top,cw*z,ch*z);}
  const R=V;
  if(state.bones){g.lineCap='round';for(const [a,b] of BONES){const p=screen(R,K.j[a]),q=screen(R,K.j[b]);for(const [w,c] of[[7,'#241c30'],[3.5,'#ffe9b8']]){g.lineWidth=w*dpr;g.strokeStyle=c;g.beginPath();g.moveTo(...p);g.lineTo(...q);g.stroke();}}for(const q in K.j){const p=screen(R,K.j[q]);g.fillStyle='#e0743c';g.strokeStyle='#241c30';g.lineWidth=1.5*dpr;g.beginPath();g.arc(p[0],p[1],4.2*dpr,0,TAU);g.fill();g.stroke();}}
  if(state.angles){const S0=skullOf(a);g.font=`${12*dpr}px Segoe UI, sans-serif`;const mid=screen(R,K.j.head),sides=[[],[]];
    for(const [name,lon,lat] of FACE){const v=onSkull(S0,lon,lat),s={p:add(K.j.head,app(K.f.head,mul(v,K.h))),n:app(K.f.head,unit(v))};if(s.n[2]<.06)continue;const p=screen(R,s.p);sides[+(p[0]>mid[0])].push([p,`${name} ${Math.round(Math.acos(clamp(s.n[2],-1,1))/RAD)}°`]);}
    sides.forEach((list,right)=>{let y=-1e9;list.sort((a,b)=>a[0][1]-b[0][1]);for(const [p,text] of list){y=Math.max(p[1]-20*dpr,y+17*dpr);const x=mid[0]+(right?1:-1)*S*K.h*.85;g.textAlign=right?'left':'right';g.strokeStyle='#241c30';g.lineWidth=1.5*dpr;g.beginPath();g.moveTo(...p);g.lineTo(x,y);g.stroke();g.fillStyle='#241c30';g.beginPath();g.arc(p[0],p[1],2.5*dpr,0,TAU);g.fill();g.fillText(text,x+(right?4:-4)*dpr,y+4*dpr);}});}
  cost=mix(cost,performance.now()-began,.08);
  // the catalogue stands still and is drawn anew only when the person or the side seen has changed
  const side=((Math.round(state.yaw/45)*45+540)%360)-180,{yaw:_,talk,much,shapeMuch,view,turning,bones,flesh,angles,action,feel,other,bond,back,who,...person}=state,seen=Object.values(ready).flat().filter(s=>s.f.offsetParent),now2=JSON.stringify([person,TUNE,side,seen.length&&seen[0].style.look?1:seen.length]);if(now2!==drawn){drawn=now2;queue=hashed.has('only')?[]:[...still,...seen];for(const s of ready.shape)if(s.tall!==pointsOf(TUNE))sizeShape(s,pointsOf(TUNE));}
  const calm={...state,...TUNE,action:'idle',feel:CALM,talk:false,phase:.2,cycle:0,now:2,yaw:side},quiet=ACTIONS.idle.at(.2,calm,.2);still.forEach(s=>s.f.classList.toggle('on',kind!=='crowd'&&s.over[kind]===state[kind]));
  for(const kind in ready)ready[kind].forEach(s=>s.f.classList.toggle('on',s.style[kind]===TUNE[kind]));
  const end=performance.now()+(frozen?1e9:9);while(queue.length&&performance.now()<end)drawCell(queue.shift(),calm,quiet);
  const now3=moving.filter(s=>s.f.offsetParent);works.forEach(s=>s.f.classList.toggle('on',s.over.action===state.action));moods.forEach(s=>s.f.classList.toggle('on',Object.keys(FEEL).every(k=>(chosen().feel[k]||0)===(s.m[k]||0))));
  bonds.forEach(s=>s.f.classList.toggle('on',!!state.other&&Object.keys(BOND).every(k=>(state.bond[k]||0)===s.pair[0][k]&&(state.back[k]||0)===s.pair[1][k])));
  now3.forEach(s=>s.over.edges&&s.f.classList.toggle('on',s.over.edges===TUNE.edges));
  if(frozen)hashed.has('only')||now3.forEach(s=>drawCell(s,solo,soloPose));else for(let i=0;i<now3.length&&performance.now()<end;i++)drawCell(now3[turnAt++%now3.length],solo,soloPose);
  if(frame%6===0||frozen){dial(a.yaw+pose.pelvis[1]/RAD+pose.spine[1]/RAD+pose.chest[1]/RAD+pose.head[1]/RAD);$('#info').textContent=`${words(state.cut)} hair, ${words(state.outfit)}, turned ${Math.round(yaw)}°${b?', two people':''}. This picture takes ${cost.toFixed(1)} ms.`;}
  frame++;if(!frozen||frame<2)requestAnimationFrame(tick);}
for(const k in KINDS)ownCells(k);tabs();show();requestAnimationFrame(tick);
