'use strict';
// ---------------------------------------------------------------- clothes
// hem, belt, sleeve; front: how it closes; stiff: no folds. mat: what is drawn on the cloth.
// Hems in trunk lengths below the hips, for legs of the usual length beside the trunk.
const HEMS={hip:-.26,thigh:-.62,knee:-.92,ankle:-1.3};
const OUTFITS={
  tunic:{hem:'thigh',front:'neck',trim:'hem',belt:true,mat:sewn},
  lacedShirt:{hem:'hip',front:'laces',collar:'linen',sleeve:'full',belt:true,mat:sewn},
  kaftan:{hem:'knee',front:'clasps',trim:'all',collar:'trim',belt:'sash',pipes:9,mat:sewn},
  gown:{hem:'ankle',front:'bodice',trim:'hem',sleeve:'wide',belt:'cord',wide:1.2,bust:true,pipes:15,mat:sewn},
  robe:{hem:'ankle',front:'fold',trim:'front',sleeve:'wide',belt:'cord',wide:1.06,pipes:12,mat:sewn},
  furCoat:{hem:'knee',front:'open',fur:true,belt:true,wide:1.1,pipes:9,mat:sewn},
  jerkin:{hem:'hip',front:'laces',sleeve:'linen',seams:true,belt:true,color:'leather',kind:'leather',mat:sewn},
  gambeson:{hem:'thigh',front:'clasps',collar:'coat',belt:true,pipes:8,quilted:true,mat:sewn},
  plate:{hem:'thigh',front:'none',belt:true,color:'steel',kind:'metal',stiff:true,plate:true,wide:.98,mat:plated},
  mail:{hem:'thigh',front:'none',sleeve:'short',belt:true,color:'steel',kind:'leather',pipes:10,mail:true,mat:mailed}};
function mailed(B){return B.sc.mat(B.c.steel,'leather',mailTex);}
const mailTex=(u,v,h)=>{const r=Math.floor(v/.034),x=u/7.5+(r&1)*.5,a=x-Math.floor(x)-.5,b=v/.034-r-.5,d=Math.hypot(a*1.1,b);h.l+=(d<.2?-.34:d<.42?.14:-.12)-.1+(noise(u*.1,v*6)-.5)*.16;};
// Plates: a breastplate with a ridge and a rolled edge, hoops below the belt, mail under the hoops.
function plated(B,hem){const {sc,c}=B,mail=mailed(B),edge=sc.mat(blendc(c.metal,c.steel,.35),'metal'),gap=sc.mat(blendc(c.steel,'#0c0a18',.75),'cloth');return sc.mat(c.steel,'metal',(u,v,h)=>{const d=Math.abs(u);h.l+=(noise(u*.03,v*4)-.5)*.16;if(noise(u*.4+3,v*34)>.87)h.l-=.12;
  if(v<-.34){h.m=mail;mailTex(u,v,h);return;}if(Math.abs(d-90)<1.6){h.m=gap;return;}
  if(v<.16){const q=((.16-v)%.1)/.1;h.l+=q<.13?-.42:q<.3?.2:0;if(q>.3&&q<.62&&(((u+720)%30)<4.5))h.m=edge;if(v<-.31)h.m=edge;return;}
  if(d<90){if(d<1.6)h.l+=.25;else if(d<5)h.l-=.1;const e=.9-.0011*d;if(v>e){h.m=v>e+.035?mail:edge;if(v>e+.035)mailTex(u,v,h);}if(Math.abs(v-.3-.0012*d)<.012)h.l-=.35;}else{if(d>178)h.l-=.35;if(Math.abs(v-.5-.0012*(180-d))<.012)h.l-=.35;if(v>.93)h.m=edge;}});}
// Patterns woven or sewn into the cloth.
function woven(B,color){const {o,c}=B,M=x=>B.sc.mat(x,'cloth',grainOf,1.1),two=M(blendc(color,c.trim,.5)),dark=M(blendc(color,'#1c1424',.35)),p=[M(c.patch),M(c.cloth)];
  return (u,v,h)=>{if(o.weave==='stripes'){const x=((u+720)%24);if(x<7)h.m=two;}else if(o.weave==='check'){const a=((u+720)%30)<9,b=((v+20)%.17)<.05;if(a&&b)h.m=dark;else if(a||b)h.m=two;}
    else if(o.weave==='patches')for(const [l,y,s,k] of[[-36,-.28,13,0],[31,.62,10,1],[150,.55,14,0],[-122,-.32,13,1],[64,-.4,11,0]]){const a=Math.abs(apart(u,l))/s,b=Math.abs(v-y)/.085,e=Math.max(a,b);if(e<1){h.m=p[k];h.l+=.05;if(e>.86)h.l-=.18;else if(e>.68&&((u*1.1+v*160)&3)===0)h.l+=.22;}else if(e<1.12)h.l-=.14;}};}
function sewn(B,hem){const {o,c,sc,w}=B,t=OUTFITS[o.outfit],color=c[t.color||'coat'],M=(x,k='cloth',q=1.2)=>sc.mat(x,k,grainOf,q),trim=M(c.trim),trimDark=M(blendc(c.trim,'#5a3018',.4)),linen=M(c.linen),skin=sc.mat(c.skin,'skin',null),metal=sc.mat(c.metal,'metal',null,2.2),lace=M(t.front==='bodice'?c.leather:c.linen,'cloth',1.8),pattern=woven(B,color);
  return sc.mat(color,t.kind||'cloth',(u,v,h)=>{const d=Math.abs(u),X=u*.0017*w,x=Math.abs(X);if(o.weave!=='plain'&&!t.color)pattern(u,v,h);grainOf(u,v,h);if(t.kind==='leather')h.l+=(noise(u*.4,v*24)-.5)*.16;
    if(t.trim){const low=v-hem;if(low<.075){h.m=trim;if(Math.abs(low-.037)<.02&&(((u+720)%11)<5.5))h.m=trimDark;return;}if(low<.095)h.l-=.2;}else if(v-hem<.03)h.l-=.1;else if(v-hem<.045)h.l-=.16;
    if((t.trim==='all'||t.trim==='front')&&x<.0125){h.m=trim;if(x<.0022)h.l-=.3;else if(((v+9)%.07)<.03&&x<.009&&x>.0045)h.m=trimDark;}
    if(t.front==='neck'){const e=(v-.77)*.075;if(v>.77&&x<e+.002){h.m=skin;h.l-=.05;}else if(v>.74&&x<e+.0125)h.m=trim;else if(v>.5&&v<.76&&x<.0025)h.l-=.2;if(o.weave==='plain')for(const y of[.71,.62,.53])if(Math.hypot(X,(v-y)*.336)<.0068){h.m=metal;h.l=.1;}}
    else if(t.front==='laces'||t.front==='bodice'){const lo=t.front==='bodice'?.2:.5,e=t.front==='bodice'?.0165:.004+(v-lo)*.03;if(v>lo){if(x<e){h.m=t.front==='bodice'?linen:skin;h.l-=.12;}else if(x<e+.005)h.l-=.18;const q=((v-lo)/.1)%1,k=Math.floor((v-lo)/.1),z=(k&1?1-2*q:2*q-1)*(e+.004);if(v<.93&&(Math.abs(X-z)<.0036||Math.abs(X+z)<.0036)){h.m=lace;h.l+=.06;}}}
    else if(t.front==='clasps'){for(const y of[.86,.74,.62,.5,.38,.26])if(Math.abs(v-y)<.017&&x<.026){h.m=metal;h.l=x>.021?.2:0;}}
    else if(t.front==='fold'){const z=v>.12?mix(.004,-.05,step(.95,.12,v))*-1:.045,q=X-z*w;if(Math.abs(q)<.012)h.m=trim;else if(q>0&&q<.018)h.l-=.25;if(v>.86&&x<(v-.86)*.16){h.m=skin;h.l-=.1;}}
    else if(t.front==='open'){if(x<.02){h.m=linen;if(x>.016)h.l-=.25;else if(((v+9)%.13)<.03&&x<.004)h.m=metal;}}
    if(t.quilted){const q=((u+720)%15)/15,b=((v+9)%.13)/.13;h.l+=.16*Math.sin(q*Math.PI)-.12-(q<.1||q>.9?.2:0)-(b<.1?.1:0);}
    if(t.seams&&(Math.abs(d-62)<2.4||Math.abs(d-118)<2.4))h.l-=.25;if(!t.seams&&Math.abs(d-91)<1.6)h.l-=.1;});}

// ---------------------------------------------------------------- arms, hands and what they hold
const ROOT=.16; // how much of the sleeve, in arm lengths, lies on the shoulder before the joint
// The way of a sleeve: from the collar bone over the joint and down the arm; v<0 is before the joint.
function onShoulder(root,a,arm){const d=arm(0)[1],p=arm(.13)[0],l=len(sub(p,a)),b=add(root,mul(sub(a,root),.75)),c=sub(p,mul(d,l*.75)),at=t=>{const n=1-t;return add(add(mul(root,n*n*n),mul(b,3*t*n*n)),add(mul(c,3*t*t*n),mul(p,t*t*t)));};
  return Object.assign(v=>{if(v>=.13)return arm(v);const t=clamp((v+ROOT)/(.13+ROOT),0,1);return [at(t),unit(sub(at(Math.min(1,t+.02)),at(Math.max(0,t-.02))))];},arm);}
function arms(B){const {sc,j,f,c,o,K,r,T}=B,t=OUTFITS[o.outfit],F=TUNE.folds,tool=ACTIONS[o.action].tool,kind=t.sleeve||'plain',up=B.pose.bench&&B.pose.bench.kind!=='haul'?.25:1 /* wide sleeves are pushed up for work */,color=kind==='linen'?c.linen:c[t.color||'coat'],pattern=!t.color&&o.weave!=='plain'&&woven(B,color);
  const cuffM=sc.mat(kind==='linen'||kind==='full'?blendc(color,'#ffffff',.22):kind==='wide'?c.trim:t.trim?c.trim:blendc(color,'#241a2c',.25),'cloth',grainOf,1.2),end=kind==='wide'?up<1?.66:.8:kind==='short'?.48:.915;
  const cloth=t.mail?sc.mat(color,'leather',(u,v,h)=>mailTex(u*.6,v*1.05,h)):sc.mat(color,'cloth',(u,v,h)=>{if(pattern&&o.weave!=='patches')pattern(u*.6,v,h);grainOf(u,v,h);}),shirt=kind==='short'&&tex(B,c.linen);
  const bare=curve([[0,.0345],[.12,.036],[.3,.0325],[.48,.0255],[.6,.028],[.72,.026],[.9,.0175],[1,.016]].map(q=>[-q[0],q[1]]));
  const iron=t.plate&&sc.mat(c.steel,'metal',(u,v,h)=>{h.l+=(noise(u*.03,v*8)-.5)*.18;}),brass=t.plate&&sc.mat(blendc(c.metal,c.steel,.35),'metal');
  for(const n of['L','R']){const s=n==='L'?1:-1,a=add(j['shoulder'+n],app(f.chest,[-s*.014,-.006,0])),e=j['elbow'+n],d=j['hand'+n],way=onShoulder(add(j['shoulder'+n],app(f.chest,[-s*.054*K.broad,.012*T,-.004])),a,bent(a,e,d)),m=way.mid,dir=K.palm[n],from=sc.nv,hold=B.pose.hands&&B.pose.hands[n],busy=hold?!hold.flat&&hold.curl==null:n==='R'&&!!tool,down=mul(B.up,-1),bow=1-dot(unit(sub(e,a)),unit(sub(d,e))),trail=mul(sub(B.past.j['hand'+n],d),TUNE.drag),trailE=mul(sub(B.past.j['elbow'+n],e),TUNE.drag);
    // cloth hangs down and comes after the arm; along the arm it cannot go
    const fall=v=>{const [,q]=way(clamp(v,0,1)),t=mul(mixv(trailE,trail,step(.4,.9,v)),11),g=add(down,mul(t,1/(1+len(t)/.32))) /* cloth hangs: it leans after the arm, it never streams behind it */,l=len(g),k=mul(g,Math.min(1,1.35/l));return sub(k,mul(q,dot(k,q)));};let atV=-1,G;const hung=(v,q)=>{if(v!==atV){atV=v;G=fall(v);}const l=len(G);if(l<.02)return [0,0,0];const u=mul(G,1/l),x=dot(q,u)/(len(q)||1);if(kind!=='wide')return mul(G,r(loose(v))*.22*step(.1,.4,v)*(1-step(.86,.915,v)));const s=step(.42,.84,v),[,w]=way(v),y=cross(w,u);return add(mul(G,up*s**1.4*r(.055)*Math.pow((x+1)/2,1.6)),mul(y,-dot(q,y)*.3*s*l));};
    if(t.plate){const flesh=(v,A)=>r(bare(-v)[0]),ring=(name,m2,v0,v1,rad,rows=8,cols=16)=>tube(sc,name+' '+n,m2,way,rad,{rows,cols,v0,v1}),plateR=v=>r(.0445)*(v<0?mix(1,.55,step(0,ROOT,-v)):1);ring('arm',mailed(B),-ROOT,.93,(v,A)=>flesh(Math.max(v,0))*(v<0?mix(1,.5,step(0,ROOT,-v)):1)+r(.004),17,12);
      for(let i=3;i>=0;i--){const p=i?.035+i*.062:-.115,q=.12+i*.062;ring('pauldron',iron,p,q,(v,A)=>plateR(v)-r(.0012*i)+r(.0035)*((v-p)/(q-p))+.0025,i?5:9,18);ring('pauldron',brass,q-.01,q+.002,(v,A)=>plateR(v)-r(.0012*i)+r(.0035)+.0032,2,18);}
      ring('arm',iron,.3,m-.05,(v,A)=>flesh(v)+r(.0085),6);ring('arm',iron,m+.07,.93,(v,A)=>flesh(v)+r(.008+.006*step(.8,.93,v)),9);ring('cuff',brass,.915,.935,(v,A)=>flesh(v)+r(.0148),2);
      const [p,q]=way(m),x=unit(sub(way.side,mul(q,dot(way.side,q)))),y=cross(q,x);sc.ball('couter '+n,iron,add(p,mul(y,r(.005))),[x,q,y],[r(.034),r(.036),r(.037)],2,10,14);for(const k of[-1,1])sc.ball('couter '+n,brass,add(p,mul(x,k*r(.034))),[x,q,y],[r(.006),r(.017),r(.017)],2,6,10);
      B.sleeves.push([from,sc.nv]);hand(B,n,s,d,dir,busy,iron,hold);heldTool(B,n,tool,d);continue;}
    const crease=(v,A)=>F*(.0055*(.45+1.3*bow)*Math.sin((v-m)*62+bow*4)*bump(v-m,.12)*(.25+.75*bump(apart(A,180),75))+.006*(ridge(noise(A*.017+v*7+s*3+bow*1.4,v*5+2+bow))-.4)*step(.02,.2,v));
    const flesh=(v,A)=>r(bare(-v)[0])*(1+.1*bump(v-.24,.12)*Math.cos(A*RAD)**2);
    tube(sc,'arm '+n,B.m.skin,way,flesh,{rows:9,cols:10,v0:end-.12,v1:1});
    if(kind==='short'){tube(sc,'arm '+n,shirt,way,(v,A)=>flesh(v,A)+r(.0035)+crease(v,A),{rows:14,cols:12,v0:.36,v1:.93});}
    const loose={full:v=>.007+.012*bump(v-.76,.15),linen:v=>.007+.01*bump(v-.74,.16),wide:v=>.006+.036*step(m*.8,.84,v)**1.3,short:v=>.006+.004*v}[kind]||(()=>.0045);
    const slim=v=>v<0?mix(1,.5,step(0,ROOT,-v)):1,sleeve=(v,A)=>slim(v)*(flesh(Math.max(v,0),A)+r(loose(Math.max(v,0)))+(t.mail?.4:1)*crease(v,A));
    tube(sc,'arm '+n,cloth,way,sleeve,{rows:31,cols:14,v0:-ROOT,v1:end,drop:t.mail?null:hung});
    if(kind==='wide')tube(sc,'cuff '+n,cuffM,way,(v,A)=>sleeve(v,A)+.002,{rows:3,cols:14,v0:end-.05,v1:end+.002,drop:hung});
    else if(!t.mail)tube(sc,'cuff '+n,cuffM,way,(v,A)=>sleeve(v,A)+r(t.fur?.007:.002),{rows:4,cols:14,v0:end-.055,v1:end+.006,drop:hung});
    B.sleeves.push([from,sc.nv]);const fringe=sc.nv;if(t.fur)tufts(B,'fur',B.m.fur,34,i=>{const A=i*47,[p,q]=way(end-.045*hash(i)),x=unit(sub(way.side,mul(q,dot(way.side,q)))),y=cross(q,x),out=unit(add(mul(x,Math.sin(A)),mul(y,Math.cos(A))));return [add(p,mul(out,r(.027))),out,dir];},.02);
    B.fringes.push([fringe,sc.nv]);hand(B,n,s,d,dir,busy,null,hold);heldTool(B,n,tool,d);}}
function heldTool(B,n,tool,d){if(n==='R'&&tool)inHand(B,tool,d);else if(n==='L'&&B.pose.tongs)inHand(B,'tongs',d);}
// A hand: relaxed, half closed or a fist (`hold.curl` 0..1), closed round what it holds (`hold.grip` is the way that lies, else the tool's),
// or laid flat (`hold.flat`: the way of the fingers and of the palm). One hand for all: a palm, four fingers of three joints and a thumb; only their bends differ.
const FINGER=[[.031,.0094],[.036,0],[.034,-.0094],[.027,-.0184]]; // length, and place across the hand toward the thumb
function hand(B,n,s,d,dir,busy,glove,hold){const {sc,f}=B,skin=glove||B.m.skin,k=B.r(1)*TUNE.hands,name='hand '+n,flat=hold&&hold.flat;if(flat)dir=unit(B.put(flat[0]));
  const off=(v,a)=>unit(sub(v,mul(a,dot(v,a))));let thumb,inn,axis=null,O=d;
  if(busy){ // round a haft: the fingers lie across it, the knuckles on its far side, the tips come back under it
    axis=hold&&hold.grip?unit(B.put(hold.grip)):B.K.tool;thumb=axis;dir=off(dir,axis);inn=unit(cross(thumb,dir));if(dot(inn,f.chest[0])*s>0)inn=mul(inn,-1);O=add(d,mul(dir,.009*k));}
  else{thumb=off(flat?mul(f.chest[0],-s):add(f.chest[2],mul(f.chest[0],-s*.35)),dir);if(flat){thumb=off(thumb,dir);inn=off(B.put(flat[1]),dir);}else{inn=cross(thumb,dir);if(dot(inn,f.chest[0])*s>0)inn=mul(inn,-1);}}
  const put=(a,b,c)=>add(O,add(mul(dir,a*k),add(mul(thumb,b*k),mul(inn,c*k)))),c=busy?1:flat?0:clamp(hold&&hold.curl!=null?hold.curl:.2,0,1),palm=flat?unit(cross(dir,inn)):thumb;
  sc.ball(name,skin,busy?put(-.006,0,-.008):put(.017,0,0),[palm,dir,inn],[.0188*k,(busy?.019:.025)*k,.0112*k],2.5,9,12);
  FINGER.forEach(([l,x],i)=>{let way;
    if(busy){const R=.0122-.0004*i,a0=-1.75,round=a=>put(Math.cos(a)*R,x*.98,Math.sin(a)*R);way=[put(-.008,x,-.012),round(a0+.35),round(a0+1.15),round(a0+1.95),round(a0+2.75),round(a0+3.35+.1*(l-.03)*40)];}
    else{ // each finger is bent a little more than the one before it, and a loose hand fans them out
      const own=flat?0:clamp(c+(i-1.2)*.075*(1-c),0,1),fan=1+.22*(1-c);let a=(flat?.02:.08)+.8*own,p=[.033,.0008];way=[put(p[0],x,p[1])];
      for(const [q,t] of[[.45,1.2],[.31,.95],[.26,0]]){p=[p[0]+Math.cos(a)*l*q,p[1]+Math.sin(a)*l*q];way.push(put(p[0],x*mix(fan,.93,own),p[1]));a+=(flat?.04:.14)+t*own;}}
    tube(sc,name+' '+i,skin,curved(way,10),v=>.006*k*capped(v,.02,.2)*(1-.15*v),{rows:9,cols:7,side:thumb});});
  // the thumb: beside the hand when loose, across the fingers in a fist, round the other side of a haft
  const th=busy?[put(-.008,.016,-.006),put(.003,.017,.012),put(.013,.012,.013)]:[put(.006,.013,.001),put(.021,mix(.027,.022,c),mix(.003,.013,c)),put(mix(.039,.033,c),mix(.03,.004,c),mix(.009,.025,c))];
  tube(sc,name+' t',skin,curved(th,8),v=>.0069*k*capped(v,.02,.25)*(1-.15*v),{rows:6,cols:7,side:inn});}
// What is in a hand. d is the wrist; a tool lies along K.tool, and `toolA`, `toolF` (work.js) say where its end is.
function inHand(B,tool,d){const {sc,c,K,pose}=B,S=pose.toolS||1,T=tool==='tongs'?unit(sub(B.put(pose.tongs),d)):K.tool,at=k=>add(d,mul(T,k)),x=unit(cross(T,[.2,.3,1])),y=cross(T,x),wood=sc.mat(c.wood,'cloth',(u,v,h)=>{h.l+=(noise(u*.06,v*3)-.5)*.3;}),steel=sc.mat(c.steel,'metal',(u,v,h)=>{h.l+=(noise(u*.05,v*20)-.5)*.08;}),iron=sc.mat('#4e505c','metal'),wrap=sc.mat(c.leather,'leather',(u,v,h)=>{h.l+=((v*7+u/360)%1)<.3?-.2:.05;}),gold=sc.mat(c.metal,'metal'),way=(a,b)=>v=>[at(mix(a,b,v)),T];
  // the side a tool strikes with, fixed to the figure so that it looks the same from every side
  const face=unit(cross(B.put([1,0,0]),T)),across=cross(T,face),a=pose.toolA||(TOOLS[tool]?TOOLS[tool].a*S:0),f=pose.toolF??(TOOLS[tool]?TOOLS[tool].f*S:0),
    haft=(a0,a1,r,name='grip')=>tube(sc,name,wood,way(a0,a1),v=>r*S*(1+.1*Math.cos(v*9))*capped(v,.03,.03),{rows:12,cols:8,side:x}),
    head=(name,mat,c0,along,out,thin,n=6)=>sc.ball(name,mat,c0,[T,out,unit(cross(T,out))],[along,thin[0],thin[1]],n,9,14);
  if(tool==='sword'){tube(sc,'grip',wrap,way(-.045,.045),()=>.0072,{rows:5,cols:8,side:x});sc.ball('grip',gold,at(-.054),[x,T,y],[.012,.012,.009],2,7,10);
    tube(sc,'guard',gold,v=>[add(add(at(.048),mul(x,mix(-.045,.045,v))),mul(T,.008*(2*v-1)**2)),x],v=>.0058+.003*(2*v-1)**2,{rows:7,cols:8,side:y});
    sc.surf('blade',steel,14,8,(v,A)=>{const k=v>.88?Math.sqrt(Math.max(0,(1-v)/.12)):1,s=Math.sin(A),q=Math.cos(A),e=.0135*(1-.35*v)*k,i=Math.max(Math.abs(s),1e-3);return add(at(mix(.05,.4,v)),add(mul(x,e*s),mul(y,.0036*k*Math.sign(q)*(1-i)*(Math.abs(s)<.3?.55:1))));});}
  else if(tool==='hammer'){haft(-.045*S,a+.012*S,.0082);head('hammer',steel,add(at(a),mul(face,.001)),.022*S,face,[f,.02*S],7);head('hammer',iron,at(a),.026*S,face,[f*.55,.024*S],5);}
  else if(tool==='hoe'){haft(pose.toolButt??-.19*S,a+.008*S,.0092);
    // the eye on the end of the haft, and the blade turned down from it
    head('hoe',iron,at(a),.015*S,face,[.016*S,.016*S],4);sc.surf('hoe',steel,8,12,(v,A)=>{const w=(.022+.02*v)*S,thick=.0045*(1-.7*v)*S;return add(add(at(a-.008*S*v),mul(face,v*f)),add(mul(across,Math.sin(A)*w),mul(T,Math.cos(A)*thick)));});}
  else if(tool==='axe'){haft(pose.toolButt??-.12*S,a+.02*S,.0095);sc.surf('axe',steel,10,14,(v,A)=>{const q=v*f,w=(.016+.022*step(.45,1,v))*S,thick=(.011*(1-v)+.0008)*S;return add(add(at(a),mul(face,q-(1-v)*.012*S)),add(mul(T,Math.sin(A)*w),mul(across,Math.cos(A)*thick)));});head('axe',iron,at(a),.018*S,face,[.016*S,.013*S],4);}
  else if(tool==='saw'){
    // a closed handle round the hand, the blade narrowing to its end, teeth on the striking side
    const loop=[];for(let i=0;i<=16;i++){const q=i/16*TAU;loop.push(add(at(.012*S+Math.cos(q)*.034*S),mul(face,(.006+Math.sin(q)*.03)*S)));}tube(sc,'grip',wood,curved(loop,30),()=>.0085*S,{rows:30,cols:8,side:across});
    const L=a+.12*S;sc.surf('saw',steel,30,8,(v,A)=>{const k=mix(.035*S,L,v),low=f,high=f-mix(.07,.026,v)*S,tooth=(1-Math.abs((v*26%1)*2-1))*.005*S,q=Math.cos(A);return add(add(at(k),mul(face,q>0?mix((low+high)/2,low+tooth-.005*S,q):mix((low+high)/2,high,-q))),mul(across,Math.sin(A)*.0022));});}
  else if(tool==='tongs'){const L=len(sub(B.put(pose.tongs),d));for(const q of[-1,1])tube(sc,'tongs',iron,curved([add(at(-.05*S),mul(x,q*.014*S)),add(at(.012*S),mul(x,q*.007*S)),add(at(L*.72),mul(x,-q*.008*S)),add(at(L),mul(x,q*.011*S))],14),()=>.0058*S,{rows:18,cols:6,side:y});sc.ball('tongs',iron,at(L*.72),[x,T,y],[.009*S,.009*S,.009*S],2,6,8);}
  else if(tool==='needle'){tube(sc,'needle',steel,way(a-.04*S,a),v=>.0024*(1-.6*v),{rows:6,cols:6,side:x});}}
// Short tufts: fur and plumes. where(i) gives a place, outward, and the way it lies.
function tufts(B,name,mat,n,where,long){const m=Math.round(n*TUNE.strands);for(let i=0;i<m;i++){const [p,o,way]=where(i),l=long*(.7+.6*hash(i+5)),v=unit(add(way,[(hash(i)-.5)*.9,(hash(i+1)-.5)*.5,(hash(i+2)-.5)*.6]));B.sc.lock(name,mat,[p,add(p,add(mul(v,l*.5),mul(o,l*.42))),add(p,add(mul(v,l),mul(o,l*.3)))],[o,o,o],t=>l*.3*(1-.75*t),i);}}

// ---------------------------------------------------------------- legs and boots
function legs(B){const {sc,j,f,c,o,K,r,thick}=B,t=OUTFITS[o.outfit],iron=t.plate&&sc.mat(c.steel,'metal',(u,v,h)=>{h.l+=(noise(u*.03,v*8)-.5)*.18;if(Math.abs(u)<2.5)h.l+=.2;}),brass=t.plate&&sc.mat(blendc(c.metal,c.steel,.35),'metal'),F=TUNE.folds,trousers=tex(B,c.trousers,'cloth',(u,v,h)=>{if(Math.abs(apart(u,88))<4)h.l-=.14;}),boot=sc.mat(c.boots,'leather',(u,v,h)=>{h.l+=(noise(u*.05,v*9)-.5)*.2;}),sole=sc.mat(blendc(c.boots,'#0e0a10',.55),'cloth'),cuff=sc.mat(blendc(c.boots,'#d8b080',.25),'leather',grainOf),strap=sc.mat(c.leather,'leather'),metal=sc.mat(c.metal,'metal',null,2);
  const R=curve([[0,.042],[.18,.053],[.36,.045],[.5,.0345],[.62,.0355],[.75,.031],[.92,.0215],[1,.021]].map(q=>[-q[0],q[1]])),rad=(v,A)=>r(R(-v)[0])*(1+.13*bump(v-.64,.1)*Math.max(0,-Math.cos(A*RAD))+.1*bump(v-.2,.15)*Math.cos(A*RAD)**2);
  for(const n of['L','R']){const s=n==='L'?1:-1,hip=add(j['hip'+n],mul(B.up,.012)),foot=j['foot'+n],way=bent(hip,j['knee'+n],foot),m=way.mid,from=sc.nv,M=f['foot'+n],top=.74;
    tube(sc,'leg '+n,trousers,way,(v,A)=>rad(v,A)+r(.004)+F*(.0045*Math.sin((v-m)*70)*bump(v-m,.07)*bump(apart(A,180),80)+.006*(ridge(noise(A*.016+v*5+s,v*7))-.4)+.005*Math.sin(v*95+A*.02)*bump(v-top+.03,.05)),{rows:26,cols:14,v1:top+.03});
    if(!t.plate)tube(sc,'boot '+n,boot,way,(v,A)=>rad(v,A)+r(.0065)+.0028*Math.sin(v*120+A*.03)*bump(v-.93,.045),{rows:11,cols:14,v0:top,v1:1});
    if(!t.plate)tube(sc,'cuff boot '+n,cuff,way,(v,A)=>rad(v,A)+r(.0105)+.0015*Math.sin(A*.05+v*9),{rows:4,cols:14,v0:top-.015,v1:top+.045});
    if(t.plate){const ring=(m2,v0,v1,rad,rows=9,name='boot ')=>tube(sc,name+n,m2,way,rad,{rows,cols:16,v0,v1});ring(iron,.3,m-.06,(v,A)=>rad(v,A)+r(.0085));ring(iron,m+.07,1,(v,A)=>rad(v,A)+r(.0085),12);ring(brass,m+.065,m+.085,(v,A)=>rad(v,A)+r(.0105),2);const [p,q]=way(m),x=unit(sub(way.side,mul(q,dot(way.side,q)))),y=cross(q,x);sc.ball('poleyn '+n,iron,add(p,mul(y,r(.006))),[x,q,y],[r(.04),r(.043),r(.043)],2,10,14);for(const k of[-1,1])sc.ball('poleyn '+n,brass,add(p,mul(x,k*r(.04))),[x,q,y],[r(.006),r(.021),r(.021)],2,6,10);}
    const feet=sc.nv,k=TUNE.feet,H=K.ankle,W=r(.0265)*k,[L,,ball]=K.sole,up=rx(-K.toe[n]);
    sc.surf('boot '+n,t.plate?sc.mat(c.steel,'metal',(u,v,h)=>{const q=(v*9)%1;h.l+=q<.2?-.35:.05;if(Math.abs(u)>108)h.m=sole;}):sc.mat(c.boots,'leather',(u,v,h)=>{h.l+=(noise(u*.05,v*9)-.5)*.2;if(Math.abs(u)>108)h.m=sole;else if(Math.abs(u)>98)h.l-=.2;else if(Math.abs(v-.46)<.03&&Math.abs(u)<100)h.l-=.12;}),15,16,(v,a)=>{const e=Math.sqrt(Math.max(0,1-Math.max(0,1-v/.2)**2))*Math.sqrt(Math.max(0,1-Math.max(0,(v-.72)/.28)**2)),wide=W*(.78+.3*step(.35,.72,v))*e,hi=(H*mix(1.55,.62,step(.22,.86,v)))*e,x=Math.sin(a),y=Math.cos(a),bend=s*.006*step(.4,1,v);let q=[wide*Math.sign(x)*Math.pow(Math.abs(x),.8)-bend,-H*.98+(y>0?hi*Math.pow(y,.75):y*H*.05),-L*.3+v*L];const t=step(-.02,.02,q[2]-ball);if(t&&K.toe[n]>.01){const a=[0,-H*.98,ball];q=mixv(q,add(a,app(up,sub(q,a))),t);} // the toes stay on the ground while the heel rises
      return add(foot,app(M,q));});
    B.limbs.push([from,sc.nv]);if(t.plate)continue;
    tube(sc,'strap boot '+n,strap,way,(v,A)=>rad(v,A)+r(.0105),{rows:3,cols:14,v0:.9,v1:.935});const [p,q]=way(.918),side=unit(sub(way.side,mul(q,dot(way.side,q))));sc.ball('strap boot '+n,metal,add(p,mul(side,s*r(.033))),M,[.005,.008,.008],4,5,8);B.limbs.push([feet,sc.nv]);}}

// ---------------------------------------------------------------- on top: belts, collars, aprons, cloaks, packs
function trimmings(B){const {sc,c,o,w,T,f,W}=B,t=W.t,Y0=W.BY,wrapped=!!HATS[o.hat].wrap,rise=A=>.11*Math.max(0,B.thick-1.45)*bump(Math.abs(A)-90,55); /* a collar lies on a thick shoulder too */
  if(wrapped);else if(t.collar){const M=tex(B,t.collar==='linen'?c.linen:t.collar==='coat'?blendc(c.coat,'#ffffff',.08):c.trim);W.layer('collar',M,-172,172,1.07,.985,(A,Y)=>.006+(.005+rise(A))*step(1.07,.99,Y));}
  else if(!t.fur&&!t.plate)W.layer('collar',t.mail?tex(B,c.leather,'leather'):t.trim?tex(B,c.trim):W.t.color?tex(B,c.leather,'leather'):tex(B,blendc(c.coat,'#241a2c',.25)),-180,180,1.075,1.03,(A,Y)=>.0055+rise(A)*step(1.075,1.04,Y));
  if(t.fur){const Fm=B.m.fur;if(!wrapped)W.layer('collar',Fm,-180,180,1.07,.945,(A,Y)=>.018*bump(Y-1,.07)+.008);if(!wrapped)tufts(B,'fur',Fm,150,i=>{const s=W.at(i*137.5,mix(1.045,.96,hash(i)));return [add(s.p,mul(s.n,.009)),s.n,mul(B.up,-1)];},.026);tufts(B,'fur',Fm,130,i=>{const s=W.at(i*137.5,W.hem+.05*hash(i));return [s.p,s.n,mul(B.up,-1)];},.024);for(const q of[-1,1]){W.layer('fur',Fm,q*17-7,q*17+7,.9,W.hem+.01,.007);}tufts(B,'fur',Fm,260,i=>{const s=W.at((i&1?17:-17)+11*(hash(i)-.5),mix(.88,W.hem,hash(i+3)));return [add(s.p,mul(s.n,.004)),s.n,add(mul(B.up,-1),mul(f.chest[0],(i&2?.7:-.7)))];},.018);}
  if(t.plate)W.layer('collar',sc.mat(c.steel,'metal',(u,v,h)=>{const q=((1.05-v)%.045)/.045;h.l+=q<.2?-.35:.08;}),-180,180,1.07,.965,(A,Y)=>.008+.004*step(1.05,.95,Y));
  over(B);
  if(!t.belt)return;const cord=t.belt==='cord',sash=t.belt==='sash',half=cord?.022:sash?.075:.042,col=cord?c.linen:sash?c.band:c.leather,lift=(o.over==='none'||o.over==='cloak'?0:.008)+.007,M=sc.mat(col,cord||sash?'cloth':'leather',(u,v,h)=>{if(cord)h.l+=((u/9+v*40)%1+1)%1<.4?-.22:.1;else if(sash)h.l+=(noise(u*.03,v*60)-.5)*.5;else{h.l+=(noise(u*.3,v*30)-.5)*.14;if(Math.abs(Math.abs(v-Y0)-half*.7)<.007)h.l+=.16;}}),metal=sc.mat(c.metal,'metal',null,1.6);
  // over the folds of a bent belly the belt lies outside of all cloth that comes before it
  const folds=(A,Y)=>{const s=W.at(A,Y);let most=0;for(let y=Y+.24;y>Y-.13;y-=.03){const q=sub(W.at(A,y).p,s.p),out=dot(q,s.n);if(out>most&&len(sub(q,mul(s.n,out)))<.014)most=out;}return Math.min(most,.035);};
  if(o.over!=='tabard'||!cord)W.layer('belt',M,-180,180,Y0+half,Y0-half,(A,Y)=>lift+folds(A,Y)+(sash?.005*bump(Y-Y0,half*.6):0));
  if(cord||sash){const s=W.at(24,Y0),at=add(s.p,mul(s.n,lift+.004));sc.ball('belt',M,at,f.pelvis,[.013,.013,.01],2,6,9);for(const [q,l] of[[-.004,.42],[.015,.34]]){const P=[],N=[];for(let i=0;i<7;i++){const y=Y0-i/6*l,a=W.at(24+q*500+i*.6,Math.max(y,W.hem));P.push(add(a.p,mul(a.n,lift+.003)));N.push(a.n);}sc.lock('belt',M,P,N,()=>cord?.0052:.0125,1,.5);if(cord)sc.ball('belt',M,P[6],f.pelvis,[.008,.012,.008],2,5,7);}return;}
  const s=W.at(0,Y0),at=add(s.p,mul(s.n,lift)),X=f.pelvis[0],U=B.up,ring=[];for(let i=0;i<=12;i++){const a=i/12*TAU,q=v=>Math.sign(v)*Math.pow(Math.abs(v),.45);ring.push(add(at,add(mul(X,q(Math.sin(a))*.0155),mul(U,q(Math.cos(a))*.0185))));}sc.lock('buckle',metal,ring,ring.map(()=>s.n),()=>.0042,0,.8);sc.lock('buckle',metal,[add(at,mul(X,-.014)),at,add(at,mul(X,.013))],[s.n,s.n,s.n],()=>.003,0,.8);
  {const P=[],N=[];for(let i=0;i<5;i++){const a=W.at(9+i*2.2,Y0-.03-i*.055);P.push(add(a.p,mul(a.n,lift+.002)));N.push(a.n);}sc.lock('belt',M,P,N,()=>.0085,0,.3);}
  // a pouch with a flap and a small knife in its sheath
  const q=W.at(62,Y0-.12),R=mm(f.pelvis,ry(62*RAD)),leather=sc.mat(blendc(c.leather,'#2a1810',.2),'leather',(u,v,h)=>{h.l+=(noise(u*.05,v*7)-.5)*.2;}),p=add(q.p,mul(q.n,lift+.008));sc.ball('pouch',leather,p,R,[.022,.027,.013],3,9,14);sc.ball('pouch flap',M,add(p,add(mul(U,.011),mul(q.n,.002))),R,[.0235,.0165,.0142],3,7,14);sc.ball('pouch flap',metal,add(p,add(mul(U,-.004),mul(q.n,.0165))),R,[.0045,.0045,.003],2,5,7);
  if(o.build*100%2<1){const k=W.at(-70,Y0-.05),a=add(k.p,mul(k.n,lift+.004)),b=add(a,add(mul(U,-.075),mul(X,-.008)));tube(sc,'sheath',leather,v=>[mixv(a,b,v),unit(sub(b,a))],v=>.0088*(1-.45*v)*capped(v,.01,.12),{rows:7,cols:8,side:X});tube(sc,'sheath',sc.mat(c.wood,'cloth'),v=>[mixv(a,add(a,mul(U,.036)),v),U],v=>.0062*(1+.2*Math.sin(v*5)),{rows:5,cols:7,side:X});}}
const OVERS={none:0,apron:1,leatherApron:1,tabard:1,waistcoat:1,cloak:1};
function over(B){const {sc,c,o,W,w,f}=B,k=o.over,U=B.up,Y0=W.BY;
  if(k==='apron'||k==='leatherApron'){const hide=k==='leatherApron',M=sc.mat(hide?c.leather:c.linen,hide?'leather':'cloth',(u,v,h)=>{const d=Math.abs(u);grainOf(u,v,h);if(hide)h.l+=(noise(u*.06,v*4)-.5)*.26-.1*bump(v+.1,.2)*noise(u*.2,v*9);else{const s=noise(u*.05+9,v*5);if(s>.72&&v<.3)h.l-=.14;}if(v<-.12&&v>-.4&&d<21){if(v>-.15)h.l-=.2;if(d>18.5)h.l-=.16;if(d<1)h.l-=.14;}if(v>.8&&v<.82)h.l-=.2;}),low=Math.max(W.hem+.02,-.74*B.K.fall);
    W.layer('apron',M,-33,33,.86,Y0+.02,.0065);W.layer('apron',M,-66,66,Y0+.02,low,(A,Y)=>.0065+.003*Math.sin(A*.17));
    for(const s of[-1,1])W.strap('apron',M,[[s*30,.85],[s*36,.93],[s*48,.985],[s*100,1.0],[s*160,.97]],.0075,.008);W.layer('apron',M,-180,180,Y0+.026,Y0-.02,.0075);const a=W.at(180,Y0),p=add(a.p,mul(a.n,.012));for(const s of[-1,1]){sc.lock('apron',M,[p,add(p,add(mul(f.pelvis[0],s*.022),mul(U,.013))),add(p,add(mul(f.pelvis[0],s*.024),mul(U,-.008))),p],[a.n,a.n,a.n,a.n],()=>.0055,0,.4);sc.lock('apron',M,[p,add(p,add(mul(f.pelvis[0],s*.012),mul(U,-.03))),add(p,add(mul(f.pelvis[0],s*.02),mul(U,-.07)))],[a.n,a.n,a.n],()=>.007,0,.3);}}
  if(k==='tabard'){const gold=sc.mat(c.metal,'cloth',grainOf,1.4),M=sc.mat(c.band,'cloth',(u,v,h)=>{grainOf(u,v,h);const d=Math.min(Math.abs(u),180-Math.abs(u));const x=d/20,y=(v-.52)/.17;if(x+Math.abs(y)<1){h.m=gold;if(x+Math.abs(y)<.55)h.m=M;}if(d>42||v<low+.05)h.m=gold;}),low=W.hem+.04;for(const q of[0,180])W.layer('tabard',M,q-47,q+47,.98,low,.0085);}
  if(k==='waistcoat'){const metal=sc.mat(c.metal,'metal',null,2),M=sc.mat(c.patch,'cloth',(u,v,h)=>{grainOf(u,v,h);const d=Math.abs(u);if(d<15)h.l+=.1;if(d>15&&d<17.5)h.l-=.2;if(Math.abs(v-.36)<.012&&d>30&&d<60)h.l-=.3;if(d>9&&d<14.5&&((v+9)%.13)<.04)h.m=metal;});W.layer('waistcoat',M,9,351,.95,-.14,.0085);}}
const CLOAK=curve([[1.03,.052,.046],[.97,.09,.06],[.88,.126,.075],[.7,.136,.088],[.4,.137,.095],[0,.142,.104],[-.6,.152,.116],[-1.3,.166,.13]]);
function cloak(B){if(B.o.over!=='cloak')return;const {sc,c,f,T,w,j,o,W,thick,up,past}=B,late=TUNE.drag,slip=(v=>mul(sub(v,mul(up,dot(v,up))),late))(sub(past.j.chest,j.chest)),move=Math.min(1,ACTIONS[o.action].speed||0),t=OUTFITS[o.outfit],NR=Math.round(30*sc.fine),NC=34,fall=B.K.fall,low=-1.22*fall,front=curve([[1.03,24],[.93,30],[.8,52],[.62,92],[.4,103],[-1.3,106]]),Z=unit(sub(f.chest[2],mul(up,dot(f.chest[2],up)))),X=cross(up,Z);
  const rows=[];let before=null;for(let i=0;i<=NR;i++){const Y=mix(1.03,low,Math.pow(i/NR,1.35)),h=step(.8,.4,Y),down=clamp((.7-(Y<0?Y/fall:Y))/1.9,0,1),g=Math.min(1,late)*step(.7,-.6,Y),cen=add(Y>.52?W.axis(Y):add(j.chest,mul(up,(Y-.52)*T)),mul(slip,down)),X2=unit(mixv(mixv(f.chest[0],X,h),past.f.chest[0],g)),Z2=unit(mixv(mixv(f.chest[2],Z,h),past.f.chest[2],g));rows.push({Y,c:cen,X:X2,Z:Z2,down,edge:[front(Y)[0],front(Y)[0]]});}
  // an arm that goes out of the cloak pushes its edge back
  const OUT=Y=>Y>.94?.15:Y>.6?.2:.23;for(const [a,b] of B.sleeves)for(let q=a*8;q<b*8;q+=16){const p=[V[q],V[q+1],V[q+2]],y=.52+dot(sub(p,j.chest),up)/T,i=y>1.03?-1:Math.round(Math.pow((1.03-y)/(1.03-low),1/1.35)*NR);if(i<0||i>NR)continue;const R=rows[i],v=sub(p,R.c),x=dot(v,R.X),z=dot(v,R.Z);if(Math.hypot(x,z)<OUT(R.Y))continue;const A=Math.atan2(x,z)/RAD,e=x>0?0:1;if(Math.abs(A)<148)R.edge[e]=Math.max(R.edge[e],Math.abs(A)+9);}
  for(const e of[0,1]){for(let i=1;i<=NR;i++)rows[i].edge[e]=Math.max(rows[i].edge[e],rows[i-1].edge[e]-5);for(let i=NR-1;i>=0;i--)rows[i].edge[e]=Math.max(rows[i].edge[e],rows[i+1].edge[e]-5);}
  const angle=(R,k)=>mix(R.edge[0],360-R.edge[1],k/NC);
  for(const R of rows){const [pw,pd]=CLOAK(R.Y<0?R.Y/fall:R.Y),lag=move*.05*R.down+.004*TUNE.wind*R.down*Math.sin(B.beat-R.down*3);R.r=[];R.dirs=[];for(let k=0;k<=NC;k++){const a=angle(R,k)*RAD,x=Math.sin(a)*pw*w,z=Math.cos(a)*pd*w,l=Math.hypot(x,z);R.dirs.push(add(mul(R.X,x/l),mul(R.Z,z/l)));R.r.push(l+Math.max(0,-z/l)*lag);}}
  const beneath=reach(sc,[...B.worn,...B.sleeves,...B.fringes,...B.limbs,...B.wrapped?[B.wrapped]:[]],rows,up,Y=>(Y>.94?B.wrapped?.2:.16:Y>.6?.27:Y>0?.36:.6)*Math.max(1,w));lifted(rows,beneath,rows.findIndex(q=>q.Y<.72));
  for(let i=0;i<=NR;i++){const {r,edge,down,Y}=rows[i],n=beneath[i];for(let k=0;k<=NC;k++)if(n[k]>0)r[k]=Math.max(r[k],n[k]+.008);taut(r,Math.round(NC*360/(360-edge[0]-edge[1])),false);if(before)for(let k=0;k<=NC;k++)r[k]=Math.max(r[k],Y>.75?0:before[k]*.96);before=r.slice();
    rows[i].r=r.map((q,k)=>{const A=angle(rows[i],k);return q+TUNE.folds*(.007+.024*down)*(Math.pow(.5+.5*Math.sin(A*RAD*13+2*noise(A*.03,Y+4)+TUNE.wind*.25*Math.sin(B.beat-down*4)),1.3)+.0);});}
  const trim=sc.mat(c.trim,'cloth',grainOf,1.3),lining=sc.mat(blendc(c.cloak,'#d8b890',.18),'cloth',grainOf),M=sc.mat(c.cloak,'cloth',(u,v,h)=>{grainOf(u,v,h);if(v>.955&&v<.99)h.m=trim;if(u<3||u>97)h.m=trim;}),n0=sc.nv;
  const load=B.load,under=(i,p)=>{const R=rows[i],v=sub(p,R.c),x=dot(v,R.X),z=dot(v,R.Z);let a=Math.atan2(x,z)/RAD;if(a<0)a+=360;const k=Math.round((a-R.edge[0])/(360-R.edge[1]-R.edge[0])*NC);let n=0;for(let g=Math.max(0,i-1);g<=Math.min(NR,i+1);g++)for(let b=Math.max(0,k-1);b<=Math.min(NC,k+1);b++)n=Math.max(n,beneath[g][b]);return Math.hypot(x,z)-n;},
    // pressed flat, but only as far as a sleeve leaves room
    flat=(i,k,thin)=>{const R=rows[i],p=add(R.c,mul(R.dirs[k],R.r[k]-thin));if(!load)return p;const q=load.press(p,thin);if(q===p)return p;for(let t=1;t>.05;t-=.125){const m=mixv(p,q,t);if(under(i,m)>.006-thin)return m;}return p;};
  sc.surf('cloak',M,0,0,(v,a,i,k)=>flat(i,k,0),{rowsAt:rows.map((_,i)=>i/NR),colsAt:Array.from({length:NC+1},(_,k)=>k*100/NC)});sc.surf('cloak',lining,0,0,(v,a,i,k)=>flat(i,k,.0045),{rowsAt:rows.map((_,i)=>i/NR),colsAt:Array.from({length:NC+1},(_,k)=>k*100/NC)});
  B.marks.push([n0,sc.nv]);const metal=sc.mat(c.metal,'metal',null,1.8),ends=[];for(const k of[0,NC]){const q=rows[Math.round(NR*.045)],p=add(q.c,mul(q.dirs[k],q.r[k]));ends.push(p); /* on the cloak's own two edges, which it holds */sc.ball('clasp',metal,p,f.chest,[.0115,.0115,.007],2,7,10);}const mid=add(mixv(ends[0],ends[1],.5),app(f.chest,[0,-.012,.012]));sc.lock('clasp',metal,[ends[0],mid,ends[1]],[f.chest[2],f.chest[2],f.chest[2]],()=>.004,0,.7);}
const CARRY={none:0,backpack:1,basket:1,sack:1,shield:1};
// The load on the back: the two places of its near side, upper and lower, as [height, depth] of its own measure.
const NEAR={backpack:[[.06,-.002],[-.07,.008]],basket:[[.06,-.007],[-.09,-.022]],sack:[[.018,-.01],[-.055,-.014]],shield:[[.05,-.016],[-.07,-.016]]},
  BIG=1.3,ownAt=([y,z])=>[y*BIG-.012,z*BIG+.004];
// How far the load is on its way from the back (0) to the ground (1).
const laidOf=pose=>pose.laid??(pose.bench?1:0);
// Lays those two places on the shoulder blades and the lower back, a cloak's thickness off, and leans the load to match.
function loadPlace(B){const k=B.o.carry,laid=laidOf(B.pose);if(!CARRY[k]||laid>=1)return null;const {f,W,T,j,up,past}=B,[a,c]=NEAR[k].map(ownAt),Yu=.82,Yl=Yu-(a[0]-c[0])/T,U=W.at(180,Yu).p,u=unit(sub(U,W.at(180,Yl).p)),
    X=(x=>unit(sub(x,mul(u,dot(x,u)))))(add(f.chest[0],W.frame(Yl)[0])) /* half the twist of the waist */,Z=(z=>dot(z,f.chest[2])<0?mul(z,-1):z)(cross(X,u)),th=Math.atan2(a[1]-c[1],a[0]-c[0]),Y1=sub(mul(u,Math.cos(th)),mul(Z,Math.sin(th))),Z1=add(mul(u,Math.sin(th)),mul(Z,Math.cos(th))),
    gap=B.o.over==='cloak'?.0135:.0015,zn=y=>a[1]+(y-a[0])*(a[1]-c[1])/(a[0]-c[0]);
  let at=sub(sub(U,mul(Z,gap)),add(mul(Y1,a[0]),mul(Z1,a[1]))),over=0;
  // a round back presses a little into the load, and no deeper
  for(let i=0;i<=8;i++)for(const A of[146,163,180,197,214]){const d=sub(W.at(A,mix(Yl-.06,Yu+.1,i/8)).p,at),y=dot(d,Y1);if(y>c[0]-.02&&y<a[0]+.02&&Math.abs(dot(d,X))<.066)over=Math.max(over,zn(y)+gap-dot(d,Z1)-.008);}
  at=sub(at,mul(Z1,over));
  // it lags behind the body and bounces, sliding along the back
  at=add(at,mul(Y1,clamp(dot(sub(past.j.chest,j.chest),up)*.9*TUNE.weight,-.012,.012)));
  // cloth under it lies flat against the back, and as it was beside and below it
  const press=(p,under=0)=>{const d=sub(p,at),x=dot(d,X),y=dot(d,Y1),z=dot(d,Z1),n=zn(clamp(y,c[0],a[0]))+under;if(z>=n)return p;const w=(1-step(0,.4,laid))*(1-step(.115,.155,Math.abs(x)))*step(c[0]-.09,c[0]-.035,y)*(1-step(a[0]+.04,a[0]+.085,y));return add(p,mul(Z1,(n-z)*w));};
  return {M:[X,Y1,Z1],at,press};}
// Whoever works has put the load down: it stands on the ground behind and to the left, out of the way of the tool; a shield leans.
const LAID={backpack:[.14,-.3],basket:[.155,-.4],sack:[.136,-.5],shield:[.165,.3]}; // [height of its middle over the ground, how it is turned or leans]
// How far a body that lies has to go to touch the ground all along, its hips over the place where it stood.
function toGround(B,first,down,stand){const n=stand[1],a=B.view[1],back=B.at(0,0,0);let low=dot(back,n)-B.h*.52;for(let q=first*8;q<B.sc.nv*8;q+=8)low=Math.min(low,V[q]*n[0]+V[q+1]*n[1]+V[q+2]*n[2]);
  return add(mul(n,-low*step(0,.08,down)),mul(sub(a,mul(n,dot(a,n))),-B.K.hipY));}
function carry(B){const k=B.o.carry;if(!CARRY[k])return;const {sc,c,f,W,j}=B,laid=laidOf(B.pose),down=laid>0,load=B.load,big=BIG,back=-.004;
  let M,at0;
  if(down){const s=wkMeasures(B.o).k,G=mm(B.stand0,k==='shield'?mm(ry(-.5),rx(-LAID[k][1])):ry(LAID[k][1])),ground=sub(B.stand([.33*s,LAID[k][0],-.3*s]),B.shift);
    if(!load){M=G;at0=ground;}else{ // on the way: off the shoulder to the left, past the hip at arm's length, down; turning as it goes
      const t=laid,u=1-t,c1=add(load.at,B.put([.22*s,0,-.1*s])),c2=B.put([.46*s,.4*s,-.14*s]),Y=unit(mixv(load.M[1],G[1],t)),Z=(z=>unit(sub(z,mul(Y,dot(z,Y)))))(mixv(load.M[2],G[2],t)),X=cross(Y,Z);
      at0=add(add(mul(load.at,u*u*u),mul(c1,3*u*u*t)),add(mul(c2,3*u*t*t),mul(ground,t*t*t)));M=[dot(X,load.M[0])<0?mul(X,-1):X,Y,Z];}}
  else{M=load.M;at0=load.at;}
  const put=(x,y,z)=>add(at0,app(M,[x*big,y*big-.012,z*big-back])),leather=sc.mat(c.leather,'leather',(u,v,h)=>{h.l+=(noise(u*3,v*20)-.5)*.2;}),metal=sc.mat(c.metal,'metal',null,1.8);
  // one strap or cord: from the top of the load over a shoulder, across the chest, under the other arm and back to its foot
  const sling=(mat,from,to,wide)=>{const P=[from],N=[M[2]];for(const [a,y] of[[-150,.92],[-100,.99],[-60,.975],[-36,.88],[-14,.72],[10,.55],[34,.38],[60,.28],[105,.24],[150,.25]]){const q=W.at(a,y);P.push(add(q.p,mul(q.n,B.o.over==='cloak'?.022:.011)));N.push(q.n);}P.push(to);N.push(M[2]);sc.lock('strap',mat,P,N,()=>wide,0,.3);};
  if(down&&(k==='backpack'||k==='basket')){const z=k==='basket'?-.004:-.008;for(const s of[-1,1]){const P=[put(s*.035,.055,z-.012),put(s*.05,.02,z+.012),put(s*.048,-.04,z+.01),put(s*.033,-.07,z-.016)];sc.lock('strap',leather,P,P.map(()=>M[2]),()=>.009,0,.3);}}
  if(!down&&k!=='sack'&&k!=='shield')for(const s of[-1,1]){const P=[],N=[],far=B.o.over==='cloak'?.022:.0095;const [lo,hi]=k==='basket'?[[s*.035,-.085,-.033],[s*.045,.055,-.035]]:[[s*.035,-.065,-.02],[s*.032,.075,-.03]];P.push(put(...lo));N.push(M[2]);
    for(const [a,y] of[[s*150,.27],[s*112,.27],[s*78,.3],[s*56,.44],[s*40,.6],[s*36,.76],[s*38,.88],[s*48,.955],[s*72,.99],[s*110,.985],[s*142,.95],[s*158,.88]]){const q=W.at(a,y),l=far+.012*bump(y-.98,.05);P.push(add(q.p,mul(q.n,l)));N.push(q.n);}P.push(put(...hi));N.push(M[2]);sc.lock('strap',leather,P,N,()=>.0115,0,.25);const b=W.at(s*38,.8);sc.ball('strap',metal,add(b.p,mul(b.n,far+.004)),mm(M,ry(s*38*RAD)),[.0125,.0085,.003],5,5,9);}
  if(k==='backpack'){const canvas=sc.mat(c.canvas,'cloth',(u,v,h)=>{grainOf(u,v,h);h.l+=(ridge(noise(u*.03,v*5+3))-.4)*.2+.05*Math.sin(v*60)*bump(v-.75,.2);if(Math.abs(apart(u,90))<2||Math.abs(apart(u,-90))<2)h.l-=.2;}),flap=sc.mat(blendc(c.canvas,'#3a2a1c',.22),'cloth',(u,v,h)=>{grainOf(u,v,h);if(v>.88&&v<.94)h.l-=.25;}),blanket=sc.mat(c.cloth,'cloth',(u,v,h)=>{grainOf(u,v,h);if(Math.abs(v-.22)<.05||Math.abs(v-.78)<.05)h.l+=.25;}),q=x=>Math.sign(x)*Math.pow(Math.abs(x),.62);
    sc.surf('pack',canvas,18,24,(v,a)=>{const s=Math.pow(Math.sin(clamp(v,.001,.999)*Math.PI),.42),y=mix(.092,-.098,v),sag=1+.2*step(.25,.8,v),lump=1+.05*(noise(a*1.3+5,v*4)-.5);return put(q(Math.sin(a))*.062*s*sag*lump,y,-.042+q(Math.cos(a))*.043*s*sag*lump);});
    sc.surf('pack flap',flap,12,18,(v,a)=>{const y=mix(.1,.005+.016*Math.cos(a)**2,v),s=Math.pow(clamp(v*2.4,.0,1),.5);return put(q(Math.sin(a))*.067*s,y+.004*(1-s),-.044-(-q(Math.cos(a)))*.0485*s);},{a0:85,a1:275});
    for(const s of[-1,1]){sc.surf('pack pocket',canvas,9,14,(v,a)=>{const e=Math.pow(Math.sin(v*Math.PI),.5);return put(s*.058+q(Math.sin(a))*.018*e,mix(-.01,-.082,v),-.042+q(Math.cos(a))*.028*e);});const x=s*.03,P=[[x,.095,-.05],[x,.07,-.091],[x,.02,-.0985],[x,-.03,-.0985],[x,-.052,-.0985]].map(p=>put(...p));sc.lock('strap',leather,P,P.map((_,i)=>mul(M[2],-1)),()=>.0062,0,.3);sc.ball('strap',metal,put(x,-.022,-.102),M,[.0085,.0095,.003],5,5,8);}
    const roll=v=>[put(mix(-.083,.083,v),.117,-.044),M[0]];tube(sc,'bedroll',blanket,roll,(v,A)=>big*.0265*(1+.05*Math.sin(A*.05+v*6))*(1-.13*(bump(v-.27,.03)+bump(v-.73,.03))),{rows:14,cols:14,side:M[1]});for(const s of[0,1])sc.surf('bedroll',sc.mat(blendc(c.cloth,'#1c1424',.25),'cloth',(u,v,h)=>{h.l+=((v*3.2+u/360)%1)<.35?-.3:.12;}),5,14,(v,a)=>{const p=roll(s)[0];return add(p,add(mul(M[1],Math.cos(a)*big*.0262*v),mul(M[2],Math.sin(a)*big*.0262*v)));});for(const v of[.27,.73])tube(sc,'strap',leather,roll,()=>big*.0252,{rows:3,cols:14,side:M[1],v0:v-.035,v1:v+.035});}
  else if(k==='basket'){const wick=(u,v,h)=>{const r=Math.floor(v*15),a=((u+720)/13+(r&1)*.5)%1;h.l+=(a<.5?.13:-.16)-.3*Math.max(0,Math.abs(v*15-r-.5)-.32)*2+(noise(u*.3,v*20)-.5)*.12;},M1=sc.mat(c.basket,'cloth',wick),rim=sc.mat(blendc(c.basket,'#5a3a1c',.3),'cloth',(u,v,h)=>{h.l+=((u+720)/9%1)<.35?-.25:.08;}),dark=sc.mat(blendc(c.basket,'#1c1008',.7),'cloth'),apple=[c.band,c.straw,'#7d9a4a'].map(x=>sc.mat(x,'leather')),P=v=>.05+.022*Math.pow(1-v,.7),z0=-.066;
    sc.surf('pack',M1,18,24,(v,a)=>put(Math.sin(a)*P(v)*1.08,mix(.075,-.11,v),z0+Math.cos(a)*P(v)*.86));sc.surf('pack',dark,2,20,(v,a)=>put(Math.sin(a)*.074*v,.052,z0+Math.cos(a)*.058*v));const ringP=[];for(let i=0;i<=22;i++){const a=i/22*TAU;ringP.push(put(Math.sin(a)*.0785,.077,z0+Math.cos(a)*.0628));}tube(sc,'pack',rim,curved(ringP,45),()=>.0085,{rows:40,cols:6,side:M[1]});for(let i=0;i<9;i++){const a=i*2.4,q=Math.sqrt(i/9)*.047;sc.ball('pack',apple[i%3],put(Math.sin(a)*q*1.1,.066+.008*hash(i),z0+Math.cos(a)*q*.85),M,[.018*big,.017*big,.018*big],2,6,9);}for(const v of[-.02])tube(sc,'strap',leather,curved(ringP.map((_,i)=>{const a=i/22*TAU;return put(Math.sin(a)*(P(.5)*1.08+.003),v,z0+Math.cos(a)*(P(.5)*.86+.003));}),45),()=>.0055,{rows:40,cols:5,side:M[1]});}
  else if(k==='shield'){const steel=sc.mat(c.steel,'metal'),two=sc.mat(c.trim,'cloth',grainOf),edgeAt=(a,g=1)=>{const x=Math.sin(a),y=Math.cos(a);return y>0?[Math.sign(x)*Math.pow(Math.abs(x),.35)*.072*g,Math.pow(y,.25)*.075*g]:[x*.074*g*Math.pow(1+y*.0,1),-Math.pow(-y,1.25)*.125*g];},paint=sc.mat(c.band,'cloth',(u,v,h)=>{const [x,y]=edgeAt(u*RAD,v);h.l+=(noise(x*160+9,y*90)-.5)*.2;if(noise(x*300,y*300)>.88)h.l-=.2;if((Math.abs(x)<.0125||Math.abs(y-.02)<.0125))h.m=two;});
    sc.surf('pack',paint,10,36,(v,a)=>{const [x,y]=edgeAt(a,v);return put(x,y,-.034+x*x*3.2);});const rim=[];for(let i=0;i<=40;i++){const [x,y]=edgeAt(i/40*TAU-Math.PI);rim.push(put(x,y,-.034+x*x*3.2));}tube(sc,'pack',steel,curved(rim,82),()=>.0048,{rows:80,cols:6,side:M[2]});sc.ball('pack',steel,put(0,.02,-.036),M,[.017,.017,.012],2,7,12);
    if(!down)sling(leather,put(-.035,.055,-.028),put(.03,-.075,-.028),.008);else{const P=[put(-.03,.05,-.03),put(-.05,-.01,-.012),put(.03,-.07,-.03)];sc.lock('strap',leather,P,P.map(()=>M[2]),()=>.008,0,.3);}}
  else{const sack=sc.mat(blendc(c.linen,'#8a6a40',.4),'cloth',(u,v,h)=>{grainOf(u,v,h);h.l+=(noise(u*.5,v*50)-.5)*.14;}),rope=sc.mat(c.leather,'cloth'),L=.095;sc.surf('pack',sack,22,22,(v,a)=>{const neck=step(.0,.2,v),s=v<.18?mix(.024,.018,v/.18):.018+(.066-.018)*Math.pow(Math.sin(clamp((v-.18)/.82,0,1)*Math.PI*.93+.03),.62),pleat=1+(.16*(1-step(.18,.5,v))+.05)*Math.sin(a*9+v*4)*TUNE.folds;return put(-.05+.055*step(.1,.6,v)+Math.sin(a)*s*pleat,mix(L+.035,-L,v),-.03-.028*neck+Math.cos(a)*s*.8*pleat);});tube(sc,'strap',rope,curved(Array.from({length:13},(_,i)=>{const a=i/12*TAU;return put(-.048+Math.sin(a)*.021,L+.0,-.047+Math.cos(a)*.019);}),24),()=>.0045,{rows:22,cols:5,side:M[1]});if(!down)sling(rope,put(-.048,.096,-.047),put(-.02,-.075,-.02),.0062);else{const P=[put(-.048,.096,-.047),put(-.085,.04,-.04),put(-.04,-.05,-.035)];sc.lock('strap',rope,P,P.map(()=>M[2]),()=>.005,0,.3);}}
}

// ---------------------------------------------------------------- the person
function figure(sc,o,pose,clock){const first=sc.nv,stand=mm(rx(o.pitch*RAD),ry(o.yaw*RAD)),down=lying(pose),view=down?mm(stand,layTurn(pose)):stand,K=skeleton(o,pose,view),{j,f,h,T,w,thick}=K,grey=clamp((o.age-44)/30,0,1),hairc=grey?blendc(o.colors.hair,'#cfccc6',grey*.92):o.colors.hair,cut=CUTS[o.cut],t=OUTFITS[o.outfit];
  const past=TUNE.drag?skeleton(o,poseOf(momentAt(o,-.11),clock-.11),view):K;
  const B={sc,K,past,beat:TAU*(o.phase||0),stand0:stand,down,j,f,h,T,w,thick,o,clock,up:view[1],view,pose,put:v=>app(view,v),stand:v=>app(stand,v),shift:[0,0,0],c:{...o.colors,hair:hairc},m:{},r:x=>x*thick,marks:[],limbs:[],sleeves:[],fringes:[],H:{skull:skullOf(o)}};
  B.at=(x,y,z)=>add(j.head,app(f.head,[h*x,h*y,h*z]));B.scalp=o.cut==='bald'?null:cut.under?{...cut.under}:{low:cut.low,high:cut.high,thin:cut.thin??.08};
  Object.assign(B.m,{skin:sc.mat(o.colors.skin,'skin',(u,v,q)=>{q.l+=(noise(u*.05,v*12)-.5)*.07;}),hair:sc.mat(hairc,'hair',lockTex),beard:sc.mat(blendc(hairc,'#6a3a1c',.12),'hair',lockTex),band:sc.mat(o.colors.ribbon,'cloth'),fur:sc.mat(o.colors.fur,'hair',lockTex)});
  legs(B);const W=B.W=trunkCloth(B,t);const mark=lyingMap(B),n0=sc.nv;arms(B);const n1=sc.nv,laid=W.cover(B.sleeves,.08),n2=sc.nv;trimmings(B);B.worn=[[W.start,W.start+W.count],[n2,sc.nv]];mark(...laid);mark(n0,n1,[j.shoulderL,j.shoulderR]);B.settle();
  B.free=placing(B);B.place=p=>p[1]<-.4?B.press(B.free(p)):B.free(p);const hat=hatOf(B);if(B.wrapped)mark(...B.wrapped); // a cloak lies on a hood, hair on both, a pack on all
  B.load=loadPlace(B);cloak(B);for(const [a,b] of B.marks)mark(a,b);B.settle();if(down)B.shift=K.shift=toGround(B,first,down,stand);carry(B);
  tube(sc,'neck',B.m.skin,v=>{const a=W.axis(.86),b=B.at(0,-.2,-.07);return [mixv(a,b,v),unit(sub(b,a))];},(v,A)=>B.r(.0355)*(1+.22*(1-step(0,.5,v)))*(1+.09*bump(apart(A,0)-38,14)*bump(v-.6,.4)),{rows:9,cols:14,side:f.chest[0]});
  if(!HATS[o.hat].full)head(B);if(o.bandage&&!HATS[o.hat].color)B.tied=p=>{const l=len(p),lon=Math.atan2(p[0],p[2]),lat=Math.asin(clamp(p[1]/l,-1,1))/RAD,[a,b]=HELD(lon),off=Math.max(0,lat-a,b-lat),most=len(onSkull(B.H.skull,lon/RAD,lat))*(1.05+.007*off);return l>most&&off<30?mul(p,most/l):p;};hair(B,hat.cover,hat.hidden);if(!HATS[o.hat].full)beard(B);if(o.bandage)bandage(B);station(B);return K;}
