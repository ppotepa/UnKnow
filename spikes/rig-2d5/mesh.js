'use strict';
// ---------------------------------------------------------------- surfaces, depth and light
// A figure is a set of curved sheets in the measures of its height. Each picture point keeps the nearest sheet,
// its slope and its place on the cloth or skin; light, cast shadow and edges are worked out from that.
const MAXV=90000,MAXT=170000,V=new Float32Array(MAXV*8),I3=new Int32Array(MAXT*3),TM=new Int16Array(MAXT),TP=new Uint8Array(MAXT);
const HN=new Float32Array(4096).map((_,i)=>hash(i*1.37+.5));
const noise=(x,y)=>{const i=Math.floor(x),j=Math.floor(y),a=x-i,b=y-j,u=a*a*(3-2*a),v=b*b*(3-2*b),h=(p,q)=>HN[(p*57+q*131)&4095];return mix(mix(h(i,j),h(i+1,j),u),mix(h(i,j+1),h(i+1,j+1),u),v);};
class Scene{
  constructor(fine){this.nv=0;this.nt=0;this.fine=fine;this.mats=[];this.parts=[];this.solids=[];this.loose=[];this.prefix='';}
  // A material: a colour, how it takes the light, and what is drawn on it.
  mat(color,kind='cloth',tex=null,weight=1){const c=typeof color==='string'?rgb(color):color;this.mats.push({c,kind,tex,weight});return this.mats.length-1;}
  part(name){name=this.prefix+name;let i=this.parts.indexOf(name);if(i<0)i=this.parts.push(name)-1;return i;}
  // A sheet given by a function of v (along) and an angle a in degrees (around): rows, columns.
  surf(name,mat,rows,cols,fn,{a0=-180,a1=180,v0=0,v1=1,rowsAt=null,colsAt=null}={}){const nr=Math.max(2,rowsAt?rowsAt.length:Math.round(rows*this.fine)),nc=Math.max(3,colsAt?colsAt.length:Math.round(cols*this.fine))+(colsAt?0:1),start=this.nv,wrap=Math.abs(a1-a0-360)<1e-6,part=this.part(name);
    if(start+nr*nc>MAXV||this.nt+nr*nc*2>MAXT)return start;let o=start*8;
    for(let r=0;r<nr;r++){const v=rowsAt?rowsAt[r]:mix(v0,v1,r/(nr-1));for(let c=0;c<nc;c++){const a=colsAt?colsAt[c]:mix(a0,a1,c/(nc-1)),p=fn(v,a*RAD,r,c);V[o]=p[0];V[o+1]=p[1];V[o+2]=p[2];V[o+6]=a;V[o+7]=v;o+=8;}}
    // slopes from the neighbours; the sign is chosen once, so that a closed sheet faces outward
    let out=0;const at=(r,c)=>(start+r*nc+c)*8;
    for(let r=0;r<nr;r++){let mx=0,my=0,mz=0;for(let c=0;c<nc;c++){const q=at(r,c);mx+=V[q];my+=V[q+1];mz+=V[q+2];}mx/=nc;my/=nc;mz/=nc;
      for(let c=0;c<nc;c++){const q=at(r,c),l=at(r,c?c-1:wrap?nc-2:0),k=at(r,c<nc-1?c+1:wrap?1:nc-1),u=at(r?r-1:0,c),d=at(r<nr-1?r+1:nr-1,c),ax=V[k]-V[l],ay=V[k+1]-V[l+1],az=V[k+2]-V[l+2],bx=V[d]-V[u],by=V[d+1]-V[u+1],bz=V[d+2]-V[u+2];
        let x=by*az-bz*ay,y=bz*ax-bx*az,z=bx*ay-by*ax;const m=Math.hypot(x,y,z);if(m<1e-10){x=y=z=0;}else{x/=m;y/=m;z/=m;}V[q+3]=x;V[q+4]=y;V[q+5]=z;out+=x*(V[q]-mx)+y*(V[q+1]-my)+z*(V[q+2]-mz);}}
    for(const [r,n] of[[0,1],[nr-1,nr-2]])for(let c=0;c<nc;c++){const q=at(r,c);if(V[q+3]===0&&V[q+4]===0&&V[q+5]===0){const k=at(n,c);V[q+3]=V[k+3];V[q+4]=V[k+4];V[q+5]=V[k+5];}}
    if(out<0)for(let q=start*8;q<o;q+=8){V[q+3]*=-1;V[q+4]*=-1;V[q+5]*=-1;}
    this.nv+=nr*nc;for(let r=0;r+1<nr;r++)for(let c=0;c+1<nc;c++){const a=start+r*nc+c;this.tri(a,a+1,a+nc,mat,part);this.tri(a+1,a+nc+1,a+nc,mat,part);}
    return start;}
  tri(a,b,c,mat,part){const t=this.nt++;I3[t*3]=a;I3[t*3+1]=b;I3[t*3+2]=c;TM[t]=mat;TP[t]=part;}
  ball(name,mat,at,M,r,n=2,rows=9,cols=14){const q=x=>Math.sign(x)*Math.pow(Math.abs(x),2/n);return this.surf(name,mat,rows,cols,(v,a)=>{const s=Math.sin(v*Math.PI),x=q(Math.sin(a))*q(s)*r[0],y=q(Math.cos(v*Math.PI))*r[1],z=q(Math.cos(a))*q(s)*r[2];return [at[0]+M[0][0]*x+M[1][0]*y+M[2][0]*z,at[1]+M[0][1]*x+M[1][1]*y+M[2][1]*z,at[2]+M[0][2]*x+M[1][2]*y+M[2][2]*z];});}
  // A tuft of hair: a ribbon with a raised middle, along points, outward given for each. u keeps its number and the place across.
  lock(name,mat,pts,outs,w,id,flat=.5){const n=pts.length,part=this.part(name),start=this.nv;if(start+n*3>MAXV||this.nt+n*4>MAXT)return;
    for(let i=0;i<n;i++){const p=pts[i],a=pts[Math.max(0,i-1)],b=pts[Math.min(n-1,i+1)],o=outs[i];let tx=b[0]-a[0],ty=b[1]-a[1],tz=b[2]-a[2],sx=ty*o[2]-tz*o[1],sy=tz*o[0]-tx*o[2],sz=tx*o[1]-ty*o[0];const m=Math.hypot(sx,sy,sz)||1;sx/=m;sy/=m;sz/=m;const k=typeof w==='function'?w(i/(n-1)):w;
      for(let e=-1;e<=1;e++){const q=this.nv++*8,up=e?0:k*flat;V[q]=p[0]+sx*k*e+o[0]*up;V[q+1]=p[1]+sy*k*e+o[1]*up;V[q+2]=p[2]+sz*k*e+o[2]*up;V[q+3]=o[0]*(e?.62:1)+sx*e*.78;V[q+4]=o[1]*(e?.62:1)+sy*e*.78;V[q+5]=o[2]*(e?.62:1)+sz*e*.78;V[q+6]=id*4+e+1;V[q+7]=i/(n-1);}
      if(i)for(let e=0;e<2;e++){const c=start+i*3+e,u=c-3;this.tri(u,u+1,c,mat,part);this.tri(u+1,c+1,c,mat,part);}}}
}

let zb=new Float32Array(0),nb=new Float32Array(0),ub=new Float32Array(0),mb=new Int16Array(0),pb=new Uint8Array(0);
const box=[0,0,0,0]; // the part of the picture that is drawn on: x from, x to, y from, y to
function raster(sc,W,H,S,cx,gy){const N=W*H;if(zb.length<N){zb=new Float32Array(N);nb=new Float32Array(N*3);ub=new Float32Array(N*2);mb=new Int16Array(N);pb=new Uint8Array(N);}zb.fill(-9,0,N);box[0]=W;box[1]=-1;box[2]=H;box[3]=-1;
  for(let t=0;t<sc.nt;t++){const a=I3[t*3]*8,b=I3[t*3+1]*8,c=I3[t*3+2]*8,ax=cx+V[a]*S,ay=gy-V[a+1]*S,bx=cx+V[b]*S,by=gy-V[b+1]*S,dx=cx+V[c]*S,dy=gy-V[c+1]*S,area=(bx-ax)*(dy-ay)-(by-ay)*(dx-ax);if(area>-1e-7&&area<1e-7)continue;
    const x0=Math.max(0,Math.ceil(Math.min(ax,bx,dx)-.5)),x1=Math.min(W-1,Math.floor(Math.max(ax,bx,dx)-.5)),y0=Math.max(0,Math.ceil(Math.min(ay,by,dy)-.5)),y1=Math.min(H-1,Math.floor(Math.max(ay,by,dy)-.5));if(x0>x1||y0>y1)continue;const k=1/area;if(x0<box[0])box[0]=x0;if(x1>box[1])box[1]=x1;if(y0<box[2])box[2]=y0;if(y1>box[3])box[3]=y1;
    for(let y=y0;y<=y1;y++){const py=y+.5;for(let x=x0;x<=x1;x++){const px=x+.5,w0=((bx-px)*(dy-py)-(by-py)*(dx-px))*k;if(w0<0)continue;const w1=((dx-px)*(ay-py)-(dy-py)*(ax-px))*k;if(w1<0)continue;const w2=1-w0-w1;if(w2<0)continue;
      const z=w0*V[a+2]+w1*V[b+2]+w2*V[c+2],i=y*W+x;if(z<=zb[i])continue;zb[i]=z;mb[i]=TM[t];pb[i]=TP[t];const n=i*3,u=i*2;nb[n]=w0*V[a+3]+w1*V[b+3]+w2*V[c+3];nb[n+1]=w0*V[a+4]+w1*V[b+4]+w2*V[c+4];nb[n+2]=w0*V[a+5]+w1*V[b+5]+w2*V[c+5];ub[u]=w0*V[a+6]+w1*V[b+6]+w2*V[c+6];ub[u+1]=w0*V[a+7]+w1*V[b+7]+w2*V[c+7];}}}}
// From dark to light: shadows go cool (skin goes red), lights go warm.
function ramp(m,l){const c=m.c,d=m.kind==='skin'?[74,22,34]:m.kind==='metal'?[22,24,40]:[30,20,46],out=[0,0,0];l=clamp(l,0,1.3);
  const sh=TUNE.shade;d[0]=mix(26,d[0],sh);d[1]=mix(24,d[1],sh);d[2]=mix(28,d[2],sh);if(l<.62){const t=l/.62,e=.2+.8*t;for(let i=0;i<3;i++)out[i]=mix(d[i]*.55+c[i]*.16,c[i],Math.pow(t,.85))*(.92+.08*e);}else{const t=(l-.62)/.68,w=m.kind==='metal'?[255,255,255]:[255,240,208],k=m.kind==='metal'?.95:m.kind==='hair'?.5:.42;for(let i=0;i<3;i++)out[i]=mix(c[i],w[i],t*k);}return out;}
const BAYER=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];
// A light in steps; soft says how wide the way from one step to the next is.
const banded=(l,x,y)=>{const T=TUNE.tones;if(!T&&!TUNE.dither)return l;const n=T||8,v=l*n+(TUNE.dither?((BAYER[(y&3)*4+(x&3)]+.5)/16-.5)*TUNE.dither:0),f=Math.floor(v),r=v-f,s=TUNE.soft/2;return (f+(s?step(.5-s,.5+s,r):r>=.5?1:0))/n;};
// Marks of a pen and of a brush, in the measures of the figure.
function marked(l,x,y,px){if(TUNE.brush){const a=(x*.8+y*.6)*px,b=(x*.6-y*.8)*px;l+=TUNE.brush*((noise(a*26+7,b*150)-.5)*.3+(noise(a*14,b*60+9)-.5)*.22);}
  return l;}
// Lines that lie on the figure, not on the picture: they wind round each limb and fold with it, so they move as the body moves.
// Twice as many lines always contain the ones before, so more can grow in between as a limb comes nearer or turns; none ever jumps.
// How dark a place is says how wide its lines are and when the second set crosses the first. Gives how much of the point is ink.
function hatched(i,w,h,dark,px,kind){const hair=kind==='hair',skin=kind==='skin';if(skin)dark=(dark-.22)*.8;else if(hair)dark=(dark-.3)*.7;if(dark<=.04)return 0;const p=i*2,part=pb[i],mat=ub,near=i%w<w-1&&pb[i+1]===part&&zb[i+1]>-8?1:pb[i-1]===part?-1:0,down=i+w<w*h&&pb[i+w]===part&&zb[i+w]>-8?w:i>=w&&pb[i-w]===part?-w:0;if(!near||!down)return 0;
  const gap=Math.max(5,(skin||hair?.0085:.0125)*TUNE.hatchGap/px),turn=x=>x-Math.round(x),v=mat[p+1],a=mat[p]/360;let ink=0;
  for(let set=0;set<2;set++){const much=set?dark-.62:dark;if(much<=.04||(set&&hair))continue;const s=set?-1:1,at=hair?mat[p]*.25:v*.8+s*a,A=(i+near)*2,D=(i+down)*2,ga=hair?mat[A]*.25-at:turn(mat[A+1]*.8+s*mat[A]/360-at),gd=hair?mat[D]*.25-at:turn(mat[D+1]*.8+s*mat[D]/360-at),g=Math.sqrt(ga*ga+gd*gd);if(g<1e-7||g>.2)continue;
    const fine=Math.log2(1/(gap*g)),k=Math.floor(fine),grow=fine-k,n=2**k,f=at*n,d1=Math.abs(turn(f))/(g*n),d2=Math.abs(turn(f-.5))/(g*n);if(Math.min(d1,d2)>gap*.61+.5)continue;const free=noise(at*n*.37+set*40,v*21+a*13),width=gap*clamp(much*.62,0,.42)*(.55+.9*free);
    const w2=grow>.12?width*step(.1,.95,grow):0;ink=Math.max(ink,clamp(width-d1+.5,0,1)*Math.min(1,width*2),clamp(w2-d2+.5,0,1)*Math.min(1,w2*2));}
  return ink;}
function finish(c){const s=TUNE.saturation,n=TUNE.levels;if(s!==1){const g=c[0]*.3+c[1]*.55+c[2]*.15;for(let k=0;k<3;k++)c[k]=clamp(g+(c[k]-g)*s,0,255);}if(n){const q=255/(n+1);for(let k=0;k<3;k++)c[k]=Math.min(255,Math.round(c[k]/q)*q);}return c;}
// A figure at its place in the scene; o.cam is the turn of the whole scene in degrees.
// A figure in its place: laid on the ground if it lies, as tall as its age, and where it stands among others.
function figureAt(sc,o,pose,clock){const n=sc.nv,K=figure(sc,o,pose,clock),size=K.size=sizeOf(o);if(K.shift||size<1){const [a,b,c]=K.shift||[0,0,0];for(let q=n*8;q<sc.nv*8;q+=8){V[q]=(V[q]+a)*size;V[q+1]=(V[q+1]+b)*size;V[q+2]=(V[q+2]+c)*size;}for(const k in K.j)K.j[k]=mul(add(K.j[k],[a,b,c]),size);}if(o.at){const d=app(rx(o.pitch*RAD),app(ry((o.cam||0)*RAD),[o.at[0],0,o.at[1]]));for(let q=n*8;q<sc.nv*8;q+=8){V[q]+=d[0];V[q+1]+=d[1];V[q+2]+=d[2];}for(const k in K.j)K.j[k]=add(K.j[k],d);}return K;}
// One picture. `smooth` averages the finer points; pixels let them vote for a material and keep a few tones.
function render(o,pose,clock,W,H,tall,close,smooth){const Q=smooth?2:tall<100?3:2,w=W*Q,h=H*Q,S=tall*Q;let cx=w/2,gy=h-Q*Math.round(H*.1);const sc=new Scene(tall<140?.8:1),K=figureAt(sc,o,pose,clock),Ks=[K];(o.others||[]).forEach((x,i)=>{sc.prefix=(i+2)+':';Ks.push(figureAt(sc,x.o,x.pose,clock));});sc.prefix='';if(close){cx=w/2-K.j.head[0]*S;gy=h*close+K.j.head[1]*S;}
  raster(sc,w,h,S,cx,gy);const flat=TUNE.kind==='2d',L=unit([-TUNE.lightX*.75,TUNE.lightY*.95,.95]),Hx=unit(add(L,[0,0,1])),mats=sc.mats,lit=new Float32Array(w*h),hit={m:0,l:0},tex=TUNE.texture;
  for(let i=box[2]*w,N=(box[3]+1)*w;i<N;i++){if(zb[i]<-8)continue;let x=nb[i*3],y=nb[i*3+1],z=nb[i*3+2];const q=1/(Math.hypot(x,y,z)||1);x*=q;y*=q;z*=q;let inner=1;if(z<0){if(z<-.3)inner=.55;x=-x;y=-y;z=-z;}
    const m=mats[mb[i]];hit.m=mb[i];hit.l=0;if(m.tex)m.tex(ub[i*2],ub[i*2+1],hit);const e=mats[hit.m];mb[i]=hit.m;const d=x*L[0]+y*L[1]+z*L[2],s=Math.max(0,x*Hx[0]+y*Hx[1]+z*Hx[2]);let l;
    if(e.kind==='metal'){const ry=2*z*y,rx=2*z*x;l=.3+.42*step(-.25,.35,ry-rx*.25)-.3*Math.exp(-(((ry-rx*.2+.22)/.13)**2))+.75*TUNE.shine*Math.pow(s,22)+.12*d;}
    else{l=.2+.56*Math.max(0,(d+.22)/1.22)+.07*y;if(e.kind==='hair')l+=.3*TUNE.shine*Math.pow(s,16);else if(e.kind==='leather')l+=.2*TUNE.shine*Math.pow(s,12);else if(e.kind==='skin')l+=.05+.1*TUNE.shine*Math.pow(s,10);}
    if(TUNE.rim)l+=TUNE.rim*Math.pow(1-z,2.5)*step(-.5,.6,x*.8+y*.6);
    if(flat)l=e.kind==='metal'?.74:.66; // a flat picture has colour and grain but no light on it
    lit[i]=(l+hit.l*tex)*inner;}
  return resolve(sc,o,Ks,lit,W,H,Q,S,cx,gy,L,smooth);}
function resolve(sc,o,Ks,lit,W,H,Q,S,cx,gy,L,smooth){const N=W*H,Z=new Float32Array(N).fill(-9),M=new Int16Array(N).fill(-1),P=new Uint8Array(N),G=new Float32Array(N),A=new Float32Array(N),w=W*Q,mats=sc.mats,px=Q/S,mix3=smooth?new Float32Array(N*3):null;
  const cnt=new Float32Array(mats.length),sum=new Float32Array(mats.length),num=new Float32Array(mats.length),used=[],bx0=Math.max(0,Math.floor(box[0]/Q)),bx1=Math.min(W-1,Math.floor(box[1]/Q)),by0=Math.max(0,Math.floor(box[2]/Q)),by1=Math.min(H-1,Math.floor(box[3]/Q));
  const weight=Float64Array.from(mats,m=>m.weight),fr=Math.fround;
  for(let y=by0;y<=by1;y++)for(let x=bx0;x<=bx1;x++){let n=0;used.length=0;const at=y*W+x;let bz=-9,bi=-1;
    if(Q===2){const i=y*2*w+x*2,a=zb[i],b=zb[i+1],c=zb[i+w],d=zb[i+w+1],m=mb[i];if(a<-8&&b<-8&&c<-8&&d<-8)continue;
      // inside one material, which is nearly everywhere, there is nothing to vote on
      if(a>-8&&b>-8&&c>-8&&d>-8&&mb[i+1]===m&&mb[i+w]===m&&mb[i+w+1]===m){const g=fr(fr(fr(lit[i]+lit[i+1])+lit[i+w])+lit[i+w+1])/4;M[at]=m;G[at]=g;A[at]=1;Z[at]=(a+b+c+d)/4;P[at]=pb[i+w+1];if(smooth){const k=ramp(mats[m],g);mix3[at*3]=k[0];mix3[at*3+1]=k[1];mix3[at*3+2]=k[2];}continue;}}
    for(let b=0;b<Q;b++)for(let a=0;a<Q;a++){const i=(y*Q+b)*w+x*Q+a;if(zb[i]<-8)continue;n++;const m=mb[i];if(!num[m])used.push(m);num[m]++;cnt[m]+=weight[m];sum[m]+=lit[i];if(zb[i]>bz){bz=zb[i];bi=i;}}
    if(n*2>=Q*Q||(smooth&&n)){let best=used[0];for(const m of used)if(cnt[m]>cnt[best])best=m;M[at]=best;G[at]=sum[best]/num[best];A[at]=n/(Q*Q);let zs=0,k=0,p=pb[bi];for(let b=0;b<Q;b++)for(let a=0;a<Q;a++){const i=(y*Q+b)*w+x*Q+a;if(zb[i]>-8&&mb[i]===best){zs+=zb[i];k++;p=pb[i];}}Z[at]=zs/k;P[at]=p;
      if(smooth)for(const m of used){const c=ramp(mats[m],sum[m]/num[m]),f=num[m]/n;mix3[at*3]+=c[0]*f;mix3[at*3+1]+=c[1]*f;mix3[at*3+2]+=c[2]*f;}}
    for(const m of used)cnt[m]=sum[m]=num[m]=0;}
  // what stands between a place and the light, and how deep it lies among its neighbours
  const dim=new Float32Array(N).fill(1),solid3=TUNE.kind==='3d',R1=Math.max(1,Math.round(.013/px)),R2=Math.max(2,Math.round(.032/px));
  const sx=[],sy=[],sz=[],nx=[],ny=[];for(let k=1;k<=11;k++){const s=.007*k+.0009*k*k;sx.push(Math.round(L[0]*s/px));sy.push(Math.round(-L[1]*s/px));sz.push(L[2]*s);}
  for(const r of[R1,R2])for(const [a,b] of[[1,0],[-1,0],[0,1],[0,-1],[1,1],[-1,1],[1,-1],[-1,-1]]){nx.push(a*r);ny.push(b*r);}
  for(let y=by0;y<=by1;y++)for(let x=bx0;x<=bx1;x++){const i=y*W+x;if(M[i]<0)continue;const z=Z[i];let sh=0,oc=0;
    if(solid3&&TUNE.cast>0)for(let k=0;k<11;k++){const X=x+sx[k],Y=y+sy[k];if(X<0||Y<0||X>=W||Y>=H)break;const q=Z[Y*W+X]-(z+sz[k]);if(q>.006&&q<.16){sh=1-(k+1)/18;break;}}
    if(solid3&&TUNE.corners>0)for(let k=0;k<16;k++){const X=x+nx[k],Y=y+ny[k];if(X<0||Y<0||X>=W||Y>=H)continue;const q=Z[Y*W+X]-z;if(q>.004)oc+=.5*Math.min(1,q/.03)*(q>.2?.3:1)/8;}
    dim[i]=(1-.5*TUNE.cast*sh)*(1-.62*TUNE.corners*oc);}
  // edges: outside, and inside where parts meet
  const mode=o.edges,out=new ImageData(W,H),D=out.data,near=smooth?tallScale(px):1,ow=TUNE.outline*near,iw=Math.min(1,TUNE.inner)*(smooth?.8:1),joints=[];if(mode==='smart'&&TUNE.joint>0)for(const K of Ks)for(const n of['shoulderL','shoulderR'])joints.push([cx/Q+K.j[n][0]*S/Q,gy/Q-K.j[n][1]*S/Q,(.05*K.thick*K.size*TUNE.joint/px)**2]);
  const graded=(l,x,y)=>banded(marked(.62+(l-.62)*TUNE.contrast,x,y,px),x,y),line0=(c)=>{for(let k=0;k<3;k++)c[k]=mix(c[k],[18,14,20][k],TUNE.ink);return c;},reach=Math.ceil(ow);
  // an outline is looked for only where something solid is within its reach: by rows, then by columns
  const solid=i=>M[i]>=0&&!(smooth&&A[i]<1),lined=mode!=='none'&&ow>0,ex0=Math.max(0,bx0-reach),ex1=Math.min(W-1,bx1+reach),ey0=Math.max(0,by0-reach),ey1=Math.min(H-1,by1+reach),rows=new Uint8Array(N),close=new Uint8Array(N);
  if(lined){for(let y=by0;y<=by1;y++)for(let x=ex0,last=-1e6,next=bx0-1;x<=ex1;x++){while(next<x+reach&&next<bx1){next++;if(solid(y*W+next))last=next;}if(last>=x-reach)rows[y*W+x]=1;}
    for(let x=ex0;x<=ex1;x++)for(let y=ey0,last=-1e6,next=by0-1;y<=ey1;y++){while(next<y+reach&&next<by1){next++;if(rows[next*W+x])last=next;}if(last>=y-reach)close[y*W+x]=1;}}
  for(let y=ey0;y<=ey1;y++)for(let x=ex0;x<=ex1;x++){const i=y*W+x,q=i*4;if(M[i]<0&&!close[i])continue;
    if(M[i]<0||(smooth&&A[i]<1)){let e=0,from=-1;if(close[i])for(let b=-reach;b<=reach;b++)for(let a=-reach;a<=reach;a++){if(!smooth&&reach===1&&a&&b)continue;const X=x+a,Y=y+b;if(X<0||Y<0||X>=W||Y>=H||M[Y*W+X]<0||(smooth&&A[Y*W+X]<1))continue;const k=clamp(ow+(smooth?.5:1)-Math.hypot(a,b),0,1);if(k>e){e=k;from=Y*W+X;}}
      let c=null,al=0;if(e>0){c=line0(ramp(mats[M[from]],banded(.62+(-.62*TUNE.outerDark)*TUNE.contrast,0,0)));al=smooth?e:Math.min(1,ow)*(e>0?1:0);}
      if(M[i]>=0){const f=A[i],g=[mix3[i*3],mix3[i*3+1],mix3[i*3+2]];if(c){c=c.map((v,k)=>mix(v,g[k]*dim[i],f*.6));al=Math.max(al,f);}else{c=g;al=f;}}
      if(c){finish(c);D[q]=c[0];D[q+1]=c[1];D[q+2]=c[2];D[q+3]=al*255;}continue;}
    let l=G[i]*dim[i],line=0;if(mode!=='none'&&mode!=='outer'){for(const [a,b] of[[1,0],[-1,0],[0,1],[0,-1]]){const X=x+a,Y=y+b;if(X<0||Y<0||X>=W||Y>=H)continue;const k=Y*W+X;if(M[k]<0)continue;const dz=Z[k]-Z[i],other=P[k]!==P[i];
        if(mode==='all'){if(other&&dz>0)line=Math.max(line,TUNE.outerDark);}else if(mode==='mixed'){if(other&&dz>0)line=Math.max(line,TUNE.innerDark);}
        else if(dz>TUNE.step)line=Math.max(line,TUNE.innerDark*1.7);else if(other&&dz>0&&!joints.some(([jx,jy,r])=>(x-jx)**2+(y-jy)**2<r))line=Math.max(line,TUNE.innerDark*.75);}}
    line=Math.min(.95,line*iw);const e=mats[M[i]],lines=TUNE.hatch?Math.min(1,TUNE.hatch)*hatched((y*Q+(Q>>1))*w+x*Q+(Q>>1),w,H*Q,clamp((.66-l)*2.1*Math.max(1,TUNE.hatch),0,1),px,e.kind):0;l=graded(l,x,y)*(1-line);let c=ramp(e,l);if(smooth){const b=ramp(e,G[i]||1);for(let k=0;k<3;k++)c[k]=clamp(mix3[i*3+k]*(c[k]+4)/(b[k]+4),0,255);}if(TUNE.paper){const t=TUNE.paper*step(.08,.55,l);c=[mix(c[0],242,t),mix(c[1],234,t),mix(c[2],216,t)];}if(line&&TUNE.ink)for(let k=0;k<3;k++)c[k]=mix(c[k],[18,14,20][k],Math.min(1,TUNE.ink*line*1.25));if(lines>0){const own=ramp(e,.12);for(let k=0;k<3;k++)c[k]=mix(c[k],mix([24,18,26][k],own[k],TUNE.hatchHue),lines*.88);}finish(c);D[q]=c[0];D[q+1]=c[1];D[q+2]=c[2];D[q+3]=255;}
  out.scene=sc;return out;}
const tallScale=px=>Math.max(.8,.0036/px);
