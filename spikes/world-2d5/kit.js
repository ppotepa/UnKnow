'use strict';
// ---------------------------------------------------------------- solids: what every thing of the world is made of
// Metres. x goes east (right on the screen), y up, z south (toward who looks from the street). A thing is built round its
// own origin on the ground, with its front toward +z, and is whole from every side, so that any camera can look at it.
// Places on a surface (u, w) are in metres too, so a plank is as wide on a barrel as on a wall.

// The kinds of thing there are. Each: {label, group, range:{key:[label,default,min,max,step]}, choose:{key:[label,default,[values]]},
// make(k,d,rnd)}. The page makes its sliders from `range` and `choose`; `d` holds a value for each of them and `seed`.
const KINDS_OF={};
const kindOf=(name,def)=>{KINDS_OF[name]={range:{},choose:{},...def,name};};
const plainOf=name=>{const K=KINDS_OF[name],d={kind:name,seed:1};for(const k in K.range)d[k]=K.range[k][1];for(const k in K.choose)d[k]=K.choose[k][1];return d;};
// Draws by number: the same seed gives the same thing. rnd() 0..1, rnd.of(list), rnd.in(a,b), rnd.is(chance).
function drawing(seed){let i=0;const r=()=>hash(seed*17.31+(++i)*3.137);r.of=a=>a[Math.min(a.length-1,r()*a.length|0)];r.in=(a,b)=>a+(b-a)*r();r.is=p=>r()<p;return r;}

class Kit{
  constructor(){this.v=new Float32Array(8*4096);this.i=new Int32Array(3*8192);this.tm=new Uint16Array(8192);this.tp=new Uint16Array(8192);this.nv=0;this.nt=0;this.mats=[];this.parts=[];this.tags=[];this.tagOf=[];this.lamps=[];this.stack=[];this.M=null;this.O=[0,0,0];this.now='';}
  // ---- colours. kind: wood, stone, plaster, tile, thatch, leaf, bark, earth, grass, water, glass, metal, cloth, leather, paper, glow.
  // tex(u,w,hit) draws on it: hit.l is added to the light (-.3 .. .3), hit.m may name another material of this kit;
  // hit.px is how many metres a point of the picture covers there (leave out what is finer), hit.x hit.y hit.z the place in the world.
  // glow 0..1: shines by itself, by night (glow.always: by day too).
  mat(color,kind='wood',tex=null,more={}){this.mats.push({c:typeof color==='string'?rgb(color):color,kind,tex,weight:1,...more});return this.mats.length-1;}
  // ---- where: everything built inside `fn` is moved and turned (degrees) together.
  at(p,turn,fn){this.stack.push([this.M,this.O]);const T=Array.isArray(turn)?mm(ry(turn[1]*RAD),mm(rx(turn[0]*RAD),rz(turn[2]*RAD))):ry((turn||0)*RAD);this.O=this.M?add(app(this.M,p),this.O):add(p,this.O);this.M=this.M?mm(this.M,T):T;fn(this);[this.M,this.O]=this.stack.pop();return this;}
  // Everything built inside `fn` carries a tag, so that a view may leave it out: 'roof', 'front', 'upper', 'inside'.
  tag(name,fn){const was=this.now;this.now=name;fn(this);this.now=was;return this;}
  part(name){const key=name+'|'+this.now;let i=this.parts.indexOf(key);if(i<0){i=this.parts.push(key)-1;this.tagOf[i]=this.now;}return i;}
  put(p){return this.M?add(app(this.M,p),this.O):add(p,this.O);}
  // A light: colour [r,g,b] about 0..1.4, reach in metres. when: 'night' or 'always'.
  lamp(p,{color=[1.25,.82,.42],reach=6,strength=1,when='night'}={}){this.lamps.push({p:this.put(p),color,reach,strength,when});}
  room(n,t){while((this.nv+n)*8>this.v.length){const b=new Float32Array(this.v.length*2);b.set(this.v);this.v=b;}while((this.nt+t)*3>this.i.length){const b=new Int32Array(this.i.length*2);b.set(this.i);this.i=b;for(const k of['tm','tp']){const c=new Uint16Array(this[k].length*2);c.set(this[k]);this[k]=c;}}}
  vert(p,n,u,w){this.room(1,0);const q=this.put(p),m=this.M?app(this.M,n):n,o=this.nv*8,V=this.v;V[o]=q[0];V[o+1]=q[1];V[o+2]=q[2];V[o+3]=m[0];V[o+4]=m[1];V[o+5]=m[2];V[o+6]=u;V[o+7]=w;return this.nv++;}
  tri(a,b,c,mat,part){this.room(0,1);const t=this.nt++;this.i[t*3]=a;this.i[t*3+1]=b;this.i[t*3+2]=c;this.tm[t]=mat;this.tp[t]=part;}
  // ---- a flat piece with any number of corners, all in one plane, bulging outward; corners go round it. uv: [[u,w],...] in metres, else measured on it.
  face(name,mat,pts,uv){const p=this.part(name),n=unit(cross(sub(pts[1],pts[0]),sub(pts[pts.length-1],pts[0]))),e=unit(sub(pts[1],pts[0])),f=cross(n,e),s=this.nv;pts.forEach((q,i)=>{const d=sub(q,pts[0]);this.vert(q,n,uv?uv[i][0]:dot(d,e),uv?uv[i][1]:dot(d,f));});for(let i=2;i<pts.length;i++)this.tri(s,s+i-1,s+i,mat,p);}
  // ---- a block: middle of its foot at p, size [x,y,z]. taper: how much of the foot's width the top has. mats: {top,side,end} for other materials.
  // u runs along the longer side of each face, w across it, so that wood grain (lines along u) lies as in a real board.
  box(name,mat,p,[x,y,z],{turn=0,taper=1,mats={},shift=0}={}){const build=()=>{const a=x/2,c=z/2,t=typeof taper==='number'?[taper,taper]:taper,q=[[-a,0,c],[a,0,c],[a,0,-c],[-a,0,-c],[-a*t[0],y,c*t[1]],[a*t[0],y,c*t[1]],[a*t[0],y,-c*t[1]],[-a*t[0],y,-c*t[1]]];
      for(const [i,j,k,l,what] of[[0,1,5,4,'side'],[1,2,6,5,'end'],[2,3,7,6,'side'],[3,0,4,7,'end'],[4,5,6,7,'top'],[3,2,1,0,'foot']]){const P=[q[i],q[j],q[k],q[l]],U=len(sub(P[1],P[0])),H=len(sub(P[3],P[0]));this.face(name,mats[what]??mat,P,U>=H?[[shift,0],[shift+U,0],[shift+U,H],[shift,H]]:[[shift,0],[shift,U],[shift+H,U],[shift+H,0]]);}};
    if(p.some(Boolean)||turn)this.at(p,turn,build);else build();}
  // ---- a beam from a to b, w wide and h high across; up says which way its height goes.
  beam(name,mat,a,b,w,h=w,{up=[0,1,0],over=0,shift=0,mats={}}={}){let t=unit(sub(b,a));const A=sub(a,mul(t,over)),L=len(sub(b,a))+2*over;let s=cross(t,up);if(len(s)<1e-3)s=cross(t,[1,0,0]);s=unit(s);const n=cross(s,t),at=(l,i,j)=>add(A,add(mul(t,l),add(mul(s,i*w/2),mul(n,j*h/2))));
    for(const [i,j,k,l,W] of[[-1,1,1,1,w],[1,1,1,-1,h],[1,-1,-1,-1,w],[-1,-1,-1,1,h]])this.face(name,mat,[at(0,i,j),at(0,k,l),at(L,k,l),at(L,i,j)],[[shift,0],[shift,W],[shift+L,W],[shift+L,0]]);
    this.face(name,mats.end??mat,[at(0,-1,-1),at(0,1,-1),at(0,1,1),at(0,-1,1)]);this.face(name,mats.end??mat,[at(L,-1,1),at(L,1,1),at(L,1,-1),at(L,-1,-1)]);}
  // ---- a curved sheet: fn(s,t) -> point, s and t 0..1; rows along s, cols along t. uv(s,t) -> [u,w] in metres, else measured roughly.
  sheet(name,mat,rows,cols,fn,{uv=null,closed=false,out=null}={}){const p=this.part(name),P=[];for(let r=0;r<=rows;r++)for(let c=0;c<=cols;c++)P.push(fn(r/rows,c/cols));const g=(r,c)=>P[r*(cols+1)+c],s=this.nv,lu=[0],lw=[0];
    if(!uv){for(let r=1;r<=rows;r++)lu.push(lu[r-1]+len(sub(g(r,0),g(r-1,0))));const m=rows>>1;for(let c=1;c<=cols;c++)lw.push(lw[c-1]+len(sub(g(m,c),g(m,c-1))));}
    const N=[];let sign=0,mid=[0,0,0];for(const q of P)mid=add(mid,mul(q,1/P.length));
    for(let r=0;r<=rows;r++)for(let c=0;c<=cols;c++){const c0=c?c-1:closed?cols-1:0,c1=c<cols?c+1:closed?1:cols,a=sub(g(r,c1),g(r,c0)),b=sub(g(Math.min(rows,r+1),c),g(Math.max(0,r-1),c));let n=cross(a,b);n=len(n)<1e-9?[0,0,0]:unit(n);N.push(n);sign+=dot(n,out||sub(g(r,c),mid));}
    // at a pole the slope is that of the next row
    for(const [r,q] of[[0,1],[rows,rows-1]])for(let c=0;c<=cols;c++){const i=r*(cols+1)+c;if(len(N[i])<.5)N[i]=len(N[q*(cols+1)+c])<.5?[0,1,0]:N[q*(cols+1)+c];}
    for(let r=0;r<=rows;r++)for(let c=0;c<=cols;c++){const [u,w]=uv?uv(r/rows,c/cols):[lu[r],lw[c]];this.vert(g(r,c),sign<0?mul(N[r*(cols+1)+c],-1):N[r*(cols+1)+c],u,w);}
    for(let r=0;r<rows;r++)for(let c=0;c<cols;c++){const a=s+r*(cols+1)+c;this.tri(a,a+1,a+cols+1,mat,p);this.tri(a+1,a+cols+2,a+cols+1,mat,p);}}
  // ---- turned on a lathe round a standing axis at p: profile [[radius,height],...] from the foot up. w goes up, u round it. A corner given twice stays sharp.
  lathe(name,mat,p,profile,{sides=14,from=0,to=360}={}){const f=(i,t)=>{const [r,y]=profile[i],a=(from+(to-from)*t)*RAD;return [p[0]+Math.sin(a)*r,p[1]+y,p[2]+Math.cos(a)*r];},part=this.part(name),big=Math.max(...profile.map(q=>q[0]));let h=0;
    for(let i=0;i+1<profile.length;i++){const [r0,y0]=profile[i],[r1,y1]=profile[i+1],l=Math.hypot(r1-r0,y1-y0);if(l<1e-6)continue;const slope=k=>{const at=(a,b)=>{const [ra,ya]=profile[a],[rb,yb]=profile[b],m=Math.hypot(rb-ra,yb-ya);return m<1e-6?null:[(yb-ya)/m,(ra-rb)/m];};const here=at(i,i+1),q=k?(i+2<profile.length?at(i+1,i+2):null):(i?at(i-1,i):null);if(!q||q[0]*here[0]+q[1]*here[1]<.5)return here;const m=Math.hypot(q[0]+here[0],q[1]+here[1]);return [(q[0]+here[0])/m,(q[1]+here[1])/m];};
      const n0=slope(0),n1=slope(1),s=this.nv;for(let c=0;c<=sides;c++){const a=(from+(to-from)*c/sides)*RAD,x=Math.sin(a),z=Math.cos(a),u=a*big;this.vert(f(i,c/sides),[x*n0[0],n0[1],z*n0[0]],u,h);this.vert(f(i+1,c/sides),[x*n1[0],n1[1],z*n1[0]],u,h+l);}
      for(let c=0;c<sides;c++){const a=s+c*2;this.tri(a,a+2,a+1,mat,part);this.tri(a+2,a+3,a+1,mat,part);}h+=l;}}
  // ---- a round rod, branch, rope or pipe along points; r a number or a list, one for each point. u goes along it, w round it.
  tube(name,mat,pts,r,{sides=8,cap=true}={}){const n=pts.length,R=i=>Array.isArray(r)?r[i]:r,part=this.part(name),s=this.nv;let side=null,l=0;const ring=[];
    for(let i=0;i<n;i++){const t=unit(sub(pts[Math.min(n-1,i+1)],pts[Math.max(0,i-1)]));let a=side?sub(side,mul(t,dot(side,t))):cross(t,Math.abs(t[1])>.9?[1,0,0]:[0,1,0]);a=unit(a);side=a;const b=cross(t,a);if(i)l+=len(sub(pts[i],pts[i-1]));ring.push([t,l]);
      for(let c=0;c<=sides;c++){const g=c/sides*TAU,d=add(mul(a,Math.cos(g)),mul(b,Math.sin(g)));this.vert(add(pts[i],mul(d,R(i))),d,l,c/sides*TAU*R(i));}}
    for(let i=0;i+1<n;i++)for(let c=0;c<sides;c++){const a=s+i*(sides+1)+c;this.tri(a,a+1,a+sides+1,mat,part);this.tri(a+1,a+sides+2,a+sides+1,mat,part);}
    if(cap)for(const [i,k] of[[0,-1],[n-1,1]]){const t=mul(ring[i][0],k),m=this.vert(pts[i],t,0,0),q=this.nv;for(let c=0;c<=sides;c++){const o=(s+i*(sides+1)+c)*8,V=this.v,p=[V[o],V[o+1],V[o+2]];this.vert([0,0,0],t,Math.cos(c/sides*TAU)*R(i),Math.sin(c/sides*TAU)*R(i));const z=(this.nv-1)*8;this.v[z]=p[0];this.v[z+1]=p[1];this.v[z+2]=p[2];}for(let c=0;c<sides;c++)this.tri(m,q+c,q+c+1,mat,part);}}
  // ---- a round lump: middle at p, half sizes [x,y,z]. bump(direction) -> what its radius is multiplied by. For crowns of trees, stones, sacks, loaves.
  ball(name,mat,p,r,{rows=8,sides=12,bump=null,from=0,to=1}={}){const R=typeof r==='number'?[r,r,r]:r;this.sheet(name,mat,rows,sides,(s,t)=>{const a=(from+(to-from)*s)*Math.PI,b=t*TAU,d=[Math.sin(a)*Math.sin(b),Math.cos(a),Math.sin(a)*Math.cos(b)],k=bump?bump(d):1;return [p[0]+d[0]*R[0]*k,p[1]+d[1]*R[1]*k,p[2]+d[2]*R[2]*k];},{closed:true,uv:(s,t)=>[t*TAU*R[0],s*Math.PI*R[1]]});}
  // ---- a wall in the plane z = 0 of the place where it is built, from x0 to x1 and y0 to y1, `thick` deep behind it, with holes [{x0,x1,y0,y1}]. mats: {back,edge,end}.
  wall(name,mat,x0,x1,y0,y1,thick,holes=[],{mats={},top=null}={}){const xs=[...new Set([x0,x1,...holes.flatMap(h=>[h.x0,h.x1])])].filter(x=>x>=x0&&x<=x1).sort((a,b)=>a-b),ys=[...new Set([y0,y1,...holes.flatMap(h=>[h.y0,h.y1])])].filter(y=>y>=y0&&y<=y1).sort((a,b)=>a-b),B=mats.back??mat,E=mats.edge??mat,open=(x,y)=>holes.some(h=>x>h.x0&&x<h.x1&&y>h.y0&&y<h.y1);
    // one strip from the foot to the top wherever nothing is cut out of it
    for(let i=0;i+1<xs.length;i++){const a=xs[i],b=xs[i+1];let from=null;for(let j=0;j<ys.length;j++){const cut=j+1>=ys.length||open((a+b)/2,(ys[j]+ys[j+1])/2);if(!cut&&from===null)from=ys[j];if(cut&&from!==null){const c=from,d=ys[j];this.face(name,mat,[[a,c,0],[b,c,0],[b,d,0],[a,d,0]],[[a,c],[b,c],[b,d],[a,d]]);this.face(name+' back',B,[[b,c,-thick],[a,c,-thick],[a,d,-thick],[b,d,-thick]],[[b,c],[a,c],[a,d],[b,d]]);from=null;}}}
    for(const h of holes){const {x0:a,x1:b,y0:c,y1:d}=h,t=-thick;this.face(name+' edge',E,[[a,c,0],[a,d,0],[a,d,t],[a,c,t]]);this.face(name+' edge',E,[[b,d,0],[b,c,0],[b,c,t],[b,d,t]]);this.face(name+' edge',E,[[a,d,0],[b,d,0],[b,d,t],[a,d,t]]);if(c>y0+1e-3)this.face(name+' edge',E,[[b,c,0],[a,c,0],[a,c,t],[b,c,t]]);}
    this.face(name+' end',mats.end??mat,[[x0,y0,-thick],[x0,y0,0],[x0,y1,0],[x0,y1,-thick]]);this.face(name+' end',mats.end??mat,[[x1,y0,0],[x1,y0,-thick],[x1,y1,-thick],[x1,y1,0]]);this.face(name+' top',mats.edge??mat,[[x0,y1,0],[x1,y1,0],[x1,y1,-thick],[x0,y1,-thick]]);}
}
// ---------------------------------------------------------------- what is drawn on a surface; all measures in metres
// Fades a detail of the size `s` out as it becomes smaller than the points of the picture.
const seenAt=(s,px)=>clamp((s/px-1.2)/1.6,0,1);
const TEX={
  // grain along u, boards of the width `board` side by side along w (0: one piece), a dark gap between them, ends every `long` metres
  wood:({board=0,long=0,grain=1,gap=.012,uneven=.1,seed=0}={})=>(u,w,q)=>{const n=board?Math.floor(w/board):0,s=n*7.3+seed*13.7;let l=0;if(board){const f=w-n*board,e=Math.min(f,board-f);l+=(hash(s+.5)-.5)*uneven*2;if(e<Math.max(gap,q.px*.5))l-=.3*Math.min(1,gap/q.px*1.4);if(long){const at=u/long+hash(s+3.1),k=Math.floor(at),d=Math.abs(at-k-.5)*long;l+=(hash(s+k*5.7)-.5)*uneven;if(d>long/2-Math.max(gap,q.px*.5))l-=.25*Math.min(1,gap/q.px*1.4);}}
    q.l+=l+grain*((noise(u*1.7+s,w*22+s)-.5)*.16*seenAt(.06,q.px)+(noise(u*.6+s*2,w*5+s)-.5)*.1);},
  // courses of stone or brick: `long` by `high`, joints `gap` wide; ragged makes them unlike
  stone:({long=.42,high=.22,gap=.02,ragged=.35,uneven=.16,joint=null,seed=0}={})=>(u,w,q)=>{const y=w/high+(noise(u*.9+seed,w*.7)-.5)*ragged*.6,r=Math.floor(y),x=u/long+(r&1)*.5+(hash(r*3.7+seed)-.5)*ragged,c=Math.floor(x+(noise(r*5.1+seed,w)-.5)*ragged*.2),fx=x-c,fy=y-r,k=hash(c*12.9+r*78.2+seed),e=Math.min(Math.min(fx,1-fx)*long,Math.min(fy,1-fy)*high);
    if(e<Math.max(gap*(.7+.6*k),q.px*.45)){q.l-=.24*Math.min(1,gap/q.px*1.5);if(joint!==null&&gap>q.px*.6)q.m=joint;}else q.l+=(k-.5)*uneven*2+(noise(u*9+seed,w*9)-.5)*.12*seenAt(.1,q.px)+(fy>.72?.05:fy<.2?-.05:0);},
  plaster:({stains=1,seed=0}={})=>(u,w,q)=>{q.l+=(noise(u*.8+seed,w*.8)-.5)*.14*stains+(noise(u*5+seed,w*5)-.5)*.07*seenAt(.15,q.px)-.1*stains*step(.5,0,w)*noise(u*2+seed,3);},
  // rows of tiles or shingles laid over one another: w goes up the roof
  tiles:({wide=.24,high=.3,uneven=.16,round=true,seed=0}={})=>(u,w,q)=>{const r=Math.floor(w/high),x=u/wide+(r&1)*.5,c=Math.floor(x),fx=x-c-.5,fy=w/high-r,k=hash(c*9.7+r*31.3+seed),low=round?fy-.34*(1-Math.sqrt(Math.max(0,1-4*fx*fx))):fy-.06*k;const f=seenAt(high*.5,q.px);
    q.l+=(k-.5)*uneven*2*f+(low<.1?-.26*f:low<.24?.08*f:0)-(Math.abs(fx)>.5-Math.max(.05,q.px/wide*.4)?.16*f:0)+(noise(u*.5+seed,w*.5)-.5)*.14;},
  thatch:({rows=.55,seed=0}={})=>(u,w,q)=>{const y=w/rows+(noise(u*1.5+seed,1)-.5)*.35,f=y-Math.floor(y);q.l+=(noise(u*26+seed,w*2.2)-.5)*.34*seenAt(.05,q.px)+(noise(u*5+seed,w*.9)-.5)*.16-(f<.14?.18:0)+(f>.7?.04:0);},
  cloth:({stripe=0,to=null,seed=0}={})=>(u,w,q)=>{if(stripe&&to!==null&&Math.floor(u/stripe)&1)q.m=to;q.l+=(noise(u*3+seed,w*3)-.5)*.1;},
  rough:({size=.2,much=.14,seed=0}={})=>(u,w,q)=>{q.l+=(noise(u/size+seed,w/size)-.5)*much*2*seenAt(size*.6,q.px)+(noise(u/size/5+seed,w/size/5)-.5)*much;}};
// Two textures one over the other.
const both=(...t)=>(u,w,q)=>{for(const f of t)f(u,w,q);};
