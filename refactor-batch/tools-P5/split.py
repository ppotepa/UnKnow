import re
p='motive.rs'
L=open('E:/uknown-lingua-evidence/refactor-batch/tools-P5/motive.rs.orig',encoding='utf-8').read().split('\n')
def seg(a,b): return L[a-1:b]  # 1-indexed inclusive
assert L[385].startswith('impl Motives {') and L[699]=='}', (L[385],L[699])
assert L[930]=='impl Life {'
assert L[1217]=='    }' and L[1219].lstrip().startswith('///')
assert L[1542]=='    }' and L[1544].lstrip().startswith('///')
m=L.index('mod candidates;')
assert L[m-2]=='}' and L[m-1]==''
end_life=m-1  # 1-indexed line of closing }
def vis(lines):
    out=[]
    for s in lines:
        s=re.sub(r'^(\s*)fn ',r'\1pub(super) fn ',s)
        s=re.sub(r'^(\s*)const KINDS',r'\1pub(super) const KINDS',s)
        s=re.sub(r'^    (held|room|v): ',r'    pub(super) \1: ',s)
        out.append(s)
    return out
def write(name,doc,body):
    open('motive/'+name,'w',encoding='utf-8',newline='\n').write('//! '+doc+'\n\nuse super::*;\n\n'+'\n'.join(vis(body)).rstrip('\n')+'\n')
write('state.rs','What the motive rules remember: the methods of `Motives` (A11).',seg(386,700))
write('words.rs','What things are called and how a plan is worded (A11).',seg(702,794))
write('stock.rs','What a resident perceives of stock, and who stands within hearing (A11).',seg(796,930))
write('tick.rs','The minute tick of the motive rules: wakes, shortages, visits, learning (A11).',seg(931,1218)+['}'])
write('turn.rs','One resident\'s turn: candidates, ranking, facts, due releases (A11).',['impl Life {']+seg(1220,1543)+['}'])
write('say.rs','Saying a chosen candidate and the topics a resident cares about (A11).',['impl Life {']+seg(1545,end_life))
head=seg(1,385)
tail=seg(m,len(L))
mid='''mod say;
mod state;
mod stock;
mod tick;
mod turn;
mod words;

pub use words::{concept_of, have_plan, need_plan, person_key, place_key, planned_need};
pub(crate) use stock::{hungry_for, knows_and_trusted, needed_kind, shortages, Grid, Stock};
#[allow(unused_imports)]
use stock::{perceive, tile_gap, within};
#[allow(unused_imports)]
use words::{believed, daypart, kinds_for};
#[cfg(test)]
use words::plan;
'''.split('\n')
open(p,'w',encoding='utf-8',newline='\n').write('\n'.join(head+['']+mid+tail))
