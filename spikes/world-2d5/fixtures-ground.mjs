// The ground with ways, yards and calm places, in each season: its solid and its texture asked at 2,000 places.
//   node fixtures-ground.mjs OUT [--small]      (--small: one ground for each season)
// Compare with `cargo run -p scenery --example ground -- OUT`.
import {run} from './fixtures-lib.mjs';
const [,, OUT, ...rest]=process.argv,small=rest.includes('--small');if(!OUT){console.error('usage: node fixtures-ground.mjs OUT');process.exit(2);}
run(String.raw`
const WAYS=[{pts:[[-45,6],[-14,3],[-2,1],[9,4],[44,9]],wide:2.4},{pts:[[0,1],[1,-9],[5,-18]],wide:1.2,kind:'earth'},{pts:[[-20,-7],[-6,-4],[8,-6],[40,-5]],wide:3,kind:'cobble'}];
const PLOTS=[{at:[-8,7],r:3},{at:[7,-1],d:[5,4],kind:'cobble'},{at:[-5,-10],d:[6,4],kind:'flags'},{at:[13,10],kind:'earth'}];
const FEET=[{at:[3,8],r:1.2},{at:[-11,-2],d:[2,1.5]},{at:[6,6],d:[1,3]}];
const b=bin(path.join(OUT,'ground.bin')),cases=[];
['spring','summer','autumn','winter'].forEach((season,n)=>{
  for(const [seed,wet,strewn] of ${small?'[[7,.6,85]]':'[[1,0,60],[7,.6,85]]'}){
    const d={...plainOf('ground'),season,seed,wet,strewn,paths:WAYS,yards:PLOTS,calm:FEET},k=new Kit();KINDS_OF.ground.make(k,d,drawing(seed));
    const places=[],out=[],tex=k.mats[0].tex;
    for(let i=0;i<2000;i++){const near=i%2?14:44,x=(hash(i*5.1+seed)*2-1)*near,z=(hash(i*9.7+seed+n)*2-1)*near*(i%2?1:.6),px=[.002,.009,.014,.02,.06][i%5];
      const q={m:0,l:0,px,x,y:0,z};tex(x,z,q);places.push([x,z,px]);out.push([q.l,q.m]);}
    cases.push({d,places,out,...meshOf(k,b,'c'+cases.length)});}});
b.done();fs.writeFileSync(path.join(OUT,'ground.json'),JSON.stringify({cases}));console.log('ground',cases.length,'cases');
`,OUT);
