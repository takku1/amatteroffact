import json,glob,os,sys,numpy as np
R=sys.argv[1]; hd=None
print(f'{"scene":28}{"usual":>8}{"2x":>8}{"4x":>8}   cap reached (0.5,1,2,4)')
for f in sorted(glob.glob(R+'/half/*/record.json')):
    n=os.path.basename(os.path.dirname(f)); d=json.load(open(f,encoding='utf8')); k=d['size'][0]*d['size'][1]
    def st(v,i): return np.fromfile(f'{R}/{v}/{n}/state-{i}.bin',dtype=np.int32)[:k*8].reshape(k,8)[:,:7].astype(float)
    try:
        m=len(glob.glob(f'{R}/half/{n}/state-*.bin'))-1; a=st('half',0); e=st('half',m); moved=np.abs(e-a).sum(); r=[np.abs(st(v,m)-e).sum()/max(moved,1)*100 for v in('x1','x2','x4')]
        cap=[any('speed cap' in x for x in json.load(open(f'{R}/{v}/{n}/record.json',encoding='utf8'))['anomalies']) for v in('half','x1','x2','x4')]
        print(f'{n:28}'+''.join(f'{x:7.1f}%' for x in r)+'   '+' '.join('x' if c else '-' for c in cap))
    except Exception as ex: print(n,ex)
