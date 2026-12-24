'use strict';
// ---------------------------------------------------------------- ready scenes: plain descriptions, as the page saves them
// x to the east, z to the south (toward the camera), metres.
const STREET_VIEW={at:[0,1,-.5],yaw:0,pitch:45,roll:0,span:15,fov:0};
const SCENES={
  // a street with a well, on a clear afternoon
  street:()=>({ground:{seed:4,season:'summer',paths:[{pts:[[-40,2.6],[-14,2.2],[-4,2.7],[6,2.1],[16,2.6],[40,1.6]],wide:2.7,kind:'earth'},{pts:[[-5.6,-2.6],[-5.2,1.6]],wide:1.3,kind:'earth'},{pts:[[8.7,-2.4],[8.4,1.5]],wide:1.2,kind:'earth'},{pts:[[10.2,3.4],[10.1,7.2]],wide:.9,kind:'earth'}],yards:[{at:[1.7,-.3],r:2.5,kind:'cobble'}]},
    things:[
      // the row of the street
      {kind:'house',at:[-6.2,-6],seed:3,wide:7.5,deep:6,storeys:2,gable:'front',walls:'timber',roof:'tiles',wealth:62,age:30},
      {kind:'house',at:[8.4,-5.4],seed:8,wide:8,deep:5.5,storeys:1,gable:'side',walls:'plaster',roof:'thatch',wealth:35,age:55},
      {kind:'house',at:[-15.6,-6.6],seed:12,wide:8,deep:6,storeys:1,walls:'stone',roof:'shingles',wealth:45,age:50,trade:'smith'},
      // behind: another roof, a hedge and trees
      {kind:'house',at:[5.2,-13.6],seed:16,wide:7,deep:5,storeys:1,walls:'log',roof:'shingles',wealth:30,age:45},{kind:'hedge',at:[.4,-9.5],seed:2,long:5,tall:1.5},
      {kind:'oak',at:[1.6,-7],seed:5,tall:7.5},{kind:'pine',at:[-1.2,-12.2],seed:3,tall:7},{kind:'birch',at:[14,-3.4],seed:4},
      // the well
      {kind:'well',at:[1.7,-.5],seed:2},{kind:'lantern',at:[-1.9,.5],seed:1},{kind:'bench',at:[4.3,-1.7],seed:3,turn:-20},
      // the baker's stall and its stock
      {kind:'stall',at:[-8.7,-.2],seed:4,trade:'bread',turn:6},{kind:'crates',at:[-10.9,-2],seed:5,turn:14},{kind:'sack',at:[-10.9,-.5],seed:2},
      {kind:'barrel',at:[-3,-2.2],seed:1},{kind:'barrel',at:[-2,-2.3],seed:2},
      {kind:'flowers',at:[6.4,-1.83],seed:2,long:1.4,deep:.6},{kind:'woodpile',at:[11.4,-1.9],seed:2},{kind:'cart',at:[6.3,.2],seed:4,turn:96},
      // the near side: fences, the kitchen garden behind its arch
      {kind:'fence',at:[5.6,5.5],seed:3,long:7,turn:0},{kind:'arch',at:[10.2,5.5],seed:3,bloom:'pink'},{kind:'fence',at:[13.1,5.5],seed:5,long:4},
      {kind:'garden',at:[4.3,7.3],seed:2,crop:'cabbages',edge:'boards'},{kind:'garden',at:[7.3,7.3],seed:4,crop:'mixed',edge:'boards'},{kind:'wheelbarrow',at:[10.9,7.6],seed:2,load:'earth',turn:-55},
      {kind:'fence',at:[-8.6,5.8],seed:6,long:6,turn:-2},{kind:'apple',at:[-3.2,7],seed:3,tall:3.4,leaves:60},{kind:'bush',at:[-12.6,6.4],seed:3},{kind:'rock',at:[-.6,7.6],seed:4,size:.55}],
    people:[{person:someone(4),action:'walk',at:[-4,2.4],path:[[-9,2.1],[-1,2.9],[5,2.3],[5,3.2],[-1,3.7],[-9,3]]},{person:someone(8),action:'chop',at:[-.4,-3],turn:35},{person:someone(11),action:'idle',at:[-7.6,1.1],turn:200},{person:someone(21),action:'idle',at:[3.6,.7],turn:-60}],
    camera:{...STREET_VIEW},light:{hour:15,weather:'clear',haze:1}}),
  // the same trade after dusk: lanterns, lit windows
  market:()=>({ground:{seed:9,season:'summer',paths:[{pts:[[-40,1],[40,1]],wide:3,kind:'cobble'}],yards:[{at:[0,1.3],d:[25,11],kind:'cobble'}]},
    things:[
      {kind:'house',at:[-7,-7],seed:21,wide:8,deep:6,storeys:2,walls:'timber',roof:'slate',trade:'tavern',wealth:70,age:25},{kind:'house',at:[1.6,-7],seed:22,wide:6,deep:6.5,storeys:2,gable:'front',walls:'brick',roof:'tiles',trade:'store',wealth:80,age:15},{kind:'house',at:[9.8,-7],seed:23,wide:7.5,deep:6,storeys:1,walls:'plaster',roof:'tiles',trade:'baker',wealth:50,age:40},
      // behind and between the houses
      {kind:'pine',at:[-1.9,-12.4],seed:4,tall:8},{kind:'birch',at:[5.9,-10.6],seed:6,tall:8,leaves:55},{kind:'oak',at:[-13.6,-7.4],seed:8,tall:7,leaves:55},
      // the shops' awnings and the tavern's tables
      {kind:'awning',at:[.1,-2.9],seed:3,wide:2.4,out:1.2,colour:'blue'},{kind:'awning',at:[10.15,-3.07],seed:6,wide:2.6,out:1.2,colour:'ochre'},
      {kind:'boardtable',at:[-10,-1.9],seed:2,laid:'mugs'},{kind:'boardtable',at:[-3.7,-2.45],seed:5,laid:'a meal',long:1.6},{kind:'barrel',at:[-11.7,-3.1],seed:4},{kind:'barrel',at:[-12.6,-2.6],seed:5},
      // the row of stalls
      {kind:'stall',at:[-5.4,.1],seed:2,trade:'vegetables',turn:5},{kind:'stall',at:[4.6,-.6],seed:5,trade:'cloth',turn:-4},{kind:'stall',at:[8.9,.3],seed:7,trade:'pots',turn:-12},
      {kind:'notice',at:[-1.9,-2.9],seed:2},{kind:'crate',at:[2.3,-1.2],seed:2,turn:20},{kind:'basket',at:[-3.3,.2],seed:3},{kind:'crates',at:[11.3,1.6],seed:2,turn:-30},
      {kind:'lantern',at:[-8.2,.9],seed:1},{kind:'lantern',at:[-.6,-1.2],seed:2},{kind:'lantern',at:[6.6,3.6],seed:3},
      // the lower side: stalls that face the square, the carter, trees at the corners
      {kind:'stall',at:[-3.2,6],seed:9,trade:'fish',turn:184},{kind:'stall',at:[2.4,6.3],seed:11,trade:'bread',turn:175},{kind:'crates',at:[5,6.6],seed:7,turn:200},{kind:'sack',at:[-.5,6.4],seed:4},
      {kind:'cart',at:[-9.6,4.9],seed:3,turn:70},{kind:'hedge',at:[9.7,7.6],seed:5,long:5,tall:1},{kind:'oak',at:[14,6.8],seed:3,tall:5,leaves:50},{kind:'bush',at:[-12.8,7.6],seed:6},{kind:'flowers',at:[-6.6,8],seed:3}],
    people:[{person:someone(11),action:'idle',at:[-5.2,1],turn:180},{person:someone(4),action:'walk',at:[0,2.3],path:[[-6,2.6],[4,2.2],[4,3.5],[-6,3.7]]},{person:someone(15),action:'idle',at:[4.8,.9],turn:170},{person:someone(27),action:'idle',at:[.6,.4],turn:-70},{person:someone(30),action:'idle',at:[-.6,.7],turn:95}],
    camera:{...STREET_VIEW},light:{hour:20.6,weather:'clear',haze:1}}),
  // a poor yard at harvest
  farm:()=>({ground:{seed:14,season:'autumn',paths:[{pts:[[-40,5.6],[-6,5.2],[4,5.7],[40,4.8]],wide:2.2,kind:'earth'},{pts:[[-3.9,-1.6],[-2.6,2],[-1.6,5]],wide:1.2,kind:'earth'}],yards:[{at:[-1,-.2],d:[9,3.4],kind:'earth'}]},
    things:[
      {kind:'house',at:[-4.4,-4.6],seed:31,season:'autumn',wide:8.5,deep:5.5,storeys:1,walls:'log',roof:'thatch',wealth:14,age:75},{kind:'shed',season:'autumn',at:[4.6,-4.6],seed:3},{kind:'hay',season:'autumn',at:[8.4,-3.4],seed:2},
      // the orchard and the wind break behind
      {kind:'hedge',at:[1.6,-8.6],seed:4,long:7,tall:1.4,season:'autumn'},{kind:'apple',at:[-.4,-11],seed:6,season:'autumn',tall:4},{kind:'apple',at:[4.6,-10.6],seed:8,season:'autumn',tall:3.6,leaves:60},{kind:'oak',at:[-11.6,-4.4],seed:7,season:'autumn',tall:7},{kind:'birch',at:[9.8,-8],seed:3,season:'autumn'},{kind:'apple',at:[12.4,.6],seed:4,season:'autumn',tall:3.6},
      // wood
      {kind:'chopping',at:[-7.2,1.2],seed:3},{kind:'woodpile',season:'autumn',at:[-9.4,-1],seed:4},
      // the meal outside
      {kind:'boardtable',season:'autumn',at:[-10.2,1.7],seed:4,laid:'a meal'},
      // harvest coming in
      {kind:'cart',season:'autumn',at:[2.4,1.4],seed:2,turn:64},{kind:'crates',season:'autumn',at:[2.1,-2],seed:6,turn:-12},{kind:'basket',season:'autumn',at:[4.4,1.6],seed:4},{kind:'sack',season:'autumn',at:[3.9,-2.1],seed:5},
      {kind:'washing',season:'autumn',at:[7.4,.9],seed:3},{kind:'beehive',season:'autumn',at:[11.6,-2.6],seed:2},{kind:'trough',season:'autumn',at:[.4,-1.1],seed:2},{kind:'ladder',season:'autumn',at:[6.5,-2.2],seed:2},
      {kind:'fence',season:'autumn',at:[-6.5,3.7],seed:4,long:7},{kind:'fence',season:'autumn',at:[5.8,3.9],seed:9,long:9},
      // the garden over the way
      {kind:'garden',season:'autumn',at:[1.6,8],seed:3,crop:'cabbages',edge:'logs'},{kind:'garden',season:'autumn',at:[4.6,8.1],seed:7,crop:'leeks',edge:'logs'},{kind:'wheelbarrow',season:'autumn',at:[7.2,7.8],seed:5,load:'cabbages',turn:-70},
      {kind:'arch',season:'autumn',at:[-1.4,7.5],seed:2},{kind:'bush',season:'autumn',at:[-5,8],seed:4},{kind:'stump',at:[-9,8],seed:3,season:'autumn'}],
    people:[{person:someone(33),action:'dig',at:[-1,1.2],turn:30},{person:someone(18),action:'haul',at:[3,6],path:[[-8,5.2],[8,5],[8,5.9],[-8,6.1]]},{person:someone(9),action:'chop',at:[-6.3,.2],turn:-60}],
    camera:{...STREET_VIEW},light:{hour:16.6,weather:'cloudy',haze:1}}),
  // the edge of the town in snow
  winter:()=>({ground:{seed:17,season:'winter',paths:[{pts:[[-40,3],[-3,2.6],[40,3.4]],wide:2.2,kind:'earth'},{pts:[[-5.4,-1.8],[-4.6,2]],wide:1.1,kind:'earth'},{pts:[[7.4,-2],[6.6,2.4]],wide:1.1,kind:'earth'}],yards:[]},
    things:[
      {kind:'house',at:[-5.4,-4.6],seed:41,season:'winter',wide:8,deep:5.5,storeys:1,walls:'stone',roof:'slate',wealth:55,age:40},
      {kind:'house',at:[7.6,-5],seed:47,season:'winter',wide:6.5,deep:5,storeys:1,walls:'log',roof:'thatch',wealth:28,age:55},
      // the wood behind
      {kind:'pine',at:[1.4,-7.4],seed:2,season:'winter',tall:8},{kind:'pine',at:[3,-10.6],seed:5,season:'winter',tall:7},{kind:'pine',at:[13.4,-7.6],seed:7,season:'winter',tall:8.5},{kind:'pine',at:[-1.4,-11],seed:9,season:'winter',tall:8},{kind:'pine',at:[11,-10.4],seed:11,season:'winter',tall:7},{kind:'oak',at:[-12.6,-3],seed:9,season:'winter',tall:7},{kind:'hedge',at:[-10.6,-8.6],seed:3,long:5,season:'winter'},
      // by the doors
      {kind:'woodpile',season:'winter',at:[.6,-2.3],seed:3},{kind:'crates',season:'winter',at:[-9,-.9],seed:3,turn:18},{kind:'barrel',season:'winter',at:[-7.9,-1.1],seed:6},{kind:'bench',season:'winter',at:[-2.6,-1.2],seed:4},
      {kind:'sack',season:'winter',at:[4.7,-1.8],seed:3},{kind:'barrel',season:'winter',at:[10.4,-1.8],seed:2},{kind:'chopping',season:'winter',at:[1.6,-.2],seed:5},
      // the carter just in
      {kind:'cart',season:'winter',at:[10.2,1],seed:6,turn:-82,load:'barrels'},
      {kind:'lantern',season:'winter',at:[-1.2,.9],seed:4},{kind:'fence',season:'winter',at:[-9.6,5.2],seed:8,long:7},{kind:'fence',season:'winter',at:[7.4,5.3],seed:5,long:8},{kind:'signpost',season:'winter',at:[1.8,5.4],seed:2},
      {kind:'wheelbarrow',season:'winter',at:[-3.4,6.4],seed:3,load:'logs',turn:65},{kind:'log',season:'winter',at:[-7,7.8],seed:4,turn:8},{kind:'bush',season:'winter',at:[4.6,7.6],seed:2},{kind:'rock',at:[-13,6.8],seed:5,season:'winter'},{kind:'stump',at:[9,7.6],seed:2,season:'winter'}],
    people:[{person:someone(25),action:'walk',at:[0,3],path:[[-8,2.6],[7,3],[7,3.7],[-8,3.4]]},{person:someone(12),action:'chop',at:[1.6,.9],turn:180},{person:someone(36),action:'idle',at:[7.6,1.2],turn:90},{person:someone(7),action:'idle',at:[-3.8,-.4],turn:20}],
    camera:{...STREET_VIEW},light:{hour:19.7,weather:'clear',haze:1}}),
};
if(globalThis.roomScene){SCENES.room=()=>roomScene();SCENES.tavern=()=>roomScene({trade:'tavern',wide:10,deep:7.5,wealth:60,seed:5});}
