# Water under roofs. Unknown: head e. Water held is clamp(e - floor, 0, room). Flow follows the slope of e, and is solved
# together with the storage, so a full passage passes pressure on at once (after Casulli and Stelling). Then whole units move.
import time
def solve(diag,off,b):
    n=len(b); c=[0]*n; d=[0]*n
    for i in range(n):
        m=diag[i]-(off[i-1]*c[i-1] if i else 0); c[i]=off[i]/m if i<n-1 else 0; d[i]=(b[i]-(off[i-1]*d[i-1] if i else 0))/m
    for i in range(n-2,-1,-1): d[i]-=c[i]*d[i+1]
    return d
def run(floor,roof,v,steps,dt=.02,dx=1.0,g=9.81,drag=.3):
    n=len(v); u=[0.0]*(n-1); e=[floor[i]+v[i]/1e6 for i in range(n)]; v=v[:]; most=0; it=0; log=[]
    for s in range(steps):
        h=[x/1e6 for x in v]
        a=[max(0,min(max(e[i],e[i+1]),roof[i],roof[i+1])-max(floor[i],floor[i+1])) for i in range(n-1)]
        a=[min(a[i],h[i] if (u[i]>0 or (u[i]==0 and e[i]>e[i+1])) else h[i+1]) for i in range(n-1)]
        k=1/(1+drag*dt); T=[g*a[i]*dt*dt/dx/dx*k for i in range(n-1)]; F=[a[i]*u[i]*k*dt/dx for i in range(n-1)]
        for r in range(30):                       # storage is piecewise linear: a few rounds are exact
            P=[1.0 if floor[i]<e[i]<roof[i] else (1e-9 if e[i]>=roof[i] else (1.0 if h[i]>0 or e[i]>=floor[i] else 1e-9)) for i in range(n)]
            S=[min(max(e[i]-floor[i],0),roof[i]-floor[i]) for i in range(n)]
            b=[h[i]-(F[i] if i<n-1 else 0)+(F[i-1] if i else 0)-S[i]+P[i]*e[i] for i in range(n)]
            D=[P[i]+(T[i] if i<n-1 else 0)+(T[i-1] if i else 0) for i in range(n)]
            new=solve(D,[-x for x in T],b); done=max(abs(x-y) for x,y in zip(new,e))<1e-10; e=new; it+=1
            if done: break
        q=[0]*(n-1); 
        for i in range(n-1): u[i]=k*(u[i]-g*dt/dx*(e[i+1]-e[i])) if a[i]>0 else 0.0; q[i]=round(a[i]*u[i]*dt/dx*1e6)
        out=[max(q[i],0) if i<n-1 else 0 for i in range(n)]; out=[out[i]+(max(-q[i-1],0) if i else 0) for i in range(n)]
        for i in range(n-1):                      # never more than is there
            j=i if q[i]>0 else i+1
            if out[j]>v[j]: q[i]=int(q[i]*v[j]/out[j])
        for i in range(n-1): v[i]-=q[i]; v[i+1]+=q[i]
        most=max(most,max(v[i]-round((roof[i]-floor[i])*1e6) for i in range(n)))
        if s in(24,99,399): log.append((round(s*dt+dt,1),round(v[3]/1e6,3),round(v[-4]/1e6,3)))
    return v,e,most,it/steps,log
n=60; floor=[0.0]*n; 
for name,roof in(("open passage",[9.0]*n),("passage 0.1 m high, full",[9.0]*20+[0.1]*20+[9.0]*20)):
    v=[1000000+37*(i%5) if i<20 else 100000 for i in range(n)]; b=sum(v); t=time.time(); w,e,most,it,log=run(floor,roof,v,6000)
    print(name,"| off by",sum(w)-b,"| most above the roof",most,"um | rounds per step %.1f"%it,"| (s, left, right)",log,"end",round(w[3]/1e6,4),round(w[-4]/1e6,4),"pressure head in passage",round(e[30],4),"| %.0f s"%(time.time()-t))
# siphon-like dip: passage lower than both chambers and full from the start
floor=[1.0]*20+[0.0]*20+[1.0]*20; roof=[9.0]*20+[0.3]*20+[9.0]*20
floor[20]=floor[39]=0.0; roof[20]=roof[39]=9.0
v=[round(((2.0-1.0) if i<20 else (0.3 if 20<i<39 else (2.0 if i==20 else 1.2 if i==39 else .2)))*1e6) for i in range(60)]; b=sum(v); w,e,most,it,log=run(floor,roof,v,6000)
print("dip, U-tube | off by",sum(w)-b,"| above roof",most,"um | surface left",round(1+w[3]/1e6,4),"right",round(1+w[-4]/1e6,4))
