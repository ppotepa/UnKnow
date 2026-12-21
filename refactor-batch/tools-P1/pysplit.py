import sys,re,json
# python pysplit.py spec.json
# spec: {"src":..., "helper":..., "doc":..., "imports":[...lines], "ranges":[[a,b],...], "after_line":N, "stem":"check_talk_graph", "names":[...], "reexport_comment":...}
spec=json.load(open(sys.argv[1]))
raw=open(spec['src'],encoding='utf-8',newline='').read()
crlf='\r\n' in raw
L=raw.replace('\r\n','\n').split('\n')
rs=sorted(spec['ranges'])
chunk=[]
for a,b in rs:
    seg=L[a-1:b]
    # drop trailing blank lines of a segment, join segments with two blanks
    while seg and seg[-1]=='': seg.pop()
    chunk.append(seg)
body=[]
for i,seg in enumerate(chunk):
    if i: body+=['','']
    body+=seg
head=['"""'+spec['doc']+'"""','']+spec['imports']+['','']
out='\n'.join(head+body).rstrip('\n')+'\n'
# remove ranges from the source (also one adjacent blank line pair collapse)
keep=[]
dead=set()
for a,b in rs:
    dead.update(range(a,b+1))
for i,l in enumerate(L,1):
    if i not in dead: keep.append(l)
# collapse runs of >2 blank lines
res=[];blank=0
for l in keep:
    if l=='':
        blank+=1
        if blank>2: continue
    else: blank=0
    res.append(l)
text='\n'.join(res)
ins=spec['insert']
marker=spec['after_text']
assert text.count(marker)==1,marker
text=text.replace(marker,marker+'\n'+ins,1)
nm=lambda t: t.replace('\n','\r\n') if crlf else t
open(spec['helper'],'w',encoding='utf-8',newline='').write(nm(out))
open(spec['src'],'w',encoding='utf-8',newline='').write(nm(text))
print(spec['src'],len(L),'->',len(text.split('\n')),'; helper',len(out.split('\n'))-1)
