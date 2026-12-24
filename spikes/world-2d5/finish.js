'use strict';
// ---------------------------------------------------------------- the finish of a picture: what is done to a background after its solids are lit
// Spilt light, a curve with deep but readable darks, warm lights and cold darks, a border that falls into shade, grain.
// finishOf(style,raw,W,H,opts).at(c,x,y) changes the colour of one point in place; with all numbers plain it touches nothing.
const finishOf=(()=>{
const unit1=x=>x<0?0:x>1?1:x,ramp=(a,b,x)=>{const t=unit1((x-a)/(b-a));return t*t*(3-2*t);};
// light screened on: what is bright already takes less, so it does not burn out
const screen=(v,l)=>v<255?v+(255-v)*(1-.55*v/255)*l/(255+l*.8):v;
// two numbers 0..1 that belong to a place, their sum taken: whole-number mixing, so that no lines or rows show
const grain=(x,y,s)=>{let h=Math.imul(x,374761393)+Math.imul(y,668265263)+Math.imul(s,1442695041)|0;h=Math.imul(h^h>>>13,1274126177);h^=h>>>16;h=Math.imul(h,1911520717);h^=h>>>15;return((h&65535)+(h>>>16))/65536-1;};
// three box blurs across and down, close to a soft round spot of the same spread
function soften(a,w,h,r){const line=new Float32Array(Math.max(w,h));
  const run=(at,step,n)=>{for(let i=0;i<n;i++)line[i]=a[at+i*step];let sum=0;for(let i=0;i<=r&&i<n;i++)sum+=line[i];const k=1/(2*r+1);for(let i=0;i<n;i++){a[at+i*step]=sum*k;if(i+r+1<n)sum+=line[i+r+1];if(i>=r)sum-=line[i-r];}};
  for(let pass=0;pass<3;pass++)for(let c=0;c<3;c++){for(let y=0;y<h;y++)run(y*w*3+c,3,w);for(let x=0;x<w;x++)run(x*3+c,w*3,h);}return a;}
// What is truly bright spills, in its own colour: a near glow and a wide faint one. Widths follow the height of the whole picture.
function spill(raw,W,H,fullH,much){
  const value=i=>{const r=raw[i],g=raw[i+1],b=raw[i+2];return(.65*(.35*r+.5*g+.15*b)+.35*Math.max(r,g,b))/255*(raw[i+3]/255);};
  // where bright begins: above all but the brightest few points of this picture
  const hist=new Uint32Array(256);let seen=0;for(let i=0;i<W*H*4;i+=12)if(raw[i+3]>127){hist[Math.min(255,value(i)*255|0)]++;seen++;}
  let q=255;for(let n=0;q>0&&n+hist[q]<seen*.06;q--)n+=hist[q];const from=Math.min(.84,Math.max(.55,q/255));
  const f=Math.max(2,Math.round(fullH/220)),w=Math.ceil(W/f),h=Math.ceil(H/f),lit=new Float32Array(w*h*3);let share=0;
  for(let y=0;y<H;y++)for(let x=0;x<W;x++){const i=(y*W+x)*4,edge=from*255;if(raw[i]<edge&&raw[i+1]<edge&&raw[i+2]<edge)continue;const t=ramp(from,from+.2,value(i));if(!t)continue;const o=((y/f|0)*w+(x/f|0))*3,k=t/(f*f);lit[o]+=raw[i]*k;lit[o+1]+=raw[i+1]*k;lit[o+2]+=raw[i+2]*k;share+=t;}
  if(!share)return null;
  // where much of the picture is bright, as snow is, each point gives less: no grey fog
  const give=much*Math.min(1,Math.sqrt(.05*W*H/share)),lines=fullH/f,near=soften(lit.slice(),w,h,Math.max(1,Math.round(lines*.008))),far=soften(lit,w,h,Math.max(2,Math.round(lines*.045)));
  // a little of the weakest wide light is taken away, so that the dark far from any lamp stays dark
  for(let i=0;i<near.length;i++)near[i]=give*(near[i]*.4+Math.max(0,far[i]-2.5)*1.3);
  const map=new Float32Array(W*H*3);for(let y=0;y<H;y++){const v=Math.min(h-1,Math.max(0,(y+.5)/f-.5)),y0=v|0,y1=Math.min(h-1,y0+1),ty=v-y0;for(let x=0;x<W;x++){const u=Math.min(w-1,Math.max(0,(x+.5)/f-.5)),x0=u|0,x1=Math.min(w-1,x0+1),tx=u-x0,a=(y0*w+x0)*3,b=(y0*w+x1)*3,c=(y1*w+x0)*3,d=(y1*w+x1)*3,o=(y*W+x)*3;
      for(let k=0;k<3;k++){const p=near[a+k]+(near[b+k]-near[a+k])*tx,s=near[c+k]+(near[d+k]-near[c+k])*tx;map[o+k]=p+(s-p)*ty;}}}
  return map;}
return function finishOf(style,raw,W,H,{glow=null,weight=1,offX=0,offY=0,fullW=W,fullH=H}={}){
  const bloom=style.bloom||0,deep=(style.deep||0)*weight,warm=(style.warmth||0)*weight,vig=(style.vignette||0)*weight,noise=style.noise||0,sat=style.saturation??1;
  const made=!glow&&bloom>0?spill(raw,W,H,fullH,bloom):null;
  // the map of the layer itself is read point by point; a given one is stretched over the whole picture
  const sx=glow?glow.W/fullW:1,sy=glow?glow.H/fullH:1,cell=Math.max(1,Math.round(fullH/400));
  // a picture made fine and then small is soft: what differs from its neighbours is drawn a little harder, so that small things are read
  const crisp=style.draw==='fine'?.5:0,plain=!made&&!glow&&!deep&&!warm&&!vig&&!noise&&!crisp&&sat===1;
  // the bends of the border: across it depends on the row alone, down it on the column alone
  const across=new Float32Array(vig?H:0),down=new Float32Array(vig?W:0);
  for(let y=0;y<across.length;y++){const v=(y+offY)/fullH*2-1;across[y]=.09*Math.sin(2.7*v+1.3)+.05*Math.sin(6.1*v);}
  for(let x=0;x<down.length;x++){const u=(x+offX)/fullW*2-1;down[x]=.08*Math.sin(3.1*u+.4)+.04*Math.sin(7.3*u+2)-.03;}
  function at(c,x,y){if(plain)return;let r=c[0],g=c[1],b=c[2];const X=x+offX,Y=y+offY;
    if(crisp&&x>0&&y>0&&x<W-1&&y<H-1){const i=(y*W+x)*4,n=i-W*4,s=i+W*4;if(raw[n+3]&&raw[s+3]&&raw[i-1]&&raw[i+7]){
        // only the light is sharpened, not the hue, and never by much: no bright seams
        const d=.35*(4*raw[i]-raw[i-4]-raw[i+4]-raw[n]-raw[s])+.5*(4*raw[i+1]-raw[i-3]-raw[i+5]-raw[n+1]-raw[s+1])+.15*(4*raw[i+2]-raw[i-2]-raw[i+6]-raw[n+2]-raw[s+2]),a=d*crisp*.25,k=a>16?16:a<-16?-16:a;r+=k;g+=k;b+=k;}}
    if(made){const i=(y*W+x)*3;r=screen(r,made[i]*1.25);g=screen(g,made[i+1]*1.25);b=screen(b,made[i+2]*1.25);}
    else if(glow){const m=glow.map,w=glow.W,u=Math.min(w-1,Math.max(0,(X+.5)*sx-.5)),v=Math.min(glow.H-1,Math.max(0,(Y+.5)*sy-.5)),x0=u|0,y0=v|0,tx=u-x0,ty=v-y0,a=(y0*w+x0)*3,d=x0<w-1?3:0,e=y0<glow.H-1?w*3:0,p=(1-tx)*(1-ty),q=tx*(1-ty),s=(1-tx)*ty,t=tx*ty,i=a+d,j=a+e,k=j+d;
      r=screen(r,(m[a]*p+m[i]*q+m[j]*s+m[k]*t)*1.25);g=screen(g,(m[a+1]*p+m[i+1]*q+m[j+1]*s+m[k+1]*t)*1.25);b=screen(b,(m[a+2]*p+m[i+2]*q+m[j+2]*s+m[k+2]*t)*1.25);}
    if(sat!==1){const l=.35*r+.5*g+.15*b;r=l+(r-l)*sat;g=l+(g-l)*sat;b=l+(b-l)*sat;}
    if(deep){const l=(.35*r+.5*g+.15*b)/255;if(l>0&&l<1){
        // darker below the middle, brighter above it; near black the slope stays near a half and a faint floor keeps shapes apart
        const to=l+deep*.38*4*(l-.38)*l*(1-l),k=to/l,d=(1-l)*(1-l),lift=deep*9*d*d*d;r=r*k+lift;g=g*k+lift;b=b*k+lift;}}
    if(warm){const l=unit1((.35*r+.5*g+.15*b)/255),t=ramp(.1,.62,l),cold=1-t;
      r*=1+warm*(.09*t-.17*cold);g*=1+warm*(.005*t+.01*cold);b*=1+warm*(-.15*t+.13*cold);const floor=warm*cold*cold;g+=2.5*floor;b+=5*floor;}
    if(vig){
      // a border between round and square, bent a little, so that no oval is seen; the top falls deeper than the floor
      const u=X/fullW*2-1+across[y],v=Y/fullH*2-1+down[x],u2=u*u,v2=v*v,d=.55*(u2+v2)+.65*Math.sqrt(u2*u2+v2*v2);
      if(d>.18){const l=unit1((.35*r+.5*g+.15*b)/255),k=1-vig*.68*ramp(.42,1.38,Math.sqrt(d))*(1-.55*l*l);r*=k;g*=k;b*=k;}}
    if(noise){const l=unit1((.35*r+.5*g+.15*b)/255),n=cell>1?grain(X/cell|0,Y/cell|0,1)*.75+grain(X,Y,3)*.3:grain(X,Y,1),a=noise*22*n*(.25+3*l*(1-l));r+=a;g+=a;b+=a;}
    c[0]=r<0?0:r>255?255:r;c[1]=g<0?0:g>255?255:g;c[2]=b<0?0:b>255?255:b;}
  return {at,glow:made};};})();
