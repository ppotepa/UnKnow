'use strict';(()=>{
// ---------------------------------------------------------------- roofs and chimneys: a slope is a solid slab with its covering laid on it
// A slope is given by at(u,a): the point of its underside, u along the ridge, a metres down from the ridge; n is its outward normal.
const tint=(c,k)=>rgb(c).map(x=>clamp(x*k,0,255));
// each covering comes in several colours, far enough apart that two houses of one street are not twins
const COVERS={tiles:{t:.09,high:.28,wide:.24,gap:.01,round:.07,lift:.032,even:.3,colors:['#a3563d','#86493a','#a96e45','#6f463d','#9a4438','#8a6a52']},
  shingles:{t:.08,high:.27,wide:.2,gap:.016,round:0,lift:.05,even:0,colors:['#8a7458','#6f665a','#7c5d43','#96876c','#5f5348']},
  slate:{t:.08,high:.26,wide:.28,gap:.014,round:.025,lift:.046,even:0,colors:['#636973','#55505c','#586665','#747073']},
  thatch:{t:.3,colors:['#a8946a','#9c8c68','#b09a68','#948665']}};
// Straw: stalks in bundles running down the slope (u runs along the ridge). The drawing keeps few tones, so a stalk
// that must be seen is one of another colour: `dark` and `light` are materials.
const straw=(dark,light,much=1)=>(u,w,q)=>{const x=u/.07+(noise(u*3,w*1.3)-.5)*1.8,c=Math.floor(x),y=w/.42+hash(c*3.7)*5,n=hash(c*7.13+Math.floor(y)*3.31);
  if(seenAt(.07,q.px)>.4){if(n<.2*much&&x-c<.7)q.m=dark;else if(n>1-.13*much&&x-c<.6)q.m=light;}q.l+=(n-.5)*.3+(noise(u*4,w*.7)-.5)*.14;};
function coverMats(k,kind,d,rnd){const C=COVERS[kind],base=rgb(C.colors[rnd()*C.colors.length|0]),grey=(d.age??35)/100*(kind==='thatch'?.3:.3),old=c=>c.map((x,i)=>mix(x,[126,118,104][i],grey)),
    by=(f,warm=0)=>base.map((x,i)=>clamp(x*f+[warm,0,-warm][i],0,255)),tex=kind==='thatch'?null:both(TEX.rough({size:.09,much:.12}),TEX.rough({size:.9,much:.08})),stuff=kind==='thatch'?'thatch':'tile',
    shades=(kind==='thatch'?[base,base,base]:[base,by(.86,-3),by(1.13,4)]).map(c=>c.map((x,i)=>mix(x,base[i],C.even||0)));
  const M={C,kind,season:d.season||'summer',shade:shades.map(c=>k.mat(old(c),stuff,tex)),
    soft:k.mat(old(by(.88)),stuff,tex),deep:k.mat(old(by(.58)),stuff,tex),new:k.mat(by(1.07,3),stuff,tex),
    moss:k.mat(old(base).map((x,i)=>mix(x,[102,108,70][i],.6)),stuff,both(TEX.rough({size:.05,much:.2}),TEX.rough({size:.3,much:.12}))),
    under:k.mat('#6a5138','wood',TEX.wood({board:.2})),board:k.mat('#5c4430','wood',TEX.wood()),
    ridge:k.mat(kind==='slate'?'#666a70':kind==='shingles'?'#66523d':kind==='thatch'?old(by(.9,4)):by(.84),kind==='slate'?'metal':stuff==='thatch'?'thatch':kind==='tiles'?'tile':'wood',TEX.rough({size:.1,much:.12})),
    snow:k.mat('#c0c5ca','stone'),ice:k.mat('#b7cbd9','stone'),
    leaves:['#b0793a','#95532f','#b59a45'].map(c=>k.mat(c,'leaf'))};
  const grain=k.mat('#b9bec5','stone');k.mats[M.snow].tex=(u,w,q)=>{if(noise(u*.8,w*.8)+(noise(u*19,w*19)-.5)*.35>.62)q.m=grain;};
  if(kind==='thatch'){const dk=k.mat(old(by(.8,-2)),'thatch'),lt=k.mat(old(by(1.13,3)),'thatch'),low=k.mat(old(by(.62)),'thatch');
    for(const i of M.shade)k.mats[i].tex=straw(dk,lt);k.mats[M.soft].tex=straw(low,M.shade[0],2);k.mats[M.deep].tex=straw(low,dk,1.6);k.mats[M.new].tex=straw(M.shade[0],lt,1.5);k.mats[M.ridge].tex=straw(dk,M.shade[0],1.5);}
  return M;}
// Snow lies where it has not slid: how far down the slope it reaches at u. avoid: nothing slides over the door.
function snowEdge(u0,u1,L,rnd,avoid){const s=rnd()*40,slides=Array.from({length:1+(rnd()<.5)},()=>[mix(u0,u1,.12+rnd()*.76),rnd.in(.75,1.3),L*rnd.in(.74,.84)]).filter(([c,w])=>avoid===undefined||Math.abs(c-avoid)>w+.9);
  return u=>{let e=L-.05-noise(u*2.3+s,1.5)*.16-noise(u*6+s,4)*.05;
    // a slid place has a broad floor, rounded corners and a broken rim
    for(const [c,w,to] of slides){const x=(u-c)/w+(noise(u*4+s,7)-.5)*.45;if(Math.abs(x)<1)e-=Math.max(0,e-to-(noise(u*3.5+s,9)-.5)*.55)*(1-x*x*x*x);}return e;};}
// A blanket of snow with gentle waves, a fold along the ridge and a lip that droops over its lower edge. base: how high the covering under it stands.
function blanket(k,S,P,edge,base){const {u0,u1,mats:M}=S,cols=Math.max(5,Math.ceil((u1-u0)/.22)),R=7,s=S.rnd()*30,
    deep=(u,a)=>.095+(noise(u*.9+s,a*1.3)-.5)*.06+.04*(1-step(.05,.45,a)),
    // rows: down the slope, then round the lip and back under it
    pt=(n,c)=>{const u=mix(u0+.012,u1-.012,c),e=edge(u),ends=.5+.5*step(0,.25,Math.min(u-u0,u1-u));if(n<=R){const a=n/R*e;return P(u,a,base+deep(u,a)*ends);}const th=deep(u,e)*ends;
      return n===R+1?P(u,e+.055,base+th*.72):n===R+2?P(u,e+.075,base+th*.2-.012):P(u,e+.012,base-.02);};
  k.sheet('snow',M.snow,R+3,cols,(t,c)=>pt(Math.round(t*(R+3)),c),{out:S.n,uv:(t,c)=>[mix(u0,u1,c),t*S.L]});
  for(const c of[0,1])for(let n=0;n<R+2;n++){const u=mix(u0+.012,u1-.012,c),e=edge(u),under=m=>P(u,Math.min(e+.012,e*m/R),base-.02);k.face('snow end',M.snow,[under(n),pt(n,c),pt(n+1,c),under(n+1)]);}}
function icicles(k,S,P,a,lift){const {u0,u1,mats:M,rnd}=S,s=rnd()*50;for(let u=u0+.08;u<u1-.08;u+=.075+rnd()*.05){const clump=noise(u*1.4+s,2.5);if(clump<.59)continue;const top=P(u,a,lift),long=(clump-.5)*1.15*(.35+rnd()*.65);k.tube('icicle',M.ice,[top,[top[0],top[1]-long,top[2]]],[.02,.002],{sides:4,cap:false});}}
// Fallen leaves, lying in little drifts.
function litter(k,S,P,lift){const {u0,u1,L,mats:M,rnd}=S;for(let i=0,m=Math.round((u1-u0)*L*.34);i<m;i++){const u=rnd.in(u0+.2,u1-.3),a=L*(1-rnd()*rnd()*.9)-.15,mat=M.leaves[rnd()*3|0];
    for(let q=0;q<3;q++){const x=u+rnd.in(-.18,.18),y=a+rnd.in(-.14,.14),g=rnd()*TAU,r=.05+rnd()*.035,c=Math.cos(g)*r,d=Math.sin(g)*r;k.face('fallen leaf',mat,[P(x+c,y+d,lift+.012),P(x-d*.6,y+c*.6,lift),P(x-c,y-d,lift+.006),P(x+d*.6,y-c*.6,lift)]);}}}
// ---------------------------------------------------------------- one slope
// S: {at, n, u0, u1, L, mats, rnd, moss 0..1 (how much), worn 0..1, fine (false for small roofs)}
function slope(k,S){const {at,n,u0,u1,L,mats:M,rnd}=S,big=clamp(Math.sqrt(L*(u1-u0)/30),1,2.3),C={...M.C,high:M.C.high*big,wide:M.C.wide*big},t=S.t??C.t,P=(u,a,lift)=>add(at(u,a),mul(n,lift)),cols=Math.max(2,Math.ceil((u1-u0)/.8));
  const lu=c=>mix(u0,u1,c),winter=M.season==='winter',autumn=M.season==='autumn',edge=winter?snowEdge(u0,u1,L,rnd,S.avoid):null;
  k.sheet('roof under',M.under,3,cols,(s,c)=>P(lu(c),s*L,0),{uv:(s,c)=>[s*L,lu(c)],out:mul(n,-1)});
  if(M.kind==='thatch'){const top=thatch(k,S,P,t);if(winter){blanket(k,S,top,edge,t+.05);icicles(k,S,P,L+t*.35,.02);}if(autumn)litter(k,S,top,t+.09);return;}
  k.sheet('roof bed',M.shade[1],3,cols,(s,c)=>P(lu(c),s*L,t),{uv:(s,c)=>[lu(c),L-s*L],out:n});
  // the edges of the slab: the eave board and the two verges
  for(let c=0;c<cols;c++){const a=lu(c/cols),b=lu((c+1)/cols);k.face('eave',M.board,[P(a,L,0),P(b,L,0),P(b,L,t),P(a,L,t)]);k.face('eave',M.board,[P(b,0,0),P(a,0,0),P(a,0,t),P(b,0,t)]);}
  for(const u of[u0,u1])for(let i=0;i<3;i++)k.face('verge',M.board,[P(u,L*i/3,0),P(u,L*(i+1)/3,0),P(u,L*(i+1)/3,t),P(u,L*i/3,t)]);
  const rows=Math.max(2,Math.round(L/C.high)),h=L/rows,worn=S.worn||0,patch=[rnd.in(u0,u1),rnd.in(.2,.9)*L],spot=rnd()*60;
  if(winter){blanket(k,S,P,edge,t+C.lift+.004);icicles(k,S,P,L+.03,t*.3);}if(autumn)litter(k,S,P,t+C.lift+.012);
  for(let r=0;r<rows;r++){const a0=r?r*h-.04:0,shift=(r&1)*C.wide*.5+(rnd()-.5)*C.wide*.3;
    for(let x=u0-shift;x<u1;x+=C.wide){const b=Math.max(u0,x)+C.gap/2,e=Math.min(u1,x+C.wide)-C.gap/2;if(e-b<.05)continue;
      if(winter&&(r+1)*h<edge((b+e)/2)-.45)continue; // hidden under the snow
      const j=(rnd()-.45)*(.02+.06*worn+(C.even?0:.04)),a1=(r+1)*h+(r===rows-1?.05:0)+j,low=t+C.lift+rnd()*(.008+.022*worn),up=t+.008,mid=(b+e)/2;
      // moss lies in patches, thicker toward the eaves; new pieces where someone has mended
      const damp=noise(mid*1.1+spot,a1*1.3+spot)*.6+noise(mid*4,a1*4+spot)*.22+a1/L*.35,mossy=damp>1.12-(S.moss||0)*.55&&rnd()<.7,mended=worn>.3&&Math.hypot(mid-patch[0],a1-patch[1])<.45*worn+rnd()*.2;
      const m=mossy?M.moss:mended?M.new:M.shade[Math.min(2,Math.max(0,((noise(mid*.8,a1*.9)-.5)*2.4+rnd()*1.1+.95)|0))],name=r&1?'course b':'course a';
      const q=[P(b,a0,up),P(e,a0,up),P(e,a1,low)];if(C.round)q.push(P(mid,a1+C.round*(.8+rnd()*.4),low));q.push(P(b,a1,low));
      const uv=C.round?[[b,L-a0],[e,L-a0],[e,L-a1],[mid,L-a1-C.round],[b,L-a1]]:[[b,L-a0],[e,L-a0],[e,L-a1],[b,L-a1]];k.face(name,m,q,uv);
      const under=t-.004;if(C.round){const c=a1+C.round;k.face(name,m,[P(b,a1,under),P(b,a1,low),P(mid,c,low),P(e,a1,low),P(e,a1,under)]);}
      else k.face(name,m,[P(b,a1,low),P(e,a1,low),P(e,a1,under),P(b,a1,under)]);}}}
// Straw: one thick coat in two or three low steps, rounded over the eave. Gives back the point of its surface.
function thatch(k,S,P,t){const {u0,u1,L,mats:M,rnd}=S,cols=Math.max(6,Math.ceil((u1-u0)/.34)),seed=rnd()*40,layers=L>3.4?3:2,H=L/layers,coat=M.shade[0],
    ends=u=>.72+.28*step(0,.3,Math.min(u-u0,u1-u)),wavy=(u,i)=>i<layers?(noise(u*1.4+seed+i*7,i*3.1)-.5)*.2+(noise(u*7+seed,i*5.3)-.5)*.05:0,
    at=(u,a,lift)=>{const lump=(noise(u*2.1+seed,a*1.6)-.5)*.055;return P(u,a,lift<.01?lift:lift*ends(u)+lump*Math.min(1,lift/t));},
    // the height of the coat at a place: each step rises a little toward its lower edge
    high=(u,a)=>{let i=0;while(i<layers-1&&a>(i+1)*H+wavy(u,i+1))i++;const a0=i*H+wavy(u,i),a1=(i+1)*H+wavy(u,i+1);return t+clamp((a-a0)/(a1-a0),0,1)*.13-.04;},
    band=(name,mat,from,to,lift,rows)=>k.sheet(name,mat,rows,cols,(s,c)=>{const u=mix(u0,u1,c),a=mix(from(u),to(u),s);return at(u,a,lift(u,a,s));},{uv:(s,c)=>{const u=mix(u0,u1,c);return [u,L-mix(from(u),to(u),s)];},out:S.n}),
    tips=(edge,lift,drop,deep,mat,gap)=>{for(let u=u0+.03;u<u1-.08;u+=gap*(.8+rnd()*.6)){const a=edge(u)-.04,w=.035+rnd()*.045,d=drop+rnd()*deep;k.face('straw tip',mat,[at(u,a,lift),at(u+w,a,lift),P(u+w*(.2+rnd()*.6),a+d,lift*ends(u)-.04-rnd()*.03)]);}};
  for(let i=0;i<layers;i++){const last=i===layers-1,a0=u=>i*H+wavy(u,i),a1=u=>(i+1)*H+wavy(u,i+1),rise=(from)=>(u,a)=>t-.04+.13*clamp((a-a0(u))/(a1(u)-a0(u)),0,1);
    let from=a0;if(i){const b1=u=>a0(u)+.11,b2=u=>a0(u)+.25;band('straw',M.deep,u=>a0(u)-.03,b1,rise(),1);band('straw',M.soft,b1,b2,rise(),1);from=b2;}
    band('straw',coat,from,a1,rise(),4);
    if(!last){band('straw',coat,a1,a1,(u,a,s)=>mix(t+.09,t-.05,s),1);tips(a1,t+.085,.05,.09,M.soft,.075);}}
  // the eave: the coat rolls round to its underside
  const roll=(s,c)=>{const u=mix(u0,u1,c),g=s*Math.PI,a=L+wavy(u,layers);return at(u,a+Math.sin(g)*t*.5,t/2+.028+Math.cos(g)*(t/2+.028));};
  k.sheet('straw',coat,6,cols,roll,{uv:(s,c)=>[mix(u0,u1,c),-s*.4],out:S.n});
  for(const c of[0,1]){const u=mix(u0,u1,c);for(let q=0;q<12;q++){const a=L*q/12,b=L*(q+1)/12;k.face('straw end',M.soft,[P(u,a,0),at(u,a,high(u,a)),at(u,b,high(u,b)),P(u,b,0)]);}for(let q=0;q<6;q++)k.face('straw end',M.soft,[P(u,L,t/2),roll(q/6,c),roll((q+1)/6,c)]);}
  const lower=u=>L+t*.3;tips(lower,.13,.06,.16,coat,.07);tips(lower,.04,.03,.11,M.soft,.08);
  // mended places of new straw, and moss on the damp side
  const patch=(mat,u,a,ru,ra,lift)=>k.sheet('straw patch',mat,2,11,(s,c)=>{const g=c*TAU,co=Math.cos(g),si=Math.sin(g),sq=1/Math.pow(Math.pow(Math.abs(co),3)+Math.pow(Math.abs(si),3),1/3),r=s*sq*(.82+.36*noise(co*4+u,si*4+a)),x=u+co*r*ru,y=clamp(a+si*r*ra,.05,L-.05);return at(x,y,high(x,y)+lift);},{closed:true,out:S.n,uv:(s,c)=>[u+Math.cos(c*TAU)*s*ru,L-a-Math.sin(c*TAU)*s*ra]});
  if(S.worn>.15){ // a new bundle let in: squarish, ragged along its foot
    const u=rnd.in(u0+.7,u1-.7),a=rnd.in(.3,.7)*L,w=rnd.in(.55,1),h=rnd.in(.35,.6),place=(s,c)=>[u+(c-.5)*w+(noise(s*5+u,c*3)-.5)*.08,clamp(a+(s-.5)*h+(noise(c*11+u,s*2)-.5)*(s>.9?.22:.07),.05,L-.05)];
    k.sheet('straw patch',M.new,3,9,(s,c)=>{const [x,y]=place(s,c);return at(x,y,high(x,y)+.022);},{out:S.n,uv:(s,c)=>{const [x,y]=place(s,c);return [x,L-y];}});}
  for(let i=0,m=Math.round((u1-u0)*(S.moss||0)*.8);i<m;i++)patch(M.moss,rnd.in(u0+.5,u1-.5),rnd.in(.5,.9)*L,rnd.in(.12,.34),rnd.in(.08,.2),.018+i*.001);
  return (u,a,lift)=>lift<t?P(u,a,lift):at(u,a,high(u,a)+lift-t);}
// ---------------------------------------------------------------- the whole roof of a house
function shape(P){const n=P.storeys.length,o=P.out*(n-1),x=P.roof.ridge==='x',H=(x?P.d:P.w)/2+o,A=(x?P.w:P.d)/2+o,tan=Math.tan(P.roof.pitch*RAD),foot=P.roof.foot,e=P.roof.eaves;
  return {o,H,A,tan,foot,e,ridgeY:foot+tan*H,turn:x?0:90,local:(px,pz)=>x?[px,pz]:[-pz,px]};}
// Builds the two slopes, the ridge and the timber under the edges; gives back the height of the outer surface at (u,v) of the roof.
function roofBuild(k,d,P,rnd){const R=shape(P),M=coverMats(k,d.roof,d,rnd),C=M.C,{H,A,tan,foot,e}=R,cos=1/Math.hypot(1,tan),sin=tan*cos,thatched=d.roof==='thatch',
    ve=thatched?e*.55:e*.7,ee=thatched?e*.85:e,u0=-A-ve,u1=A+ve,Lw=H/cos,L=(H+ee)/cos,sag=P.wear*(.07+.1*(1-P.rich))*(thatched?1.3:1),lean=(rnd()-.5)*.05*P.wear;
  // the ridge sags in the middle with age; the eaves a little
  const dip=(u,a)=>sag*Math.sin(Math.PI*clamp((u-u0)/(u1-u0),0,1))*(1-.75*a/L)+lean*(u/A)*(1-a/L);
  const atOf=s=>(u,a)=>[u,foot+tan*H-a*sin-dip(u,a),s*a*cos];
  const moss=d.age/100*(1-.4*P.rich);
  for(const s of[1,-1]){const n=[0,cos,s*sin];slope(k,{at:atOf(s),n,u0,u1,L,mats:M,rnd,avoid:s>0&&P.roof.ridge==='x'?P.door.x:undefined,moss:s<0?moss*1.15:moss*.5,worn:P.wear*(1.2-P.rich*.5)});
    // rafter ends under the eave, purlin ends under the verges
    const at=atOf(s),under=(u,a,l)=>add(at(u,a),mul(n,l));
    for(let u=-A+.12,step2=(2*A-.24)/Math.max(2,Math.round(2*A/.7)),i=0;u<=A-.1;u+=step2,i++){const x=u+(rnd()-.5)*.05,end=L-.06-(thatched?.08:0)+(rnd()-.5)*.04;k.beam('rafter',M.board,under(x,Lw-.25,-.05),under(x,end,-.05),.09,.11,{up:n});}
    for(const side of[-1,1])for(const a of[Lw-.16,Lw*.5]){k.beam('purlin',M.board,under(side*(A-.1),a,-.07),under(side*(A+ve-.06),a,-.07),.13,.13,{up:n});}
    if(!thatched)for(const u of[u0-.015,u1+.015]){const b=(rnd()-.5)*.03;k.beam('verge board',M.board,under(u,0,C.t*.35),under(u,L*.5,C.t*.35+b),.05,.19,{up:n});k.beam('verge board',M.board,under(u,L*.5,C.t*.35+b),under(u,L+.05,C.t*.35),.05,.19,{up:n});}}
  const t=C.t,topY=u=>foot+tan*H-dip(u,0)+t/cos;
  for(const side of[-1,1])k.beam('ridge beam',M.board,[side*(A-.1),foot+tan*H-.12-dip(side*A,0),0],[side*(A+ve-.04),foot+tan*H-.12-dip(side*A,0),0],.14,.16);
  if(thatched){const pts=[],r=[];for(let i=0;i<=16;i++){const u=mix(u0+.02,u1-.02,i/16);pts.push([u,topY(u)-.1+(rnd()-.5)*.04,0]);r.push(i&&i<16?.19+rnd()*.018:.13);}k.tube('ridge roll',M.ridge,pts,r,{sides:9});
    // hazel spars crossed over the ridge
    for(let u=u0+.25;u<u1-.3;u+=.62)for(const s of[1,-1]){const p=(x,a)=>add(atOf(s)(x,a),mul([0,cos,s*sin],t+.1));k.beam('spar',M.board,p(u,.12),p(u+.4,.55),.022,.022);k.beam('spar',M.board,p(u+.4,.12),p(u,.55),.022,.022);}
    for(const s of[1,-1]){const n=[0,cos,s*sin];for(const a of[.1,.58]){const q=[];for(let i=0;i<=10;i++){const u=mix(u0+.2,u1-.2,i/10);q.push(add(atOf(s)(u,a),mul(n,t+.1)));}k.tube('spar',M.board,q,.018,{sides:4});}}}
  else for(let u=u0,i=0;u<u1-.05;i++){const l=Math.min(u1-u,d.roof==='tiles'?.38:.9),y=x=>topY(x)+.015;const a=u-.015,b=u+l,j=(rnd()-.5)*.02;
    k.tube('ridge',M.ridge,[[a,y(a)+.02+j,j*.6],[b,y(b)+j,-j*.6]],d.roof==='slate'?[.075,.07]:[.11,.085],{sides:8});u+=l;}
  if(d.season==='winter'){const pts=[],r=[];for(let i=0;i<=14;i++){const u=mix(u0+.05,u1-.05,i/14);pts.push([u,topY(u)+(thatched?.13:.085)+(noise(u*1.3,3)-.5)*.04,0]);r.push(i&&i<14?.095:.05);}k.tube('snow ridge',M.snow,pts,r,{sides:8});}
  const surf=(u,v)=>foot+tan*(H-Math.abs(v))-dip(u,Math.abs(v)/cos)+t/cos;
  return {...R,M,t,u0,u1,surf,topY,cos,dip};}
// ---------------------------------------------------------------- a dormer: a small gabled window standing out of a slope
// R from roofBuild, at u along the ridge on the slope toward v's sign s; wall, frame and glass are materials of the house.
function dormer(k,R,u,s,{wall,wood,glass},rnd){const {H,tan,foot,M}=R,w=.5,vf=H*.66,base=R.surf(u,vf)-.04,high=.82,top=base+high,apex=top+.38,
    back=y=>Math.max(.05,H-(y-foot)/tan-.04),p=(x,y,v)=>[u+x,y,s*v];
  for(const x of[-w,w]){k.face('dormer wall',wall,[p(x,base-.06,vf),p(x,top,vf),p(x,top,back(top))]);k.face('dormer wall',wall,[p(x*.82,base-.06,vf-.1),p(x*.82,top,vf-.1),p(x*.82,top,back(top)+.05)]);
    k.beam('dormer post',wood,p(x,base-.08,vf+.01),p(x,top,vf+.01),.11,.11);k.beam('dormer rail',wood,p(x,top,vf-.02),p(x,top,back(top)-.1),.08,.09);}
  k.face('dormer wall',wall,[p(-w,base-.06,vf),p(w,base-.06,vf),p(w,top,vf),p(0,apex,vf),p(-w,top,vf)]);
  const z=vf+.015,y0=base+.14,y1=top-.08;k.face('glass',glass,[p(-.3,y0,z),p(.3,y0,z),p(.3,y1,z),p(-.3,y1,z)],[[0,0],[.6,0],[.6,y1-y0],[0,y1-y0]]);
  for(const x of[-.32,0,.32])k.beam('dormer frame',wood,p(x,y0-.02,vf+.03),p(x,y1+.02,vf+.03),x?.07:.035,.04);
  k.beam('dormer sill',wood,p(-.4,y0-.04,vf+.07),p(.4,y0-.04,vf+.07),.14,.06,{up:[0,1,0]});k.beam('dormer frame',wood,p(-w-.012,top,vf+.04),p(w+.012,top,vf+.04),.08,.09);
  // its own little roof runs back into the big one
  const over=.14,run=(y)=>back(y)-.12,eaveY=top-.02,out=vf+.2;
  for(const x of[-1,1]){const e=x*(w+over),ey=eaveY-over*.55,A=p(e,ey,out),B=p(0,apex+.05,out),C=p(0,apex+.05,run(apex)),D=p(e,ey,run(ey)),lift=q=>[q[0],q[1]+.08,q[2]];
    k.face('dormer under',M.under,[A,B,C,D]);k.face('dormer edge',M.board,[A,B,lift(B),lift(A)]);k.face('dormer edge',M.board,[A,D,lift(D),lift(A)]);
    const n=5,at=(i,j)=>{const q=i/n,a=[mix(C[0],D[0],q),mix(C[1],D[1],q),mix(C[2],D[2],q)],b=[mix(B[0],A[0],q),mix(B[1],A[1],q),mix(B[2],A[2],q)];return [mix(a[0],b[0],j),mix(a[1],b[1],j),mix(a[2],b[2],j)];};
    for(let i=0;i<n;i++){const up=q=>[q[0],q[1]+.085,q[2]],lo=q=>[q[0],q[1]+.11,q[2]];k.face(i&1?'course b':'course a',M.shade[rnd()*3|0],[up(at(i,0)),up(at(i,1.01)),lo(at(i+1.12,1.01)),lo(at(i+1.12,0))]);}}
  if(M.season==='winter')for(const x of[-1,1]){const e=x*(w+over*.7),y=eaveY-over*.3,A=p(e,y+.19,out-.03),B=p(0,apex+.21,out-.03),C=p(0,apex+.21,run(apex)),D=p(e,y+.19,run(y)+.05);k.face('dormer snow',M.snow,[A,B,C,D]);k.face('dormer snow edge',M.snow,[A,B,p(0,apex+.12,out-.01),p(e,y+.1,out-.01)]);}
  k.tube('ridge',M.ridge,[p(0,apex+.14,out+.03),p(0,apex+.14,run(apex+.08))],.07,{sides:7});}
// ---------------------------------------------------------------- the chimney: from the hood over the hearth to the cap above the ridge
function chimney(k,d,P,R,rnd){const c=P.chimney,[u,v]=R.local(c.x,c.z),top=Math.min(R.surf(u,v)+2.4,Math.max(R.surf(u,v)+.95,R.topY(u)+.35)),
    stone=d.walls==='stone'||d.wealth<30&&d.walls!=='brick',soot=d.trade==='smith'||d.trade==='baker',
    tex=(dark)=>(uu,w,q)=>{(stone?TEX.stone({long:.3,high:.17,ragged:.55}):TEX.stone({long:.24,high:.09,gap:.01,ragged:.12,uneven:.11}))(uu,w,q);q.l-=dark*step(top-(soot?1.1:.55),top,q.y);},
    col=stone?'#8f877a':'#9a5a43',m=k.mat(col,'stone',tex(soot?.3:.14)),cap=k.mat(stone?'#77726a':'#857c6f','stone',TEX.rough({size:.1})),black=k.mat('#37302b','stone'),W=c.wide,first=P.storeys[0],back=-P.d/2+P.wall-.01,depth=c.z+W/2-back,z=back+depth/2;
  const n=P.storeys.length,piece=(y0,y1,tag)=>{if(y1-y0>.02)k.tag(tag,()=>k.box('chimney',m,[c.x,y0,z],[W,y1-y0,depth],{shift:y0}));};
  // inside: a hood that narrows into the stack, cut into storeys so a view can lift them away
  const hy=first.y+1.62;k.box('hood',m,[c.x,hy,z],[W+.42,.55,depth+.14],{taper:[W/(W+.42),depth/(depth+.14)]});
  k.box('hood',cap,[c.x,hy-.09,z],[W+.5,.1,depth+.2]);
  let y=hy+.55;piece(y,first.y+first.h+.009,'');y=first.y+first.h+.009;if(n>1){piece(y,R.foot-.05,'upper');y=R.foot-.05;}
  const roofLow=R.surf(u,v)-.45,lean=(rnd()<.5?-1:1)*(rnd()<.25?rnd.in(.06,.11):rnd()*.02*(1+P.wear*2));piece(y,roofLow,'roof');y=Math.max(y,roofLow);
  k.tag('roof',()=>{const over=top-y;k.at([c.x,y,c.z],[0,0,lean/RAD*.6],()=>{const s=W*.9;k.box('stack',m,[0,0,0],[s,over,s],{shift:y});
      // lead where it comes through the roof, a corbelled head, a cap stone and pots
      const flash=R.surf(u,v)-y;k.box('flashing',cap,[0,flash-s*R.tan*.5-.04,0],[s+.07,.1+s*R.tan*.35,s+.07]);
      k.box('head',m,[0,over-.3,0],[s+.08,.11,s+.08]);k.box('head',m,[0,over-.19,0],[s+.17,.1,s+.17]);k.box('cap',cap,[0,over-.09,0],[s+.24,.1,s+.24]);
      if(d.season==='winter')k.ball('cap snow',R.M.snow,[0,over+.008,0],[s*.64,.09,s*.64],{rows:3,sides:10,to:.5,bump:v=>.8+.4*noise(v[0]*3,v[2]*3)});
      k.box('flue',black,[0,over+.012,0],[s*.55,.012,s*.55]);
      if(P.rich>.55)for(const x of[-.17,.17])k.lathe('pot',k.mat('#a9684a','tile'),[x,over+.02,0],[[.11,0],[.085,.3],[.1,.33],[.1,.36],[.07,.36]],{sides:9});
      else if(d.age<60)for(const x of[-s*.34,s*.34]){k.box('prop',cap,[x,over+.005,0],[.11,.2,s*.85]);if(x>0)k.box('lid',cap,[0,over+.21,0],[s+.06,.06,s+.02],{turn:(rnd()-.5)*6});}});});
  return top;}
globalThis.roofBuild=roofBuild;globalThis.roofShape=shape;globalThis.roofSlope=slope;globalThis.roofMats=coverMats;globalThis.roofDormer=dormer;globalThis.roofChimney=chimney;
})();
