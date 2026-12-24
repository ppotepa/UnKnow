'use strict';
// ---------------------------------------------------------------- the skull and the face on it
// Seen from the side, level by level, in head heights: y, front, back, half width.
const LEVELS=[[.5,-.04,-.06,.01],[.488,.12,-.21,.17],[.44,.235,-.325,.265],[.36,.33,-.41,.34],[.25,.385,-.455,.378],[.14,.408,-.468,.388],[.06,.408,-.455,.38],[-.03,.398,-.42,.37],[-.11,.402,-.365,.366],[-.19,.4,-.285,.347],[-.27,.396,-.215,.32],[-.34,.388,-.165,.284],[-.4,.376,-.09,.228],[-.46,.35,.03,.15],[-.5,.28,.14,.05]];
// Bones that stand out and hollows between them: longitude, y, their spread, height, and what makes them stronger.
const BONES_OF_FACE=[[24,-.03,12,.05,-.034,'socket'],[23,.075,15,.032,.02,'brow'],[0,.05,7,.03,-.006,'brow'],[48,-.1,19,.055,.024,'cheeks'],[56,-.25,24,.085,-.02,'hollow'],[74,.07,16,.09,-.018,'temple'],[0,-.29,19,.05,.014,'mouth'],[0,-.325,14,.012,-.012,'mouth'],[0,-.385,14,.02,-.012,'mouth'],[0,-.44,16,.04,.03,'chin'],[96,-.29,24,.055,.024,'jaw'],[180,.02,40,.13,.012,'temple']];
// Noses: bridge, tip, how low the tip is, wings, hump.
const NOSES={straight:[.034,.082,-.18,.022,0],hooked:[.044,.088,-.21,.02,.03],button:[.018,.07,-.155,.024,0],broad:[.026,.074,-.17,.042,0],long:[.036,.098,-.225,.02,.012]};
const EYES={round:[.074,.05,0],almond:[.086,.042,.1],narrow:[.088,.03,.05],drooping:[.082,.04,-.16],wide:[.086,.056,0]};
const MOUTHS={plain:[.09,.02,0],full:[.085,.032,0],thin:[.1,.012,0],smile:[.1,.02,.03],stern:[.095,.015,-.025]};
const LONS=[];for(let l=-180;l<180;l+=Math.abs(l+.1)<30?2.5:Math.abs(l)<80?5:10)LONS.push(l);LONS.push(180);const ROWS=60,SKULLS=new Map();
function skullOf(o){const old=step(40,85,o.age),young=youngOf(o),id=[o.jawline,o.cheeks,o.chin,o.build,o.nose,old,young].join();let S=SKULLS.get(id);if(S)return S;if(SKULLS.size>300)SKULLS.clear();
  const force={socket:1+.4*old,brow:(.6+.6*o.jawline)*(1-.6*young),cheeks:o.cheeks*(1+.3*old),hollow:o.cheeks*(1+.8*old)*clamp(2.2-1.2*o.build,.2,1.6)*(1-1.5*young),temple:1+.7*old,mouth:1,chin:o.chin*(1-.5*young),jaw:o.jawline,nose:1-.38*young},[br,tip,ty,wing,hump]=NOSES[o.nose];
  const bones=[...BONES_OF_FACE,[0,-.03,4.6,.055,br,'nose'],[0,(ty-.02)/2,4.2,.05,(br+tip)*.42+hump,'nose'],[0,ty,5.2,.03,tip,'nose'],[8.5,ty-.012,4,.02,wing,'nose'],[0,ty-.055,6,.014,-.01,'nose']];
  const level=y=>{let i=0;while(i<LEVELS.length-2&&y<LEVELS[i+1][0])i++;const a=LEVELS[i],b=LEVELS[i+1],t=clamp((a[0]-y)/(a[0]-b[0]),0,1);return [mix(a[1],b[1],t),mix(a[2],b[2],t),mix(a[3],b[3],t)*mix(1,o.jawline*(1-.05*young),step(-.12,-.34,y))];};
  const point=(lon,y)=>{const [f,b,w]=level(y),l=lon*RAD,s=Math.sin(l),c=Math.cos(l);let up=0;for(const [bl,by,sl,sy,h,k] of bones){const d=Math.abs(lon)-bl,e=(d/sl)**2+((y-by)/sy)**2;if(e<9)up+=h*force[k]*Math.exp(-e/2);}const n=unit([s/w,0,c/((f-b)/2)]);return [w*s+n[0]*up,y,(f+b)/2+(f-b)/2*c+n[2]*up];};
  const ys=Array.from({length:ROWS+1},(_,q)=>.5*Math.sin(mix(90,-90,q/ROWS)*RAD));SKULLS.set(id,S={P:ys.map(y=>LONS.map(l=>point(l,y))),ys,level,id});return S;}
// The place at a longitude and a latitude, both in degrees.
function onSkull(S,lon,lat){const l=((lon+540)%360)-180;let i=0,j=LONS.length-1;while(j-i>1){const m=(i+j)>>1;if(LONS[m]<=l)i=m;else j=m;}const t=(l-LONS[i])/(LONS[i+1]-LONS[i]),v=clamp((90-lat)/180*ROWS,0,ROWS-1e-6),q=Math.floor(v);return mixv(mixv(S.P[q][i],S.P[q][i+1],t),mixv(S.P[q+1][i],S.P[q+1][i+1],t),v-q);}
// Keeps a point out of the head and the neck: k is how far from the bone.
function outside(S,p,k){if(p[1]>.2){const x=p[0]/.392,y=(p[1]-.1)/.402,z=(p[2]+.032)/.442,d=Math.hypot(x,y,z);if(d<k&&d>1e-6){const e=k/d;return [p[0]*e,.1+(p[1]-.1)*e,-.032+(p[2]+.032)*e];}return p;}
  let f,b,w;if(p[1]<-.44){w=.21;f=.17;b=-.25;}else [f,b,w]=S.level(p[1]);const m=(f+b)/2,d=(f-b)/2,x=p[0]/w,z=(p[2]-m)/d,r=Math.hypot(x,z);if(r<k&&r>1e-6)return [p[0]*k/r,p[1],m+(p[2]-m)*k/r];return p;}

// What is drawn on the skin of the head. X runs across the face and Y up, in head heights.
function face(B){const {o,sc,c,clock}=B,[lookX,lookY]=(q=>[clamp(q[0]*.06,-.026,.026),clamp(q[1]*.05,-.014,.014)])(B.pose.eyes||[0,0]) /* where the eyes look, beside the head: [left, up] in radians */,M=(col,kind='flat',w=1)=>sc.mat(col,kind,null,w),old=step(40,80,o.age),shut=(()=>{const x=(clock+9*(lot(o,95)+1))/3.3,i=Math.floor(x),a=.42+.38*lot(o,96,i)*Math.min(1,TUNE.vary),s=(x-i-a)*3.3;return B.pose.shut||s>0&&s<.13||TUNE.vary>0&&lot(o,97,i)>.6&&s>.24&&s<.35;})(),[ea,eb,tilt]=EYES[o.eyes].map((v,i)=>i<2?v*TUNE.eyeSize*(1+.16*youngOf(o)):v),[ma,mb2,curve]=MOUTHS[o.mouth],mood=moodFace(o),chat=mood.open*.3*Math.max(0,Math.min(1,o.feel&&o.feel.cold/50||0))*Math.abs(Math.sin(clock*31)),open=(o.talk?Math.abs(Math.sin(clock*9)*Math.sin(clock*3.7)):0)+mood.open*.45+chat+(B.pose.open||0),frown=Math.max(0,-mood.browIn),wounds=TUNE.feeling&&o.feel&&o.feel.wounds||[];
  const white=M('#e9e2d6','skin',1.5),iris=M(c.eyes,'leather',2.2),pupil=M(blendc(c.eyes,'#0c0812',.8),'leather',2),glint=M('#ffffff','flat',1.2),lash=M(blendc(c.skin,'#1c1018',.86),'cloth',1.7),brow=M(blendc(c.hair,'#1c1018',.25),'cloth',1.4),lip=M(blendc(c.skin,'#a03c40',.5),'skin',1.7),dark=M('#4a1c24','cloth',1.5),red=M(blendc(c.skin,'#b03a34',.65),'skin',1.4),rosy=M(blendc(c.skin,'#d2574c',.3),'skin'),spot=M(blendc(c.skin,'#7a4020',.45),'skin'),scalp=B.scalp&&M(blendc(c.hair,c.skin,B.scalp.thin),'skin'),stub=M(blendc(c.skin,c.hair,.42),'skin'),under=M(blendc(c.skin,c.hair,.75),'skin'),bearded=BEARDS[o.beard];
  const nose=NOSES[o.nose],ny=nose[2],cuts=wounds.filter(w=>w.part==='face'||w.part==='head'),lid=Math.max(mood.lid,B.pose.lid||0),bend=curve+mood.curve*.05,hot=mood.flush>.2&&M(blendc(c.skin,'#c2342c',.18+.3*mood.flush),'skin'),sunk=mood.pale>.3&&M(blendc(c.skin,'#6a5a72',.22+.2*mood.pale),'skin');
  return (u,Y,h)=>{const X=u*.007,ax=Math.abs(X),d=Math.abs(u);h.l=(noise(u*.35,Y*60)-.5)*.035;
    if(B.scalp){const lat=Math.asin(clamp(Y*2,-1,1))/RAD+(noise(u*.5,Y*40)-.5)*5;if(lat>B.scalp.low(d,u)&&!(B.scalp.high&&lat>B.scalp.high(d))){h.m=scalp;h.l+=(noise(u*1.7,Y*170)-.5)*.3;return;}}
    if(d>84)return;
    // a cut and the blood from it: on the cheek, or from under the hair down the brow
    for(const w of cuts){const x=(w.right?-X:X),up=w.part==='head',t=up?(.26-Y)/.2:(-.02-Y)/.2,mid=up?.17+.025*Math.sin(t*7):.2+.11*t,q=Math.abs(x-mid);if(t>0&&t<.35+.22*w.depth&&q<(.008+.007*w.depth)*(1-.5*t)){h.m=red;h.l-=.12;return;}if(t>0&&t<1&&q<.04+.008*w.depth&&!up)h.l-=.05*w.depth;}
    if(hot&&Math.hypot((ax-.23)/.11,(Y+.125)/.085)+(noise(u*.4,Y*30)-.5)*.6<1)h.m=hot;
    // eyes
    const dx=(ax-.168),dy=Y+.022-tilt*dx,e=1-(dx/ea)*(dx/ea);if(sunk&&Math.hypot(dx/.1,(dy+.055)/.04)<1)h.m=sunk;if(e>0){const wide=Math.max(0,-lid),low=Math.max(0,lid),up=eb*Math.pow(e,.7)*(1+.5*wide-.85*low),lo=-eb*.72*e*(1+.3*wide-.3*low);if(shut){if(Math.abs(dy+.012)<.011){h.m=lash;return;}}
      else if(dy<up&&dy>lo){const r=Math.hypot(ax-.166-(X<0?-lookX:lookX),dy-.003-lookY),g=Math.hypot(X-(X<0?-.182:.15)-lookX,dy-.02-lookY);h.l=dy>up-.016?-.22:0;if(g<.013){h.m=glint;h.l=.5;}else if(r<.021){h.m=pupil;h.l=-.1;}else if(r<.043){h.m=iris;h.l+=.14-r*2+(dy<0?.12:0);}else h.m=white;return;}
      if(dy>=up&&dy<up+.017+.012*low){h.m=lash;return;}if(dy>up+.028&&dy<up+.04)h.l-=.16;if(dy<=lo&&dy>lo-.012)h.l-=.16;if(old>.1&&Math.abs(dy-lo+.045)<.01)h.l-=.2*old;}
    // brows: short hairs that thin out to the side
    const by=Y-.088-mood.browUp*.032-mood.browIn*(.175-ax)*.6-(o.mouth==='stern'?(ax-.16)*.35:0)+Math.pow((ax-.15)/.1,2)*.018,bw=.0175*o.brows*(1-.35*youngOf(o))*(1-.55*step(.17,.26,ax))*(1+.45*Math.min(1,Math.abs(mood.browIn)));
    if(frown>.3&&ax>.022&&ax<.048&&Y>.04&&Y<.05+.09*frown){h.l-=.26*frown;}if(mood.browUp>.45&&ax<.19&&Math.abs(Y-.19-.01*Math.cos(X*18))<.007)h.l-=.2*mood.browUp;if(ax>.07&&ax<.262&&Math.abs(by)<bw&&noise(u*1.1+by*160,Y*50)>.22-.1*o.brows){h.m=brow;h.l+=(noise(u*2,Y*80)-.5)*.2;return;}
    // nostrils and lips
    if(Math.hypot((ax-.026-nose[3]*.25)/.015,(Y-ny+.042)/.009)<1){h.m=dark;return;}
    const wd=ma*(1+.14*Math.max(0,-mood.curve)),my=Y+.327-bend*(Math.pow(X/wd,2)*1.5-.35),k=1-(X/wd)*(X/wd);if(mood.curve<-.3&&ax>wd*.92&&ax<wd*1.2&&Math.abs(Y+.327-bend*1.3+(ax-wd)*.6)<.008){h.m=dark;return;}if(k>0){const gap=.004+.045*Math.min(1,open)*k;if(Math.abs(my)<gap+.0015){h.m=dark;return;}if(my>0&&my<gap+.006+mb2*1.05*Math.pow(k,.6)*(ax<.018?.8:1)){h.m=lip;h.l-=.07;return;}if(my<0&&my>-gap-.008-mb2*1.35*Math.pow(k,.7)){h.m=lip;h.l+=.05;return;}}
    if(o.scar){const t=(Y+.02)/-.22,sx=.255+.05*t+.006*Math.sin(t*9);if(t>-.6&&t<1&&X>0){const q=Math.abs(X-sx);if(q<.008){h.m=red;h.l-=.05;return;}if(q<.018)h.l+=.08;}}
    if(o.flush&&Math.hypot((ax-.235)/.085,(Y+.135)/.06)+(noise(u*.4,Y*30)-.5)*.5<1)h.m=rosy;
    if(o.freckles&&ax<.3&&Y<-.04&&Y>-.21){const a=Math.floor(X/.03),b=Math.floor(Y/.028),q=hash(a*7+b*31);if(q>.45&&Math.hypot(X/.03-a-.2-.6*hash(a+b*5),Y/.028-b-.2-.6*hash(a*3+b))<.27)h.m=spot;}
    // years: brow, corners of the eyes, folds beside the nose
    if(old>.1){for(const [y0,s] of[[.17,1],[.215,.9],[.262,.6]])if(Math.abs(Y-y0-.008*Math.sin(X*22+y0*40))<.006&&ax<.22*s)h.l-=.2*old;const f=ax-.075-(ny+.02-Y)*.42;if(Math.abs(f)<.009&&Y<ny+.02&&Y>-.36)h.l-=.24*old;if(ax>.26&&ax<.33&&Math.abs(Math.abs(Y+.025)-(ax-.25)*.45)<.006)h.l-=.18*old;}
    if(bearded.high&&Math.asin(clamp(Y*2,-1,1))/RAD<bearded.high(d)&&!(ax<.1&&Math.abs(my)<.03)){const n=noise(u*1.6,Y*190);if(bearded.shade){if(n>.32)h.m=stub;}else h.m=under;h.l+=(n-.5)*.2;}};}
function head(B){const {sc,H,h,j,f,o,m}=B,S=H.skull,M=f.head,at=j.head;let i=0;const n=LONS.length,mood=moodFace(o);
  // blood gone from the face or risen to it, the same on neck and hands
  let skin=B.c.skin;if(mood.pale>0)skin=blendc(skin,'#cdd0d4',.42*mood.pale);if(mood.flush>0)skin=blendc(skin,'#c8483c',.22*mood.flush);if(skin!==B.c.skin&&m.skin!==undefined)sc.mats[m.skin].c=rgb(skin);
  m.face=sc.mat(skin,'skin',face(B));
  sc.surf('head',m.face,0,0,()=>{const p=S.P[(i/n)|0][i%n];i++;return [at[0]+(M[0][0]*p[0]+M[1][0]*p[1]+M[2][0]*p[2])*h,at[1]+(M[0][1]*p[0]+M[1][1]*p[1]+M[2][1]*p[2])*h,at[2]+(M[0][2]*p[0]+M[1][2]*p[1]+M[2][2]*p[2])*h];},{rowsAt:S.ys,colsAt:LONS});
  // ears: a rim and a hollow
  const ear=sc.mat(skin,'skin',(u,v,t)=>{const y=Math.cos(v*Math.PI),z=Math.sin(v*Math.PI)*Math.cos(u*RAD),r=Math.hypot(y*.9,z);t.l=r<.55?-.28:r<.72?-.1:.04;});
  if(!HATS[o.hat].wrap)for(const s of[-1,1])sc.ball('ear',ear,B.at(s*.385,-.055,-.035),mm(mm(M,ry(s*-.42)),rz(s*-.12)),[h*.026,h*.092,h*.056],2,9,12);}
