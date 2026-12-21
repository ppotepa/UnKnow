import ast,sys,builtins
# usage: pyfree.py file start-end[,start-end...]   (1-based inclusive line ranges, top-level nodes wholly inside)
path=sys.argv[1]
ranges=[tuple(map(int,r.split('-'))) for r in sys.argv[2].split(',')]
src=open(path,encoding='utf-8').read()
tree=ast.parse(src)
def inr(n):
    return any(a<=n.lineno and n.end_lineno<=b for a,b in ranges)
chunk=[n for n in tree.body if inr(n)]
rest=[n for n in tree.body if not inr(n)]
def defined(nodes):
    d=set()
    for top in nodes:
        for n in ast.walk(top):
            if isinstance(n,(ast.FunctionDef,ast.ClassDef,ast.AsyncFunctionDef)): d.add(n.name)
            if isinstance(n,ast.Name) and isinstance(n.ctx,(ast.Store,ast.Del)): d.add(n.id)
            if isinstance(n,ast.arg): d.add(n.arg)
            if isinstance(n,(ast.Import,ast.ImportFrom)):
                for a in n.names: d.add((a.asname or a.name).split('.')[0])
            if isinstance(n,ast.ExceptHandler) and n.name: d.add(n.name)
    return d
def topdefs(nodes):
    d=set()
    for n in nodes:
        if isinstance(n,(ast.FunctionDef,ast.ClassDef)): d.add(n.name)
        elif isinstance(n,(ast.Assign,ast.AnnAssign)):
            for t in (n.targets if isinstance(n,ast.Assign) else [n.target]):
                for x in ast.walk(t):
                    if isinstance(x,ast.Name): d.add(x.id)
        elif isinstance(n,(ast.Import,ast.ImportFrom)):
            for a in n.names: d.add((a.asname or a.name).split('.')[0])
    return d
def loads(nodes):
    s=set()
    for top in nodes:
        for n in ast.walk(top):
            if isinstance(n,ast.Name) and isinstance(n.ctx,ast.Load): s.add(n.id)
    return s
bi=set(dir(builtins))
cd=defined(chunk); rd=topdefs(rest); ct=topdefs(chunk)
print('chunk top defs:',sorted(ct))
print('chunk needs from rest of module:',sorted((loads(chunk)-cd-bi)&rd))
print('chunk free (unresolved, not in rest):',sorted(loads(chunk)-cd-bi-rd))
print('rest uses chunk defs:',sorted(loads(rest)&ct))
print('rest needs imports (names loaded in rest) of module imports:',sorted(loads(rest)&{n for n in rd}))
