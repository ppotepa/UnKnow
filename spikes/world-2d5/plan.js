'use strict';
// ---------------------------------------------------------------- the plan of a house: the one source for its outside and its inside
// Origin: the middle of the house on the ground. The front, with the door, looks toward +z. Metres. The ridge runs along x unless `gable` is front.
// Walls, roof and windows (houses.js), rooms and furniture (rooms.js) all read this, so that a window seen from the street is the window over the bench.
const HOUSE={range:{wide:['Width',8,5,14,.5],deep:['Depth',5.5,4.5,10,.5],storeys:['Storeys',1,1,3,1],wealth:['Wealth',45,0,100,1],age:['Age and wear',35,0,100,1],pitch:['Slope of the roof',42,25,60,1]},
  choose:{walls:['Walls',['timber','timber','plaster','stone','log','brick']],roof:['Roof',['tiles','tiles','thatch','shingles','slate']],gable:['Gable',['side','side','front']],season:['Season',['summer','summer','autumn','winter','spring']],trade:['Who lives there',['home','home','smith','baker','tailor','tavern','store']]}};
for(const k in HOUSE.choose){const [n,l]=HOUSE.choose[k];HOUSE.choose[k]=[n,l[0],[...new Set(l)]];}
// A plan: {w,d (outside), storeys:[{y (floor), h (to the ceiling)}], wall (thickness), out (how far each storey stands out over the one below),
//  sides:{front,back,left,right:[{storey, holes:[{what:'door'|'window', x0,x1,y0,y1 (over the ground), kind}]}]}, along each side x runs from left to right for who looks at it from outside,
//  roof:{ridge:'x'|'z', pitch, eaves (how far it hangs over), foot (height of the top of the walls), top}, chimney:{x,z,wide}, hearth:{x,z,turn}, door:{x,z}, rooms:[{storey,x0,x1,z0,z1,use}]}
function housePlan(d){const r=drawing((d.seed||1)*7+3),w=d.wide,dp=d.deep,rich=d.wealth/100,wall=d.walls==='stone'?.42:d.walls==='brick'?.32:d.walls==='log'?.26:.24,n=Math.round(d.storeys),storeys=[];let y=.18+.3*rich*(d.walls==='stone'?1:.6);
  for(let i=0;i<n;i++){const h=(i?2.4:2.65)+.35*rich;storeys.push({y,h});y+=h+.22;}const foot=y-.05;
  const ridge=d.gable==='front'?'z':'x',across=ridge==='x'?dp:w,out=n>1&&(d.walls==='timber'||d.walls==='plaster')?.28:0,sides={front:[],back:[],left:[],right:[]};
  // windows stand one over another; the door takes the place of one of them
  const doorW=d.trade==='smith'?1.9:1.02,doorH=2.02,winW=.72+.2*rich,winH=.78+.3*rich,long={front:w,back:w,left:dp,right:dp};
  for(const s in sides){const L=long[s],m=Math.max(1,Math.floor((L-1.1)/(s==='front'?1.75:2.4))),slots=Array.from({length:m},(_,i)=>(i+.5)*(L-.9)/m-(L-.9)/2),at=s==='front'?(d.trade==='tavern'||d.trade==='store'?m>>1:r()*m|0):-1;
    storeys.forEach((t,i)=>{const holes=[];slots.forEach((x,k)=>{if(s==='front'&&!i&&k===at){holes.push({what:'door',kind:d.trade==='smith'?'wide':'door',x0:x-doorW/2,x1:x+doorW/2,y0:t.y,y1:t.y+doorH});return;}
        const keep=s==='front'?1:s==='back'?.35+.4*rich:.3+.5*rich;if(hash(d.seed*3.7+k*5.1+i*11.3+s.length*17)>keep)return;const shop=s==='front'&&!i&&(d.trade==='store'||d.trade==='baker')&&Math.abs(k-at)===1,W=shop?1.35:winW,H=shop?1.05:winH;if(at>=0&&!i&&Math.abs(x-slots[at])<(doorW+W)/2+.18)return;holes.push({what:'window',kind:shop?'shop':'window',x0:x-W/2,x1:x+W/2,y0:t.y+(shop?.85:.95),y1:t.y+(shop?.85:.95)+H});});
      sides[s].push({storey:i,holes});});}
  const door=sides.front[0].holes.find(h=>h.what==='door'),dx=(door.x0+door.x1)/2,cx=(dx>0?-1:1)*(w/2-wall-.75),rise=Math.tan(d.pitch*RAD)*(across/2+out*(n-1));
  return {w,d:dp,wall,out,storeys,sides,rich,season:d.season,wear:d.age/100,roof:{ridge,pitch:d.pitch,eaves:.28+.1*rich,foot,top:foot+rise},chimney:{x:cx,z:-dp/2+wall+.45,wide:.72+.15*rich},hearth:{x:cx,z:-dp/2+wall,turn:0},door:{x:dx,z:dp/2,wide:doorW,high:doorH},
    rooms:storeys.map((t,i)=>({storey:i,y:t.y,h:t.h,x0:-w/2+wall,x1:w/2-wall,z0:-dp/2+wall,z1:dp/2-wall,use:i?'bedroom':d.trade==='home'?'room':d.trade}))};}
// The place of a hole of a side in the house's own metres: middle of its foot on the outer face, and the turn (degrees) of who looks out of it.
function holeAt(P,side,h,storey=0){const o=P.out*storey,x=(h.x0+h.x1)/2;return side==='front'?{p:[x,h.y0,P.d/2+o],turn:0}:side==='back'?{p:[-x,h.y0,-P.d/2-o],turn:180}:side==='right'?{p:[P.w/2+o,h.y0,-x],turn:90}:{p:[-P.w/2-o,h.y0,x],turn:-90};}
