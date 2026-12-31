
import sys,json
from PIL import Image
import numpy as np
A=sys.argv[1]
S={n:np.asarray(Image.open(f'{A}/small-{n}.png').convert('RGB')).astype(float) for n in (1,2)}
FLAT={'water':(78,165,197),'foam':(121,190,210),'sand':(231,210,150),'sandlit':(240,222,170),'grassA':(127,190,80),'grassB':(115,173,69),
 'shade':(82,140,72),'trail':(92,146,62),'dirt':(184,125,74),'dirtdot':(156,98,58),'navy':(35,36,54),'cream':(240,218,166)}
def near(c,*names,tol=26): return min(np.abs(np.array(FLAT[n])-c).max() for n in names)<=tol
# name: (img,x0,y0,x1,y1, background names, rects to keep (relative) or None)
CUT={
 'TREE':(2,71,82,113,129,('grassA','grassB','sand','dirt','water'),None),
 'OVEN':(2,140,174,165,208,(),[(0,4,25,34),(3,0,11,4)]),
 'STAND':(1,191,255,241,305,('grassA','grassB'),None),
 'PAD':(1,80,272,128,320,(),[(0,0,48,48)]),
 'DOCKV':(1,203,331,239,368,('grassA','grassB','sand','water','foam'),None),
 'RAFTH':(1,196,368,246,404,('water','foam'),None),
 'DOCKH':(2,208,107,241,133,('grassA','grassB','sand','water','foam'),None),
 'RAFTV':(2,241,104,272,133,('water','foam'),None),
 'REDF':(2,175,214,193,239,('grassA','grassB'),None),
 'BLUEF':(2,191,251,209,275,('grassA','grassB'),None),
 'APPLE':(1,174,221,187,236,('grassA','grassB'),None),
 'APPLE2':(2,114,125,125,140,(),[(0,0,11,15)]),
 'PIE':(2,176,190,194,205,(),[(0,0,18,15)]),
 'BLUEB':(1,116,194,138,223,('grassA','grassB'),None),
 'REDSIDE':(1,160,237,182,266,('grassA','grassB'),None),
}
raw={}
for n,(i,x0,y0,x1,y1,bg,rects) in CUT.items():
    c=S[i][y0:y1,x0:x1]; h,w=c.shape[:2]; keep=np.ones((h,w),bool)
    if rects is not None:
        keep[:]=False
        for a,b,e,f in rects: keep[b:f,a:e]=True
    else:
        isbg=np.array([[near(c[y,x],*bg,tol=20) for x in range(w)] for y in range(h)])
        st=[(y,x) for y in range(h) for x in range(w) if (y in(0,h-1) or x in(0,w-1)) and isbg[y,x]]; seen=set(st)
        while st:
            y,x=st.pop(); keep[y,x]=False
            for a,b in ((1,0),(-1,0),(0,1),(0,-1)):
                q=(y+a,x+b)
                if 0<=q[0]<h and 0<=q[1]<w and q not in seen and isbg[q]: seen.add(q); st.append(q)
        if n=='STAND':
            keep&=~isbg
    raw[n]=(c,keep)
# k-means for the sprite inks
px=np.concatenate([c[k] for c,k in raw.values()]); rng=np.random.default_rng(3)
K=42; cen=px[rng.choice(len(px),1)]
for _ in range(K-1):
    d=((px[:,None]-cen[None])**2).sum(2).min(1); cen=np.vstack([cen,px[d.argmax()]])
for _ in range(40):
    a=((px[:,None]-cen[None])**2).sum(2).argmin(1); cen=np.array([px[a==k].mean(0) if (a==k).any() else cen[k] for k in range(len(cen))])
inks=list(FLAT.values())+[tuple(int(round(v)) for v in c) for c in cen]
P=np.array(inks,float)
CH='.'+'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'
out={'flat':list(FLAT),'inks':[tuple(map(int,i)) for i in inks],'sprites':{}}
for n,(c,k) in raw.items():
    a=((c[:,:,None]-P[None,None])**2).sum(3).argmin(2)
    rows=[''.join(CH[a[y,x]+1] if k[y,x] else '.' for x in range(c.shape[1])) for y in range(c.shape[0])]
    while rows and set(rows[0])=={'.'}: rows.pop(0)
    while rows and set(rows[-1])=={'.'}: rows.pop()
    l=min(len(r)-len(r.lstrip('.')) for r in rows); e=max(len(r.rstrip('.')) for r in rows); rows=[r[l:e] for r in rows]
    out['sprites'][n]=rows
json.dump(out,open(f'{A}/cut.json','w'))
Z=6;W=1500;im=Image.new('RGB',(W,1300),(200,90,200));x=y=rh=0
for n,rows in out['sprites'].items():
    w,h=len(rows[0]),len(rows)
    if (x+w*Z)>W: x=0;y+=rh+10;rh=0
    for j,r in enumerate(rows):
        for i,ch in enumerate(r):
            if ch!='.': im.paste(tuple(inks[CH.index(ch)-1]),(x+i*Z,y+j*Z,x+i*Z+Z,y+j*Z+Z))
    x+=w*Z+12;rh=max(rh,h*Z)
im.crop((0,0,W,y+rh)).save(f'{A}/cut.png')
for i,c in enumerate(inks): print(CH[i+1],c,(list(FLAT)+['']*99)[i],end='  ')
for n in ('REDF','BLUEF','APPLE','APPLE2','PIE','BLUEB','REDSIDE'): print('\n'+n); print('\n'.join(out['sprites'][n]))
print({n:(len(r[0]),len(r)) for n,r in out['sprites'].items()})
