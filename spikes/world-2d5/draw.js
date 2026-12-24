'use strict';
// ---------------------------------------------------------------- one picture of the world: solids and people under one camera and one light
// The still world is worked out once for a camera and kept with its depth; people are drawn into it, picture by picture.

// A camera: at (the place it looks at), yaw (degrees round it, 0 from the south, 90 from the east), pitch (degrees above the ground),
// roll, span (how many metres are seen from top to bottom at that place) and fov (degrees; 0: flat, as a map is, without perspective).
// A camera may instead say where its eye stands: {eye:[x,y,z], at:[x,y,z], fov, roll}.
function lens(c,w,h){const fov=c.fov||0;let {yaw=0,pitch=45,span=14}=c,dist;if(c.eye){const d=sub(c.eye,c.at),l=len(d);yaw=Math.atan2(d[0],d[2])/RAD;pitch=Math.asin(clamp(d[1]/l,-1,1))/RAD;dist=l;span=2*l*Math.tan((fov||40)*RAD/2);}
  const flat=!c.eye&&fov<1,R=mm(rz((c.roll||0)*RAD),mm(rx(pitch*RAD),ry(-yaw*RAD))),S=h/span;if(!c.eye)dist=flat?400:span/2/Math.tan(fov*RAD/2);
  return lensOf(R,c.at,S,w/2+(c.shift?.[0]||0)*S,h/2,dist,flat);}
// view: x right, y up, z toward the eye. key: what a map keeps for each point, larger is nearer.
function lensOf(R,at,S,cx,cy,dist,flat){const back=add(at,mul([R[0][2],R[1][2],R[2][2]],dist));return {R,at,S,cx,cy,dist,flat,near:.12,eye:back,toEye:unit(sub(back,at)),
  view(p){return app(R,sub(p,at));},
  // picture point and distance along the line of sight -> place in the world
  place(x,y,key,out){const depth=flat?0:1/key,z=flat?key:dist-depth,f=flat?1/S:depth/(S*dist),a=(x-cx)*f,b=(cy-y)*f;out[0]=R[0][0]*a+R[0][1]*b+R[0][2]*z+at[0];out[1]=R[1][0]*a+R[1][1]*b+R[1][2]*z+at[1];out[2]=R[2][0]*a+R[2][1]*b+R[2][2]*z+at[2];return out;},
  // world -> [x, y, key], or null behind the eye
  see(p){const v=this.view(p);if(flat)return [cx+v[0]*S,cy-v[1]*S,v[2]];const d=dist-v[2];if(d<.05)return null;const f=S*dist/d;return [cx+v[0]*f,cy-v[1]*f,1/d];},
  depth:key=>flat?dist-key:1/key};}

// ---------------------------------------------------------------- the world: triangles of all things in one list
class World{
  constructor(){this.v=new Float32Array(8*65536);this.i=new Int32Array(3*65536);this.tm=new Uint16Array(65536);this.tp=new Uint16Array(65536);this.clear();}
  clear(){this.nv=this.nt=0;this.mats=[];this.partTag=[];this.lamps=[];this.lumps=[];this.lo=[1e9,1e9,1e9];this.hi=[-1e9,-1e9,-1e9];return this;}
  room(n,t){while((this.nv+n)*8>this.v.length){const b=new Float32Array(this.v.length*2);b.set(this.v);this.v=b;}while(this.nt+t>this.tm.length){const b=new Int32Array(this.i.length*2);b.set(this.i);this.i=b;for(const k of['tm','tp']){const c=new Uint16Array(this[k].length*2);c.set(this[k]);this[k]=c;}}}
  // Takes a list of triangles ({v,i,tm,tp,nv,nt,mats,parts?}) in, moved to `at`, turned (degrees) and scaled. ground: too wide to fit the shadows to.
  take(k,{at=[0,0,0],turn=0,scale=1,ground=false,thing=-1,airy=false}={}){const {v,i}=k,c=Math.cos(turn*RAD),s=Math.sin(turn*RAD),n0=this.nv,t0=this.nt,m0=this.mats.length,p0=this.partTag.length;this.room(k.nv,k.nt);const V=this.v,lo=[1e9,1e9,1e9],hi=[-1e9,-1e9,-1e9];
    for(let q=0,o=n0*8;q<k.nv*8;q+=8,o+=8){const x=v[q]*scale,y=v[q+1]*scale,z=v[q+2]*scale,X=x*c+z*s+at[0],Y=y+at[1],Z=z*c-x*s+at[2];V[o]=X;V[o+1]=Y;V[o+2]=Z;V[o+3]=v[q+3]*c+v[q+5]*s;V[o+4]=v[q+4];V[o+5]=v[q+5]*c-v[q+3]*s;V[o+6]=v[q+6];V[o+7]=v[q+7];if(X<lo[0])lo[0]=X;if(X>hi[0])hi[0]=X;if(Y<lo[1])lo[1]=Y;if(Y>hi[1])hi[1]=Y;if(Z<lo[2])lo[2]=Z;if(Z>hi[2])hi[2]=Z;}
    let most=0;for(let t=0;t<k.nt;t++){const o=(t0+t)*3;this.i[o]=i[t*3]+n0;this.i[o+1]=i[t*3+1]+n0;this.i[o+2]=i[t*3+2]+n0;this.tm[t0+t]=k.tm[t]+m0;const p=k.tp[t];if(p>most)most=p;this.tp[t0+t]=p+p0;}
    for(const m of k.mats)this.mats.push({glow:0,...m,base:m0});const names=k.parts?.length??0;for(let p=0;p<Math.max(names,most+1);p++)this.partTag.push(k.tagOf?.[p]||'');
    for(const l of k.lamps||[]){const p=mul(l.p,scale);this.lamps.push({...l,p:[p[0]*c+p[2]*s+at[0],p[1]+at[1],p[2]*c-p[0]*s+at[2]]});}
    this.nv+=k.nv;this.nt+=k.nt;this.lumps.push({t0,t1:this.nt,v0:n0,v1:this.nv,lo,hi,ground,thing,airy});if(!ground)for(let a=0;a<3;a++){this.lo[a]=Math.min(this.lo[a],lo[a]);this.hi[a]=Math.max(this.hi[a],hi[a]);}return this;}
}

// ---------------------------------------------------------------- filling triangles
let PX=new Float32Array(0),PY=PX,PK=PX;
const CORNERS=[0,1,2,3,4,5,6,7];
// Draws the triangles of F through lens T into key/ids (w by h). code(t) is what ids keeps; skip(part, mat) leaves one out. Tells the box it touched.
function fill(F,T,w,h,key,ids,mark,skip,near=null){
  if(PX.length<F.nv){PX=new Float32Array(F.nv);PY=new Float32Array(F.nv);PK=new Float32Array(F.nv);}
  const {R,at,S,cx,cy,dist,flat}=T,V=F.v,I=F.i,touched=[w,-1,h,-1],lim=T.near;
  const tri=(ax,ay,ak,bx,by,bk,dx,dy,dk,id)=>{const area=(bx-ax)*(dy-ay)-(by-ay)*(dx-ax);if(area<1e-6&&area>-1e-6)return;let lo=ay<by?ay:by,hi=ay>by?ay:by;if(dy<lo)lo=dy;if(dy>hi)hi=dy;let y0=Math.ceil(lo-.5),y1=Math.ceil(hi-.5)-1;if(y0<0)y0=0;if(y1>h-1)y1=h-1;if(y0>y1)return;
    const gx=((bk-ak)*(dy-ay)-(dk-ak)*(by-ay))/area,gy=((dk-ak)*(bx-ax)-(bk-ak)*(dx-ax))/area,top=Math.max(ak,bk,dk);
    for(let y=y0;y<=y1;y++){const py=y+.5;let l=1e9,r=-1e9;if((ay<=py)!==(by<=py)){const x=ax+(py-ay)/(by-ay)*(bx-ax);if(x<l)l=x;if(x>r)r=x;}if((by<=py)!==(dy<=py)){const x=bx+(py-by)/(dy-by)*(dx-bx);if(x<l)l=x;if(x>r)r=x;}if((dy<=py)!==(ay<=py)){const x=dx+(py-dy)/(ay-dy)*(ax-dx);if(x<l)l=x;if(x>r)r=x;}
      let x0=Math.ceil(l-.5),x1=Math.ceil(r-.5)-1;if(x0<0)x0=0;if(x1>w-1)x1=w-1;if(x0>x1)continue;if(x0<touched[0])touched[0]=x0;if(x1>touched[1])touched[1]=x1;if(y<touched[2])touched[2]=y;if(y>touched[3])touched[3]=y;
      let k=ak+gx*(x0+.5-ax)+gy*(py-ay),i=y*w+x0;const e=y*w+x1;for(;i<=e;i++,k+=gx){const q=k>top?top:k;if(q>key[i]){key[i]=q;if(ids)ids[i]=id;}}}};
  const cut=[];
  for(const L of F.lumps){
    if(near&&(L.lo[0]>near.p[0]+near.r||L.hi[0]<near.p[0]-near.r||L.lo[1]>near.p[1]+near.r||L.hi[1]<near.p[1]-near.r||L.lo[2]>near.p[2]+near.r||L.hi[2]<near.p[2]-near.r))continue;
    // a crown the eye stands in is left out, else its leaves would hide the world
    if(ids&&L.airy&&!flat&&T.eye.every((e,a)=>e>L.lo[a]-.6&&e<L.hi[a]+.6))continue;
    // a thing wholly outside the picture is passed over
    if(!L.ground){let a=1e9,b=-1e9,c=1e9,d=-1e9,all=true;for(const n of CORNERS){const q=T.see([n&1?L.hi[0]:L.lo[0],n&2?L.hi[1]:L.lo[1],n&4?L.hi[2]:L.lo[2]]);if(!q){all=false;break;}a=Math.min(a,q[0]);b=Math.max(b,q[0]);c=Math.min(c,q[1]);d=Math.max(d,q[1]);}if(all&&(b<0||a>w||d<0||c>h))continue;}
    for(let n=L.v0,o=L.v0*8;n<L.v1;n++,o+=8){const x=V[o]-at[0],y=V[o+1]-at[1],z=V[o+2]-at[2],X=R[0][0]*x+R[1][0]*y+R[2][0]*z,Y=R[0][1]*x+R[1][1]*y+R[2][1]*z,Z=R[0][2]*x+R[1][2]*y+R[2][2]*z;
      if(flat){PX[n]=cx+X*S;PY[n]=cy-Y*S;PK[n]=Z;}else{const d=dist-Z;if(d<lim){PK[n]=-1;PX[n]=n;}else{const f=S*dist/d;PX[n]=cx+X*f;PY[n]=cy-Y*f;PK[n]=1/d;}}}
    for(let t=L.t0;t<L.t1;t++){if(skip&&skip(F.tp[t],F.tm[t]))continue;const a=I[t*3],b=I[t*3+1],c=I[t*3+2];
      if(!flat&&(PK[a]<0||PK[b]<0||PK[c]<0)){if(PK[a]<0&&PK[b]<0&&PK[c]<0)continue;
        // a corner is behind the eye: only what lies before it is drawn
        cut.length=0;const P=[a,b,c].map(n=>{const o=n*8,q=T.view([V[o],V[o+1],V[o+2]]);return [q[0],q[1],dist-q[2]];});for(let n=0;n<3;n++){const p=P[n],q=P[(n+1)%3];if(p[2]>=lim)cut.push(p);if((p[2]>=lim)!==(q[2]>=lim)){const u=(lim-p[2])/(q[2]-p[2]);cut.push([mix(p[0],q[0],u),mix(p[1],q[1],u),lim]);}}
        const s=cut.map(p=>{const f=S*dist/p[2];return [cx+p[0]*f,cy-p[1]*f,1/p[2]];});for(let n=2;n<s.length;n++)tri(...s[0],...s[n-1],...s[n],mark+t);continue;}
      tri(PX[a],PY[a],PK[a],PX[b],PY[b],PK[b],PX[c],PY[c],PK[c],mark+t);}}
  return touched;}

// ---------------------------------------------------------------- light
// What lets light through or gives it does not throw a shadow.
const CLEAR_KINDS={glass:1,glow:1};
// Light of an hour of the day (0..24) and a weather: where the sun stands, the colours of sun, sky and what the ground gives back.
const WEATHER={clear:['Clear',1,1,.16],cloudy:['Cloudy',.5,1.28,.12],rain:['Rain',.14,1.12,.4],fog:['Fog',.2,1.05,1.6]};
function lightOf({hour=15,weather='clear',haze=1}={}){const [,sun,sky,fog]=WEATHER[weather],t=(hour-6)/12,day=step(5.2,7.6,hour)*(1-step(18.4,20.8,hour)),low=1-step(.05,.45,Math.sin(clamp(t,0,1)*Math.PI)),night=1-day;
  // the sun goes from the east over the south to the west, the moon stands in the south-west
  const up=day>.04,a=up?mix(-78,78,clamp(t,0,1)):28,e=up?mix(9,56,Math.sin(clamp(t,0,1)*Math.PI)):48,dir=unit([-Math.sin(a*RAD)*Math.cos(e*RAD),Math.sin(e*RAD),Math.cos(a*RAD)*Math.cos(e*RAD)]);
  const m3=(a,b,k)=>a.map((x,i)=>mix(x,b[i],k)),s=up?mul(m3([.66,.6,.5],[.8,.52,.32],low),sun*step(0,.35,day)):mul([.13,.17,.27],sun);
  return {dir,sun:s,sky:mul(m3([.185,.225,.37],m3([.5,.535,.62],[.5,.47,.55],low*.7),day),sky),back:mul(m3([.03,.035,.06],[.16,.15,.12],day),sky),night,day,fog:fog*haze,mist:m3([22,27,48],m3([188,203,214],[226,164,120],low*.8),day),up};}

// A view of a light: a map of what is nearest to it.
class Shade{
  constructor(n){this.n=n;this.key=new Float32Array(n*n);}
  // sun or sky: everything between lo and hi, seen along dir
  fit(dir,lo,hi){const R=mm(rx(Math.asin(clamp(dir[1],-1,1))),ry(-Math.atan2(dir[0],dir[2]))),mid=mul(add(lo,hi),.5);let ex=.1,ey=.1;for(const c of CORNERS){const v=app(R,[c&1?hi[0]-mid[0]:lo[0]-mid[0],c&2?hi[1]-mid[1]:lo[1]-mid[1],c&4?hi[2]-mid[2]:lo[2]-mid[2]]);ex=Math.max(ex,Math.abs(v[0]));ey=Math.max(ey,Math.abs(v[1]));}
    this.T=lensOf(R,mid,this.n*.49/Math.max(ex,ey),this.n/2,this.n/2,400,true);this.key.fill(-1e9);return this;}
  // a lamp at p looking along dir, `wide` degrees
  aim(p,dir,wide,near=.05){const d=unit(dir),R=mm(rx(Math.asin(clamp(-d[1],-1,1))),ry(-Math.atan2(-d[0],-d[2]))),dist=1;this.T=lensOf(R,add(p,mul(d,dist)),this.n/2/Math.tan(wide*RAD/2),this.n/2,this.n/2,dist,false);this.T.near=near;this.key.fill(-1e9);return this;}
  draw(F,skip,near){fill(F,this.T,this.n,this.n,this.key,null,0,skip,near);return this;}
  holds(x,y,z){const {R,at,S,cx,cy}=this.T,a=x-at[0],b=y-at[1],c=z-at[2],px=cx+(R[0][0]*a+R[1][0]*b+R[2][0]*c)*S,py=cy-(R[0][1]*a+R[1][1]*b+R[2][1]*c)*S;return px>3&&py>3&&px<this.n-4&&py<this.n-4;}
  // whether anything of the map may stand between the light and a place: a quick first question
  meets(x,y,z,bias){const {R,at,S,cx,cy,dist,flat}=this.T,a=x-at[0],b=y-at[1],c=z-at[2],X=R[0][0]*a+R[1][0]*b+R[2][0]*c,Y=R[0][1]*a+R[1][1]*b+R[2][1]*c;const Z=R[0][2]*a+R[1][2]*b+R[2][2]*c;let px,py,k;if(flat){px=cx+X*S;py=cy-Y*S;k=Z+bias;}else{const d=dist-Z;if(d<.05)return false;const f=S*dist/d;px=cx+X*f;py=cy-Y*f;k=1/Math.max(.02,d-bias);}
    const n=this.n,i=Math.floor(px-.5),j=Math.floor(py-.5);if(i<1||j<1||i>n-3||j>n-3)return false;const o=j*n+i,K=this.key;return K[o]>k||K[o+1]>k||K[o+n]>k||K[o+n+1]>k;}
  // the light of the sky: far less sharp than any other
  wide(x,y,z,bias){const {R,at,S,cx,cy}=this.T,a=x-at[0],b=y-at[1],c=z-at[2],px=cx+(R[0][0]*a+R[1][0]*b+R[2][0]*c)*S,py=cy-(R[0][1]*a+R[1][1]*b+R[2][1]*c)*S,k=R[0][2]*a+R[1][2]*b+R[2][2]*c+bias,n=this.n,K=this.key;let s=0;for(let q=0;q<13;q++){const A=Math.round(px+WIDE[q][0]*S),B=Math.round(py+WIDE[q][1]*S);if(A<0||B<0||A>=n||B>=n||k+WIDE[q][2]>=K[B*n+A])s++;}return s/13;}
  // how much of the light reaches a place: 0..1, softened over its neighbours
  open(x,y,z,bias,soft=1){const {R,at,S,cx,cy,dist,flat}=this.T,a=x-at[0],b=y-at[1],c=z-at[2],X=R[0][0]*a+R[1][0]*b+R[2][0]*c,Y=R[0][1]*a+R[1][1]*b+R[2][1]*c,Z=R[0][2]*a+R[1][2]*b+R[2][2]*c;let px,py,k;if(flat){px=cx+X*S;py=cy-Y*S;k=Z+bias;}else{const d=dist-Z;if(d<.05)return 1;const f=S*dist/d;px=cx+X*f;py=cy-Y*f;k=1/Math.max(.02,d-bias);}
    const n=this.n,K=this.key;let s=0;const qx=px-.5,qy=py-.5,i=Math.floor(qx),j=Math.floor(qy);if(i<1||j<1||i>n-3||j>n-3)return 1;
    if(soft<=1){const u=qx-i,v=qy-j,o=j*n+i;return (k>=K[o]?(1-u)*(1-v):0)+(k>=K[o+1]?u*(1-v):0)+(k>=K[o+n]?(1-u)*v:0)+(k>=K[o+n+1]?u*v:0);}
    for(let q=0;q<9;q++){const A=Math.round(px+((q%3)-1)*soft),B=Math.round(py+((q/3|0)-1)*soft);if(A<0||B<0||A>=n||B>=n){s++;continue;}if(k>=K[B*n+A])s++;}return s/9;}
}
const WIDE=Array.from({length:13},(_,i)=>{const r=1.25*Math.sqrt(i/12),a=i*2.4;return [r*Math.cos(a),r*Math.sin(a),r*1.1];}); // metres round a place
const SIDES=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];

// ---------------------------------------------------------------- the picture
class Picture{
  // W by H points; each is worked out from q by q finer ones.
  constructor(W,H,q=2){this.size(W,H,q);this.sunMap=new Shade(2048);this.skyMap=new Shade(512);this.own=new Shade(512);this.hide=new Set();this.lampMaps=[];this.live=null;this.wind=0;}
  size(W,H,q=2){this.W=W;this.H=H;this.q=q;const n=W*H*q*q;this.w=W*q;this.h=H*q;this.key0=new Float32Array(n);this.ids0=new Int32Array(n);this.key=new Float32Array(n);this.ids=new Int32Array(n);this.still=new Uint8ClampedArray(W*H*4);this.out=new Uint8ClampedArray(W*H*4);this.fresh=true;return this;}
  // The still world and its light. Call again when something in it, the hour or what is hidden has changed; turning the camera does not need it.
  // inside: the camera stands in a room, so the light of its windows is worked out too.
  // most: how many lamps throw shadows. rough: smaller maps, for a quick look while something is being dragged.
  setWorld(F,light,{hide=[],most=8,rough=false,inside=false}={}){this.F=F;this.inside=inside;this.light=lightOf(light);this.hide=new Set(hide);const N=rough?1024:2048;if(this.sunMap.n!==N)this.sunMap=new Shade(N);
    const lo=F.lo[0]>F.hi[0]?[-5,0,-5]:F.lo.slice(),hi=F.lo[0]>F.hi[0]?[5,3,5]:F.hi.slice();lo[1]=Math.min(lo[1],0);const tight=(a,m)=>{const c=(lo[a]+hi[a])/2;lo[a]=Math.max(lo[a],c-m);hi[a]=Math.min(hi[a],c+m);};tight(0,34);tight(2,34);this.lo=lo;this.hi=hi;
    const mats=F.mats,clear=(p,m)=>mats[m].kind in CLEAR_KINDS||mats[m].through;this.clear=clear;const solid=(p,m)=>clear(p,m)||this.hide.has(F.partTag[p])&&F.partTag[p]!=='roof';
    this.solid=solid;this.rough=rough;this.nearFor='';this.sunMap.fit(this.light.dir,lo,hi).draw(F,solid);this.skyMap.fit([0,1,1e-4],lo,hi).draw(F,solid);
    const window=this.light.day*(WEATHER[light?.weather]?.[2]??1);this.lamps=F.lamps.filter(l=>l.when==='always'||(l.when==='day'?inside&&window>.03:this.light.night>.02)).map(l=>({...l,k:l.when==='day'?l.strength*window:l.when==='always'?l.strength*mix(.45,1,this.light.night):l.strength*this.light.night}));
    this.lamps.sort((a,b)=>b.k*b.reach-a.k*a.reach);this.lamps.slice(0,rough?0:inside&&most?Math.max(most,14):most).forEach((l,i)=>{const n=l.when==='day'?128:l.k>.8?384:256;let maps=this.lampMaps[i];if(!maps||maps[0].n!==n)maps=this.lampMaps[i]=SIDES.map(()=>new Shade(n));SIDES.forEach((d,s)=>maps[s].aim(l.p,d,95,l.when==='always'?.05:.55).draw(F,solid,{p:l.p,r:l.reach}));l.maps=maps;});this.live=null;return this;}
  look(camera){this.T=lens(camera,this.w,this.h);this.span=camera.span||6;return this;}
  // A finer map of the sun's shadows round the place looked at, so that their edges stay clean from near.
  sharpen(){const {T,span,F}=this;this.near=null;if(this.rough||this.light.sun[0]<.03)return;const a=T.at,r=clamp(span*(T.flat?this.w/this.h*.62:1),3,14),key=[...a,r].map(x=>x.toFixed(1)).join();this.near=this.nearMap||(this.nearMap=new Shade(2048));if(this.nearFor===key)return;this.nearFor=key;
    // what stands between that place and the sun counts too: the map is only as wide as the place, but as deep as the world
    this.near.fit(this.light.dir,[a[0]-r,Math.max(-.2,a[1]-r),a[2]-r],[a[0]+r,a[1]+r*.6,a[2]+r]).draw(F,this.solid);}
  // The still picture, whole.
  drawStill(){for(const _ of this.stillParts(this.H));return this.out;}
  // The same, some rows at a time, so that a page stays alive: for(const part of picture.stillParts(40)) ...; each part is how much is done, 0..1.
  *stillParts(rows=40){this.sharpen();const {F,T,w,h}=this;this.key0.fill(-1e9);this.ids0.fill(-1);const hide=this.hide,skip=hide.size?p=>hide.has(F.partTag[p]):null;fill(F,T,w,h,this.key0,this.ids0,0,skip);this.key.set(this.key0);this.ids.set(this.ids0);this.live=null;this.drawn=this.bodies=null;this.leaves=null;this.outline(0,0,this.W-1,this.H-1);yield 0;for(let y=0;y<this.H;y+=rows){const e=Math.min(this.H,y+rows);this.resolve(0,y,this.W-1,e-1,this.still,null);this.out.set(this.still.subarray(y*this.W*4,e*this.W*4),y*this.W*4);yield e/this.H;}}
  // Leaves and grass that stand up move a little in the wind: a point of a crown shows its neighbour for a moment. wind 0..1, clock in seconds.
  sway(clock){const {W,H,F,q,w,ids0,still,out}=this,k=this.wind;if(!this.leaves){const L=[];for(let y=2;y<H-2;y++)for(let x=2;x<W-2;x++){const id=ids0[(y*q+(q>>1))*w+x*q+(q>>1)];if(id>=0&&F.mats[F.tm[id]].kind==='leaf')L.push(y*W+x);}this.leaves=Int32Array.from(L);this.leafy=new Uint8Array(W*H);for(const i of L)this.leafy[i]=1;}
    const metre=this.T.S/q,big=clamp(metre*.03*k,0,2.4)+k*.55,a=new Uint32Array(still.buffer),b=new Uint32Array(out.buffer),M=this.leafy;for(const i of this.leaves){const x=i%W,y=i/W|0,u=x/metre,v=y/metre,g=Math.sin(u*.8+v*.5-clock*1.7)*.6+Math.sin(u*5.1-v*4.3+clock*3.9)*.5,j=i+Math.round(g*big)+Math.round(Math.sin(u*4.7+v*6.1+clock*3.1)*big*.45)*W;b[i]=a[M[j]?j:i];}}
  // People (a World of their own) into the still picture. Only what they and their shadows touch is worked out again.
  drawLive(P,clock=0){const {w,h,q,W,H,T,light,still,out}=this;
    // what the last moment changed goes back to the still picture
    for(const [x0,y0,x1,y1] of this.drawn||[])for(let y=y0;y<=y1;y++)out.set(still.subarray((y*W+x0)*4,(y*W+x1+1)*4),(y*W+x0)*4);
    this.live=null;for(const [x0,y0,x1,y1] of this.bodies||[]){for(let y=y0*q;y<(y1+1)*q;y++){const o=y*w+x0*q,e=y*w+(x1+1)*q;this.key.set(this.key0.subarray(o,e),o);this.ids.set(this.ids0.subarray(o,e),o);}this.outline(x0,y0,x1,y1);}
    if(this.wind>0)this.sway(clock);this.drawn=[];this.bodies=[];if(!P||!P.nt)return out;this.live=P;
    const clear=(p,m)=>P.mats[m].kind in CLEAR_KINDS,alone=L=>({v:P.v,i:P.i,tm:P.tm,tp:P.tp,nv:P.nv,lumps:[L]}),corner=(L,c)=>[c&1?L.hi[0]:L.lo[0],c&2?L.hi[1]:L.lo[1],c&4?L.hi[2]:L.lo[2]];
    // who stands in the sun throws a shadow in it
    const sunny=L=>{if(light.sun[0]<.03)return false;for(let n=0;n<27;n++)if(this.sunMap.open(mix(L.lo[0],L.hi[0],(n%3)/2),mix(L.lo[1]+.05,L.hi[1],((n/3|0)%3)/2),mix(L.lo[2],L.hi[2],(n/9|0)/2),.05)>0)return true;return false;};for(const L of P.lumps)L.sun=sunny(L);
    this.own.fit(light.dir,P.lo,P.hi).draw(P,clear);
    // the lamps near them see each of them against the ground: three at most, the strongest first
    const mid=mul(add(P.lo,P.hi),.5),r=len(sub(P.hi,P.lo))/2,least=light.day>.5&&!this.inside?1e9:.09,mine=[];let n=0;
    for(const l of this.lamps){l.live=null;if(!l.maps||l.when==='day'||n>4||len(sub(mid,l.p))>l.reach+r)continue;const maps=[];
      for(const L of P.lumps){const e=sub(mul(add(L.lo,L.hi),.5),l.p),f=len(e),s=len(sub(L.hi,L.lo))/2,d=Math.max(.4,f-s*.6);if(f<s*1.02||n>4||d>l.reach||l.k*(1-(d/l.reach)**2)**2/(1+d*d*.16)<least)continue;const S=(this.lampLive||(this.lampLive=[]))[n]||(this.lampLive[n]=new Shade(160));n++;maps.push(S.aim(l.p,e,Math.min(150,2.2*Math.asin(s/f)/RAD)).draw(alone(L),clear));S.who=L;}
      if(maps.length&&mine.length<5){l.live=maps;l.bit=2<<mine.length;mine.push(l);}}
    if(!this.mask||this.mask.length!==W*H)this.mask=new Uint8Array(W*H);const M=this.mask,areas=[];
    const boxOf=(x0,y0,x1,y1,pad)=>[clamp(Math.floor(x0/q)-pad,0,W-1),clamp(Math.floor(y0/q)-pad,0,H-1),clamp(Math.ceil(x1/q)+pad,0,W-1),clamp(Math.ceil(y1/q)+pad,0,H-1)];
    for(const L of P.lumps){const b=fill(alone(L),T,w,h,this.key,this.ids,P0,null);if(b[1]>=0){const box=boxOf(b[0],b[2],b[1],b[3],4);this.bodies.push(box);this.drawn.push(box);}
      // where a shadow of this person can fall: the outline round the box of the body and its shadow on the ground
      const throwOn=(bit,to)=>{const pts=[];let x0=1e9,x1=-1e9,y0=1e9,y1=-1e9,wide=false;for(const c of CORNERS){const p=corner(L,c);for(const g of [p,to(p)]){const s=T.see(g);if(!s){wide=true;continue;}pts.push(s);x0=Math.min(x0,s[0]);x1=Math.max(x1,s[0]);y0=Math.min(y0,s[1]);y1=Math.max(y1,s[1]);}}if(wide){x0=y0=0;x1=w;y1=h;}if(x1<0||y1<0||x0>w||y0>h)return;pts.wide=wide;const box=boxOf(x0,y0,x1,y1,5);this.drawn.push(box);areas.push([box,pts,bit]);};
      if(L.sun)throwOn(1,p=>sub(p,mul(light.dir,clamp(p[1]/light.dir[1],0,9))));
      for(const l of mine)if(l.live.some(S=>S.who===L))throwOn(l.bit,p=>{const d=sub(p,l.p);return add(p,mul(d,d[1]<-.02?clamp(-p[1]/d[1],0,2.5):2.5));});}
    this.bodies=joined(this.bodies);this.drawn=joined(this.drawn);for(const [x0,y0,x1,y1] of this.drawn)for(let y=y0;y<=y1;y++)M.fill(0,y*W+x0,y*W+x1+1);
    for(const [box,pts,bit] of areas)cover(M,W,box,pts,q,bit);for(const b of this.bodies){this.outline(...b);this.markBodies(...b);}
    for(const b of this.drawn)this.resolve(...b,out,true);return out;}
  // The points of bodies and three round them.
  markBodies(x0,y0,x1,y1){const {W,part,mask}=this,is=i=>part[i]>=70000;for(let y=y0;y<=y1;y++)for(let x=x0,i=y*W+x0;x<=x1;x++,i++){if(!is(i))continue;if(x>x0&&x<x1&&y>y0&&y<y1&&is(i-1)&&is(i+1)&&is(i-W)&&is(i+W)){mask[i]|=BODY;continue;}for(let b=Math.max(y0,y-3);b<=Math.min(y1,y+3);b++)for(let a=Math.max(x0,x-3);a<=Math.min(x1,x+3);a++)mask[b*W+a]|=BODY;}}
}
const BODY=128;
// Marks the points inside the outline round some places of the picture, a little wider than it is.
function cover(M,W,[x0,y0,x1,y1],pts,q,bit){const put=(y,a,b)=>{for(let i=y*W+a,e=y*W+b;i<=e;i++)M[i]|=bit;};if(pts.wide){for(let y=y0;y<=y1;y++)put(y,x0,x1);return;}const p=pts.map(s=>[s[0]/q,s[1]/q]),n=y1-y0+1,lo=new Float64Array(n).fill(1e9),hi=new Float64Array(n).fill(-1e9);
  // every line between two of the places lies inside; the outermost of them are the outline
  for(let a=0;a<p.length;a++)for(let b=a+1;b<p.length;b++){let [ax,ay]=p[a],[bx,by]=p[b];if(ay>by){[ax,ay,bx,by]=[bx,by,ax,ay];}for(let y=Math.max(y0,Math.floor(ay)-4);y<=Math.min(y1,Math.ceil(by)+4);y++){const x=by-ay<.01?null:ax+(clamp(y,ay,by)-ay)/(by-ay)*(bx-ax),l=x==null?Math.min(ax,bx):x,r=x==null?Math.max(ax,bx):x,k=y-y0;if(l<lo[k])lo[k]=l;if(r>hi[k])hi[k]=r;}}
  for(let k=0;k<n;k++)if(hi[k]>=lo[k])put(y0+k,clamp(Math.floor(lo[k])-5,x0,x1),clamp(Math.ceil(hi[k])+5,x0,x1));}
const P0=1<<28; // ids from here on are triangles of the people
// Boxes that meet become one, so that nothing is worked out twice.
function joined(B){const out=[...B];for(let i=0;i<out.length;i++)for(let j=i+1;j<out.length;j++){const a=out[i],b=out[j];if(a[0]<=b[2]&&b[0]<=a[2]&&a[1]<=b[3]&&b[1]<=a[3]){out[i]=[Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[2],b[2]),Math.max(a[3],b[3])];out.splice(j,1);i=-1;break;}}return out;}
