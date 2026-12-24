'use strict';
// ---------------------------------------------------------------- hair and beards: every one is made of locks
// Points on a head are in head heights from its middle: x to the person's left, y up, z to the front.
const line=(front,side,nape)=>d=>mix(mix(front,side,step(48,80,d)),nape,step(96,126,d));
const along=(t,u)=>{const d=dot(t,u);return unit([t[0]-u[0]*d,t[1]-u[1]*d,t[2]-u[2]*d]);};
const FLOW={down:u=>along([0,-1,.28],u),back:u=>along([0,-.28,-1],u),side:u=>along([u[0]>.3?1.1:-1.25,-.55,-.22],u),centre:u=>along([(u[0]>0?1:-1)*mix(.12,1.15,step(-.5,.15,u[2])),-.6,-.25],u),forward:u=>along([.25,-.35,1],u)};
// low, high: where hair grows; n locks of length len and width w; lift: how full; fall: how soon it hangs; fringe: how low over the brow.
const CUTS={
  crop:{low:line(42,6,-26),flow:'side',n:150,len:.34,w:.034,lift:.08,messy:.3},
  buzz:{low:line(45,12,-22),thin:.3},
  bob:{low:line(40,0,-30),flow:'centre',n:150,len:.86,w:.04,lift:.09,fall:1},
  ponytail:{low:line(44,6,-28),flow:'back',n:130,len:.62,w:.036,lift:.03,add(B){B.tail([[0,.05,-.48],[0,-.02,-.62],[0,-.38,-.66],[0,-.85,-.6]],.085,16);B.tie(0,.05,-.5,.06);}},
  waves:{low:line(38,0,-30),flow:'side',n:170,len:1.25,w:.042,lift:.11,fall:1,wave:[.03,1.25]},
  curls:{low:line(40,0,-32),flow:'down',n:230,len:.5,w:.036,lift:.15,messy:.55,wave:[.045,1.5],steps:10},
  sidePart:{low:line(42,4,-28),flow:'side',n:160,len:.52,w:.036,lift:.1},
  pixie:{low:line(38,0,-32),flow:'forward',n:170,len:.36,w:.036,lift:.1,messy:.55,fringe:.17},
  long:{low:line(40,2,-30),flow:'centre',n:180,len:1.75,w:.042,lift:.07,fall:1,steps:12},
  bun:{low:line(43,6,-28),flow:'back',n:130,len:.55,w:.036,lift:.03,add(B){B.knot(0,.44,-.4,.17);}},
  closeCurls:{low:line(43,9,-26),flow:'down',n:420,len:.13,w:.026,lift:.07,messy:1.4,wave:[.026,2.2],steps:5},
  bowl:{low:line(30,2,-6),flow:'down',n:190,len:.58,w:.042,lift:.1,fringe:.12,stop:-.02},
  undercut:{low:line(46,44,40),under:{low:line(46,12,-22),thin:.4},flow:'back',n:110,len:.6,w:.038,lift:.13},
  ringlets:{low:line(38,0,-28),flow:'centre',n:96,len:1.15,w:.036,lift:.08,fall:1,wave:[.05,1.15],steps:18},
  centrePart:{low:d=>mix(mix(54,8,step(6,58,d)),-30,step(96,126,d)),flow:'centre',n:160,len:1.05,w:.04,lift:.08,fall:1},
  halfUp:{low:line(43,4,-28),flow:'back',n:170,len:1.45,w:.04,lift:.05,fall:.6,steps:11,add(B){B.tail([[0,.2,-.49],[0,.12,-.6],[0,-.25,-.6],[0,-.65,-.57]],.06,10);B.tie(0,.2,-.51,.055);}},
  highTail:{low:line(44,8,-24),flow:'back',n:130,len:.55,w:.036,lift:.02,add(B){B.tail([[0,.4,-.4],[0,.56,-.56],[0,.32,-.8],[0,-.15,-.8],[0,-.6,-.7]],.1,20);B.tie(0,.42,-.43,.07);}},
  braid:{low:line(43,4,-30),flow:'back',n:140,len:.62,w:.036,lift:.04,add(B){B.plait([[0,-.05,-.46],[0,-.35,-.55],[0,-.85,-.56],[0,-1.4,-.52]],.085,5.5);}},
  twinBraids:{low:line(42,0,-30),flow:'centre',n:140,len:.5,w:.036,lift:.04,add(B){for(const s of[-1,1])B.plait([[s*.37,-.1,-.08],[s*.43,-.4,.02],[s*.42,-.8,.22],[s*.38,-1.2,.36]],.07,5);}},
  crown:{low:line(44,4,-28),flow:'centre',n:140,len:.45,w:.036,lift:.03,add(B){B.plait(Array.from({length:17},(_,i)=>{const a=-180+i*22.5;return mul(onSkull(B.H.skull,a,44+7*Math.cos(a*RAD)),1.13);}),.062,11,true);}},
  lowBun:{low:line(43,2,-32),flow:'centre',n:140,len:.6,w:.036,lift:.05,add(B){B.knot(0,-.13,-.47,.14);}},
  receding:{low:d=>mix(mix(mix(52,74,step(5,28,d)),10,step(36,68,d)),-26,step(96,126,d)),flow:'back',n:130,len:.4,w:.034,lift:.05},
  tonsure:{low:d=>mix(mix(26,2,step(50,80,d)),-28,step(96,126,d)),high:d=>mix(44,50,step(60,110,d)),flow:'down',n:170,len:.26,w:.034,lift:.07,messy:.25,fringe:.17},
  forelock:{low:d=>d<30?62:mix(mix(34,4,step(40,74,d)),-26,step(96,126,d)),high:d=>d<30?82:mix(mix(6,20,step(52,80,d)),34,step(90,130,d)),flow:'forward',n:190,len:.3,w:.034,lift:.06,fringe:.2},
  shaved:{low:line(47,14,-20),thin:.68}};
const DOWN=[0,-1,0],PATHS=new Map();
// The way every lock takes, on the head alone; what hangs lower is laid on the body in each picture.
function growHair(o,S,name,cover,strands){const id=[name,S.id,cover?cover(0)+'/'+cover(90)+'/'+cover(180):'',strands].join();let out=PATHS.get(id);if(out)return out;if(PATHS.size>200)PATHS.clear();out=[];const cut=CUTS[name],total=Math.round((cut.n||0)*strands*2.6),flow=FLOW[cut.flow];let made=0;
  for(let i=0;i<total*2&&made<cut.n*strands;i++){const y=1-2*((.37+i*.7548777)%1),a=((i*.5698403)%1)*TAU,s=Math.sqrt(1-y*y),d0=[Math.cos(a)*s,y,Math.sin(a)*s],lon=Math.atan2(d0[0],d0[2])/RAD,lat=Math.asin(y)/RAD,d=Math.abs(lon);if(lat<cut.low(d,lon)||(cut.high&&lat>cut.high(d))||(cover&&(lat>cover(d)+3||d<52)))continue;made++;
    const steps=cut.steps||(cut.len>.8?10:6),seg=cut.len/(steps-1)*(.78+.4*hash(i)),lift=(cover?.25:1)*cut.lift*(.75+.5*hash(i+3)),pts=[],outs=[];let p=mul(onSkull(S,lon,lat),1.005),dir=null;const messy=cut.messy||.12,turnAt=hash(i+7)*TAU;
    for(let k=0;k<steps;k++){const u=unit([p[0],p[1]-.02,p[2]+.03]),t=k/(steps-1);let q=p;if(cut.wave&&k){const [r,f]=cut.wave,side=cross(u,dir),w=Math.min(1,k/2);q=add(p,add(mul(side,Math.cos(turnAt+k*f)*r*w),mul(u,(Math.sin(turnAt+k*f)+.6)*r*w)));}pts.push(q);outs.push(u);
      const hang=cut.fall?clamp((p[1]<.12?.75:0)+t*1.2*cut.fall,0,1):clamp(t*.35,0,1);let v=mixv(flow(u),DOWN,hang);v=add(v,[(hash(i*3+k)-.5)*messy,(hash(i*5+k)-.5)*messy*.6,(hash(i*7+k)-.5)*messy]);
      if(p[2]>.08&&p[1]<(cut.fringe||.2)+.06&&Math.abs(p[0])<.36){if(cut.fringe)break;v[0]+=(p[0]>=0?1.6:-1.6);v[2]-=.5;}if(cut.stop&&p[1]<cut.stop)break;
      dir=unit(v);p=outside(S,add(p,mul(dir,seg)),1.012+lift*Math.sin(Math.min(1,(k+1)/(steps*.45))*Math.PI/2));}
    if(pts.length>2)out.push({pts,outs,w:cut.w*(.8+.45*hash(i+11))/Math.sqrt(clamp(strands,.5,2)),id:i%900});}
  PATHS.set(id,out);return out;}
const taper=w=>t=>w*(t<.15?.65+2.3*t:1)*(1-.8*Math.pow(t,2.4));
const lockTex=(u,v,h)=>{const id=Math.floor(u/4),x=u-id*4-1;h.l=(HN[(id*7)&4095]-.5)*.3+(noise(x*3.2+id*9,v*3+id)-.5)*.34-.1*x*x-(v<.12?.12:0)+.07*v;};
const ballTex=(u,v,h)=>{h.l=(noise(u*.16+v*5,v*2)-.5)*.5;};
// Puts points of a head into the picture: what is above the jaw turns with the head, what is below hangs.
function placing(B){const {h,view,f,clock,o}=B,up=B.up,fw=(()=>{const z=f.head[2],d=dot(z,up);return unit(sub(z,mul(up,d)));})(),sd=cross(up,fw),pivot=[0,-.2,-.08],pw=B.at(...pivot);
  return p=>{const a=B.at(p[0],p[1],p[2]);if(p[1]>-.2)return a;const w=step(-.2,-.7,p[1]),x=p[0]+clamp(-p[1]-.2,0,1.3)*.05*TUNE.wind*Math.sin(B.beat),y=p[1]-pivot[1],z=p[2]-pivot[2],b=[pw[0]+(sd[0]*x+up[0]*y+fw[0]*z)*h,pw[1]+(sd[1]*x+up[1]*y+fw[1]*z)*h,pw[2]+(sd[2]*x+up[2]*y+fw[2]*z)*h],r=mixv(a,b,w);return r;};}
const smoothPath=(path,n)=>Array.from({length:n},(_,i)=>{const x=i/(n-1)*(path.length-1),k=Math.min(path.length-2,Math.floor(x)),t=x-k,p=[path[Math.max(0,k-1)],path[k],path[k+1],path[Math.min(path.length-1,k+2)]];return [0,1,2].map(a=>.5*(2*p[1][a]+(p[2][a]-p[0][a])*t+(2*p[0][a]-5*p[1][a]+4*p[2][a]-p[3][a])*t*t+(3*p[1][a]-p[0][a]-3*p[2][a]+p[3][a])*t*t*t));});
function hair(B,cover,hidden){const {sc,o,h,c,f,H}=B,cut=CUTS[o.cut],S=H.skull,put=B.place,free=B.free,M=f.head,m=B.m.hair;B.m.knot=sc.mat(c.hair,'hair',ballTex);
  B.tie=(x,y,z,r)=>sc.ball('tie',B.m.band,put([x,y,z]),M,[r*h,r*h,r*h*.55],2,6,10);
  B.tail=(path,r,n)=>{const mid=smoothPath(path,12);for(let i=0;i<n;i++){const a=i*2.4,q=Math.sqrt((i+.5)/n),pts=mid.map((p,k)=>{const t=k/11,s=r*q*(.45+1.1*Math.sin(Math.min(1,t*1.5)*Math.PI/2))*(1-.55*t*t);return free([p[0]+Math.cos(a+t)*s,p[1]-(hash(i)*.09)*t,p[2]+Math.sin(a+t)*s]);}),out=app(M,unit([Math.cos(a),.1,Math.sin(a)-.4])),[Q,O]=B.hang(pts,pts.map(()=>out),{gap:.005+r*h*.7*hash(i+3)});sc.lock('hair tail',m,Q,O,taper(r*h*.5),i+40);}};
  B.plait=(path,r,turns,ring)=>{const n=Math.round(turns*7),mid=smoothPath(path,n),P=ring?mid.map(put):smoothPath(B.hang(mid.map(free),mid.map(()=>M[2]),{gap:r*h*.75})[0],n);for(let k=0;k<3;k++){const pts=[],outs=[];for(let i=0;i<n;i++){const t=i/(n-1),a=P[Math.max(0,i-1)],b=P[Math.min(n-1,i+1)],ax=unit(sub(b,a)),out=ring?app(M,unit(mid[i])):unit(sub(P[i],B.lean(P[i]))),sd=unit(cross(ax,out)),e=t*turns*TAU*.5+k*TAU/3,q=r*h*(ring?1:1-.45*t);pts.push(add(P[i],add(mul(sd,Math.sin(e)*q*.62),mul(out,Math.sin(e*2)*q*.3))));outs.push(out);}sc.lock('hair plait',m,pts,outs,t=>r*h*.6*(ring?1:1-.4*t),k+3,.75);}
    if(!ring){const e=P[n-1],d=mul(B.up,-1);sc.ball('tie',B.m.band,e,M,[r*h*.5,r*h*.4,r*h*.5],2,5,8);for(let i=0;i<5;i++)sc.lock('hair plait',m,[0,.5,1].map(t=>add(e,add(mul(d,t*r*h*1.8),[(i-2)*r*h*.16*(1+t),0,0]))),[0,1,2].map(()=>[0,0,1]),taper(r*h*.24),i+60);}};
  B.knot=(x,y,z,r)=>{sc.ball('hair knot',B.m.knot,put([x,y,z]),M,[r*h*.86,r*h*.82,r*h*.86],2,9,14);for(let k=0;k<7;k++){const n=16,pts=[],outs=[];for(let i=0;i<n;i++){const a=i*.5+k*.9,q=Math.sin(mix(.35,2.4,(k+i/n)/7)),v=[Math.cos(a)*q,Math.sin(a)*q,-Math.cos(mix(.35,2.4,(k+i/n)/7))];pts.push(put([x+v[0]*r*.9,y+v[1]*r*.9,z+v[2]*r*.9]));outs.push(app(M,v));}sc.lock('hair knot',m,pts,outs,()=>r*h*.27,k+20);}};
  if(cut.n){for(const L of hidden?[]:growHair(o,S,o.cut,cover,TUNE.strands*(sc.fine<1?.72:1))){const [P,O]=B.hang(L.pts.map(p=>free(B.tied?B.tied(p):p)),L.outs.map(u=>app(M,u)),{gap:.004+.011*HN[(L.id*13)&4095],part:86+24*(HN[(L.id*5)&4095]-.5)});sc.lock('hair',m,P,O,taper(L.w*h*(sc.fine<1?1.2:1)),L.id);}}
  if(cut.add&&!hidden&&!(cover&&['bun','highTail','crown'].includes(o.cut)))cut.add(B);}

const jaw=(a,b)=>d=>mix(a,d<88?b:-90,step(20,72,d));
// high: how far up the cheeks; len: on the cheeks and at the chin; lip: how far the moustache goes to the side and down.
const BEARDS={none:{},stubble:{high:jaw(-29,-4),shade:true},moustache:{lip:[.2,.02]},longMoustache:{lip:[.3,.24]},sideburns:{high:d=>d>60&&d<98?2:-90,len:[.09,.09],n:70},
  goatee:{high:d=>d<17?-49:-90,len:[.1,.26],n:46,lip:[.16,.04]},trimmed:{high:jaw(-33,-6),len:[.07,.1],n:190,lip:[.17,.03]},full:{high:jaw(-31,-2),len:[.13,.34],n:200,lip:[.2,.06]},
  long:{high:jaw(-31,-2),len:[.18,.95],n:220,lip:[.22,.12],steps:8},braided:{high:jaw(-31,-2),len:[.14,.24],n:170,lip:[.24,.16],plait:true}};
function beard(B){const {sc,o,h,f,H}=B,b=BEARDS[o.beard],S=H.skull,M=f.head,put=B.free,m=B.m.beard,thick=sc.fine<1?1.25:1;
  if(b.n){let made=0;const n=b.n*TUNE.strands*(sc.fine<1?.7:1);for(let i=0;i<1400&&made<n;i++){const lon=mix(-98,98,(i*.5698403)%1),lat=mix(-84,6,(i*.7548777)%1),d=Math.abs(lon);if(lat>b.high(d)+(hash(i)-.5)*5)continue;const r=onSkull(S,lon,lat),y=r[1];if(d<15&&y>-.375&&y<-.28)continue;made++;
      const chin=Math.exp(-((lon/46)**2))*step(-.24,-.42,y),long=mix(b.len[0]*mix(1,.55,step(55,90,d)),b.len[1],chin)*(.7+.5*hash(i+2)),steps=b.steps&&chin>.25?b.steps:4,u=unit([r[0],r[1]*.4,r[2]]),pts=[],outs=[];let p=r;
      for(let k=0;k<steps;k++){const t=k/(steps-1);pts.push(put(k?[p[0]+.012*Math.sin(k*1.5+i),p[1],p[2]+.01*Math.cos(k*1.7+i)]:p));outs.push(app(M,u));const v=unit([u[0]*(.6-t)*(1-.6*step(50,85,d))-r[0]*1.1*t*chin,-1+.35*(1-t),u[2]*(.75-.75*t)]);p=outside(S,add(p,mul(v,long/(steps-1))),1.03);}
      {const [P,O]=B.hang(pts,outs,{gap:.004+.012*hash(i+5)});sc.lock('beard',m,P,O,taper((.03+.012*chin)*h*thick),i+7);}}}
  if(b.lip){const [sx,sy]=b.lip;for(const s of[-1,1])for(let i=0;i<13;i++){const q=i/12,x0=.012+.07*q,y0=-.258-.02*q-.018*hash(i),pts=[],outs=[];for(let k=0;k<5;k++){const t=k/4,lon=(x0+sx*t*(.75+.3*hash(i+4)))/.0072*s,y=y0-.018*t-(sy+.025)*t*t-.012*hash(i+9),r=onSkull(S,lon,Math.asin(clamp(y*2,-1,1))/RAD),u=unit([r[0],0,r[2]]),g=.03+.018*Math.sin(t*3);pts.push(put([r[0]+u[0]*g,y,r[2]+u[2]*g]));outs.push(app(M,u));}sc.lock('beard',m,pts,outs,taper(.026*h*thick),i+200+(s>0?50:0));}}
  if(b.plait)B.plait([[0,-.5,.38],[0,-.75,.42],[0,-1.1,.42]],.075,3.5);}
