'use strict';
// ---------------------------------------------------------------- ready styles for the renderers of the world, and what the page starts with
// [name, what it is like, the numbers that differ from the plain ones]. Any of them can be used for a background and for what lives.
const WORLD_LOOKS={
  pixels:['Pixel art','clear points, few tones, a dark line round everything',{lines:360,samples:3,tones:7,soft:.25,dither:.3,inTones:1,contrast:1,texture:.7,innerDark:.3}],
  console:['Old console','large points, few tones, chequered shade',{lines:200,samples:3,tones:4,soft:.2,dither:.9,inTones:1,contrast:1,ink:.6,innerDark:.45,texture:.35,saturation:1.3,corners:.4,strands:.7}],
  puppet:['Bright toy','large points, cheerful colours',{lines:220,samples:3,tones:4,soft:.45,inTones:1,contrast:.8,fill:1.5,cast:.35,saturation:1.5,shade:1.4,texture:.1,ink:.15,innerDark:.15,folds:.5,corners:.3,shine:1.6}],
  old:['Old prerender','a room modelled finely, then made small: soft shadows, spilling light, deep but readable corners',{draw:'fine',lines:240,samples:3,edges:'none',tones:0,contrast:1.25,texture:1,cast:1.4,blur:1.2,corners:1.1,shine:1.5,fill:1.2,saturation:.9,bloom:.8,vignette:.35,deep:.4,warmth:.5,noise:.15}],
  facets:['Few facets','a live solid of flat facets in large points',{lines:300,samples:2,edges:'none',tones:0,contrast:1.5,inTones:.5,texture:.6,folds:1,strands:.8,corners:.4,cast:1,shine:1,rim:.25,facets:1,wobble:.25}],
  plain:['As it is','the solids and their light, nothing added',{draw:'smooth',edges:'none',tones:0,texture:1,contrast:1.1,blur:.8}],
  cartoon:['Cartoon','flat colours, a thick black line',{draw:'smooth',tones:3,soft:.15,inTones:.7,texture:.1,cast:.6,corners:.2,shine:.4,edges:'mixed',outline:1.7,outerDark:1,ink:.85,innerDark:.55,saturation:1.35,shade:.8,folds:.7,strands:.7}],
  comic:['Comic','a black line round every part, shade drawn with lines',{draw:'smooth',tones:3,inTones:.6,texture:.2,contrast:1.2,edges:'all',hatch:.45,hatchGap:1.5,fill:1.35,cast:.6,outline:1.6,outerDark:1,ink:1,saturation:1.2,corners:.4}],
  ink:['Coloured ink','washes of colour and pen lines',{draw:'smooth',tones:3,soft:.4,inTones:.5,texture:.3,contrast:.45,paper:.6,saturation:.7,hatch:.55,hatchGap:1.4,fill:1.6,cast:.5,outline:1.2,outerDark:1,ink:1,innerDark:.6,shade:.3,corners:.4}],
  painting:['Painting','no line, broad strokes',{draw:'smooth',tones:9,soft:.9,inTones:.4,texture:.9,contrast:1.15,brush:1.05,edges:'none',saturation:1.3,shade:1.8,blur:1.5,fill:1.15,corners:1.1}]};
const WORLD_START={renderers:{'above.still':{from:null,profile:'pixels',much:1,own:{}},'above.live':{from:'above.still',profile:'pixels',much:1,own:{}},'room.still':{from:null,profile:'old',much:1,own:{}},'room.live':{from:null,profile:'pixels',much:1,own:{lines:240}}},
  standOut:{above:.2,room:.5},palette:{scope:'all',of:{all:{use:'scene',count:256,mixing:.5,own:[]}}},frame:'whole'};
