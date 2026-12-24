'use strict';
// ---------------------------------------------------------------- limbs and cloth as sheets
// A table of rows that start with a height, read smoothly at any height between them.
const curve=rows=>y=>{let i=0;const n=rows.length;while(i<n-2&&y<rows[i+1][0])i++;const a=rows[i],b=rows[i+1],p=rows[Math.max(0,i-1)],q=rows[Math.min(n-1,i+2)],t=clamp((y-a[0])/(b[0]-a[0]),0,1),d=b[0]-a[0];
  return a.slice(1).map((v,k)=>{k++;const m0=i?(b[k]-p[k])/(b[0]-p[0])*d:b[k]-a[k],m1=i<n-2?(q[k]-a[k])/(q[0]-a[0])*d:b[k]-a[k],t2=t*t,t3=t2*t;return (2*t3-3*t2+1)*a[k]+(t3-2*t2+t)*m0+(3*t2-2*t3)*b[k]+(t3-t2)*m1;});};
const bump=(x,s)=>Math.exp(-(x*x)/(s*s)), apart=(a,b)=>Math.abs(((a-b+540)%360+360)%360-180);
// Two bones as one bent way, round at the joint: gives a place and a direction.
function bent(a,b,c){const d1=unit(sub(b,a)),d2=unit(sub(c,b)),l1=len(sub(b,a)),l2=len(sub(c,b)),L=l1+l2,s=.3*Math.min(l1,l2),p=add(b,mul(d1,-s)),q=add(b,mul(d2,s));const w=v=>{const x=v*L;if(x<l1-s)return [add(a,mul(d1,x)),d1];if(x>l1+s)return [add(b,mul(d2,x-l1)),d2];const t=(x-l1+s)/(2*s);return [mixv(mixv(p,b,t),mixv(b,q,t),t),unit(mixv(d1,d2,t))];};
  w.side=unit(cross(d1,d2));w.mid=l1/L;w.long=L;return w;}
function curved(path,n=14){const P=smoothPath(path,n);return v=>{const x=clamp(v,0,1)*(n-1),i=Math.min(n-2,Math.floor(x));return [mixv(P[i],P[i+1],x-i),unit(sub(P[i+1],P[i]))];};}
// A tube along a way. Angle 0 is the outer side of the joint; rad may depend on the place and the angle.
function tube(sc,name,mat,way,rad,{rows=12,cols=12,side=way.side,v0=0,v1=1,drop=null}={}){let at=-1,c,t,s,f;return sc.surf(name,mat,rows,cols,(v,a)=>{if(v!==at){at=v;[c,t]=way(Math.min(v,1));s=unit(sub(side,mul(t,dot(side,t))));f=cross(t,s);}const r=rad(v,a/RAD),x=Math.sin(a)*r,z=Math.cos(a)*r,p=[c[0]+s[0]*x+f[0]*z,c[1]+s[1]*x+f[1]*z,c[2]+s[2]*x+f[2]*z];return drop?add(p,drop(v,sub(p,c))):p;},{v0,v1});}
const capped=(v,a=.06,b=.06)=>Math.sqrt(Math.max(0,1-Math.max(0,1-v/a)**2))*Math.sqrt(Math.max(0,1-Math.max(0,1-(1-v)/b)**2));
// Cloth does not follow a hollow: it goes straight from one rise to the next.
function taut(r,n,closed){for(const k of[9,6,4,2,1,3,1]){const c=Math.cos(k*TAU/n);for(let i=0;i<r.length;i++){const a=closed?(i-k+n)%n:i-k,b=closed?(i+k)%n:i+k;if(a<0||b>=r.length)continue;const x=r[a],y=r[b],s=2*x*y*c/(x+y);if(s>r[i])r[i]=s;}}}
// How far out what lies beneath reaches, from its real points (of a sleeve given with a third number only those up to that share of the arm): for each row (centre c, axes X and Z, directions dirs) and each direction.
function reach(sc,ranges,rows,up,cap,lap){const nr=rows.length,nk=rows[0].dirs.length,need=Array.from({length:nr},()=>new Float32Array(nk)),H=rows.map(q=>dot(q.c,up)),N=rows.map(q=>cross(q.Z,q.X)),angs=rows.map(q=>{let l=-1e9;return q.dirs.map(d=>{let a=Math.atan2(dot(d,q.X),dot(d,q.Z))/RAD;while(a<l-1)a+=360;return l=a;});});
  for(const [a,b,most=9] of ranges)for(let q=a*8;q<b*8;q+=8){if(V[q+7]>most)continue;const p=[V[q],V[q+1],V[q+2]],h=dot(p,up);if(dot(sub(p,rows[0].c),N[0])>.03||h<H[nr-1]-.03)continue; // along the back: bowed, it is higher than the neck
    let i=0;while(i<nr-1&&H[i+1]>h)i++;for(let g=0;g<6;g++){const s=dot(sub(p,rows[i].c),N[i]),gap=i<nr-1?dot(sub(rows[i].c,rows[i+1].c),N[i]):.02;const j=clamp(i-Math.round(s/Math.max(.004,gap)),0,nr-1);if(j===i)break;i=j;}
    let w,x,z,r;for(;;i++){w=rows[i];const v=sub(p,w.c);x=dot(v,w.X);z=dot(v,w.Z);r=Math.hypot(x,z);if(!lap||i===nr-1||r<=cap(w.Y))break;}if(r>cap(w.Y))continue;const A=angs[i]; // lap: what sticks out too far for this row lies under a lower one
    let t=Math.atan2(x,z)/RAD;while(t<A[0]-3)t+=360;if(t>A[nk-1]+3)continue;let k=0,g=nk-1;while(g-k>1){const m=(k+g)>>1;if(A[m]<=t)k=m;else g=m;}
    for(let e=-1;e<=1;e++)for(let c=k;c<=k+1;c++){const R=need[i+e];if(R&&c<nk&&r>R[c])R[c]=r;}
    // in the crease of a bent body the rows meet: whatever passes by this point has to go around it as well
    for(const e of[-1,1])for(let g=i+2*e;g>=0&&g<nr&&Math.abs(g-i)<9;g+=e){const q=rows[g],d=sub(p,q.c);if(Math.abs(dot(d,N[g]))>.007)break;const x=dot(d,q.X),z=dot(d,q.Z),l=Math.hypot(x,z),c=Math.round((((Math.atan2(x,z)/RAD-angs[g][0])%360+360)%360)/((angs[g][nk-1]-angs[g][0])/(nk-1)));if(c<nk&&l>need[g][c]&&l<=cap(q.Y))need[g][c]=l;}}
  return need;}
// Cloth held up from below hangs straight between that place and the row where it starts to fall.
function lifted(rows,need,from){if(from<0)return;const y0=rows[from].Y,n=rows[0].dirs.length;for(let m=from+1;m<rows.length;m++)for(let k=0;k<n;k++){const e=need[m][k];if(e<=rows[m].r[k])continue;const a=rows[from].r[k];for(let i=from+1;i<m;i++){const r=mix(a,e,(y0-rows[i].Y)/(y0-rows[m].Y));if(r>need[i][k]&&r>rows[i].r[k])need[i][k]=r;}}}
const ridge=x=>{const t=1-Math.abs(2*x-1);return t*t;};
const grainOf=(u,v,h)=>{h.l+=(noise(u*.11+40,v*7)-.5)*.13+(noise(u*1.3,v*75)-.5)*.09;};
const tex=(B,color,kind,more)=>B.sc.mat(color,kind||'cloth',(u,v,h)=>{grainOf(u,v,h);if(more)more(u,v,h);});

// ---------------------------------------------------------------- the trunk: one cloth from the neck to the hem
// Heights are in trunk lengths above the hips: neck 1, chest .52, waist .1. The ribs are narrower than the shoulders, which the arms bring with them.
// Below the hips the heights belong to the leg: K.fall turns them into trunk lengths.
const TRUNK=curve([[1.09,.036,.036,-.008],[1.05,.048,.041,-.008],[1.01,.071,.046,-.007],[.965,.09,.051,-.005],[.9,.099,.057,-.002],[.75,.094,.066,.003],[.56,.087,.064,.003],[.36,.08,.057,.001],[.2,.079,.056,0],[.05,.088,.064,-.002],[-.1,.094,.07,-.003],[-.26,.096,.071,-.002],[-.6,.1,.075,0],[-1,.106,.082,0],[-1.7,.12,.095,0]]);
function axisOf(B){const {j,f,T,up}=B;return Y=>Y>=.52?add(j.chest,app(f.chest,[0,(Y-.52)*T,0])):Y>=.12?mixv(j.spine,j.chest,(Y-.12)/.4):Y>=0?mixv(j.pelvis,j.spine,Y/.12):add(j.pelvis,mul(up,Y*T));}
function frameOf(B){const {f}=B;return Y=>{const a=step(.0,.24,Y),b=step(.36,.68,Y),X=mixv(mixv(f.pelvis[0],f.spine[0],a),f.chest[0],b),Z=mixv(mixv(f.pelvis[2],f.spine[2],a),f.chest[2],b);return [unit(X),unit(Z)];};}
const COLS=40,FALL=.945; // below a raised knee the cloth falls back by this much from row to row
function trunkCloth(B,t){const {sc,w,T,K,j,o,thick,up}=B,axis=axisOf(B),frame=frameOf(B),own=Y=>Y<0?Y/K.fall:Y,hem=Math.max(HEMS[t.hem]*K.fall,-(K.hipY-.03)/T),wide=t.wide||1,BY=.09,F=TUNE.folds*(t.stiff?.25:1),fat=clamp(shown(o,'build',TUNE.girth)-1,-.2,.5),old=step(45,80,o.age),ys=[];
  for(let y=1.075;y>-.02;y-=(y>.84?.03:.045)/sc.fine)ys.push(y);const m=Math.max(4,Math.round((-hem)/(.062/sc.fine)));for(let i=0;i<=m;i++)ys.push(mix(-.03,hem,i/m));
  const n=t.pipes||13,rows=[];
  const late=TUNE.drag,legs0=(q=>mul(add(add(q.kneeL,q.kneeR),add(q.footL,q.footR)),.25)),slip=mul(sub(legs0(B.past.j),legs0(j)),.5*late),sway=TUNE.wind*(ACTIONS[o.action].speed?.7:.3);
  // when the body sinks, a long hem comes to rest on the ground: the cloth below the belt draws together by that much
  const waist=dot(axis(BY),up),drop=waist-dot(axis(hem),up),short=drop>0?clamp((waist-.028)/drop,.4,1):1;
  for(const real of ys){const Y=own(real),hang=t.stiff?0:step(BY,-1,Y);let c=axis(real),[X,Z]=frame(real);if(Y<BY&&short<1)c=add(c,mul(up,Math.max(0,waist-dot(c,up))*(1-short)));if(hang){c=add(c,mul(sub(slip,mul(up,dot(slip,up))),hang));const g=Math.min(1,late*.9)*hang;X=unit(mixv(X,B.past.f.pelvis[0],g));Z=unit(mixv(Z,B.past.f.pelvis[2],g));}const [bare,pd,pz]=TRUNK(Y),pw=bare*mix(K.wide/w,1,step(-.1,.3,Y))*mix(1,K.broad/w,step(.45,.9,Y)),low=clamp(-Y/1.2,0,1),fold=new Float32Array(COLS),grow=Y<BY?1+(wide-1)*step(BY,-.5,Y):1,r=[],dirs=[],cz=add(c,mul(Z,pz*w));
    for(let k=0;k<COLS;k++){const a=k*TAU/COLS-Math.PI,s=Math.sin(a),q=Math.cos(a),A=a/RAD,d=Math.abs(A),nn=mix(1,.86,step(.3,.7,Y)),x=Math.sign(s)*Math.pow(Math.abs(s),nn)*pw*w*grow,z=Math.sign(q)*Math.pow(Math.abs(q),nn)*pd*w*grow,l=Math.hypot(x,z);dirs.push(add(mul(X,x/l),mul(Z,z/l)));
      let e=.004*bump(d-30,24)*bump(Y-.74,.16)*1.6-.004*bump(d,9)*bump(Y-.72,.2)+.005*bump(d-148,20)*bump(Y-.74,.18)-.006*bump(d-180,12)*bump(Y-.5,.4)+.011*bump(d-152,24)*bump(Y+.12,.17)+(.05*Math.max(0,fat)+.012*old)*bump(d,55)*bump(Y-.2,.24);if(t.plate)e+=.022*bump(d,48)*bump(Y-.6,.24)+.008*bump(d,7)*bump(Y-.55,.3)-.006*bump(Y-.2,.08)+.012*step(.12,-.3,Y);if(t.bust)e+=.017*bump(d-27,19)*bump(Y-.66,.11);
      e*=w;
      if(!t.stiff){e+=.003;if(t.belt)e+=(Y>BY?.011*bump(Y-BY-.085,.06):0)-.004*bump(Y-BY,.035);
        if(Y>BY)e+=F*.0115*(ridge(noise(A*.034+(A>0?1:-1)*(Y-.5)*1.4+20,Y*1.5+3))-.35)*(.35+.65*bump(Y-.22,.25)+.5*bump(d-75,28)*bump(Y-.7,.2));
        else{const g=step(BY-.02,-.35,Y),v=A*RAD*n+2.2*noise(A*.03+7,Y*.9)+sway*hang*Math.sin(B.beat*2-hang*3+A*RAD);fold[k]=F*(.005+.02*g*Math.min(1,.5+low))*(Math.pow(.5+.5*Math.sin(v),1.5)-.22)*(.55+.9*noise(A*.045,2.3));}}
      r.push(l+e);}
    rows.push({Y:real,c:cz,r:r.map((x,k)=>x+fold[k]),dirs,X,Z,fold});}
  // on one who lies, a skirt sinks down on the legs
  if(B.down)for(const q of rows){const k=.75*B.down*step(BY-.07,-.4,own(q.Y));if(k)for(let i=0;i<COLS;i++)q.r[i]*=1-k*Math.max(0,dot(q.dirs[i],B.stand0[1]));}
  const from=rows.findIndex(q=>q.Y<.4),part=rows.slice(from),beneath=reach(sc,B.limbs,part,up,Y=>{const [x,z]=TRUNK(Math.max(0,Y));return mix(.5,Math.max(x,z)*w*1.12+.12,step(-.07,.03,Y));},true);
  lifted(part,beneath,part.findIndex(q=>q.Y<.03));part.forEach((q,i)=>{const n=beneath[i],up1=i&&q.Y<-.1&&beneath[i-1];for(let k=0;k<COLS;k++)if(n[k]>0)n[k]+=.0065;taut(n,COLS,true);for(let k=0;k<COLS;k++){if(up1)n[k]=Math.max(n[k],up1[k]*FALL);q.r[k]=Math.max(q.r[k],n[k]+Math.max(0,q.fold[k]));}});
  const mat=B.m.coat=t.mat(B,hem),start=sc.surf('trunk',mat,0,0,(v,a,i,k)=>{const q=rows[i],e=k%COLS;return add(q.c,mul(q.dirs[e],q.r[e]));},{rowsAt:ys,colsAt:Array.from({length:COLS+1},(_,k)=>k*360/COLS-180)}),nc=COLS+1;
  // What lies on the shoulders lies on the trunk and on the beginning of the sleeves together: one sheet over both, which is not drawn.
  let base=start;const cover=(ranges,most)=>{const M=B.f.chest,H=rows.map(q=>dot(q.c,M[1])),n=rows.findIndex(q=>q.Y<.7),far=rows.slice(0,n).map(()=>new Float32Array(COLS));
    for(const [a,b] of ranges)for(let q=a*8;q<b*8;q+=8){if(V[q+7]>most)continue;const p=[V[q],V[q+1],V[q+2]],h=dot(p,M[1]);for(let i=0;i<n;i++){if(H[i]>h)continue;const R=rows[i],v=sub(p,R.c),x=(Math.atan2(dot(v,R.X),dot(v,R.Z))/TAU+.5)*COLS,k=Math.floor(x),r=Math.hypot(dot(v,R.X),dot(v,R.Z))+.0015;for(const e of[k,k+1]){const c=(e+COLS)%COLS;if(r>far[i][c])far[i][c]=r;}}}
    const nt=sc.nt;base=sc.surf('trunk',mat,0,0,(v,a,i,k)=>{const q=rows[i],e=k%COLS;return add(q.c,mul(q.dirs[e],i<n?mix(q.r[e],Math.max(q.r[e],far[i][e]),step(.72,.82,q.Y)):q.r[e]));},{rowsAt:ys,colsAt:Array.from({length:COLS+1},(_,k)=>k*360/COLS-180)});sc.nt=nt;return [base,sc.nv];};
  const at=(A,Y)=>{let x=((A+180)%360+360)%360/360*COLS;const k=Math.min(COLS-1,Math.floor(x));x-=k;let i=0,g=ys.length-1;Y=clamp(Y,ys[g],ys[0]);while(g-i>1){const q=(i+g)>>1;if(ys[q]>=Y)i=q;else g=q;}const y=(ys[i]-Y)/(ys[i]-ys[i+1]||1),p=(base+i*nc+k)*8,q=p+nc*8,out=e=>mix(mix(V[p+e],V[p+8+e],x),mix(V[q+e],V[q+8+e],x),y);return {p:[out(0),out(1),out(2)],n:unit([out(3),out(4),out(5)])};};
  // A layer keeps the rows and columns of the cloth under it, so the two cannot cross.
  const layer=(name,mat,a0,a1,y0,y1,lift,soft=1)=>{const rowsAt=[y0,...(y0-y1>.06?[y0-.012]:[]),...ys.filter(y=>y<y0-.014&&y>y1+.014),...(y0-y1>.06?[y1+.012]:[]),y1],colsAt=[a0];for(let k=Math.ceil((a0+.5)*COLS/360);k*360/COLS<a1-.5;k++)colsAt.push(k*360/COLS);colsAt.push(a1);if(a1-a0<359)colsAt.splice(1,0,Math.min(a0+1.5,(a0+colsAt[1])/2)),colsAt.splice(-1,0,Math.max(a1-1.5,(a1+colsAt[colsAt.length-2])/2));const round=a1-a0>=359.9,up=typeof lift==='function'?lift:()=>lift;return sc.surf(name,mat,0,0,(Y,a)=>{const A=a/RAD,s=at(A,Y),e=soft*Math.min(1,Math.min(Math.abs(Y-y0),Math.abs(Y-y1))/.012,round?1:Math.min(A-a0,a1-A)/1.5);return add(s.p,mul(s.n,up(A,Y)*(1-soft+Math.max(.2*soft,e))));},{a0,a1,rowsAt,colsAt});};
  const strap=(name,mat,places,width,lift,id=0)=>{const S=places.map(([a,y,k=0])=>{const s=at(a,y);return [add(s.p,mul(s.n,lift+k)),s.n];});sc.lock(name,mat,S.map(s=>s[0]),S.map(s=>s[1]),width,id,.16);};
  return {t,at,layer,strap,cover,hem,ys,rows,BY,axis,frame,start,count:ys.length*nc};}
// What hair, beards and packs lie on: how far the clothes reach from the middle of the chest, by height and direction.
function lyingMap(B){const {j,f,T}=B,M=f.chest,NA=72,NR=76,CY=.01,LOW=-.52,Z0=-.005,raw=new Float32Array(NA*NR),far=new Float32Array(NA*NR);
  B.local=p=>{const v=sub(p,j.chest);return [dot(v,M[0]),dot(v,M[1]),dot(v,M[2])];};const world=(r,y,a)=>add(j.chest,app(M,[Math.sin(a)*r,y,Z0+Math.cos(a)*r]));
  B.mark=(a,b,near)=>{for(let q=a*8;q<b*8;q+=8){if(near&&!near.some(s=>(V[q]-s[0])**2+(V[q+1]-s[1])**2+(V[q+2]-s[2])**2<.0046))continue;const [x,y,z]=B.local([V[q],V[q+1],V[q+2]]),r=Math.hypot(x,z-Z0),e=Math.round((y-LOW)/CY),g=Math.round(Math.atan2(x,z-Z0)/TAU*NA);
    for(let u=-1;u<=1;u++)for(let v=-1;v<=1;v++){const E=e+u,G=(g+v+NA)%NA;if(E>=0&&E<NR&&r>raw[E*NA+G])raw[E*NA+G]=r;}}};
  B.settle=()=>{for(let e=0;e<NR;e++)for(let g=0;g<NA;g++){let s=0,n=0;for(let u=-1;u<=1;u++)for(let v=-1;v<=1;v++){const E=clamp(e+u,0,NR-1),k=u||v?1:2;s+=k*raw[E*NA+(g+v+NA)%NA];n+=k;}far[e*NA+g]=Math.max(s/n,raw[e*NA+g]-.004);}
    const soft=far.slice();for(let e=2;e<NR-2;e++)for(let g=0;g<NA;g++){const i=e*NA+g;far[i]=Math.max(soft[i],(soft[i-2*NA]+soft[i-NA]+soft[i]+soft[i+NA]+soft[i+2*NA])/5);}};
  const out=(y,a)=>{const e=(y-LOW)/CY;if(e<0||e>=NR-1)return 0;let g=a/TAU*NA;g=(g%NA+NA)%NA;const E=e|0,G=g|0,H=(G+1)%NA,u=e-E,v=g-G;return mix(mix(far[E*NA+G],far[E*NA+H],v),mix(far[E*NA+NA+G],far[E*NA+NA+H],v),u);};
  B.press=(p,gap=.012)=>{const [x,y,z]=B.local(p),r=Math.hypot(x,z-Z0),a=Math.atan2(x,z-Z0),need=out(y,a)+gap;return y<T*.6&&r<need&&need>gap+.01?world(need,y,a):p;};
  B.lean=p=>{const [,y]=B.local(p);return add(j.chest,add(mul(M[1],y),mul(M[2],-.01)));};
  // A lock falls until it touches, then slides down the slope it lies on; over a shoulder it goes to the front or to the back.
  B.hang=(pts,outs,{gap=.008,part=0,least=0}={})=>{let i=0;const n=pts.length,top=T*.62;while(i<n&&B.local(pts[i])[1]>top)i++;if(i>=n)return [pts,outs];i=Math.max(1,i);const P=pts.slice(0,i),O=outs.slice(0,i),at=[0];for(let k=i;k<n;k++)at.push(at[at.length-1]+len(sub(pts[k],pts[k-1])));const L=at[at.length-1],m=Math.max(2,Math.round(L/.019)),ds=L/m;let p=P[i-1],k=0,side=0;
    for(let s=1;s<=m;s++){const w=(s-.5)*ds;while(k<at.length-2&&at[k+1]<w)k++;const d=unit(sub(pts[i+k],pts[i+k-1]));let q=add(p,mul(d,ds)),[x,y,z]=B.local(q),r=Math.hypot(x,z-Z0),a=Math.atan2(x,z-Z0),o=outs[i+k];const aside=(a0,k,most)=>{const A=Math.abs(a0)/RAD;if(!side)side=A<part?1:-1;const goal=side>0?Math.min(A,20+A*.36):Math.max(A,136+(A-90)*.45);return a0+Math.sign(a0||1)*clamp((goal-A)*k,-most,most)*RAD;};
      if(part){a=aside(a,.16,9);q=world(r,y,a);}let need=out(y,a);
      if(need>.01&&r<need+gap){const [px,py,pz]=B.local(p),r0=Math.hypot(px,pz-Z0),a0=Math.atan2(px,pz-Z0),slope=clamp((out(py-.016,a0)-out(py+.008,a0))/.024,0,2.6),l=Math.hypot(slope,1);y=py-ds/l;r=r0+ds*slope/l;a=a0;
        if(part)a=aside(a0,.5,26);
        need=out(y,a)+gap;if(r<need)r=Math.min(need,r0+ds*1.6);if(r<need-.002)r=need;q=world(r,y,a);o=app(M,unit([Math.sin(a),slope*.8,Math.cos(a)]));}
      P.push(q);O.push(o);p=q;}
    for(let e=0;e<3;e++)for(let k=i;k<P.length-1;k++)P[k]=mixv(P[k],mixv(P[k-1],P[k+1],.5),.6);for(let k=i;k<P.length;k++){const [x,y,z]=B.local(P[k]),r=Math.hypot(x,z-Z0),a=Math.atan2(x,z-Z0),need=out(y,a);if(need>.01&&r<need+gap)P[k]=world(need+gap,y,a);}
    return [P,O];};
  return B.mark;}
