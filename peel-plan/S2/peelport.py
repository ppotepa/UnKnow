import sys, re
DATA = open(r"E:\Git\uknown-lingua\languages\en\peel.txt", encoding="utf-8").read()
WH = ["what","who","whom","whose","where","when","why","which","how","wat"]
AUX = "do does did is are am was were have has had can could will would shall should may might must dont doesnt didnt isnt".split()
NOADDR = "only close real great little fellow other another own special loyal faithful trusted bad kind same such what which whose first last a an the my your his her its our their this that these those some any no every each one of to for with from by in on at about like as and or but good best old new dear true is are be am was".split()
PAST = "did didnt was wasnt had went came said saw got gave took made found told left met sold bought brought knew thought heard lost ate slept kept began".split()
AGAIN_TIME = "when why will would can could shall should may might must see meet come go visit back try".split()
MAXW = 24
SUBJECT = 'the a an my your his her its our their this that these those i you he she it we they there'.split()
class Row: pass
def parse(src):
    out=[]; kind=None
    for raw in src.split("\n"):
        line = raw.split('#')[0].strip()
        if not line: continue
        if line.startswith('[') and line.endswith(']'):
            kind = line[1:-1]; continue
        r=Row(); r.kind=kind; r.words=[]; r.q=r.c=r.p=r.now=r.wh=r.free=False; r.nb=[]; r.na=[]; r.grade=None
        into=' '
        for w in line.split():
            if w in ('!','<','='): into=w
            elif w=='~q': r.q=True
            elif w=='~c': r.c=True
            elif w=='~p': r.p=True
            elif w=='~now': r.now=True
            elif w=='~wh': r.wh=True
            elif w=='~free': r.free=True
            elif w.startswith('~'): raise Exception(w)
            elif into=='!': r.nb.append(w)
            elif into=='<': r.na.append(w)
            elif into=='=': r.grade=int(w)
            else: r.words.append(w)
        assert r.words and ((kind=='often')==(r.grade is not None)), line
        out.append(r)
    out.sort(key=lambda r:-len(r.words))
    return out
ROWS=parse(DATA)
def isapos(c): return c in "'\u2019\u2018"
def tokens(text):
    for c in text:
        if not (c.isalnum() or c.isspace() or isapos(c) or c in "?!.,;:-\u2013\u2014\u2026"): return None
    out=[]; opn=False
    n=len(text)
    for i,c in enumerate(text):
        nxt = text[i+1] if i+1<n else None
        inside = opn and isapos(c) and nxt is not None and nxt.isalnum()
        if not c.isalnum() and not inside:
            opn=False; continue
        if not opn:
            out.append([ '', i, i]); opn=True
        t=out[-1]; t[2]=i+1
        if not inside: t[0]+=c.lower()
    return out if len(out)<=MAXW else None
def is_wh(t):
    return any(t.startswith(w) and t[len(w):] in ("","s","re","d","ll") for w in WH)
def is_aux(t): return t in AUX
class Work:
    def __init__(s,text,toks):
        s.text=text; s.toks=toks; s.keep=list(range(len(toks))); s.marks=[]
    def t(s,at): return s.toks[s.keep[at]][0] if 0<=at<len(s.keep) else ""
    def gap(s,at):
        if at+1<len(s.keep):
            a=s.keep[at]; b=s.keep[at+1]
            return s.text[s.toks[a][2]:s.toks[b][1]]
        return ""
    def comma(s,at):
        g=s.gap(at)
        return any(ch in g for ch in ",;:.?!\u2013\u2014\u2026") or " -" in g
    def asks(s,at):
        f,sec=s.t(at),s.t(at+1)
        return (is_wh(f) and not (f=="what" and sec in ("a","an"))) or (is_aux(f) and sec not in ("","not"))
    def possessive(s,at):
        i=s.keep[at]
        return any(isapos(c) for c in s.text[s.toks[i][1]:s.toks[i][2]])
    def main_question(s,at):
        f,sec=s.t(at),s.t(at+1)
        return s.asks(at) and not (is_wh(f) and not is_aux(sec) and sec in SUBJECT)
    def past(s):
        for i in s.keep:
            t=s.toks[i]
            if t[0] in PAST or (t[0]=="were" and t[2]-t[1]==4) or (len(t[0])>4 and t[0].endswith("ed") and not t[0].endswith("eed") and t[0]!="hundred"): return True
        return False
    def fits(s,r,at): return all(s.t(at+k)==w for k,w in enumerate(r.words)) and not any(s.comma(at+k) for k in range(len(r.words)-1))
    def names_at(s,at,names):
        c=0
        for k in range(at,len(s.keep)):
            if s.t(k) in names: c+=1
            else: break
        return c
    def only_address(s,at,names):
        left=len(s.keep)-at
        return s.names_at(at,names)==left or any(r.kind=='address' and len(r.words)==left and s.fits(r,at) for r in ROWS)
    def take(s,kind,at,n,grade):
        a=s.keep[at]; b=s.keep[at+n-1]
        sp=(s.toks[a][1], s.toks[b][2])
        s.marks.append((kind,s.text[sp[0]:sp[1]],sp,grade))
        del s.keep[at:at+n]
    def start(s,names):
        for r in ROWS:
            n=len(r.words)
            if r.kind not in('open','greet','address') or len(s.keep)<n+2 or not s.fits(r,0): continue
            comma=s.comma(n-1); asks=s.asks(n)
            reply = len(s.keep)==n+2 and is_aux(s.t(n))
            if r.kind=='address':
                ok = comma or (r.free and asks and any(m[0]=='greet' for m in s.marks))
            elif r.kind=='greet':
                n2 = n + (1 if (not comma and s.t(n) in ('there','again','all')) else 0)
                ok = (not r.c or comma) and len(s.keep)>=n2+2 and not s.only_address(n2,names)
                if ok:
                    s.take(r.kind,0,n2,None); return True
                continue
            else:
                ok = (not reply) and (not r.q or asks) and (not r.c or comma) and (not r.p or comma or s.main_question(n)) and s.t(n) not in r.nb
            if ok:
                s.take(r.kind,0,n,None); return True
        n=s.names_at(0,names)
        if n>0 and len(s.keep)>=n+2 and (s.comma(n-1) or is_wh(s.t(n))):
            s.take('address',0,n,None); return True
        return False
    def end(s,names):
        ln=len(s.keep)
        for r in ROWS:
            n=len(r.words)
            if r.kind not in('tail','address','again','tag') or ln<n+2 or not s.fits(r,ln-n): continue
            at=ln-n
            comma=s.comma(at-1); before=s.t(at-1)
            if r.kind=='address':
                ok = comma or (r.free and before not in NOADDR and not s.possessive(at-1))
            elif r.kind=='again':
                ok = is_wh(s.t(0)) and not any(s.toks[i][0] in AGAIN_TIME for i in s.keep)
            else:
                ok = (not r.q or s.asks(0)) and (not r.c or comma) and (not r.p or comma or s.main_question(0)) and before not in r.na and not (r.now and s.past()) and (r.kind!='tag' or '?' in s.text[s.toks[s.keep[ln-1]][2]:])
            if ok:
                s.take(r.kind,at,n,None); return True
        n=0
        for i in reversed(s.keep):
            if s.toks[i][0] in names: n+=1
            else: break
        if n>0 and ln>=n+2 and s.comma(ln-n-1):
            s.take('address',ln-n,n,None); return True
        return False
    def inside(s):
        ln=len(s.keep)
        for r in ROWS:
            n=len(r.words)
            if r.kind not in('middle','often') or ln<n+2: continue
            for at in range(0,ln-n+1):
                if not s.fits(r,at): continue
                before = s.t(at-1) if at>0 else ""
                after = s.t(at+n)
                place = r.kind=='often' or (at>0 and at+n<ln)
                commas = (not r.c) or (at>0 and s.comma(at-1) and s.comma(at+n-1))
                wh = (not r.wh) or (at==1 and is_wh(before))
                if place and commas and wh and before not in r.na and after not in r.nb:
                    s.take(r.kind,at,n,r.grade); return True
        return False
    def core(s):
        if not s.keep: return None
        first=s.keep[0]; last=s.keep[-1]
        out=""
        for k,i in enumerate(s.keep):
            w=s.text[s.toks[i][1]:s.toks[i][2]]
            cap = k==0 and i>0 and s.text[s.toks[0][1]:][:1].isupper()
            out += (w[:1].upper()+w[1:]) if cap and w else w
            if i==last: break
            nxt=s.keep[k+1]
            gap=s.text[s.toks[i][2]:s.toks[nxt][1]]
            if any(ch in gap for ch in ".?!\u2026"): return None
            out += " " if nxt>i+1 else gap
        def mark(x):
            for c in x:
                if c in "?!.": return c
            return None
        after = s.toks[last+1][1] if last+1<len(s.toks) else len(s.text)
        end = mark(s.text[s.toks[last][2]:after])
        if end is None:
            end = mark(s.text[s.toks[-1][2]:])
        if end=='?' and any(m[0]=='tag' for m in s.marks) and not (is_wh(s.toks[first][0]) or is_aux(s.toks[first][0])):
            end='.'
        if end: out+=end
        return out
def peel(text,names):
    toks=tokens(text)
    if toks is None: return None
    nm=[]
    for n in names:
        for p in n.split():
            nm.append("".join(c.lower() for c in p if not isapos(c)))
    w=Work(text,toks)
    while w.start(nm) or w.end(nm) or w.inside(): pass
    if not w.marks: return None
    core=w.core()
    if core is None: return None
    return core, sorted(w.marks,key=lambda m:m[2][0])
if __name__=="__main__":
    names=["Alta","Reed"]
    for line in sys.stdin.read().split("\n"):
        if line=="" : 
            print(repr(line),"->",peel(line,names)); continue
        r=peel(line,names)
        if r is None: print(f"{line!r:60} -> (none)")
        else: print(f"{line!r:60} -> {r[0]!r}  {[(m[0],m[1]) for m in r[1]]}")
