
import sys
from PIL import Image
import numpy as np
D,A=sys.argv[1:3]
for n in (1,2):
    im=np.asarray(Image.open(f'{D}/gemini-img/image-{n}.png').convert('RGB')).astype(int)
    H,W=im.shape[:2]; k=W/320
    # how well a grid of k px fits: energy of vertical edges by phase
    g=np.abs(np.diff(im,axis=1)).sum(2).sum(0)
    out=[]
    for kk in (2.5,2.55,2.6,2.65,2.7,3,3.2,3.5,4,5.2):
        ph=((np.arange(len(g))+1)/kk)%1; z=(g*np.exp(2j*np.pi*ph)).sum()/g.sum(); out.append((kk,round(abs(z),3)))
    print(n,im.shape,out)
    ys=((np.arange(480)+.5)*k).astype(int); xs=((np.arange(320)+.5)*k).astype(int)
    s=im[np.clip(ys,0,H-1)][:,np.clip(xs,0,W-1)].astype('uint8')
    Image.fromarray(s).save(f'{A}/small-{n}.png')
    Image.fromarray(s).resize((960,1440),0).save(f'{A}/small-{n}-3x.png')
