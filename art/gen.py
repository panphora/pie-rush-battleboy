
import sys,json
from PIL import Image
A,OUT=sys.argv[1:3]
d=json.load(open(f'{A}/cut.json')); CH='.'+'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789'
inks=[tuple(i) for i in d['inks']]; S=d['sprites']
extra={'2':(75,86,107),'3':(54,63,82),'4':(143,150,163),'5':(252,190,66),'6':(222,72,76),'7':(66,120,214),'8':(150,40,52),'9':(38,74,150)}
inks=inks[:54]
base=len(inks)
for k,v in extra.items(): 
    i=CH.index(k)-1
    while len(inks)<=i: inks.append((20,20,28))
    inks[i]=v
json.dump(inks,open(f'{A}/inks.json','w'))
if '--inks' in sys.argv: sys.exit()
GREEN=set('EFGHQpgsZuq'); WATER=set('ABahkNmxPC')|GREEN
def shed(rows,drop):
    g=[list(r) for r in rows]; h,w=len(g),len(g[0]); st=[(y,x) for y in range(h) for x in range(w) if (y in(0,h-1) or x in(0,w-1))]; seen=set(st)
    while st:
        y,x=st.pop()
        if g[y][x]!='.' and g[y][x] not in drop: continue
        g[y][x]='.'
        for a,b in((1,0),(-1,0),(0,1),(0,-1)):
            q=(y+a,x+b)
            if 0<=q[0]<h and 0<=q[1]<w and q not in seen: seen.add(q); st.append(q)
    return trim([''.join(r) for r in g])
def trim(rows):
    while set(rows[0])<={'.'}: rows=rows[1:]
    while set(rows[-1])<={'.'}: rows=rows[:-1]
    l=min(len(r)-len(r.lstrip('.')) for r in rows); e=max(len(r.rstrip('.')) for r in rows); return [r[l:e] for r in rows]
o={}
t=S['TREE'][:44]; t=[r[:41] for r in t]; 
# the grass shadow is drawn by the game: keep the canopy, and in the last rows only the trunk
tr=[]
for y,r in enumerate(t):
    if y<36: tr.append(r)
    else: tr.append(''.join(c if c in 'MlwoJUK1fYtTry' else '.' for c in r))
o['TREE']=trim(tr)
o['OVEN']=S['OVEN']
st=shed(S['STAND'],GREEN); st=[''.join('.' if c in GREEN-set('q') else c for c in r) for r in st]; o['STAND']=st
o['PAD']=[''.join('V' if c in 'Nm' else c for c in r) for r in S['PAD']]
for n,m in(('DOCKV','DOCK'),('RAFTH','RAFT')): o[m]=shed(S[n],WATER|set('LjDqm') if m=='DOCK' else WATER-set('C'))
P=S['PIE']; pr=[]
for y,r in enumerate(P): pr.append(''.join(c if ((x-8.5)/7.4)**2+((y-8)/5.6)**2<=1 else '.' for x,c in enumerate(r)))
o['PIE']=trim(pr)
o['APPLE']=[
'......uEu..','.....luE...','..111lu11..','.1zR1l1Rz1.','1RccRRRRRe1','1zcRRRRRRe1','1RRRRRRRRe1','1RRRRRRRee1','1eRRRRRRee1','.1eRRRRee1.','..1eeeee1..','...11111...']
o['COIN']=['..JJJ..','.J555J.','J5DD55J','J5D555J','J55555J','.J555J.','..JJJ..']
o['ARROW']=['..KKKKK..','..K555K..','..K555K..','KKK555KKK','K5555555K','.K55555K.','..K555K..','...K5K...','....K....']
F=['....hhhhhh....','...hhhhhhhh...','..hhhhhhHHhh..','..hhhhhHHHHh..','..hHSSSHSHHh..','..HHsssSSsHH..','..HssssssskH..','.ksesssssesk..','.ksesssssesk..','..ssssssssss..','..Ssssssssss..','...SsssssSS...','..RrRrrrrRrR..','.SrrrrrrrrrrS.','.kSrrrrrrrrSk.','.kkRrrrrrrRkk.','..kRRRRRRRRk..']
B=['....hhhhhh....','...hhhhhhhh...','..hhhhhhhhhh..','..hhhhhhhhhh..','..hhhhhhhhhh..','..hhhhhhhhhh..','..HhhhhhhhhH..','..HHhhhhhhHH..','..HHHHHHHHHH..','..sHHHHHHHHs..','..SsHHHHHHsS..','....SssssS....','..RrrRRRRrrR..','.SrrrrrrrrrrS.','.kSrrrrrrrrSk.','.kkRrrrrrrRkk.','..kRRRRRRRRk..']
D=['...hhhhhhh....','..hhhhhhhhh...','..hhhhhhhhhh..','..hhhhhHHHHh..','..hhhHHssssh..','..hhHsssssss..','..hHHsssesss..','..hHHsssesss..','..HHssssssss..','..HHsssssss...','...HSsssss....','....rrrrr.....','...rrrrrrr....','...rrrRkkr....','...rrrRkkr....','...RrrrRrr....','...RRRRRRR....']
legF=[['...ppppppPp...','...ppp..ppp...','...ff....ff...'],['...ppppppPp...','...ppp..fff...','...ff.........'],['...ppppppPp...','...fff..ppp...','.........ff...']]
legD=[['...pppppPp....','....pp.pp.....','....ff.ff.....'],['...pppppPp....','...pp...pp....','..ff.....ff...'],['...pppppPp....','.....ppp......','.....fff......']]
hold=lambda rows:[r if i not in(13,14) else '...rrrRkkkkk..' for i,r in enumerate(rows)]
P3=lambda body,legs:[body+l for l in legs]
more=json.load(open(f'{A}/more.json')); CH=CH[:1+len(inks)]+"!#$%&'()*+,-/:;<=>?@[]^_`{|}~"; inks+=[tuple(c) for c in more['inks']]; late=[tuple(c) for c in more['late']]
for n,r in more['sprites'].items(): o[n]=r
def outlined(rows):
    w=len(rows[0])+2; g=['.'*w]+['.'+r+'.' for r in rows]+['.'*w]
    dark=lambda x,y: any(0<=y+b<len(g) and 0<=x+a<w and g[y+b][x+a]!='.' for a,b in((1,0),(-1,0),(0,1),(0,-1)))
    return [''.join(c if c!='.' or not dark(x,y) else 'l' for x,c in enumerate(r)) for y,r in enumerate(g)]
for n in ('PEELED','WHEAT','FLOUR','LOG'): o[n]=outlined(o[n])
o['BOX']=['.llllllllllll.','lLLLLLRRLLLLLl','lLLLLLRRLLLLLl','lRRRRRRRRRRRRl','lLLLLLRRLLLLLl','lLLLLLRRLLLLLl','lLLLLLRRLLLLLl','llllllllllllll','ljjjjjeejjjjjl','ljjjjjeejjjjjl','.llllllllllll.']
del o['PAD']
players={'FRONT':P3(F,legF),'BACK':P3(B,legF),'SIDE':P3(D,legD),'SIDE_HOLD':P3(hold(D),legD)}
for n,fr in players.items():
    for f in fr:
        for r in f: assert len(r)==14,(n,r,len(r))
role={'h':('M','f'),'H':('w','K'),'s':('S','S'),'S':('v','v'),'k':('b','b'),'e':('U','U'),'r':('6','7'),'R':('8','9'),'p':('K','w'),'P':('T','o'),'f':('U','U')}
def rs(n,rows): 
    w=len(rows[0]); assert all(len(r)==w for r in rows),(n,[len(r) for r in rows])
    return f'pub static {n}: Art = &[\n'+''.join(f'    b"{r}",\n' for r in rows)+'];\n'
s='''//! The pictures, one character a pixel: a letter is a colour of `INKS`, a dot lets the ground through.
//! Most come from the picked design picture, which was drawn on this screen's own pixel grid.

pub type Art = &'static [&'static [u8]];

const fn rgb(r: u16, g: u16, b: u16) -> u16 {
    (r >> 3) << 11 | (g >> 2) << 5 | b >> 3
}

/// The letters in palette order; a colour's place here is its index in a frame.
pub const LETTERS: &[u8] = b"%s";
pub static PALETTE: [u16; %d] = [
%s];

/// The last picture, a palette index a pixel, 320 to a row; the plain sky above it and the grass below.
pub static ENDING: &[u8] = include_bytes!("ending.bin");
pub const ENDING_TOP: i32 = %d;
pub const ENDING_SKY: u8 = %d;
pub const ENDING_FIELD: u8 = %d;

/// The palette index of a letter.
pub const fn ink(ch: u8) -> u8 {
    INKS[(ch & 127) as usize]
}
pub const CLEAR: u8 = 255;
const INKS: [u8; 128] = {
    let mut t = [CLEAR; 128];
    let mut i = 0;
    while i < LETTERS.len() {
        t[LETTERS[i] as usize] = i as u8;
        i += 1;
    }
    t
};

/// A player's letters stand for parts of the body; these are their colours for each seat.
pub const fn dress(ch: u8, seat: usize) -> u8 {
    let pair: [u8; 2] = match ch {
%s        _ => return CLEAR,
    };
    ink(pair[seat])
}

''' % (CH[1:1+len(inks)],len(inks)+len(late),''.join(f'    rgb({a}, {b}, {c}), // {CH[i+1]}\n' for i,(a,b,c) in enumerate(inks))+''.join(f'    rgb({a}, {b}, {c}),\n' for a,b,c in late),more['top'],more['sky'],more['field'],''.join(f"        b'{k}' => [b'{a}', b'{b}'],\n" for k,(a,b) in role.items()))
for n,r in o.items(): s+=rs(n,r)+'\n'
for n,fr in players.items():
    s+=f'pub static {n}: [Art; 3] = [\n'+''.join('    &[\n'+''.join(f'        b"{r}",\n' for r in f)+'    ],\n' for f in fr)+'];\n\n'
open(OUT,'w').write(s.rstrip()+'\n')
Z=8;im=Image.new('RGB',(1560,1000),(115,173,69));x=y=rh=0
def put(rows,m=lambda c:c):
    global x,y,rh
    w=len(rows[0])*Z
    if x+w>1560: x=0;y+=rh+8;rh=0
    for j,r in enumerate(rows):
        for i,c in enumerate(r):
            if c!='.': im.paste(inks[CH.index(m(c))-1],(x+i*Z,y+j*Z,x+i*Z+Z,y+j*Z+Z))
    x+=w+10; rh=max(rh,len(rows)*Z)
for n,r in o.items(): put(r)
for n,fr in players.items():
    for q in (0,1):
        for f in fr[:3 if q==0 else 1]: put(f,lambda c:role[c][q])
im.crop((0,0,1560,min(1000,y+rh+8))).save(f'{A}/gen.png')
print({n:(len(r[0]),len(r)) for n,r in o.items()},len(inks))
