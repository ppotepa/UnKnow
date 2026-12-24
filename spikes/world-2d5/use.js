'use strict';// ---------------------------------------------------------------- what a player can use, and what using it does
const {usable,useOf,partsOf}=(()=>{
// One action for each kind. `key` is the setting that changes, `time` the seconds of the movement (0: at once).
const act=(does,label,time=0)=>({does,label,time});
const open=(t,time)=>{const is=(t.open??KINDS_OF[t.kind].range.open?.[1]??0)>0;return {...act('open',is?'Close':'Open',time),key:'open',from:is?1:0,to:is?0:1};};
const light=t=>{const on=t.lit!=='no';return {...act('light',on?'Put out':'Light'),key:'lit',from:on?'yes':'no',to:on?'no':'yes'};};
const take=()=>({...act('take','Take'),key:null,from:null,to:null});
const fixed=(does,label,time)=>()=>act(does,label,time);
const USES={door:t=>open(t,.6),chest:t=>open(t,.7),cupboard:t=>open(t,.7),
  lantern:light,wallLamp:light,candles:light,candle:light,fire:light,
  // (the masonry of these is background: their fire is the part that is used, and its state is theirs)
  hearth:light,forge:light,oven:light,
  well:fixed('draw water','Draw water',2),trough:fixed('draw water','Draw water',1.5),
  stall:fixed('buy','Buy'),counter:fixed('buy','Buy'),
  notice:fixed('read','Read'),signpost:fixed('read','Read'),
  anvil:fixed('work','Forge',3),loom:fixed('work','Weave',3),spinning:fixed('work','Spin',3),chopping:fixed('work','Chop wood',3),
  woodpile:fixed('work','Take firewood',1),wheelbarrow:fixed('work','Push',0),cart:fixed('work','Load',2),beehive:fixed('work','Tend',2),
  sack:fixed('work','Search',1),crate:fixed('work','Search',1),crates:fixed('work','Search',1),barrel:fixed('work','Search',1),
  ladder:fixed('work','Climb',1.5),ladderIn:fixed('work','Climb',1.5),
  bed:fixed('sleep','Sleep'),
  loaf:take,cheese:take,apples:take,cabbage:take,fish:take,jug:take,mug:take,plate:take,book:take,bottle:take,cloth:take,basket:take,bucket:take};
const BODIES=['hearth','forge','oven'];
return {useOf:t=>t.live===false?null:USES[t.kind]?USES[t.kind](t):t.live===true?act('work','Use'):null,
  usable:t=>t.live===true||t.live===false?t.live:!!USES[t.kind]&&!BODIES.includes(t.kind),
  // things that belong to t but live by themselves, in the metres of t before it is turned; their state is kept in t
  partsOf:t=>KINDS_OF[t.kind]?.parts?.(t)??[]};
})();
