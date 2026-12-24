# Matter as pieces [material, bottom, height] at one place, bottom to top, whole units. Gaps are what no piece covers.
import random, collections, time
def tidy(c):                       # sort by place, join touching pieces of the same stuff
    c.sort(key=lambda p:p[1]); out=[]
    for m,z,h in c:
        if h==0: continue
        if out and out[-1][0]==m and out[-1][1]+out[-1][2]==z: out[-1][2]+=h
        else: out.append([m,z,h])
    return out
def ok(c): return all(a[1]+a[2]<=b[1] for a,b in zip(c,c[1:])) and all(p[2]>0 for p in c)
def dig(c,lo,hi):                  # take out everything between two heights; may split pieces
    keep=[];got=collections.Counter()
    for m,z,h in c:
        a,b=max(z,lo),min(z+h,hi)
        if a>=b: keep.append([m,z,h]); continue
        got[m]+=b-a
        if a>z: keep.append([m,z,a-z])
        if b<z+h: keep.append([m,b,z+h-b])
    return tidy(keep),got
def gaps(c,sky=10**9):             # empty spans, and whether liquid lies at the foot
    out=[];z=0
    for p in c:
        if p[1]>z: out.append((z,p[1]))
        z=p[1]+p[2]
    out.append((z,sky)); return out
def add(c,m,at,h):                 # put stuff in at a height: fills the gap there, and what does not fit is given back
    for lo,hi in gaps(c):
        if hi>at:
            z=max(lo,at); n=min(h,hi-z); return tidy(c+[[m,z,n]]),h-n
    return c,h
def total(w):
    t=collections.Counter()
    for c in w:
        for m,_,h in c: t[m]+=h
    return t
random.seed(3); w=[[[0,0,1000]] for _ in range(50)]; book=total(w); most=0; t0=time.time()
for n in range(200000):
    i=random.randrange(50); j=(i+random.choice((1,49)))%50; r=random.random(); m=random.randrange(6); z=random.randrange(1500); h=random.randrange(1,120)
    if r<.35: w[i],got=dig(w[i],z,z+h); book-=got
    elif r<.7: w[i],back=add(w[i],m,z,h); book[m]+=h-back
    else:                          # move a slice next door, keep what does not fit
        w[i],got=dig(w[i],z,z+h)
        for k,v in got.items():
            w[j],back=add(w[j],k,z,v)
            if back: 
                w[i],b2=add(w[i],k,z,back); assert b2==0
    assert ok(w[i]) and ok(w[j]); most=max(most,len(w[i]))
now=total(w); print("200000 random edits, splits, joins and moves: off by",sum(abs(now[k]-book[k]) for k in range(6)),"| most pieces in one place",most,"| %.0f s"%(time.time()-t0))
# contacts at a face: overlaps between the pieces of two neighbours
def touches(a,b): return sum(1 for p in a for q in b if min(p[1]+p[2],q[1]+q[2])>max(p[1],q[1]))
x=[(len(w[i]),len(w[i+1]),touches(w[i],w[i+1])) for i in range(49)]; print("side contacts never exceed pieces a+b-1:",all(t<=a+b-1 for a,b,t in x),"| mean pieces %.1f, mean side contacts %.1f"%(sum(a for a,_,_ in x)/49,sum(t for *_,t in x)/49))
# a cavern: rock, gap, rock. W is water. Free-surface flow between gaps that open on each other.
W=9
def surf(c,lo,hi):                 # water standing on the floor lo of a gap that ends at hi
    for m,z,h in c:
        if m==W and z==lo: return h
    return 0
def rooms(c):                      # spans not filled by solid
    return gaps([p for p in c if p[0]!=W])
def flow(cols,steps):
    for _ in range(steps):
        give=[]
        for i in range(len(cols)-1):
            for lo,hi in rooms(cols[i]):
                for l2,h2 in rooms(cols[i+1]):
                    if min(hi,h2)<=max(lo,l2): continue
                    a,b=surf(cols[i],lo,hi),surf(cols[i+1],l2,h2); sill=max(lo,l2); d=(lo+a)-(l2+b)
                    q=int(d/4); q=min(q,max(lo+a-sill,0)//3) if q>0 else max(q,-(max(l2+b-sill,0)//3))
                    if q: give.append((i,lo,l2,q))
        for i,lo,l2,q in give:
            a,z1,b,z2=(i,lo,i+1,l2) if q>0 else (i+1,l2,i,lo); q=abs(q)
            for c,z,s in((cols[a],z1,-q),(cols[b],z2,q)):
                p=next((p for p in c if p[0]==W and p[1]==z),None)
                if p: p[2]+=s
                else: c.append([W,z,s]); c.sort(key=lambda p:p[1])
        for i in range(len(cols)): cols[i]=tidy(cols[i])
    return cols
def world(low): # chambers 0-9 and 20-29, floor 100 roof 600; tunnel 10-19, roof `low`
    return [[[0,0,100],[0,600 if not 10<=i<20 else low,2000]] for i in range(30)]
for name,low in(("open tunnel",600),("low tunnel, fills up",160)):
    c=world(low)
    for i in range(10): c[i],b=add(c[i],W,100,300); assert b==0
    before=total(c)[W]; bad=0
    c=flow(c,20000); 
    for x in c:
        if not ok(x): bad+=1
    print(name,"| water off by",total(c)[W]-before,"| columns where water overlaps rock",bad,"| levels left, tunnel, right:",[surf(c[i],100,0) for i in(3,14,26)])
