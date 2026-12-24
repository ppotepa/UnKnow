'use strict';(()=>{
// ---------------------------------------------------------------- the ground: one flat sheet drawn by place, and small things strewn on it
// The sheet's texture picks a material for every point (grass, trodden earth, cobbles, flags), with every border shifted by noise,
// so that nothing runs straight. Real blades, stones, flowers and leaves stand on it near the middle.
// the same noise as everywhere (mesh.js), written out so that the ground's many calls of it cost little
const noise=(x,y)=>{const i=Math.floor(x),j=Math.floor(y),a=x-i,b=y-j,u=a*a*(3-2*a),v=b*b*(3-2*b),p=i*57+j*131,h=HN[p&4095],g=HN[(p+131)&4095],l=h+(HN[(p+57)&4095]-h)*u;return l+(g+(HN[(p+188)&4095]-g)*u-l)*v;};
const SEASONS=['spring','summer','autumn','winter'];
// five greens close to one another round the main one (the third), then a warmer straw; a season moves them all
const GRASS={spring:['#587438','#5e7b3b','#65823e','#6c8842','#748e46','#7b8b47'],summer:['#56692f','#5d7033','#647737','#6b7d3a','#73833e','#758140'],
  autumn:['#6e6a2e','#767031','#7e7634','#867c37','#8e823a','#94803a'],winter:['#77714a','#7f784f','#878054','#8f8859','#978f5f','#9c9060']};
const EARTH=['#6a4f35','#73573a','#7d5f40','#876846','#92724f'],STONE=['#857e72','#948c7e','#777269','#9d9180','#8a7b6c'],FLAG=['#8f887a','#969083','#888174','#9b9282','#8d8578'];
// signed distance to a path or a yard (negative inside), and how far along and across it a point is
function nearPath(P,x,z){let best=1e9,side=0,along=0,run=0;const pts=P.pts;for(let i=0;i+1<pts.length;i++){const [ax,az]=pts[i],[bx,bz]=pts[i+1],dx=bx-ax,dz=bz-az,L=Math.hypot(dx,dz)||1e-6,t=clamp(((x-ax)*dx+(z-az)*dz)/(L*L),0,1),d=Math.hypot(x-ax-dx*t,z-az-dz*t);if(d<best){best=d;side=((x-ax)*dz-(z-az)*dx)<0?-d:d;along=run+t*L;}run+=L;}return [best-(P.wide||1.6)/2,side,along];}
const nearYard=(Y,x,z)=>{const a=x-Y.at[0],b=z-Y.at[1];if(Y.r!=null)return Math.hypot(a,b)-Y.r;const [w,h]=Y.d||[4,3],u=Math.abs(a)-w/2,v=Math.abs(b)-h/2;return Math.max(u,v)<=0?Math.max(u,v):Math.hypot(Math.max(u,0),Math.max(v,0));};
// ---- what depends on the place alone, worked out once over the middle of the ground and read back between the points of a grid
const HALF=30,FINE=10,COARSE=4;
// a grid of values a `per` of a metre apart; at(x,z) sets where it is read, get(A) reads a field there
function gridOf(per){const n=HALF*2*per+1,G={n,per,o:0,a:0,b:0,c:0,d:0,field:v=>{const A=new Float32Array(n*n);if(v)A.fill(v);return A;},
  at(x,z){const u=(x+HALF)*per,w=(z+HALF)*per,i=u|0,j=w|0,p=u-i,q=w-j;G.o=j*n+i;G.a=(1-p)*(1-q);G.b=p*(1-q);G.c=(1-p)*q;G.d=p*q;},
  get(A){const o=G.o;return A[o]*G.a+A[o+1]*G.b+A[o+n]*G.c+A[o+n+1]*G.d;}};return G;}
const inside=(x,z)=>x>-HALF&&x<HALF-.001&&z>-HALF&&z<HALF-.001;
// distances to the earth, the cobbles, the flags and the feet of things, no farther than `M` (beyond it nothing of them shows).
// Each path, yard and foot writes only into the box round it.
function bake(paths,yards,calm,M,seed){const G=gridOf(FINE),n=G.n,earth=G.field(M),cobble=G.field(M),flags=G.field(M),foot=G.field(M),side=G.field(),along=G.field(),wide=G.field(),warp=G.field(),seen=new Uint8Array(n*n);
  const over=(x0,x1,z0,z1,fn)=>{const i0=Math.max(0,Math.floor((x0+HALF)*FINE)),i1=Math.min(n-1,Math.ceil((x1+HALF)*FINE)),j0=Math.max(0,Math.floor((z0+HALF)*FINE)),j1=Math.min(n-1,Math.ceil((z1+HALF)*FINE));for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++)fn(j*n+i,i/FINE-HALF,j/FINE-HALF);};
  const yard=(Y,A,mark)=>{const [w,h]=Y.r!=null?[Y.r*2,Y.r*2]:Y.d||[4,3];over(Y.at[0]-w/2-M,Y.at[0]+w/2+M,Y.at[1]-h/2-M,Y.at[1]+h/2+M,(o,x,z)=>{const v=nearYard(Y,x,z);if(v<A[o]){A[o]=v;if(mark)seen[o]=1;}});};
  for(const P of paths){const own=P.kind!=='cobble',A=own?earth:cobble,half=(P.wide||1.6)/2,R=half+M,pts=P.pts;let run=0;
    for(let k=0;k+1<pts.length;k++){const [ax,az]=pts[k],[bx,bz]=pts[k+1],dx=bx-ax,dz=bz-az,L=Math.hypot(dx,dz)||1e-6,from=run;run+=L;
      over(Math.min(ax,bx)-R,Math.max(ax,bx)+R,Math.min(az,bz)-R,Math.max(az,bz)+R,(o,x,z)=>{const t=clamp(((x-ax)*dx+(z-az)*dz)/(L*L),0,1),u=x-ax-dx*t,w=z-az-dz*t,d=Math.sqrt(u*u+w*w),v=d-half;if(v>=A[o])return;A[o]=v;seen[o]=1;
        if(own){side[o]=((x-ax)*dz-(z-az)*dx)<0?-d:d;along[o]=from+t*L;wide[o]=half*2;}});}}
  // the ruts wander a little; a yard of earth does not move them
  for(let o=0;o<n*n;o++)if(wide[o])side[o]+=(noise(along[o]*.5,seed)-.5)*.22;else wide[o]=1.6;
  for(const Y of yards)yard(Y,Y.kind==='cobble'?cobble:Y.kind==='flags'?flags:earth,true);for(const c of calm)yard(c,foot,false);
  // the slow raggedness of the borders, only where there is a border (and one point round it, for the reading between)
  for(let j=1;j<n-1;j++)for(let i=1;i<n-1;i++){const o=j*n+i;if(!(seen[o]||seen[o-1]||seen[o+1]||seen[o-n]||seen[o+n]||seen[o-n-1]||seen[o+n+1]||seen[o-n+1]||seen[o+n-1]))continue;const x=i/FINE-HALF,z=j/FINE-HALF;warp[o]=(noise(x*.9+seed,z*.9)-.5)*.75+(noise(x*3.1,z*3.1+seed)-.5)*.28;}
  return {G,earth,cobble,flags,foot,side,along,wide,warp,seen};}
// stones fitted to one another: cells of `size` with a jolted middle each; answers the gap to the next stone, the cell's own number and the way from its middle
const cellOut={edge:0,id:0,dx:0,dz:0},SHIFT=Float64Array.from({length:1024},(_,i)=>hash((i-512)*13.7)*.9);
function cells(x,z,sx,sz,jolt){const u=x/sx,row=Math.floor(z/sz);let f1=1e9,f2=1e9,id=0,dx=0,dz=0;
  for(let j=row-1;j<=row+1;j++){const shift=SHIFT[(j+512)&1023],col=Math.floor(u+shift);for(let i=col-1;i<=col+1;i++){const n=(Math.imul(i,73856093)^Math.imul(j,19349663))>>>0,h1=HN[n&4095],h2=HN[(n>>>7)&4095],cx=(i+.5-shift+(h1-.5)*jolt)*sx,cz=(j+.5+(h2-.5)*jolt)*sz,a=x-cx,b=z-cz,d=a*a+b*b;if(d<f1){f2=f1;f1=d;id=(n>>>3)&4095;dx=a;dz=b;}else if(d<f2)f2=d;}}
  cellOut.edge=Math.sqrt(f2)-Math.sqrt(f1);cellOut.id=id;cellOut.dx=dx;cellOut.dz=dz;return cellOut;}
kindOf('ground',{label:'Ground',group:'ground',range:{size:['Half width',60,20,100,5],wet:['Wetness',0,0,1,.05],worn:['Worn borders',40,0,100,5],strewn:['Tufts and stones',60,0,100,5]},choose:{season:['Season','summer',SEASONS]},
  make(k,d,r){const S=d.size,season=d.season,wet=d.wet,seed=(d.seed||1)*5.17,paths=d.paths||[],yards=d.yards||[],calm=d.calm||[];
    const damp=c=>{const v=rgb(c),f=1-.22*wet;return [v[0]*f,v[1]*f,v[2]*(f+.03*wet)];};
    const M=(c,kind='earth')=>k.mat(damp(c),kind);
    let grassTex=null;const base=k.mat(damp(GRASS[season][2]),'grass',(u,w,q)=>grassTex(u,w,q));
    const G=GRASS[season].map(c=>M(c,'grass')),E=EARTH.map(c=>M(c)),C=STONE.map(c=>M(c,'stone')),CL=['#a59d8e','#b0a593','#928c80','#b4a790','#a2917f'].map(c=>M(c,'stone')),CD=M('#696155','stone'),F=FLAG.map(c=>M(c,'stone')),gapF=M('#776246'),gapE=M('#62482e'),moss=M('#5c6a33','grass'),puddle=k.mat(damp('#6c6f6a'),'water'),snow=M('#c0c5ca','stone'),snow2=M('#b9bec5','stone'),rime=M('#a3a188','stone'),slush=M('#9d9089','stone'),winter=season==='winter';
    // how far inside each kind of floor a place is (negative: inside), its border made ragged; `foot`: how far the nearest thing stands
    const reach=d.worn/100*1.5,M0=Math.max(1,reach*1.4+.75),B=bake(paths,yards,calm,M0,seed),BG=B.G;
    const floor={earth:1e9,cobble:1e9,flags:1e9,foot:1e9,side:0,along:0,wide:0};
    const floors=(x,z)=>{let e=M0,c=M0,f=M0,w=0;
      if(inside(x,z)){BG.at(x,z);const k=BG.get(B.foot);floor.foot=k<M0-.001?k:1e9;e=BG.get(B.earth);c=BG.get(B.cobble);f=BG.get(B.flags);
        if(e<M0-.001||c<M0-.001||f<M0-.001){w=BG.get(B.warp);if(e<M0-.001){floor.side=BG.get(B.side);floor.along=BG.get(B.along);floor.wide=BG.get(B.wide);}}}
      else{floor.foot=1e9;for(const P of paths){const [v,side,along]=nearPath(P,x,z);if(P.kind==='cobble'){if(v<c)c=v;}else if(v<e){e=v;floor.side=side+(noise(along*.5,seed)-.5)*.22;floor.along=along;floor.wide=P.wide||1.6;}}
        for(const Y of yards){const v=nearYard(Y,x,z);if(Y.kind==='cobble'){if(v<c)c=v;}else if(Y.kind==='flags'){if(v<f)f=v;}else if(v<e)e=v;}
        if(e<M0||c<M0||f<M0)w=(noise(x*.9+seed,z*.9)-.5)*.75+(noise(x*3.1,z*3.1+seed)-.5)*.28;}
      if(e<M0-.001||c<M0-.001||f<M0-.001){w+=(noise(x*11,z*11)-.5)*.11;floor.earth=e<M0-.001?e+w*.95:1e9;floor.cobble=c<M0-.001?c+w*.35:1e9;floor.flags=f<M0-.001?f+w*.35:1e9;}else floor.earth=floor.cobble=floor.flags=1e9;
      return floor;};
    // the slow patches of colour and of snow, on a coarser grid
    const slowG=gridOf(COARSE);
    const slow=fn=>{const A=slowG.field(),n=slowG.n;for(let j=0;j<n;j++)for(let i=0;i<n;i++)A[j*n+i]=fn(i/COARSE-HALF,j/COARSE-HALF);return (x,z)=>{if(!inside(x,z))return fn(x,z);slowG.at(x,z);return slowG.get(A);};};
    const turnX=(x,z)=>x*.8+z*.6,turnZ=(x,z)=>z*.8-x*.6;
    const broadAt=slow((x,z)=>{const ux=turnX(x,z),uz=turnZ(x,z);return noise(ux*.13+seed,uz*.13)+.5*noise(uz*.37,ux*.37+seed)-.75;});
    const clumpAt=slow((x,z)=>noise(turnX(x,z)*1.9+seed,turnZ(x,z)*1.9)-.5),dryAt=slow((x,z)=>noise(turnX(x,z)*.29+40,turnZ(x,z)*.29+seed));
    // the ground is bare only where feet wear it: beside paths and yards and round the feet of things
    const worn=(x,z,f)=>{let far=f.earth<f.cobble?f.earth:f.cobble;if(f.flags<far)far=f.flags;if(f.foot<far)far=f.foot;if(far>reach*1.4)return -1;const ux=x*.8+z*.6,uz=z*.8-x*.6;return reach*(noise(ux*1.1+seed,uz*1.1)*1.5+noise(uz*3.4,ux*3.4)*.6-.65)-far;};
    // how deep the snow lies at a place: over .5 white, a little under it rime on the blades
    const snowSlow=winter?slow((x,z)=>{const ux=turnX(x,z),uz=turnZ(x,z);return .5+(noise(ux*.45+seed,uz*.45)+noise(uz*1.3,ux*1.3)*.5-.55)*.55;}):null,whiteSlow=winter?slow((x,z)=>noise(x*.8+seed,z*.8)):null;
    const snowAt=(x,z)=>snowSlow(x,z)+(noise(x*7,z*7)-.5)*.14;
    const white=(x,z)=>whiteSlow(x,z)+(noise(x*19,z*19)-.5)*.35>.55?snow2:snow;
    // ---- grass: one calm green with wide soft passages; near the eye small upright flecks, far away hardly anything
    const grass=(x,z,q,f)=>{const px=q.px,ux=x*.8+z*.6,uz=z*.8-x*.6,broad=broadAt(x,z),clumps=clumpAt(x,z),seen=seenAt(.05,px),
        wx=x+(noise(z*5,x*5)-.5)*.05,stroke=seen?(noise(wx*27,z*13)-.5)*seen:0,near=clamp((.016-px)/.01,0,1),fine=near?((noise(wx*55,z*23)-.5)+(noise(uz*90+9,ux*70)-.5)*.8)*near:0;
      let t=2+broad*2.4+clumps*.9+stroke*2.6*(1-.5*near)+fine*3.6;
      const dry=dryAt(x,z);q.m=dry>.4&&t>1.6&&noise(wx*13+3,z*8)+fine*1.2+stroke<(dry-.62)*1.9?G[5]:G[clamp(Math.round(t),0,4)];
      const w=worn(x,z,f);if(w>-.3){const v=w+stroke*.45+fine*.35+(noise(x*8,z*8)-.5)*.14+(near?(noise(x*31,z*31)-.5)*.3*near:0);if(v>0)q.m=E[clamp(Math.round(2.4+(noise(ux*2.1,uz*2.1)+noise(uz*5.3,ux*5.3)-1)*1.2+(stroke+fine)*1.2),1,4)];else if(v>-.14)q.m=G[stroke>0?1:2];}
      if(winter){const s=snowAt(x,z)+stroke*.18+fine*.3-(w>0?.08:0);if(s>.42)q.m=white(x,z);else if(s>.36)q.m=rime;}};
    // ---- trodden earth: patches of paler and darker soil, grit, small stones, two ruts with a crown of grass between
    const earth=(x,z,q,f)=>{const px=q.px,broad=noise(x*.8+seed,z*.8)+.5*noise(x*2.6,z*2.6+seed)-.75,grit=(noise(x*17,z*17)-.5)*seenAt(.07,px)+(noise(x*47,z*47)-.5)*seenAt(.025,px);
      let t=2+broad*2.3+grit*2;
      if(f.wide>1.5){const off=Math.min(.62,f.wide*.27),a=Math.abs(Math.abs(f.side)-off),rut=a+(noise(x*4,z*4)-.5)*.16;if(rut<.13&&noise(f.along*.7,f.side>0?3:9+seed)>.22){t-=rut<.075?1.5:.7;}else if(rut>.17&&rut<.27)t+=.7;
        // a strip of low grass between the ruts, thinning out here and there, ragged blade by blade
        const strip=1-Math.abs(f.side)/(off*.62);if(strip>0){const g=strip*.55+noise(f.along*.6,seed+5)*.75+(noise(wx0(x,z)*24,z*11)-.5)*.7*seenAt(.04,px)+(noise(x*6+z*3,z*6-x*3)-.5)*.35;if(g>.78){q.m=G[clamp(Math.round(1.8+(g-.78)*3+grit*2),0,4)];if(winter&&snowAt(x,z)>.46)q.m=white(x,z);return;}}}
      // snow lies beside the trodden middle and on the crown of the way; a brown-grey slush lies between it and the bare soil
      if(winter){const off=Math.min(.62,(f.wide||1.6)*.27),mid=f.wide>1.5?clamp(1-Math.abs(f.side)/(off*.6),0,1):0,edge=clamp(1+f.earth/((f.wide||1.6)/2),0,1),v=edge*.62+mid*.42+(noise(x*1.1+seed,z*1.1)-.5)*.4+(noise(x*6,z*6)-.5)*.1+grit*.1;if(v>.76){q.m=white(x,z);return;}if(v>.64){q.m=slush;return;}}
      const c=cells(x+seed,z,.21,.19,.95),h=HN[c.id];if(h>.83){const rad=.016+(h-.83)*.22,dd=Math.hypot(c.dx,c.dz*1.2);if(dd<rad){q.m=c.id%3?CD:C[c.id%5];q.l+=c.dz<0?.12:-.14;return;}if(dd<rad+.012&&c.dz>0)t-=1.2;}
      q.m=E[clamp(Math.round(t),0,4)];
      if(wet>.05){const p=noise(x*.75+seed*3,z*.75)+(noise(x*2.7,z*2.7)-.5)*.3-(f.wide>1.5&&Math.abs(Math.abs(f.side)-Math.min(.62,f.wide*.27))<.15?.09:0);if(p<wet*.36)q.m=puddle;else if(p<wet*.36+.04)q.m=E[0];}};
    const wx0=(x,z)=>x+(noise(z*5,x*5)-.5)*.09;
    // ---- cobbles: single round stones bedded in earth, moss here and there
    const cobble=(x,z,q,edge)=>{const c=cells(x+(noise(x*2.1,z*2.1+seed)-.5)*.12,z+(noise(x*2.1+7,z*2.1)-.5)*.12,.19,.165,.62),px=q.px,id=c.id,h=HN[(id*7+3)&4095],gap=.022+h*.018+Math.max(0,edge+.18)*.12;
      if(winter&&snowAt(x,z)>(c.edge<gap?.42:.66)){q.m=white(x,z);return;}
      if(c.edge<gap){q.m=noise(x*1.3+seed,z*1.3)>.63?moss:noise(x*30,z*30)>.62?E[1]:gapE;if(wet>.3&&noise(x*.8,z*.8+seed)<wet*.4)q.m=puddle;return;}
      // the edge of each stone falls away: dark toward the south, lit toward the north-west
      const rim=1-step(gap,gap+.04,c.edge),face=(c.dx*.55+c.dz*.83)/(Math.hypot(c.dx,c.dz)+1e-6),n=(id*3)%5;
      q.m=rim>.45&&face>.25?CD:rim>.4&&face<-.3?CL[n]:C[n];if(q.m===C[n]&&noise(x*38+n,z*38)>.73&&px<.02)q.m=CL[n];if(noise(x*55,z*55)<.24&&px<.012)q.m=C[(n+2)%5];};
    const flags=(x,z,q)=>{const c=cells(x+(noise(x*1.7,z*1.7+seed)-.5)*.14,z+(noise(x*1.7+3,z*1.7)-.5)*.14,.66,.52,.5),px=q.px,id=c.id,n=id%5;
      const joint=c.edge<Math.max(.016+HN[id]*.012,px*.7);
      if(winter&&snowAt(x,z)>(joint?.4:.62)){q.m=white(x,z);return;}
      if(joint){q.m=noise(x*2.3+seed,z*2.3)>.6?moss:gapF;return;}
      // each stone its own tone, a few pale flecks, a shaded lower edge
      const crack=Math.abs(noise(x*3.3+n*9,z*3.3)-.5);q.m=F[n];if(crack<.014&&HN[(id+91)&4095]>.6)q.m=CD;else if(c.edge<.045&&c.dz>0)q.m=CD;else if(noise(x*31+n,z*31)>.72&&px<.016)q.m=F[(n+1)%5];
      if(wet>.3&&noise(x*.6+seed,z*.6)<wet*.34)q.m=puddle;};
    grassTex=(u,w,q)=>{const x=u,z=w,f=floors(x,z);
      // open meadow: nothing of the floors is near
      if(f.earth>1e8&&f.cobble>1e8&&f.flags>1e8){grass(x,z,q,f);return;}
      if(f.flags<0){flags(x,z,q);return;}
      if(f.cobble<0){cobble(x,z,q,f.cobble);return;}
      const mix1=f.earth<.3?(noise(x*13,z*13+seed)-.5)*.2:0;
      // snow covers the ragged borders
      if(winter&&(f.earth+mix1>=0)&&Math.min(f.earth,f.cobble,f.flags)<.3&&snowAt(x,z)>.4){q.m=white(x,z);return;}
      if(f.cobble<.14&&noise(x*5,z*5)>.35){q.m=E[noise(x*9,z*9)>.55?1:0];return;}
      if(f.flags<.1){q.m=noise(x*9,z*9)>.55?moss:E[1];return;}
      if(f.earth+mix1<0){earth(x,z,q,f);return;}
      // a fringe: grass thinning into the soil
      if(f.earth<.3&&noise(wx0(x,z)*17,z*8)+f.earth*1.6<.62){q.m=E[noise(x*6,z*6)>.5?2:1];return;}
      grass(x,z,q,f);};
    k.face('ground',base,[[-S,0,S],[S,0,S],[S,0,-S],[-S,0,-S]],[[-S,S],[S,S],[S,-S],[-S,-S]]);
    strew(k,d,r,{floors,worn,footAt:(x,z)=>floors(x,z).foot,season,damp,seed,snowAt});}});
// ---------------------------------------------------------------- what stands on the ground
function strew(k,d,r,{floors,worn,footAt,season,damp,seed,snowAt}){// past the usual amount the slider adds only a little, so that the triangles stay within their budget
  const much=d.strewn<=60?d.strewn/60:1+(d.strewn-60)/800;if(much<=0)return;
  const part=k.part('ground'),R=Math.min(22,d.size-.5),M=(c,kind)=>k.mat(damp(c),kind),winter=season==='winter';
  const tri=(mat,a,b,c,n)=>{const i=k.vert(a,n,0,0);k.vert(b,n,0,0);k.vert(c,n,0,0);k.tri(i,i+1,i+2,mat,part);};
  const G=GRASS[season],blade=G.slice(0,5).map(c=>M(c,'grass')),leafy=winter?blade:['#587438','#6b8640'].map(c=>M(season==='autumn'?blendc(c,'#8a7030',.45):c,'grass'));
  const stones=['#776e60','#827868','#6b655b','#8a7f6c'].map(c=>M(c,'stone'));
  const onPaved=f=>f.cobble<.03||f.flags<.03,calmAt=(x,z)=>footAt(x,z)<0;
  // one standing blade, leaning a little toward g
  const sprig=(x,z,h,w,g,lean,mat)=>{const wx=-Math.sin(g)*w,wz=Math.cos(g)*w;tri(mat,[x-wx,0,z-wz],[x+wx,0,z+wz],[x+Math.cos(g)*h*lean,h*(1-lean*.35),z+Math.sin(g)*h*lean],[Math.cos(g)*.45,1,Math.sin(g)*.45+.15]);};
  // a tuft: fine blades that fan out from one root
  const tuft=(x,z,high,n,tone)=>{for(let i=0;i<n;i++){const a=r()*TAU,o=r()*.07;sprig(x+Math.cos(a)*o,z+Math.sin(a)*o,high*r.in(.55,1.25),r.in(.006,.012),a+r.in(-.9,.9),r.in(.1,.65),blade[clamp(tone+(r()*3|0)-1,0,4)]);}};
  const broadleaf=(x,z,s,n)=>{const a0=r()*TAU;for(let i=0;i<n;i++){const a=a0+i/n*TAU+r.in(-.4,.4),L=s*r.in(.6,1.2),c=Math.cos(a),sn=Math.sin(a),m=leafy[i%leafy.length],tip=[x+c*L,L*r.in(.15,.5),z+sn*L],mid=[x+c*L*.55,L*.35,z+sn*L*.55],root=[x,.005,z],w=L*.3;
      tri(m,root,[mid[0]-sn*w,mid[1],mid[2]+c*w],tip,[0,1,.1]);tri(m,root,tip,[mid[0]+sn*w,mid[1]*.8,mid[2]-c*w],[c*.2,1,sn*.2]);}};
  // the short turf round the middle: small upright blades that make the flat sheet read as grass from near
  const step1=.29/Math.sqrt(much),R1=Math.min(9.5,R);let turf=0;
  for(let gz=-R1;gz<R1;gz+=step1)for(let gx=-R1;gx<R1;gx+=step1){const x=gx+r()*step1,z=gz+r()*step1,D=Math.hypot(x,z);if(D>R1||turf>10000||calmAt(x,z))continue;const f=floors(x,z);
    if(Math.min(f.earth,f.cobble,f.flags)<.06||worn(x,z,f)>-.06||(winter&&snowAt(x,z)>.4&&!r.is(.12)))continue;const tone=1+(r()*3|0),n=D<6?4:D<8?3:2;
    for(let i=0;i<n;i++){sprig(x+r.in(-.14,.14),z+r.in(-.14,.14),r.in(.045,.1),r.in(.006,.011),r()*TAU,r.in(.08,.45),blade[i&1?4:tone-1]);turf++;}}
  // taller grass in loose groups: along paths and walls, round trunks and stones, and where the noise gathers it
  const step0=.5/Math.sqrt(much);let count=0;
  for(let gz=-R;gz<R;gz+=step0)for(let gx=-R;gx<R;gx+=step0){const x=gx+r()*step0,z=gz+r()*step0,D=Math.hypot(x,z);if(D>R||count>15000||calmAt(x,z))continue;const f=floors(x,z),near=Math.min(f.earth,f.cobble,f.flags),foot=f.foot;
    if(onPaved(f)){if(r.is(.012)){tuft(x,z,.06,4,2);count+=4;}continue;}
    if(f.earth<0){if(f.earth<-.3){if(f.wide>1.5&&Math.abs(f.side)<f.wide*.15&&r.is(.35)){tuft(x,z,.07,6,2);count+=6;}continue;}if(!r.is(.3))continue;}
    const edge=(near>-.1&&near<.5)||foot<.45,thick=noise(x*.55+seed,z*.55),far=1-.5*step(12,R,D);if(!edge&&worn(x,z,f)>0)continue;
    const close=1-step(5,11,D);if(!r.is((edge?.85:thick>.58?.65:.12+.34*close)*far))continue;const tall=foot<.45?.18:edge?.13:thick>.68?.16:.09,n=edge?9:thick>.58?8:6;tuft(x,z,tall*r.in(.7,1.3),n,thick>.6?2:3);count+=n;
    if(edge&&r.is(.35)){tuft(x+r.in(-.2,.2),z+r.in(-.2,.2),tall*.65,5,2);count+=5;}
    if(!winter&&r.is(.08)){broadleaf(x+r.in(-.2,.2),z+r.in(-.2,.2),r.in(.06,.12),5+(r()*3|0));count+=12;}}
  // the feet of things: a ring of blades just outside each cleared place
  for(const c of d.calm||[]){const [w,h]=c.d||[0,0],around=c.r!=null?TAU*c.r:2*(w+h),n=Math.min(70,Math.round(around*3.2*much));
    for(let i=0;i<n;i++){const t=(i+r.in(-.4,.4))/n;let x,z;if(c.r!=null){const q=c.r+r.in(.02,.2);x=c.at[0]+Math.cos(t*TAU)*q;z=c.at[1]+Math.sin(t*TAU)*q;}else{let s=t*around,o=r.in(.02,.2);if(s<w){x=s-w/2;z=h/2+o;}else if(s<w+h){x=w/2+o;z=h/2-(s-w);}else if(s<2*w+h){x=w/2-(s-w-h);z=-h/2-o;}else{x=-w/2-o;z=s-2*w-h-h/2;}x+=c.at[0];z+=c.at[1];}
      const f=floors(x,z);if(Math.min(f.earth,f.cobble,f.flags)<0||noise(x*1.7,z*1.7)<.38)continue;tuft(x,z,r.in(.07,.17),6,2);}}
  // small stones: on the paths and beside them
  const stone=(x,z,s,m)=>{const a0=r()*TAU,n=5,top=[x+r.in(-.3,.3)*s,s*r.in(.45,.75),z+r.in(-.3,.3)*s],ring=Array.from({length:n},(_,i)=>{const a=a0+i/n*TAU,q=s*r.in(.7,1.3);return [x+Math.cos(a)*q,0,z+Math.sin(a)*q*.85];});
    for(let i=0;i<n;i++){const a=ring[i],b=ring[(i+1)%n],mx=(a[0]+b[0])/2-x,mz=(a[2]+b[2])/2-z,l=Math.hypot(mx,mz)||1;tri(m,a,b,top,[mx/l*.7,.72,mz/l*.7]);}};
  for(let i=0,n=Math.round(520*much);i<n;i++){const a=r()*TAU,D=Math.sqrt(r())*R*.85,x=Math.cos(a)*D,z=Math.sin(a)*D,f=floors(x,z),near=Math.min(f.earth,f.cobble);if(calmAt(x,z)||onPaved(f))continue;if(!(near<.4&&near>-.45)&&!r.is(.1))continue;stone(x,z,r.in(.018,.05)*(r.is(.04)?2.4:1),stones[r()*4|0]);}
  // flowers, in drifts of one sort
  if(season==='spring'||season==='summer'){const hues=(season==='spring'?['#e8e2cc','#d9b13e','#9a7fae','#d58f9c']:['#e6dfc8','#d8a73a','#b4493a','#7d70a8']).map(c=>M(c,'cloth')),heart=M('#b7872c','cloth'),stalk=M('#5f7638','grass');
    for(let i=0,n=Math.round(55*much*(season==='spring'?1.6:1));i<n;i++){const a=r()*TAU,D=Math.sqrt(r())*R*.85,cx=Math.cos(a)*D,cz=Math.sin(a)*D,hue=hues[r()*hues.length|0],m=3+(r()*9|0),high=r.in(.07,.19);
      for(let j=0;j<m;j++){const x=cx+r.in(-.45,.45),z=cz+r.in(-.35,.35),f=floors(x,z);if(calmAt(x,z)||Math.min(f.earth,f.cobble,f.flags)<.08)continue;const h=high*r.in(.7,1.25),p=[x+r.in(-.03,.03),h,z+r.in(-.03,.03)],s=r.in(.022,.036),t=r()*TAU;
        tri(stalk,[x-.005,0,z],[x+.005,0,z],p,[0,.8,.6]);const at=(g,q,y)=>[p[0]+Math.cos(t+g)*q,p[1]+y,p[2]+Math.sin(t+g)*q];
        for(let q=0;q<5;q++){const g=q/5*TAU;tri(hue,p,at(g-.55,s,.006),at(g+.55,s,.006),[0,1,.25]);}tri(heart,at(0,s*.35,.012),at(2.1,s*.35,.012),at(4.2,s*.35,.012),[0,1,.3]);}}}
  // fallen leaves: in heaps and along the borders, curled so that they catch the light
  if(season==='autumn'||winter){const hues=(season==='autumn'?['#a57a32','#95532b','#aa8a3c','#836330','#74462a']:['#7d6544','#6d583e','#8a7250']).map(c=>M(c,'cloth'));
    for(let i=0,n=Math.round((season==='autumn'?3800:500)*much),done=0;i<n&&done<n*.6;i++){const a=r()*TAU,D=Math.sqrt(r())*R*.85,x=Math.cos(a)*D,z=Math.sin(a)*D,f=floors(x,z),near=Math.min(f.earth,f.cobble,f.flags),heap=noise(x*.7+seed*5,z*.7);if(calmAt(x,z)||heap<.5&&!(Math.abs(near)<.25&&r.is(.6)))continue;
      const L=r.in(.032,.07),g=r()*TAU,c=Math.cos(g)*L,s=Math.sin(g)*L,y=r.in(.012,.035),hue=hues[heap*23+r()*2.2&&(Math.floor(heap*23+r()*2.2))%hues.length],lift=r.in(-.018,.018),n2=[r.in(-.4,.4),1,r.in(-.3,.5)];
      tri(hue,[x-c,y,z-s],[x-s*.55,y+lift,z+c*.55],[x+c,y,z+s],n2);tri(hue,[x-c,y,z-s],[x+c,y,z+s],[x+s*.55,y-lift*.5,z-c*.55],n2);done++;}}}
})();
