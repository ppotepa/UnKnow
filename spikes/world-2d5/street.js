'use strict';(()=>{
// ---------------------------------------------------------------- things of the street: each a whole solid, front toward +z
const {M,apple,heap,cabbage,fish,pot,handle,POTTERY,DYES,APPLE,FISH,SEASON,snowM,snowOn,litter,onTop,onRound,grain,plank,bun}=goodsParts;
const pick=(r,v,list)=>v==='any'?r.of(list):v;
const thing=(name,label,range,choose,make,outdoor=true)=>{if(outdoor)choose.season=['Season',null,SEASON];for(const n in choose)choose[n][1]??=choose[n][2][0];kindOf(name,{label,group:'things',range,choose,make});};

// ---- materials used all over
const WOODS={oak:'#8a6340',pine:'#a98258',weathered:'#8b7a66',dark:'#66482f'};
const wood=(k,tone='oak',age=0)=>{const col=blendc(WOODS[tone]||tone,'#857c6c',age*.7);return M(k,col,'wood',grain(col.charCodeAt(2)),'w');};
// the paler wood of a worn edge
const worn=(k,tone='oak',age=0)=>wood(k,blendc(blendc(WOODS[tone]||tone,'#857c6c',age*.7),'#dcc59c',.34),0);
// boards standing upright: grain goes up
const staves=(k,col,wide,seed=0)=>M(k,col,'wood',(u,w,q)=>TEX.wood({board:wide,grain:1.5,uneven:.16,seed})(w,u,q),'st'+wide+seed);
const iron=k=>M(k,'#59585a','metal',null,'iron');
const stone=(k,i=0)=>M(k,['#958e80','#857e72','#a39a88','#7d7a70'][i],'stone',TEX.rough({size:.11,much:.3,seed:i*7}),'s');
const rope=k=>M(k,'#a08a5e','cloth',(u,w,q)=>{if(((u*45+w*40)%1+1)%1<.3&&q.px<.01)q.l-=.2;},'rope');
const straw=k=>M(k,'#bd9d54','cloth',TEX.thatch({rows:.22,seed:3}),'straw');
const water=k=>M(k,'#435a5e','water',(u,w,q)=>{q.l+=(noise(u*9,w*14)-.5)*.2;},'water');
const disc=(k,name,m,y,R,n=16,x=0,z=0)=>k.face(name,m,Array.from({length:n},(_,i)=>{const a=i/n*TAU;return [x+Math.sin(a)*R,y,z+Math.cos(a)*R];}),Array.from({length:n},(_,i)=>{const a=i/n*TAU;return [Math.sin(a)*R,Math.cos(a)*R];}));
const hoop=(k,y,R,h=.035,sides=18)=>k.lathe('hoop',iron(k),[0,y,0],[[R-.004,0],[R+.008,0],[R+.008,h],[R-.004,h]],{sides});
// a round log from a to b: bark around, rings on both ends
const log=(k,a,b,R,sides=8,barkCol='#6e5338')=>{const bark=M(k,barkCol,'bark',(u,w,q)=>{q.l+=(noise(u*9,w*70)-.5)*.4*seenAt(.03,q.px)+(noise(u*3,w*14)-.5)*.2;},'bark'),
    cut=M(k,'#c19a68','wood',(u,w,q)=>{const d=Math.hypot(u,w);if((d/.02%1)<.3&&q.px<.007)q.l-=.18;if(d>R*.86)q.l-=.3;else q.l+=(noise(u*60,w*60)-.5)*.2;},'cut'+R.toFixed(2)),
    t=unit(sub(b,a)),s=unit(cross(t,Math.abs(t[1])>.9?[1,0,0]:[0,1,0])),n=cross(t,s);
  k.tube('log',bark,[a,b],R,{sides,cap:false});
  for(const [p,e] of[[a,-1],[b,1]]){const P=[],U=[];for(let i=0;i<sides;i++){const g=e*i/sides*TAU,x=Math.cos(g)*R,y=Math.sin(g)*R;P.push(add(p,add(mul(s,x),mul(n,y))));U.push([x,y]);}k.face('end',cut,P,U);}};
// a spoked wheel standing in the x-y plane, its axle along z, centre at the origin
const wheel=(k,R,spokes=10,tone='dark')=>{const w=wood(k,tone,.3),t=R*.13;k.at([0,0,0],[90,0,0],()=>{
    k.lathe('rim',w,[0,0,0],[[R-t,-.032],[R,-.032],[R,.032],[R-t,.032],[R-t,-.032]],{sides:20});
    k.lathe('tyre',iron(k),[0,0,0],[[R-.003,-.024],[R+.014,-.024],[R+.014,.024],[R-.003,.024]],{sides:20});
    k.lathe('hub',w,[0,0,0],[[0,-.085],[R*.11,-.085],[R*.17,-.04],[R*.17,.04],[R*.11,.085],[0,.085]],{sides:10});
    k.lathe('pin',iron(k),[0,0,0],[[0,-.105],[R*.05,-.1],[R*.05,.1],[0,.105]],{sides:8});});
  for(let i=0;i<spokes;i++){const a=(i+.5)/spokes*TAU;k.tube('spoke',w,[[Math.cos(a)*R*.14,Math.sin(a)*R*.14,0],[Math.cos(a)*(R-t*.8),Math.sin(a)*(R-t*.8),0]],[R*.045,R*.034],{sides:5,cap:false});}};
const loaves=(k,r,p)=>goods(k,'loaf',p,r.in(-35,35)+(r.is(.5)?90:0),r,{size:r.in(.8,1),cuts:r.is(.5)?3:2,shape:'any',bake:r.in(30,80)});

// ---------------------------------------------------------------- barrel
thing('barrel','Barrel',{tall:['Height',.95,.6,1.25,.05],girth:['Girth',50,0,100,1],hoops:['Hoops',4,2,6,1],age:['Age',30,0,100,1]},{holds:['Holds',null,['any','closed','water','apples','fish']],tone:['Wood',null,['any','oak','pine','dark','weathered']],pose:['Stands',null,['any','upright','lying']]},(k,d,r)=>{
  d={...d,holds:pick(r,d.holds,['closed','closed','water','apples','closed','fish']),tone:pick(r,d.tone,['oak','pine','dark','weathered'])};
  const lying=d.holds==='closed'&&pick(r,d.pose,['upright','upright','lying'])==='lying';
  const H=d.tall*r.in(.95,1.05),R=H*(.27+.11*d.girth/100)*r.in(.9,1.1),age=d.age/100,shade=blendc(WOODS[d.tone],r.is(.5)?'#4a3624':'#b89a70',r.in(0,.3)),w=staves(k,blendc(shade,'#857c6c',age*.6),TAU*R/18,r()*9|0),open=d.holds!=='closed',turn=r()*360;
  const rad=y=>R*(.82+.18*Math.sin(Math.PI*clamp(y/H,0,1)));
  const whole=fn=>{if(!lying)return k.at([0,0,0],turn,fn);const R1=rad(H/2);for(const x of[-H*.3,H*.3])for(const z of[-1,1])k.box('chock',wood(k,'dark',age),[x,0,z*R1*.62],[.09,R1*.34,.14],{taper:[1,.5]});k.at([H/2,R1+.008,0],[0,0,90],fn);if(d.season==='winter'){const th=r.in(.05,.08),f=v=>Math.pow(Math.max(0,1-v*v*v*v),.45);k.sheet('snow',snowM(k),6,10,(a,b)=>{const u=-Math.cos(b*Math.PI),v=-Math.cos(a*Math.PI),x=u*H*.4,q=rad(H/2+x)+.008+th*f(u)*f(v)*(.7+.6*noise(b*7,a*5));return [x,R1+.008+Math.cos(v*.85)*q,Math.sin(v*.85)*q];},{out:[0,1,0]});}else if(d.season!=='summer')onTop(k,r,d.season,[0,R1*2,0],H*.66,R*.5);};
  whole(()=>{
    k.lathe('barrel',w,[0,0,0],[[0,.03],[R*.77,.03],[R*.77,0],...[0,.17,.34,.5,.66,.83,1].map(t=>[rad(t*H),t*H]),[R*.75,H],[R*.74,H-.07]],{sides:18});
    const n=Math.round(d.hoops);for(let i=0;i<n;i++){const side=i<n/2?0:1,j=side?n-1-i:i,y=side?H-.09-j*H*.17:.05+j*H*.17;hoop(k,y+r.in(-.022,.022),Math.max(rad(y),rad(y+.035)));}
    if(!open){disc(k,'lid',M(k,blendc(WOODS[d.tone],'#3a2c20',.15),'wood',TEX.wood({board:R*.36,grain:1.5,seed:5}),'lid'),H-.045,R*.77,18);
      const ba=r()*TAU;if(r.is(.5))k.box('batten',wood(k,'dark',age),[0,H-.045,r.in(-.3,.3)*R],[R*1.25,.022,.06]);k.lathe('bung',wood(k,'dark'),[Math.sin(ba)*R*.4,H-.046,Math.cos(ba)*R*.4],[[0,0],[.03,0],[.026,.02],[0,.022]],{sides:8});}
    else{k.lathe('inside',M(k,'#5b432e','wood',null,'in'),[0,0,0],[[R*.74,H-.07],[R*.8,H*.55],[0,H*.55]],{sides:18});
      if(d.holds==='water'){disc(k,'water',water(k),H-.09,R*.775,18);if(r.is(.6))k.at([R*.25,H-.085,-R*.2],r()*360,()=>k.face('leaf',M(k,'#9b8a45','leaf',null,'float'),[[-.05,0,0],[0,0,-.028],[.055,0,0],[0,0,.03]]));}
      else{disc(k,'heap',M(k,d.holds==='apples'?'#6b3a2a':'#4d5654','leather',TEX.rough({size:.06,much:.4}),'heap'),H-.1,R*.775,18);
        if(d.holds==='apples'){const col=r.of(['red','mixed','green']);heap(14,R*.72,.043,H-.095,r,p=>apple(k,p,.043*r.in(.9,1.1),r.of(APPLE[col]),r));}
        else{const col=r.of(FISH);for(let i=0;i<5;i++){const a=i/5*TAU+r.in(-.3,.3);k.at([Math.sin(a)*R*.24,H-.075+i*.012,Math.cos(a)*R*.24],[r.in(-6,6),a/RAD+r.in(-25,25),r.in(-6,6)],()=>fish(k,r,R*1.1,col,.6));}}}}});
  if(!lying&&d.season!=='summer'){if(d.holds==='closed')onRound(k,r,d.season,[0,H-.045,0],R*.74);else if(d.holds==='water'&&d.season==='winter')disc(k,'ice',M(k,'#b9ccd4','water',TEX.rough({size:.08,much:.4}),'ice'),H-.08,R*.77,18);else litter(k,r,d.season,5,()=>[r.in(-.5,.5)*R,H-.08,r.in(-.5,.5)*R]);}});

// ---------------------------------------------------------------- crate
thing('crate','Crate',{long:['Length',.65,.4,1,.05],deep:['Depth',.45,.3,.7,.05],tall:['Height',.38,.2,.7,.02],gap:['Gaps',40,0,100,1]},{fill:['Holds',null,['any','empty','apples','cabbages','bottles','straw','shut']]},(k,d,r)=>{
  d={...d,fill:pick(r,d.fill,['empty','apples','cabbages','bottles','straw','shut'])};
  const L=d.long*r.in(.9,1.08),D=d.deep*r.in(.9,1.1),H=d.tall*r.in(.9,1.1),n=Math.max(2,Math.round(H/.12)),g=.004+.035*d.gap/100,h=(H-g*(n-1))/n,tone=r.of(['pine','oak','weathered','pine']),post=wood(k,tone==='oak'?'dark':'oak');
  k.at([0,0,0],r.in(-7,7),()=>{
    for(const x of[-1,1])for(const z of[-1,1])k.box('post',post,[x*(L/2-.028),0,z*(D/2-.028)],[.04,H-.004,.04]);
    for(let i=0;i<n;i++){const y=i*(h+g),m=()=>wood(k,blendc(WOODS[tone],r.is(.5)?'#4a3624':'#c7a87c',r.in(0,.18)));
      for(const s of[-1,1]){k.at([0,y,s*(D/2-.007)],[0,0,r.is(.08)?r.in(-3,3):r.in(-.7,.7)],()=>k.box('slat',m(),[r.in(-.006,.006),0,0],[L+r.in(-.012,.012),h,.014],{shift:r()*5}));k.box('slat',m(),[s*(L/2-.007),y+.001,0],[.012,h-.002,D-.03],{shift:r()*5});}}
    for(let i=0;i<4;i++)k.box('floor',post,[(i-1.5)*(L-.07)/4,.012,0],[(L-.07)/4-.008,.018,D-.035]);
    if(d.fill==='shut'){const w=(L+.02)/4;for(let i=0;i<4;i++)k.box('lid',wood(k,tone),[(i-1.5)*w,H,0],[w-.008,.022,D+.02],{shift:r()*5});for(const z of[-1,1])k.box('cleat',post,[0,H+.022,z*D*.3],[L,.014,.04]);onTop(k,r,d.season,[0,H+.04,0],L,D);}
    else if(d.fill!=='empty'){const bed=H*(d.fill==='bottles'?.02:.55),m=M(k,d.fill==='straw'?'#a88a48':'#57432e','cloth',TEX.thatch({rows:.09,seed:2}),'bed'+d.fill);
      if(d.fill!=='bottles')k.box('bed',m,[0,.03,0],[L-.04,Math.max(.02,bed-.03),D-.04]);
      const cols=(w,fn)=>{const nx=Math.max(1,Math.round((L-.06)/w)),nz=Math.max(1,Math.round((D-.06)/w));for(let i=0;i<nx;i++)for(let j=0;j<nz;j++)fn((i-(nx-1)/2)*(L-.07)/nx+r.in(-.012,.012),(j-(nz-1)/2)*(D-.07)/nz+r.in(-.012,.012));};
      if(d.fill==='apples'){const col=r.of(['red','mixed','yellow','green']);let n=0;cols(.11,(x,z)=>{if(n++<18)apple(k,[x,H-.095+r.in(-.01,.035),z],.048,r.of(APPLE[col]),r);});}
      else if(d.fill==='cabbages'){const col=r.of(['#5f7a45','#93a066']);let n=0;cols(.21,(x,z)=>{if(n++<4)k.at([x,bed-.04,z],r()*360,()=>cabbage(k,r,.085,col,3,n));});}
      else if(d.fill==='bottles')cols(.15,(x,z)=>goods(k,'bottle',[x,.03,z],r()*360,r,{tall:Math.min(.4,H+.08)*r.in(.85,1),sort:'any',wide:.095}));
      else for(let i=0;i<50;i++){const x=r.in(-.44,.44)*L,z=r.in(-.42,.42)*D,a=r()*TAU,y=bed+r.in(0,.03),l=r.in(.04,.1);k.tube('blade',straw(k),[[x,y,z],[clamp(x+Math.cos(a)*l,-L/2+.03,L/2-.03),y+r.in(-.015,.05),clamp(z+Math.sin(a)*l,-D/2+.03,D/2-.03)]],.0045,{sides:3,cap:false});}}
    if(d.fill!=='shut'){for(const s of[-1,1]){onTop(k,r,d.season,[0,H,s*(D/2-.01)],L,.04,.04);onTop(k,r,d.season,[s*(L/2-.01),H,0],.04,D-.08,.04);}if(d.fill!=='empty')onTop(k,r,d.season,[0,H-.06,0],L*.7,D*.65,.05);}});});

// ---------------------------------------------------------------- sack
const sackAt=(k,r,H,R,o)=>{const col=o.col,s0=r()*9,m=M(k,col,'cloth',(u,w,q)=>{q.l+=(noise(u*2.2+1,w*9)-.5)*.14+((((u*110)%1+1)%1<.4)!==(((w*110)%1+1)%1<.4)?.1:-.08)*seenAt(.012,q.px);if(Math.abs(u-.12)<.004)q.l-=.22;const c=noise(u*24+noise(w*4,u*3)*2,w*3);if(c<.3)q.l-=.24;else if(c>.72)q.l+=.14;},'sack'),fill=o.fill;
  // foot flat, belly heavy, then the neck: tied with a ruffle, or rolled open
  const prof=o.open?[[0,0],[.82,.004],[1.02,.12],[1.05,.3],[.98,.55],[.9,.72],[.88,.84],[.96,.86],[.93,.9],[.82,.86]]:[[0,0],[.82,.004],[1.02,.12],[1.06,.3],[.96,.52],[.76,.7],[.42,.83],[.24,.88],[.3,.93],[.46,1]];
  const lean=r.in(-.08,.08),fold=r.in(.08,.15),bend=(t,h)=>lean*R*h*h*3;
  k.sheet('sack',m,prof.length-1,22,(s,t)=>{const i=Math.round(s*(prof.length-1)),[pr,ph]=prof[i],a=t*TAU,low=ph<.5?1:1-fill*0,
      crease=1+(Math.sin(a*7+s0+ph*4)+.6*Math.sin(a*11-s0*2-ph*9))*fold*(.35*step(.05,.3,ph)+.65*step(.45,.85,ph))+(noise(Math.sin(a)*2+s0,Math.cos(a)*2+ph*5)-.5)*.2*step(.02,.3,ph),ruffle=!o.open&&i===prof.length-1?Math.sin(a*5+s0)*.035:0,sag=1+(1-fill)*.18*(ph<.35?1:-1)*step(.02,.2,ph);
    return [Math.sin(a)*R*pr*crease*sag*low+bend(a,ph),Math.max(0,ph*H*(ph>.4?.75+.25*fill:1)+ruffle*H),Math.cos(a)*R*pr*crease*sag*.86];},{closed:true,uv:(s,t)=>[t*TAU*R,prof[Math.round(s*(prof.length-1))][1]*H]});
  const top=.75+.25*fill;
  if(o.open){disc(k,'grain',M(k,o.what,'cloth',TEX.rough({size:.014,much:.5}),'grain'),H*.855*top,R*.8,18,bend(0,.86),0);
    for(let i=0;i<10;i++){const a=r()*TAU,q=r()*R*.55;k.ball('lump',M(k,o.what,'cloth',TEX.rough({size:.014,much:.5}),'grain'),[Math.sin(a)*q+bend(0,.86),H*.855*top,Math.cos(a)*q*.86],[R*.2,R*.1,R*.2],{rows:3,sides:6,to:.6});}}
  else{const y=H*.885*top,x=bend(0,.88);k.tube('tie',rope(k),Array.from({length:13},(_,i)=>{const a=i/12*TAU;return [x+Math.sin(a)*R*.27,y+Math.sin(a*2)*.005,Math.cos(a)*R*.24];}),.011,{sides:5,cap:false});
    disc(k,'mouth',M(k,blendc(col,'#4a3a26',.45),'cloth',null,'mouth'),H*.965*top,R*.4,12,bend(0,1),0);
    k.tube('end',rope(k),[[x,y,R*.25],[x+R*.12,y-H*.08,R*.42],[x+R*.1,y-H*.17,R*.55]],.008,{sides:4});}};
thing('sack','Sacks',{count:['How many',1,1,4,1],tall:['Height',.7,.4,1,.02],fill:['How full',80,20,100,1]},{neck:['Neck',null,['tied','open']],what:['Holds',null,['grain','flour','beans']]},(k,d,r)=>{
  const n=Math.round(d.count),what={grain:'#c7a557',flour:'#e0d6bd',beans:'#7c4a36'}[d.what];
  for(let i=0;i<n;i++){const H=d.tall*(i?r.in(.75,1.05):r.in(.88,1.1)),R=H*r.in(.24,.35),x=(i-(n-1)/2)*d.tall*.55,z=i%2?-d.tall*.22:d.tall*.08;
    k.at([x,0,z],r.in(-40,40),()=>sackAt(k,r,H,R,{fill:d.fill/100,open:d.neck==='open'&&(i===0||r.is(.4)),what,col:r.of(['#b19870','#a58a60','#bca57e','#97805c'])}));if(d.season==='winter'&&d.neck!=='open')onRound(k,r,d.season,[x,H*.9,z],R*.3);}});

// ---------------------------------------------------------------- basket: woven round stakes, a thick rim
const basketAt=(k,r,R,H,o)=>{const col=o.col,weft=(u,w,q)=>{const row=Math.floor(w/.022),x=u/.038+(row&1),f=x-Math.floor(x),fy=w/.022-row,f2=seenAt(.02,q.px);q.l+=((Math.floor(x)&1?.16:-.14)+(fy<.18?-.34:0)+(f<.1?-.25:0))*f2+(noise(u*9,w*40)-.5)*.2;},
    m=M(k,col,'wood',weft,'weave'),dark=M(k,blendc(col,'#2b1d10',.4),'wood',weft,'weavein'),rimM=M(k,blendc(col,'#4a3018',.25),'wood',(u,w,q)=>{if((((u*26+w*30)%1)+1)%1<.3&&q.px<.01)q.l-=.3;},'rim'),ov=o.oval;
  const wall=(name,mat,prof,sides=14)=>k.sheet(name,mat,prof.length-1,sides,(s,t)=>{const [pr,ph]=prof[Math.round(s*(prof.length-1))],a=t*TAU,wob=1+Math.sin(a*11)*.012+(noise(a*3,ph*9)-.5)*.04;return [Math.sin(a)*pr*R*ov*wob,ph*H,Math.cos(a)*pr*R*wob];},{closed:true,uv:(s,t)=>[t*TAU*R,prof[Math.round(s*(prof.length-1))][1]*H]});
  wall('basket',m,[[0,.02],[.7,0],[.84,.22],[.95,.6],[1,1]]);wall('inside',dark,[[.94,1],[.86,.55],[.72,.12],[0,.1]]);
  const ring=(y,s,rr)=>k.tube('rim',rimM,Array.from({length:15},(_,i)=>{const a=i/14*TAU;return [Math.sin(a)*R*s*ov,y,Math.cos(a)*R*s];}),rr,{sides:4,cap:false});
  ring(H,.975,.018);ring(.015,.72,.012);
  if(o.handle==='arch')k.tube('handle',rimM,Array.from({length:11},(_,i)=>{const a=(i/10-.5)*Math.PI;return [Math.sin(a)*R*ov*.98,H+Math.cos(a)*R*1.05,0];}),.016,{sides:6});
  if(o.handle==='ears')for(const s of[-1,1])k.tube('ear',rimM,Array.from({length:7},(_,i)=>{const a=i/6*Math.PI;return [s*(R*ov*.97+Math.sin(a)*R*.2),H-.01+Math.sin(a)*.025,-Math.cos(a)*R*.3];}),.013,{sides:5});};
thing('basket','Basket',{wide:['Width',.46,.28,.75,.02],tall:['Height',.24,.12,.5,.02],oval:['Oval',1.15,1,1.8,.05]},{handle:['Handle',null,['arch','ears','none']],fill:['Holds',null,['apples','eggs','bread','cabbages','cloth','empty']]},(k,d,r)=>{
  const R=d.wide/2,H=d.tall;if(d.season!=='summer')onTop(k,r,d.season,[0,H*.82,0],R*1.3*d.oval,R*1.1,.055);k.at([0,0,0],r.in(-20,20),()=>{basketAt(k,r,R,H,{oval:d.oval,handle:d.handle,col:r.of(['#a8804a','#96713f','#b8935a','#8a6a44'])});
    const f=d.fill;if(f==='empty')return;disc(k,'bed',M(k,f==='apples'?'#6d3b2a':'#b59c5e','cloth',TEX.rough({size:.05,much:.4}),'bed'+f),H*.62,R*.86,16);
    if(f==='apples'){const col=r.of(['red','mixed','yellow']);heap(9,R*.8,.047,H*.64,r,p=>apple(k,[p[0]*d.oval,p[1],p[2]],.047,r.of(APPLE[col]),r,true));}
    else if(f==='eggs'){const m=M(k,'#dbc6a0','leather',TEX.rough({size:.008,much:.2}),'egg');heap(14,R*.75,.03,H*.64,r,p=>k.ball('egg',m,[p[0]*d.oval,p[1]+.02,p[2]],[.027,.022,.021],{rows:5,sides:7}));}
    else if(f==='bread')for(let i=0;i<3;i++)k.at([(i-1)*R*.5*d.oval,H*.72+i%2*.035,r.in(-.02,.02)],[r.in(-12,12),90+r.in(-25,25),r.in(-10,10)],()=>goods(k,'loaf',[0,0,0],0,r,{shape:'long',size:clamp(R*3.6,.6,1),cuts:3}));
    else if(f==='cabbages')for(const s of[-1,1])k.at([s*R*.42*d.oval,H*.5,r.in(-.03,.03)],r()*360,()=>cabbage(k,r,R*.36,'#77914f',4,s+2));
    else goods(k,'cloth',[0,H*.63,0],r.in(-15,15),r,{long:R*1.5*d.oval,thick:clamp(R*.7,.1,.24),loose:0,colour:'any'});});});

// ---------------------------------------------------------------- bucket
const bucketAt=(k,r,R,H,o)=>{const w=staves(k,o.col,TAU*R/12,2);
  k.lathe('bucket',w,[0,0,0],[[0,.02],[R*.74,.02],[R*.74,0],[R*.82,0],[R,H],[R*.88,H],[R*.86,H-.02]],{sides:14});
  k.lathe('inside',M(k,'#5b432e','wood',null,'in'),[0,0,0],[[R*.86,H-.02],[R*.76,H*.12],[0,H*.12]],{sides:14});
  if(o.water)disc(k,'water',water(k),H*.82,R*.85,14);
  for(const t of[.14,.74])hoop(k,H*t,R*(.82+.18*(t+.08/H*0))+.004,.025,14);
  for(const s of[-1,1]){k.box('ear',w,[s*R*.935,H-.012,0],[.022,.07,.05]);}
  const up=o.up;k.tube('bail',iron(k),Array.from({length:11},(_,i)=>{const a=(i/10-.5)*Math.PI,out=Math.cos(a)*R*1.05;return [Math.sin(a)*R*.96+(i===0?-.016:i===10?.016:0),H+.04+(up?out:-out*.55),(up?0:Math.pow(Math.cos(a),.6)*R*1.14)];}),.006,{sides:5});
  if(up)k.tube('grip',wood(k,'pine'),[[-R*.3,H+.04+R*1.01,0],[R*.3,H+.04+R*1.01,0]],.014,{sides:6});};
thing('bucket','Bucket',{wide:['Width',.34,.22,.5,.02],tall:['Height',.32,.2,.5,.02],age:['Age',30,0,100,1]},{holds:['Holds',null,['water','nothing']],handle:['Handle',null,['up','down']]},(k,d,r)=>{
  if(d.season!=='summer'&&d.holds==='water')disc(k,'ice',M(k,d.season==='winter'?'#b9ccd4':'#9a7a3a','water',null,'ice'+d.season),d.tall*.84,d.wide*(d.season==='winter'?.41:.1),12);
  k.at([0,0,0],r.in(-45,45),()=>bucketAt(k,r,d.wide/2,d.tall*r.in(.96,1.04),{col:blendc(r.of(['#8a6340','#98734c','#74543a']),'#857c6c',d.age/140),water:d.holds==='water',up:d.handle==='up'}));});

// ---------------------------------------------------------------- bench
thing('bench','Bench',{long:['Length',1.5,.8,2.4,.05],tall:['Seat height',.46,.36,.55,.01],age:['Age',35,0,100,1]},{back:['Back',null,['any','plain','rails','none']],tone:['Wood',null,['any','oak','pine','dark','weathered']]},(k,d,r)=>{
  d={...d,back:pick(r,d.back,['plain','rails','none']),tone:pick(r,d.tone,['oak','pine','dark','weathered'])};
  const L=d.long*r.in(.95,1.05),H=d.tall,a=d.age/100,tone=blendc(WOODS[d.tone],r.is(.5)?'#4a3624':'#c0a078',r.in(0,.28)),w=wood(k,tone,a),legW=wood(k,blendc(WOODS[d.tone],'#3c2c1e',.2),a),D=.34;
  for(const [z,dz] of[[.088,D/2-.006],[-.088,D/2-.006]])k.at([r.in(-.02,.02),H-.055+r.in(-.004,.004)*a,z],[r.in(-2,2)*a,r.in(-.8,.8),r.in(-.7,.7)*a],()=>plank(k,w,worn(k,d.tone,a),[0,0,0],[L+r.in(-.09,.05),.055,dz],0,r()*4));
  const ends=L>1.7?[-1,0,1]:[-1,1];
  onTop(k,r,d.season,[0,H,0],L-.12,.34);if(d.back!=='none')onTop(k,r,d.season,[0,H+(d.back==='plain'?.345:.43-.03),-.215],L-.1,.05,.045);
  if(r.is(.4))for(const e of[-1,1]){k.beam('arm post',legW,[e*(L/2-.06),H,.13],[e*(L/2-.06),H+.22,.13],.05,.05,{up:[0,0,1]});k.beam('arm',w,[e*(L/2-.06),H+.235,-.2],[e*(L/2-.06),H+.235,.19],.07,.035);}
  for(const e of ends){const x=e*(L/2-.14);k.box('cross',legW,[x,H-.095,0],[.07,.04,D-.02]);
    for(const s of[-1,1])k.beam('leg',legW,[x+e*.05+r.in(-.012,.012),0,s*.16],[x,H-.07,s*.11],.065,.06,{up:[0,0,1]});
    k.beam('brace',legW,[x+e*.028,H*.33,-.14],[x+e*.028,H*.33,.14],.035,.045);}
  k.beam('stretcher',w,[-(L/2-.12),H*.33,0],[L/2-.12,H*.33,r.in(-.015,.015)],.035,.05);
  if(d.back!=='none'){const top=H+.43,posts=ends;for(const e of posts){const x=e*(L/2-.1);k.beam('upright',legW,[x,H-.14,-.185],[x,top,-.25],.055,.045,{up:[0,0,1]});k.box('knob',legW,[x,top-.006,-.251],[.07,.035,.06],{taper:.5});}
    if(d.back==='plain')for(const [y,h] of[[H+.15,.1],[H+.29,.11]]){const z=-.185-.065*(y-H+.14)/.57+.033;k.beam('board',w,[-L/2+.02,y+r.in(-.008,.008),z],[L/2-.02,y+r.in(-.008,.008),z],.022,h,{shift:r()*3});}
    else{const zAt=y=>-.185-.065*(y-H+.14)/.57;k.beam('rail',w,[-L/2+.03,top-.07,zAt(top-.07)+.032],[L/2-.03,top-.07+r.in(-.008,.008),zAt(top-.07)+.032],.02,.08);
      const n=Math.round(L/.16);for(let i=1;i<n;i++){const x=-L/2+i*L/n;k.beam('slat',w,[x,H-.02,-.15],[x+r.in(-.008,.008),top-.06,zAt(top-.06)+.03],.045,.016,{up:[0,0,1]});}}}});

// ---------------------------------------------------------------- well
thing('well','Well',{wide:['Width',1.5,1.1,2.2,.05],wall:['Wall height',.8,.55,1.1,.05],posts:['Post height',1.55,1.2,2,.05],age:['Age',45,0,100,1]},{roof:['Roof',null,['any','shingles','thatch','none']],bucket:['Bucket',null,['any','hanging','on the rim']]},(k,d,r)=>{
  d={...d,roof:pick(r,d.roof,['shingles','thatch','shingles','thatch','none']),bucket:pick(r,d.bucket,['hanging','on the rim'])};
  const R=d.wide/2,H=d.wall,T=.22,courses=Math.max(3,Math.round(H/.19)),ch=(H-.08)/courses,age=d.age/100,moss=M(k,'#6c7446','leaf',TEX.rough({size:.03,much:.5}),'moss');
  // courses of single stones, the joints never above one another; dark mortar behind
  for(let c=0;c<courses;c++){const n=Math.round(TAU*R/Math.max(.34,R*.45)),a0=(c%2)*.5+r.in(-.15,.15);for(let i=0;i<n;i++){const a=(i+a0)/n*360,w=TAU*(R-.04)/n*r.in(.86,.98),out=r.in(-.022,.022),h=ch*r.in(.9,1.03);
      k.at([0,c*ch,0],a,()=>k.box('stone',stone(k,r()*4|0),[0,0,R-T/2+out],[w,h,T*.8],{taper:[r.in(.9,.98),r.in(.9,1)],turn:r.in(-3,3)}));}}
  const mortar=M(k,'#6a6258','stone',TEX.rough({size:.05,much:.3}),'mortar');
  k.lathe('mortar',mortar,[0,0,0],[[R-.06,0],[R-.06,H-.08],[R-T+.02,H-.08],[R-T+.02,H*.1]],{sides:24});
  k.lathe('shaft',M(k,'#3d3a34','stone',TEX.stone({long:.24,high:.13}),'shaft'),[0,0,0],[[R-T+.02,H*.4],[R-T+.01,.04]],{sides:24});
  disc(k,'water',M(k,'#1f3436','water',(u,w,q)=>{q.l+=(noise(u*7,w*11)-.5)*.3;},'deep'),H*.42,R-T+.015,24);
  const cap=Math.round(TAU*R/.42);for(let i=0;i<cap;i++){const a=(i+r.in(-.08,.08))/cap*360;k.at([0,H-.085,0],a,()=>k.box('cap',stone(k,i%3===0?2:0),[0,r.in(0,.012),R-T/2+.01],[TAU*(R-.1)/cap*.93,.085,T+.09],{taper:[.95,.93],turn:r.in(-2,2)}));}
  for(let i=0;i<22*age;i++){const a=r()*TAU,y=r()*r()*H*.5;k.at([0,y+.05,0],a/RAD,()=>k.ball('moss',moss,[0,0,R+.004],[r.in(.04,.1),r.in(.015,.045),.022],{rows:4,sides:8,bump:v=>1+(noise(v[0]*4+i,v[1]*4)-.5)*.9}));}
  if(d.season!=='summer')for(let i=0;i<8;i++){const a=(i+.5)/8*TAU;k.at([Math.sin(a)*(R-T/2),H+.008,Math.cos(a)*(R-T/2)],a/RAD,()=>onTop(k,r,d.season,[0,0,0],R*.62,T,.055));}
  const w=wood(k,r.of(['dark','oak','weathered']),age*.6),px=R-.03,top=H+d.posts*.72,full=Math.max(top,H+.75);
  for(const s of[-1,1]){k.box('post',w,[s*(px+.11),0,0],[.11,full+.16,.11],{turn:r.in(-3,3)});k.beam('strut',w,[s*(px+.11),full-.3,0],[s*(px-.18),full+.09,0],.05,.05,{up:[0,0,1]});
    k.ball('foot',stone(k,1),[s*(px+.13),.085,0],[.13,.09,.13],{rows:4,sides:8,bump:v=>1+(noise(v[0]*3,v[2]*3)-.5)*.5});}
  const ay=H+d.posts*.42;log(k,[-px-.06,ay,0],[px+.06,ay,0],.085,10,'#8a6a48');
  k.beam('tie',w,[-px-.2,full+.12,0],[px+.2,full+.12,0],.09,.09);
  const ir=iron(k),ex=px+.19;k.tube('crank',ir,[[px,ay,0],[ex,ay,0],[ex,ay-.2,.06],[ex+.14,ay-.2,.06]],.017,{sides:6});k.tube('grip',wood(k,'pine'),[[ex+.035,ay-.2,.06],[ex+.13,ay-.2,.06]],.028,{sides:7});
  for(let i=0;i<6;i++){const x=-.13+i*.024;k.tube('coil',rope(k),Array.from({length:11},(_,j)=>{const a=j/10*TAU;return [x+j*.0022,ay+Math.cos(a)*.096,Math.sin(a)*.096];}),.012,{sides:5,cap:false});}
  if(d.bucket==='hanging'){const by=H+.06;k.tube('rope',rope(k),[[.0,ay,.096],[0,by+.5,.02],[0,by+.48,0]],.011,{sides:5});k.at([0,by,0],r.in(-30,30),()=>bucketAt(k,r,.15,.26,{col:'#7a5a3c',water:r.is(.5),up:true}));}
  else{const a=r.in(.5,.9),x=Math.sin(a)*(R-.1),z=Math.cos(a)*(R-.1);k.at([x,H+.014,z],r.in(-30,30),()=>bucketAt(k,r,.14,.25,{col:'#7a5a3c',water:true,up:false}));
    k.tube('rope',rope(k),[[.0,ay,.096],[x*.45,H+.2,z*.6],[x-.05,H+.27,z-.05],[x,H+.2,z]],.011,{sides:5});}
  if(d.roof!=='none'){const eave=full+.17,half=R*.78,rise=.42,slope=Math.atan2(rise,half)/RAD,len=Math.hypot(rise,half)+.1,wide=d.wide+.55,n=Math.round(wide/.17),thatch=d.roof==='thatch';
    for(const s of[-1,1]){k.beam('plate',w,[s*(px+.11),eave-.01,-half+.05],[s*(px+.11),eave-.01,half-.05],.07,.07);k.beam('king',w,[s*(px+.11),eave,0],[s*(px+.11),eave+rise-.02,0],.07,.07,{up:[0,0,1]});
      k.face('gable',staves(k,'#7d6048',.14,4),[[s*(px+.105),eave+.025,half-.12],[s*(px+.105),eave+rise-.04,0],[s*(px+.105),eave+.025,-half+.12]]);}
    for(const s of[-1,1])k.at([0,eave+rise+.02,0],[s*slope,0,0],()=>{
      if(thatch){const m=M(k,'#a88c50','cloth',(u,w,q)=>{TEX.thatch({rows:.19})(w,u,q);q.l+=(noise(u*24,w*3)-.5)*.4+(noise(u*3,w*9)-.5)*.3;},'roofst');k.sheet('thatch',m,6,14,(t,u)=>{const x=(u-.5)*wide,z=s*t*(len+.03+noise(u*14,s)*.07);return [x,.05+(1-t)*.03+Math.sin(u*31+s)*.008+(t>.99?-.045:0)+noise(u*9,t*5)*.035,z];},{uv:(t,u)=>[u*wide,t*len]});k.box('under',w,[0,-.01,s*len/2],[wide-.04,.035,len]);straws(k,r,120,()=>[[r.in(-.5,.5)*wide,.05,s*(len-.01+r.in(0,.06))],[0,-.6,s]],false);}
      else for(let row=0;row<4;row++)for(let i=0;i<n;i++){const z=s*(len*(row+.62)/4),m=wood(k,r.of(['#7c5c42','#6d5240','#8a6a4a','#75604c']),age*.5);
          k.at([(i-(n-1)/2)*wide/n+(row%2)*.04,.016+(3-row)*.012,z+r.in(-.012,.025)*s],[-s*2.5,r.in(-2,2),0],()=>k.box('shingle',m,[0,0,0],[wide/n-.012,.024,len/4+.07],{shift:r()*3}));}
      if(d.season==='winter')snowOn(k,r,[0,thatch?.11:.062,s*(len*.5+.01)],wide-.03,len+.02,r.in(.06,.085));else if(d.season!=='summer')litter(k,r,d.season,8,()=>[r.in(-.45,.45)*wide,thatch?.1:.06,s*r.in(.05,.95)*len]);});
    if(thatch)k.tube('ridge',straw(k),[[-wide/2,eave+rise+.07,0],[0,eave+rise+.08,0],[wide/2,eave+rise+.07,0]],.075,{sides:8});
    else k.beam('ridge',w,[-wide/2-.03,eave+rise+.085,0],[wide/2+.03,eave+rise+.085,0],.09,.07);}});

// ---------------------------------------------------------------- cloth roofs: stalls and shop awnings
const DYE={red:'#96423a',blue:'#466189',green:'#5a7550',ochre:'#b38539',plum:'#6d4767',undyed:'#bfae89'};
const VALANCE=['scallop','points','straight','uneven'];
// cloth from z0 (high, y0) to z1 (low, y1), sagging between its holds, with a valance; in winter snow lies on it
const roofCloth=(k,r,{cw,z0,z1,y0,y1,sag,col,weave,valance,season})=>{const dye=DYE[col],other=col==='undyed'?'#8a4a3a':'#d6c6a0',band=r.in(.17,.25),pale=M(k,other,'cloth',null,'pale'+col),
    aw=M(k,dye,'cloth',(u,v,q)=>{if(col==='undyed'){if(Math.abs(u)<cw*.13)q.m=pale;}else if(weave==='striped'&&Math.floor(u/band+.5)&1)q.m=pale;else if(weave==='edged'&&(Math.abs(u)>cw/2-.14||Math.abs(v-1.15)<.06))q.m=pale;q.l+=(noise(u*3,v*5)-.5)*.2+(noise(u*40,v*40)-.5)*.1*seenAt(.03,q.px);},'awn'+col+weave+band.toFixed(2)),
    at=(t,u)=>{const x=(u-.5)*cw,z=mix(z0,z1,t),hold=Math.sin(Math.PI*clamp((u-.07)/.86,0,1));return [x,mix(y0,y1,t)-sag*Math.sin(Math.PI*t)*hold+Math.sin(u*23)*.006*Math.sin(Math.PI*t),z];};
  k.sheet('awning',aw,7,18,at,{uv:(t,u)=>[(u-.5)*cw,t*1.2]});
  const n=Math.max(6,Math.round(cw/.2));for(let i=0;i<n;i++){const deep=valance==='uneven'?r.in(.07,.22):valance==='straight'?.15:valance==='points'?.2:.14;
    k.sheet('fringe',aw,2,4,(t,c)=>{const u=(i+c)/n,p=at(1,u),low=valance==='scallop'?.65+.35*Math.sin(Math.PI*c):valance==='points'?.35+.65*(1-Math.abs(c*2-1)):valance==='uneven'?1-.18*c:1;return [p[0],p[1]-t*deep*low,p[2]+t*(.014+Math.sin(u*40)*.012)];},{uv:(t,c)=>[(i+c)/n*cw-cw/2,1.2+t*.2]});}
  if(season==='winter'){const t=r.in(.05,.085),f=v=>Math.pow(Math.max(0,1-v*v*v*v),.45),s0=r()*9;k.sheet('snow',snowM(k),6,14,(a,b)=>{const p=at((1-Math.cos(a*Math.PI))/2,(1-Math.cos(b*Math.PI))/2);return [p[0],p[1]+.006+t*f(Math.cos(a*Math.PI))*f(Math.cos(b*Math.PI))*(.65+.7*noise(b*6+s0,a*5)),p[2]];},{out:[0,1,0]});}
  else if(season!=='summer')litter(k,r,season,16,()=>at(r.in(.05,.95),r.in(.04,.96)));};

// ---------------------------------------------------------------- market stall
const TRADES=['bread','vegetables','cloth','pots','fish'];
thing('stall','Market stall',{wide:['Width',2.4,1.6,3.4,.1],sag:['Sag of the awning',50,0,100,1],stock:['Stock',75,20,100,1]},{trade:['Trade',null,['any',...TRADES]],colour:['Awning',null,['any',...Object.keys(DYE)]],weave:['Weave',null,['any','striped','plain','edged']],front:['Counter front',null,['any','boards','drape','planks']]},(k,d,r)=>{
  const trade=pick(r,d.trade,TRADES),colour=d.colour==='any'?Object.keys(DYE)[((d.seed||1)*5+1)%6]:d.colour,weave=pick(r,d.weave,['striped','striped','plain','edged']),front=pick(r,d.front,['boards','drape','planks']),valance=r.of(VALANCE),
    W=d.wide*r.in(.93,1.08),D=.9,H=.86,w=wood(k,r.of(['oak','pine','weathered']),.3),edge=worn(k,'pine',.3),dk=wood(k,'dark',.3),px=W/2-.05,zf=.08,zb=-.58,hb=r.in(2.36,2.66),hf=hb-r.in(.18,.44);
  for(const s of[-1,1]){k.beam('post',dk,[s*px,0,zf],[s*px+r.in(-.025,.025),hf,zf],.075,.075,{up:[0,0,1]});k.beam('post',dk,[s*px,0,zb],[s*px+r.in(-.025,.025),hb,zb],.075,.075,{up:[0,0,1]});
    k.beam('side',dk,[s*px,hf-.04,zf],[s*px,hb-.04,zb],.05,.05,{over:.06});k.beam('brace',dk,[s*px,.2,.36],[s*px,H-.1,zb+.03],.03,.05);k.beam('leg',dk,[s*px,0,.4],[s*px,H-.06,.4],.07,.07,{up:[0,0,1]});}
  k.beam('front rail',dk,[-px,hf-.05,zf],[px,hf-.05,zf],.05,.05,{over:.08});k.beam('back rail',dk,[-px,hb-.05,zb],[px,hb-.05,zb],.05,.05,{over:.08});
  for(let i=0;i<3;i++)plank(k,w,edge,[r.in(-.015,.015),H-.05,(i-1)*D/3],[W+.08+r.in(-.05,.04),.05,D/3-.008],0,r()*5);
  const zs=D/2-.035;
  if(front==='boards'){const n=Math.round(W/.22);for(let i=0;i<n;i++){const bw=(W-.19)/n;k.box('skirt',wood(k,r.of(['#86633f','#6e5034','#93714a']),.2),[(i-(n-1)/2)*bw,r.in(.05,.12),zs+r.in(-.004,.004)],[bw-.014,H-.11-r.in(.02,.09),.02],{turn:r.in(-1,1)});}}
  else if(front==='planks')for(let i=0;i<4;i++)plank(k,w,edge,[r.in(-.02,.02),.1+i*.18,zs],[W-.1,.15,.025],r.in(-.4,.4),r()*5);
  else{const nm=r.of(Object.keys(DYE).filter(c=>c!==colour)),m=M(k,DYE[nm],'cloth',(u,v,q)=>{q.l+=(noise(u*5,v*2)-.5)*.2;if(v>.5&&v<.56)q.m=hem;},'drape'+nm),hem=M(k,'#d6c6a0','cloth',null,'hem');
    k.sheet('drape',m,5,24,(t,u)=>[(u-.5)*(W-.06),H-.04-t*(.62+.03*Math.sin(u*17)),D/2+.012+Math.sin(u*Math.PI*14)*.028*t]);}
  k.box('shelf',w,[0,.3,-.08],[W-.18,.03,D-.34]);
  roofCloth(k,r,{cw:W+.22,z0:zb-.1,z1:r.in(.2,.32),y0:hb+.09,y1:hf+.02,sag:.03+.14*d.sag/100*r.in(.6,1.4),col:colour,weave,valance,season:d.season});
  WARES[trade](k,r,{W,D,H,y:H,px,w,edge,dk,hb,hf,zb,zf,span:W-.16,n:m=>Math.max(1,Math.round(m*Math.min(1.2,d.stock/75))),cols:clamp(Math.round(W/.7),3,4)});
  // what stands beside it
  const s=r.is(.5)?1:-1,what=r.of(['crate','sack','barrel','basket','crate','sack']);k.at([s*(W/2+.33),0,r.in(-.2,.25)],r.in(-25,25),()=>{
    if(what==='sack')sackAt(k,r,r.in(.6,.75),.2,{fill:.85,open:r.is(.4),what:'#c7a557',col:r.of(['#b19870','#a58a60','#bca57e'])});
    else if(what==='barrel')smallCask(k,r,.22,.66);
    else if(what==='basket'){basketAt(k,r,.24,.3,{oval:1.1,handle:'ears',col:'#96713f'});if(d.season==='winter')onTop(k,r,d.season,[0,.3,0],.3,.3);}
    else{crateBox(k,r,.46,.36,.3,false);if(r.is(.6))k.at([r.in(-.04,.04),.3,0],r.in(-20,20),()=>crateBox(k,r,.38,.3,.24,false));onTop(k,r,d.season,[0,.56,0],.3,.24);}});});
// a plain crate and a small cask, for piles
const crateBox=(k,r,L,D,H,shut)=>{const m=wood(k,r.of(['pine','oak','weathered'])),dk=wood(k,'dark');for(const x of[-1,1])for(const z of[-1,1])k.box('post',dk,[x*(L/2-.026),0,z*(D/2-.026)],[.036,H-.004,.036]);
  for(let i=0;i<3;i++)for(const s of[-1,1]){k.box('slat',m,[0,i*H/3,s*(D/2-.007)],[L,H/3-.016,.014],{shift:r()*5});k.box('slat',m,[s*(L/2-.007),i*H/3+.001,0],[.012,H/3-.018,D-.03],{shift:r()*5});}
  if(shut)for(let i=0;i<3;i++)k.box('lid',m,[(i-1)*L/3,H,0],[L/3-.008,.022,D+.01],{shift:r()*5});else k.box('floor',dk,[0,.012,0],[L-.04,.018,D-.04]);};
const smallCask=(k,r,R,H)=>{k.lathe('barrel',staves(k,r.of(['#8a6340','#74543a','#97764c']),TAU*R/14,1),[0,0,0],[[0,0],[R*.8,0],[R*.93,H*.22],[R,H*.5],[R*.93,H*.78],[R*.8,H],[R*.72,H],[R*.72,H-.03],[0,H-.03]],{sides:14});for(const t of[.1,.3,.68,.88])hoop(k,H*t-.015,R*(.8+.2*Math.sin(Math.PI*clamp(t+(t>.5?.02:-.02),0,1))),.03,14);};

// ---- the wares, heaped, so that the trade is told from across the street
const lump=(k,m,p,rx,ry=rx,rows=4,sides=6)=>k.ball('ware',m,p,[rx,ry,rx],{rows,sides});
const flat=(c,key,kind='leather')=>k=>M(k,c,kind,TEX.rough({size:.02,much:.3}),key);
// places of a pile on a rectangle: rows on the board, then rows on the hollows above them
const pile=(n,w,dp,step,r,fn)=>{let done=0;for(let l=0;l<3&&done<n;l++){const nx=Math.max(1,Math.floor(w/step)-l),nz=Math.max(1,Math.floor(dp/step)-l);for(let j=0;j<nz;j++)for(let i=0;i<nx&&done<n;i++,done++)fn((i-(nx-1)/2)*step+r.in(-.012,.012),l*step*.55,(j-(nz-1)/2)*step+r.in(-.012,.012),done);}};
const WARES={
  bread(k,r,S){const c=S.cols,wd=S.span/c;for(let i=0;i<c;i++){const x=-S.span/2+(i+.5)*wd;
      if(i===1)k.at([x,S.y,0],r.in(-10,10),()=>{basketAt(k,r,.2,.2,{oval:1.15,handle:'ears',col:'#b8935a'});for(let j=0;j<S.n(6);j++)bun(k,r,[Math.sin(j*2.4)*.13*(j<5?1:.3),.14+(j>4?.08:0),Math.cos(j*2.4)*.1*(j<5?1:.3)],r.in(.58,.68),r()*180,false);});
      else{plank(k,S.w,S.edge,[x,S.y,.04],[wd-.05,.03,.66],0,r());pile(S.n(7),wd-.06,.6,.19,r,(px,py,pz)=>bun(k,r,[x+px,S.y+.03+py,.05+pz],r.in(.72,.86),(i&1?0:90)+r.in(-20,20),true));}}
    // long loaves standing in a trough at the back, and ring breads on strings
    k.box('rack',S.dk,[0,1.02,S.zb+.09],[S.span,.04,.14]);for(const s of[-1,0,1])k.box('rack leg',S.dk,[s*(S.span/2-.04),S.y,S.zb+.09],[.04,.17,.1]);
    for(let i=0;i<S.n(7);i++){const x=(i/(S.n(7)-1||1)-.5)*(S.span-.16);k.at([x,1.115,S.zb+.08],[r.in(48,62),r.in(-20,20),0],()=>bun(k,r,[0,0,0],r.in(.95,1.1),0,false));}
    for(let i=0;i<S.n(4);i++){const x=(i-(S.n(4)-1)/2)*.34,yy=S.hf-.36-r.in(0,.08),m=flat(r.of(['#b9803f','#a66c35']),'ring')(k);k.tube('string',rope(k),[[x,S.hf-.05,S.zf],[x,yy+.085,S.zf+.03]],.006,{sides:3,cap:false});
      k.tube('ringbread',m,Array.from({length:10},(_,j)=>{const a=j/9*TAU;return [x+Math.sin(a)*.07,yy+Math.cos(a)*.08,S.zf+.03];}),.03,{sides:5,cap:false});}},
  vegetables(k,r,S){const kinds=['green','carrot','apple','onion','red','turnip'],a=r()*6|0,c=S.cols,wd=S.span/c;
    for(let i=0;i<c+1;i++){const back=i===c,x=back?0:-S.span/2+(i+.5)*wd,what=kinds[(a+i)%6];
      if(back){k.box('rack',S.dk,[0,1.04,S.zb+.1],[S.span,.04,.2]);for(const s of[-1,1])k.box('rack leg',S.dk,[s*(S.span/2-.04),S.y,S.zb+.1],[.04,.19,.14]);
        for(let j=0;j<S.n(8);j++){const bx=(j/(S.n(8)-1||1)-.5)*(S.span-.2),m=(j&1)?flat('#c9a34a','squash')(k):flat('#b8622c','pumpkin')(k);k.ball('squash',m,[bx,1.08+.085,S.zb+.1],[.1,.085,.095],{rows:5,sides:9,bump:v=>1+Math.sin(Math.atan2(v[0],v[2])*8)*.06});}continue;}
      k.at([x,S.y,.05],0,()=>{const bw=wd-.04;for(const s of[-1,1]){k.box('lip',S.w,[0,0,s*.33],[bw,.07,.022]);k.box('lip',S.w,[s*(bw/2-.01),0,0],[.018,.066,.63]);}
        if(what==='carrot'){const m=flat('#c8682a','carrot')(k),g=M(k,'#5f7a3a','leaf',null,'ctop');pile(S.n(16),bw-.14,.5,.085,r,(px,py,pz,j)=>{const s=j&1?1:-1,p=[px,.03+py,pz-.08];k.tube('carrot',m,[p,[px+r.in(-.02,.02),p[1],p[2]+.17]],[.008,.032],{sides:5});if(j%2)k.face('top',g,[[px,p[1],p[2]+.17],[px-.05,p[1]+.06,p[2]+.27],[px+.04,p[1]+.02,p[2]+.3]]);});}
        else if(what==='green'||what==='red'){const col=what==='green'?'#6f9048':'#73486e',m=M(k,col,'leather',(u,w,q)=>{q.l+=(noise(u*30,w*30)-.5)*.35;},'cab'+what),lf=M(k,blendc(col,'#c9d29a',.25),'leaf',null,'cl'+what);
          pile(S.n(7),bw,.58,.18,r,(px,py,pz)=>{lump(k,m,[px,.08+py,pz],.085,.08,5,8);const g=r()*TAU;for(const e of[0,2.6])k.face('leaf',lf,[[px+Math.sin(g+e)*.04,py+.005,pz+Math.cos(g+e)*.04],[px+Math.sin(g+e-.7)*.11,py+.1,pz+Math.cos(g+e-.7)*.11],[px+Math.sin(g+e)*.1,py+.15,pz+Math.cos(g+e)*.1],[px+Math.sin(g+e+.7)*.11,py+.09,pz+Math.cos(g+e+.7)*.11]]);});}
        else{const [cols,rad]={apple:[['#a83a30','#b4532f','#c6a040'],.052],onion:[['#c08a3c','#a9702f','#cfa257'],.05],turnip:[['#d9cdb4','#8d5a82','#d9cdb4'],.056]}[what],ms=cols.map((c,j)=>flat(c,what+j)(k)),stalk=M(k,'#5f7a3a','leaf',null,'ctop');
          pile(S.n(17),bw-.04,.56,rad*2.05,r,(px,py,pz,j)=>{lump(k,ms[(j+(j/3|0))%3],[px,.03+rad+py*.95,pz],rad,rad*(what==='turnip'?1.15:.92));if(j%3===0)k.face('stalk',stalk,[[px-.006,.03+rad*1.9+py,pz],[px+.006,.03+rad*1.9+py,pz],[px+r.in(-.04,.04),.08+rad*2+py,pz+r.in(-.03,.03)]]);});}});}},
  cloth(k,r,S){const names=Object.keys(DYE),a=r()*6|0,nm=i=>names[(a+i)%6],bolt=i=>M(k,DYE[nm(i)],'cloth',TEX.cloth({seed:i}),'bolt'+nm(i)),core=M(k,'#8a6a44','wood',null,'core'),pale=M(k,'#d6c6a0','cloth',null,'hem');
    k.box('riser',S.dk,[0,S.y,S.zb+.14],[S.span,.1,.26]);
    // bolts standing in a row, unlike in height, a few leaning
    for(let i=0;i<S.n(11);i++){const x=(i/(S.n(11)-1||1)-.5)*(S.span-.15),h=r.in(.5,.72),R=r.in(.055,.078),m=bolt(i*5);k.at([x,S.y+.1,S.zb+.14+r.in(-.05,.05)],[r.in(-9,2),0,r.in(-6,6)],()=>{k.lathe('bolt',m,[0,0,0],[[0,0],[R,0],[R,h],[0,h]],{sides:9});k.lathe('core',core,[0,h,0],[[.018,0],[.014,.03],[0,.032]],{sides:6});if(i%3===0)k.lathe('band',pale,[0,h*.6,0],[[R+.004,0],[R+.004,.05]],{sides:9});});}
    // folded stuff in stacks, and a length let down over the edge
    const c=S.cols+1,wd=S.span/c;for(let i=0;i<c;i++){const x=-S.span/2+(i+.5)*wd;let y=S.y;for(let j=0;j<S.n(4);j++){const h=r.in(.035,.055);k.box('fold',bolt(i*2+j+1),[x+r.in(-.02,.02),y,-.02+r.in(-.02,.02)],[wd-.07-j*.015,h,.3-j*.012],{turn:r.in(-6,6),taper:.97});y+=h;}
      const m=bolt(i*3+2);k.lathe('roll',m,[x,S.y,.3],[[0,0],[0,0]],{sides:3});k.at([x+(wd-.1)/2,S.y+.065,.27],[0,0,90],()=>{k.lathe('roll',m,[0,0,0],[[0,0],[.065,0],[.065,wd-.1],[0,wd-.1]],{sides:10});});
      if(i%2===0)k.sheet('hang',m,5,6,(t,u)=>[x+(u-.5)*(wd-.14),t<.25?S.y+.13-t*.28:S.y+.06-(t-.25)*.62,t<.25?.3+t*.72:.48+Math.sin(u*9+i)*.022*t]);}
    for(const s of[-1,1]){const x=s*(S.px-.2),m=bolt(s+4),h=r.in(.6,.85);k.sheet('hanging',m,5,7,(t,u)=>[x+(u-.5)*.3*(1+t*.12),S.hf-.07-t*h,S.zf-.04+Math.sin(u*14+s)*.025*(.3+t)]);k.beam('bar',S.dk,[x-.18,S.hf-.06,S.zf-.04],[x+.18,S.hf-.06,S.zf-.04],.025,.025);}},
  pots(k,r,S){const glaze=Object.values(POTTERY),gm=c=>M(k,c,'leather',(u,w,q)=>{q.l+=(noise(u*18,w*18)-.5)*.16;},'g'+c),
      jug=(x,y,z,h,c)=>{const R=h*r.in(.25,.36),N=h*.15,m=gm(c);k.at([x,y,z],r.in(-70,70),()=>{k.lathe('jug',m,[0,0,0],[[0,0],[R*.7,0],[R,h*.34],[R*.68,h*.66],[N,h*.77],[N*1.25,h],[N*.8,h*.86],[0,h*.85]],{sides:7});k.tube('handle',m,[[N,h*.9,0],[R+h*.08,h*.78,0],[R*.95,h*.45,0]],h*.03,{sides:4,cap:false});});},
      bowls=(x,y,z,n,R,c)=>{for(let j=0;j<n;j++)k.lathe('bowl',gm(c),[x,y+j*R*.34,z],[[0,0],[R*.55,0],[R,R*.55],[R*.8,R*.5],[0,R*.2]],{sides:8});};
    for(const [y,z,h,m] of[[1.04,S.zb+.1,.3,7],[1.43,S.zb+.04,.21,7]]){k.box('rack',S.dk,[0,y-.035,z],[S.span,.035,.19]);for(let i=0;i<S.n(m);i++)jug((i/(S.n(m)-1||1)-.5)*(S.span-.2),y,z,h*r.in(.75,1.1),r.of(glaze));}
    for(const s of[-1,0,1])k.box('rack leg',S.dk,[s*(S.span/2-.02),S.y,S.zb+.03],[.035,.57,.035]);
    const c=S.cols*2;for(let i=0;i<c;i++){const x=-S.span/2+(i+.5)*S.span/c,col=r.of(glaze);if(i%2){bowls(x,S.y,-.05,S.n(3),.115,col);jug(x+r.in(-.03,.03),S.y,.26,r.in(.14,.2),r.of(glaze));}else{jug(x,S.y,-.08,r.in(.3,.4),col);bowls(x,S.y,.24,S.n(2),.13,r.of(glaze));}}
    for(const i of[0,2])k.at([(i-1)*S.span*.3,.33,-.05],r()*360,()=>jug(0,0,0,.34,r.of(glaze)));},
  fish(k,r,S){const c=S.cols,wd=S.span/c,cols=[r.of(FISH),r.of(FISH)],leaf=M(k,'#66773f','leaf',TEX.rough({size:.03,much:.5}),'fern');
    for(let i=0;i<c;i++){const x=-S.span/2+(i+.5)*wd;k.at([x,S.y+.07,.04],[9,0,0],()=>{const bw=wd-.035;k.box('board',S.w,[0,-.02,0],[bw,.02,.72]);for(const s of[-1,1])k.box('lip',S.w,[s*(bw/2-.01),0,0],[.02,.045,.72]);k.box('lip',S.w,[0,0,.35],[bw-.04,.05,.02]);
        for(let j=0;j<7;j++)k.face('frond',leaf,[[r.in(-.45,.2)*bw,.001+j*.0004,r.in(-.3,.3)],[r.in(-.1,.1)*bw,.002+j*.0004,r.in(-.32,.32)],[r.in(.2,.45)*bw,.001+j*.0004,r.in(-.3,.3)]]);
        for(let j=0;j<S.n(6);j++)k.at([(j%2?.02:-.02),.004+(j>4?.035:0),j>4?-.18+(j-5)*.22:-.27+j*.13],r.in(-7,7)+(j%2?180:0),()=>fish(k,r,Math.min(.42,wd*.78),cols[i&1],.5,true));});}
    k.box('block',S.dk,[0,S.y,-.37],[S.span,.04,.1]);
    const rod=S.hf-.2;k.beam('rod',S.dk,[-S.px,rod,S.zf],[S.px,rod,S.zf],.03,.03);
    for(let i=0;i<S.n(6);i++){const x=(i-(S.n(6)-1)/2)*Math.min(.3,S.span/S.n(6));k.tube('string',rope(k),[[x,rod,S.zf+.03],[x,rod-.07,S.zf+.035]],.005,{sides:3,cap:false});k.at([x,rod-.21,S.zf+.04],[0,0,90],()=>k.at([0,0,0],[90,0,0],()=>fish(k,r,.3,cols[i&1],.4,true)));}
    for(const s of[-1,1])k.at([s*S.px*.5,.33,-.05],r()*360,()=>bucketAt(k,r,.15,.24,{col:'#74543a',water:true,up:false}));}};
const mix3=(a,b,t)=>a.map((x,i)=>mix(x,b[i],t));

// ---------------------------------------------------------------- cart: two wheels, a bed between rails, shafts resting on the ground
const hayMat=k=>{const d=M(k,'#937a34','cloth',null,'hayd'),l=M(k,'#d9c276','cloth',null,'hayl');return M(k,'#b99b4c','cloth',(u,w,q)=>{const a=noise(u*7+w*22,w*3-u*5);if(a<.34)q.m=d;else if(noise(u*24-w*9,w*20+u*8)>.66)q.m=l;q.l+=(noise(u*34+w*12,w*9)-.5)*.55*seenAt(.03,q.px)+(noise(u*3,w*9)<.36?-.2:0);},'hay');};
// single straws: one thin triangle each, so that a thousand cost little
const straws=(k,r,n,at,ground=true)=>{const ms=['#cfb568','#a98f42','#dcc884'].map((c,i)=>M(k,c,'cloth',null,'blade'+i));for(let i=0;i<n;i++){const [p,out]=at(),l=r.in(.1,.26),q=add(p,mul(unit(add(out,[r.in(-.9,.9),r.in(-.5,.6),r.in(-.9,.9)])),l));if(ground)q[1]=Math.max(.006,q[1]);let e=cross(sub(q,p),[0,1,0]);e=mul(len(e)<1e-5?[1,0,0]:unit(e),.011);k.face('straw',ms[i%3],[sub(p,e),add(p,e),q]);}};
thing('cart','Cart',{long:['Length',1.7,1.3,2.3,.05],wheels:['Wheel size',.55,.4,.72,.01],sides:['Side height',.36,.2,.55,.02],age:['Age',40,0,100,1]},{load:['Load',null,['any','hay','sacks','barrels','none']]},(k,d,r)=>{
  d={...d,load:pick(r,d.load,['hay','sacks','barrels','none'])};
  const L=d.long*r.in(.95,1.05),R=d.wheels,Wd=r.in(.9,1),age=d.age/100,tone=r.of(['oak','pine','weathered','#7d4f3c','#5f6b58']),w=wood(k,tone,age),dk=wood(k,'dark',age),tip=L/2+1.25,pitch=Math.asin(clamp((R-.02)/tip,0,.6))/RAD;
  for(const s of[-1,1])k.at([s*(Wd/2+.13),R+.012,0],90+r.in(-2,2),()=>k.at([0,0,0],[0,0,r()*36],()=>wheel(k,R,10)));
  k.beam('axle',dk,[-Wd/2-.14,R,0],[Wd/2+.14,R,0],.085,.085);
  k.at([0,R,0],[pitch,0,0],()=>{const y=.11;
    for(const s of[-1,1]){k.beam('runner',dk,[s*(Wd/2-.06),.075,-L/2],[s*(Wd/2-.06),.075,L/2],.08,.07);k.beam('shaft',w,[s*(Wd/2-.1),.06,L/2-.3],[s*.3,.0,tip],.07,.065);}
    k.beam('bar',dk,[-.34,.012,tip-.1],[.34,.012,tip-.1],.045,.045);
    const n=6;for(let i=0;i<n;i++)k.box('floor',w,[(i-(n-1)/2)*Wd/n,y,r.in(-.012,.012)],[Wd/n-.01,.035,L+r.in(-.04,.02)],{shift:r()*5});
    for(const s of[-1,1]){const x=s*(Wd/2);for(let i=0;i<4;i++){const z=-L/2+.05+i*(L-.1)/3;k.beam('stanchion',dk,[x,y-.02,z],[x+s*.05,y+d.sides+.07,z],.045,.045,{up:[0,0,1]});}
      for(const t of[.45,.98])k.beam('rail',w,[x+s*(.012+.046*t),y+d.sides*t,-L/2],[x+s*(.012+.046*t),y+d.sides*t+r.in(-.012,.012)*age,L/2],.028,.075);
      k.box('end',w,[0,y+.035,s*(L/2-.015)],[Wd-.03,d.sides*(s>0?.65:.4),.03]);}
    const fy=y+.035;
    for(const s of[-1,1])onTop(k,r,d.season,[s*(Wd/2+.058),y+d.sides+.035,0],.06,L-.1,.045);
    if(d.season!=='summer'){if(d.load==='none')onTop(k,r,d.season,[0,fy,0],Wd-.1,L-.1);}
    if(d.load==='hay'){const hx=Wd/2+.01,hz=L/2-.04,top=(d.sides+.36)*r.in(.82,1.2),h0=r()*9,off=r.in(-.2,.2);const P=(s,t)=>{const a=t*TAU,c=Math.cos((1-s)*Math.PI/2),si=Math.sin((1-s)*Math.PI/2),sq=v=>Math.sign(v)*Math.pow(Math.abs(v),.6),j=1+(noise(Math.sin(a)*4+s*7+h0,Math.cos(a)*4)-.5)*.42*(s>.02?1:0);
          return [sq(Math.sin(a))*Math.pow(si,.5)*hx*j*(s>.55?1.12:1),fy+c*top*(1+(noise(Math.sin(a)*2+h0,s*5)-.5)*.3*si)*(1+off*Math.cos(a)*si),sq(Math.cos(a))*Math.pow(si,.5)*hz*j];};
      k.sheet('hay',hayMat(k),10,22,P,{closed:true});
      if(d.season==='winter'){const th=r.in(.05,.08);k.sheet('snow',snowM(k),5,18,(a,b)=>{const p=P(.6+.4*a,b),e=step(0,.4,a)*(.7+.6*noise(b*17,a*6));return [p[0],p[1]+th*e+.012,p[2]];},{closed:true,out:[0,1,0]});}else if(d.season!=='summer')litter(k,r,d.season,10,()=>P(r.in(.6,.95),r()));straws(k,r,480,()=>{const p=P(r.in(.1,1),r());return [p,unit([p[0],.3,p[2]*.5])];});}
    else if(d.load==='sacks')for(let i=0;i<6;i++){const up=i>3,x=up?0:(i%2?.22:-.22),z=up?(i-4.5)*.5:(i<2?-L*.2:L*.18);
        k.at([x+r.in(-.03,.03),fy+(up?.33:0),z],r.in(-90,90),()=>{sackAt(k,r,up?.42:.55,.19,{fill:.85,open:false,what:'#c7a557',col:r.of(['#b19870','#a58a60','#bca57e'])});if(up||i<2)onRound(k,r,d.season,[0,(up?.42:.55)*.9,0],.09);});}
    else if(d.load==='barrels')for(const [x,z] of[[-.22,-L*.24],[.22,-L*.18],[-.02,L*.2]])k.at([x,fy,z],r()*360,()=>{k.lathe('barrel',staves(k,r.of(['#8a6340','#74543a']),.072,1),[0,0,0],[[0,0],[.17,0],[.2,.16],[.215,.3],[.2,.44],[.17,.6],[.15,.6],[.15,.56],[0,.56]],{sides:14});hoop(k,.08,.19,.03,14);hoop(k,.46,.19,.03,14);onRound(k,r,d.season,[0,.56,0],.15);});
    else for(let i=0;i<18;i++)k.tube('chaff',straw(k),[[r.in(-.4,.4),fy+.006,r.in(-L/2+.1,L/2-.1)],[r.in(-.4,.4),fy+.008,r.in(-L/2+.1,L/2-.1)*.9]].map((p,j,a)=>j?add(a[0],mul(unit(sub(p,a[0])),.11)):p),.004,{sides:3,cap:false});});});

// ---------------------------------------------------------------- lantern on a post
thing('lantern','Lantern post',{flicker:['Flicker',0,0,7,1],tall:['Height',2.5,1.8,3.2,.05],arm:['Arm',.45,.3,.7,.02],size:['Lantern size',1,.7,1.4,.05]},{lit:['Lit',null,['yes','no']],post:['Post',null,['oak','dark','stone footed']],shape:['Glass',null,['square','round']]},(k,d,r)=>{
  const H=d.tall*r.in(.96,1.04),A=d.arm*r.in(.9,1.12),s=d.size*r.in(.94,1.06),w=wood(k,blendc(WOODS[d.post==='oak'?'oak':'dark'],r.is(.5)?'#857c6c':'#4a3624',r.in(0,.4)),.3),ir=iron(k),yaw=r.in(-5,5),lx=A,top=H-.12,h=.27*s,half=.095*s,y0=top-.1-h-.05*s;
  k.at([0,0,0],yaw,()=>{
    k.beam('post',w,[0,0,0],[r.in(-.012,.012),H,0],.11,.11,{up:[0,0,1]});onTop(k,r,d.season,[0,H+.048,0],.08,.08,.05);k.box('cap',w,[0,H,0],[.15,.05,.15],{taper:.4});
    if(d.post==='stone footed')k.box('foot',stone(k,0),[0,0,0],[.3,.24,.3],{taper:.8,turn:12});else for(let i=0;i<5;i++){const a=i*1.3+r();k.ball('stone',stone(k,i%4),[Math.sin(a)*.1,.045,Math.cos(a)*.1],[.07,.05,.06],{rows:4,sides:7});}
    k.tube('arm',ir,[[.03,top,0],[lx,top,0],[lx+.05,top+.015,0],[lx+.055,top+.05,0],[lx+.025,top+.062,0]],.017,{sides:6});
    k.tube('scroll',ir,Array.from({length:12},(_,i)=>{const t=i/11;return [.05+(lx*.72)*t,top-.34*(1-t)*(1-t)-Math.sin(t*Math.PI*2)*.03,0];}),.011,{sides:5});
    for(const y of[top,top-.34])k.box('collar',ir,[0,y-.025,0],[.128,.05,.128]);
    k.tube('hook',ir,[[lx,top,0],[lx,top-.1,0]],.008,{sides:5});
    k.at([lx,y0,0],r.in(-20,20),()=>{const sides=d.shape==='round'?8:4,pt=(i,rr,y)=>{const a=(i+.5)/sides*TAU;return [Math.sin(a)*rr,y,Math.cos(a)*rr];},R0=half*(sides===4?1.1:.95),R1=R0*1.22;
      k.lathe('base',ir,[0,0,0],[[0,-.025*s],[.02*s,-.02*s],[R0*1.15,0],[R0*1.15,.022*s],[0,.022*s]],{sides:8});
      const lit=d.lit!=='no',glass=M(k,lit?'#e8b860':'#6f6a58',lit?'glow':'glass',(u,v,q)=>{q.l+=(noise(u*25,v*25)-.5)*.16;},'glass',lit?{glow:.75}:{});
      for(let i=0;i<sides;i++){k.face('glass',glass,[pt(i,R0*.93,.022*s),pt(i+1,R0*.93,.022*s),pt(i+1,R1*.93,h),pt(i,R1*.93,h)]);k.beam('rib',ir,pt(i,R0,.02*s),pt(i,R1,h),.016*s,.016*s);k.beam('ledge',ir,pt(i,R1,h),pt(i+1,R1,h),.018*s,.018*s);}
      k.lathe('hat',ir,[0,h,0],[[0,.004],[R1*1.32,0],[R1*.55,.07*s],[R1*.2,.085*s],[R1*.22,.11*s],[0,.125*s]],{sides:8});
      onRound(k,r,d.season,[0,h+.04*s,0],R1*1.1);k.tube('ring',ir,[[0,h+.11*s,0],[0,h+.155*s,0]],.008,{sides:5});
      k.tube('candle',M(k,'#dccb9d','leather',null,'wax'),[[0,.022*s,0],[0,.09*s,0]],.022*s,{sides:7});
      if(!lit)return;const p=d.flicker/8*TAU,lx2=.006*Math.sin(p),tall=1+.16*Math.sin(p*2+1);k.tube('flame',M(k,'#ffd27a','glow',null,'flame',{glow:1}),[[0,.095*s,0],[lx2*.4,(.095+.03*tall)*s,0],[.003+lx2,(.095+.08*tall)*s,0]],[.008,.022*s,.001],{sides:7});
      // the light is just outside the glass, so that its own frame does not shut it in
      k.lamp([0,-.06,0],{reach:7,strength:1.15,when:'night'});});});});


// ---- a board with a slanted, broken or pointed top, its foot at the origin
const pale=(k,m,w,h,t,tipL,tipR,point)=>{const a=w/2,P=point?[[-a,0],[a,0],[a,h-tipR],[0,h],[-a,h-tipL]]:[[-a,0],[a,0],[a,h-tipR],[-a,h-tipL]],n=P.length;
  for(const s of[1,-1]){const Q=P.map(p=>[p[0],p[1],s*t/2]);if(s<0)Q.reverse();k.face('pale',m,Q,Q.map(p=>[p[1],p[0]]));}
  for(let i=0;i<n;i++){const p=P[i],q=P[(i+1)%n];k.face('edge',m,[[p[0],p[1],-t/2],[q[0],q[1],-t/2],[q[0],q[1],t/2],[p[0],p[1],t/2]]);}};
thing('fence','Fence',{long:['Length',3,1,6,.25],tall:['Height',1,.6,1.6,.05],age:['Age',45,0,100,1]},{sort:['Sort',null,['any','pales','rails','wattle']]},(k,d,r)=>{
  d={...d,sort:pick(r,d.sort,['pales','rails','wattle'])};
  const L=d.long,H=d.tall,age=d.age/100,tone=()=>wood(k,blendc(WOODS[r.of(['oak','weathered','pine'])],'#80786a',age*.6),age*.5),post=wood(k,'dark',age),n=Math.max(1,Math.round(L/1.5)),step=L/n;
  if(d.sort==='wattle'){const m=k_=>M(k,['#8a6c48','#76593b','#9a7b52','#6b5138'][k_],'bark',(u,w,q)=>{q.l+=(noise(u*25,w*90)-.5)*.3*seenAt(.03,q.px)+(noise(u*3,w*9)-.5)*.2;},'withy'+k_),ns=Math.max(3,Math.round(L/.34)),gap=L/ns;
    for(let i=0;i<=ns;i++){const x=-L/2+i*gap,h=H*r.in(.95,1.12);k.tube('stake',post,[[x,0,0],[x+r.in(-.02,.02),h*.6,r.in(-.01,.01)],[x+r.in(-.04,.04),h,r.in(-.03,.03)*age]],[.032,.028,.022],{sides:6});}
    const rows=Math.floor((H-.08)/.052);for(let j=0;j<rows;j++){const miss=j>rows-3&&r.is(age*.6),x0=-L/2-r.in(0,.08),x1=miss?r.in(-L/4,L/4):L/2+r.in(0,.08);
      k.tube('withy',m(r()*4|0),Array.from({length:ns*2+3},(_,i)=>{const x=mix(x0,x1,i/(ns*2+2)),ph=(x+L/2)/gap;return [x,.07+j*.052+r.in(-.008,.008),Math.sin((ph+.5+(j&1))*Math.PI)*.04];}),r.in(.019,.027),{sides:4});}}
  else{for(let i=0;i<=n;i++){const x=-L/2+i*step,z=d.sort==='pales'?-.065:0,h=H*(d.sort==='pales'?.95:1.05)*r.in(.95,1.05),lx=r.in(-.05,.05)*age,lz=r.in(-.04,.04)*age;
      k.beam('post',post,[x,0,z],[x+lx,h,z+lz],.1,.09,{up:[0,0,1]});onTop(k,r,d.season,[x+lx,h,z+lz],.1,.09,.06);}
    if(d.sort==='pales'){for(const y of[H*.22,H*.7])for(let i=0;i<n;i++){const x=-L/2+i*step;k.beam('rail',post,[x,y+r.in(-.02,.02),-.012],[x+step,y+r.in(-.02,.02),-.012],.03,.075);onTop(k,r,d.season,[x+step/2,y+.04,-.012],step-.1,.04,.035);}
      const c=Math.round(L/.14),w=L/c;for(let i=0;i<c;i++){const gone=r.is(age*.14),broke=!gone&&r.is(age*.18),x=-L/2+(i+.5)*w;if(gone)continue;
        k.at([x,r.in(.03,.07),.018+r.in(-.003,.003)],[r.in(-3,3)*age,r.in(-5,5)*age,r.in(-5,5)*age+(r.is(age*.08)?r.in(-14,14):0)],()=>pale(k,tone(),w*r.in(.62,.82),(H-.07)*(broke?r.in(.45,.75):r.in(.93,1.03)),.022,broke?r.in(0,.15):.06,broke?r.in(0,.15):.06,!broke));}}
    else{for(const y of[H*.34,H*.62,H*.9])for(let i=0;i<n;i++){const x=-L/2+i*step,z=(i&1?.058:-.058);if(r.is(age*.12)){log(k,[x+.03,y,z],[x+step*r.in(.55,.8),.05,z+.14],.04,6,'#806448');continue;}
          log(k,[x-.08,y+r.in(-.035,.035),z],[x+step+.08,y+r.in(-.035,.035),z],r.in(.034,.047),6,r.of(['#806448','#6e5640','#8c7052']));if(y>H*.85)onTop(k,r,d.season,[x+step/2,y+.04,z],step-.06,.07,.05);}}}
  if(d.season!=='summer'&&d.sort!=='rails')onTop(k,r,d.season,[0,d.sort==='wattle'?H*.93:H*.9,d.sort==='wattle'?0:.02],L,.07,.045);});

thing('woodpile','Woodpile',{long:['Length',1.6,.8,3,.1],tall:['Height',.9,.4,1.5,.05],logs:['Log thickness',.085,.06,.13,.005]},{roof:['Cover',null,['boards','none']],timber:['Wood',null,['mixed','birch','oak','pine']]},(k,d,r)=>{
  const L=d.long,H=d.tall,R=d.logs,len=.5,w=wood(k,'dark',.4);
  for(const z of[-len*.3,len*.3])log(k,[-L/2-.04,.045,z],[L/2+.04,.045,z],.045,6,'#5f4a35');
  let y=.09+R*.9;for(let row=0;y+R*.6<H;row++,y+=R*1.72){const n=Math.floor((L-.06)/(R*2.02))-(row&1),x0=-(n-1)*R*1.01;
    for(let i=0;i<n;i++){if(y>H-R*2.6&&r.is(.25))continue;const kind=d.timber==='mixed'?r.of(['birch','oak','pine','oak']):d.timber,z=r.in(-.04,.04),rr=R*r.in(.82,1.04),x=x0+i*R*2.02+r.in(-.01,.01);
      log(k,[x,y+r.in(-.01,.01),-len/2+z],[x+r.in(-.012,.012),y+r.in(-.01,.01),len/2+z],rr,7,{birch:'#c9c0ad',oak:'#6b5036',pine:'#8c5f3d'}[kind]);}}
  for(const s of[-1,1])for(const z of[-len*.3,len*.3])k.beam('post',w,[s*(L/2+.01),0,z],[s*(L/2+.03),H+.04,z],.055,.055,{up:[0,0,1]});
  if(d.roof==='boards')k.at([0,H+.09,0],[9,0,0],()=>{for(const s of[-1,1])k.box('batten',w,[s*(L/2+.02),-.04,0],[.06,.04,len+.06]);const n=Math.round((L+.2)/.16);for(let i=0;i<n;i++)k.box('board',wood(k,r.of(['weathered','oak']),.5),[(i-(n-1)/2)*(L+.22)/n,.002*(i&1),r.in(-.03,.03)],[(L+.22)/n-.008,.025,len+.2],{turn:r.in(-1.5,1.5)});onTop(k,r,d.season,[0,.027,0],L+.2,len+.18);});
  else onTop(k,r,d.season,[0,H-R,0],L-.1,len-.04);
  for(let i=0;i<5;i++){const x=r.in(-L/2,L/2),z=len/2+r.in(.08,.3),a=r.in(-.6,.6);log(k,[x,.028,z],[x+Math.cos(a)*.22,.028,z+Math.sin(a)*.22],.028,5,'#9a7048');}});

thing('chopping','Chopping block',{wide:['Block width',.46,.3,.65,.02],tall:['Block height',.46,.3,.65,.02],split:['Split logs',7,0,14,1]},{axe:['Axe',null,['in the block','leaning']]},(k,d,r)=>{
  const R=d.wide/2,H=d.tall;if(d.season==='winter')k.at([-R*.35,0,0],0,()=>onRound(k,r,d.season,[0,H,0],R*.55));else if(d.season!=='summer')onRound(k,r,d.season,[0,H,0],R);log(k,[0,0,0],[r.in(-.02,.02),H,r.in(-.02,.02)],R,14,'#63492f');
  for(let i=0;i<4;i++){const a=r()*TAU;k.tube('root',M(k,'#63492f','bark',null,'root'),[[Math.sin(a)*R*.8,H*.2,Math.cos(a)*R*.8],[Math.sin(a)*R*1.25,R*.075,Math.cos(a)*R*1.25]],[R*.2,R*.06],{sides:5});}
  const helve=wood(k,'pine'),steel=M(k,'#77797b','metal',null,'steel');
  // the axe in its own frame: the edge at the origin pointing down, the helve going up and away along +x
  const axe=()=>{const P=[[-.045,0],[.045,0],[.028,.07],[.033,.125],[-.033,.125],[-.028,.07]];for(const s of[1,-1]){const Q=P.map(p=>[p[0],p[1],s*(p[1]<.01?.002:p[1]<.1?.012:.022)]);if(s<0)Q.reverse();k.face('axe',steel,Q);}
    for(let i=0;i<6;i++){const p=P[i],q=P[(i+1)%6],z=y=>y<.01?.002:y<.1?.012:.022;k.face('axe edge',steel,[[p[0],p[1],-z(p[1])],[q[0],q[1],-z(q[1])],[q[0],q[1],z(q[1])],[p[0],p[1],z(p[1])]]);}
    k.tube('helve',helve,[[-.04,.095,0],[.18,.11,0],[.42,.098,0],[.6,.115,0],[.65,.1,0]],[.019,.017,.016,.022,.018],{sides:7});};
  if(d.axe==='in the block')k.at([0,H-.03,0],r.in(-25,25),()=>k.at([0,0,0],[0,0,26],axe));
  else k.at([R+.2,0,r.in(-.05,.1)],0,()=>k.at([0,.075,0],[0,0,73],axe));
  // split quarters: two flat pale sides and a round back of bark
  const cut=M(k,'#c9a36e','wood',TEX.wood({grain:2,seed:8}),'split'),bark=M(k,'#63492f','bark',TEX.rough({size:.02,much:.4}),'sbark');
  const quarter=(len,rr)=>{const a=(t)=>[Math.sin((t-.5)*1.9)*rr,Math.cos((t-.5)*1.9)*rr-rr*.45],c=[0,-rr*.45],l=a(0),h=a(1),z=len/2;
    k.sheet('bark',bark,1,5,(s,t)=>[...a(t),(s-.5)*len]);for(const [p,q] of[[c,l],[h,c]])k.face('split',cut,[[p[0],p[1],-z],[q[0],q[1],-z],[q[0],q[1],z],[p[0],p[1],z]]);
    for(const s of[-1,1]){const E=[c,l,a(.2),a(.4),a(.6),a(.8),h].map(p=>[p[0],p[1],s*z]);if(s>0)E.reverse();k.face('end',cut,E);}};
  for(let i=0;i<d.split;i++){const a=(i/Math.max(1,d.split))*4.4+1+r.in(-.25,.25),q=R+.22+r.in(0,.24)+(i%3)*.08,rr=r.in(.085,.12);
    const roll=r.of([180,180,125,-125,0]);k.at([Math.sin(a)*q,rr*(roll?.64:.46)+.004,Math.cos(a)*q],[0,r()*360,roll+r.in(-6,6)],()=>quarter(r.in(.26,.36),rr));}
  for(let i=0;i<14;i++){const a=r()*TAU,q=R+r.in(.03,.45);k.at([Math.sin(a)*q,.006,Math.cos(a)*q],r()*360,()=>k.face('chip',cut,[[-.03,0,-.012],[-.02,0,.015],[.035,.004,.006],[.02,0,-.015]]));}});

thing('notice','Notice board',{wide:['Width',1.15,.7,1.8,.05],papers:['Papers',7,0,14,1],age:['Age',40,0,100,1]},{roof:['Roof',null,['gabled','flat','none']]},(k,d,r)=>{
  const W=d.wide,age=d.age/100,post=wood(k,'dark',age*.5),top=1.78,y0=.95,h=top-y0;
  for(const s of[-1,1]){k.beam('post',post,[s*(W/2+.05),0,0],[s*(W/2+.05),top+.14,0],.1,.1,{up:[0,0,1]});k.beam('strut',post,[s*(W/2+.05),.02,-.3],[s*(W/2+.05),.6,-.04],.05,.05);k.beam('sill',post,[s*(W/2+.05),.025,-.34],[s*(W/2+.05),.025,.14],.07,.05);}
  const n=Math.round(h/.17);for(let i=0;i<n;i++)k.box('board',wood(k,r.of(['oak','weathered','pine']),age*.4),[r.in(-.004,.004),y0+i*h/n,0],[W,h/n-.008,.035],{shift:r()*4});
  for(const y of[y0-.03,top])k.box('frame',post,[0,y,0],[W+.02,.04,.07]);
  const ink=M(k,'#55463a','paper',null,'ink'),nail=iron(k);
  for(let i=0;i<d.papers;i++){const pw=r.in(.13,.23),ph=r.in(.16,.3),cols=Math.max(1,Math.floor(W/.27)),x=clamp(-W/2+.17+(i%cols)*(W-.34)/Math.max(1,cols-1)+r.in(-.06,.06),-W/2+pw/2+.01,W/2-pw/2-.01),y=clamp(top-.19-(Math.floor(i/cols)%2)*.34+r.in(-.08,.06),y0+ph/2+.02,top-ph/2-.02),curl=r.in(.01,.05),s0=r()*9;
    const m=M(k,r.of(['#ddd0ae','#d2c196','#c9b98e','#e0d6bb']),'paper',(u,w,q)=>{const row=w/.024,x=u+s0;if(q.px<.007&&w>.03&&w<ph-.02&&u>.018&&u<pw-.018&&Math.abs(row-Math.floor(row)-.5)<.17+(w>ph-.06?.12:0)&&noise(x*55,Math.floor(row)*7)>.38)q.m=ink;q.l+=(noise(u*14+s0,w*14)-.5)*.14;},'paper'+pw.toFixed(3));
    k.at([x,y,.021+(i%4)*.003],[0,0,r.in(-7,7)],()=>{k.sheet('paper',m,4,4,(s,t)=>[(t-.5)*pw,(s-.5)*ph,Math.pow(Math.max(0,.5-s)*2,3)*curl*(.4+t)],{uv:(s,t)=>[t*pw,s*ph]});k.box('nail',nail,[0,ph/2-.03,.003],[.018,.018,.012]);});}
  if(d.roof!=='none'){const g=d.roof==='gabled',eave=top+.2,D=.22,rise=g?.14:0,run=W/2+.2,a=Math.atan2(rise,run)/RAD;
    k.beam('plate',post,[-W/2-.12,top+.16,0],[W/2+.12,top+.16,0],.1,.07);
    if(g){for(const s of[-1,1]){k.face('gable',staves(k,'#7d6048',.11,6),[[-run+.09,eave-.008,s*.04],[run-.09,eave-.008,s*.04],[0,eave+rise-.02,s*.04]]);k.at([0,eave+rise,0],[0,0,-s*a],()=>{for(let i=0;i<4;i++)k.box('roof',wood(k,r.of(['oak','dark','weathered']),age*.6),[s*(i+.5)*(run+.04)/4,.006*(3-i),r.in(-.008,.008)],[(run+.04)/4+.022,.025,D*2]);});}k.box('ridge',post,[0,eave+rise+.02,0],[.07,.04,D*2+.03]);if(d.season!=='summer')for(const s of[-1,1])k.at([0,eave+rise,0],[0,0,-s*a],()=>onTop(k,r,d.season,[s*(run+.04)/2,.045,0],run,D*2-.02));}
    else k.at([0,eave,0],[10,0,0],()=>k.box('roof',wood(k,'dark',age*.5),[0,0,0],[W+.34,.04,D*2]));if(d.season!=='summer')k.at([0,eave,0],[10,0,0],()=>onTop(k,r,d.season,[0,.04,0],W+.32,D*2-.02));}
  if(d.roof==='none')onTop(k,r,d.season,[0,top+.04,0],W,.07);});

thing('trough','Water trough',{long:['Length',1.6,.9,2.6,.05],deep:['Depth',.26,.18,.42,.01],full:['Water',75,0,100,1]},{sort:['Made of',null,['planks','log','stone']]},(k,d,r)=>{
  const L=d.long*r.in(.9,1.08),D=d.deep*r.in(.92,1.08),w=wood(k,r.of(['oak','dark','weathered']),.6),base=d.sort==='stone'?.12:.24,wd=d.sort==='log'?.46:.5,t=d.sort==='planks'?.04:.075;
  const m=d.sort==='stone'?stone(k,0):d.sort==='log'?M(k,'#6c5138','bark',(u,w_,q)=>{q.l+=(noise(u*4,w_*55)-.5)*.4;},'tl'):w;
  const pts=d.sort==='planks'?[[-wd/2*.72,0],[wd/2*.72,0],[wd/2,D],[-wd/2,D]]:d.sort==='log'?[[-wd*.28,0],[wd*.28,0],[wd*.47,D*.4],[wd/2,D],[-wd/2,D],[-wd*.47,D*.4]]:[[-wd/2,0],[wd/2,0],[wd/2,D],[-wd/2,D]];
  const inn=pts.map(p=>[p[0]*(1-2*t/wd),Math.max(t,p[1])]);
  for(const [P,name,mat,x] of[[pts,'side',m,L/2],[inn,'inner',d.sort==='log'?wood(k,'dark',.3):m,L/2-t]])for(let i=0;i<P.length;i++){const a=P[i],b=P[(i+1)%P.length];if(a[1]===D&&b[1]===D)continue;
      k.face(name,mat,[[-x,base+a[1],a[0]],[x,base+a[1],a[0]],[x,base+b[1],b[0]],[-x,base+b[1],b[0]]]);}
  for(const s of[-1,1]){const Q=pts.map(p=>[s*L/2,base+p[1],p[0]]),I=inn.map(p=>[s*(L/2-t),base+p[1],p[0]]);if(s>0)Q.reverse();else I.reverse();k.face('end',d.sort==='log'?M(k,'#b28b5c','wood',(u,v,q)=>{if((Math.hypot(u,v)/.035%1)<.3)q.l-=.2;},'te'):m,Q);k.face('end in',m,I);}
  for(const s of[-1,1]){k.box('rim',m,[0,base+D-.012,s*(wd/2-t/2)],[L+.012,.028,t+.012]);k.box('rim',m,[s*(L/2-t/2),base+D-.01,0],[t+.014,.028,wd-2*t-.016]);}
  if(d.sort==='planks')for(const x of[-L*.3,0,L*.3])for(const s of[-1,1])k.beam('strap',iron(k),[x,base-.004,s*(wd*.36+.008)],[x,base+D-.012,s*(wd/2+.008)],.045,.012,{up:[0,0,1]});
  for(const s of[-1,1]){const x=s*(L/2-.2);if(d.sort==='stone')k.box('stand',stone(k,1),[x,0,0],[.22,base,wd*.9],{taper:[.85,.95],turn:r.in(-4,4)});else log(k,[x,base-.075,-wd*.66],[x,base-.075,wd*.66],.078,8);
    if(d.sort!=='stone')for(const z of[-1,1])k.box('block',wood(k,'dark',.5),[x,0,z*wd*.36],[.13,base-.13,.13],{turn:r.in(-10,10)});}
  if(d.full>2){const h=t+(D-t-.035)*d.full/100*r.in(.82,1),hw=wd/2-t-.002,x=L/2-t;k.face('water',d.season==='winter'?M(k,'#b9ccd4','water',TEX.rough({size:.12,much:.45}),'ice'):water(k),[[-x,base+h,hw],[x,base+h,hw],[x,base+h,-hw],[-x,base+h,-hw]]);}
  for(const s of[-1,1])onTop(k,r,d.season,[0,base+D+.016,s*(wd/2-t/2)],L-.04,t,.05);
  if(d.season==='autumn'&&d.full>2)litter(k,r,d.season,7,()=>[r.in(-.4,.4)*L,base+D*.8,r.in(-.25,.25)*wd]);
  for(let i=0;i<9;i++){const x=r.in(-L/2,L/2),z=(r.is(.5)?1:-1)*(wd/2+r.in(.02,.2));k.tube('tuft',M(k,'#6f7f45','grass',null,'tuft'),[[x,0,z],[x+r.in(-.05,.05),r.in(.06,.15),z+r.in(-.04,.04)]],[.012,.001],{sides:3,cap:false});}});

// ---- washing: everything hangs from the rope in folds that deepen downward
thing('washing','Washing line',{long:['Length',2.8,1.6,4.5,.1],tall:['Height',1.75,1.4,2.2,.05],pieces:['Pieces',4,0,8,1],wind:['Wind',30,0,100,1]},{colour:['Clothes',null,['any','mixed','pale','bright']]},(k,d,r)=>{
  d={...d,colour:pick(r,d.colour,['mixed','pale','bright']),pieces:d.pieces&&Math.max(2,d.pieces+Math.round(r.in(-1.4,1.4)))};
  const L=d.long,H=d.tall,wind=d.wind/100,w=wood(k,'weathered',.5),sag=.09+L*.015,yOf=x=>H-sag*(1-(2*x/L)**2);
  for(const s of[-1,1]){k.beam('post',w,[s*(L/2),0,0],[s*(L/2+.04),H+.1,r.in(-.02,.02)],.08,.08,{up:[0,0,1]});k.beam('cross',w,[s*(L/2+.035),H+.04,-.14],[s*(L/2+.035),H+.04,.14],.05,.05);onTop(k,r,d.season,[s*(L/2+.035),H+.065,0],.08,.28,.045);k.beam('stay',w,[s*(L/2+.34),0,0],[s*(L/2+.02),H*.6,0],.045,.045,{up:[0,0,1]});}
  k.tube('line',rope(k),Array.from({length:13},(_,i)=>{const x=(i/12-.5)*L;return [x,yOf(x),0];}),.009,{sides:5,cap:false});
  k.tube('end',rope(k),[[-L/2,H,0],[-L/2-.05,H-.12,.04],[-L/2-.04,H-.4,.05]],.008,{sides:4});
  const pals={mixed:['#d8ceb4','#8a4a42','#4c6586','#b08a48','#667a52','#d8ceb4','#76588a'],pale:['#ddd3bb','#cfc4a8','#c6ceca','#d9c3ae'],bright:['#a54a3c','#3f6a8e','#c49238','#5d8556','#8a4f7c']}[d.colour];
  const n=Math.round(d.pieces);if(!n)return;const slot=(L-.2)/n,wooden=wood(k,'pine');
  for(let i=0;i<n;i++){const cx=-L/2+.1+(i+.5)*slot+r.in(-.04,.04),col=r.of(pals),what=r.of(['shirt','trousers','sheet','towel','shirt','dress']),s0=r()*9,fl=r.in(.6,1.4),
      m=M(k,col,'cloth',(u,v,q)=>{q.l+=(noise(u*6+s0,v*3)-.5)*.12+(noise(u*60,v*60)-.5)*.1*seenAt(.02,q.px)-(v<.025?.14:0);if(what==='towel'&&v>.34&&v<.42)q.m=stripe;},'wash'+col+what),stripe=M(k,blendc(col,'#6a3d30',.5),'cloth',null,'washstripe');
    const wd=Math.min(slot*.96,{shirt:.56,trousers:.4,sheet:.9,towel:.36,dress:.55}[what]),ln=Math.min(H-.3,{shirt:.72,trousers:.92,sheet:1.15,towel:.62,dress:1.05}[what]);
    // a piece of cloth: x0..x1 at the top and the bottom, from y down by len, below the rope
    const hang=(t0,t1,b0,b1,from,len,rows=8,cols=8)=>k.sheet('wash',m,rows,cols,(t,u)=>{const x=cx+mix(mix(t0,b0,t),mix(t1,b1,t),u)*wd,deep=from+t*len,y=yOf(x)-deep-(t>.99?Math.sin(u*7+s0)*.014:0)+(t<.01&&from===0?.006-Math.abs(Math.sin(u*Math.PI*3))*.02*(u>.02&&u<.98):0);
        return [x+wind*deep*deep*.12,y+wind*deep*deep*.16*(.6+.4*Math.sin(u*3+s0)),(Math.sin(u*TAU*2.1*fl+s0+t*1.6)*.035+Math.sin(u*TAU*4.7+s0*2)*.012)*(.15+t)+wind*deep*deep*.42];},{uv:(t,u)=>[u*wd,from+t*len]});
    if(what==='shirt'||what==='dress'){const flare=what==='dress'?.5:.34;hang(-.28,.28,-flare,flare,0,ln,9,9);for(const s of[-1,1])hang(...(s<0?[-.5,-.28,-.56,-.4]:[.28,.5,.4,.56]),.008,ln*.45,5,2);}
    else if(what==='trousers'){hang(-.42,.42,-.42,.42,0,ln*.3,3,6);for(const s of[-1,1])hang(...(s<0?[-.42,0,-.46,-.1]:[0,.42,.1,.46]),ln*.3,ln*.7,7,4);}
    else hang(-.48,.48,-.5,.5,0,ln,8,10);
    for(const u of[-.24,.24]){const x=cx+u*wd*(what==='trousers'?1.5:1);k.box('peg',wooden,[x,yOf(x)-.045,0],[.018,.075,.04]);}}
  if(r.is(.7)){const x=r.in(-L/4,L/4);k.at([x,0,.42],0,()=>{basketAt(k,r,.21,.2,{oval:1.25,handle:'ears',col:'#96713f'});goodsHeap(k,r,[0,.14,0],pals);});}});
// what lies in a basket below the line
const goodsHeap=(k,r,p,pals)=>{for(let i=0;i<3;i++){const col=r.of(pals);k.ball('linen',M(k,col,'cloth',TEX.rough({size:.04,much:.3}),'linen'+col),add(p,[(i-1)*.11,r.in(0,.05),r.in(-.04,.04)]),[.13,.075,.11],{rows:5,sides:9,bump:v=>1+(noise(v[0]*3+i,v[2]*3+v[1]*2)-.5)*.6});}};

thing('signpost','Signpost',{tall:['Height',2.3,1.6,3,.05],boards:['Boards',3,1,4,1],age:['Age',45,0,100,1]},{foot:['Foot',null,['stones','plain']]},(k,d,r)=>{
  const H=d.tall,age=d.age/100,post=wood(k,'oak',age),lx=r.in(-.05,.05)*age;
  k.beam('post',post,[0,0,0],[lx,H,0],.12,.12,{up:[0,0,1]});k.box('cap',wood(k,'dark',age),[lx,H-.005,0],[.17,.07,.17],{taper:.25});
  onTop(k,r,d.season,[lx,H+.065,0],.1,.1,.06);
  const paint=M(k,'#4f4136','wood',null,'paint');let a=r.in(-25,25);
  for(let i=0;i<d.boards;i++){const y=H-.2-i*.23,len=r.in(.65,.95),h=.18,t=.035,x=lx*y/H,m=wood(k,r.of(['pine','weathered','oak']),age*.6),s0=r()*9;
    const marks=M(k,'#b9a47e','wood',(u,v,q)=>{if(u>.13&&u<len-.16&&v>.055&&v<.125&&q.px<.012&&noise((u+s0)*42,Math.floor((v-.055)/.07*2)*3)>.52)q.m=paint;q.l+=(noise(u*3+s0,v*60)-.5)*.2;},'sign'+i+len.toFixed(2));a=(i&1?180:0)+r.in(-35,35)+(i>1?30:0);
    k.at([x,y,0],a,()=>{const P=[[-.09,-h/2],[len-.14,-h/2],[len,r.in(-.01,.01)],[len-.14,h/2],[-.09,h/2]];for(const s of[1,-1]){const Q=P.map(p=>[p[0],p[1],.062+s*t/2]);if(s<0)Q.reverse();k.face('sign',marks,Q,Q.map(p=>[s>0?p[0]+.09:len-.09-p[0],p[1]+h/2]));}
      for(let j=0;j<5;j++){const p=P[j],q=P[(j+1)%5];k.face('sign edge',m,[[p[0],p[1],.062-t/2],[q[0],q[1],.062-t/2],[q[0],q[1],.062+t/2],[p[0],p[1],.062+t/2]]);}
      onTop(k,r,d.season,[len*.45,h/2,.062],len-.2,.04,.04);for(const x2 of[-.03,.035])k.box('nail',iron(k),[x2,-.01,.08],[.018,.018,.012]);});}
  if(d.foot==='stones')for(let i=0;i<8;i++){const g=i*.8+r(),q=r.in(.1,.19);k.ball('stone',stone(k,i%4),[Math.sin(g)*q,.075,Math.cos(g)*q],[r.in(.06,.11),r.in(.05,.09),r.in(.06,.11)],{rows:4,sides:7,bump:v=>1+(noise(v[0]*3+i,v[2]*3+v[1])-.5)*.6});}
  for(let i=0;i<26;i++){const g=r()*TAU,q=r.in(.08,.3),x=Math.sin(g)*q,z=Math.cos(g)*q;k.tube('tuft',M(k,'#6f7f45','grass',null,'tuft'),[[x,0,z],[x*1.2,r.in(.07,.2),z*1.2]],[.011,.001],{sides:3,cap:false});}});

thing('beehive','Beehives',{count:['Hives',2,1,4,1],size:['Size',1,.7,1.4,.05],coils:['Coil thickness',.06,.04,.09,.005]},{stand:['Stand',null,['bench','ground']],cap:['Top',null,['bare','thatch hat']]},(k,d,r)=>{
  const n=Math.round(d.count),R=.23*d.size,H=.46*d.size,step=R*2+.14,y=d.stand==='bench'?.42:.05,w=wood(k,'weathered',.5),W=n*step;
  if(d.stand==='bench'){for(let i=0;i<2;i++)k.box('plank',w,[r.in(-.02,.02),y-.05,(i-.5)*R*1.15],[W+.1,.05,R*1.1],{shift:r()*3});for(const x of[-W/2+.08,0,W/2-.08]){k.box('cross',w,[x,y-.1,0],[.08,.05,R*2.1]);for(const z of[-1,1])k.beam('leg',w,[x,0,z*R*1.05],[x,y-.08,z*R*.8],.07,.07,{up:[0,0,1]});}}
  else for(let i=0;i<n;i++)k.box('slab',stone(k,i%4),[(i-(n-1)/2)*step,0,0],[R*2.2,y,R*2.2],{turn:r.in(-9,9),taper:.9});
  for(let i=0;i<n;i++){const x=(i-(n-1)/2)*step,h=H*r.in(.9,1.12),rr=R*r.in(.93,1.04),rows=Math.max(5,Math.round(h/d.coils)),col=r.of(['#b89650','#a8874a','#c0a05c']),
      m=M(k,col,'cloth',(u,v,q)=>{q.l+=(noise(u*40+v*90,v*25)-.5)*.3*seenAt(.03,q.px)+(noise(u*6,v*6)-.5)*.16+((((u*22+v*55)%1)+1)%1<.16&&q.px<.008?-.22:0);},'hive'+col),prof=[[0,0]];
    for(let j=0;j<rows;j++){const t0=j/rows,t1=(j+1)/rows,q=t=>rr*Math.sqrt(Math.max(0,1-Math.pow(t,2.6)));prof.push([q(t0)*.93,t0*h+.002],[q((t0+t1)/2)*1.035,(t0+t1)/2*h],[q(t1)*.93+(j===rows-1?.02:0),t1*h]);}prof.push([0,h+.008]);
    k.at([x,y,0],r.in(-20,20),()=>{k.lathe('hive',m,[0,0,0],prof,{sides:14});
      const e=rr*.99;k.face('door',M(k,'#2a2018','wood',null,'hole'),[0,1,2,3,4].map(j=>{const a=j/4*Math.PI;return [Math.cos(a)*.05,.022+Math.sin(a)*.045,e+.012];}).reverse());k.box('sill',w,[0,0,e+.015],[.14,.018,.05]);
      if(d.season!=='summer')onRound(k,r,d.season,[0,d.cap==='thatch hat'?h*.6+h*.45:h*.93,0],rr*(d.cap==='thatch hat'?.36:.5));
      if(d.cap==='thatch hat'){k.lathe('hat',straw(k),[0,h*.6,0],[[rr*1.22,0],[rr*.8,h*.28],[rr*.25,h*.52],[0,h*.58]],{sides:18});straws(k,r,110,()=>{const a=r()*TAU;return [[Math.sin(a)*rr*1.1,h*.66,Math.cos(a)*rr*1.1],[Math.sin(a)*.5,-1,Math.cos(a)*.5]];});k.lathe('knot',rope(k),[0,h*1.08,0],[[0,0],[.045,.01],[.02,.05],[.035,.08],[0,.1]],{sides:8});}
      else k.lathe('knob',straw(k),[0,h,0],[[.04,0],[.025,.035],[0,.05]],{sides:8});});}
  for(let i=0;i<n*4;i++){const p=[r.in(-W/2,W/2),y+r.in(.05,.6),r.in(R,.6)];k.ball('bee',M(k,'#a07c2c','leather',null,'bee'),p,[.012,.008,.008],{rows:3,sides:5});}});

thing('hay','Haystack',{wide:['Width',1.9,1.2,3,.05],tall:['Height',2,1.2,3,.05],wild:['Loose straw',50,0,100,1]},{pole:['Pole',null,['pole','none']],foot:['Foot',null,['ground','logs']]},(k,d,r)=>{
  const R=d.wide/2,H=d.tall,y0=d.foot==='logs'?.14:0,s0=r()*9,lean=r.in(-.08,.08);
  if(y0)for(const x of[-.66,-.22,.22,.66])log(k,[x*R,.07,-R*.95],[x*R,.07,R*.95],.07,7);
  const prof=[[.001,0],[.86,0],[.99,.14],[1,.3],[.93,.48],[.76,.66],[.52,.8],[.24,.93],[.02,1]],P=(s,t)=>{const f=s*(prof.length-1),i=Math.min(prof.length-2,f|0),u=f-i,pr=mix(prof[i][0],prof[i+1][0],u),ph=mix(prof[i][1],prof[i+1][1],u),a=t*TAU,
      j=1+(noise(Math.sin(a)*3+s0,Math.cos(a)*3+ph*5)-.5)*.26+(noise(Math.sin(a)*11+s0,Math.cos(a)*11+ph*17)-.5)*.12+(((ph*5.5+noise(a*2+s0,ph*3)*.8)%1)-.5)*-.17*step(.03,.2,ph)+(noise(Math.sin(a)*23+s0,Math.cos(a)*23+ph*31)-.5)*.13;
    return [Math.sin(a)*R*pr*j+lean*ph*ph,y0+ph*(H-y0)*(1+(j-1)*.3),Math.cos(a)*R*pr*j];};
  k.sheet('stack',hayMat(k),18,34,P,{closed:true});
  straws(k,r,Math.round(350+900*d.wild/100),()=>{const s=r.in(.1,.96),t=r(),p=P(s,t),a=t*TAU;return [add(p,[-Math.sin(a)*.02,0,-Math.cos(a)*.02]),[Math.sin(a)*.6,-.5,Math.cos(a)*.6]];});
  straws(k,r,Math.round(60+160*d.wild/100),()=>{const a=r()*TAU,q=R*r.in(.9,1.25);return [[Math.sin(a)*q,.012,Math.cos(a)*q],[Math.cos(a),0,-Math.sin(a)]];});
  if(d.season==='winter'){const t=r.in(.06,.09);k.sheet('snow',snowM(k),6,20,(a,b)=>{const p=P(.56+.44*a,b),e=step(0,.35,a)*(.8+.4*noise(b*19,a*6));return [p[0]*(1+.05*e),p[1]+t*e+.008,p[2]*(1+.05*e)];},{closed:true,out:[0,1,0]});}else if(d.season!=='summer')litter(k,r,d.season,14,()=>P(r.in(.55,.95),r()));
  if(d.pole==='pole'){const w=wood(k,'weathered',.6);k.tube('pole',w,[[lean,H-.3,0],[lean*1.3,H+.42,0]],[.045,.03],{sides:7});k.tube('band',rope(k),Array.from({length:19},(_,i)=>{const p=P(.82,i/18);return [p[0]*1.04-lean*.03,p[1],p[2]*1.04];}),.022,{sides:4,cap:false});}});

// ---- flower pots
const plant=(k,r,R,y,kind,bloom)=>{const leaf=M(k,r.of(['#5f7a42','#70854a','#4f6b45']),'leaf',(u,v,q)=>{q.l+=(noise(u*40,v*40)-.5)*.3;},'pl'),stem=M(k,'#66753f','leaf',null,'stem');
  const blade=(p,dir,l,w)=>{const u=unit(dir),s=unit(cross(u,[0,1,0])),m=add(p,mul(u,l*.55)),e=add(p,mul(u,l));k.face('leaf',leaf,[p,add(m,mul(s,w)),add(e,[0,-l*.18,0])]);k.face('leaf',leaf,[p,add(e,[0,-l*.18,0]),add(m,mul(s,-w))]);};
  for(let i=0;i<16;i++){const a=r()*TAU,q=r()*R*.8;blade([Math.sin(a)*q,y+r.in(0,R*.5),Math.cos(a)*q],[Math.sin(a),r.in(.1,1.3),Math.cos(a)],R*r.in(.6,1.15),R*r.in(.18,.3));}
  const col=M(k,bloom,'leaf',null,'bloom'),eye=M(k,'#c99a38','leaf',null,'eyeb'),n=kind==='herb'?0:kind==='tall'?5:8;
  for(let i=0;i<n;i++){const a=r()*TAU,q=r()*R*1.05,h=y+R*(kind==='tall'?r.in(1.4,2.7):r.in(.65,1.35)),p=[Math.sin(a)*q,h,Math.cos(a)*q];
    k.tube('stem',stem,[[p[0]*.4,y,p[2]*.4],p],.004,{sides:3,cap:false});const s=R*r.in(.13,.2),a0=r()*TAU;
    k.face('petals',col,[0,1,2,3,4,5,6,7,8,9].map(j=>{const g=a0+j/10*TAU,q2=j&1?s*.55:s;return [p[0]+Math.sin(g)*q2,p[1]+(j&1?.004:.012),p[2]+Math.cos(g)*q2];}));k.ball('eye',eye,add(p,[0,.014,0]),s*.28,{rows:3,sides:5});}};
thing('pots','Flower pots',{count:['Pots',3,1,6,1],size:['Size',1,.6,1.6,.05]},{flower:['Flowers',null,['mixed','red','yellow','blue','white']],pot:['Pots of',null,['clay','painted','wood']]},(k,d,r)=>{
  const n=Math.round(d.count),cols={red:'#a8443c',yellow:'#cda642',blue:'#6272a4',white:'#d9d3c2'};let x=0;const L=[];
  for(let i=0;i<n;i++){const R=.12*d.size*r.in(.75,1.2);L.push([R,x+R]);x+=R*2+.09*d.size;}
  L.forEach(([R,cx],i)=>{const H=R*r.in(1.4,2.1),z=(i&1?-1:1)*R*.55;k.at([cx-x/2,0,z],r()*360,()=>{
      if(d.pot==='wood'){k.lathe('tub',staves(k,r.of(['#7a5a3c','#8a6a48']),R*.5,3),[0,0,0],[[0,0],[R*.86,0],[R,H],[R*.88,H],[R*.86,H*.85]],{sides:12});for(const t of[.18,.72])hoop(k,H*t,R*(.86+.14*t)+.002,.018,12);}
      else{const col=d.pot==='clay'?r.of(['#a9633f','#b5724a','#955538']):r.of(Object.values(POTTERY)),m=M(k,col,'leather',TEX.rough({size:.03,much:.2}),'fp');k.lathe('pot',m,[0,0,0],[[0,0],[R*.68,0],[R*.92,H*.82],[R*1.06,H*.84],[R*1.08,H],[R*.9,H],[R*.87,H*.85]],{sides:14});}
      if(d.season==='winter'){disc(k,'soil',M(k,'#4a3626','earth',null,'soilw'),H*.88,R*.88,12);onRound(k,r,d.season,[0,H*.9,0],R*.86);return;}
      disc(k,'soil',M(k,'#4a3626','earth',TEX.rough({size:.015,much:.6}),'soil'),H*.88,R*.88,12);
      plant(k,r,R,H*.88,r.of(['bush','bush','tall','herb']),d.flower==='mixed'?r.of(Object.values(cols)):cols[d.flower]);});});});

thing('ladder','Ladder',{long:['Length',2.6,1.4,4,.1],wide:['Width',.46,.34,.65,.01],age:['Age',40,0,100,1]},{rest:['Rests',null,['on a rack','lying']]},(k,d,r)=>{
  const L=d.long,W=d.wide*r.in(.92,1.08),age=d.age/100,w=wood(k,r.of(['pine','weathered','oak']),age),dk=wood(k,'oak',age);
  const ladder=()=>{for(const s of[-1,1])k.beam('stile',w,[s*W*.55,0,0],[s*W*.45,L,0],.045,.075,{up:[0,0,1]});const n=Math.floor((L-.25)/r.in(.25,.31));
    for(let i=0;i<n;i++){const y=.22+i*(L-.4)/Math.max(1,n-1),hw=W*(.55-.1*y/L);if(r.is(age*.08)){k.tube('stub',dk,[[-hw,y,0],[-hw+r.in(.07,.15),y-.03,0]],.02,{sides:6});continue;}k.tube('rung',dk,[[-hw-.035,y+r.in(-.012,.012),0],[hw+.035,y+r.in(-.012,.012),0]],r.in(.018,.024),{sides:6});}};
  if(d.rest==='lying')k.at([0,.0395,L/2],[-90,0,0],ladder);
  else{const lean=r.in(18,24),h=Math.min(1.5,L*.72),zf=L*Math.sin(lean*RAD)/2,z=zf-h*Math.tan(lean*RAD)-.082;
    k.at([0,.015,zf],[-lean,0,0],ladder);for(const s of[-1,1])k.beam('post',dk,[s*(W/2+.2),0,z],[s*(W/2+.2),h+.06,z],.085,.085,{up:[0,0,1]});k.beam('rail',dk,[-W/2-.32,h,z],[W/2+.32,h,z],.08,.08);}},false);

thing('wheel','Cart wheel',{size:['Size',.55,.35,.8,.01],spokes:['Spokes',10,6,14,1],lean:['Lean',16,5,35,1]},{rest:['Rests',null,['on a stake','lying']]},(k,d,r)=>{
  const R=d.size*r.in(.93,1.05),tone=r.of(['oak','dark','weathered','pine']);if(d.rest==='lying'){k.at([0,.105,0],[90,0,0],()=>wheel(k,R,Math.round(d.spokes),tone));k.at([R*.5,0,R*1.05],r()*180,()=>log(k,[-.2,.04,0],[.2,.04,0],.04,6));}
  else{const a=d.lean*RAD,cy=(R+.014)*Math.cos(a)+.032*Math.sin(a),zc=R*Math.sin(a)/2;k.at([0,cy,zc],[-d.lean,0,0],()=>k.at([0,0,0],[0,0,r()*360],()=>wheel(k,R,Math.round(d.spokes),tone)));
    // the stake stands where the back of the rim comes to it
    const h=cy+R*.45*Math.cos(a),z=zc-(h-cy)*Math.tan(a)-.032/Math.cos(a)-.05;k.beam('stake',wood(k,'dark',.6),[.04,0,z],[.04,h+.08,z],.075,.075,{up:[0,0,1]});}
  for(let i=0;i<22;i++){const x=r.in(-R,R),z=r.in(-.2,.3);k.tube('tuft',M(k,'#6f7f45','grass',null,'tuft'),[[x,0,z],[x+r.in(-.05,.05),r.in(.05,.14),z+r.in(-.05,.05)]],[.011,.001],{sides:3,cap:false});}},false);

// ---------------------------------------------------------------- a cloth roof before a shop: two poles, its back on two wall battens
thing('awning','Shop awning',{wide:['Width',2.4,1.4,4,.1],out:['Reaches out',1.3,.8,2,.05],tall:['Back height',2.6,2.2,3.1,.05]},{colour:['Cloth',null,['any',...Object.keys(DYE)]],weave:['Weave',null,['any','striped','plain','edged']]},(k,d,r)=>{
  const W=d.wide*r.in(.95,1.05),Z=d.out/2,y0=d.tall,y1=y0-r.in(.35,.6),dk=wood(k,r.of(['dark','oak','weathered']),.3),px=W/2-.04;
  for(const s of[-1,1]){k.box('batten',dk,[s*px,0,-Z],[.09,y0+.06,.05]);k.beam('pole',dk,[s*(px+.02),0,Z],[s*px+r.in(-.03,.03),y1,Z],.075,.075,{up:[0,0,1]});k.box('foot',stone(k,1),[s*(px+.02),0,Z],[.18,.09,.18],{taper:.8,turn:r.in(-15,15)});
    k.beam('side',dk,[s*px,y0-.04,-Z],[s*px,y1-.04,Z],.045,.05,{over:.04});k.beam('brace',dk,[s*px,y0-.6,-Z+.02],[s*px,y0-.2,-Z+.5],.03,.04);}
  k.beam('rail',dk,[-px,y0-.04,-Z],[px,y0-.04,-Z],.05,.06,{over:.08});k.beam('rail',dk,[-px,y1-.04,Z],[px,y1-.04,Z],.05,.05,{over:.08});
  roofCloth(k,r,{cw:W+.16,z0:-Z-.02,z1:Z+.05,y0:y0+.06,y1:y1+.01,sag:r.in(.05,.14),col:pick(r,d.colour,Object.keys(DYE)),weave:pick(r,d.weave,['striped','plain','edged']),valance:r.of(VALANCE),season:d.season});});

// ---------------------------------------------------------------- a pile of goods: every piece in its own place, small ones only on crates
thing('crates','Pile of goods',{count:['Pieces',5,3,7,1],age:['Age',30,0,100,1]},{mix:['Mostly',null,['any','crates','casks','sacks']]},(k,d,r)=>{
  const mixed=pick(r,d.mix,['mixed','mixed','crates','casks','sacks']),n=Math.round(d.count),places=[[0,-.3],[-.62,-.26],[.62,-.3],[-.31,.34],[.34,.36]],ground=Math.min(n,n>5?5:n-1||1),tops=[];
  const sack=H=>sackAt(k,r,H,H*.29,{fill:r.in(.7,1),open:r.is(.2),what:'#c7a557',col:r.of(['#b19870','#a58a60','#bca57e','#97805c'])});
  for(let i=0;i<ground;i++){const what=mixed==='mixed'||r.is(.25)?r.of(['crates','casks','sacks']):mixed,kind=i===0?'crates':what,[x,z]=places[i],h=r.in(.34,.46);
    k.at([x+r.in(-.02,.02),0,z+r.in(-.02,.02)],r.in(-9,9),()=>{if(kind==='crates'){const L=r.in(.46,.52),D=r.in(.4,.46),shut=r.is(.7);crateBox(k,r,L,D,h,shut);if(shut)tops.push([x,h+.022,z,L,D]);else{const col=r.of(['#a83a30','#c6a040','#6f9048']);for(let j=0;j<9;j++)lump(k,flat(col,'ci'+col)(k),[(j%3-1)*L*.27,h-.04+r.in(-.015,.02),((j/3|0)-1)*D*.26],.06);}}
      else if(kind==='casks')smallCask(k,r,r.in(.2,.24),r.in(.58,.72));else sack(r.in(.55,.72));});}
  let up=0;for(const [x,y,z,L,D] of tops){if(up>=n-ground)break;up++;k.at([x+r.in(-.02,.02),y,z],r.in(-14,14),()=>{if(r.is(.5)){crateBox(k,r,L*.78,D*.8,.28,true);onTop(k,r,d.season,[0,.3,0],L*.72,D*.74);}else sack(r.in(.4,.5));});}
  for(const [i,t] of tops.entries())if(i>=up)onTop(k,r,d.season,[t[0],t[1],t[2]],t[3]*.9,t[4]*.9);});

// ---------------------------------------------------------------- wheelbarrow: one wheel in front, two legs, two handles
thing('wheelbarrow','Wheelbarrow',{long:['Tray length',.8,.6,1.1,.05],deep:['Tray depth',.26,.16,.4,.02],age:['Age',40,0,100,1]},{load:['Load',null,['any','nothing','earth','hay','cabbages','logs']]},(k,d,r)=>{
  const L=d.long,h=d.deep,age=d.age/100,w=wood(k,r.of(['oak','pine','weathered']),age),dk=wood(k,'dark',age),R=r.in(.2,.24),zw=L/2+.2,y=.34,load=pick(r,d.load,['nothing','earth','hay','cabbages','logs']);
  k.at([0,R+.014,zw],90,()=>k.at([0,0,0],[0,0,r()*60],()=>wheel(k,R,6,'dark')));k.beam('axle',dk,[-.2,R+.014,zw],[.2,R+.014,zw],.035,.035);
  for(const s of[-1,1]){k.beam('handle',w,[s*.16,R+.014,zw],[s*.27,y-.02,-L/2],.05,.06);k.beam('grip',w,[s*.27,y-.02,-L/2],[s*.3,.5,-L/2-.42],.045,.045,{over:.02});k.beam('leg',dk,[s*.27,0,-L*.32],[s*.23,y,-L*.28],.05,.05,{up:[0,0,1]});}
  for(let i=0;i<3;i++)k.box('floor',w,[(i-1)*.14,y,0],[.132,.03,L],{shift:r()*4});
  const P=(x,z,up)=>[x*(.22+up*.09),y+.03+up*h,z*(L/2+up*.1)];
  for(const [a,b] of[[[-1,1],[1,1]],[[1,1],[1,-1]],[[1,-1],[-1,-1]],[[-1,-1],[-1,1]]])for(let j=0;j<2;j++){const m=j?w:dk,q=[P(a[0],a[1],j/2),P(b[0],b[1],j/2),P(b[0],b[1],j/2+.46),P(a[0],a[1],j/2+.46)];k.face('side',m,q);}
  for(const s of[-1,1])for(const t of[-1,1])k.beam('post',dk,[s*.222,y,t*(L/2-.004)],[s*.314,y+h+.02,t*(L/2+.098)],.035,.035);
  const fy=y+h*.75;
  if(load==='earth'){k.ball('earth',M(k,'#5c4430','earth',TEX.rough({size:.03,much:.7}),'load'),[0,fy,0],[.27,.14,L/2],{rows:7,sides:12,to:.55,bump:v=>1+(noise(v[0]*4,v[2]*4)-.5)*.4});}
  else if(load==='hay'){const s0=r()*9,P2=(s,t)=>{const a=t*TAU,el=s*Math.PI/2,j=1+(noise(Math.sin(a)*4+s0,Math.cos(a)*4+s*5)-.5)*.6*s;return [Math.sin(a)*.32*Math.pow(Math.sin(el),.5)*j,fy+Math.cos(el)*.24*j,Math.cos(a)*(L/2+.08)*Math.pow(Math.sin(el),.5)*j];};k.sheet('hay',hayMat(k),7,16,P2,{closed:true});straws(k,r,90,()=>{const p=P2(r.in(.3,1),r());return [p,unit([p[0],.2,p[2]*.5])];});}
  else if(load==='cabbages')for(let i=0;i<7;i++)k.at([(i%2-.5)*.26+r.in(-.03,.03),fy-.11+(i>4?.11:0),i>4?(i-5.5)*.24:(Math.floor(i/2)-1)*L*.3],r()*360,()=>cabbage(k,r,.09,r.of(['#6f9048','#93a066']),2,i));
  else if(load==='logs')for(let i=0;i<9;i++){const x=(i%4-1.5)*.11+(i>7?.05:0),yy=fy-.07+(i/4|0)*.095;log(k,[x,yy,-L*.45],[x+r.in(-.03,.03),yy,L*.45],.052,6);}
  if(load==='nothing')onTop(k,r,d.season,[0,y+.03,0],.4,L-.06);else if(d.season!=='summer')onTop(k,r,d.season,[0,fy+(load==='hay'?.22:.08),0],.26,L*.5,.05);});

// ---------------------------------------------------------------- tavern table outside, a bench on either side
thing('boardtable','Tavern table',{long:['Length',1.7,1.1,2.6,.05],age:['Age',40,0,100,1]},{laid:['On it',null,['any','mugs','a meal','nothing']],tone:['Wood',null,['any','oak','pine','dark','weathered']]},(k,d,r)=>{
  const L=d.long*r.in(.95,1.06),age=d.age/100,tone=pick(r,d.tone,['oak','pine','dark','weathered']),w=wood(k,tone,age),edge=worn(k,tone,age),leg=wood(k,'dark',age),H=.76,trestle=r.is(.5),laid=pick(r,d.laid,['mugs','mugs','a meal','nothing']),n=r.is(.5)?3:4;
  for(let i=0;i<n;i++)plank(k,w,edge,[r.in(-.02,.02),H-.055,(i-(n-1)/2)*.72/n],[L+r.in(-.07,.04),.055,.72/n-.008],r.in(-.5,.5),r()*5);
  for(const e of[-1,1]){const x=e*(L/2-.2);k.box('cleat',leg,[x,H-.1,0],[.09,.045,.62]);
    if(trestle)for(const s of[-1,1])k.beam('leg',leg,[x,.022,s*.3],[x,H-.1,-s*.16],.07,.06,{up:[1,0,0]});else{k.box('slab leg',leg,[x,0,0],[.07,H-.1,.42],{taper:[1,.7]});k.box('foot',leg,[x,0,0],[.13,.06,.6]);}}
  k.beam('stretcher',w,[-L/2+.2,.3,0],[L/2-.2,.3,0],.05,.07);
  for(const s of[-1,1]){const z=s*.66,off=r.in(-.1,.1),bl=L*r.in(.88,1);plank(k,w,edge,[off,.41,z],[bl,.06,.27],r.in(-2,2),r()*5);for(const e of[-1,1])for(const q of[-1,1])k.beam('peg',leg,[off+e*(bl/2-.12),.01,z+q*.13],[off+e*(bl/2-.17),.42,z+q*.07],.055,.055,{up:[0,0,1]});
    if(d.season!=='summer')onTop(k,r,d.season,[off,.47,z],bl-.08,.24);}
  const snowy=d.season==='winter';
  if(laid!=='nothing'&&!snowy){for(let i=0;i<4;i++)goods(k,'mug',[(i<2?-1:1)*r.in(.15,L/2-.15),H,(i&1?1:-1)*r.in(.1,.24)],r()*360,r,{sort:'any',glaze:'any'});goods(k,'jug',[r.in(-.1,.1),H,r.in(-.08,.08)],r()*360,r,{glaze:'any'});
    if(laid==='a meal'){goods(k,'loaf',[L*.24,H,-.06],r.in(-40,40),r,{size:.9});for(const x of[-.33,.02])goods(k,'plate',[x*L,H,.14],0,r,{crumbs:2,wide:.23});}}
  else onTop(k,r,d.season,[0,H,0],L-.1,.66);
  if(d.season==='summer'&&r.is(.6))k.box('cloth',M(k,DYE[r.of(Object.keys(DYE))],'cloth',TEX.cloth({seed:4}),'runner'),[-L*.36,H+.001,0],[.3,.006,.74]);});

// ---------------------------------------------------------------- vegetable bed: rows of plants inside a low edge
thing('garden','Vegetable bed',{long:['Length',2.4,1.4,4,.1],wide:['Width',1.3,.8,2,.05],rows:['Rows',3,2,5,1]},{crop:['Grows',null,['any','cabbages','leeks','herbs','beans','mixed']],edge:['Edging',null,['any','boards','stones','logs']]},(k,d,r)=>{
  const L=d.long*r.in(.95,1.05),W=d.wide,n=Math.round(d.rows),crop=pick(r,d.crop,['cabbages','leeks','herbs','beans','mixed','mixed']),edge=pick(r,d.edge,['boards','stones','logs']),winter=d.season==='winter',autumn=d.season==='autumn',small=d.season==='spring'?.6:1;
  const soil=M(k,'#5a412c','earth',TEX.rough({size:.035,much:.7}),'bed'),s0=r()*9;
  k.sheet('bed',soil,8,18,(a,b)=>{const x=(b-.5)*(L-.1),z=(a-.5)*(W-.1),inside=a>0&&a<1&&b>0&&b<1;return [x,inside?.07+.035*Math.cos((a*n-.5)*TAU)+noise(x*9+s0,z*9)*.02:.005,z];},{out:[0,1,0]});
  if(edge==='boards'){const w=wood(k,'weathered',.6);for(const s of[-1,1]){k.box('edge',w,[r.in(-.02,.02),0,s*(W/2-.02)],[L,.13,.035],{turn:r.in(-.5,.5)});k.box('edge',w,[s*(L/2-.02),0,0],[.035,.12,W-.08]);for(const t of[-1,1])k.box('peg',wood(k,'dark',.6),[s*(L/2+.01),0,t*(W/2+.01)],[.05,.18,.05]);}}
  else{const stonely=edge==='stones';for(const [a,b] of[[[-1,1],[1,1]],[[1,1],[1,-1]],[[1,-1],[-1,-1]],[[-1,-1],[-1,1]]]){const p=[a[0]*L/2,0,a[1]*W/2],q=[b[0]*L/2,0,b[1]*W/2],l=len(sub(q,p));
      if(stonely){const c=Math.round(l/.19);for(let i=0;i<c;i++){const m=mix3(p,q,(i+.5)/c);k.ball('stone',stone(k,r()*4|0),[m[0],.082,m[2]],[r.in(.07,.11),r.in(.05,.08),r.in(.07,.11)],{rows:4,sides:7,bump:v=>1+(noise(v[0]*3+i,v[2]*3+v[1])-.5)*.5});}}
      else log(k,mix3(p,q,.015).map((v,i)=>i===1?.06:v),mix3(p,q,.985).map((v,i)=>i===1?.06:v),.055,7);}}
  const leafM=c=>M(k,autumn?blendc(c,'#9a7a30',.35):c,'leaf',TEX.rough({size:.02,much:.4}),'crop'+c),
    leaves=(x,z,h,sp,num,c)=>{const m=leafM(c),a0=r()*TAU;for(let i=0;i<num;i++){const a=a0+i/num*TAU,u=Math.sin(a),v=Math.cos(a),hh=h*r.in(.6,1.15),e=sp*r.in(.7,1.2);k.face('leaf',m,[[x,.09,z],[x+u*e*.5-v*sp*.28,.09+hh*.8,z+v*e*.5+u*sp*.28],[x+u*e,.09+hh,z+v*e],[x+u*e*.5+v*sp*.28,.09+hh*.8,z+v*e*.5-u*sp*.28]]);}};
  for(let row=0;row<n;row++){const z=((row+.5)/n-.5)*(W-.16),what=crop==='mixed'?['cabbages','leeks','herbs','cabbages','leeks'][(row+(d.seed||1))%5]:crop,gap={cabbages:.34,leeks:.13,herbs:.22,beans:.34}[what],c=Math.max(2,Math.floor((L-.2)/gap));
    if(winter){for(let i=0;i<c;i+=2)leaves((i/(c-1)-.5)*(L-.3),z,.09,.04,3,'#8a7a50');continue;}
    for(let i=0;i<c;i++){const x=(i/(c-1)-.5)*(L-.3)+r.in(-.03,.03);
      if(what==='cabbages'){const col=r.is(.8)?'#6f9048':'#73486e';k.ball('head',leafM(col),[x,.17*small,z],.085*small*r.in(.8,1.15),{rows:4,sides:8});leaves(x,z,.13*small,.19*small,5,col);}
      else if(what==='leeks'){k.tube('stem',M(k,'#c9cfa4','leaf',null,'leek'),[[x,.08,z],[x,.19*small,z]],.022,{sides:5});leaves(x,z,.33*small,.11,4,'#5c7c50');}
      else if(what==='herbs')leaves(x,z,.17*small,.12,9,r.of(['#70854a','#5f7a42','#8a9668']));
      else{const w=wood(k,'weathered',.6);k.tube('cane',w,[[x-.06,.06,z-.1],[x+.015,1.05,z]],.012,{sides:4});k.tube('cane',w,[[x+.06,.06,z+.1],[x-.015,1.1,z]],.012,{sides:4});for(let j=0;j<16*small;j++){const h=r.in(.12,.9),m=leafM('#5f8040'),px=x+r.in(-.09,.09),pz=z+r.in(-.09,.09)*(1-h*.7);k.face('leaf',m,[[px-.045,h,pz],[px,h-.03,pz+.03],[px+.045,h+.01,pz],[px,h+.045,pz-.02]]);}}}}
  if(winter)snowOn(k,r,[0,.09,0],L-.12,W-.12,.05);else if(autumn)litter(k,r,d.season,22,()=>[r.in(-.45,.45)*L,.1,r.in(-.45,.45)*W]);});

// ---------------------------------------------------------------- rose arch: two ladder sides and a bow, grown over
thing('arch','Rose arch',{wide:['Width',1.3,.9,1.9,.05],tall:['Height',2.3,1.9,2.8,.05],grown:['Overgrowth',65,10,100,1]},{bloom:['Roses',null,['any','red','pink','white','yellow']]},(k,d,r)=>{
  const hw=d.wide/2,H=d.tall,side=H-hw*.75,Z=r.in(.2,.3),w=wood(k,r.of(['weathered','dark','oak','pine']),.4),grown=d.grown/100,s=d.season;
  const at=(t,z)=>{const L=side*2+Math.PI*hw*.85,u=t*L;if(u<side)return [-hw,u,z];if(u>L-side)return [hw,L-u,z];const a=(u-side)/(L-2*side)*Math.PI;return [-Math.cos(a)*hw,side+Math.sin(a)*hw*.75,z];};
  for(const z of[-Z,Z]){for(const x of[-hw,hw])k.beam('post',w,[x,0,z],[x,side,z],.06,.06,{up:[0,0,1]});for(let i=0;i<8;i++)k.beam('bow',w,at((side+i*Math.PI*hw*.85/8)/(side*2+Math.PI*hw*.85),z),at((side+(i+1)*Math.PI*hw*.85/8)/(side*2+Math.PI*hw*.85),z),.05,.045,{over:.012,up:[0,0,1]});}
  const n=17;for(let i=1;i<n;i++){const t=i/n,p=at(t,-Z),q=at(t,Z);k.beam('slat',w,p,q,.03,.025,{over:.02});}
  const bloom=pick(r,d.bloom,['red','pink','white','yellow']),col={red:'#a8393a',pink:'#cf7f8e',white:'#e2dbc8',yellow:'#d3a83e'}[bloom],greens=(s==='autumn'?['#8a7a34','#96602c','#6d7038']:['#4f6b3a','#5f7c40','#6f8a48']).map((c,i)=>M(k,c,'leaf',null,'rl'+i+s));
  const stem=M(k,'#6a5636','bark',null,'stem');for(const x of[-1,1])for(const z of[-Z,Z])k.tube('vine',stem,Array.from({length:9},(_,i)=>{const t=(x<0?i/16:1-i/16),p=at(t,z);return [p[0]+Math.sin(i*2.1)*.045,Math.max(0,p[1]),p[2]+Math.cos(i*2.1)*.045];}),.014,{sides:4});
  const spot=()=>{let t=r();if(r.is(.5)){t=.5+(r()-.5)*.55;}const p=at(t,r.in(-Z,Z)*1.15);return [p[0]+r.in(-.11,.11),Math.max(.04,p[1]+r.in(-.1,.11)),p[2]+r.in(-.07,.07)];};
  const many=Math.round((s==='winter'?40:s==='spring'?380:520)*(.25+grown));
  for(let i=0;i<many;i++){const p=spot(),a=r()*TAU,e=r.in(.04,.075),c=Math.cos(a)*e,q=Math.sin(a)*e,up=r.in(-.03,.05);k.face('leaf',greens[r()*3|0],[[p[0]-c,p[1],p[2]-q],[p[0]+q*.5,p[1]+up,p[2]-c*.5],[p[0]+c,p[1]+up*.4,p[2]+q],[p[0]-q*.5,p[1]-up*.3,p[2]+c*.5]]);}
  const roses=Math.round((s==='winter'?0:s==='autumn'?14:s==='spring'?40:60)*(.3+grown)),m=M(k,col,'cloth',null,'rose'+col),heart=M(k,blendc(col,'#4a2a20',.3),'cloth',null,'rh'+col);
  for(let i=0;i<roses;i++){const p=spot(),R=r.in(.035,.055);k.ball('rose',i%4?m:heart,p,[R,R*.75,R],{rows:3,sides:6});}
  if(s==='winter'){const f=v=>Math.pow(Math.max(0,1-v*v*v*v),.45);k.sheet('snow',snowM(k),14,5,(a,b)=>{const u=-Math.cos(a*Math.PI),v=-Math.cos(b*Math.PI),p=at(.5+u*.2,v*(Z+.04));return [p[0],p[1]+.02+.075*f(u)*f(v)*(.6+.8*noise(a*9,b*4)),p[2]];},{out:[0,1,0]});}else if(s!=='summer')litter(k,r,s,14,()=>[r.in(-hw,hw),0,r.in(-.5,.5)]);});
})();
