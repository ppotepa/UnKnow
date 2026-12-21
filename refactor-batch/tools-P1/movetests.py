import sys,re,os
src,dest,modname=sys.argv[1],sys.argv[2],(sys.argv[3] if len(sys.argv)>3 else 'tests')
raw=open(src,encoding='utf-8',newline='').read()
crlf='\r\n' in raw
L=raw.replace('\r\n','\n').split('\n')
start=None
for i,l in enumerate(L):
    if l==f'mod {modname} {{' and L[i-1]=='#[cfg(test)]': start=i-1;break
assert start is not None,'no tests mod'
j=start+2
while L[j]!='}': j+=1
body=L[start+2:j]
# multi-line string detection
inl=False;warn=[]
for k,l in enumerate(body):
    s=re.sub(r"'(\\.|[^'\\])'","",l)  # char lits
    s=re.sub(r'\\.','',s)
    n=s.count('"')
    if n%2==1: inl=not inl
    if inl: warn.append(start+3+k)
if warn: print('WARN multi-line string lines',warn[:10])
ded=[l[4:] if l.startswith('    ') else l for l in body]
out='\n'.join(ded).rstrip('\n')+'\n'
os.makedirs(os.path.dirname(dest),exist_ok=True)
assert not os.path.exists(dest),dest
open(dest,'w',encoding='utf-8',newline='').write(out.replace('\n','\r\n') if crlf else out)
new=L[:start]+['#[cfg(test)]',f'mod {modname};']+L[j+1:]
t='\n'.join(new)
open(src,'w',encoding='utf-8',newline='').write(t.replace('\n','\r\n') if crlf else t)
print(src,len(L),'->',len(new),'| moved',len(ded))
