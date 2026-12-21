# usage: movemod.py src dest modname [cfgtest]   moves `mod NAME {` body (col 0) to dest, leaves `mod NAME;`
import sys,re,os
src,dest,modname=sys.argv[1:4]
cfg=len(sys.argv)>4
raw=open(src,encoding='utf-8',newline='').read()
crlf='\r\n' in raw
L=raw.replace('\r\n','\n').split('\n')
for i,l in enumerate(L):
    if l in (f'mod {modname} {{',f'pub mod {modname} {{'): start=i;break
else: raise SystemExit('no mod')
if cfg: assert L[start-1]=='#[cfg(test)]'
j=start+1
while L[j]!='}': j+=1
body=L[start+1:j]
inl=False;warn=[]
for k,l in enumerate(body):
    s=re.sub(r"'(\\.|[^'\\])'","",l); s=re.sub(r'\\.','',s)
    if s.count('"')%2==1: inl=not inl
    if inl: warn.append(start+2+k)
if warn: print('WARN multi-line string lines',warn[:10])
ded=[l[4:] if l.startswith('    ') else l for l in body]
out='\n'.join(ded).rstrip('\n')+'\n'
os.makedirs(os.path.dirname(dest),exist_ok=True)
assert not os.path.exists(dest),dest
open(dest,'w',encoding='utf-8',newline='').write(out.replace('\n','\r\n') if crlf else out)
decl=L[start].replace(' {',';').rstrip()
new=L[:start]+[decl]+L[j+1:]
t='\n'.join(new)
open(src,'w',encoding='utf-8',newline='').write(t.replace('\n','\r\n') if crlf else t)
print(src,len(L),'->',len(new),'| moved',len(ded))
