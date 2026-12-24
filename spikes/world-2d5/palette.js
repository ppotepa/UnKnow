'use strict';
// ---------------------------------------------------------------- palettes: what colours there are at all, and how a colour of the picture finds its own
// Nearness is judged in OKLab: a change of hue costs more than one of lightness, so brown stays brown and grey does not turn violet.
// PALETTES: key:[label, one line, colours, those of them kept for skin]. Ramps of our own that bend in hue: cold darks, warm lights.
const {PALETTES,makePalette,paletteStrip}=(()=>{
const P=(label,about,all,skin='')=>[label,about,all.split(' ').map(c=>'#'+c),skin?skin.split(' ').map(c=>'#'+c):[]];
const PALETTES={
  town16:P('Town, 16','earth, plaster, leaves and cloth, few of each','2f201d a96e44 f4c38a 17121c f1e4d2 708440 953d23 847471 3e3e4c 3b4326 c59862 583b2d c4ada6 7488bc 755786 4a6690','2f201d a96e44 f4c38a'),
  town32:P('Town, 32','a medieval town in warm light','5a3429 7d4d39 bf8664 d5a27e e6bf9d 0a0711 231e2c 433643 645352 3e1c09 633a20 895c3c ac815f cdaa89 b29794 d5c3aa fbecd7 5e5655 96918b 163011 3f5a2d 738450 adaf81 3b4471 5e73ae 8aa9d8 75254f b4603b da9e3f bca9a7 d3bab9 e3cfce','5a3429 7d4d39 bf8664 d5a27e e6bf9d'),
  town48:P('Town, 48','the town with more wood, stone and leaves','5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d 0a0711 211c2b 40333f 5f4e4c 3b2025 54332e 6a4a38 80624e 937b67 643d22 855732 a47548 c09567 dbb78e ac918e d3c1a8 fef0da 474043 6a615d 8b857d afaaa3 1a2f13 3b522d 61774b 909c6e c0c198 283348 4a5f79 7390a8 a5c3d4 4f6096 8396d0 5f0e3d 9c2a2d bb6542 c4726c eabc73 ffe88c 2d3548 bca9a7 d3bab9 e3cfce','5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d'),
  town64:P('Town, 64','the fullest set of the town','381f1b 5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d f2dabf 06040d 191422 2d2837 4c3c44 645451 351b21 4f2f2c 674838 7e604e 937b69 562632 7d4132 9b6340 b48865 5d381f 7a512e 966b42 b2885b cca57a e5c49d b29794 d8c6ad fff3e0 3c363a 635956 878179 afaaa3 152a0e 304723 4e653b 718356 98a274 c0c198 7c523e 919055 c6c090 232e42 41546d 637d97 8aa9c0 b8d6e7 3e487d 5b70b5 829ed6 62123f a12f31 c26b48 b36865 d39747 efc281 feb19f ffe5a4 fefcf4 bca9a7 d3bab9 e3cfce','381f1b 5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d f2dabf'),
  evening:P('Evening','violet shadows, orange lamps','5d322a 814a39 a4654c c58363 db9e7d ecbc9b 1d0517 3a1521 552a28 6e4235 855c4b 9b7764 93664d b3815c d0a071 ecc090 ffe3c2 181226 2f2740 473d5a 675470 8b6c7e a9888c 00211a 0a4225 415f30 707d49 9e9b6c 0e1036 24305f 3c5387 5b79ab 80a1cb 640c41 92183a b33c33 c66845 bd7037 e0882d faa746 ffcd92 f9a591 fad56d fff4d8 3a2442 6a476b 9c7092 cb9fb7 bca9a7 d3bab9 e3cfce','5d322a 814a39 a4654c c58363 db9e7d ecbc9b'),
  winter:P('Winter','cold whites, bare browns, one red','56362d 78503e b9896c cfa486 e2c0a4 161b22 2c323b 444b55 5d6670 77818c 90a0a5 aebfbc d1ddd4 f6faef 313748 4e586d 6d7b91 8fa0b5 b6c6d8 3d527d 408e93 28131b 482b2a 644939 816756 9d8776 876d6c aa9080 cab69f ebdbc7 012b28 214c3e 4a6d56 768e76 5b0b3b 97242d b55f3e b36867 d8994c f7c888 040615 6c5f65 897a80 a7969d c4b4bb e1d3d9 bca9a7 d3bab9 e3cfce','56362d 78503e b9896c cfa486 e2c0a4'),
  paper:P('Faded paper','soft, pale, like an old drawing','5b4038 7c5a4c bd957d d3af96 e7cbb4 342023 4e3633 674f44 80695a 9a8574 b3a191 98807b ac9587 bdac95 cfc2a8 e3d8bf f8edd8 48403f 635a56 7c766e 98938b b5b0a9 344836 536448 767f5e 979c7b b9ba9d 404e61 5a7488 799da9 a4c6c3 724154 9f5c52 b8856c 9d6b67 bc9865 dcc095 211d29','5b4038 7c5a4c bd957d d3af96 e7cbb4'),
  greens:P('Four greens','a very old hand-held screen','002e29 2e6745 829e67 d3d6a2'),
  strong16:P('Strong 16','loud colours of an early home computer','7e4328 c87d52 ebc29b 060606 f8f8f8 636363 ababab c2181d ea7111 fbd530 359f2c 562a1a 58d1e5 276ed2 232378 152448','7e4328 c87d52 ebc29b'),
  greys:P('Greys','no colour, sixteen steps','060606 111111 1e1e1e 2c2c2c 3a3a3a 494949 595959 696969 7a7a7a 8b8b8b 9c9c9c aeaeae c0c0c0 d3d3d3 e5e5e5 f8f8f8')
};
const hex=c=>[1,3,5].map(i=>parseInt(c.slice(i,i+2),16));
const LIN=new Float32Array(256);for(let i=0;i<256;i++){const x=i/255;LIN[i]=x<=.04045?x/12.92:((x+.055)/1.055)**2.4;}
const srgb=x=>x<=.0031308?3294.6*x:269.025*Math.pow(x,1/2.4)-14.025; // linear light 0..1 to 0..255
function labLin(r,g,b){const l=Math.cbrt(.4122*r+.5363*g+.0515*b),m=Math.cbrt(.2119*r+.6807*g+.1074*b),s=Math.cbrt(.0883*r+.2817*g+.63*b);return [.2105*l+.7936*m-.0041*s,1.978*l-2.4286*m+.4506*s,.0259*l+.7828*m-.8087*s];}
const labOf=(r,g,b)=>labLin(LIN[r],LIN[g],LIN[b]);
// How far two colours in OKLab are: lightness once, strength of colour and hue more.
const WL=1,WC=2,WH=4.5;
function far(a,b){const dL=a[0]-b[0],da=a[1]-b[1],db=a[2]-b[2],Ca=Math.sqrt(a[1]*a[1]+a[2]*a[2]),Cb=Math.sqrt(b[1]*b[1]+b[2]*b[2]),dC=Ca-Cb,h=da*da+db*db-dC*dC;return WL*dL*dL+(dC>0?WC*2:WC)*dC*dC+WH*(h>0?h:0);}
const hueOf=l=>(Math.atan2(l[2],l[1])*180/Math.PI+360)%360,chromaOf=l=>Math.hypot(l[1],l[2]);
const suitsSkin=l=>{const h=hueOf(l),C=chromaOf(l);return h>=20&&h<=82&&C>=.028&&C<=.14&&l[0]>=.25&&l[0]<=.93;};
const NET=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];

// ---- looking up: a table of 32x32x32 cells, each filled when first asked: the nearest colour, and a second to mix it with point by point
function mapper(colours,skin,mixing){const n=colours.length,labs=colours.map(c=>labOf(...c)),lins=colours.map(c=>c.map(v=>LIN[v])),rgb=Uint8Array.from(colours.flat()),all=labs.map((_,i)=>i),skins=skin.length>1?skin:all;
  // pairs that may be mixed are close ones only, of one family of hue, closer still in the dark: else they make speckles
  const rich=Math.max(1,Math.sqrt(40/n)),near=(a,b)=>{const p=labs[a],q=labs[b],L=Math.min(1,(p[0]+q[0])/1.3);return mono?Math.abs(p[0]-q[0])<.25:Math.abs(p[0]-q[0])<=(.035+.07*mixing)*(.35+.65*L)*rich&&Math.hypot(p[1]-q[1],p[2]-q[2])<=(.012+.016*mixing)*(.5+.5*L)*rich;},dead=.34*(1-mixing)+.06,blends=new Map(),tabs=[new Int32Array(32768),new Int32Array(32768)];
  const blend=(a,b)=>{const k=a*256+b;let v=blends.get(k);if(!v){v=[];for(let t=1;t<16;t++){const u=t/16,p=lins[a],q=lins[b];v.push(labLin(p[0]+(q[0]-p[0])*u,p[1]+(q[1]-p[1])*u,p[2]+(q[2]-p[2])*u));}blends.set(k,v);}return v;};
  // a palette of one hue (grey, green): the lightness of the picture is spread over its range, darks opened up
  const Ls=labs.map(l=>l[0]),lo=Math.min(...Ls),hi=Math.max(...Ls),mono=n<=8&&labs.every(l=>Math.abs(hueOf(l)-hueOf(labs[n>>1]))<75&&chromaOf(l)>.03),spread=w=>mono?[lo+(hi-lo)*Math.pow(Math.max(0,Math.min(1,(w[0]-.13)/.75)),.85),labs[n>>1][1],labs[n>>1][2]]:w;
  const find=(want,from)=>{let A=from[0],da=1e9;for(const k of from){const d=far(want,labs[k]);if(d<da){da=d;A=k;}}let B=A,T=0;
    // mixing only where one colour alone is clearly off
    if(mixing>0&&da>(.012+.03*(1-mixing))**2){let best=da*(1-.25*(1-mixing)),apart=0;for(const k of from){if(k===A)continue;if(!near(A,k))continue;const d=far(labs[A],labs[k]);const v=blend(A,k);for(let t=1;t<=8;t++){const q=far(want,v[t-1])+d*t*(16-t)/256*.12;if(q<best){best=q;B=k;T=t;apart=d;}}}
      // small shares are left out, the more so the less mixing is asked for; at .5 a flat wall gets a quarter at most
      if(T){const u=T/16,v=Math.max(0,u-dead*.5)/(.5-dead*.5)*.5*Math.min(1,.5+mixing*.5);T=Math.round(v*16/2)*2;if(!T)B=A;}}
    return 1<<30|T<<16|B<<8|A;};
  // a cell that holds a colour of the palette gives that colour to what is (nearly) it, so that each can be reached
  const cellOf=k=>rgb[k*3]>>3<<10|rgb[k*3+1]>>3<<5|rgb[k*3+2]>>3,pins=[all,skins].map(list=>{const m=new Map();for(const k of list){const i=cellOf(k);if(!m.has(i))m.set(i,[]);m.get(i).push(k);}return m;});
  return (c,x,y,isSkin)=>{const r=c[0]<0?0:c[0]>255?31:c[0]>>3,g=c[1]<0?0:c[1]>255?31:c[1]>>3,b=c[2]<0?0:c[2]>255?31:c[2]>>3,i=r<<10|g<<5|b,tab=tabs[isSkin?1:0];
    let e=tab[i];if(!e)e=tab[i]=find(spread(labOf(r<<3|4,g<<3|4,b<<3|4)),isSkin?skins:all)|(pins[isSkin?1:0].has(i)?1<<31:0);
    let k=-1;if(e<0){const list=pins[isSkin?1:0].get(i);let best=8;for(let n=0;n<list.length;n++){const o=list[n]*3,d=Math.abs(c[0]-rgb[o])+Math.abs(c[1]-rgb[o+1])+Math.abs(c[2]-rgb[o+2]);if(d<best){best=d;k=o;}}}
    if(k<0)k=(NET[(y&3)*4+(x&3)]<(e>>16&31)?e>>8&255:e&255)*3;c[0]=rgb[k];c[1]=rgb[k+1];c[2]=rgb[k+2];return c;};}

// ---- a palette made of what is seen
// Points of the pictures, gathered in small boxes of OKLab: [L,a,b,how many]. A box weighs less than its count, so that small things are heard.
function gather(pictures){const boxes=new Map(),total=pictures.reduce((s,p)=>s+p.length/4,0),stepBy=Math.max(1,Math.floor(total/90000))|1;
  for(const p of pictures)for(let i=0;i<p.length;i+=4*stepBy){if(!p[i+3])continue;const l=labOf(p[i],p[i+1],p[i+2]),k=(l[0]*40+.5|0)*65536+((l[1]+.5)*70+.5|0)*256+((l[2]+.5)*70+.5|0);let e=boxes.get(k);if(!e)boxes.set(k,e=[0,0,0,0]);e[0]+=l[0];e[1]+=l[1];e[2]+=l[2];e[3]++;}
  const out=[];for(const e of boxes.values())out.push({l:[e[0]/e[3],e[1]/e[3],e[2]/e[3]],n:e[3],w:Math.pow(e[3],.5)});return out;}
function rgbOf([L,a,b]){const l=(L+.3963*a+.2158*b)**3,m=(L-.1056*a-.0639*b)**3,s=(L-.0895*a-1.2915*b)**3;return [4.0767*l-3.3077*m+.231*s,-1.2684*l+2.6098*m-.3413*s,-.0042*l-.7034*m+1.7076*s].map(x=>Math.round(Math.max(0,Math.min(255,srgb(Math.max(0,x))))));}
// `count` colours for the boxes, round the ones already `fixed`: started far apart, then moved to the middle of what is theirs.
function means(B,count,fixed){const C=fixed.slice(),gap=B.map(p=>C.reduce((m,c)=>Math.min(m,far(p.l,c)),1e9));
  while(C.length<fixed.length+count&&B.length){let best=-1,bv=0;for(let i=0;i<B.length;i++){const v=gap[i]*B[i].w;if(v>bv){bv=v;best=i;}}if(best<0)break;const c=B[best].l;C.push(c);for(let i=0;i<B.length;i++)gap[i]=Math.min(gap[i],far(B[i].l,c));}
  for(let it=0;it<10;it++){const S=C.map(()=>[0,0,0,0]);for(const p of B){let b=0,bd=1e9;for(let k=0;k<C.length;k++){const d=far(p.l,C[k]);if(d<bd){bd=d;b=k;}}const s=S[b],w=p.w;s[0]+=p.l[0]*w;s[1]+=p.l[1]*w;s[2]+=p.l[2]*w;s[3]+=w;}
    for(let k=fixed.length;k<C.length;k++)if(S[k][3])C[k]=[S[k][0]/S[k][3],S[k][1]/S[k][3],S[k][2]/S[k][3]];}
  return C;}
// Skin in light and shade: n tones out of what the skins show, evenly from dark to pale.
function skinTones(skins,n){let L=skins.map(c=>labOf(c[0]&255,c[1]&255,c[2]&255)).sort((a,b)=>a[0]-b[0]);if(!L.length)L=PALETTES.town32[3].map(c=>labOf(...hex(c))).sort((a,b)=>a[0]-b[0]);
  const at=u=>{const i=Math.min(L.length-1,u*L.length|0),lo=Math.max(0,i-(L.length>>4)-1),hi=Math.min(L.length,i+(L.length>>4)+2),s=[0,0,0];for(let k=lo;k<hi;k++)for(let a=0;a<3;a++)s[a]+=L[k][a]/(hi-lo);return s;};
  const out=Array.from({length:n},(_,i)=>at(n===1?.5:.02+.96*i/(n-1)));
  // too little difference between light and shade is opened up
  const span=out[n-1][0]-out[0][0],need=Math.min(.34,.09*(n-1));if(span<need){const mid=(out[n-1][0]+out[0][0])/2;out.forEach((c,i)=>{c[0]=Math.max(.2,Math.min(.92,mid+(i/(n-1||1)-.5)*need));});}
  return out;}
function fromScene({pictures=[],skins=[]},count){const B=gather(pictures);if(!B.length)return {colours:PALETTES.town32[2].slice(0,count).map(hex),skin:[]};
  const nSkin=count>=16?Math.ceil(count/6):count>=8&&skins.length?2:0,flesh=nSkin?skinTones(skins,nSkin):[];
  // the blackest and the brightest of the picture stay
  const byL=B.slice().sort((a,b)=>a.l[0]-b.l[0]),total=byL.reduce((s,p)=>s+p.n,0),edge=(list,part)=>{let s=0;for(const p of list){s+=p.n;if(s>=total*part)return p.l;}return list[0].l;};
  const fixed=flesh.slice(),room=()=>count-fixed.length;if(room()>=4){fixed.push(edge(byL,.002));fixed.push(edge(byL.slice().reverse(),.002));}
  // small bright things keep a colour of their own: strong colours, far from all that is large
  const loud=B.filter(p=>p.n>=2&&chromaOf(p.l)>.085).map(p=>({p,v:chromaOf(p.l)*Math.pow(p.n,.15)})),most=Math.min(room(),count>=8?Math.ceil(count/10):0);
  for(let k=0;k<most;k++){let best=null,bv=0;for(const {p,v} of loud){const d=fixed.reduce((m,c)=>Math.min(m,far(p.l,c)),1);const s=d>.004?v*Math.sqrt(d):0;if(s>bv){bv=s;best=p;}}if(!best)break;fixed.push(best.l);}
  const left=Math.max(0,count-fixed.length),kept=count>=16?Math.round(left*.25):0,C=means(B,left-kept,fixed);
  // what has a hue none of them gives (a coat, a shutter) gets one; `off` is how wrong its strength and hue of colour would be
  const off=(p,c)=>(p.l[1]-c[1])**2+(p.l[2]-c[2])**2,nearest=p=>{let b=C[0],bd=1e9;for(const c of C){const d=far(p.l,c);if(d<bd){bd=d;b=c;}}return off(p,b);},small=B.filter(p=>p.n>=3&&chromaOf(p.l)>.025),miss=small.map(nearest);
  while(C.length<count){let b=-1,bv=0;for(let i=0;i<small.length;i++){if(miss[i]<.00012)continue;const v=miss[i]*Math.pow(small[i].n,.45);if(v>bv){bv=v;b=i;}}if(b<0)break;const c=small[b].l;C.push(c);for(let i=0;i<small.length;i++)if(far(small[i].l,c)<.02)miss[i]=Math.min(miss[i],off(small[i],c));}
  if(C.length<count)C.push(...means(B,count-C.length,C).slice(C.length));C.length=Math.min(C.length,count);return {colours:C.map(rgbOf),skin:flesh.map((_,i)=>i).slice(0,count)};}

function makePalette(setting,seen={}){const use=setting?.use||'none';if(use==='none')return null;let colours,skin=[];
  if(use==='scene'){({colours,skin}=fromScene(seen,Math.max(2,Math.min(256,setting.count|0))));}
  else{const named=PALETTES[use];const list=use==='own'?setting.own:named?.[2];if(!list||list.length<2)return null;colours=list.map(hex);
    if(named){const set=new Set(named[3]);list.forEach((c,i)=>{if(set.has(c))skin.push(i);});}
    if(!skin.length)colours.forEach((c,i)=>{if(suitsSkin(labOf(...c)))skin.push(i);});
    if(skin.length<3&&use==='own')skin=[];}
  return {colours,skin,map:mapper(colours,skin,Math.max(0,Math.min(1,setting.mixing??0)))};}

// The colours in a pleasant order: greys first, then round the wheel of hues from red, each group from dark to light.
function paletteStrip(palette){if(!palette)return [];const key=c=>{const l=labOf(...c),C=chromaOf(l);return [C<.028?0:1+(((hueOf(l)-5+360)%360)/45|0),l[0]];};
  return palette.colours.map(c=>[palette.colours.length>8?key(c):[0,labOf(...c)[0]],c]).sort((a,b)=>a[0][0]-b[0][0]||a[0][1]-b[0][1]).map(([,c])=>'#'+c.map(v=>v.toString(16).padStart(2,'0')).join(''));}
return {PALETTES,makePalette,paletteStrip};})();
