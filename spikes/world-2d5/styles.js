'use strict';
// ---------------------------------------------------------------- styles: two views, and in each a renderer for what stands still and one for what lives
// Still: walls, ground, roofs, trees and all that nobody can use; painted once for a camera. Live: people and what can be used.
// Each of the four has a style of its own, or follows another one and says only what differs. Plain data, so that a file or a game can keep it.
const WORLD_VIEWS={above:'From above',room:'In a room'},LAYERS={still:'Background',live:'Live'};
const RENDERERS={'above.still':'From above, background','above.live':'From above, live','room.still':'Room, background','room.live':'Room, live'};
const pickOf=(g,...keys)=>Object.fromEntries(keys.map(k=>[k,STYLE[g][k]]));
// The numbers of a style: [name, plain value, least, most, step, only for one layer?]
const WORLD_STYLE={
  picture:{lines:['Lines of the picture',0,0,1080,20],samples:['Finer points in each',2,1,4,1],facets:['Flat facets',0,0,1,.05,'live'],wobble:['Corners jump from point to point',0,0,1,.05,'live']}, // 0 lines: as many as the screen has
  light:{...pickOf('light','contrast','cast'),blur:['Soft edges of shadows',.3,0,3,.05],fill:['Light in the shade',1,0,2,.05],inTones:['Light chooses the tone',0,0,1,.05],...pickOf('light','corners','shine','rim')},
  colour:{tones:STYLE.picture.tones,...pickOf('colour','soft','saturation','shade','paper'),texture:STYLE.detail.texture,strands:[...STYLE.detail.strands,'live'],folds:[...STYLE.detail.folds,'live']},
  strokes:{...STYLE.strokes},
  edges:pickOf('edges','outline','outerDark','inner','innerDark','step','ink'),
  finish:{bloom:['Light that spills over',0,0,2,.05,'still'],vignette:['Dark towards the border',0,0,1,.05],deep:['Deep darks',0,0,1,.05],warmth:['Warm lights, cold darks',0,0,1,.05],noise:['Grain of the picture',0,0,1,.05]}};
const WORLD_CHOICES={draw:['pixels',{pixels:'Points',smooth:'Smooth',fine:'Made fine, then small'}],edges:['smart',EDGES]};
const WORLD_NUMBERS=Object.assign({},...Object.values(WORLD_STYLE)),WORLD_PLAIN={...Object.fromEntries(Object.entries(WORLD_NUMBERS).map(([k,r])=>[k,r[1]])),draw:'pixels',edges:'smart'};
const forLayer=(k,layer)=>!WORLD_NUMBERS[k][5]||WORLD_NUMBERS[k][5]===layer;
// ---- palettes: what colours there are at all. use: 'none', 'scene' (made from what is seen), 'own' or a name of PALETTES (palette.js)
const freshPalette=()=>({use:'none',count:64,mixing:.5,own:[]});
const PALETTE_SCOPES={all:'One for everything',view:'One for each view',renderer:'One for each renderer'};
// ---- all that can be set
const STYLING={renderers:{},standOut:{above:0,room:0},palette:{scope:'all',of:{}},frame:'whole'}; // frame: 'whole' or '4:3'
const freshRenderer=profile=>({from:null,profile,much:1,own:{}});
// The numbers a profile gives. much: 0 the plain style, 1 as it is meant, up to 1.5 stronger.
function worldLook(name,much=1){const to={...WORLD_PLAIN,...WORLD_LOOKS[name][2]},out={};for(const [k,[,d,a,b,s]] of Object.entries(WORLD_NUMBERS))out[k]=k==='lines'?to[k]:+clamp(Math.round((d+(to[k]-d)*much)/s)*s,a,b).toFixed(4);for(const k in WORLD_CHOICES)out[k]=much>=.5?to[k]:WORLD_PLAIN[k];return out;}
// Whom a renderer follows, itself last; a ring is cut.
function followed(id){const out=[id];for(let at=STYLING.renderers[id]?.from;at&&!out.includes(at);at=STYLING.renderers[at]?.from)out.unshift(at);return out;}
// All numbers of one of the four renderers.
function styleFor(id){const chain=followed(id),R=STYLING.renderers[chain[0]],out=worldLook(R.profile,R.much);for(const k of chain)Object.assign(out,STYLING.renderers[k].own);return out;}
// Sets one number of a renderer: kept only when it differs from what it follows.
function setStyle(id,k,v){const R=STYLING.renderers[id],own=R.own;delete own[k];if(styleFor(id)[k]!==v)own[k]=v;}
const paletteKey=id=>({all:'all',view:id.split('.')[0],renderer:id})[STYLING.palette.scope];
// The palette of a renderer. A scope used for the first time starts from what was in use.
function paletteFor(id){const P=STYLING.palette.of,k=paletteKey(id);return P[k]||(P[k]=structuredClone(P[k.split('.')[0]]||P.all||freshPalette()));}
// The style at work: everything that draws reads TUNE, so a renderer puts its own there for as long as it works.
function using(style,fn){const was={...TUNE};Object.assign(TUNE,style);try{return fn();}finally{for(const k in TUNE)if(!(k in was))delete TUNE[k];Object.assign(TUNE,was);}}
const freshStyling=()=>structuredClone(WORLD_START);
function setStyling(s){for(const k in STYLING)STYLING[k]=structuredClone(s[k]);}
// Reads a styling from plain data; gives the first thing that is wrong, in plain words, or nothing. Nothing is changed.
function wrongStyling(s){if(!s||typeof s!=='object')return 'styling must be an object';const R=s.renderers||{};
  for(const id in RENDERERS){const r=R[id];if(!r)return `styling.renderers needs "${id}"`;if(!(r.profile in WORLD_LOOKS))return `${id} has an unknown profile "${r.profile}"`;if(r.from!=null&&!(r.from in RENDERERS))return `${id} follows an unknown renderer "${r.from}"`;if(!(r.much>=0&&r.much<=1.5))return `${id}.much must be between 0 and 1.5`;
    for(const [k,v] of Object.entries(r.own||{})){const n=WORLD_NUMBERS[k];if(n){if(!(v>=n[2]&&v<=n[3]))return `${id}.own.${k} must be between ${n[2]} and ${n[3]}`;}else if(!(v in(WORLD_CHOICES[k]?.[1]||{})))return `${id}.own.${k} is not known or has a wrong value`;}}
  for(const id in R)if(!(id in RENDERERS))return `there is no renderer "${id}"`;for(const v in WORLD_VIEWS)if(!(s.standOut?.[v]>=0&&s.standOut[v]<=1))return `styling.standOut.${v} must be between 0 and 1`;
  if(!(s.palette?.scope in PALETTE_SCOPES))return 'styling.palette.scope is not known';for(const [k,p] of Object.entries(s.palette.of||{})){if(!['all',...Object.keys(WORLD_VIEWS),...Object.keys(RENDERERS)].includes(k))return `there is no palette place "${k}"`;if(!['none','scene','own'].includes(p?.use)&&!(p?.use in PALETTES))return `palette ${k} uses an unknown name "${p?.use}"`;if(!(p.count>=2&&p.count<=256))return `palette ${k}: count must be between 2 and 256`;if(!(p.mixing>=0&&p.mixing<=1))return `palette ${k}: mixing must be between 0 and 1`;if(!Array.isArray(p.own)||p.own.length>256||p.own.some(c=>!/^#[0-9a-f]{6}$/i.test(c))||p.use==='own'&&p.own.length<2)return `palette ${k}: own must be a list of 2 to 256 colours like "#a05030"`;}
  if(!['whole','4:3'].includes(s.frame))return 'styling.frame must be "whole" or "4:3"';return '';}
