'use strict';
// ---------------------------------------------------------------- settings: a style for portraits and one for figures, and one description for each person
// Everything here is plain data, so the same names and numbers can be read by another program.
const STYLE={
  picture:{size:['Pixels tall',96,24,192,1],pitch:['Camera above',14,0,45,1],tones:['Tones of one colour',11,0,20,1]}, // 0 tones: as many as there are
  light:{lightX:['Light from the side',.8,-1.5,1.5,.05],lightY:['Light from above',.8,-.5,1.5,.05],contrast:['Contrast',1.1,.3,2,.05],cast:['Cast shadows',.8,0,1.5,.05],corners:['Dark corners',.9,0,1.5,.05],shine:['Shine',1,0,2,.05],rim:['Light round the edge',0,0,1,.05]},
  colour:{saturation:['Strength of colours',1,0,2,.05],shade:['Colour in the shadows',1,0,2,.05],soft:['Soft steps between tones',0,0,1,.05],levels:['Colours in the palette',0,0,16,1],paper:['Bare paper',0,0,1,.05]}, // 0 levels: all colours
  strokes:{dither:['Chequered shade',0,0,1.5,.05],hatch:['Drawn lines in the shade',0,0,1.5,.05],hatchGap:['Space between the lines',1,.5,2.5,.05],hatchHue:['Colour in the lines',.3,0,1,.05],brush:['Brush strokes',0,0,1.5,.05]},
  edges:{outline:['Outer width',1,0,2,.05],outerDark:['Outer darkness',.86,.2,1,.01],inner:['Inner width',1,0,1,.05],innerDark:['Inner darkness',.3,0,.6,.01],step:['Depth for a strong line',.035,0,.15,.005],joint:['Joints left open',1,0,2.5,.05],ink:['Black in the line',0,0,1,.05]},
  detail:{texture:['Grain of cloth and skin',1,0,2,.05],strands:['Locks of hair',1,.3,2,.05],folds:['Folds',1,0,2.5,.05]},
  body:{heads:['Heads tall',5.5,2.8,8,.1],legs:['Leg length',1,.88,1.1,.01],girth:['Stoutness',1,.8,1.25,.01],broad:['Shoulders',1,.88,1.18,.01],hipWide:['Hips',1,.88,1.2,.01],limbs:['Limb thickness',1,.6,1.5,.02],neck:['Neck length',1,.5,1.6,.05],hands:['Hands',1,.6,1.8,.05],feet:['Feet',1,.6,1.8,.05],differ:['How much people differ',1,0,2.5,.05]},
  face:{round:['Pointed or round',0,-1,1,.05],eyeSize:['Eyes',1.15,.6,2,.05],eyeTall:['Eye height',1,.6,1.6,.05],iris:['Iris',1,.6,2.4,.05],eyeLow:['Eyes set low',0,0,.08,.005],browSize:['Eyebrows',1,.4,1.8,.05],noseSize:['Nose',1,.2,1.8,.05],mouthSize:['Mouth',1,.5,1.6,.05],jaw:['Jaw',1,.82,1.18,.01],relief:['Bones of the face',1,0,1.8,.05],lines:['Lines of age',1,0,1.6,.05]},
  motion:{speed:['Speed',1,0,2,.05],stride:['Stride',1,.3,1.5,.05],swing:['Arm swing',1,0,2,.05],bounce:['Bounce',1,0,2.5,.05],wind:['Hair and cloth sway',1,0,3,.05],drag:['Cloth comes after',1,0,2,.05],manner:['Everyone has their own gait',1,0,2,.05],vary:['No two steps alike',1,0,2,.05],flow:['Movement runs through the body',1,0,2,.05],weight:['Weight felt in landing and blows',1,0,2,.05],feeling:['Feelings seen in the body',1,0,2,.05],bonds:['Bonds seen between people',1,0,2,.05]}};
// Which edges are drawn. Seams and strands are not edges; they belong to the grain.
const EDGES={none:'no edges at all, only colours and shade',outer:'one line round the whole figure',all:'a full dark line round every part, joints too',mixed:'a strong line outside, a thin soft one round every part',smart:'a strong line outside and where one part stands well in front of another, a soft one between parts that touch, none where a limb grows out of the body'};
// Ways to draw: each is a set of the numbers above, so any of them can be changed further.
const LOOKS={
  pixels:['Pixel art','small clear points, a few tones, soft edges',{}],
  console:['Old console','few points, few colours, chequered shade',{size:48,tones:4,levels:10,dither:.8,ink:.6,innerDark:.45,texture:.3,saturation:1.25,corners:.4,strands:.7}],
  puppet:['Bright toy','few points, few tones, cheerful colours',{size:64,tones:5,saturation:1.25,texture:.35,ink:.35,folds:.7,corners:.5,cast:.5}],
  cartoon:['Cartoon','flat colours in three tones, a thick black line',{draw:'smooth',edges:'mixed',tones:3,soft:.15,texture:.1,cast:.3,corners:.2,shine:.4,outline:1.7,outerDark:1,ink:.85,innerDark:.55,saturation:1.35,shade:.8,folds:.7,strands:.7}],
  comic:['Comic','a black line round every part, shade drawn with lines',{draw:'smooth',edges:'all',tones:3,soft:0,texture:.25,contrast:1.35,cast:.7,corners:.5,shine:.8,hatch:.9,outline:1.6,outerDark:1,ink:1,saturation:1.1}],
  wash:['Coloured ink','washes of colour, pen lines that wind round the body',{draw:'smooth',edges:'smart',tones:3,soft:.3,texture:.4,contrast:.5,cast:1.05,corners:.7,shine:.5,saturation:1.1,shade:.3,paper:.35,hatch:1.2,outline:1.2,outerDark:1,ink:1,innerDark:.6}],
  ink:['Ink drawing','almost no colour, only lines',{draw:'smooth',edges:'smart',tones:3,soft:.3,texture:.4,contrast:1.2,saturation:.1,shade:.3,paper:.75,hatch:1.3,outline:1.2,outerDark:1,ink:1,innerDark:.6}],
  painting:['Painting','no line, broad brush strokes',{draw:'smooth',edges:'none',tones:7,soft:.7,texture:.6,contrast:1.2,brush:1,saturation:1.1,shade:1.5,corners:1.1}],
  prerender:['Prerender in points','like a solid model turned into small pictures',{size:144,edges:'none',tones:0,texture:1.1,contrast:1.2,cast:1.1,corners:1.3,shine:1.5,rim:.45}],
  model:['Prerender, smooth','the same solid model without points',{draw:'smooth',edges:'none',tones:0,texture:1.1,contrast:1.2,cast:1.1,corners:1.3,shine:1.5,rim:.45}]};
// Kinds of character: how people are built and what faces they have, whatever the way they are drawn.
const SHAPES={
  game:['Game figure','a head a little too big, so that a small figure keeps its face',{}],
  real:['Realistic','the proportions of measured people',{heads:7.5,eyeSize:1,relief:1.1}],
  hero:['Hero','tall, broad shoulders, a strong jaw, big hands',{heads:7.9,legs:1.04,broad:1.14,hipWide:.95,limbs:1.18,hands:1.1,feet:1.05,neck:1.1,jaw:1.1,relief:1.35,eyeSize:.9,browSize:1.25,noseSize:1.05}],
  slender:['Storybook','long and thin, a long neck, small features',{heads:7.7,legs:1.1,girth:.84,limbs:.76,neck:1.35,hands:1.1,feet:.95,jaw:.9,relief:.8,round:-.45,eyeSize:1.1,eyeTall:.95,iris:1.1,noseSize:1.15,mouthSize:.85,lines:.7}],
  bigEyes:['Big eyes','slim, long legs, large bright eyes, hardly a nose',{heads:6.2,legs:1.08,girth:.9,limbs:.84,hands:.9,feet:.9,neck:1.15,jaw:.92,relief:.3,round:-.45,eyeLow:.03,eyeSize:1.5,eyeTall:1.5,iris:2,noseSize:.35,mouthSize:.65,browSize:.7,lines:.25}],
  cartoon:['Cartoon','big head, big eyes, big hands, everyone a little more themselves',{heads:4,legs:.95,limbs:.86,hands:1.35,feet:1.35,differ:1.5,relief:.4,round:.45,eyeLow:.015,eyeSize:1.45,eyeTall:1.5,iris:1.7,noseSize:1.25,mouthSize:1.2,browSize:1.2,lines:.5}],
  simple:['Simple','dots for eyes, a smooth face, short and soft',{heads:3.7,legs:.92,limbs:.96,hands:1,feet:1.1,differ:.7,relief:.1,round:.7,eyeLow:.03,eyeKind:'dots',eyeSize:1.2,noseSize:.6,mouthSize:.8,browSize:.8,lines:0}],
  small:['Small and round','a very big head on a small body',{heads:3,legs:.89,limbs:1,hands:1.2,feet:1.3,neck:.6,relief:.25,round:.8,eyeLow:.045,eyeSize:1.4,eyeTall:1.5,iris:1.95,noseSize:.55,mouthSize:.8,lines:.2}],
  stout:['Stocky','short legs, a wide trunk, no neck, heavy hands',{heads:4.8,legs:.89,girth:1.2,broad:1.08,limbs:1.2,hands:1.35,feet:1.3,neck:.55,jaw:1.12,relief:1.2,round:.4,eyeSize:1.05,noseSize:1.4,browSize:1.4,mouthSize:1.1}],
  caricature:['Caricature','what sets a person apart is drawn far too strong',{heads:4.1,legs:.97,limbs:.84,hands:1.3,feet:1.25,neck:1.2,differ:2.4,relief:1.6,eyeSize:1.2,noseSize:1.75,mouthSize:1.35,browSize:1.35,lines:1.5}]};
const CHOICES={kind:['3d',['2d','3d']],look:['pixels',Object.keys(LOOKS)],shape:['game',Object.keys(SHAPES)],eyeKind:['drawn',['drawn','dots']],draw:['pixels',['pixels','smooth']],edges:['smart',Object.keys(EDGES)],directions:[8,[0,4,8,16]],frames:[8,[0,4,6,8,12]]}; // 0: turns freely, moves smoothly
const DEFAULTS={};for(const g of Object.values(STYLE))for(const k in g)DEFAULTS[k]=g[k][1];for(const k in CHOICES)DEFAULTS[k]=CHOICES[k][0];
// The style in use. A game has two that are set apart from each other, and each is drawn flat (2d) or as a solid with light (3d).
const TUNE={...DEFAULTS};
const VIEWS={portrait:'Portrait',figure:'Figure in the game'},PLAINLY={portrait:{directions:0,frames:0},figure:{}};
// A view follows one profile for how it is drawn and one kind of character for how people are built, each as strongly as is
// wished, and has beside them what is its own. Both lists are shared: the ready ones and those the user names.
const OWN_LOOKS={},OWN_SHAPES={},KINDS={look:{ready:LOOKS,mine:OWN_LOOKS,base:'pixels',groups:['picture','light','colour','strokes','edges','detail'],words:['draw','edges'],name:'profile',much:'much',file:'profiles'},shape:{ready:SHAPES,mine:OWN_SHAPES,base:'game',groups:['body','face'],words:['eyeKind'],name:'shape',much:'shapeMuch',file:'shapes'}};
const freshStyle=v=>({profile:v==='portrait'?'wash':'pixels',much:1,shape:v==='portrait'?'real':'game',shapeMuch:1,own:{...PLAINLY[v]}}),STYLES=Object.fromEntries(Object.keys(VIEWS).map(v=>[v,freshStyle(v)]));
const allOf=kind=>({...KINDS[kind].ready,...KINDS[kind].mine}),numbersOf=kind=>KINDS[kind].groups.flatMap(g=>Object.entries(STYLE[g]));
// The numbers of a profile or a kind of character: 0 is the plain one, 1 as it is meant, more goes too far on purpose. Motion stays as it was set.
function presetOf(kind,name,much=1){const to={...DEFAULTS,...allOf(kind)[name][2]},out={[kind]:name};for(const [k,[,d,a,b,s]] of numbersOf(kind))out[k]=+clamp(Math.round((d+(to[k]-d)*much)/s)*s,a,b).toFixed(4);for(const k of KINDS[kind].words)out[k]=much>=.5?to[k]:DEFAULTS[k];return out;}
const lookOf=(name,much)=>presetOf('look',name,much),shapeOf=(name,much)=>presetOf('shape',name,much);
const styleOf=v=>{const s=STYLES[v];return {...DEFAULTS,...lookOf(s.profile,s.much),...shapeOf(s.shape,s.shapeMuch),...s.own};};
// Takes the numbers of a style apart again: only what differs from what it follows is the view's own.
function keepStyle(v,tune,much=STYLES[v].much,shapeMuch=STYLES[v].shapeMuch){const base={...DEFAULTS,...lookOf(tune.look,much),...shapeOf(tune.shape,shapeMuch)};STYLES[v]={profile:tune.look,much,shape:tune.shape,shapeMuch,own:Object.fromEntries(Object.entries(tune).filter(([k,x])=>base[k]!==x))};}
// Names what is in use, as a profile or a kind of character for both views; motion, facing and 2d or 3d are no part of either.
function nameIt(kind,name,tune){KINDS[kind].mine[name]=[name,'your own',Object.fromEntries([...numbersOf(kind).map(([k])=>k),...KINDS[kind].words].filter(k=>tune[k]!==DEFAULTS[k]).map(k=>[k,tune[k]]))];}
// A measure of a person as the kind of character shows it: people are 1 on average; `more` is what the style adds for everybody.
const shown=(o,k,more=1)=>{const x=o[k]??1,[,a,b]=PEOPLE_RANGE[k];return clamp((x+(x-1)*(TUNE.differ-1))*more,a,b);};
// What passes: a feeling or a want, 0 to 100, and wounds; the names are the game's own.
const FEEL={anger:'Anger',fear:'Fear',sadness:'Sadness',shame:'Shame',anxiety:'Worry',tired:'Tired',cold:'Cold',hungry:'Hungry'},CALM={...Object.fromEntries(Object.keys(FEEL).map(k=>[k,0])),wounds:[]},WOUND_PARTS=['head','face','arm','body','leg'];
// What one person holds toward another: name, least, most.
const BOND={familiarity:['Knows them',0,100],liking:['Likes them',-100,100],trust:['Trusts them',-100,100],respect:['Respects them',-100,100],fear:['Fears them',0,100],hostility:['Hostile',0,100],resentment:['Holds a grudge',0,100]},STRANGER=Object.fromEntries(Object.keys(BOND).map(k=>[k,0]));
const PERSON=['build','shoulders','hips','age','gait','bearing','skill','brows','jawline','cheeks','chin','cut','hat','beard','outfit','over','weave','eyes','nose','mouth','scar','bandage','freckles','flush','carry','colors'];
// Reads settings from text; what is unknown or out of range is named and left out.
function readSettings(text,state,lists){const bad=[],from=JSON.parse(text),range={};for(const g of Object.values(STYLE))Object.assign(range,g);const obj=x=>x&&typeof x==='object'&&!Array.isArray(x)?x:{},num=(v,a,b)=>typeof v==='number'&&v>=a&&v<=b;
  const numbers=(src,at,only)=>{const to={};for(const [k,v] of Object.entries(obj(src))){if(only&&!only.includes(k))bad.push(at+'.'+k);else if(range[k]?num(v,range[k][2],range[k][3]):!(k in KINDS)&&CHOICES[k]&&CHOICES[k][1].includes(v))to[k]=v;else bad.push(at+'.'+k);}return to;};
  for(const kind in KINDS){const {ready,mine,file,words}=KINDS[kind];if(from[file]){for(const k in mine)delete mine[k];for(const [name,set] of Object.entries(obj(from[file])))if(name&&!(name in ready)&&name.length<=24)mine[name]=[name,'your own',numbers(set,file+'.'+name,[...numbersOf(kind).map(([k])=>k),...words])];else bad.push(file+'.'+name);}}
  for(const v in VIEWS)if(from[v]){const now={...freshStyle(v),...obj(from[v])},wrong=Object.values(KINDS).find(K=>!(now[K.name] in {...K.ready,...K.mine})||!num(now[K.much],0,1.5));if(wrong){bad.push(v+'.'+wrong.name);continue;}STYLES[v]={profile:now.profile,much:now.much,shape:now.shape,shapeMuch:now.shapeMuch,own:numbers(from[v].own,v+'.own')};}
  for(const v in VIEWS)for(const K of Object.values(KINDS))if(!(STYLES[v][K.name] in {...K.ready,...K.mine}))STYLES[v][K.name]=K.base;
  const person=(to,src,at)=>{for(const [k,v] of Object.entries(obj(src))){if(k==='colors'){for(const [n,c] of Object.entries(obj(v)))if(n in to.colors&&/^#[0-9a-f]{6}$/i.test(c))to.colors[n]=c;else bad.push(at+'.colors.'+n);}
    else if(PERSON.includes(k)&&(lists[k]?lists[k].includes(v):typeof v===typeof to[k]&&(typeof v!=='number'||PEOPLE_RANGE[k]&&num(v,PEOPLE_RANGE[k][1],PEOPLE_RANGE[k][2]))))to[k]=v;else bad.push(at+'.'+k);}};
  const feel=(to,src,at)=>{for(const [k,v] of Object.entries(obj(src))){if(k==='wounds'&&Array.isArray(v)&&v.every(w=>w&&WOUND_PARTS.includes(w.part)&&typeof w.right==='boolean'&&[1,2,3].includes(w.depth)))to.wounds=v.map(({part,right,depth})=>({part,right,depth}));else if(k in FEEL&&num(v,0,100))to[k]=v;else bad.push(at+'.'+k);}};
  const bond=(to,src,at)=>{for(const [k,v] of Object.entries(obj(src)))if(k in BOND&&num(v,BOND[k][1],BOND[k][2]))to[k]=v;else bad.push(at+'.'+k);};
  person(state,from.person,'person');feel(state.feel,from.feel,'feel');if(from.other===null)state.other=null;else if(from.other){state.other=state.other||{...PLAIN,colors:{...PLAIN.colors},feel:{...CALM,wounds:[]}};person(state.other,from.other.person,'other.person');feel(state.other.feel,from.other.feel,'other.feel');}
  bond(state.bond,from.bond,'bond');bond(state.back,from.back,'back');return bad;}
const PEOPLE_RANGE={build:['Build',.75,1.5,.01],shoulders:['Shoulders',.85,1.2,.01],hips:['Hips',.85,1.25,.01],age:['Age',3,85,1],gait:['Own way of moving',0,999,1],skill:['Skill at work',0,100,1],jawline:['Jaw',.8,1.2,.01],cheeks:['Cheekbones',0,2,.05],chin:['Chin',.3,1.8,.05],brows:['Brows',.5,1.8,.05]};
const writeSettings=s=>{const person=p=>Object.fromEntries(PERSON.map(k=>[k,p[k]]));return JSON.stringify({...Object.fromEntries(Object.values(KINDS).map(K=>[K.file,Object.fromEntries(Object.entries(K.mine).map(([k,l])=>[k,l[2]]))])),...STYLES,person:person(s),feel:s.feel,other:s.other?{person:person(s.other),feel:s.other.feel}:null,bond:s.bond,back:s.back},null,2);};
