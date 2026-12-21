import re,sys
def view(f):
    t=open(f,encoding='utf-8').read().replace('\r\n','\n')
    bl=[];cur=None
    for l in t.split('\n'):
        if l.startswith('> '): cur=[l[2:],[]];bl.append(cur)
        elif cur: cur[1].append(l)
    out=[]
    for c,b in bl:
        if c.startswith('/why'):
            f={m[0]:m[1] for m in re.findall(r'^  ([\w.]+): (.*)$',"\n".join(b),re.M)}
            out.append('   WHY chosen=%s | choice=%s'%(f.get('chosen','')[:70],f.get('choice','')[:50]))
        elif c.startswith('/mem'): out.append('   MEM '+c+': '+' / '.join(x.strip() for x in b)[:230])
        elif c.startswith('/parse'): pass
        elif c.startswith('/wait') or c.startswith('/to') or not c.startswith('/'):
            out.append('> '+c+' => '+' | '.join(x for x in b if re.match(r'^[A-Z][a-z]+: ',x)))
        elif c.startswith('/time'): out.append('  [%s] %s'%(c,' '.join(b)[:100]))
    return out
for c in sys.argv[2:]:
    print('==',c); print('\n'.join(view(f'{c}-{sys.argv[1]}.txt')))
