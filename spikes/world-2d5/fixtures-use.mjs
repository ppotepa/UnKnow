// What can be used, and goods put into a running kit: `node fixtures-use.mjs OUT`, OUT a folder outside the repository.
// Compare with `cargo run -p scenery --example compare_use -- OUT`.
import {run} from './fixtures-lib.mjs';
const [,, OUT]=process.argv;if(!OUT){console.error('usage: node fixtures-use.mjs OUT');process.exit(2);}
run(String.raw`
const dir=path.join(OUT,'use');fs.mkdirSync(dir,{recursive:true});
const uses=[];const say=t=>uses.push({t,usable:!!usable(t),use:useOf(t)});
for(const K of Object.values(KINDS_OF)){const d=plainOf(K.name);
  for(const more of[{}, {open:0},{open:1},{lit:'yes'},{lit:'no'},{live:true},{live:false},{open:1,live:true}])say({...d,...more});}
for(const more of[{live:true},{live:false},{}])say({kind:'nothing at all',...more});
const open=Object.values(KINDS_OF).filter(K=>K.range.open).map(K=>K.name);

// goods into a running kit: each case builds a kit; the number drawn after it says how many draws it took
const P=goodsParts,cases=[],b=bin(path.join(dir,'mesh.bin'));
const one=(name,f,seed=1)=>{const k=new Kit(),r=drawing(seed);r();r();f(k,r);cases.push({name,seed,after:r(),...meshOf(k,b,name)});};
one('loaf',(k,r)=>goods(k,'loaf',[1,.5,-.3],37,r,{shape:'long',size:.8,bake:60,cuts:2}),5);
one('bottle',(k,r)=>goods(k,'bottle',[.2,.03,-.1],200,r,{tall:.35,sort:'any',wide:.095}),9);
one('cloth',(k,r)=>goods(k,'cloth',[0,.6,0],0,null,{long:.7,loose:0,colour:'any'}));
one('mug',(k,r)=>goods(k,'mug',[-.4,.8,.1],[10,40,-5],r,{sort:'any',glaze:'any'}),3);
one('jug',(k,r)=>k.at([2,0,1],25,()=>goods(k,'jug',[.1,.7,0],140,r,{glaze:'any',lip:90})),7);
one('books',(k,r)=>goods(k,'book',[0,.9,0],-20,r,{count:3}),4);
one('candle',(k,r)=>goods(k,'candle',[0,1,0],90,r,{lit:'no'}),11);
one('table',(k,r)=>{for(const x of[-.3,.3]){goods(k,'plate',[x,.8,.1],0,r,{crumbs:2,wide:.23});goods(k,'mug',[x,.8,-.2],r()*360,r,{sort:'any',glaze:'any'});}goods(k,'fish',[0,.8,0],15,r,{count:2});goods(k,'cheese',[0,.9,.3],0,r);},2);
one('bun',(k,r)=>{P.bun(k,r,[0,0,0],.8,30);P.bun(k,r,[.3,0,0],.7,-60,true);P.bun(k,r,[.6,0,0],1,0,false);},6);
one('heap',(k,r)=>P.heap(11,.2,.047,.1,r,p=>P.apple(k,p,.047,r.of(P.APPLE.red),r,true)),8);
one('veg',(k,r)=>{P.cabbage(k,r,.085,'#5f7a45',3,4);k.at([.4,0,0],70,()=>P.fish(k,r,.3,r.of(P.FISH),.6));P.fish(k,r,.25,'#66737a',1,true);},10);
one('pots',(k,r)=>{const dip=P.M(k,'#3a2b22','leather'),m=P.pot(k,P.POTTERY.green,[.1,.16,dip],4);k.lathe('pot',m,[0,0,0],[[0,0],[.1,0],[.12,.2]]);P.handle(k,m,.11,.04,.16,.07,.009);},12);
one('planks',(k,r)=>{const w=P.M(k,'#80593a','wood',P.grain(58),'w'),e=P.M(k,'#96714a','wood',P.grain(5),'w');P.plank(k,w,e,[0,.4,0],[1.1,.055,.2]);P.plank(k,w,e,[0,.5,.3],[.8,.03,.66],r.in(-.4,.4),r()*5);P.plank(k,w,w,[0,.6,-.3],[.5,.15,.025],25,1.5);},13);
one('snow',(k,r)=>{P.snowOn(k,r,[0,1,0],1.4,.5);P.snowOn(k,r,[0,.5,0],.3,.06,.04);for(const [i,s] of P.SEASON.entries()){P.onTop(k,r,s,[i,.8,0],.9,.4);P.onTop(k,r,s,[i,.4,0],.3,.24,.05);P.onRound(k,r,s,[i,0,1],.3);P.onRound(k,r,s,[i,0,2],.04);}P.litter(k,r,'autumn',5,()=>[r(),0,r()]);},14);

const index=b.done();fs.writeFileSync(path.join(dir,'use.json'),JSON.stringify({uses,open,cases,index}));console.log('uses',uses.length,'cases',cases.length);
`,OUT);
