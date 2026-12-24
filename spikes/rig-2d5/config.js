'use strict';
// ---------------------------------------------------------------- settings: a style for portraits and one for figures, and one description for each person
// Everything here is plain data, so the same names and numbers can be read by another program.
const STYLE={
  picture:{size:['Pixels tall',96,24,192,1],pitch:['Camera above',14,0,45,1],tones:['Tones of one colour',11,0,20,1]}, // 0 tones: as many as there are
  light:{lightX:['Light from the side',.8,-1.5,1.5,.05],lightY:['Light from above',.8,-.5,1.5,.05],contrast:['Contrast',1.1,.3,2,.05],cast:['Cast shadows',.8,0,1.5,.05],corners:['Dark corners',.9,0,1.5,.05],shine:['Shine',1,0,2,.05],rim:['Light round the edge',0,0,1,.05]},
  colour:{saturation:['Strength of colours',1,0,2,.05],shade:['Colour in the shadows',1,0,2,.05],soft:['Soft steps between tones',0,0,1,.05],levels:['Colours in the palette',0,0,16,1],paper:['Bare paper',0,0,1,.05]}, // 0 levels: all colours
  strokes:{dither:['Chequered shade',0,0,1.5,.05],hatch:['Drawn lines in the shade',0,0,1.5,.05],hatchGap:['Space between the lines',1,.5,2.5,.05],hatchHue:['Colour in the lines',.3,0,1,.05],brush:['Brush strokes',0,0,1.5,.05]},
  edges:{outline:['Outer width',1,0,2,.05],outerDark:['Outer darkness',.86,.2,1,.01],inner:['Inner width',1,0,1,.05],innerDark:['Inner darkness',.3,0,.6,.01],step:['Depth for a strong line',.035,0,.15,.005],joint:['Joints left open',1,0,2.5,.05],ink:['Black in the line',0,0,1,.05]},
  detail:{texture:['Grain of cloth and skin',1,0,2,.05],strands:['Locks of hair',1,.3,2,.05],folds:['Folds',1,0,2.5,.05],eyeSize:['Eyes',1.15,.6,2,.05]},
  body:{heads:['Heads tall',5.5,3.5,8,.1],hands:['Hands',1,.6,1.8,.05],feet:['Feet',1,.6,1.8,.05],limbs:['Limb thickness',1,.6,1.5,.02],legs:['Leg length',1,.88,1.1,.01]},
  motion:{speed:['Speed',1,0,2,.05],stride:['Stride',1,.3,1.5,.05],swing:['Arm swing',1,0,2,.05],bounce:['Bounce',1,0,2.5,.05],wind:['Hair and cloth sway',1,0,3,.05],drag:['Cloth comes after',1,0,2,.05],manner:['Everyone has their own gait',1,0,2,.05],vary:['No two steps alike',1,0,2,.05],flow:['Movement runs through the body',1,0,2,.05],weight:['Weight felt in landing and blows',1,0,2,.05],feeling:['Feelings seen in the body',1,0,2,.05],bonds:['Bonds seen between people',1,0,2,.05]}};
// Which edges are drawn. Seams and strands are not edges; they belong to the grain.
const EDGES={none:'no edges at all, only colours and shade',outer:'one line round the whole figure',all:'a full dark line round every part, joints too',mixed:'a strong line outside, a thin soft one round every part',smart:'a strong line outside and where one part stands well in front of another, a soft one between parts that touch, none where a limb grows out of the body'};
// Ways to draw: each is a set of the numbers above, so any of them can be changed further.
const LOOKS={
  pixels:['Pixel art','small clear points, a few tones, soft edges',{}],
  console:['Old console','few points, few colours, chequered shade',{size:48,tones:4,levels:10,dither:.8,ink:.6,innerDark:.45,texture:.3,saturation:1.25,heads:4.6,eyeSize:1.5,hands:1.2,feet:1.2,corners:.4,strands:.7}],
  puppet:['Small and round','a big head, big eyes, cheerful colours',{size:64,tones:5,heads:3.7,eyeSize:1.7,saturation:1.25,texture:.35,hands:1.3,feet:1.3,ink:.35,folds:.7,corners:.5,cast:.5}],
  cartoon:['Cartoon','flat colours in three tones, a thick black line',{draw:'smooth',edges:'mixed',tones:3,soft:.15,texture:.1,cast:.3,corners:.2,shine:.4,outline:1.7,outerDark:1,ink:.85,innerDark:.55,saturation:1.35,shade:.8,heads:4.4,eyeSize:1.55,hands:1.2,feet:1.15,folds:.7,strands:.7}],
  comic:['Comic','a black line round every part, shade drawn with lines',{draw:'smooth',edges:'all',tones:3,soft:0,texture:.25,contrast:1.35,cast:.7,corners:.5,shine:.8,hatch:.9,outline:1.6,outerDark:1,ink:1,saturation:1.1,heads:6,eyeSize:1.15}],
  wash:['Coloured ink','washes of colour, pen lines that wind round the body',{draw:'smooth',edges:'smart',tones:3,soft:.3,texture:.4,contrast:.5,cast:1.05,corners:.7,shine:.5,saturation:1.1,shade:.3,paper:.35,hatch:1.2,outline:1.2,outerDark:1,ink:1,innerDark:.6,heads:6.2,eyeSize:1.05}],
  ink:['Ink drawing','almost no colour, only lines',{draw:'smooth',edges:'smart',tones:3,soft:.3,texture:.4,contrast:1.2,saturation:.1,shade:.3,paper:.75,hatch:1.3,outline:1.2,outerDark:1,ink:1,innerDark:.6,heads:6.2,eyeSize:1.05}],
  painting:['Painting','no line, broad brush strokes',{draw:'smooth',edges:'none',tones:7,soft:.7,texture:.6,contrast:1.2,brush:1,saturation:1.1,shade:1.5,heads:6.2,eyeSize:1,corners:1.1}],
  prerender:['Prerender in points','like a solid model turned into small pictures',{size:144,edges:'none',tones:0,texture:1.1,contrast:1.2,cast:1.1,corners:1.3,shine:1.5,rim:.45,heads:6.4,eyeSize:1}],
  model:['Prerender, smooth','the same solid model without points',{draw:'smooth',edges:'none',tones:0,texture:1.1,contrast:1.2,cast:1.1,corners:1.3,shine:1.5,rim:.45,heads:6.4,eyeSize:1}]};
const CHOICES={kind:['3d',['2d','3d']],look:['pixels',Object.keys(LOOKS)],draw:['pixels',['pixels','smooth']],edges:['smart',Object.keys(EDGES)],directions:[8,[0,4,8,16]],frames:[8,[0,4,6,8,12]]}; // 0: turns freely, moves smoothly
const DEFAULTS={};for(const g of Object.values(STYLE))for(const k in g)DEFAULTS[k]=g[k][1];for(const k in CHOICES)DEFAULTS[k]=CHOICES[k][0];
// The style in use. A game has two that are set apart from each other, and each is drawn flat (2d) or as a solid with light (3d).
const TUNE={...DEFAULTS};
const VIEWS={portrait:'Portrait',figure:'Figure in the game'},PLAINLY={portrait:{directions:0,frames:0},figure:{}};
// What a view is made of: the profile it follows, how strongly, and what it has of its own beside that.
const freshStyle=v=>({profile:v==='portrait'?'wash':'pixels',much:1,own:{...PLAINLY[v]}}),STYLES=Object.fromEntries(Object.keys(VIEWS).map(v=>[v,freshStyle(v)]));
// Profiles are shared: the ready ones (LOOKS) and those the user names (OWN_LOOKS), written the same way.
const OWN_LOOKS={},allLooks=()=>({...LOOKS,...OWN_LOOKS});
// The numbers of a look: 0 is the plain style, 1 the look as it is meant, more goes too far on purpose. Motion stays as it was set.
function lookOf(name,much=1){const to={...DEFAULTS,...allLooks()[name][2],look:name},out={};for(const [g,set] of Object.entries(STYLE))if(g!=='motion')for(const k in set){const [,d,a,b,s]=set[k];out[k]=+clamp(Math.round((d+(to[k]-d)*much)/s)*s,a,b).toFixed(4);}for(const k of['look','draw','edges'])out[k]=much>=.5||k==='look'?to[k]:DEFAULTS[k];return out;}
const styleOf=v=>{const {profile,much,own}=STYLES[v];return {...DEFAULTS,...lookOf(profile,much),...own};};
// Takes the numbers of a style apart again: only what differs from the profile is the view's own.
function keepStyle(v,tune,much=STYLES[v].much){const base={...DEFAULTS,...lookOf(tune.look,much)};STYLES[v]={profile:tune.look,much,own:Object.fromEntries(Object.entries(tune).filter(([k,x])=>k!=='look'&&base[k]!==x))};}
// Names what is in use as a profile for both views; motion, facing and kind are no part of one.
function nameProfile(name,tune){const set={};for(const [g,s] of Object.entries(STYLE))if(g!=='motion')for(const k in s)if(tune[k]!==DEFAULTS[k])set[k]=tune[k];for(const k of['draw','edges'])if(tune[k]!==DEFAULTS[k])set[k]=tune[k];OWN_LOOKS[name]=[name,'your own',set];}
// What passes: a feeling or a want, 0 to 100, and wounds; the names are the game's own.
const FEEL={anger:'Anger',fear:'Fear',sadness:'Sadness',shame:'Shame',anxiety:'Worry',tired:'Tired',cold:'Cold',hungry:'Hungry'},CALM={...Object.fromEntries(Object.keys(FEEL).map(k=>[k,0])),wounds:[]},WOUND_PARTS=['head','face','arm','body','leg'];
// What one person holds toward another: name, least, most.
const BOND={familiarity:['Knows them',0,100],liking:['Likes them',-100,100],trust:['Trusts them',-100,100],respect:['Respects them',-100,100],fear:['Fears them',0,100],hostility:['Hostile',0,100],resentment:['Holds a grudge',0,100]},STRANGER=Object.fromEntries(Object.keys(BOND).map(k=>[k,0]));
const PERSON=['build','shoulders','hips','age','gait','skill','brows','jawline','cheeks','chin','cut','hat','beard','outfit','over','weave','eyes','nose','mouth','scar','bandage','freckles','flush','carry','colors'];
// Reads settings from text; what is unknown or out of range is named and left out.
function readSettings(text,state,lists){const bad=[],from=JSON.parse(text),range={};for(const g of Object.values(STYLE))Object.assign(range,g);const obj=x=>x&&typeof x==='object'&&!Array.isArray(x)?x:{},num=(v,a,b)=>typeof v==='number'&&v>=a&&v<=b;
  const numbers=(src,at)=>{const to={};for(const [k,v] of Object.entries(obj(src))){if(range[k]?num(v,range[k][2],range[k][3]):k!=='look'&&CHOICES[k]&&CHOICES[k][1].includes(v))to[k]=v;else bad.push(at+'.'+k);}return to;};
  if(from.profiles){for(const k in OWN_LOOKS)delete OWN_LOOKS[k];for(const [name,set] of Object.entries(obj(from.profiles)))if(name&&!(name in LOOKS)&&name.length<=24)OWN_LOOKS[name]=[name,'your own',numbers(set,'profiles.'+name)];else bad.push('profiles.'+name);}
  for(const v in VIEWS)if(from[v]){const {profile,much=1,own}=obj(from[v]);if(!(profile in allLooks())){bad.push(v+'.profile');continue;}if(!num(much,0,1.5)){bad.push(v+'.much');continue;}STYLES[v]={profile,much,own:numbers(own,v+'.own')};}
  for(const v in VIEWS)if(!(STYLES[v].profile in allLooks()))STYLES[v].profile='pixels';
  const person=(to,src,at)=>{for(const [k,v] of Object.entries(obj(src))){if(k==='colors'){for(const [n,c] of Object.entries(obj(v)))if(n in to.colors&&/^#[0-9a-f]{6}$/i.test(c))to.colors[n]=c;else bad.push(at+'.colors.'+n);}
    else if(PERSON.includes(k)&&(lists[k]?lists[k].includes(v):typeof v===typeof to[k]&&(typeof v!=='number'||PEOPLE_RANGE[k]&&num(v,PEOPLE_RANGE[k][1],PEOPLE_RANGE[k][2]))))to[k]=v;else bad.push(at+'.'+k);}};
  const feel=(to,src,at)=>{for(const [k,v] of Object.entries(obj(src))){if(k==='wounds'&&Array.isArray(v)&&v.every(w=>w&&WOUND_PARTS.includes(w.part)&&typeof w.right==='boolean'&&[1,2,3].includes(w.depth)))to.wounds=v.map(({part,right,depth})=>({part,right,depth}));else if(k in FEEL&&num(v,0,100))to[k]=v;else bad.push(at+'.'+k);}};
  const bond=(to,src,at)=>{for(const [k,v] of Object.entries(obj(src)))if(k in BOND&&num(v,BOND[k][1],BOND[k][2]))to[k]=v;else bad.push(at+'.'+k);};
  person(state,from.person,'person');feel(state.feel,from.feel,'feel');if(from.other===null)state.other=null;else if(from.other){state.other=state.other||{...PLAIN,colors:{...PLAIN.colors},feel:{...CALM,wounds:[]}};person(state.other,from.other.person,'other.person');feel(state.other.feel,from.other.feel,'other.feel');}
  bond(state.bond,from.bond,'bond');bond(state.back,from.back,'back');return bad;}
const PEOPLE_RANGE={build:['Build',.75,1.5,.01],shoulders:['Shoulders',.85,1.2,.01],hips:['Hips',.85,1.25,.01],age:['Age',3,85,1],gait:['Own way of moving',0,999,1],skill:['Skill at work',0,100,1],jawline:['Jaw',.8,1.2,.01],cheeks:['Cheekbones',0,2,.05],chin:['Chin',.3,1.8,.05],brows:['Brows',.5,1.8,.05]};
const writeSettings=s=>{const person=p=>Object.fromEntries(PERSON.map(k=>[k,p[k]]));return JSON.stringify({profiles:Object.fromEntries(Object.entries(OWN_LOOKS).map(([k,l])=>[k,l[2]])),...STYLES,person:person(s),feel:s.feel,other:s.other?{person:person(s.other),feel:s.other.feel}:null,bond:s.bond,back:s.back},null,2);};
