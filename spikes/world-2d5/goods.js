'use strict';(()=>{
// ---------------------------------------------------------------- small goods for stalls, tables and shelves
// goods(k,name,at,turn,rnd,opts) builds one of them into a running kit, foot at `at`; opts are the settings of its kind.
// Each is also a kind of the group 'goods'. All stand on y=0 and go up.
const G={};
// one material for each colour and surface in a kit, however many goods use it
const M=(k,color,kind='wood',tex=null,key='',more={})=>{const m=k.gm||(k.gm=new Map()),id=color+kind+key;if(!m.has(id))m.set(id,k.mat(color,kind,tex,more));return m.get(id);};
const good=(name,label,range,choose,make)=>{for(const k in choose)choose[k][1]??=choose[k][2][0];G[name]={make,plain:Object.fromEntries([...Object.entries(range),...Object.entries(choose)].map(([k,v])=>[k,v[1]]))};
  kindOf(name,{label,group:'goods',range,choose,make(k,d,r){make(k,r,d);}});};
globalThis.goods=(k,name,at=[0,0,0],turn=0,rnd=null,opts={})=>{const g=G[name];if(!g)throw new Error('no goods '+name);const r=rnd||drawing(1);k.at(at,turn,()=>g.make(k,r,{...g.plain,...opts}));return k;};

const skin=(seed,much=.16,size=.03)=>TEX.rough({seed,size,much});
const POTTERY={earth:'#a56a47',cream:'#cdb98f',green:'#6d7f55',blue:'#53708a',brown:'#7a4c35'};
const DYES={red:'#9a463c',blue:'#46648a',ochre:'#b4863c',green:'#5d7652',plum:'#6e4a68',undyed:'#c6b596'};

// ---- bread: a flat underside, a lumpy dome, pale cuts where the crust opened
good('loaf','Loaf of bread',{size:['Size',1,.6,1.5,.05],bake:['Baking',50,0,100,1],cuts:['Cuts',3,0,5,1]},{shape:['Shape',null,['any','round','long']]},(k,r,d)=>{
  const long=d.shape==='long'||(d.shape==='any'&&r.is(.45)),rx=(long?.2:.13)*d.size,rz=(long?.085:.125)*d.size,h=(long?.1:.115)*d.size*r.in(.9,1.1),bend=long?r.in(-.02,.02):0,s0=r()*9;
  const crust=blendc('#c99550','#7d4a28',clamp(d.bake/100+r.in(-.1,.1),0,1)),pale=blendc(crust,'#ecd3a0',.45),n=Math.round(d.cuts),slant=r.in(-.5,.5);
  const Pm=M(k,pale,'leather',null,'crumb');
  const mat=k.mat(crust,'wood',(u,w,q)=>{q.l+=(noise(u*55+s0,w*55)-.5)*.45*seenAt(.02,q.px)+(noise(u*14+s0,w*14)-.5)*.4;
    // u is how far along the loaf, w across: the cuts lie slantwise over the top
    for(let i=0;i<n;i++){const at=(i-(n-1)/2)*rx*1.45/Math.max(1,n),e=Math.abs(u-at-w*slant);if(e<.007*d.size*(1-Math.abs(w)/rz)&&Math.abs(w)<rz*.65){q.m=Pm;if(e>.004*d.size)q.l-=.18;}}});
  k.sheet('loaf',mat,8,16,(s,t)=>{const a=s*Math.PI,b=t*TAU,sn=Math.sin(a),c=Math.cos(a),x=Math.sin(b)*sn,z=Math.cos(b)*sn,lump=1+(noise(x*2.1+s0,z*2.1+c)-.5)*.16;
    return [x*rx*lump,c>0?h*.3+h*.7*Math.pow(c,.8)*lump:h*.3*(1-Math.pow(-c,.45)),z*rz*lump+bend*(x*x-.4)];},{closed:true,uv:(s,t)=>{const a=s*Math.PI;return [Math.sin(t*TAU)*Math.sin(a)*rx,Math.cos(t*TAU)*Math.sin(a)*rz+(s>.5?1:0)];}});});

// ---- cheese: a wheel with a wedge cut out, and the wedge beside it
good('cheese','Cheese',{size:['Size',1,.6,1.6,.05],tall:['Height',.1,.06,.18,.01],cut:['Wedge cut out',55,0,120,5]},{rind:['Rind',null,['any','yellow','orange','white','red wax']]},(k,r,d)=>{
  const R=.15*d.size,H=d.tall,a=d.cut,col={yellow:'#c99a45',orange:'#bd7a37','white':'#d5c9a6','red wax':'#8e3f33'}[d.rind==='any'?r.of(['yellow','orange','white','red wax']):d.rind],s0=r()*9;
  const rind=M(k,col,'leather',skin(s0,.28,.035),'rind'),paste=M(k,'#e3c471','leather',(u,w,q)=>{const i=Math.floor(u/.028),j=Math.floor(w/.028),h=hash(i*7.7+j*13.1);if(h>.7&&Math.hypot(u/.028-i-.5,w/.028-j-.5)<(h-.7)*1.1+.08)q.l-=.2;},'paste');
  const prof=[[0,0],[R*.93,0],[R,H*.18],[R*1.015,H*.5],[R,H*.82],[R*.93,H],[0,H]];
  const piece=(from,to,off)=>{k.at(off,0,()=>{k.lathe('cheese',rind,[0,0,0],prof,{sides:Math.max(3,Math.round((to-from)/15)),from,to});
    if(to-from<360)for(const g of[from,to]){const x=Math.sin(g*RAD),z=Math.cos(g*RAD),P=prof.map(([rr,y])=>[x*rr,y,z*rr]);k.face('cut',paste,g===from?P:P.slice().reverse(),g===from?prof.map(q=>[q[0],q[1]]):prof.map(q=>[q[0],q[1]]).reverse());}});};
  const turn=r.in(-25,25);if(a<5)piece(0,360,[0,0,0]);else{piece(turn+a/2,turn+360-a/2,[0,0,0]);const g=turn*RAD,far=R*.3;piece(turn-a/2,turn+a/2,[Math.sin(g)*far,0,Math.cos(g)*far]);}});

// ---- one apple; used by the bowl, the barrel and the stall
const apple=(k,p,rad,col,r,low=false)=>{const m=M(k,col,'leather',skin(3,.14,.025),'apple'),lean=r.in(-.25,.25),back=r.in(-.25,.25);
  k.lathe('apple',m,p,[[0,.1*rad],[rad*.7,.06*rad],[rad,rad*.9],[rad*.75,rad*1.65],[0,rad*1.6]],{sides:6});if(low)return;
  k.tube('stalk',M(k,'#5e4429','wood',null,'stalk'),[add(p,[0,rad*1.6,0]),add(p,[lean*rad,rad*2.15,back*rad])],rad*.08,{sides:3,cap:false});};
const APPLE={red:['#9c3c30','#a84a32','#8d3434'],green:['#97a04a','#a8a452','#879243'],yellow:['#c9a447','#bf9540','#cfae5a'],mixed:['#9c3c30','#b06a36','#a8a452','#c9a447']};
// a heap: layers of rings, each on the hollows of the one below; `fn(p)` puts one there
const heap=(n,R,rad,y,r,fn)=>{let done=0;for(let l=0;done<n&&l<5;l++){const Rl=R-l*rad*.95,Y=y+l*rad*1.45;if(Rl<=rad*.3){fn([r.in(-.3,.3)*rad,Y,r.in(-.3,.3)*rad]);return;}
  const rings=[];for(let ring=Rl-rad*.85;ring>-rad*.6;ring-=rad*1.85)rings.push(ring);
  rings.reverse();
  for(const ring of rings){const c=ring<rad*.8?1:Math.floor(TAU*ring/(rad*1.9)),a0=r()*TAU,left=Math.min(c,n-done);for(let i=0;i<left;i++,done++){const a=a0+i/left*TAU,q=c===1?0:ring*(left<c*.5?.6:1);fn([Math.sin(a)*q+r.in(-.1,.1)*rad,Y+r.in(-.12,.18)*rad,Math.cos(a)*q+r.in(-.1,.1)*rad]);}}}};

good('apples','Bowl of apples',{count:['Apples',12,1,18,1],wide:['Bowl width',.34,.24,.5,.01],ripe:['Apple size',1,.75,1.3,.05]},{colour:['Apples',null,['mixed','red','green','yellow']],bowl:['Bowl',null,['wood','earth','cream','blue']]},(k,r,d)=>{
  const R=d.wide/2,rad=.04*d.ripe,wood=d.bowl==='wood',m=M(k,wood?'#8c603a':POTTERY[d.bowl],wood?'wood':'leather',wood?TEX.wood({grain:1.2,seed:4}):skin(2),'bowl');
  k.lathe('bowl',m,[0,0,0],[[0,0],[R*.52,0],[R*.55,.012],[R*.86,.04],[R,.085],[R*1.02,.095],[R*.94,.097],[R*.82,.052],[0,.024]],{sides:12});
  heap(Math.round(d.count),R*.86,rad,.035,r,p=>apple(k,p,rad*r.in(.9,1.08),r.of(APPLE[d.colour]),r));});

// ---- cabbage: a tight head inside loose leaves that open outward
const cabbage=(k,r,R,col,leaves,s0)=>{const head=M(k,blendc(col,'#e4e0bc',.42),'leather',(u,w,q)=>{const v=((u*16+Math.sin(w*30+s0)*.6+s0)%1+1)%1;q.l+=(v<.08?.4:v<.3?-.14:0)+(noise(u*40+s0,w*20)-.5)*.25*seenAt(.04,q.px);},'head'+s0),
    leaf=M(k,col,'leather',(u,w,q)=>{const rib=Math.abs(u),vein=Math.abs(((w*34+rib*40)%1+1)%1-.5);q.l+=(rib<.006+.008*(1-w/(R*2))?.5:vein<.1&&q.px<.006?.28:0)+(noise(u*30+s0,w*30)-.5)*.3;},'leaf'+s0),
    y0=R*.92;
  k.ball('head',head,[0,y0,0],[R*.82,R*.86,R*.82],{rows:8,sides:14,bump:v=>1+(noise(v[0]*3+s0,v[2]*3+v[1]*2)-.5)*.14});
  for(let i=0;i<leaves;i++){const a=i/leaves*TAU*(leaves>6?2:1)+r.in(-.4,.4),wide=r.in(.8,1.1),reach=r.in(.45,1.2)*(i<leaves/2?1.2:.25),up=r.in(.7,1.05)*(i<leaves/2?.45:1.25);
    // from the foot, round the head, then curling away at its edge
    k.sheet('leaf',leaf,7,8,(s,t)=>{const e=t*2-1,g=a+e*wide*(.35+.75*Math.sin(Math.min(1,s*1.15)*Math.PI*.62)),el=-1.45+s*(1.45+up),rr=R*(.88+.1*(i<leaves/2?1:0))+R*.55*reach*Math.pow(s,4)+R*.05*noise(e*4+i*9,s*4)*s,
      edge=1-Math.pow(Math.abs(e),3)*.35*s;
      return [Math.sin(g)*Math.cos(el*edge)*rr,Math.max(.004,y0+Math.sin(el*edge)*R*.93+R*.07*Math.sin(e*7+i)*s*s),Math.cos(g)*Math.cos(el*edge)*rr];},{uv:(s,t)=>[(t-.5)*R*2,s*R*2]});}};
good('cabbage','Cabbage',{size:['Size',1,.6,1.5,.05],leaves:['Loose leaves',7,0,10,1],tint:['Leaf shade',50,0,100,1]},{colour:['Sort',null,['green','red','pale']]},(k,r,d)=>{
  const col=blendc({green:'#5f7a45',red:'#6e4766',pale:'#93a066'}[d.colour],'#3f5a4a',d.tint/250);cabbage(k,r,.11*d.size,col,Math.round(d.leaves),(r()*9|0));});

// ---- one fish lying on its side, head toward +x; len along, about a quarter as high
const fish=(k,r,L,col,bendy=1,low=false)=>{const belly='#c9c2ae',H=L*.14,T=L*.055,bend=r.in(-.07,.07)*L*bendy,s0=r()*9|0;
  const skinM=M(k,col,'metal',(u,w,q)=>{const t=u/L,side=Math.sin(w);if(side<-.25)q.m=bm;else q.l+=(side>.55?-.14:.02);
      const sx=u/.018+(Math.floor(w/.42)&1)*.5,f=sx-Math.floor(sx);if(f<.22&&t<.74&&q.px<.007)q.l-=.12;if(Math.abs(t-.77)<.012)q.l-=.22;q.l+=(noise(u*30+s0,w*6)-.5)*.1;},'fish'+L.toFixed(2),{}),bm=M(k,belly,'leather',null,'belly');
  const mid=t=>bend*Math.sin(t*Math.PI*1.1),hh=t=>H*Math.max(.14,Math.pow(Math.sin(Math.PI*clamp(t*.86+.04,0,1)),.75))*(t>.97?.4:1);
  k.sheet('fish',skinM,low?6:11,low?7:10,(s,t)=>{const x=(s-.5)*L,g=t*TAU,h=s>=1?0:hh(s)*(s<=0?.6:1),th=T*(h/H);return [x,T+Math.cos(g)*th,Math.sin(g)*h+mid(s)];},{closed:true,uv:(s,t)=>[s*L,t*TAU]});
  const fin=M(k,blendc(col,'#3a3a3a',.3),'leather',(u,w,q)=>{if(((u+w)*90%1)<.35&&q.px<.006)q.l-=.14;},'fin'),x0=-.5*L,z0=mid(0),y=T;
  k.face('tail',fin,[[x0+.012,y,z0-H*.14],[x0-L*.17,y*.5,z0-H*1.05],[x0-L*.1,y*.8,z0],[x0-L*.17,y*.5,z0+H*1.05],[x0+.012,y,z0+H*.14]]);
  if(low)return;
  for(const [t,side,hi,w] of[[.55,-1,.55,.2],[.4,1,.35,.12]]){const x=(t-.5)*L,h=hh(t),z=mid(t)+side*h*.82;k.face('fin',fin,[[x+w*L*.5,y*.9,z],[x-w*L*.5,y*.4,z+side*H*hi],[x-w*L*.4,y*.9,z-side*H*.1]]);}
  const e=.36*L,ez=mid(.86)-hh(.86)*.38,ey=T+T*(hh(.86)/H)*.93;k.ball('eye',M(k,'#d8c98a','leather',null,'eye'),[e,ey,ez],[L*.028,L*.012,L*.028],{rows:3,sides:6});
  k.ball('pupil',M(k,'#2a2420','glass',null,'pupil'),[e,ey+L*.009,ez],[L*.015,L*.007,L*.015],{rows:3,sides:6});};
const FISH=['#66737a','#7a7560','#57707a','#8a6f55'];
good('fish','Fish',{long:['Length',.34,.18,.6,.01],count:['How many',2,1,5,1]},{colour:['Sort',null,['any','herring','trout','perch']],on:['Lying on',null,['board','nothing']]},(k,r,d)=>{
  const n=Math.round(d.count),L=d.long,col={herring:'#66737a',trout:'#8a6f55',perch:'#72764f'}[d.colour],row=L*.32,y=d.on==='board'?.025:0;
  if(y)k.box('board',M(k,'#8f6a44','wood',TEX.wood({board:.09,seed:2}),'fboard'),[0,0,0],[L*1.45,y,row*n+.06],{turn:r.in(-4,4)});
  for(let i=0;i<n;i++)k.at([r.in(-.05,.05)*L+.03*L,y,(i-(n-1)/2)*row],r.in(-9,9)+(r.is(.18)?180:0),()=>fish(k,r,L*r.in(.86,1.06),col||r.of(FISH)));});

// ---- pottery: a hollow turned shape with a handle
const handle=(k,m,x,y0,y1,out,rad)=>k.tube('handle',m,[[x*.96,y1,0],[x+out*.65,y1+.006,0],[x+out,(y0+y1)/2+(y1-y0)*.12,0],[x+out*.75,y0+(y1-y0)*.14,0],[x*.96,y0,0]],rad,{sides:5});
const pot=(k,glaze,band,seed)=>M(k,glaze,'leather',(u,w,q)=>{if(band&&w>band[0]&&w<band[1])q.m=band[2];q.l+=(noise(u*18+seed,w*18)-.5)*.12+(noise(u*60+seed,w*60)-.5)*.1*seenAt(.015,q.px);},'pot'+seed+(band?band.join():''));
good('jug','Jug',{tall:['Height',.3,.18,.45,.01],belly:['Belly',50,0,100,1],lip:['Spout',50,0,100,1]},{glaze:['Glaze',null,['any','earth','cream','green','blue','brown']]},(k,r,d)=>{
  const H=d.tall*r.in(.95,1.05),R=H*(.22+.16*d.belly/100),N=H*(.16+r.in(0,.03)),col=POTTERY[d.glaze==='any'?r.of(Object.keys(POTTERY)):d.glaze],s0=r()*9|0,dip=M(k,blendc(col,'#3a2b22',.4),'leather',null,'dip');
  const m=pot(k,col,r.is(.6)?[H*.55,H*r.in(.6,.66),dip]:null,s0),dark=M(k,blendc(col,'#1d1612',.65),'leather',null,'in'),foot=R*.72;
  const prof=[[0,0],[foot,0],[foot*1.06,H*.04],[R,H*.3],[R*.96,H*.46],[R*.62,H*.66],[N,H*.76],[N*.97,H*.86],[N*1.22,H*.98],[N*1.24,H],[N*1.08,H]];
  const at=k.nv;k.lathe('jug',m,[0,0,0],prof,{sides:14});k.lathe('inside',dark,[0,0,0],[[N*1.08,H],[N*.85,H*.86],[R*.6,H*.55],[0,H*.5]],{sides:14});
  // the lip is pulled out at the side away from the handle
  const pull=H*.09*d.lip/100;for(let n=at;n<k.nv;n++){const o=n*8,x=k.v[o],y=k.v[o+1],z=k.v[o+2],p=k.M?app([[k.M[0][0],k.M[1][0],k.M[2][0]],[k.M[0][1],k.M[1][1],k.M[2][1]],[k.M[0][2],k.M[1][2],k.M[2][2]]],sub([x,y,z],k.O)):sub([x,y,z],k.O),up=step(H*.86,H,p[1]),to=Math.max(0,-p[0]/(Math.hypot(p[0],p[2])||1)),w=pull*up*Math.pow(to,10);
    if(w>0){const q=k.put([p[0]-w,p[1]+w*.25,p[2]*(1-.5*w/pull*.5)]);k.v[o]=q[0];k.v[o+1]=q[1];k.v[o+2]=q[2];}}
  handle(k,m,N*1.02,H*.42,H*.9,R*.78+H*.04,H*.028);});

good('mug','Mug',{tall:['Height',.12,.08,.18,.005],wide:['Width',.09,.065,.13,.005]},{sort:['Made of',null,['any','clay','wood','pewter']],glaze:['Glaze',null,['any','earth','cream','green','blue','brown']],full:['Filled',null,['ale','empty']]},(k,r,d)=>{
  const sort=d.sort==='any'?r.of(['clay','clay','wood','pewter']):d.sort,H=d.tall*r.in(.93,1.07),R=d.wide/2,s0=r()*9|0,col=sort==='wood'?'#86603e':sort==='pewter'?'#8a8a86':POTTERY[d.glaze==='any'?r.of(Object.keys(POTTERY)):d.glaze];
  const m=sort==='wood'?M(k,col,'wood',(u,w,q)=>{const s=u/.024;if(s-Math.floor(s)<.12)q.l-=.16;q.l+=(noise(u*20,w*90+s0)-.5)*.14;},'stave'):sort==='pewter'?M(k,col,'metal',null,'pew'):pot(k,col,null,s0);
  const bulge=r.in(.94,1.14),inner=M(k,blendc(col,'#1d1612',.55),'leather',null,'in');
  k.lathe('mug',m,[0,0,0],[[0,0],[R*.94,0],[R,H*.05],[R*bulge,H*.45],[R*.97,H],[R*.84,H]],{sides:12});
  k.lathe('inside',inner,[0,0,0],[[R*.84,H],[R*.82,H*.2],[0,H*.18]],{sides:12});
  if(d.full==='ale')k.lathe('ale',M(k,'#a8782f','water',(u,w,q)=>{q.l+=.1*noise(u*50,w*50);},'ale'),[0,0,0],[[R*.84,H*.86],[0,H*.87]],{sides:12});
  if(sort==='wood')for(const y of[H*.16,H*.76])k.lathe('hoop',M(k,'#5a5650','metal',null,'hoop'),[0,y,0],[[R*bulge+.0015,0],[R*bulge+.003,.006],[R*bulge+.0015,.012]],{sides:12});
  handle(k,m,R*.97,H*.2,H*.82,R*.7,H*.06);});

good('plate','Plate',{wide:['Width',.26,.18,.4,.01],deep:['Depth',.025,.015,.06,.005],crumbs:['Food',2,0,3,1]},{sort:['Made of',null,['any','wood','earth','cream','blue','green','pewter']]},(k,r,d)=>{
  const sort=d.sort==='any'?r.of(['wood','earth','cream','blue','pewter']):d.sort,R=d.wide/2,h=d.deep,col=sort==='wood'?'#946c46':sort==='pewter'?'#8d8c87':POTTERY[sort],rim=M(k,blendc(col,'#2e241c',.3),'leather',null,'rim');
  const m=sort==='wood'?M(k,col,'wood',TEX.wood({grain:1.3,seed:5}),'plw'):sort==='pewter'?M(k,col,'metal',null,'pew'):pot(k,col,null,3);
  k.lathe('plate',m,[0,0,0],[[0,0],[R*.62,0],[R*.66,h*.15],[R,h*.85],[R,h]],{sides:16});
  k.lathe('rim',rim,[0,0,0],[[R,h],[R*.9,h*1.04]],{sides:16});
  k.lathe('dish',m,[0,0,0],[[R*.9,h*1.04],[R*.66,h*.5],[0,h*.45]],{sides:16});
  for(let i=0;i<d.crumbs;i++){const a=r()*TAU,q=d.crumbs>1?R*.33:0,p=[Math.sin(a+i*2.1)*q,h*.45,Math.cos(a+i*2.1)*q],what=r.of(['bread','meat','egg','greens']),s=R*r.in(.3,.42);
    const [c,hi,w]={bread:['#c4944f',.7,1],meat:['#8a4a36',.45,.8],egg:['#ded2b4',.55,.75],greens:['#718048',.45,1]}[what];k.ball('food',M(k,c,'leather',skin(i,.24,.012),what),add(p,[0,s*hi*.55,0]),[s*w,s*hi,s*.8],{rows:5,sides:8,bump:v=>1+(noise(v[0]*4+i,v[2]*4)-.5)*.35});}});

// ---- candle: a dish or stick, wax with runs down it, a wick and its flame
good('candle','Candle',{tall:['Candle height',.16,.05,.3,.01],drips:['Wax runs',4,0,8,1],flicker:['Flicker',0,0,7,1],thick:['Thickness',.04,.025,.07,.005]},{holder:['Holder',null,['any','dish','stick']],lit:['Lit',null,['yes','no']]},(k,r,d)=>{
  const hold=d.holder==='any'?r.of(['dish','stick']):d.holder,H=d.tall,R=d.thick/2,metal=M(k,r.of(['#9a7c46','#6d6a64','#8a6a3e']),'metal',null,'stick'+hold),wax=M(k,'#dccb9d','leather',skin(2,.08,.02),'wax'+d.lit,d.lit!=='no'?{glow:.4,always:true}:{});
  let y=.012;
  if(hold==='dish'){k.lathe('dish',metal,[0,0,0],[[0,0],[.062,0],[.075,.012],[.07,.016],[.055,.008],[0,.008]],{sides:14});handle(k,metal,.07,.002,.022,.03,.005);y=.008;}
  else{k.lathe('stick',metal,[0,0,0],[[0,0],[.06,0],[.055,.012],[.016,.03],[.011,.07],[.022,.085],[.011,.1],[.014,.13],[.036,.145],[.033,.152],[0,.15]],{sides:14});y=.15;}
  k.lathe('wax',wax,[0,y,0],[[R,0],[R*.96,H*.9],[R*1.02,H],[R*.7,H*1.0],[0,H*.95]],{sides:12});
  for(let i=0;i<d.drips;i++){const a=r()*TAU,l=H*r.in(.15,.75),x=Math.sin(a)*R,z=Math.cos(a)*R;k.tube('run',wax,[[x*.85,y+H*1.0,z*.85],[x*1.04,y+H-l*.5,z*1.04],[x*1.1,y+H-l,z*1.1]],[R*.14,R*.17,R*.28],{sides:5});}
  k.tube('wick',M(k,'#2e2620','cloth',null,'wick'),[[0,y+H*.95,0],[.001,y+H+.008,0],[.005,y+H+.013,0]],.0018,{sides:4});
  if(d.lit!=='no'){const p=(d.flicker||0)/8*TAU,lean=r.in(-.004,.004)+.004*Math.sin(p),up=.007*Math.sin(p*2+1);k.tube('flame',M(k,'#f3b64c','glow',null,'flame',{glow:1,always:true}),[[0,y+H+.01,0],[0,y+H+.022,0],[lean*.6,y+H+.038+up*.4,0],[lean*1.6,y+H+.058+up,0]],[.003,.01,.007,.0005],{sides:8});
    k.lamp([0,y+H+.035,0],{when:'always',reach:3,strength:.8});}});

// ---- books lying one on another: covers around a block of pages, a round spine with raised bands
good('book','Books',{count:['How many',1,1,5,1],thick:['Thickness',.055,.02,.1,.005],size:['Size',1,.7,1.4,.05]},{colour:['Cover',null,['any','brown','red','green','blue']]},(k,r,d)=>{
  let y=0;for(let i=0;i<d.count;i++){const w=.21*d.size*r.in(.82,1.05),dp=.15*d.size*r.in(.85,1.05),t=d.thick*(d.count>1?r.in(.6,1.25):1),c=Math.min(.007,t*.18),
      col={brown:'#6e4a32',red:'#853f34',green:'#4f6248',blue:'#415672'}[d.colour==='any'||(i&&r.is(.6))?r.of(['brown','brown','red','green','blue']):d.colour];
    const cov=M(k,col,'leather',skin(6,.18,.02),'cover'),page=M(k,'#d6c8a4','paper',(u,v,q)=>{if(q.px<.004&&(v/.004%1)<.35)q.l-=.12;},'pages'),gilt=M(k,'#b99a55','metal',null,'gilt');
    k.at([r.in(-.012,.012),y,r.in(-.012,.012)],r.in(-16,16),()=>{for(const Y of[0,t-c])k.box('cover',cov,[0,Y,0],[w,c,dp]);
      k.box('pages',page,[-.001,c,0],[w-.008,t-2*c,dp-.012]);
      const sp=s=>{const a=(s-.5)*Math.PI;return [-w/2-Math.cos(a)*t*.22,t/2+Math.sin(a)*t/2];};
      k.sheet('spine',cov,6,1,(s,q)=>{const [x,h]=sp(s);return [x,h,(q-.5)*dp];});
      for(const q of[-1,1])k.face('spine end',cov,[0,1,2,3,4,5,6].map(j=>{const [x,h]=sp(j/6);return [x,h,q*dp/2];}));
      for(const z of[-.3,.3])k.tube('band',r.is(.5)?gilt:cov,[0,1,2,3,4].map(j=>{const [x,h]=sp(.04+j*.23);return [x-.0015,h,z*dp];}),.0028,{sides:5});
      if(i===d.count-1&&r.is(.7))for(const sx of[-1,1])for(const sz of[-1,1])k.box('corner',gilt,[sx*(w/2-.014),t-.002,sz*(dp/2-.014)],[.022,.004,.022]);
      if(r.is(.5))k.face('ribbon',M(k,'#9a463c','cloth',null,'ribbon'),[[w/2-.012,t/2,.012],[w/2-.012,t/2,.03],[w/2+.012,.002-y,.04],[w/2+.012,.002-y,.02]]);});
    y+=t+.0005;}});

// ---- bottle: glass or glazed clay, corked
good('bottle','Bottle',{tall:['Height',.3,.18,.42,.01],wide:['Width',.1,.07,.16,.005],neck:['Neck length',50,0,100,1]},{sort:['Made of',null,['any','green glass','brown glass','clay','flask']]},(k,r,d)=>{
  const sort=d.sort==='any'?r.of(['green glass','brown glass','clay','flask']):d.sort,flask=sort==='flask',H=d.tall*r.in(.95,1.05),R=d.wide/2,nl=H*(.12+.24*d.neck/100),sh=H-nl,N=R*.3,s0=r()*9|0;
  const m=sort==='clay'?pot(k,r.of(['#8d5a3c','#b09a74','#6c5b48']),null,s0):M(k,{'green glass':'#587052','brown glass':'#7c5130',flask:'#5f7672'}[sort],'glass',(u,w,q)=>{q.l+=(noise(u*30+s0,w*8)-.5)*.1;},'glass');
  const body=flask?[[0,0],[R*.6,0],[R*.95,sh*.2],[R*1.1,sh*.45],[R*.8,sh*.75],[N*1.1,sh]]:[[0,0],[R*.9,0],[R,sh*.06],[R,sh*.68],[R*.8,sh*.82],[N*1.1,sh]];
  k.lathe('bottle',m,[0,0,0],[...body,[N,H-.02],[N*1.3,H-.012],[N*1.3,H],[0,H]],{sides:14});
  k.lathe('cork',M(k,'#a07a4e','wood',skin(4,.2,.008),'cork'),[0,H,0],[[N*.85,0],[N*.95,.022],[0,.024]],{sides:8});
  if(r.is(.55))k.lathe('label',M(k,'#cfbf98','paper',(u,w,q)=>{if(q.px<.004&&w>.008&&w<.04&&(w/.012%1)<.3&&noise(u*120,w*40)>.4)q.l-=.3;},'label'),[0,sh*r.in(.28,.4),0],[[R*(flask?1.11:1.012),0],[R*(flask?1.1:1.012),.05]],{sides:14,from:-70,to:70});
  if(flask||sort==='clay'&&r.is(.5))k.tube('cord',M(k,'#8a7450','cloth',null,'cord'),Array.from({length:13},(_,i)=>{const a=i/12*TAU;return [Math.sin(a)*N*1.25,sh+.012,Math.cos(a)*N*1.25];}),.005,{sides:5,cap:false});});

// ---- a bolt of cloth: rolled on its side, the end of the stuff hanging loose in front
good('cloth','Bolt of cloth',{long:['Length',.62,.35,1,.01],thick:['Thickness',.18,.1,.28,.01],loose:['Loose end',.12,0,.45,.01]},{colour:['Colour',null,['any','red','blue','ochre','green','plum','undyed']],pattern:['Weave',null,['any','plain','striped','checked']]},(k,r,d)=>{
  const L=d.long,R=d.thick/2,name=d.colour==='any'?r.of(Object.keys(DYES)):d.colour,pat=d.pattern==='any'?r.of(['plain','plain','striped','checked']):d.pattern,col=DYES[name],s0=r()*9|0;
  const other=M(k,blendc(col,name==='undyed'?'#6e5540':'#e2d4b0',.6),'cloth',null,'stripe'+name),
    m=M(k,col,'cloth',(u,w,q)=>{const a=Math.floor(u/.045)&1,b=Math.floor(w/.045)&1;if(pat==='striped'&&a&&(u/.045%1)<.55)q.m=other;if(pat==='checked'&&a&&b)q.m=other;else if(pat==='checked'&&(a||b))q.l-=.14;q.l+=(noise(u*7+s0,w*7)-.5)*.14+(noise(u*90,w*90)-.5)*.12*seenAt(.012,q.px);},'bolt'+pat+name),
    end=M(k,col,'cloth',(u,w,q)=>{const x=u,y=w,ra=Math.hypot(x,y),a=Math.atan2(y,x),v=(ra/.014-a/TAU+8)%1;if(v<.28&&q.px<.006)q.l-=.25;else q.l+=.04;},'end'+name),board=M(k,'#9a7a52','wood',null,'core');
  const n=14,squash=.86;
  k.sheet('roll',m,4,n,(s,t)=>{const x=(s-.5)*L,a=t*TAU,sag=1+(noise(s*7+s0,t*9)-.5)*.07;return [x,R*squash+Math.cos(a)*R*squash*sag,Math.sin(a)*R*sag];},{closed:true,uv:(s,t)=>[s*L,t*TAU*R]});
  for(const e of[-1,1]){const ring=Array.from({length:n},(_,i)=>{const a=e*i/n*TAU;return [e*L/2,R*squash+Math.cos(a)*R*squash*.99,Math.sin(a)*R*.99];});k.face('roll end',end,ring,ring.map(p=>[p[2],p[1]-R*squash]));
    k.box('core',board,[e*(L/2+.006),R*squash-.012,0],[.012,.024,.05]);}
  if(d.loose>.02)k.sheet('loose',m,8,9,(s,t)=>{const x=(t-.5)*(L-.012)*(1-.18*ease(s)),lay=clamp((s-.45)/.55,0,1),a=clamp(s/.45,0,1)*Math.PI*.55,wave=Math.sin(t*23+s0+Math.sin(t*7)*2)*.018*clamp(s*1.6-.3,0,1);
    // off the top of the roll, down its front and out on the table
    if(s<.45){return [x,R*squash*(1+Math.cos(a)*1.04)+Math.abs(wave)*.5,Math.sin(a)*R*1.05+Math.abs(wave)*.5];}const y0=R*squash*(1+Math.cos(Math.PI*.55)*1.04),z0=Math.sin(Math.PI*.55)*R*1.05;
    return [x,Math.max(.004,y0*(1-ease(clamp(lay*1.6,0,1))))+Math.abs(wave),z0+d.loose*lay+wave];},{uv:(s,t)=>[t*L,s*(R*2+d.loose)]});});

// ---------------------------------------------------------------- what the seasons lay on top of things
const SEASON=['summer','autumn','winter','spring'];
const snowM=k=>M(k,'#bcc3cc','stone',TEX.rough({size:.09,much:.3,seed:3}),'snow');
// snow on a flat piece w by dp whose top is at p: 4 to 9 cm in the middle, rounded off to nothing at the edges
const snowOn=(k,r,p,w,dp,t=r.in(.045,.085))=>{const s0=r()*9,nx=clamp(Math.round(w/.2)+3,4,11),nz=clamp(Math.round(dp/.2)+2,3,7),f=v=>Math.pow(Math.max(0,1-v*v*v*v),.45);
  k.sheet('snow',snowM(k),nz,nx,(a,b)=>{const u=-Math.cos(b*Math.PI),v=-Math.cos(a*Math.PI);return [p[0]+u*(w/2+.008),p[1]+.004+t*f(u)*f(v)*(.5+1*noise(u*w*3.5+s0,v*dp*3.5)),p[2]+v*(dp/2+.008)];},{out:[0,1,0]});};
// fallen leaves in autumn, petals in spring
const litter=(k,r,season,n,at)=>{const hues=season==='autumn'?['#b07e2e','#9a4f28','#bd9a3a','#7d4a24']:['#e6dfd0','#dca9b4'],s=season==='autumn'?.04:.02;
  for(let i=0;i<n;i++){const p=at(),a=r()*TAU,c=Math.cos(a)*s,d=Math.sin(a)*s;k.face('litter',M(k,r.of(hues),'cloth',null,'litter'),[[p[0]-c,p[1]+.007,p[2]-d],[p[0]+d*.5,p[1]+.012,p[2]-c*.5],[p[0]+c,p[1]+.007,p[2]+d],[p[0]-d*.5,p[1]+.01,p[2]+c*.5]]);}};
const onTop=(k,r,season,p,w,dp,t)=>{if(season==='winter')snowOn(k,r,p,w,dp,t);else if(season!=='summer')litter(k,r,season,Math.round(clamp(w*dp*28,3,18)),()=>[p[0]+r.in(-.45,.45)*w,p[1]+r()*.004,p[2]+r.in(-.45,.45)*dp]);};
const onRound=(k,r,season,p,R)=>{if(season==='winter'){const t=r.in(.045,.08)*clamp(R*5,.4,1);k.lathe('snow',snowM(k),p,[[R+.006,.003],[R*.95,t*.7],[R*.65,t],[0,t*1.12]],{sides:12});}else if(season!=='summer')litter(k,r,season,Math.round(clamp(R*30,3,12)),()=>{const a=r()*TAU,q=Math.sqrt(r())*R*.85;return [p[0]+Math.sin(a)*q,p[1],p[2]+Math.cos(a)*q];});};
// ---- wood seen from near: streaks, dark splits and a knot here and there
const grain=seed=>(u,w,q)=>{const s=seed%17;q.l+=(noise(u*1.6+s,w*55+s)-.5)*.5*seenAt(.03,q.px)+(noise(u*.9+s*2,w*14)-.5)*.24;if(q.px<.012&&noise(u*4.5+s,w*70)<.26)q.l-=.3;
  const ku=u/.5+s,kw=w/.09,i=Math.floor(ku),j=Math.floor(kw);if(hash(i*7.1+j*13.7+s)>.84){const d=Math.hypot((ku-i-.5)*.5,(kw-j-.5)*.16);if(d<.034)q.l-=d<.014?.45:d>.025?.22:-.08;}};
// a board along x with worn (chamfered, paler) edges: foot's middle at p
const plank=(k,m,edge,p,[x,y,z],turn=0,shift=0)=>k.at(p,turn,()=>{const c=Math.min(.013,y*.3,z*.2),a=z/2,S=[[-a+c,0],[a-c,0],[a,c],[a,y-c],[a-c,y],[-a+c,y],[-a,y-c],[-a,c]],h=x/2;let w=0;
  for(let i=0;i<8;i++){const [z0,y0]=S[i],[z1,y1]=S[(i+1)%8],l=Math.hypot(z1-z0,y1-y0);k.face('plank',i&1?edge:m,[[-h,y0,z0],[h,y0,z0],[h,y1,z1],[-h,y1,z1]],[[shift,w],[shift+x,w],[shift+x,w+l],[shift,w+l]]);w+=l;}
  for(const s of[-1,1]){const P=S.map(q=>[s*h,q[1],q[0]]);if(s>0)P.reverse();k.face('plank end',m,P);}});
// ---- small ones for heaps, cheap enough for dozens
const bun=(k,r,p,size,turn,long=r.is(.5))=>{const rx=(long?.19:.125)*size,rz=(long?.075:.115)*size,h=.11*size,col=r.of(['#c08a46','#ab6e34','#cd9d58','#96592c']),pale=M(k,'#e0bf85','leather',null,'crumb'),s0=r()*9;
  const m=M(k,col,'wood',(u,w,q)=>{q.l+=(noise(u*30+s0,w*30)-.5)*.3;if(Math.abs(w)<rz*.6&&Math.abs((((u-w*.4)/(.075*size)+9.5)%1)-.5)<.09*(1-Math.abs(w)/rz)&&Math.abs(u)<rx*.75)q.m=pale;},'bun'+col+long);
  k.at(p,turn,()=>k.sheet('bun',m,4,8,(s,t)=>{const a=s*Math.PI,b=t*TAU,sn=Math.sin(a),c=Math.cos(a);return [Math.sin(b)*sn*rx,c>0?h*.3+h*.7*Math.pow(c,.7):h*.3*(1-Math.pow(-c,.5)),Math.cos(b)*sn*rz];},{closed:true,uv:(s,t)=>[Math.sin(t*TAU)*Math.sin(s*Math.PI)*rx,Math.cos(t*TAU)*Math.sin(s*Math.PI)*rz]}));};
// shared with street.js
globalThis.goodsParts={SEASON,snowM,snowOn,litter,onTop,onRound,grain,plank,bun,M,apple,heap,cabbage,fish,pot,handle,POTTERY,DYES,APPLE,FISH};
})();
