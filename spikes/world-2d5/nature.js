'use strict';(()=>{
// ---------------------------------------------------------------- trees, bushes and the other grown things
// A crown is many small pointed leaves set round clumps; the clumps hang on real branches, so that the sky shows through and
// winter leaves a skeleton. Each leaf is shaded by the way its clump and its crown face, not by its own tilt: that keeps a crown round.
const SEASONS=['spring','summer','autumn','winter'];
const season=(def='summer')=>['Season',def,SEASONS];
const rand3=r=>unit([r()-.5,r()-.5,r()-.5]);
const sphere=r=>{const y=r.in(-1,1),a=r()*TAU,s=Math.sqrt(1-y*y);return [s*Math.cos(a),y,s*Math.sin(a)];};
const times=(a,b)=>[a[0]*b[0],a[1]*b[1],a[2]*b[2]];
const lerp=(a,b,t)=>[mix(a[0],b[0],t),mix(a[1],b[1],t),mix(a[2],b[2],t)];
// one triangle with its own normals
function tri(k,part,mat,a,b,c,n){const p=k.part(part),i=k.vert(a,n,0,0);k.vert(b,n,1,0);k.vert(c,n,0,1);k.tri(i,i+1,i+2,mat,p);}
// a pointed leaf of length L and width W, lying across `flat`, lit as if it faced n
function leaf(k,part,mat,p,flat,n,L,W,r){let a=cross(flat,rand3(r));if(len(a)<1e-3)a=[1,0,0];a=unit(a);const b=unit(cross(flat,a)),i=k.vert(add(p,mul(a,-L*.5)),n,0,0),q=k.part(part);
  k.vert(add(p,mul(b,W*.5)),n,L*.5,0);k.vert(add(p,mul(a,L*.55)),n,L,0);k.vert(add(p,mul(b,-W*.5)),n,L*.5,W);k.tri(i,i+1,i+2,mat,q);k.tri(i,i+2,i+3,mat,q);}
// a leaf of one triangle: enough for the small leaves of a crown, and twice as many of them for the same cost
function blade(k,part,mat,p,flat,n,L,W,r){let a=cross(flat,rand3(r));if(len(a)<1e-3)a=[1,0,0];a=unit(a);const b=unit(cross(flat,a)),q=add(p,mul(a,-L*.45)),i=k.vert(add(q,mul(b,W*.5)),n,0,0);k.vert(add(q,mul(b,-W*.5)),n,0,W);k.vert(add(p,mul(a,L*.65)),n,L,0);k.tri(i,i+1,i+2,mat,k.part(part));}
// ---- snow: lies along the tops of limbs, and in ragged pads on whatever is flat enough
const snowMat=k=>k.mat('#c2c7cc','stone');
function snowLine(k,mat,pts,r0,r1){const n=pts.length;for(let i=0;i+1<n;i++){const a=pts[i],b=pts[i+1],d=sub(b,a),L=len(d)||1,A=mix(r0,r1,i/(n-1)),B=mix(r0,r1,(i+1)/(n-1));if(Math.abs(d[1])/L>.78||A<.013)continue;
    const side=unit(cross(d,[0,1,0])),at=(p,R,u,v)=>add(p,add(mul(side,R*u),[0,R*v,0]));for(const e of[-1,1]){const nn=unit(add(mul(side,e*.6),[0,1,0]));tri(k,'snow',mat,at(a,A,e*1.05,.55),at(b,B,e*1.05,.55),at(b,B,0,1.75),nn);tri(k,'snow',mat,at(a,A,e*1.05,.55),at(b,B,0,1.75),at(a,A,0,1.75),nn);}}}
function snowPad(k,mat,p,s,r){const top=add(p,[0,s*.32,0]),a0=r()*TAU,ring=Array.from({length:5},(_,i)=>{const a=a0+i/5*TAU,q=s*r.in(.6,1.25);return add(p,[Math.cos(a)*q,r.in(-.12,.08)*s,Math.sin(a)*q]);});
  for(let i=0;i<5;i++){const a=ring[i],b=ring[(i+1)%5];tri(k,'snow',mat,a,b,top,unit([(a[0]+b[0])/2-p[0],s*1.6,(a[2]+b[2])/2-p[2]]));}}
// ---- leaf colours of a season: [shade, middle, light]; autumn has several so that each clump turns in its own time
const LEAVES={oak:{spring:[['#5f7a34','#7b9440','#98ad4c']],summer:[['#465d2c','#5d7635','#7a8f41']],autumn:[['#7a5426','#a06c2a','#bd8a34'],['#6c6a2c','#8d8633','#aea044'],['#6f3f24','#90502a','#ad6a30']]},
  birch:{spring:[['#72893a','#91a647','#adbd58']],summer:[['#57702f','#708a3a','#8ea247']],autumn:[['#96782a','#c09a33','#d6b848'],['#86812f','#a99c38','#c2b64c']]},
  apple:{spring:[['#5d7838','#769144','#8fa752']],summer:[['#47612e','#5c7838','#769045']],autumn:[['#6f6d2e','#908737','#ad9c42'],['#80592a','#a5702e','#bf8c3a']]},
  bush:{spring:[['#58743a','#708d46','#8ba455']],summer:[['#3f5a30','#54703a','#6d8746']],autumn:[['#76532a','#9a682e','#b4853a'],['#626a30','#7f8438','#9d9a47']],winter:[['#4a4431','#5c5339','#6e6344']]}};
const leafMats=(k,sort,when)=>(LEAVES[sort][when]||LEAVES[sort].summer).map(set=>set.map(c=>k.mat(c,'leaf')));
// a clump of leaves round c with half sizes R; crown = middle of the whole, high = its half height. Leaves high in the crown
// and on the upper side of a clump are light, those under it dark, so that the crown reads as one mass.
function clump(k,r,c,R,count,L,set,crown,high,{part='leaves',wide=.72}={}){const out=unit(add(sub(c,crown),[0,.01,0])),tint=r.in(-.18,.18);
  for(let i=0;i<count;i++){let d=sphere(r);if(d[1]<-.4&&r.is(.55))d=[d[0],-d[1],d[2]];const deep=r.is(.24),f=deep?r.in(.3,.72):r.in(.82,1.13),p=add(c,mul(times(d,R),f));
    const n=unit(add(add(mul(d,.55),mul(out,.8)),[0,.3,0])),v=d[1]*.42+(p[1]-crown[1])/high*.72+tint+r.in(-.28,.28)-(deep?.35:0);
    blade(k,part,set[v<-.22?0:v>.36?2:1],p,unit(add(d,mul(rand3(r),.85))),n,L*r.in(.75,1.25),L*wide*r.in(.8,1.2),r);}}
// ---- bark
function bark(k,sort){
  if(sort==='birch'){const w=k.mat('#cfc9b8','bark'),dk=k.mat('#3f3a33','bark'),gr=k.mat('#a9a495','bark');
    return k.mat('#cfc9b8','bark',(u,v,q)=>{const row=Math.floor(u/.07+noise(v*9,u*3)*.8),col=Math.floor(v/.16+hash(row*3.1)),h=hash(row*17.3+col*5.7);if(h<.2)q.m=dk;else if(noise(u*1.3+v*4,v*7)>.64)q.m=gr;else q.m=w;if(q.y<.55+.4*noise(v*14,2))q.m=noise(v*40,u*9)>.55?gr:dk;});}
  const [a,b,c]={oak:['#6e5c48','#4a3c2e','#857158'],apple:['#75634f','#51412f','#8d7b63'],pine:['#855940','#52362a','#a07050']}[sort],A=k.mat(a,'bark'),B=k.mat(b,'bark'),C=k.mat(c,'bark'),stretch=sort==='pine'?[14,7]:[24,3.5];
  return k.mat(a,'bark',(u,v,q)=>{const n=noise(v*stretch[0]+noise(u*5,v*3)*1.5,u*stretch[1]),e=noise(v*7,u*9);q.m=n<.36?B:n>.66||e>.72?C:A;q.l+=(noise(v*60,u*14)-.5)*.3*seenAt(.03,q.px);});}
// a bent path from a to b: points, pushed aside by noise and lifted (sag<0) or let hang
function bend(r,a,b,n,wob,lift){const L=len(sub(b,a)),pts=[];for(let i=0;i<=n;i++){const t=i/n,s=Math.sin(t*Math.PI),p=lerp(a,b,t);pts.push(add(p,[r.in(-wob,wob)*L*s,lift*L*s+r.in(-wob,wob)*L*s*.5,r.in(-wob,wob)*L*s]));}return pts;}
const taper=(n,a,b)=>Array.from({length:n},(_,i)=>mix(a,b,i/(n-1)));
function limb(k,mat,pts,r0,r1,sides,snow){k.tube('wood',mat,pts,taper(pts.length,r0,r1),{sides,cap:false});if(snow!=null)snowLine(k,snow,pts,r0,r1);}
// bare ends of a winter branch: thin rods with forks
function twigs(k,r,mat,p,dir,R,n,thick,snow){for(let i=0;i<n;i++){const d=unit(add(add(sphere(r),mul(dir,.9)),[0,.35,0])),e=add(p,mul(d,R*r.in(.55,1.15))),m=add(lerp(p,e,.55),mul(rand3(r),R*.14));
    k.tube('wood',mat,[p,m,e],[thick,thick*.65,thick*.25],{sides:3,cap:false});if(snow!=null&&r.is(.55))snowPad(k,snow,add(m,[0,thick*.5,0]),r.in(.025,.055),r);
    for(let j=0;j<3;j++){const a=j?lerp(m,e,j*.3):lerp(p,m,.7),f=add(a,mul(unit(add(add(d,rand3(r)),[0,.3,0])),R*r.in(.22,.45))),s=unit(cross(sub(f,a),[0,0,1]));tri(k,'wood',mat,add(a,mul(s,thick*.45)),add(a,mul(s,-thick*.45)),f,[0,.6,.8]);}}}
function roots(k,r,mat,R,n){const a0=r()*TAU;for(let i=0;i<n;i++){const a=a0+i/n*TAU+r.in(-.4,.4),c=Math.cos(a),s=Math.sin(a),L=R*r.in(2,3.3);
    k.tube('wood',mat,[[c*R*.45,R*1.5,s*R*.45],[c*R*1.25,R*.42,s*R*1.25],[c*L*.75+r.in(-.1,.1)*R,R*.14,s*L*.75],[c*L+r.in(-.3,.3)*R,0,s*L+r.in(-.3,.3)*R]],[R*.5,R*.4,R*.2,R*.04],{sides:6,cap:false});}}
// ---------------------------------------------------------------- broad crowns: oak and apple
// Clumps are placed first, inside the shape of the crown; then limbs are led to them, so the crown always has the shape asked for.
function broad(k,d,r,sort){const H=d.tall,apple=sort==='apple',old=d.age/100,full=d.leaves/100,wide=d.spread/100,when=d.season,winter=when==='winter';
  const wood=bark(k,sort),snow=winter?snowMat(k):null,R=H*(apple?.034:.03)*(.6+.8*old),fork=H*(apple?.23:.27)*r.in(.85,1.15),lean=d.lean/100*H*.35,la=r()*TAU,off=[Math.cos(la)*lean,0,Math.sin(la)*lean*.5];
  const rx0=H*(apple?.46:.38)*(.6+.75*wide),ry0=(H-fork)*(apple?.47:.5),crown=add([0,H-ry0-H*.02,0],off),top=add([0,fork,0],mul(off,.35));
  const trunk=[[0,-.0,0],[0,R*1.1,0],add(lerp([0,0,0],top,.55),[r.in(-.6,.6)*R,0,r.in(-.6,.6)*R]),top];k.tube('wood',wood,trunk,[R*1.55,R*1.08,R*.95,R*.9],{sides:11,cap:false});roots(k,r,wood,R,apple?4:6);
  // clumps over the shell of the crown (spread evenly, then jolted), a few within
  const N=Math.round((apple?24:34)*(.75+.5*wide)),spots=[],a0=r()*TAU,cs=rx0*(apple?.27:.245);
  for(let i=0;i<N;i++){const y=1-(i+.5)/N*1.62,s=Math.sqrt(Math.max(0,1-y*y)),a=a0+i*2.4+r.in(-.45,.45),f=(i%5===4?r.in(.25,.55):r.in(.72,1.02))*(.85+.3*noise(a*1.3+d.seed,y*2.2));
    spots.push(add(crown,[Math.cos(a)*s*rx0*f,y*ry0*f*(y<0?.8:1),Math.sin(a)*s*rx0*f*.92]));}
  // limbs: sectors round the trunk and one leader upward
  const m=apple?4:5,b0=r()*TAU,ends=[];for(let i=0;i<m;i++){const a=b0+i/m*TAU+r.in(-.3,.3);ends.push({dir:unit([Math.cos(a),r.in(.15,.55),Math.sin(a)]),of:[]});}ends.push({dir:[0,1,0],of:[]});
  for(const p of spots){const v=unit(sub(p,top));let best=ends[0],bd=-9;for(const e of ends){const x=dot(v,e.dir);if(x>bd){bd=x;best=e;}}best.of.push(p);}
  for(const e of ends){if(!e.of.length)continue;let mid=[0,0,0];for(const p of e.of)mid=add(mid,mul(p,1/e.of.length));const tip=lerp(top,mid,.78),path=bend(r,add(top,[0,-R*.7,0]),tip,5,apple?.16:.11,apple?.04:.09),r0=R*(.34+.06*Math.min(6,e.of.length));
    limb(k,wood,path,r0,r0*.34,7,snow);
    for(const p of e.of){let j=1,near=1e9;for(let i=1;i<path.length;i++){const l=len(sub(path[i],p))+Math.max(0,path[i][1]-p[1])*1.5;if(l<near){near=l;j=i;}}
      const t=r0*mix(1,.34,j/(path.length-1))*.7,br=bend(r,path[j],p,3,.14,.08);limb(k,wood,br,t,R*.07,5,snow);
      if(winter){twigs(k,r,wood,p,unit(sub(p,path[j])),cs*1.35,apple?5:6,R*.075,snow);twigs(k,r,wood,br[2],unit(sub(br[2],br[1])),cs,2,R*.08,snow);}}}
  if(winter)return;
  const sets=leafMats(k,sort,when),thin=when==='autumn'?.78:when==='spring'?(apple?.6:.85):1,sz=Math.pow(H/(apple?4:7),.4),L=(apple?.11:.135)*sz*(1.12-.12*thin);
  const per=Math.min(Math.round((apple?300:295)*(.25+.95*full)*thin),Math.round((apple?9000:11000)/spots.length));
  for(const p of spots){const set=sets[r()*sets.length|0],c=cs*r.in(.85,1.25);clump(k,r,p,[c*1.08,c*.76,c*1.08],Math.round(per*r.in(.82,1.1)),L,set,crown,ry0);}
  // a few clumps about the middle, so that one does not see straight through the heart of the crown
  for(let i=0;i<4;i++)clump(k,r,add(crown,[r.in(-.35,.35)*rx0,r.in(-.25,.35)*ry0,r.in(-.35,.35)*rx0]),[cs*1.1,cs*.8,cs*1.1],Math.round(per*.4),L*1.25,sets[i%sets.length],crown,ry0);
  if(!apple)return;
  if(when==='spring'){const w=[k.mat('#e4cfc4','leaf'),k.mat('#efe3d6','leaf'),k.mat('#d9a9a6','leaf')];const clusters=Math.min(20,Math.round(460/spots.length));for(const p of spots)for(let j=0;j<clusters;j++){const q=unit(add(sphere(r),[0,.25,.2])),o=add(p,mul(times(q,[1,.76,1]),cs*r.in(.96,1.13))),m=w[r()*3|0];for(let i=0;i<8;i++){const n=unit(add(add(q,mul(rand3(r),.5)),[0,.5,0]));blade(k,'leaves',r.is(.8)?m:w[r()*3|0],add(o,mul(rand3(r),.1)),n,n,.11,.11,r);}}}
  else{const skin=[k.mat(when==='autumn'?'#ad3a2a':'#bf5136','cloth'),k.mat('#c99a34','cloth')],fruit=(p,m)=>k.ball('fruit',m,p,.064,{rows:3,sides:6});
    for(let i=0,n=when==='autumn'?90:60;i<n;i++){const p=spots[r()*spots.length|0],q=unit(add(sphere(r),[0,-.1,.55]));fruit(add(p,mul(times(q,[1,.76,1]),cs*r.in(1,1.1))),skin[r()*2|0]);}
    if(when==='autumn')for(let i=0;i<10;i++){const a=r()*TAU,f=r.in(.3,1)*rx0;fruit([off[0]+Math.cos(a)*f,.05,off[2]+Math.sin(a)*f],skin[r()*2|0]);}}}
// ---------------------------------------------------------------- birch: a slim leader (sometimes two), light branches, hanging sprays
function birch(k,d,r){const H=d.tall,old=d.age/100,full=d.leaves/100,wide=d.spread/100,winter=d.season==='winter',wood=bark(k,'birch'),snow=winter?snowMat(k):null,dk=k.mat('#514439','bark'),R=H*.016*(.7+.7*old);
  const stems=r.is(.35)?2:1,sets=winter?null:leafMats(k,'birch',d.season),la=r()*TAU,crown=[Math.cos(la)*d.lean/200*H,H*.66,Math.sin(la)*d.lean/300*H],clumps=[];
  roots(k,r,wood,R*1.05,4);
  for(let s=0;s<stems;s++){const side=stems>1?(s?1:-1):0,h=H*(s?r.in(.72,.85):.97),top=add([side*H*.09+r.in(-.03,.03)*H,h,r.in(-.04,.04)*H],[crown[0],0,crown[2]]),path=bend(r,[side*R*.7,0,0],top,8,.035,0),rs=path.map((_,i)=>mix(R*(s?.85:1),.012,Math.pow(i/8,1.1)));rs[0]*=1.45;
    k.tube('wood',wood,path,rs,{sides:9,cap:false});const at=t=>{const i=Math.min(7,t*8|0);return lerp(path[i],path[i+1],t*8-i);};
    const n=Math.round((stems>1?9:15)*(.8+.3*wide));let a=r()*TAU;
    for(let i=0;i<n;i++){const t=mix(.34,.95,(i+r.in(0,.7))/n),from=at(t);a+=2.4+r.in(-.3,.3);const L=H*(.1+.17*wide)*(1.12-t*.75)*r.in(.8,1.25),to=add(from,[Math.cos(a)*L,L*r.in(.35,.8),Math.sin(a)*L]),br=bend(r,from,to,4,.09,.16),thick=Math.max(.012,R*(1-t)*.6);
      limb(k,t>.6?dk:wood,br,thick,.007,4,snow);clumps.push({p:br[4],o:unit(sub(br[4],br[3])),s:1},{p:br[2],o:[0,1,0],s:.7});}
    clumps.push({p:path[8],o:[0,1,0],s:.9},{p:path[7],o:[0,1,0],s:1});}
  const C=H*.062*(.8+.45*wide);
  for(const c of clumps){if(winter){twigs(k,r,dk,c.p,add(c.o,[0,-.7,0]),C*2.1*c.s,4,.008,snow);continue;}
    const set=sets[r()*sets.length|0],m=Math.round((40+215*full)*c.s);
    clump(k,r,add(c.p,[0,-C*.35,0]),[C*.95*c.s,C*1.5*c.s,C*.95*c.s],m,.09,set,crown,H*.33);
    // sprays that hang under the clump
    for(let j=0;j<2;j++){const q=add(c.p,[r.in(-C,C),-C*r.in(.6,1.2),r.in(-C,C)]);for(let i=0,e=Math.round(5+13*full);i<e;i++){const p=add(q,[r.in(-.07,.07),-i*.07,r.in(-.07,.07)]),o=unit([p[0]-crown[0],.4,p[2]-crown[2]]);blade(k,'leaves',set[r.is(.3)?0:1],p,rand3(r),o,.095,.07,r);}}}}
// ---------------------------------------------------------------- pine: rings of drooping boughs, each a fan of ragged needle sprays
function pine(k,d,r){const H=d.tall,old=d.age/100,full=d.leaves/100,wide=d.spread/100,when=d.season,wood=bark(k,'pine'),R=H*.02*(.65+.75*old);
  const tint={spring:['#2f4a38','#42603f','#5f7c48'],summer:['#2b4437','#3b5940','#53704a'],autumn:['#32452f','#455a39','#5f7043'],winter:['#32453f','#43584d','#63766a']}[when].map(c=>k.mat(c,'leaf')),snow=when==='winter'?snowMat(k):null;
  const la=r()*TAU,lx=Math.cos(la)*d.lean/100*H*.14,lz=Math.sin(la)*d.lean/100*H*.14,axis=t=>[lx*t*t,H*t,lz*t*t];
  k.tube('wood',wood,[0,.04,.15,.4,.6,.8,.99].map(axis),[R*1.5,R*1.08,R*.95,R*.75,R*.55,R*.33,.02],{sides:10,cap:false});roots(k,r,wood,R,5);
  const low=r.in(.17,.27)+old*.08,tiers=Math.round(mix(10,13,(H-3)/9)),sz=Math.pow(H/8,.6),reach=H*(.13+.2*wide);
  // a spray: a jagged pointed piece from p along a, spread to the side b
  const spray=(p,a,b,L,W,n,mat)=>{const tip=add(p,mul(a,L)),m=add(p,mul(a,L*.42));tri(k,'leaves',mat,p,add(add(m,mul(b,W)),[0,-L*.08,0]),add(p,mul(a,L*.62)),n);tri(k,'leaves',mat,p,add(add(m,mul(b,-W)),[0,-L*.08,0]),add(p,mul(a,L*.62)),n);tri(k,'leaves',mat,add(m,mul(b,W*.38)),add(m,mul(b,-W*.38)),tip,n);};
  // a few dead stubs under the crown
  for(let i=0;i<5;i++){const t=r.in(.08,low),a=r()*TAU,f=axis(t);k.tube('wood',wood,[f,add(f,[Math.cos(a)*R*2.6,-R*.3,Math.sin(a)*R*2.6])],[R*.16,.008],{sides:4,cap:false});}
  let a=r()*TAU;
  for(let i=0;i<tiers;i++){const u=i/(tiers-1),t=mix(low,.93,u),Lt=(reach*Math.pow(1-u,.72)+.28*sz)*(i?1:.85),n=i>tiers-3?4:5;
    for(let j=0;j<n;j++){a+=TAU/n+r.in(-.35,.35);const L=Lt*r.in(.72,1.18),dir=[Math.cos(a),0,Math.sin(a)],side=[-dir[2],0,dir[0]],f=add(axis(t+r.in(-.025,.025)),[0,0,0]),droop=r.in(.2,.42)*(1-u*.8);
      const P=s=>add(f,[dir[0]*L*s,L*(.16*s-droop*Math.sin(s*2.2)+Math.max(0,s-.65)*.5*droop+u*.35*s),dir[2]*L*s]),path=[0,.3,.6,.85].map(P);
      limb(k,wood,path,Math.max(.012,R*(1-t)*.55),.006,4,snow);
      const steps=Math.max(3,Math.round(L/(.2*sz)*(.55+.6*full)));
      for(let q=0;q<steps;q++){const s=mix(.18,.98,(q+.5)/steps),p=P(s),w=L*.3*(1.15-s*.7)+.09*sz,v=u*.9+s*.55+r.in(-.45,.45),mat=tint[v<.45?0:v>1.1?2:1],nrm=unit(add(mul(dir,.55),[0,.85,0]));
        for(const e of[-1,1]){const g=unit(add(add(mul(side,e),mul(dir,r.in(.25,.8))),[0,r.in(-.3,.05),0]));spray(p,g,unit(cross(g,[0,1,0])),w*r.in(.8,1.25),w*.27,unit(add(nrm,mul(side,e*.35))),mat);}
        spray(add(p,[0,.03,0]),unit(add(dir,[0,r.in(-.15,.2),0])),side,w*.85,w*.34,nrm,mat);
        if(snow!=null&&s>.3&&r.is(.75)){const g=unit(add(dir,[0,r.in(-.1,.12),0])),o=add(p,add(mul(side,r.in(-.4,.4)*w),[0,.055,0]));tri(k,'snow',snow,add(o,mul(side,w*r.in(.2,.42))),add(o,mul(g,w*r.in(.45,.75))),add(o,mul(side,-w*r.in(.2,.42))),[0,1,.2]);tri(k,'snow',snow,add(o,mul(side,w*.2)),add(o,mul(g,-w*.35)),add(o,mul(side,-w*.2)),[0,1,0]);}
        if(q%2)spray(add(p,[0,-.01,0]),unit(add(mul(dir,.4),[r.in(-.3,.3),-1,r.in(-.3,.3)])),side,w*.55,w*.22,unit(add(dir,[0,-.1,0])),tint[0]);}
      spray(P(.96),unit(add(dir,[0,.25,0])),side,.22*sz,.08*sz,[0,1,0],tint[2]);}}
  for(let i=0;i<26;i++){const t=r.in(.86,.995),g=r()*TAU,dir=unit([Math.cos(g),r.in(.1,.9),Math.sin(g)]),f=axis(t);spray(f,dir,unit(cross(dir,[0,1,0])),(1.02-t)*H*.3+.14,.07,unit(add(dir,[0,.7,0])),tint[1+(i&1)]);}
  for(let i=0;i<3;i++)spray(axis(.96+i*.012),[r.in(-.2,.2),1,r.in(-.2,.2)],[1,0,0],.3*sz,.07,[0,.6,.8],tint[2]);}
// ---------------------------------------------------------------- the kinds of tree
const treeRange=(tall,min,max)=>({tall:['Height',tall,min,max,.5],spread:['Spread',55,0,100,5],age:['Age',45,0,100,5],leaves:['Leaves',70,0,100,5],lean:['Lean',15,0,100,5]});
const SORTS={oak:['Oak',treeRange(7,3,11),(k,d,r)=>broad(k,d,r,'oak')],birch:['Birch',treeRange(7.5,3,12),birch],pine:['Pine',treeRange(8,3,12),pine],apple:['Apple tree',treeRange(4,2.5,6),(k,d,r)=>broad(k,d,r,'apple')]};
for(const n in SORTS){const [label,range,make]=SORTS[n];kindOf(n,{label,group:'nature',range,choose:{season:season()},make});}
kindOf('tree',{label:'Tree',group:'nature',range:treeRange(6,2.5,12),choose:{sort:['Sort','oak',Object.keys(SORTS)],season:season()},make(k,d,r){SORTS[d.sort][2](k,d,r);}});
// ---------------------------------------------------------------- bush and hedge
kindOf('bush',{label:'Bush',group:'nature',range:{tall:['Height',1.1,.4,2.2,.1],wide:['Width',1.4,.5,3,.1],leaves:['Leaves',75,0,100,5]},choose:{season:season(),bears:['Bears','nothing',['nothing','berries','flowers']]},
  make(k,d,r){const winter=d.season==='winter',wood=k.mat('#5a4a36','bark',TEX.rough({size:.1,much:.2})),sets=leafMats(k,'bush',d.season),H=d.tall,W=d.wide/2,crown=[0,H*.45,0],spots=[],snow=winter?snowMat(k):null;
    const n=Math.round(5+d.wide*3);for(let i=0;i<n;i++){const a=i*2.4+r(),f=i<2?.2:r.in(.45,.95),c=Math.min(H*.4,W*.55)*r.in(.75,1.15),y=Math.max(c*.62,H*(1-.55*f*f)-c*.8);spots.push({p:[Math.cos(a)*W*f*.85,y,Math.sin(a)*W*f*.8],c});}
    for(const {p,c} of spots){const foot=[r.in(-.12,.12)*W,0,r.in(-.12,.12)*W],path=bend(r,foot,p,3,.12,.1);limb(k,wood,path,.025*(H+.4),.007,4);
      if(winter){twigs(k,r,wood,p,unit(sub(p,path[1])),c*1.15,7,.009);twigs(k,r,wood,path[2],[0,1,0],c,3,.009);if(r.is(.5))clump(k,r,p,[c,c*.7,c],Math.round(d.leaves*.3),.07,sets[0],crown,H*.5);for(let i=0;i<8;i++){const q=sphere(r);if(q[1]<.1)continue;snowPad(k,snow,add(p,mul(q,c*.85)),r.in(.05,.11),r);}continue;}
      clump(k,r,p,[c,c*.85,c],Math.min(Math.round((40+200*d.leaves/100)*Math.min(1.3,.5+c)),Math.round(2100/spots.length)),.1,sets[r()*sets.length|0],crown,H*.55);}
    // low leaves close the foot
    if(!winter)for(let i=0;i<7;i++){const a=i/7*TAU+r();clump(k,r,[Math.cos(a)*W*.55,H*.13,Math.sin(a)*W*.55],[W*.34,H*.14,W*.34],Math.round(18+34*d.leaves/100),.1,sets[0],crown,H*.55);}
    if(d.bears!=='nothing'){const m=k.mat(d.bears==='berries'?'#96332c':'#e8ddc8',d.bears==='berries'?'cloth':'leaf');for(const {p,c} of spots)for(let i=0,m2=Math.ceil(36/spots.length);i<m2;i++){const q=sphere(r),o=add(p,mul(q,c*1.08));if(o[1]<.05)continue;if(d.bears==='berries')k.ball('fruit',m,o,.028,{rows:2,sides:5});else for(let j=0;j<3;j++){const n2=unit(add(q,mul(rand3(r),.5)));blade(k,'fruit',m,add(o,mul(rand3(r),.04)),n2,n2,.055,.05,r);}}}}});
kindOf('hedge',{label:'Hedge',group:'nature',range:{long:['Length',4,1,10,.5],tall:['Height',1.2,.5,2.2,.1],thick:['Thickness',.8,.4,1.5,.1],neat:['Trimmed',40,0,100,5]},choose:{season:season()},
  make(k,d,r){const L=d.long,H=d.tall,T=d.thick/2,wild=1-d.neat/100,winter=d.season==='winter',sets=leafMats(k,'bush',d.season),wood=k.mat('#54452f','bark'),snow=winter?snowMat(k):null,core=k.mat(winter?'#463c2b':'#3d5030','leaf',TEX.rough({size:.12,much:.3}));
    const swell=x=>1+(noise(x*1.6+d.seed*7,3)-.5)*(.25+.8*wild),high=x=>H*(1+(noise(x*1.1+d.seed*3,9)-.5)*(.16+.55*wild))*(.55+.45*step(0,.45,L/2-Math.abs(x)));
    const at=(x,a,f)=>{const c=Math.cos(a),s=Math.sin(a),h=high(x),half=h*.5,w=T*swell(x)*(.6+.4*step(0,.35,L/2-Math.abs(x))),q=v=>Math.sign(v)*Math.pow(Math.abs(v),.65);return [x,half+q(s)*half*(s>0?f:1),q(c)*w*f];};
    // a dark ragged body within, closed at its ends
    const fill=winter?.3:.7;if(!winter)k.sheet('core',core,Math.ceil(L*5),14,(s,t)=>{const x=-L/2+.08+s*(L-.16),f=(s===0||s===1?.05:fill)*(.8+.4*noise(x*6,t*14+d.seed)),p=at(x,t*TAU,f);return [p[0],Math.max(.02,p[1]),p[2]];},{closed:true});
    for(let x=-L/2+.2;x<L/2-.1;x+=r.in(.16,.36)){const p=at(x+r.in(-.25,.25),r.in(.3,2.8),r.in(.6,.9));limb(k,wood,bend(r,[x,0,r.in(-.45,.45)*T],p,3,.22,0),r.in(.018,.032),.008,4);if(winter)for(let i=0;i<3;i++){const q=at(x+r.in(-.2,.2),r.in(-.5,3.6),r.in(.4,.85));q[1]=Math.max(.1,q[1]);twigs(k,r,wood,q,unit([r.in(-1,1),r.in(.1,.9),q[2]]),.27+.14*wild,i%2?1:2,.008);}
      if(winter)for(let i=0;i<5;i++){const q=at(x+r.in(-.2,.2),r.in(-.4,3.5),r.in(.7,1.05));q[1]=Math.max(.06,q[1]);leaf(k,'leaves',sets[0][r()*3|0],q,rand3(r),[0,.8,.6],.07,.045,r);}}
    if(winter)for(let i=0,m=Math.round(L*44);i<m;i++){const x=r.in(-L/2+.08,L/2-.08),q=at(x,r.in(.75,2.4),r.in(.82,1.02));snowPad(k,snow,q,r.in(.05,.11),r);}
    const n=Math.round(L*Math.min(winter?110:820,(winter?110:820)*(H+2*T)/2.2)),crown=[0,H*.4,0];
    for(let i=0;i<n;i++){const end=r.is(T*2/(L+T*2)),x=end?(r.is(.5)?1:-1)*(L/2-r.in(0,.18)):r.in(-L/2+.02,L/2-.02),a=r.in(-.55,Math.PI+.55),f=(end?r.in(.3,1.05):r.in(.84,1.1))+(r.is(.04)?r.in(0,.3)*wild:0),p=at(x,a,f);p[1]=Math.max(.04,p[1]+(end?r.in(-.1,.1):0));
      const o=unit([end?Math.sign(x)*.9:0,Math.sin(a),Math.cos(a)]),n2=unit(add(o,[0,.35,0])),v=.22+Math.sin(a)*.5+(p[1]/H-.5)*.7+(noise(x*3+d.seed,a*2)-.5)*1.1+r.in(-.3,.3);
      blade(k,'leaves',sets[((noise(x*1.3,d.seed)*1.3+r()*.45)*sets.length|0)%sets.length][v<-.15?0:v>.58?2:1],p,unit(add(o,mul(rand3(r),.8))),n2,r.in(.09,.145),r.in(.07,.105),r);}}});
// ---------------------------------------------------------------- flowers: a bed of earth edged with stones, leaves and blooms
const BLOOMS={mixed:['#b8473a','#d6a63a','#e6ddc6','#7a6aa8','#c9788a'],red:['#a93b30','#bf5340','#8f2f33'],yellow:['#d8ab34','#e0c250','#c98a2c'],white:['#e6e0ce','#d9d2c2','#efe6cf'],blue:['#5f6ea6','#7a6aa8','#8c96bd']};
kindOf('flowers',{label:'Flower bed',group:'nature',range:{long:['Length',1.6,.6,4,.1],deep:['Depth',.8,.4,1.6,.1],tall:['Height',.4,.15,1,.05],full:['Fullness',65,10,100,5],edged:['Stone edging',60,0,100,5]},choose:{colour:['Colour','mixed',Object.keys(BLOOMS)],season:season()},
  make(k,d,r){const winter=d.season==='winter',a=d.long/2,b=d.deep/2,soil=k.mat('#5b4534','earth',TEX.rough({size:.06,much:.3})),stone=[k.mat('#8d877a','stone'),k.mat('#776f63','stone'),k.mat('#9a907e','stone')];
    const greens=(d.season==='autumn'?['#6d6c34','#8a7c3a','#596030']:d.season==='winter'?['#6b6344','#57503a','#7a7152']:['#4f6c34','#668240','#40592e']).map(c=>k.mat(c,'leaf'));
    const oval=(t,f)=>{const g=t*TAU,c=Math.cos(g),s=Math.sin(g),q=v=>Math.sign(v)*Math.pow(Math.abs(v),.6);return [q(c)*a*f,q(s)*b*f];};
    k.sheet('soil',soil,3,22,(s,t)=>{const [x,z]=oval(t,(1-s)*(1+(noise(t*19,d.seed)-.5)*.14));return [x,s*.09+(s>0?noise(x*9,z*9)*.045:0),z];},{closed:true,out:[0,1,0]});
    const n=Math.min(20,Math.round((a+b)*2*6));for(let i=0;i<n;i++){if(hash(i*3.1+d.seed)*100>d.edged)continue;const [x,z]=oval((i+r.in(-.2,.2))/n,1.02),s=r.in(.05,.085);k.at([x,s*.45,z],r()*360,()=>k.ball('edge',stone[r()*3|0],[0,0,0],[s*1.3,s*.75,s*.9],{rows:3,sides:6,bump:v=>.85+.35*noise(v[0]*3+i,v[1]*3+v[2]*4)}));}
    const bl=BLOOMS[d.colour].map(c=>k.mat(c,'cloth')),eye=k.mat('#b58a2e','cloth'),m=Math.min(95,Math.round(a*b*4*(20+.8*d.full)));
    if(winter){const sn=snowMat(k);for(let i=0;i<30;i++){const [x,z]=oval(r(),Math.sqrt(r())*.85);snowPad(k,sn,[x,.09,z],r.in(.05,.12),r);}}
    for(let i=0;i<m;i++){const [x,z]=oval(r(),Math.sqrt(r())*.9),H=d.tall*(.55+.65*noise(x*3+d.seed,z*3))*r.in(.75,1.1),g=noise(x*4+7,z*4+d.seed);
      for(let j=0;j<5;j++){const ang=r()*TAU,rad=r.in(.02,.1),n2=unit([Math.cos(ang)*.5,1,Math.sin(ang)*.5]);blade(k,'plant',greens[r()*3|0],[x+Math.cos(ang)*rad,.09+r()*H*.6,z+Math.sin(ang)*rad],n2,n2,r.in(.1,.17),r.in(.045,.075),r);}
      if(d.season==='winter'||r()>(d.season==='autumn'?.4:.8))continue;const col=bl[(g*bl.length*2.2|0)%bl.length],top=[x+r.in(-.05,.05),.1+H,z+r.in(-.05,.05)],s=r.in(.028,.048);
      tri(k,'plant',greens[0],[x-.006,.08,z],[x+.006,.08,z],top,[0,.7,.7]);
      const tilt=unit([r.in(-.3,.3),1,r.in(0,.7)]),e1=unit(cross(tilt,[1,0,0])),e2=cross(tilt,e1),turn=r()*TAU;
      for(let j=0;j<5;j++){const g1=turn+j/5*TAU,p=g2=>add(top,add(mul(e1,Math.cos(g2)*s),mul(e2,Math.sin(g2)*s)));tri(k,'bloom',col,top,p(g1-.52),p(g1+.52),tilt);}
      k.face('bloom',eye,[[-1,-1],[1,-1],[1,1],[-1,1]].map(([i1,j1])=>add(add(top,mul(tilt,.006)),add(mul(e1,i1*s*.25),mul(e2,j1*s*.25)))));}}});
// ---------------------------------------------------------------- stump, rock, log
const woodRings=(k,cx=0,cz=0)=>{const a=k.mat('#a58a64','wood'),b=k.mat('#8a6e4c','wood'),c=k.mat('#66503a','wood');return k.mat('#a58a64','wood',(u,w,q)=>{const x=u-cx,y=w-cz,d=Math.hypot(x,y)+(noise(x*7,y*7)-.5)*.05,g=Math.abs(Math.atan2(y,x)*3+noise(d*12,3)*2)%3;q.m=d<.035?c:(d*34)%1<.34?b:a;if(g<.09&&d>.06&&noise(x*30,y*30)>.35)q.m=c;});};
const mossy=(k)=>[k.mat('#56652e','leaf',TEX.rough({size:.05,much:.35})),k.mat('#6a7a36','leaf',TEX.rough({size:.05,much:.35}))];
// a standing or lying round of wood: rings of points, the end a disk with its own uv so the years show
function disk(k,mat,pts,mid,uv,n){const p=k.part('cut'),c=k.vert(mid,n,...uv(mid)),s=k.nv;for(const q of pts)k.vert(q,n,...uv(q));for(let i=0;i<pts.length;i++)k.tri(c,s+i,s+(i+1)%pts.length,mat,p);}
kindOf('stump',{label:'Stump',group:'nature',range:{thick:['Thickness',.6,.25,1.2,.05],high:['Height',.45,.15,1,.05],moss:['Moss',40,0,100,5],roots:['Roots',5,0,8,1]},choose:{top:['Top','sawn',['sawn','broken','chopping']],season:season()},
  make(k,d,r){const R=d.thick/2,H=d.high,wood=bark(k,'oak'),moss=mossy(k),n=20,slope=[r.in(-.12,.12),r.in(-.12,.12)];
    const rad=(t,f)=>R*f*(1+(noise(Math.cos(t*TAU)*2.4+d.seed,Math.sin(t*TAU)*2.4)-.5)*.5),topY=t=>d.top==='broken'?H*(.62+.75*noise(t*11+d.seed,2)*step(0,.5,Math.abs(t-.5)*2)):H+Math.cos(t*TAU)*R*slope[0]+Math.sin(t*TAU)*R*slope[1];
    const at=(t,s)=>{const f=1+.5*Math.pow(1-s,4),x=rad(t%1,f);return [Math.sin(t*TAU)*x,s*topY(t%1),Math.cos(t*TAU)*x];};
    k.sheet('bark',wood,6,n,(s,t)=>at(t,s),{closed:true,uv:(s,t)=>[s*H,t*TAU*R]});
    const ring=Array.from({length:n},(_,i)=>at(i/n,1)),mid=[0,d.top==='broken'?H*.55:H+.002,0];disk(k,woodRings(k),ring,mid,q=>[q[0],q[2]],[0,1,0]);
    for(let i=0,m=Math.round(d.roots);i<m;i++){const a=i/m*TAU+r.in(-.3,.3),c=Math.cos(a),s=Math.sin(a);const b=a+r.in(-.45,.45),L=R*r.in(1.9,2.6);k.tube('roots',wood,[[c*R*.6,H*.5,s*R*.6],[c*R*1.2,R*.24,s*R*1.2],[(c+Math.cos(b))*L*.42,R*.12,(s+Math.sin(b))*L*.42],[Math.cos(b)*L,0,Math.sin(b)*L]],[R*.3,R*.25,R*.17,R*.07],{sides:7,cap:false});}
    for(let i=0,m=Math.round(d.moss*2.2);i<m;i++){const t=(.55+r.in(-.22,.22)*r.in(0,1.6)+d.seed*.13)%1,s=Math.pow(r(),1.6)*.9,p=at((t+1)%1,s),o=unit([p[0],.5,p[2]]);leaf(k,'moss',moss[r()*2|0],add(p,mul(o,.014)),o,o,r.in(.035,.09),r.in(.03,.06),r);}
    if(d.season==='winter'){const sn=snowMat(k);for(let i=0;i<9;i++){const a=r()*TAU,f=Math.sqrt(r())*.62*R;snowPad(k,sn,[Math.sin(a)*f,topY((a/TAU)%1)+.006,Math.cos(a)*f],R*r.in(.22,.4),r);}}
    if(d.top==='chopping'){const iron=k.mat('#66686c','metal'),ash=k.mat('#8a6a42','wood',TEX.wood());k.at([R*.12,H,0],[0,r.in(-40,40),0],()=>{k.box('axe',iron,[0,-.02,0],[.035,.15,.11],{turn:0,taper:[.9,.75]});k.beam('axe',ash,[0,.1,0],[.5,.42,.06],.032,.045);});}
    if(r.is(.6)&&d.season!=='winter'){const cap=k.mat('#a9703f','cloth'),stem=k.mat('#d8ccb0','cloth'),a=r()*TAU;for(let i=0;i<5;i++){const g=a+r.in(-.35,.35),x=Math.sin(g)*R*r.in(1.4,1.8),z=Math.cos(g)*R*r.in(1.4,1.8),h=r.in(.04,.09);k.tube('mushroom',stem,[[x,0,z],[x,h,z]],.012,{sides:5,cap:false});k.lathe('mushroom',cap,[x,h-.008,z],[[0,0],[h*.6,0],[h*.45,h*.28],[0,h*.45]],{sides:8});}}}});
// a lump of rock: a many-sided ball jolted by noise and cut off flat where it lies; every face flat, mossy where it looks up
function boulder(k,r,at,R,mats,moss,much,seed,level){const t=(1+Math.sqrt(5))/2,V=[[-1,t,0],[1,t,0],[-1,-t,0],[1,-t,0],[0,-1,t],[0,1,t],[0,-1,-t],[0,1,-t],[t,0,-1],[t,0,1],[-t,0,-1],[-t,0,1]].map(unit);
  let F=[[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];
  const mids=new Map(),mid=(a,b)=>{const K=a<b?a+','+b:b+','+a;if(!mids.has(K)){V.push(unit(add(V[a],V[b])));mids.set(K,V.length-1);}return mids.get(K);};
  for(let l=0;l<level;l++){const G=[];for(const [a,b,c] of F){const x=mid(a,b),y=mid(b,c),z=mid(c,a);G.push([a,x,z],[b,y,x],[c,z,y],[x,y,z]);}F=G;}
  const cuts=Array.from({length:7},()=>({n:unit([r.in(-1,1),r.in(-.3,1),r.in(-1,1)]),d:r.in(.66,.95)}));
  const P=V.map(v=>{let f=.82+.5*noise(v[0]*1.7+seed,v[1]*1.7+v[2]*1.1)+.16*noise(v[1]*4.5+seed,v[2]*4.5+v[0]*3);for(const c of cuts){const x=dot(v,c.n);if(x>0)f=Math.min(f,c.d*1.1/x);}const p=[v[0]*R[0]*f,v[1]*R[1]*f,v[2]*R[2]*f];if(p[1]<-R[1]*.35)p[1]=-R[1]*.35;return add(at,add(p,[0,R[1]*.35,0]));});
  const part=k.part('rock');
  for(const [a,b,c] of F){let n=unit(cross(sub(P[b],P[a]),sub(P[c],P[a])));const m=mul(add(add(P[a],P[b]),P[c]),1/3);if(dot(n,sub(m,add(at,[0,R[1]*.4,0])))<0)n=mul(n,-1);
    const green=(moss.snow?n[1]>.62:n[1]>1.02-much/90)&&noise(m[0]*5+seed,m[2]*5+m[1]*3)<(moss.snow?.82:.3+much/140),mat=green?moss[noise(m[0]*9,m[2]*9)>.5?1:0]:mats[noise(m[0]*3+seed,m[1]*5+m[2]*3)*5%mats.length|0];
    const s=k.nv;for(const i of[a,b,c]){const q=P[i],soft=unit(sub(q,add(at,[0,R[1]*.4,0])));k.vert(q,unit(add(mul(n,.8),mul(soft,.2))),q[0]+q[2],q[1]);}k.tri(s,s+1,s+2,mat,part);}}
kindOf('rock',{label:'Rock',group:'nature',range:{size:['Size',1,.25,2.5,.05],flat:['Flatness',35,0,100,5],moss:['Moss',35,0,100,5],company:['Smaller stones',3,0,8,1]},choose:{season:season()},
  make(k,d,r){const S=d.size/2,speck=TEX.rough({size:.09,much:.22}),mats=['#8a857a','#97907f','#7c786f'].map(c=>k.mat(c,'stone',speck)),winter=d.season==='winter',moss=winter?Object.assign([snowMat(k),snowMat(k)],{snow:true}):mossy(k),h=S*(.95-d.flat/100*.55)*r.in(.8,1.2);
    k.at([0,0,0],r()*360,()=>boulder(k,r,[0,0,0],[S*r.in(.95,1.3),h,S*r.in(.7,1)],mats,moss,d.moss,d.seed*3.3,3));
    for(let i=0,n=Math.round(d.company);i<n;i++){const a=r()*TAU,q=S*r.in(.09,.3);boulder(k,r,[Math.cos(a)*(S*1.2+q),0,Math.sin(a)*(S*1+q)],[q*1.2,q*.75,q],mats,moss,d.moss*.6,i*7.7+d.seed,1);}
    const g=(winter?['#7f784f','#978f5f']:['#60773a','#768c44']).map(c=>k.mat(c,'grass'));for(let i=0;i<150;i++){const a=r()*TAU,x=Math.cos(a)*S*r.in(.95,1.22),z=Math.sin(a)*S*r.in(.75,1);tri(k,'grass',g[r()*2|0],[x-.012,0,z],[x+.012,0,z+.005],[x+r.in(-.06,.06),r.in(.06,.16),z+r.in(-.06,.06)],[0,1,.3]);}}});
kindOf('log',{label:'Log',group:'nature',range:{long:['Length',2.6,1,6,.1],thick:['Thickness',.45,.2,.9,.05],moss:['Moss',35,0,100,5],stubs:['Broken branches',3,0,7,1],bent:['Crooked',30,0,100,5]},choose:{sort:['Wood','oak',['oak','birch','pine']],season:season()},
  make(k,d,r){const L=d.long,R=d.thick/2,wood=bark(k,d.sort),moss=mossy(k),n=14,rows=10,b1=r.in(-1,1)*d.bent/100*L*.14,taper=r.in(.74,.88);
    const rad=(s,t)=>R*mix(1,taper,s)*(1+(noise(s*L*3+d.seed,Math.cos(t*TAU)*1.8+Math.sin(t*TAU)*2.7)-.5)*.2),line=s=>Math.sin(s*Math.PI)*b1;
    const at=(s,t)=>{const x=rad(s,t%1),y=R*mix(1,taper,s)*.9+Math.cos(t*TAU)*x;return [-L/2+s*L,Math.max(0,y),line(s)+Math.sin(t*TAU)*x];};
    k.sheet('bark',wood,rows,n,(s,t)=>at(s,t),{closed:true,uv:(s,t)=>[s*L,t*TAU*R]});
    for(const s of[0,1]){const ring=Array.from({length:n},(_,i)=>at(s,i/n)),cy=R*mix(1,taper,s)*.9;disk(k,woodRings(k,0,0),ring,[-L/2+s*L,cy,line(s)],q=>[q[2]-line(s),q[1]-cy],[s?1:-1,0,0]);}
    for(let i=0,m=Math.round(d.stubs);i<m;i++){const s=r.in(.15,.85),t=r.in(-.3,.3),p=at(s,(t+1)%1),o=unit([r.in(-.5,.5),Math.cos(t*TAU),Math.sin(t*TAU)]),from=add(p,mul(o,-R*.3)),to=add(p,mul(o,R*r.in(.35,1.1)));k.tube('stub',wood,[from,lerp(from,to,.6),to],[R*.24,R*.18,R*.12],{sides:7,cap:false});k.lathe('stub',k.mat('#a88760','wood'),[to[0],to[1],to[2]],[[0,-.004],[R*.12,-.004],[0,R*.16]],{sides:6});}
    for(let i=0,m=Math.round(d.moss*L*3.5);i<m;i++){const s=r();if(noise(s*L*2.2+d.seed,5)<.45)continue;const t=r.in(-.2,.2),p=at(s,(t+1)%1),o=unit([0,Math.cos(t*TAU),Math.sin(t*TAU)]);leaf(k,'moss',moss[r()*2|0],add(p,mul(o,.012)),o,o,r.in(.05,.12),r.in(.04,.08),r);}
    const winter=d.season==='winter';if(winter){const sn=snowMat(k);for(let i=0,m=Math.round(L*22);i<m;i++){const s=r(),p=at(s,(r.in(-.1,.1)+1)%1);snowPad(k,sn,[p[0],p[1]+.008,p[2]],R*r.in(.25,.55),r);}}
    const g=(winter?['#7f784f','#978f5f']:['#60773a','#768c44']).map(c=>k.mat(c,'grass'));for(let i=0,m=Math.round(L*70);i<m;i++){const x=r.in(-L/2,L/2),z=line((x+L/2)/L)+(r.is(.5)?1:-1)*R*r.in(.75,1.05);tri(k,'grass',g[r()*2|0],[x-.012,0,z],[x+.012,0,z+.006],[x+r.in(-.07,.07),r.in(.07,.2),z+r.in(-.06,.06)],[0,1,.3]);}}});
})();
