'use strict';
// ---------------------------------------------------------------- from depth to colours: the drawing style of the figures, for everything
// TUNE (../rig-2d5/config.js) is the one style of people and world: tones, contrast, shadows, lines, palette.
const TALL=1.75; // metres of a grown person: the lengths of a style are parts of a person's height
// The colours of a material from dark to bright, worked out once for a style.
const TONES=160;
function tonesOf(m){const key=TUNE.shade;if(m.tones&&m.tonesFor===key)return m.tones;const t=new Float32Array((TONES+1)*3);for(let n=0;n<=TONES;n++)t.set(ramp(m,n/TONES*1.3),n*3);m.tones=t;m.tonesFor=key;return t;}
const toneAt=(m,l,out)=>{const t=tonesOf(m),n=Math.round(clamp(l,0,1.3)/1.3*TONES)*3;out[0]=t[n];out[1]=t[n+1];out[2]=t[n+2];return out;};
// Distance and part of each point of the layer, at its middle: what corners and lines are found from.
Layer.prototype.outline=function(x0,y0,x1,y1,key=this.key,ids=this.ids,Z=this.Z){const {GW:W,w,q,T}=this,{F,P}=this.view,part=Z===this.Z?this.part:null,m=q>>1,flat=T.flat,dist=T.dist;
  for(let y=y0;y<=y1;y++)for(let x=x0,i=y*W+x0,j=(y*q+m)*w+x0*q+m;x<=x1;x++,i++,j+=q){const id=ids[j];if(id<0){Z[i]=1e9;if(part)part[i]=-1;}else{Z[i]=flat?dist-key[j]:1/key[j];if(part)part[i]=id>=P0?P.tp[id-P0]+70000:F.tp[id];}}};
// What a layer needs to colour its points in the style at work. point(x,y,c): the colour of a point, gives how much it covers (0..255, SKIN for skin);
// less(x,y,bits,c): c without the light that those who move take away there.
Layer.prototype.painter=function(quick=false){
  const {view,GW:W,GH:H,w,q,key,ids,T,Z,Zn,part:PT,live,K}=this,{F,P,light,lamps,sunMap,skyMap,own,near,inside}=view,{R}=T,flat=T.flat,smooth=TUNE.draw!=='pixels',mode=TUNE.edges,solid3=TUNE.kind==='3d',n2=q*q,half=q>>1;
  const L=light.dir,Lv=app(R,L),sun=light.sun,sky=light.sky,back=light.back,hit={m:0,l:0,px:0,x:0,y:0,z:0},pos=[0,0,0],at=[0,0,0],tex=TUNE.texture,castK=TUNE.cast,cornerK=TUNE.corners,flatness=TUNE.facets||0,inT=TUNE.inTones||0,blur=TUNE.blur>.3&&!quick?TUNE.blur:0,lift=live?view.standOut:0;
  // the light that shapes a thing: the sun's side by day, else from above and before
  const Kw=unit(add(mul(L,light.up?.75:.3),[-.15,.55,.35])),KL=app(R,Kw),Hx=unit(add(KL,[0,0,1])),bias=.02+.6/sunMap.T.S,biasN=near?.012+.7/near.T.S:0,metre=T.S/q; // points of the layer to a metre at the place looked at
  const m3=[0,0,0],gain=[0,0,0],aways=new Map(),from=live?Math.min(F.useFrom,P0):0;
  // pairs of points opposite each other, for a size of a point in metres
  const pairsAt=mpp=>{const k=Math.round(Math.log2(mpp)*6);let a=aways.get(k);if(!a){a=[];const seen=new Set(),e=2**(k/6);for(const r of[.022,.06,.16])for(const [p,s] of[[1,0],[0,1],[.7,.7],[-.7,.7]]){const g=Math.min(1,26*K*e/r),dx=Math.round(p*r*g/e),dy=Math.round(s*r*g/e);if(!dx&&!dy||seen.has(dx+','+dy))continue;seen.add(dx+','+dy);a.push([dx,dy,dy*W+dx,r*g]);}a.n=a.length*2||1;aways.set(k,a);}return a;};
  const N=new Float32Array(3),Ms=new Array(n2),Ls=new Float32Array(n2),Ts=new Int32Array(n2),LINE=[18,14,20];
  // slope, place on the surface and material of the triangle `id` at the world place `pos`
  const nm=[0,0,0];let U=0,V2=0,mt=null,part=0,isP=false,turned=0,mi=0;
  const read=(id)=>{isP=id>=P0;const G=isP?P:F,t=isP?id-P0:id,v=G.v,a=G.i[t*3]*8,b=G.i[t*3+1]*8,c=G.i[t*3+2]*8;const ax=v[a],ay=v[a+1],az=v[a+2],e1x=v[b]-ax,e1y=v[b+1]-ay,e1z=v[b+2]-az,e2x=v[c]-ax,e2y=v[c+1]-ay,e2z=v[c+2]-az,px=pos[0]-ax,py=pos[1]-ay,pz=pos[2]-az;
    const d11=e1x*e1x+e1y*e1y+e1z*e1z,d12=e1x*e2x+e1y*e2y+e1z*e2z,d22=e2x*e2x+e2y*e2y+e2z*e2z,p1=px*e1x+py*e1y+pz*e1z,p2=px*e2x+py*e2y+pz*e2z,k=1/((d11*d22-d12*d12)||1e-12);let u=(d22*p1-d12*p2)*k,s=(d11*p2-d12*p1)*k;if(u<0)u=0;else if(u>1)u=1;if(s<0)s=0;else if(s>1-u)s=1-u;const r=1-u-s;
    let x=v[a+3]*r+v[b+3]*u+v[c+3]*s,y=v[a+4]*r+v[b+4]*u+v[c+4]*s,z=v[a+5]*r+v[b+5]*u+v[c+5]*s;let g=1/(Math.sqrt(x*x+y*y+z*z)||1);x*=g;y*=g;z*=g;
    // a flat facet: the slope of the triangle itself
    if(flatness){let fx=e1y*e2z-e1z*e2y,fy=e1z*e2x-e1x*e2z,fz=e1x*e2y-e1y*e2x;const f=1/(Math.sqrt(fx*fx+fy*fy+fz*fz)||1)*(fx*x+fy*y+fz*z<0?-1:1);x=mix(x,fx*f,flatness);y=mix(y,fy*f,flatness);z=mix(z,fz*f,flatness);g=1/(Math.sqrt(x*x+y*y+z*z)||1);x*=g;y*=g;z*=g;}
    nm[0]=x;nm[1]=y;nm[2]=z;
    // the side that is seen
    const ex=flat?T.toEye[0]:T.eye[0]-pos[0],ey=flat?T.toEye[1]:T.eye[1]-pos[1],ez=flat?T.toEye[2]:T.eye[2]-pos[2];turned=nm[0]*ex+nm[1]*ey+nm[2]*ez;if(turned<0){nm[0]*=-1;nm[1]*=-1;nm[2]*=-1;if(!flat)turned/=Math.sqrt(ex*ex+ey*ey+ez*ez);}
    U=v[a+6]*r+v[b+6]*u+v[c+6]*s;V2=v[a+7]*r+v[b+7]*u+v[c+7]*s;mt=G.mats[G.tm[t]];part=G.tp[t]+(isP?70000:0);mi=G.tm[t];return G;};
  // the shape of a thing in tones, 0..1.3: as the figures have it, without what the place adds
  const shape=(e)=>{const x=R[0][0]*nm[0]+R[1][0]*nm[1]+R[2][0]*nm[2],y=R[0][1]*nm[0]+R[1][1]*nm[1]+R[2][1]*nm[2],z=R[0][2]*nm[0]+R[1][2]*nm[1]+R[2][2]*nm[2],d=x*KL[0]+y*KL[1]+z*KL[2],s=Math.max(0,x*Hx[0]+y*Hx[1]+z*Hx[2]);let l;
    if(e.kind==='metal'){const ry=2*z*y,rx=2*z*x;l=.3+.42*step(-.25,.35,ry-rx*.25)-.3*Math.exp(-(((ry-rx*.2+.22)/.13)**2))+.75*TUNE.shine*Math.pow(s,22)+.12*d;}
    else if(e.kind==='glass'||e.kind==='water'){const f=pos[0]*.9+pos[1]*1.3-pos[2]*.6;l=.42+.2*TUNE.shine*step(.55,.7,noise(f*1.7,3))+.25*TUNE.shine*Math.pow(s,30);}
    else if(e.kind==='leaf'||e.kind==='grass')l=.34+.42*Math.max(0,(d+.45)/1.45);
    else{l=.2+.56*Math.max(0,(d+.22)/1.22)+.07*nm[1];if(e.kind==='hair')l+=.3*TUNE.shine*Math.pow(s,16);else if(e.kind==='leather')l+=.2*TUNE.shine*Math.pow(s,12);else if(e.kind==='skin')l+=.05+.1*TUNE.shine*Math.pow(s,10);else if(TUNE.shine>1&&(e.kind==='wood'||e.kind==='tile'||e.kind==='stone'))l+=.3*(TUNE.shine-1)*Math.pow(s,9);}
    if(TUNE.rim)l+=TUNE.rim*Math.pow(1-Math.abs(z),2.5)*step(-.5,.6,x*.8+y*.6);if(!solid3)l=e.kind==='metal'?.74:.66;return l;};
  const E=[0,0,0],E0=[0,0,0],lit=TUNE.fill??1; // E0: as if those who move threw no shadow
  // the light that comes to a place, in colours
  const lightAt=(px,py,pz,nx,ny,nz,e,spin)=>{const o=.035,X=px+nx*o,Y=py+ny*o,Z=pz+nz*o,leaf=e.kind==='leaf'||e.kind==='grass',sv=skyMap.wide(px,py+.05,pz,.12),d=nx*L[0]+ny*L[1]+nz*L[2],by=near&&near.holds(X,Y,Z)?near:sunMap,bi=by===near?biasN:bias;let vis=d>-.1||leaf?blur?by.soft(X,Y,Z,bi,blur*.055,spin):by.open(X,Y,Z,bi):0;const vis0=vis;if(vis>0&&P)vis*=own.open(X,Y,Z,.03);
    const s=vis*(leaf?mix(.75,1,step(-.4,.6,d)):step(-.06,.3,d)*(.72+.28*Math.max(0,d))),a=(mix(.5,1,sv))*(.85+.15*ny),g=.6+.4*sv;
    const deep=clamp(castK,0,1.5),k0=mix(1.12,1-.12*(1-s),deep/1.05)*lit;for(let c=0;c<3;c++)E0[c]=E[c]=(sky[c]*a+back[c]*(1-.5*ny)*g)*k0+sun[c]*s;if(vis0>vis){const s0=vis0*(leaf?mix(.75,1,step(-.4,.6,d)):step(-.06,.3,d)*(.72+.28*Math.max(0,d))),k1=mix(1.12,1-.12*(1-s0),deep/1.05)*lit;for(let c=0;c<3;c++)E0[c]=(sky[c]*a+back[c]*(1-.5*ny)*g)*k1+sun[c]*s0;}
    for(const l of lamps){const lx=l.p[0]-px,ly=l.p[1]-py,lz=l.p[2]-pz,r2=lx*lx+ly*ly+lz*lz;if(r2>l.reach*l.reach)continue;const r=Math.sqrt(r2)||.01,f=nx*lx/r+ny*ly/r+nz*lz/r;let k=l.k*(1-r2/(l.reach*l.reach))**2/(1+r2*.16)*(leaf?.75:step(-.25,.6,f));if(k<.004)continue;
      const all=k;if(l.maps){const ax=Math.abs(lx),ay=Math.abs(ly),az=Math.abs(lz),side=ax>=ay&&ax>=az?(lx<0?0:1):ay>=az?(ly<0?2:3):(lz<0?4:5),M=l.maps[side];k*=blur?M.soft(X,Y,Z,.07,blur*.03*Math.min(2.5,.5+r*.6),spin):M.open(X,Y,Z,.07,l.when==='day'?1:1.5);}if(inside)k+=(all-k)*.16*lit;/* what walls and floor give back into the shadow */for(let c=0;c<3;c++)E0[c]+=l.color[c]*k;if(k>0&&l.live)for(const m of l.live)k*=m.open(X,Y,Z,.05);for(let c=0;c<3;c++)E[c]+=l.color[c]*k;}
    // what should stand out is never lost in the dark
    if(lift){const b=E[0]*.35+E[1]*.45+E[2]*.2,more=Math.max(0,.42*lift-b);E[0]=(E[0]+more)*(1+.22*lift);E[1]=(E[1]+more*.95)*(1+.22*lift);E[2]=(E[2]+more*.9)*(1+.22*lift);}};
  const soft1=v=>v<1?v:1+.42*(1-Math.exp(1-v)),spinAt=(x,y)=>blur?(this.K>1?hash(x*1.37+y*311.7):BAYER[(y&3)*4+(x&3)]/16)*TAU:0;
  const pid=id=>id<0?-1:id>=P0?P.tp[id-P0]+70000:F.tp[id],matOf=id=>id>=P0?P.mats[P.tm[id-P0]]:F.mats[F.tm[id]];
  // ---- the line outside: a point beside something that lives, where it stands before what is there
  const ow=live&&mode!=='none'?TUNE.outline:0,reach=Math.ceil(ow);
  const edge=(x,y,c)=>{if(!ow)return 0;const i=y*W+x,own0=ids[(y*q+half)*w+x*q+half]>=from;let e=0,to=-1;for(let b=-reach;b<=reach;b++)for(let a=-reach;a<=reach;a++){if(reach===1&&a&&b&&!smooth||!a&&!b)continue;const X=x+a,Y=y+b;if(X<0||Y<0||X>=W||Y>=H)continue;const id=ids[(Y*q+half)*w+X*q+half];if(id<from||!own0&&Z[Y*W+X]>Z[i]+.03)continue;const k=clamp(ow+1-Math.hypot(a,b),0,1);if(k>e){e=k;to=(Y*q+half)*w+X*q+half;}}
    if(to<0)return 0;const m=matOf(ids[to]);toneAt(m,banded(.62-.62*TUNE.outerDark*Math.max(.5,TUNE.contrast),0,0),c);for(let k=0;k<3;k++)c[k]=mix(c[k],LINE[k],TUNE.ink)*(1-.25*(1-lift)*light.night);return Math.min(1,e)*255;};
  const point=(x,y,c)=>{const i=y*W+x;let n=0,all=0,best=-1,bk=-1e9;
    for(let b=0;b<q;b++)for(let a=0;a<q;a++){const s=(y*q+b)*w+x*q+a;let id=ids[s];if(id>=0)all++;if(id<from)id=-1;Ts[b*q+a]=id;if(id<0)continue;n++;if(key[s]>bk){bk=key[s];best=b*q+a;}}
    if(live?smooth?!n:n*2<n2+(q>1?0:1)&&!(q===1&&n):!n){if(live)return edge(x,y,c);if(flat)skyInto(c,[0,.1,0],light,x,y);else{T.place(x*q+.5,y*q+.5,.01,at);const dx=at[0]-T.eye[0],dy=at[1]-T.eye[1],dz=at[2]-T.eye[2],r=1/Math.sqrt(dx*dx+dy*dy+dz*dz);at[0]=dx*r;at[1]=dy*r;at[2]=dz*r;skyInto(c,at,light,x,y);}return 255;}
    // the material most of the finer points have
    let same=n===n2;const p00=same?pid(Ts[0]):0;for(let s=1;same&&s<n2;s++)if(Ts[s]!==Ts[0]&&pid(Ts[s])!==p00)same=false;
    let cnt=0,mBest=null,l=0,partB=0,first=null,sum=0,facing=1,uB=0,vB=0,kB=0;
    const use=same?q>1&&matOf(Ts[0]).tex?live?n2:2:1:n2,mid=(n2-1)>>1;for(let s=0;s<use;s++){const k=same&&use<n2?(use===1?mid:s?n2-1:0):s,id=Ts[k];if(id<0)continue;const a=k%q,b=k/q|0,j=(y*q+b)*w+x*q+a;T.place(x*q+a+.5,y*q+b+.5,key[j],pos);const G=read(id);hit.px=(flat?1/metre:T.depth(key[j])/(T.dist*metre));hit.x=pos[0];hit.y=pos[1];hit.z=pos[2];hit.l=0;hit.m=isP||mt.base===undefined?mi-(mt.base||0):mi-mt.base;if(mt.tex)mt.tex(U,V2,hit);const e=G.mats[(mt.base||0)+hit.m]||mt;let v=shape(e)+hit.l*tex;if(isP&&turned<-.3)v*=.55;Ms[cnt]=e;Ls[cnt]=v;cnt++;
      if(first===null||!same&&k===best){first=e;at[0]=pos[0];at[1]=pos[1];at[2]=pos[2];N[0]=nm[0];N[1]=nm[1];N[2]=nm[2];partB=part;facing=isP;uB=U;vB=V2;kB=key[j];}}
    let win=0;for(let s=0;s<cnt;s++){let c=0;for(let k=0;k<cnt;k++)if(Ms[k]===Ms[s])c+=Ms[k].weight||1;if(c>win){win=c;mBest=Ms[s];}}let c0=0;for(let s=0;s<cnt;s++)if(Ms[s]===mBest){sum+=Ls[s];c0++;}l=sum/c0;
    const e=mBest,mpp=flat?1/metre:T.depth(kB)/(T.dist*metre),z0=T.depth(kB);
    lightAt(at[0],at[1],at[2],N[0],N[1],N[2],e,spinAt(x,y));
    // corners: what stands close before this place takes light from it
    let oc=0;const z1=Z[i]>1e8?z0:Z[i];if(solid3&&cornerK>0){const A=pairsAt(mpp);for(let k=0;k<A.length;k++){const t=A[k],dx=t[0],dy=t[1];if(x<dx||x+dx<0||x+dx>=W||x-dx>=W||y<dy||y+dy>=H)continue;const d=t[2],r=t[3];if(P&&!facing&&(PT[i+d]>=70000||PT[i-d]>=70000))continue;const u=z1-Zn[i+d],v=z1-Zn[i-d];if(u<-1e8||v<-1e8)continue;
        // against the slope of the surface itself: only what rises over it counts
        let g=u-(v<0?Math.min(-v,Math.max(u,0)):0);if(g>.006)oc+=Math.min(1,g/(r*1.1))*(g>r*7?.25:1);g=v-(u<0?Math.min(-u,Math.max(v,0)):0);if(g>.006)oc+=Math.min(1,g/(r*1.1))*(g>r*7?.25:1);}oc=Math.min(1,oc/A.n*1.25);}
    const dim=1-.6*cornerK*oc;
    // lines: where one thing stands before another, and more softly where two parts meet
    let line=0;if(mode!=='none'){const xi=x>0&&x<W-1,yi=y>0&&y<H-1;for(let k=0;k<4;k++){if(k<2?!xi:!yi)continue;const d=k===0?1:k===1?-1:k===2?W:-W,p1=PT[i+d];if(p1<0)continue;const dz=z1-Z[i+d];if(dz<=0)continue;const d2=PT[i-d]<0?0:Z[i-d]-z1,jump=dz-Math.max(0,Math.min(dz,d2)),other=p1!==partB,lim=TUNE.step*TALL*(partB>=70000||p1>=70000?1:1.6)+mpp*.8;
        if(jump>.35&&other)line=Math.max(line,TUNE.outerDark*Math.min(1,TUNE.outline));if(mode==='outer')continue;
        if(jump>.35&&other)line=Math.max(line,Math.min(1,TUNE.innerDark*1.7));if(mode==='all'){if(other)line=Math.max(line,TUNE.outerDark*(jump>lim?1:.7));}else if(mode==='mixed'){if(other)line=Math.max(line,TUNE.innerDark);}
        else if(jump>lim)line=Math.max(line,TUNE.innerDark*1.7);else if(other&&jump>mpp*.25)line=Math.max(line,TUNE.innerDark*.6);}line=Math.min(.95,line*Math.min(1,TUNE.inner));}
    // light of the place: how strong it is goes over the colour, its hue with it; or it chooses the tone and only its hue goes over
    const glow=e.glow&&!(inside&&e.kind==='glass')?e.glow*(e.always?1:light.night):0;for(let c=0;c<3;c++)gain[c]=soft1(E[c]*dim);
    const g0=l*(1-.15*cornerK*oc),px=mpp/TALL,much=gain[0]*.35+gain[1]*.45+gain[2]*.2,by=inT?mix(1,mix(.25,1.12,Math.min(1,much)),inT):1;
    if(inT)for(let k=0;k<3;k++)gain[k]=mix(gain[k],mix(1,gain[k]/Math.max(.05,much),.75)*mix(1,Math.min(1,much*1.5),.35),inT);
    const inTone=v=>(.62+(v-.62)*TUNE.contrast)*by;let v=banded(marked(inTone(g0),at[0]/mpp+at[2]*.3/mpp,(at[1]-at[2])/mpp,px),x,y)*(1-line);toneAt(e,v,c);
    if(smooth&&!same&&cnt>1){let r0=0,g1=0,b1=0;for(let s=0;s<cnt;s++){toneAt(Ms[s],banded(inTone(Ls[s]),x,y)*(1-line),m3);r0+=m3[0];g1+=m3[1];b1+=m3[2];}c[0]=r0/cnt;c[1]=g1/cnt;c[2]=b1/cnt;}
    const shadeK=clamp(1.25-much,0,1);if(TUNE.paper){const t=TUNE.paper*step(.12,.75,1-shadeK*.9)*(1-line);c[0]=mix(c[0],242,t);c[1]=mix(c[1],234,t);c[2]=mix(c[2],216,t);}
    if(line&&TUNE.ink)for(let k=0;k<3;k++)c[k]=mix(c[k],LINE[k],Math.min(1,TUNE.ink*line*1.25));
    if(TUNE.hatch){const ink=Math.min(1,TUNE.hatch)*strokes(uB,vB,facing,e.kind,clamp((shadeK+(.62-g0)*.9)*1.15*Math.max(1,TUNE.hatch),0,1),mpp);if(ink>0){const own=toneAt(e,.12,m3);for(let k=0;k<3;k++)c[k]=mix(c[k],mix(LINE[k]+4,own[k],TUNE.hatchHue),ink*.88);}}
    for(let k=0;k<3;k++)c[k]=c[k]*gain[k];if(glow)for(let k=0;k<3;k++)c[k]=mix(c[k],Math.min(255,e.c[k]*1.12+18),glow);
    if(light.fog>0){const t=(1-Math.exp(-Math.max(0,flat?0:z0-3)*light.fog*.02-(flat?light.fog*.09:0)))*(1-.6*lift);for(let k=0;k<3;k++)c[k]=mix(c[k],light.mist[k],t);}
    if(live&&smooth&&n<n2){const a=n/n2*255;if(ow){const f=n/n2;m3[0]=c[0];m3[1]=c[1];m3[2]=c[2];const b=edge(x,y,c);if(b){for(let k=0;k<3;k++)c[k]=mix(c[k],m3[k],f);return Math.max(a,b);}c[0]=m3[0];c[1]=m3[1];c[2]=m3[2];}return a;}
    return e.kind==='skin'?SKIN:255;};
  const less=(X,Y,bits,c)=>{const f=K*q,m=f>>1,j=(Y*f+m)*w+X*f+m,id=ids[j];if(id<0||id>=P0||id<from)return false;T.place(X*f+m+.5,Y*f+m+.5,key[j],at);let k=1;
    if(bits&CONTACT)for(const l of P.lumps){const dy=at[1]-l.lo[1];if(l.quiet||dy>.12||dy<-.12)continue;const a=(at[0]-(l.lo[0]+l.hi[0])/2)/((l.hi[0]-l.lo[0])*.42+.05),b=(at[2]-(l.lo[2]+l.hi[2])/2)/((l.hi[2]-l.lo[2])*.42+.05);k*=1-.42*Math.min(1,cornerK)*(1-step(.35,1.25,Math.sqrt(a*a+b*b)));}
    let dark=(bits&1)>0&&own.meets(at[0],at[1]+.02,at[2],.03);if(!dark)for(const l of lamps)if(l.live&&bits&l.bit)for(const M of l.live)if(M.meets(at[0],at[1]+.02,at[2],.05)){dark=true;break;}
    if(!dark&&k>.995)return false;if(dark){pos[0]=at[0];pos[1]=at[1];pos[2]=at[2];read(id);lightAt(at[0],at[1],at[2],nm[0],nm[1],nm[2],mt,spinAt(X,Y));}for(let n=0;n<3;n++)c[n]*=k*(dark?soft1(E[n])/(soft1(E0[n])||1):1);return true;};
  return {point,less};
};
// The points x0..x1, y0..y1 of the picture before it is made small, into D.
Layer.prototype.paint=function(x0,y0,x1,y1,D){const {point}=this.painter(),W=this.GW,c=[0,0,0];for(let y=y0;y<=y1;y++)for(let x=x0,o=(y*W+x0)*4;x<=x1;x++,o+=4){D[o+3]=point(x,y,c);D[o]=c[0];D[o+1]=c[1];D[o+2]=c[2];}};
// The shadows of those who move, over what stands still.
Layer.prototype.shade=function(x0,y0,x1,y1){const {less}=this.painter(true/* only how much light is left counts here */),{W,col,mask,out}=this,c=[0,0,0];for(let y=y0;y<=y1;y++)for(let x=x0,i=y*W+x0;x<=x1;x++,i++){const bits=mask[i]&~BODY,o=i*4;if(!bits||!col[o+3])continue;c[0]=col[o];c[1]=col[o+1];c[2]=col[o+2];if(!less(x,y,bits,c))continue;this.show(c,x,y,col[o+3]===SKIN);out[o]=c[0];out[o+1]=c[1];out[o+2]=c[2];}};
// Those who move, their edge, and what they hide or uncover of the things that can be used.
Layer.prototype.bodyPaint=function(x0,y0,x1,y1){const {point}=this.painter(),{W,mask,out}=this,c=[0,0,0];for(let y=y0;y<=y1;y++)for(let x=x0,i=y*W+x0;x<=x1;x++,i++){if(!(mask[i]&BODY))continue;const o=i*4,a=point(x,y,c);if(!a){out[o+3]=0;continue;}this.show(c,x,y,a===SKIN);out[o]=c[0];out[o+1]=c[1];out[o+2]=c[2];out[o+3]=a===SKIN?255:a;}};
// The points of bodies and three round them.
Layer.prototype.markBodies=function(x0,y0,x1,y1){const {W,part,mask}=this,is=i=>part[i]>=70000;for(let y=y0;y<=y1;y++)for(let x=x0,i=y*W+x0;x<=x1;x++,i++){if(!is(i))continue;if(x>x0&&x<x1&&y>y0&&y<y1&&is(i-1)&&is(i+1)&&is(i-W)&&is(i+W)){mask[i]|=BODY;continue;}for(let b=Math.max(y0,y-3);b<=Math.min(y1,y+3);b++)for(let a=Math.max(x0,x-3);a<=Math.min(x1,x+3);a++)mask[b*W+a]|=BODY;}};
// Leaves and grass that stand up move a little in the wind: a point of a crown shows its neighbour for a moment. k 0..1, clock in seconds.
Layer.prototype.sway=function(clock,k){const {W,H,q,K,w,ids0,base,out}=this,{F}=this.view,f=q*K,h=f>>1;if(!this.leaves){const L=[];for(let y=2;y<H-2;y++)for(let x=2;x<W-2;x++){const id=ids0[(y*f+h)*w+x*f+h];if(id>=0&&F.mats[F.tm[id]].kind==='leaf')L.push(y*W+x);}this.leaves=Int32Array.from(L);this.leafy=new Uint8Array(W*H);for(const i of L)this.leafy[i]=1;}
  const metre=this.T.S/f,big=clamp(metre*.03*k,0,2.4)+k*.55,a=new Uint32Array(base.buffer),b=new Uint32Array(out.buffer),M=this.leafy;for(const i of this.leaves){const x=i%W,y=i/W|0,u=x/metre,v=y/metre,g=Math.sin(u*.8+v*.5-clock*1.7)*.6+Math.sin(u*5.1-v*4.3+clock*3.9)*.5,j=i+Math.round(g*big)+Math.round(Math.sin(u*4.7+v*6.1+clock*3.1)*big*.45)*W;b[i]=a[M[j]?j:i];}};
// The sky where one looks: pale at the horizon, deeper above, with clouds that lie flat over the land; stars at night.
function skyInto(c,dir,light,x,y){const up=clamp(dir[1],0,1),k=step(-.02,.75,up),d=light.day,grey=clamp(light.fog*2.2,0,1),top=[mix(9,96,d),mix(13,138,d),mix(34,186,d)];for(let i=0;i<3;i++)c[i]=mix(light.mist[i],mix(top[i],light.mist[i]*.8,grey),Math.pow(k,.7));
  if(up>.015){const u=dir[0]/(up+.09),v=dir[2]/(up+.09),n=noise(u*1.1+3,v*2.1)*.55+noise(u*2.7,v*5.2+9)*.3+noise(u*6.3+5,v*12)*.15,t=step(mix(.56,.3,grey),mix(.78,.62,grey),n)*step(.015,.12,up)*mix(.75,.55,grey);for(let i=0;i<3;i++)c[i]=mix(c[i],mix(30,[250,247,240][i],d)*(grey?mix(1,.8,grey):1)*(i===2?1:mix(.8,1,d)),t);
    if(d<.35&&t<.2&&hash(x*1.37+y*311.7)>.9985){const s=(1-d/.35)*(90+120*hash(x+y*7));for(let i=0;i<3;i++)c[i]+=s;}}}
// Pen lines that lie on the surface: on a figure they wind round the limb, on a thing they run slantwise over it.
function strokes(u,v,person,kind,dark,mpp){if(dark<=.05)return 0;const a=person?(kind==='hair'?u*.25:v*TALL*.8+u/360*.4):(u+v)*.62,b=person?v*TALL*.8-u/360*.4:(u-v)*.62,gap=Math.max(5*mpp,.022*TUNE.hatchGap);let ink=0;
  for(let set=0;set<2;set++){const much=set?dark-.6:dark;if(much<=.04)continue;const base=.0055*TUNE.hatchGap,lv=Math.log2(gap/base),n=base*2**Math.ceil(lv),x=(set?b:a)/n,d=Math.abs(x-Math.round(x))*n/mpp,width=n/mpp*clamp(much*.5,0,.38)*(.6+.8*noise(x*3.1+set*40,(set?a:b)*9));ink=Math.max(ink,clamp(width-d+.5,0,1)*Math.min(1,width*2));}return ink;}
// Rain or snow in the air, drawn over the picture on the page; the same moment always gives the same drops.
function falling(g,W,H,{weather='clear',hour=15}={},season,clock,wind=.4){if(weather!=='rain')return;const snow=season==='winter',n=Math.round(W*H/(snow?2600:3800)),night=1-lightOf({hour}).day;g.save();g.globalAlpha=snow?.8:.34;g.fillStyle=g.strokeStyle=night>.5?'#8f9ab8':snow?'#f4f6fa':'#d5e0ea';g.lineWidth=1;g.beginPath();
  for(let i=0;i<n;i++){const near=.5+hash(i*3.1),v=(snow?46:620)*near,y=(hash(i*7.7)*H+clock*v)%(H+20)-10,x=((hash(i*5.3)*W+(snow?Math.sin(clock*1.3+i)*9:0)-clock*wind*(snow?30:90)*near)%W+W)%W;if(snow){const s=near>1.1?2:1;g.fillRect(Math.round(x),Math.round(y),s,s);}else{g.moveTo(x,y);g.lineTo(x+wind*3.4*near,y-13*near);}}if(!snow)g.stroke();g.restore();}
