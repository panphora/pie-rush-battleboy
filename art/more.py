"""Cuts the machines, goods, shop, home and last picture out of their three pictures.

    python3 -I art/more.py art

Writes art/more.json (30 more inks and the sprites) and game/src/ending.bin (the last picture, a byte a
pixel, with the inks after those). art/gen.py puts the rest into art.rs.
"""
import json, sys
from collections import Counter
from PIL import Image
import numpy as np
A = sys.argv[1]
CH = '.ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789' + "!#$%&'()*+,-/:;<=>?@[]^_`{|}~"
OLD = 62
def small(name):
    im = np.asarray(Image.open(f'{A}/gemini-img/{name}.png').convert('RGB')).astype(float)
    k = im.shape[1] / 320
    ys, xs = ((np.arange(480) + .5) * k).astype(int), ((np.arange(320) + .5) * k).astype(int)
    return im[ys][:, xs]
def blobs(im, least=40):
    """Everything that does not belong to the grass around it, as (box, mask), top to bottom."""
    green = (im[:, :, 1] > im[:, :, 0] * 1.12) & (im[:, :, 1] > im[:, :, 2] * 1.3)
    h, w = green.shape
    out = np.zeros((h, w), bool); todo = [(0, 0)]; out[0, 0] = True
    while todo:
        y, x = todo.pop()
        for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            q = (y + a, x + b)
            if 0 <= q[0] < h and 0 <= q[1] < w and not out[q] and green[q]: out[q] = True; todo.append(q)
    left, found = ~out, []
    for y in range(h):
        for x in range(w):
            if not left[y, x]: continue
            todo, cells = [(y, x)], []; left[y, x] = False
            while todo:
                c = todo.pop(); cells.append(c)
                for a in (-1, 0, 1):
                    for b in (-1, 0, 1):
                        q = (c[0] + a, c[1] + b)
                        if 0 <= q[0] < h and 0 <= q[1] < w and left[q]: left[q] = False; todo.append(q)
            if len(cells) >= least:
                ys, xs = zip(*cells); m = np.zeros((h, w), bool); m[list(ys), list(xs)] = True
                box = (min(xs), min(ys), max(xs) + 1, max(ys) + 1); found.append((box, m))
    return found
def cut(im, box, mask): x0, y0, x1, y1 = box; return im[y0:y1, x0:x1], mask[y0:y1, x0:x1]
def shrink(c, k, w):
    h = round(c.shape[0] * w / c.shape[1])
    a = np.dstack([c * k[:, :, None], k * 255.]).astype('uint8')
    a = np.asarray(Image.fromarray(a, 'RGBA').resize((w, h), Image.BOX)).astype(float)
    m = a[:, :, 3] > 127
    return np.where(m[:, :, None], a[:, :, :3], 0), m
def lift(c, k):
    """Takes the stone slab away from under a machine: grey, reached from the slab's own edge."""
    h, w = k.shape
    grey = (c.max(2) - c.min(2) < 26) & (c.max(2) > 96) & (c.max(2) < 196)
    k = k.copy(); todo = [(y, x) for y in range(h) for x in range(w) if y > h - 47 and (x < 2 or x > w - 3 or y > h - 3)]; seen = set(todo)
    while todo:
        y, x = todo.pop(); k[y, x] = False
        for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            q = (y + a, x + b)
            if 0 <= q[0] < h and 0 <= q[1] < w and q not in seen and grey[q]: seen.add(q); todo.append(q)
    # The joints of the slab are darker lines, one pixel wide: drop what is left standing alone.
    for _ in range(3):
        n = sum(np.roll(np.roll(k, a, 0), b, 1) for a in (-1, 0, 1) for b in (-1, 0, 1)) - 1
        k &= ~((n < 4) & (c.max(2) - c.min(2) < 30))
    return k
def means(px, n, fixed):
    """n more colours for what the fixed ones do not show well."""
    cen = np.array(fixed, float)
    near = lambda: np.concatenate([((p[:, None] - cen[None]) ** 2).sum(2) for p in np.array_split(px, 1 + len(px) // 20000)])
    for _ in range(n): cen = np.vstack([cen, px[near().min(1).argmax()]])
    for _ in range(15):
        a = near().argmin(1)
        for k in range(len(fixed), len(cen)):
            if (a == k).any(): cen[k] = px[a == k].mean(0)
    return [tuple(int(round(v)) for v in c) for c in cen[len(fixed):]], near().argmin(1)
if __name__ == '__main__':
    sheets = {n: small(n) for n in ('machines', 'buildings', 'ending')}
    M, B = blobs(sheets['machines']), blobs(sheets['buildings'])
    at = lambda L, x, y: next(b for b in L if b[0][0] <= x < b[0][2] and b[0][1] <= y < b[0][3])
    raw = {}
    for n, x, y in (('MILL', 56, 140), ('PEELER', 125, 140), ('WOOD', 194, 140), ('TABLE', 264, 140)):
        c, k = cut(sheets['machines'], *at(M, x, y)); m = lift(c, k)
        # Grey parts that the slab took with it: the tower of the mill, the crank of the peeler.
        if n == 'MILL': m[18:52, 4:31] |= k[18:52, 4:31]; m[52:55, 7:28] = True
        if n == 'PEELER': m[20:31, 7:15] |= np.abs(c[20:31, 7:15] - np.array([168, 160, 152])).max(2) > 34
        raw[n] = (c, m)
    raw['SLAB'] = (sheets['machines'][240:288, 240:288], np.ones((48, 48), bool))
    for n, x, w in (('PEELED', 85, 10), ('WHEAT', 123, 13), ('FLOUR', 160, 11), ('LOG', 197, 13)): raw[n] = shrink(*cut(sheets['machines'], *at(M, x, 365)), w)
    c, k = cut(sheets['machines'], *at(M, 56, 262)); join = lambda a: (lambda b: np.vstack([b[:26], b[-16:]]))(np.hstack([a[:, :17], a[:, -15:]])); raw['FIELD'] = (join(c), join(k))
    c = sheets['machines'][222:285, 105:146]
    g = (c[:, :, 1] > c[:, :, 0] * 1.12) & (c[:, :, 1] > 125); k = ~g; k[-6:] &= c[-6:, :, 0] > c[-6:, :, 1] * .9
    raw['PINE'] = shrink(c, k, 30)
    for n, x, y in (('SHOP_OLD', 80, 150), ('SHOP', 230, 150), ('HOME_OLD', 80, 340), ('HOME', 230, 340)): raw[n] = shrink(*cut(sheets['buildings'], *at(B, x, y)), 80)
    old = [tuple(c) for c in json.load(open(f'{A}/inks.json'))]
    assert len(old) == OLD
    inks, near = means(np.concatenate([c[k] for c, k in raw.values()]), len(CH) - 1 - OLD, old)
    out, i = {}, 0
    for n, (c, k) in raw.items():
        g = np.full(k.shape, -1); g[k] = near[i:i + k.sum()]; i += k.sum()
        rows = [''.join(CH[v + 1] for v in r) for r in g]
        while set(rows[0]) == {'.'}: rows.pop(0)
        while set(rows[-1]) == {'.'}: rows.pop()
        l, e = min(len(r) - len(r.lstrip('.')) for r in rows), max(len(r.rstrip('.')) for r in rows)
        out[n] = [r[l:e] for r in rows]
    # The last picture: the farm in the evening, without the empty sky above and grass below it.
    top, bottom = 136, 364
    end = sheets['ending'][top:bottom]
    late, near = means(end.reshape(-1, 3), 56, old + inks)
    open(f'{A}/../game/src/ending.bin', 'wb').write(near.astype('uint8').tobytes())
    sky, field = (int(np.bincount(near.reshape(-1, 320)[y]).argmax()) for y in (0, -1))
    json.dump({'inks': inks, 'late': late, 'sprites': out, 'sky': sky, 'field': field, 'top': top}, open(f'{A}/more.json', 'w'))
    print({n: (len(r[0]), len(r)) for n, r in out.items()}, len(old + inks + late), sky, field)
    if len(sys.argv) > 2:
        P = np.array(old + inks + late); Z = 5; im = Image.new('RGB', (1500, 1500), (127, 190, 80)); x = y = rh = 0
        for n, rows in out.items():
            w, h = len(rows[0]) * Z, len(rows) * Z
            if x + w > 1500: x, y, rh = 0, y + rh + 10, 0
            for j, r in enumerate(rows):
                for i, ch in enumerate(r):
                    if ch != '.': im.paste(tuple(map(int, P[CH.index(ch) - 1])), (x + i * Z, y + j * Z, x + i * Z + Z, y + j * Z + Z))
            x += w + 10; rh = max(rh, h)
        im.crop((0, 0, 1500, y + rh)).save(sys.argv[2] + '/more.png')
        Image.fromarray(P[near.reshape(-1, 320)].astype('uint8')).resize((960, (bottom - top) * 3), 0).save(sys.argv[2] + '/end.png')
