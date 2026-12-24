// Fixtures of the finish, the palettes, the styles and the looks.
//   node fixtures-finish.mjs OUT [--small] [styles] [finish] [palettes]      (no names: all of them; --small: four pictures, fewer palettes)
// Compare with `cargo run -p solid --example compare_finish -- OUT`.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv,small=rest.includes('--small'),names=rest.filter(a=>a!=='--small');if(!OUT){console.error('usage: node fixtures-finish.mjs OUT [styles] [finish] [palettes]');process.exit(2);}
run(String.raw`
const SMALL=${small};
const save=(name,x)=>fs.writeFileSync(path.join(OUT,name+'.json'),JSON.stringify(x)),copy=x=>structuredClone(x),IDS=Object.keys(RENDERERS);

if(wants('styles')){const cases=[];
  // a styling as plain data -> what the four renderers get, and the styling afterwards: a palette asked for the first time is kept
  const right=(name,s)=>{const given=copy(s);setStyling(s);const wrong=wrongStyling(STYLING),styles=Object.fromEntries(IDS.map(id=>[id,styleFor(id)])),palettes=Object.fromEntries(IDS.map(id=>[id,copy(paletteFor(id))]));cases.push({name,given,wrong,styles,palettes,after:copy(STYLING)});};
  const of=change=>{const s=freshStyling();change(s);return s;};
  right('start',WORLD_START);
  for(const look in WORLD_LOOKS)for(const id of IDS)for(const much of[1,.3,.5,1.35,0])right(look+' for '+id+' x'+much,of(s=>{s.renderers[id]={...freshRenderer(look),much};}));
  right('live follows room',of(s=>{s.renderers['above.live']={from:'room.still',profile:'comic',much:1,own:{lines:480,edges:'all'}};}));
  right('a chain',of(s=>{const R=s.renderers;R['above.still'].profile='ink';R['above.still'].own={bloom:.4};R['above.live'].own={bloom:.6,tones:5};R['room.still'].from='above.live';R['room.still'].own={noise:.2,draw:'fine'};R['room.live'].from='room.still';}));
  right('a ring',of(s=>{const R=s.renderers;R['above.still'].from='room.live';R['room.live'].from='above.live';R['above.still'].profile='comic';R['room.live'].own={hatch:1.1};}));
  right('follows itself',of(s=>{s.renderers['room.still'].from='room.still';}));
  right('a palette for each view',of(s=>{s.palette.scope='view';s.palette.of.room={use:'evening',count:48,mixing:.8,own:[]};}));
  right('a palette for each renderer',of(s=>{s.palette.scope='renderer';s.palette.of.room={use:'winter',count:64,mixing:.1,own:[]};s.palette.of['above.live']={use:'own',count:64,mixing:0,own:['#A05030','#203040','#f0e0d0']};}));
  right('no palette yet',of(s=>{s.palette={scope:'renderer',of:{}};}));
  right('four to three',of(s=>{s.frame='4:3';s.standOut={above:0,room:1};}));
  // set one number after the other, as a control does: [renderer, key, value]
  const moves=[['above.still','lines',240],['above.live','lines',240],['above.live','lines',200],['above.live','draw','smooth'],['above.still','draw','smooth'],['above.live','draw','smooth'],['room.live','lines',360],['room.live','ink',.45],['room.live','edges','none'],['room.live','edges','smart'],['room.still','bloom',.8],['room.still','bloom',.85]];
  setStyling(freshStyling());const steps=moves.map(m=>{setStyle(...m);return {move:m,after:copy(STYLING.renderers)};});
  // what is wrong with a file
  const all=s=>s.palette.of.all,bad=[null,3,'text',[],{},...[
    s=>{delete s.renderers['room.live'];},s=>{s.renderers['room.live']=null;},s=>{s.renderers['above.still'].profile='shiny';},s=>{delete s.renderers['above.still'].profile;},s=>{s.renderers['above.live'].from='below';},s=>{s.renderers['above.live'].from=3;},s=>{delete s.renderers['above.live'].from;},s=>{s.renderers['room.still'].much=1.6;},s=>{s.renderers['room.still'].much=-.1;},s=>{delete s.renderers['room.still'].much;},s=>{s.renderers['room.still'].much='1';},
    s=>{s.renderers['room.live'].own={lines:1081};},s=>{s.renderers['room.live'].own={outerDark:.1};},s=>{s.renderers['room.live'].own={hatchGap:'wide'};},s=>{s.renderers['room.live'].own={heads:5};},s=>{s.renderers['room.live'].own={draw:'oil'};},s=>{s.renderers['room.live'].own={edges:3};},s=>{delete s.renderers['room.live'].own;},s=>{s.renderers.cellar=freshRenderer('old');},
    s=>{delete s.standOut;},s=>{s.standOut.above=2;},s=>{delete s.standOut.room;},s=>{delete s.palette;},s=>{s.palette.scope='one';},s=>{s.palette.of.cellar=freshPalette();},s=>{delete s.palette.of;},s=>{s.palette.of.all=null;},s=>{all(s).use='mud';},s=>{delete all(s).use;},s=>{all(s).count=1;},s=>{all(s).count=257;},s=>{all(s).mixing=1.01;},s=>{all(s).own='#a05030';},s=>{all(s).own=['#a0503'];},s=>{all(s).own=['a05030'];},s=>{all(s).own=[7];},s=>{all(s).use='own';},s=>{all(s).use='own';all(s).own=['#a05030'];},s=>{all(s).own=Array(257).fill('#a05030');},
    s=>{s.frame='16:9';},s=>{delete s.frame;}].map(of)].map(given=>({given:copy(given),wrong:wrongStyling(given)}));
  save('styles',{cases,steps,bad,plain:WORLD_PLAIN,start:WORLD_START,looks:WORLD_LOOKS,table:WORLD_STYLE,choices:WORLD_CHOICES,renderers:RENDERERS,views:WORLD_VIEWS,layers:LAYERS,scopes:PALETTE_SCOPES,ready:PALETTES});console.log('styles',cases.length,'stylings,',steps.length,'steps,',bad.length,'wrong ones');}

// ---- pictures as light gives them: colour and opacity in 32 bits, 254 where skin is
const PICS={
  slopes:[160,100,(x,y,u,v)=>[255*u,255*v,255*(1-u)*v]],
  blocks:[160,100,(x,y)=>{const n=(x>>4)+(y/12|0)*11;return [hash(n*3.1)*255,hash(n*5.3+1)*255,hash(n*7.7+2)*255];}],
  earth:[160,100,(x,y)=>{const a=noise(x*.06,y*.08),b=noise(x*.31+9,y*.27);return [60+a*120+b*30,45+a*95+b*28,30+a*60+b*22];}],
  lamps:[160,100,(x,y)=>{let l=0;for(const [a,b,r] of[[30,30,5],[110,22,3],[80,75,8]])l+=Math.exp(-((x-a)**2+(y-b)**2)/(r*r));const n=noise(x*.2,y*.2)*18;return [12+n+l*290,10+n*.9+l*215,18+n+l*110];}],
  snow:[160,100,(x,y,u,v)=>{const n=noise(x*.05,y*.09)*24;return v<.35?[120+n,140+n,175+n]:[214+n,222+n,232+n*.8];}],
  night:[160,100,(x,y)=>{const n=noise(x*.12,y*.15);return [n*14,n*16+1,n*30+3];}],
  holes:[160,100,(x,y)=>{const n=noise(x*.09+3,y*.09);return [n*340,n*300,n*255,n>.62||hash(x*7+y*131)>.97?0:255];}],
  face:[160,100,(x,y)=>{const d=Math.hypot(x-80,(y-48)*1.1),n=noise(x*.3,y*.3)*14;return d<30?[217*(1.1-d/70)+n,162*(1.1-d/64)+n,124*(1.05-d/60)+n,254]:[70+n,96+n,58+n];}],
  greys:[160,100,(x,y,u,v)=>{const g=Math.floor(u*20)*13+(y%25);return [g,g,g];}],
  wheel:[160,100,(x,y,u,v)=>{const a=u*TAU,k=.25+.75*v;return [127+127*Math.cos(a),127+127*Math.cos(a-2.1),127+127*Math.cos(a+2.1)].map(c=>c*k+255*(1-k)*.4);}],
  grit:[160,100,(x,y)=>{const n=x+y*160;return [hash(n*1.3)*255,hash(n*2.7+4)*255,hash(n*4.9+8)*255];}],
  flat:[160,100,()=>[176.4,140.2,99.7]],
  town:[320,200,(x,y,u,v)=>{const n=noise(x*.11,y*.13)*26,c=(x>>5)+(y/40|0)*7,w=hash(c*2.9);if(v>.72)return [118+n,104+n,82+n];if(w>.8&&(x&31)>8&&(x&31)<20&&y%40>10&&y%40<24)return [252,208+n,118+n];if(w<.12)return [200+n,150+n,115+n,254];return w<.45?[150*w+60+n,82+n,56+n]:[188+n-w*50,172+n-w*46,140+n-w*40];}],
  walkers:[107,67,(x,y)=>{const n=noise(x*.2,y*.2)*20,i=x/21|0,d=Math.abs(x%21-10);if(d>6||y<14)return [0,0,0,0];return y<26?[214+n,158+n,120+n,254]:[hash(i*3.3)*200+n,hash(i*5.1)*170+n,hash(i*9.7)*190+n];}]};
const drawn={};const picture=name=>{if(drawn[name])return drawn[name];const [W,H,f]=PICS[name],col=new Float32Array(W*H*4);for(let y=0;y<H;y++)for(let x=0;x<W;x++){const c=f(x,y,x/(W-1),y/(H-1));col.set([c[0],c[1],c[2],c[3]??255],(y*W+x)*4);}return drawn[name]={W,H,col};};
// a layer of the mock-up with nothing but its picture, its finish and its palette
const layer=(p,finish=null,palette=null)=>Object.assign(Object.create(Layer.prototype),{W:p.W,H:p.H,col:p.col,finish,palette});
const developed=L=>{const D=new Uint8ClampedArray(L.W*L.H*4);L.develop(D);return D;};
const styled=x=>({...WORLD_PLAIN,...x});
const written=b=>Object.fromEntries(Object.keys(PICS).map(n=>{const p=picture(n);return [n,{w:p.W,h:p.H,col:b.put('pic.'+n,p.col)}];}));
const readyLook=k=>styled(WORLD_LOOKS[k][2]);

if(wants('finish')){const b=bin(path.join(OUT,'finish.bin')),pics=written(b),cases=[];
  // [name, what differs from the plain style, where the layer lies]. live: light from the picture 'lamps' or 'town' falls on it, as View.colours hands it over
  const SETS=[['plain',{}],...[['bloom',.4,1.6],['vignette',.35,1],['deep',.4,1],['warmth',.5,1],['noise',.15,1],['saturation',.4,1.7]].flatMap(([k,a,c])=>[[k+' '+a,{[k]:a}],[k+' '+c,{[k]:c}]]),['fine',{draw:'fine'}],['smooth',{draw:'smooth',bloom:.8}],
    ['old',readyLook('old')],['console',readyLook('console')],['all strong',{draw:'fine',bloom:2,vignette:1,deep:1,warmth:1,noise:1,saturation:2}],['colourless',{saturation:0,deep:.7,noise:.3}],['warm dusk',{bloom:.6,warmth:.8,vignette:.5,saturation:1.2}],['fine grain',{draw:'fine',noise:.45,deep:.25}],
    ['a part',{bloom:.7,vignette:.8,noise:.6,warmth:.3},{offX:300,offY:210,fullW:1200,fullH:800}],['half weight',{vignette:.9,deep:.8,warmth:.7,noise:.2},{weight:.5}],['no weight',{vignette:.9,deep:.8,warmth:.7},{weight:0}]];
  const add=(pic,name,x,opts={},live=null)=>{const p=picture(pic),style=styled(x);let glow=null;if(live){const A=picture(live.from),f=finishOf(styled(live.style),A.col,A.W,A.H,{}),s=live.standOut;glow=f.glow&&s<.95?{map:f.glow.map((v,i)=>v*.45*(1-s)),W:A.W,H:A.H}:null;}
    const f=finishOf(style,p.col,p.W,p.H,{...opts,glow});cases.push({name:pic+', '+name,pic,style,weight:opts.weight??1,off:[opts.offX||0,opts.offY||0],full:[opts.fullW||p.W,opts.fullH||p.H],live,out:b.put('out.'+cases.length,developed(layer(p,f)))});};
  for(const pic of SMALL?['town','face','lamps','holes']:Object.keys(PICS))for(const [name,x,opts] of SETS)add(pic,name,x,opts);
  for(const pic of['walkers','face','night','town'])for(const from of['lamps','town','night'])for(const standOut of[0,.5,.95])add(pic,'light of '+from+', stands out '+standOut,{vignette:.5,deep:.3,warmth:.4,bloom:.5},{weight:1-standOut},{from,style:{bloom:1.1},standOut});
  b.done();save('finish',{pics,cases});console.log('finish',Object.keys(pics).length,'pictures,',cases.length,'cases');}

if(wants('palettes')){const b=bin(path.join(OUT,'palettes.bin')),pics=written(b),cases=[],seen={},keepSkin=c=>c.map((v,i)=>i%4===3&&v===SKIN?255:v);
  // what a palette can be made from: pictures after their finish, and skins
  const see=(name,list,style,skins)=>{const layers=list.map(n=>{const p=picture(n);return layer(p,finishOf(styled(style),p.col,p.W,p.H,{}));}),pictures=seenIn(layers,null).pictures;seen[name]={pictures:pictures.map((p,i)=>b.put('seen.'+name+'.'+i,p)),skins};return {pictures,skins};};
  const SKINS=[[217,162,124],[176,118,84],[120,76,54],[240,200,170]],SEEN={earth:see('earth',['earth'],{},[]),face:see('face',['face','blocks'],{warmth:.4},SKINS),town:see('town',['town','walkers'],{bloom:.8,saturation:1.2},SKINS.slice(0,1)),wheel:see('wheel',['wheel','lamps','night'],{},SKINS),grit:see('grit',['grit'],{},[]),flat:see('flat',['flat'],{},[]),nothing:{pictures:[],skins:[]}};seen.nothing={pictures:[],skins:[]};
  let asked=0;const add=(name,set,from,over,style={})=>{if(SMALL&&asked++%5&&name!=='none')return;const P=makePalette(set,SEEN[from]||{});const c={name,set,seen:from||'nothing',style:styled(style),none:!P,pictures:[]};if(P){c.colours=P.colours.flat();c.skin=P.skin;c.strip=paletteStrip(P);
      // in this order, one after the other: a table that is half full must answer the same
      for(const pic of over)for(const skin of[true,false]){const p=picture(pic),q=skin?p:{...p,col:keepSkin(p.col)};c.pictures.push({pic,skin,out:b.put('out.'+cases.length+'.'+c.pictures.length,developed(layer(q,finishOf(c.style,p.col,p.W,p.H,{}),P)))});}}cases.push(c);};
  const own=n=>Array.from({length:n},(_,i)=>'#'+[1.7,2.9,4.3].map((k,j)=>Math.floor(hash(i*k+j)*256).toString(16).padStart(2,'0')).join(''));
  for(const use in PALETTES)for(const mixing of[0,.5,1])add(use+', mixing '+mixing,{use,count:64,mixing,own:[]},'',['face','slopes','grit','town']);
  add('none',{use:'none',count:64,mixing:.5,own:[]},'',[]);add('one own colour',{use:'own',count:64,mixing:.5,own:['#a05030']},'',[]);
  for(const [name,list] of[['two',['#102030','#f0e0c0']],['skin of three',['#5a3429','#bf8664','#e6bf9d','#203050','#406020','#F0F0F8']],['twice the same',['#808080','#808080','#203040','#c0a080']],['one hue',['#102008','#2a5018','#5c9038','#a8d878']],['forty',own(40)],['all',own(256)]])for(const mixing of[0,.35,1])add('own '+name+', mixing '+mixing,{use:'own',count:64,mixing,own:list},'',['face','wheel']);
  for(const from in SEEN)for(const count of[2,3,6,8,12,16,24,32,64,128,256])add('made of '+from+', '+count,{use:'scene',count,mixing:count%3/2,own:[]},from,['face','town']);
  for(const look in WORLD_LOOKS)add('look '+look,{use:'scene',count:256,mixing:.5,own:[]},'town',['town','walkers'],WORLD_LOOKS[look][2]);
  b.done();save('palettes',{pics,seen,cases});console.log('palettes',cases.length,'cases,',cases.reduce((n,c)=>n+c.pictures.length,0),'pictures');}
`,OUT,names);
