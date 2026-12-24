// The painter: its small functions on a few thousand inputs each, and the yard painted in every look, with someone walking
// in it and wind in its leaves. What lies before the painter is compared by fixtures-scene.mjs.
//   node fixtures-paint.mjs OUT [--small] [small] [looks]      (no names: both; --small: each look once)
// Compare with `cargo run -p solid --example compare_paint -- SCENE OUT`, SCENE the folder fixtures-scene.mjs wrote.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv,small=rest.includes('--small'),names=rest.filter(a=>a!=='--small');if(!OUT){console.error('usage: node fixtures-paint.mjs OUT [small] [looks]');process.exit(2);}
run(String.raw`
const SMALL=${small};
const dir=path.join(OUT,'paint');fs.mkdirSync(dir,{recursive:true});
const save=(name,x)=>fs.writeFileSync(path.join(dir,name+'.json'),JSON.stringify(x)),styled=x=>({...WORLD_PLAIN,...x});

if(wants('small')){const N=3000,small={};
  // styles for the functions that read one, each with its share of the inputs
  const STYLES_IN=[{},{tones:0},{tones:0,dither:.7},{tones:5,soft:.4,dither:.3},{tones:3,soft:1},{brush:1},{brush:.35,tones:4},{hatch:1,hatchGap:1},{hatchGap:.5},{hatchGap:1.4},{hatchGap:1.5},{hatchGap:2.3},{hatchGap:3}].map(styled);small.styles=STYLES_IN;
  // rows of [style, inputs..., answer]
  const rows=(name,seed,make)=>{small[name]=Array.from({length:N},(_,i)=>{const s=i%STYLES_IN.length,r=drawing(seed+i*.37);return using(STYLES_IN[s],()=>[s,...make(r,i)]);});};
  const KIND=['cloth','hair','skin','metal','wood','glass'];
  rows('banded',1,r=>{const l=r()*1.4-.05,x=r()*200|0,y=r()*200|0;return [l,x,y,banded(l,x,y)];});
  rows('marked',2,r=>{const l=r()*1.3,x=(r()-.5)*400,y=(r()-.5)*400,px=r()*.03;return [l,x,y,px,marked(l,x,y,px)];});
  rows('strokes',3,(r,i)=>{const person=i%3===0,kind=KIND[r()*6|0],u=person?(r()-.5)*360:(r()-.5)*12,v=person?r():(r()-.5)*6,dark=r()*1.1,mpp=i%7?.002+r()*.05:.0044/(1+(i%5));return [u,v,person,kind,dark,mpp,strokes(u,v,person,kind,dark,mpp)];});
  // a figure of two parts with a place of nothing in it, for the lines that wind round a limb
  const w=60,h=40;pb=new Uint8Array(w*h);zb=new Float32Array(w*h);ub=new Float32Array(w*h*2);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const i=y*w+x;pb[i]=x+y*.4>38?2:1;zb[i]=Math.hypot(x-20,y-12)<5?-9:.2;ub[i*2]=Math.asin(clamp((x-30)/31,-1,1))/RAD*(pb[i]===2?.7:1);ub[i*2+1]=y/h*.9+x*.002*pb[i];}
  const b=bin(path.join(dir,'small.bin'));small.figure={w,h,part:b.put('part',pb),z:b.put('z',zb),uv:b.put('uv',ub)};
  rows('hatched',4,r=>{const i=r()*w*h|0,dark=r()*1.2,px=.004+r()*.02,kind=KIND[r()*4|0];return [i,dark,px,kind,hatched(i,w,h,dark,px,kind)];});
  b.done();
  // materials by their light: [shade, colour, kind, light, ramp, tone kept]
  const out=[0,0,0];small.ramp=Array.from({length:N},(_,i)=>{const r=drawing(5+i*.37),shade=[1,0,.3,1.8][i%4],kind=KIND[r()*6|0],c=[r()*255,r()*255,r()*255].map(Math.round),l=r()*1.5-.1;return using(styled({shade}),()=>[shade,c,kind,l,ramp({c,kind},l),toneAt({c,kind},l,out).slice()]);});
  // [where to, hour, weather, x, y, colour]
  small.sky=Array.from({length:N},(_,i)=>{const r=drawing(6+i*.37),dir=unit([r()*2-1,r()*1.2-.2,r()*2-1]),hour=i%2?20+r()*8:r()*24,weather=Object.keys(WEATHER)[i%4],x=r()*400|0,y=r()*300|0,c=[0,0,0];skyInto(c,dir,lightOf({hour,weather}),x,y);return [dir,hour,weather,x,y,c];});
  // stars are few: every point of a piece of the night
  small.stars={dir:unit([.3,.8,-.4]),hour:23,weather:'clear',w:120,h:90,of:Array.from({length:120*90},(_,i)=>{const c=[0,0,0];skyInto(c,small.stars?.dir??unit([.3,.8,-.4]),lightOf({hour:23,weather:'clear'}),i%120,i/120|0);return c;})};
  // what is drawn on the page, as a list
  small.falling=[];for(const season of['winter','summer'])for(const hour of[3,12,19.6])for(const [W,H,clock,wind] of[[320,200,0,.4],[301,177,12.34,.9],[640,360,777.7,0]])for(const weather of['rain','clear']){const said=[],g={save(){},restore(){},beginPath(){},stroke(){},moveTo(x,y){said.push(x,y);},lineTo(x,y){said.push(x,y);},fillRect(x,y,s){said.push(x,y,s);}};
    falling(g,W,H,{weather,hour},season,clock,wind);small.falling.push({W,H,weather,hour,winter:season==='winter',clock,wind,colour:g.fillStyle?rgb(g.fillStyle):null,much:g.globalAlpha??null,said});}
  save('small',small);console.log('small functions,',N,'inputs each');}

if(wants('looks')){const W=160,H=100,F=yardWorld(),kw=new Kit();walker(kw);const ks=new Kit();spark(ks);
  // camera, hour, weather, where the walker stands
  const PLACES={above:['flat',14,'clear',[-.4,1.1]],low:['low',9.5,'clear',[1.9,.9]],room:['room',20.5,'clear',[-1.2,.2]],day:['room',13,'clear',[-.3,.5]],close:['close',7,'cloudy',[1.1,-1.3]],far:['far',21.5,'rain',[1.9,.9]]};
  const MORE={outer:{edges:'outer',outline:2.4,ink:.8},'smooth outer':{draw:'smooth',edges:'outer',outline:.7,inner:.5},mixed:{edges:'mixed',innerDark:.5,inner:.7},'smooth smart':{draw:'smooth',step:.01},'one point':{samples:1,outline:1},'one smooth point':{samples:1,draw:'smooth',outline:2},'four points':{samples:4,dither:.6,soft:.5},
    'all in light':{inTones:1,fill:.4,contrast:1.6,rim:.8,shine:2,texture:1.7},facets:{facets:.6,wobble:.7},'no corners':{corners:0,cast:0},'deep corners':{corners:1.5,cast:1.5,blur:3},'pen on points':{hatch:1.6,hatchHue:1,paper:1},'fine and soft':{draw:'fine',samples:2,blur:1.6,edges:'all'},'large points':{lines:40,samples:3}};
  const looks={};for(const k in WORLD_LOOKS)looks['look '+k]=worldLook(k);for(const k in MORE)looks[k]=styled(MORE[k]);
  const cases=[],b=bin(path.join(dir,'looks.bin')),places=Object.keys(PLACES);let n=0;
  for(const name in looks)for(let i=0;i<(SMALL?1:name.startsWith('look')?3:2);i++){const place=places[(n+i*(i===2?1:2)+(i===2?2:0))%places.length],[cam,hour,weather,[x,z]]=PLACES[place],style=looks[name],standOut=[0,.35,1][(n+i)%3],camera=YARD_CAMERAS[cam],inside=!!camera.eye,hide=cam==='room'?['roof']:[];
      const V=new View(W,H),A=V.still,B=V.live,at='c'+cases.length+'.',keep=(k,a)=>b.put(at+k,a.slice());V.styled({still:style,live:style,standOut,palettes:[null,null]});V.setWorld(F,{hour,weather},{hide,inside});V.look(camera);V.draw(null);
      // colours as light gives them: the finish is compared elsewhere
      for(const L of[A,B]){L.finish=null;L.develop(L.base);L.out.set(L.base);}
      const c={name:name+', '+place,camera,hour,weather,inside,hide,standOut,style,wind:.9,clock:1.3+n,stand:[x,z],turn:35+n*40,scale:1,still:keep('still',A.raw),live:keep('live',B.raw)};
      V.wind=c.wind;V.drawLive(null,c.clock);c.sway=keep('sway',A.out);
      V.drawLive(new World().take(kw,{at:[x,0,z],turn:c.turn,scale:1,thing:0}).take(ks,{at:[x+.35,.8,z+.1],quiet:true,thing:1,part:'flame'}),c.clock);c.stillOut=keep('stillOut',A.out);c.liveOut=keep('liveOut',B.out);cases.push(c);
      if(i+1===(SMALL?1:name.startsWith('look')?3:2))n++;}
  b.done();save('looks',cases);console.log('looks',cases.length,'cases');}
`,OUT,names);
