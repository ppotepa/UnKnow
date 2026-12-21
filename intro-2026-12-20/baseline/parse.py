import re,sys,glob,collections
hdr=re.compile(r'^\[(\d\d:\d\d:\d\d)\] (.+?) \((\w+)\): "(.*)"$')
say=re.compile(r'^\[\d\d:\d\d:\d\d\] visitor Say: "(.*)"$')
lis=re.compile(r'^    (.+?): (\w+) heard "')
import os
PRE=os.environ.get('PRE','out')
res={}
for prof in ['dev-talk','full']:
  for f in sorted(glob.glob(PRE+f'_{prof}_*.txt')):
    cat=f[-5]
    L=open(f,encoding='utf-8').read().splitlines()
    cur=None; blocks=[]
    i=0
    while i<len(L):
        m=say.match(L[i])
        if m:
            cur={'line':m.group(1),'und':None,'reply':None,'act':None}; blocks.append(cur)
            j=i+1
            while j<len(L) and L[j].startswith('    '):
                k=lis.match(L[j])
                if k and cur['und'] is None and k.group(1)!='the visitor': cur['und']=k.group(2)
                j+=1
            i=j; continue
        h=hdr.match(L[i])
        if h and cur is not None and cur['reply'] is None:
            j=i+1; tovis=False
            while j<len(L) and L[j].startswith('    '):
                if L[j].startswith('    the visitor:'): tovis=True
                j+=1
            if tovis: cur['reply']=h.group(4); cur['act']=h.group(3)
            i=j; continue
        i+=1
    for b in blocks: res[(prof,cat,b['line'])]=b
lines=[l.rstrip('\n').split('|',1) for l in open('lines.txt',encoding='utf-8')]
out=open(PRE+'_table.tsv','w',encoding='utf-8')
for n,(c,t) in enumerate(lines,1):
    a=res.get(('dev-talk',c,t),{}); b=res.get(('full',c,t),{})
    out.write('\t'.join(map(str,[n,c,t,a.get('und'),a.get('act'),a.get('reply'),b.get('und'),b.get('act'),b.get('reply')]))+'\n')
