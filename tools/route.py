#!/usr/bin/env python3
"""Lays out the five islands and finds belts that solve each one, then writes game/src/plans.rs.

    python3 -I tools/route.py game/src/plans.rs

An island is what the game says it is in LEVELS below. The belts found here are the printed trails
of levels 1 and 2, and what the self-player builds on levels 3 to 5, where a person draws their own.
"""
import heapq, sys
COLS, ROWS = 20, 27
DIRS = [(0, -1), (1, 0), (0, 1), (-1, 0)]

def land(rows):
    out = [(1, 0)] * ROWS
    for (a, b), span in rows.items():
        for y in range(a, b + 1): out[y] = span
    return out

LEVELS = [
  # Half an island for each player, with the stand between them: an oven, a tree with a trail and one without.
  dict(fare=250, prices=250, goal=60, pie=50, shown=True, dock=(9, 18), stand=(8, 13, 3, 3), home=None, pines=[],
    land=land({(6, 6): (5, 14), (7, 7): (3, 16), (8, 16): (2, 17), (17, 17): (3, 16), (18, 18): (6, 13)}),
    # Every island has a tree or two that the plan leaves alone: something to carry once the belts run.
    sources=[('Apple', 4, 9), ('Apple', 7, 9), ('Apple', 14, 9), ('Apple', 11, 9)], machines=[('Oven', 4, 14), ('Oven', 14, 14)],
    build=['m0', 's0>m0', 'm0>stand', 'm1', 's2>m1', 'm1>stand']),
  dict(fare=350, prices=320, goal=55, pie=60, shown=True, dock=(9, 21), stand=(12, 15, 3, 3), home=None, pines=[],
    land=land({(4, 4): (6, 13), (5, 5): (4, 15), (6, 19): (3, 16), (20, 20): (4, 15), (21, 21): (6, 13)}),
    sources=[('Apple', 12, 8), ('Apple', 12, 12), ('Wheat', 5, 9), ('Apple', 8, 6), ('Apple', 10, 16)], machines=[('Oven', 6, 17), ('Mill', 6, 12)],
    build=['m0', 'm1', 's2>m1', 'm1>m0', 's0>m0', 's1>m0', 'm0>stand']),
  dict(fare=400, prices=350, goal=75, pie=80, shown=False, dock=(9, 22), stand=(12, 18, 3, 3), home=None, pines=[],
    land=land({(3, 3): (5, 14), (4, 4): (3, 16), (5, 20): (2, 17), (21, 21): (3, 16), (22, 22): (5, 14)}),
    sources=[('Apple', 4, 7), ('Apple', 9, 7), ('Apple', 14, 7), ('Wheat', 7, 20), ('Apple', 4, 19)],
    machines=[('Oven', 14, 14), ('Peeler', 10, 11), ('Mill', 10, 16), ('Oven', 5, 14)],
    build=['m0', 'm1', 'm2', 's1>m1', 'm1>m0', 's3>m2', 'm2>m0', 'm0>stand', 's2>m1', 's0>m1', 'm3', 'm1>m3', 'm2>m3', 'm3>stand']),
  dict(fare=500, prices=500, goal=120, pie=110, shown=False, dock=(9, 23), stand=(5, 18, 3, 3), home=None, pines=[(15, 6), (17, 6)],
    land=land({(2, 2): (4, 15), (3, 3): (2, 17), (4, 21): (1, 18), (22, 22): (2, 17), (23, 23): (4, 15)}),
    sources=[('Apple', 2, 7), ('Apple', 6, 5), ('Apple', 13, 5), ('Apple', 2, 20), ('Wheat', 13, 22), ('Apple', 3, 14)],
    machines=[('Oven', 12, 10), ('Peeler', 8, 9), ('Mill', 15, 17), ('Wood', 16, 8), ('Oven', 11, 14)],
    build=['m0', 'm1', 'm2', 'm3', 's1>m1', 'm1>m0', 's4>m2', 'm2>m0', 'm3>m0', 'm0>stand', 's0>m1', 's2>m1', 'm4', 'm1>m4', 'm2>m4', 'm3>m4', 'm4>stand']),
  dict(fare=0, prices=550, goal=0, pie=120, shown=False, dock=None, stand=(6, 17, 5, 4), home=(3, 2, 5, 4), pines=[(12, 14), (14, 14)],
    # The home is at the back. Before the shop lies its yard, down to the edge of the screen: no belts, but tables.
    tables=[(1, 23), (5, 23), (11, 23), (15, 23), (3, 26), (13, 26)],
    land=[(0, 19)] * ROWS,
    sources=[('Apple', 0, 2), ('Apple', 0, 7), ('Apple', 11, 7), ('Apple', 14, 4), ('Wheat', 17, 9), ('Apple', 18, 14)],
    machines=[('Oven', 11, 2), ('Peeler', 4, 9), ('Mill', 13, 10), ('Wood', 13, 16), ('Packer', 17, 18), ('Oven', 8, 10), ('Oven', 4, 14)],
    build=['m0', 'm1', 'm2', 'm3', 's1>m1', 'm1>m0', 's4>m2', 'm2>m0', 'm3>m0', 'm0>stand', 's0>m1', 'shop',
           'm5', 'm1>m5', 'm2>m5', 'm3>m5', 'm5>stand', 'm6', 'm1>m6', 'm2>m6', 'm3>m6', 'm4', 'm6>m4', 'm4>stand', 's2>m1', 's3>m1', 'home']),
]

class Isle:
    def __init__(s, L):
        s.L, s.block, s.belt, s.through, s.starts, s.bends = L, set(), {}, {}, set(), set()
        for x, y in L['pines']: s.block.add((x, y))
        for item, x, y in L['sources']:
            up = 1 if item == 'Apple' else 2
            s.block |= {(x + i, y - j) for i in (0, 1) for j in range(up + 1)}
        for r in [L['stand'], L['home']]:
            if r: s.block |= {(r[0] + i, r[1] + j) for i in range(r[2]) for j in range(r[3])}
        if L['home']: s.block |= {(x, y) for x in range(COLS) for y in range(L['stand'][1] + L['stand'][3], ROWS)}
        if L['dock']: s.block |= {(L['dock'][0] + i, L['dock'][1] + j) for i in (0, 1) for j in (0, 1)}
        s.centre = {}
        for k, (_, x, y) in enumerate(L['machines']):
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    if abs(i) + abs(j) != 1: s.block.add((x + i, y + j))
            s.centre[(x, y)] = k
        # A tree or a field loads every belt beside it, so other lines keep away.
        s.near = {}
        for item, x, y in L['sources']:
            for i in (0, 1):
                for d in DIRS: s.near[(x + i + d[0], y + d[1])] = item
        # The planned belts lie on the four stones beside a machine, and only its own lines use them.
        s.side = {(x + d[0], y + d[1]): k for k, (_, x, y) in enumerate(L['machines']) for d in DIRS}
    def is_land(s, x, y): return 0 <= y < ROWS and s.L['land'][y][0] <= x <= s.L['land'][y][1]
    def ok(s, c): return s.is_land(*c) and c not in s.block
    def ends(s, name):
        """Cells a thing hands over to, as (cell, dir it is entered with)."""
        n = int(name[1:])
        if name[0] == 'm':
            _, x, y = s.L['machines'][n]
            return [((x + d[0], y + d[1]), i) for i, d in enumerate(DIRS)]
        _, x, y = s.L['sources'][n]
        return [((x + i + d[0], y + d[1]), k) for i in (0, 1) for k, d in enumerate(DIRS) if (x + i + d[0], y + d[1]) not in s.block]
    def goal(s, name, c):
        if name == 'stand':
            r = s.L['stand']; return r[0] <= c[0] < r[0] + r[2] and r[1] <= c[1] < r[1] + r[3]
        return s.centre.get(c) == int(name[1:])
    def route(s, a, b, kind):
        q, seen, n = [], {}, 0
        for c, d in s.ends(a):
            if s.ok(c) and c not in s.belt:
                heapq.heappush(q, (1, n, c, d, None)); n += 1
        while q:
            cost, _, c, into, path = heapq.heappop(q)
            if (c, into) in seen: continue
            seen[(c, into)] = 1
            crossing = c in s.belt
            for o in range(4):
                if o == (into + 2) % 4 or (crossing and o != into): continue
                # The first tile on a pad has to lead away from the machine, or nothing comes out on it.
                if path is None and a[0] == 'm' and o != into: continue
                t = (c[0] + DIRS[o][0], c[1] + DIRS[o][1])
                step = (path, c, o)
                if not crossing:
                    # Those are four, so a line joins one that goes there already.
                    joined = b[0] == 'm' and any(v[1:] == (kind, b) for v in s.belt.values())
                    if s.goal(b, t) and not joined and not (b[0] == 'm' and s.side.get(c) != int(b[1:])): return s.done(step, kind, b)
                    m = s.belt.get(t)
                    if m and m[1:] == (kind, b) and m[0] != (o + 2) % 4 and t not in s.through.get('bridge', set()) and t not in s.starts:
                        return s.done(step, kind, b)
                if not s.ok(t) or s.near.get(t, kind) != kind: continue
                if t in s.side and s.side[t] != (int(b[1:]) if b[0] == 'm' else -1): continue
                if t in s.belt:
                    f = s.belt[t]
                    # Only a straight tile can be crossed, and not where another line joins it.
                    if (f[0] + o) % 2 == 0 or t in s.bends or t in s.through.get('bridge', set()) or t in s.side: continue
                    extra = 6
                else: extra = 1 + (0.2 if o != into else 0)
                heapq.heappush(q, (cost + extra, n, t, o, step)); n += 1
        raise LookupError(f'no way from {a} to {b}\n' + s.picture())
    def done(s, step, kind, b):
        cells = []
        while step: cells.append((step[1], step[2])); step = step[0]
        cells.reverse()
        for i, (c, o) in enumerate(cells):
            if c in s.belt: s.through.setdefault('bridge', set()).add(c); continue
            s.belt[c] = (o, kind, b)
            if i == 0 or cells[i - 1][1] != o: s.bends.add(c)
        if cells[0][0] in s.side: s.starts.add(cells[0][0])
        c, o = cells[-1]; s.bends.add((c[0] + DIRS[o][0], c[1] + DIRS[o][1]))
        return cells
    def picture(s):
        rows = []
        for y in range(ROWS):
            r = ''
            for x in range(COLS):
                c = (x, y)
                ch = '~' if not s.is_land(x, y) else '#' if c in s.block else '.'
                if c in s.centre: ch = s.L['machines'][s.centre[c]][0][0]
                if c in s.belt: ch = '+' if c in s.through.get('bridge', set()) else '^>v<'[s.belt[c][0]]
                for item, sx, sy in s.L['sources']:
                    if y == sy and x in (sx, sx + 1): ch = item[0].lower()
                r += ch
            rows.append(r)
        return '\n'.join(rows)

OUT = {'Oven': 'Pie', 'Mill': 'Flour', 'Peeler': 'Peeled', 'Wood': 'Log', 'Packer': 'Box'}
if __name__ != '__main__': LEVELS_TO_WRITE = []
else: LEVELS_TO_WRITE = LEVELS
rust = ['//! Made by tools/route.py: change the islands there, not here.', '',
        'use crate::island::{Island, Machine, Make::*, Rect, Source, Step, Trail};', 'use crate::Item::*;', '',
        f'pub static ISLANDS: [Island; {len(LEVELS)}] = [']
for n, L in enumerate(LEVELS_TO_WRITE):
    s = Isle(L)
    trails, steps = [], []
    for b in L['build']:
        if b in ('shop', 'home'): steps.append(f"Step::{b.title()}"); continue
        if '>' not in b: steps.append(f'Step::Machine({b[1:]})'); continue
        a, to = b.split('>')
        kind = L['sources'][int(a[1:])][0] if a[0] == 's' else OUT[L['machines'][int(a[1:])][0]]
        cells = s.route(a, to, kind)
        steps.append(f'Step::Trail({len(trails)})')
        trails.append(f"            Trail {{ x: {cells[0][0][0]}, y: {cells[0][0][1]}, ways: b\"{''.join('URDL'[o] for _, o in cells)}\" }},")
    print(f"level {n + 1}: {len(s.belt)} belts, {len(s.through.get('bridge', ()))} bridges, {len(L['machines'])} machines\n{s.picture()}\n")
    rect = lambda r: f'Rect {{ x: {r[0]}, y: {r[1]}, w: {r[2]}, h: {r[3]} }}'
    opt = lambda v: f'Some({v})' if v else 'None'
    rust += ['    Island {', f"        fare: {L['fare']}, prices: {L['prices']}, goal: {L['goal']}, pie: {L['pie']}, shown: {str(L['shown']).lower()},",
             f"        land: [{', '.join(str(p) for p in L['land'])}],",
             '        sources: &[' + ', '.join(f'Source {{ item: {i}, x: {x}, y: {y} }}' for i, x, y in L['sources']) + '],',
             '        machines: &[' + ', '.join(f'Machine {{ make: {k}, x: {x}, y: {y} }}' for k, x, y in L['machines']) + '],',
             f"        pines: &{L['pines']},", f"        stand: {rect(L['stand'])},", f"        home: {opt(rect(L['home']) if L['home'] else None)},",
             f"        dock: {opt(L['dock'])}, tables: &{L.get('tables', [])},", '        trails: &['] + trails + ['        ],', '        build: &[' + ', '.join(steps) + '],', '    },']
rust.append('];')
if __name__ == '__main__' and len(sys.argv) > 1: open(sys.argv[1], 'w').write('\n'.join(rust) + '\n')
