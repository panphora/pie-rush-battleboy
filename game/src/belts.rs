//! Belts: where they can be laid, how a line follows the player who lays it, and how things ride.
//!
//! A belt tile has one way out. Another line may cross it on a bridge. Lines that lead into a
//! tile join there and take turns; a line that starts beside a tile and leads straight away from
//! it is a branch, and gets every other thing. A machine takes in what runs into its stone pad from
//! any side, and hands out to every line that starts beside the pad.

use crate::island::{back, next, way, COLS, NOWHERE, ROWS};
use crate::{Game, Ground, Item, CARRY, COUNTER};

/// On the first island; `Island::prices` raises these with every machine's.
pub const BELT_PRICE: u32 = 10;
pub const BRIDGE_PRICE: u32 = 30;
/// Belt units: 256 to a tile, so 16 to a pixel.
pub const TILE: i16 = 256;
const SPEED: i16 = 11;
const GAP: i16 = 176;
/// Where things rest at an open end.
const REST: i16 = 176;
/// Ticks before something a machine will never take, or cannot take now, falls off.
const PATIENCE: u8 = 120;
/// Tiles that one search along the belts looks at, so that lines in a loop cost no more than others.
const STEPS: u8 = 240;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rider {
    pub item: Item,
    /// How far over the tile, in belt units.
    pub at: i16,
    /// The way it came in.
    pub from: u8,
    /// The way it leaves, once it is past the middle.
    out: u8,
    beat: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Belt {
    pub dir: u8,
    /// The way of the bridge over it, or `NOWHERE`.
    pub over: u8,
    /// What rides below and what rides on the bridge, the furthest along first.
    pub lanes: [[Option<Rider>; 2]; 2],
    last: u8,
    turn: u8,
    wait: [u8; 2],
    /// Laid as the start of a line: what joins it later does not change that.
    first: bool,
}

impl Belt {
    fn new(dir: u8, first: bool) -> Self {
        Belt { dir, over: NOWHERE, lanes: [[None; 2]; 2], last: 0, turn: 0, wait: [0; 2], first }
    }
    fn hindmost(&self, lane: usize) -> Option<i16> {
        self.lanes[lane].iter().flatten().last().map(|r| r.at)
    }
    fn push(&mut self, lane: usize, r: Rider) {
        let free = self.lanes[lane].iter().position(|r| r.is_none()).unwrap_or(1);
        self.lanes[lane][free] = Some(r);
    }
    fn drop_out(&mut self, lane: usize, k: usize) {
        if k == 0 {
            self.lanes[lane][0] = self.lanes[lane][1];
        }
        self.lanes[lane][1] = None;
    }
}

/// The hand that lays a line: what it has to know from one tile to the next while A is held.
#[derive(Clone, Copy)]
pub struct Hand {
    last: Option<(i32, i32)>,
    /// The belt on that tile still turns with the player.
    open: bool,
    /// Belts just walked onto from the side, and the way: going straight on makes a bridge of them.
    cross: (u8, u8),
}

impl Hand {
    pub const NEW: Hand = Hand { last: None, open: false, cross: (0, NOWHERE) };
}

pub type Belts = [[Option<Belt>; COLS]; ROWS];

impl Game {
    pub fn belt(&self, (x, y): (i32, i32)) -> Option<&Belt> {
        if x < 0 || y < 0 || x >= COLS as i32 || y >= ROWS as i32 {
            return None;
        }
        self.belts[y as usize][x as usize].as_ref()
    }

    fn belt_mut(&mut self, (x, y): (i32, i32)) -> Option<&mut Belt> {
        if x < 0 || y < 0 || x >= COLS as i32 || y >= ROWS as i32 {
            return None;
        }
        self.belts[y as usize][x as usize].as_mut()
    }

    /// The way a printed trail leaves a tile.
    pub fn printed(&self, at: (i32, i32)) -> Option<u8> {
        let isle = self.island();
        if !isle.shown {
            return None;
        }
        isle.trails.iter().find_map(|t| (0..t.ways.len()).find(|&n| t.tile(n) == at).map(|n| way(t.ways[n])))
    }

    /// Whether a new belt may lie on a tile.
    pub fn can_lay(&self, at: (i32, i32)) -> bool {
        let isle = self.island();
        if self.belt(at).is_some() || !matches!(self.at(at.0, at.1), Ground::Grass | Ground::Sand) || isle.patch(at).is_some() || isle.yard(at.1) {
            return false;
        }
        // On a pad only the four tiles beside the machine take belts, once it stands there.
        let clear = isle.pad(at).is_none_or(|k| {
            let m = &isle.machines[k];
            self.works[k].built && (m.x - at.0).abs() + (m.y - at.1).abs() == 1
        });
        clear && (!isle.shown || self.printed(at).is_some())
    }

    /// Whether a belt tile leads into this one.
    fn fed(&self, at: (i32, i32)) -> bool {
        (0..4).any(|w| self.belt(next(at, back(w))).is_some_and(|b| b.dir == w || b.over == w))
    }

    /// The machine that takes in what leaves a tile this way: the one whose bare stone lies there.
    fn intake(&self, at: (i32, i32), w: u8) -> Option<usize> {
        let (isle, to) = (self.island(), next(at, w));
        let k = isle.pad(to).filter(|&k| self.works[k].built && self.belt(to).is_none())?;
        // A belt on the stone has to lead to the machine itself, not along its side.
        (isle.machine_at(to).is_some() || isle.pad(at) != Some(k)).then_some(k)
    }

    /// Whether a line starts beside the stone, seen from there, so that it carries off what is made.
    pub fn starts_at(&self, stone: (i32, i32), side: u8) -> bool {
        let at = next(stone, side);
        self.belt(at).is_some_and(|b| b.dir != back(side) && b.over == NOWHERE && (b.first || !self.fed(at)))
    }

    /// Whether a line ends here for good: in a machine, or at the stand.
    fn arrives(&self, at: (i32, i32), w: u8) -> bool {
        self.intake(at, w).is_some() || self.island().stand.has(next(at, w))
    }

    fn leads_on(&self, at: (i32, i32), w: u8) -> bool {
        let to = next(at, w);
        self.belt(to).is_some_and(|b| b.dir != back(w) && (b.over == NOWHERE || b.dir == w || b.over == w))
            || self.arrives(at, w)
    }

    /// Whether the belt under the hand turns this way. One that arrives does not turn to where no
    /// belt can follow, as when the player walks around the machine it leads to.
    fn turns(&self, at: (i32, i32), w: u8) -> bool {
        let arrived = self.belt(at).is_some_and(|b| self.arrives(at, b.dir));
        !arrived || self.arrives(at, w) || self.can_lay(next(at, w)) || self.belt(next(at, w)).is_some()
    }

    /// Turns the belts before a tile into bridges.
    fn bridge(&mut self, beyond: (i32, i32), count: u8, e: u8) {
        let mut under = beyond;
        for _ in 0..count {
            under = next(under, back(e));
            if let Some(b) = self.belt_mut(under) {
                b.over = e;
            }
        }
    }

    /// One tick of holding A on an island without printed trails: the belt runs the way the
    /// player walks. Only the tile laid last still turns, so a finished line cannot be spoiled.
    pub(crate) fn lay(&mut self, seat: usize, heading: bool) {
        let c = self.players[seat].tile();
        let w = self.players[seat].dir as u8;
        let mut hand = self.players[seat].lay;
        match hand.last {
            Some(last) if last == c => {}
            Some(last) if (0..4).any(|e| next(last, e) == c) => {
                let e = (0..4).find(|&e| next(last, e) == c).unwrap_or(0);
                let comes_back = self.belt(c).is_some_and(|b| b.dir == back(e));
                if hand.open && !comes_back && self.turns(last, e) {
                    if let Some(b) = self.belt_mut(last) {
                        b.dir = e;
                    }
                }
                let side_on = self.crosses(last, c, e, hand);
                // Turning along the last belt walked onto joins it, by a bridge over those before it.
                let (n, d) = hand.cross;
                let price = self.island().bridge_price() * n.saturating_sub(1) as u32;
                if n > 1 && e != d && self.money >= price && self.belt(last).is_some_and(|b| b.dir == e) {
                    self.money -= price;
                    self.bridge(last, n - 1, d);
                }
                hand.cross = match hand.cross {
                    (n, d) if side_on => (if d == e { n + 1 } else { 1 }, e),
                    // The far side is right behind the belt that was crossed, and not further on.
                    (n, d) if d == e && n > 0 && self.belt(last).is_some_and(|b| b.dir % 2 != e % 2) && self.belt(c).is_none_or(|b| b.dir == e) => (n, d),
                    _ => (0, NOWHERE),
                };
                hand.open = !comes_back && !side_on && self.belt(c).is_some_and(|b| b.over == NOWHERE && !self.leads_on(c, b.dir));
                hand.last = Some(c);
            }
            _ => {
                hand = Hand { last: Some(c), open: self.belt(c).is_some_and(|b| b.over == NOWHERE && !self.leads_on(c, b.dir)), ..Hand::NEW };
            }
        }
        // The far side of a bridge is a new belt, or one that already runs on from there.
        let (over, e) = hand.cross;
        let lands = over > 0 && self.belt(c).is_some_and(|b| b.dir == e);
        if self.can_lay(c) || lands {
            let price = self.island().bridge_price() * over as u32 + if lands { 0 } else { self.island().belt_price() };
            if self.money >= price {
                self.money -= price;
                self.bridge(c, over, e);
                hand.cross = (0, NOWHERE);
                if !lands {
                    self.belts[c.1 as usize][c.0 as usize] = Some(Belt::new(w, !self.fed(c)));
                    hand.open = true;
                }
            }
        } else if hand.open && heading && self.turns(c, w) && !self.belt(next(c, w)).is_some_and(|b| b.dir == back(w)) {
            if let Some(b) = self.belt_mut(c) {
                b.dir = w;
            }
        }
        self.players[seat].lay = hand;
    }

    /// One tick without A. The line goes on where the next press is beside its end, so that it can
    /// be tapped out as well, and a belt walked over in between still gets its bridge.
    pub(crate) fn lift(&mut self, seat: usize) {
        let c = self.players[seat].tile();
        let mut hand = self.players[seat].lay;
        let Some(last) = hand.last else { return };
        if last == c {
            // Let go of at its end, a line stays as it is: the next one may start right beside it.
            if self.belt(c).is_some_and(|b| self.arrives(c, b.dir)) {
                self.players[seat].lay.open = false;
            }
            return;
        }
        let Some(e) = (0..4).find(|&e| next(last, e) == c) else {
            self.players[seat].lay = Hand::NEW;
            return;
        };
        if self.crosses(last, c, e, hand) {
            hand = Hand { last: Some(c), open: false, cross: (if hand.cross.1 == e { hand.cross.0 + 1 } else { 1 }, e) };
        }
        self.players[seat].lay = hand;
    }

    /// Whether a step from the last tile of a line goes onto another line from its side.
    fn crosses(&self, last: (i32, i32), c: (i32, i32), e: u8, hand: Hand) -> bool {
        self.belt(c).is_some_and(|b| b.over == NOWHERE && b.dir % 2 != e % 2)
            && self.belt(last).is_some_and(|b| b.dir == e || b.over == e || hand.cross.1 == e)
            && !self.belt(next(c, e)).is_some_and(|b| b.dir == back(e))
    }

    /// On a printed trail the belt knows its way.
    pub(crate) fn lay_printed(&mut self, at: (i32, i32)) {
        let price = self.island().belt_price();
        if let (true, Some(w)) = (self.can_lay(at) && self.money >= price, self.printed(at)) {
            self.money -= price;
            self.belts[at.1 as usize][at.0 as usize] = Some(Belt::new(w, !self.fed(at)));
        }
    }

    /// Takes the belt under a player back for all it cost. What rode on it goes on their stack, and
    /// is sold when that is full.
    pub(crate) fn take_back(&mut self, seat: usize) {
        let at = self.players[seat].tile();
        let Some(b) = self.belt(at).copied() else { return };
        for r in b.lanes.iter().flatten().flatten() {
            if self.players[seat].n < CARRY {
                self.players[seat].take(r.item);
            } else {
                self.earn(r.item, at.0 * 16, at.1 * 16 - 10);
            }
        }
        self.money += self.island().belt_price() + if b.over != NOWHERE { self.island().bridge_price() } else { 0 };
        self.belts[at.1 as usize][at.0 as usize] = None;
        self.players[seat].lay = Hand::NEW;
    }

    /// Puts something on the start of a belt, when there is room.
    pub fn put(&mut self, at: (i32, i32), item: Item) -> bool {
        self.belt(at).map(|b| b.dir).is_some_and(|way| self.load(at, item, way, 0))
    }

    pub(crate) fn load(&mut self, at: (i32, i32), item: Item, from: u8, start: i16) -> bool {
        let (beat, room) = (self.beat, self.has_room(at, start));
        if let (true, Some(b)) = (room, self.belt_mut(at)) {
            b.push(0, Rider { item, at: start, from, out: NOWHERE, beat });
        }
        room
    }

    /// Whether something fits on the start of a belt.
    pub(crate) fn has_room(&self, at: (i32, i32), start: i16) -> bool {
        self.belt(at).is_some_and(|b| b.over == NOWHERE && b.lanes[0][1].is_none() && b.hindmost(0).is_none_or(|a| a - start >= GAP))
    }

    /// Something that has come to rest at the open end of a line.
    pub fn waiting(&self, at: (i32, i32)) -> Option<Item> {
        let b = self.belt(at)?;
        let r = b.lanes[0][0]?;
        (r.at >= REST && b.over == NOWHERE && !self.leads_on(at, b.dir)).then_some(r.item)
    }

    pub(crate) fn pick_waiting(&mut self, at: (i32, i32)) {
        if let Some(b) = self.belt_mut(at) {
            b.drop_out(0, 0);
        }
    }

    pub(crate) fn run_belts(&mut self) {
        self.beat = !self.beat;
        for y in 0..ROWS as i32 {
            for x in 0..COLS as i32 {
                for lane in 0..2 {
                    let mut k = 0;
                    while k < 2 {
                        let Some(r) = self.belt((x, y)).and_then(|b| b.lanes[lane][k]) else { break };
                        if r.beat == self.beat || !self.ride((x, y), lane, k, r) {
                            k += 1;
                        }
                    }
                }
            }
        }
    }

    /// Whether a branch leaves a tile this way. A line that starts beside a tree or a machine is
    /// no branch: it belongs to those.
    pub fn branch(&self, at: (i32, i32), w: u8) -> bool {
        let to = next(at, w);
        self.belt(to).is_some_and(|b| b.dir == w && b.over == NOWHERE)
            && !self.fed(to)
            && self.island().pad(to).is_none()
            && (0..4).map(|d| next(to, d)).all(|n| self.island().patch(n).is_none() && self.island().pad(n).is_none_or(|k| !self.works[k].built))
    }

    /// How many more of a thing the other end of a belt has use for, beyond what is on its way
    /// there. Trees and machines send no more than that, so that belts do not fill up.
    pub(crate) fn wanted(&self, start: (i32, i32), item: Item) -> i32 {
        self.search(start, item, 0, &mut { STEPS }).0
    }

    /// Whether the other end of a belt ever has use for a thing.
    pub(crate) fn takes(&self, start: (i32, i32), item: Item) -> bool {
        self.search(start, item, 0, &mut { STEPS }).1
    }

    fn search(&self, start: (i32, i32), item: Item, mut far: i32, steps: &mut u8) -> (i32, bool) {
        let (mut at, mut lane, mut riding) = (start, 0, 0);
        let (mut other, mut takes) = (0, false);
        while let (Some(b), true) = (self.belt(at), *steps > 0) {
            *steps -= 1;
            riding += b.lanes[lane].iter().flatten().filter(|r| r.item == item).count() as i32;
            let w = if lane == 1 { b.over } else { b.dir };
            if lane == 0 && b.over == NOWHERE {
                for side in (0..4).filter(|&s| s != w && self.branch(at, s)) {
                    let (more, used) = self.search(next(at, side), item, far + 1, steps);
                    other += more.max(0);
                    takes |= used;
                }
            }
            far += 1;
            if let Some((end, used)) = self.end(at, w, item, far) {
                return (end - riding + other, takes || used);
            }
            at = next(at, w);
            lane = self.belt(at).is_some_and(|n| n.over == w) as usize;
        }
        (other, takes)
    }

    /// Where a line ends beyond a tile: how much of a thing that place should have, and whether it
    /// ever has use for it. None where the line goes on.
    fn end(&self, at: (i32, i32), w: u8, item: Item, far: i32) -> Option<(i32, bool)> {
        let to = next(at, w);
        if let Some(m) = self.intake(at, w) {
            return Some(self.use_for(m, item, far));
        }
        if self.island().stand.has(to) {
            return Some((if self.shop && item == Item::Pie { (COUNTER - self.counter) as i32 } else { far + 4 }, true));
        }
        // An open end: a few to carry on from there by hand.
        let open = self.belt(to).is_none_or(|n| n.over != w && (n.dir == back(w) || (n.over != NOWHERE && n.dir != w)));
        open.then_some((4, true))
    }

    /// What a machine should have of a thing, at hand and on a belt this long: enough for the next
    /// round, and for those it works through while more is on the way. A tree still sends it one of
    /// what it has no use for, which falls off and so shows the mistake.
    fn use_for(&self, m: usize, item: Item, far: i32) -> (i32, bool) {
        let Some(need) = self.needs(m).iter().find(|n| n.0 == item) else { return (1, false) };
        let w = &self.works[m];
        let on_the_way = if w.out > 1 { 0 } else { far * 24 / self.island().machines[m].make.time().max(45) as i32 };
        (need.1 as i32 * (2 + on_the_way) - w.have[item as usize] as i32, true)
    }

    /// The way out for the next thing to pass the middle of a tile.
    fn way_out(&mut self, at: (i32, i32), b: &Belt, item: Item) -> u8 {
        if b.over != NOWHERE || (0..4).all(|w| w == b.dir || !self.branch(at, w)) {
            return b.dir;
        }
        let open = |g: &Game, w: u8| (w == b.dir && g.leads_on(at, w)) || (w != b.dir && g.branch(at, w));
        let room = |g: &Game, w: u8| g.belt(next(at, w)).is_none_or(|n| n.hindmost(0).is_none_or(|a| a >= GAP / 2));
        let turns = || (1..=4).map(|i| (b.turn + i) % 4);
        let wants = |g: &Game, w: u8| g.end(at, w, item, 1).map_or_else(|| g.wanted(next(at, w), item), |e| e.0) > 0;
        let w = turns().find(|&w| open(self, w) && room(self, w) && wants(self, w)).or_else(|| turns().find(|&w| open(self, w) && room(self, w))).or_else(|| turns().find(|&w| open(self, w))).unwrap_or(b.dir);
        if let Some(b) = self.belt_mut(at) {
            b.turn = w;
        }
        w
    }

    /// Lines that join take turns: whether it is the turn of the one that comes in this way.
    fn has_turn(&self, at: (i32, i32), b: &Belt, w: u8) -> bool {
        let ready = |d: u8| {
            self.belt(next(at, back(d))).is_some_and(|f| {
                let lane = if f.over == d { 1 } else { 0 };
                (lane == 1 || f.dir == d) && f.lanes[lane][0].is_some_and(|r| r.at >= TILE - 2 * SPEED)
            })
        };
        (1..=4).map(|i| (b.last + i) % 4).find(|&d| d == w || ready(d)) == Some(w)
    }

    /// Moves one thing on by a tick. True when it left the tile.
    fn ride(&mut self, at: (i32, i32), lane: usize, k: usize, mut r: Rider) -> bool {
        let Some(b) = self.belt(at).copied() else { return false };
        let beat = self.beat;
        r.beat = beat;
        if lane == 0 && r.at < TILE / 2 && r.at + SPEED >= TILE / 2 {
            r.out = self.way_out(at, &b, r.item);
        }
        let w = if lane == 1 {
            b.over
        } else if r.at + SPEED >= TILE / 2 && r.out != NOWHERE && self.belt(next(at, r.out)).is_some_and(|n| n.dir == r.out) {
            r.out
        } else {
            b.dir
        };
        let to = next(at, w);
        let ahead = if k == 1 { b.lanes[lane][0].map_or(i16::MAX, |a| a.at - GAP) } else { i16::MAX };
        let mut on = (r.at + SPEED).min(ahead);
        let mut refused = false;
        if let Some(n) = self.belt(to).copied() {
            let onto = (n.over == w) as usize;
            let shut = onto == 0 && (n.dir == back(w) || (n.over != NOWHERE && n.dir != w));
            on = on.min(if shut { REST } else { n.hindmost(onto).map_or(i16::MAX, |a| TILE + a - GAP) });
            if on >= TILE {
                if n.lanes[onto][1].is_none() && (onto == 1 || self.has_turn(to, &n, w)) {
                    if let Some(n) = self.belt_mut(to) {
                        n.push(onto, Rider { at: on - TILE, from: w, out: NOWHERE, ..r });
                        n.last = w;
                    }
                    return self.leave(at, lane, k);
                }
                on = TILE - 1;
            }
        } else if let Some(m) = self.intake(at, w) {
            on = on.min(TILE);
            if on == TILE {
                if self.hand_over(m, r.item) {
                    return self.leave(at, lane, k);
                }
                refused = b.wait[lane] + 1 < PATIENCE || self.will_not_take(m, r.item, at, lane);
            }
        } else if self.island().stand.has(to) {
            on = on.min(TILE);
            if on == TILE && self.deliver(r.item) {
                return self.leave(at, lane, k);
            }
        } else {
            on = on.min(REST);
        }
        r.at = on.max(r.at);
        let Some(b) = self.belt_mut(at) else { return false };
        b.lanes[lane][k] = Some(r);
        if k == 0 {
            b.wait[lane] = if refused { b.wait[lane] + 1 } else { 0 };
            if b.wait[lane] >= PATIENCE {
                let (x, y) = place(at, &r, w);
                self.pop(0, x, y);
                return self.leave(at, lane, k);
            }
        }
        false
    }

    fn leave(&mut self, at: (i32, i32), lane: usize, k: usize) -> bool {
        if let Some(b) = self.belt_mut(at) {
            b.drop_out(lane, k);
            b.wait[lane] = 0;
        }
        true
    }

    /// The way a thing on a belt tile leaves it.
    pub fn exit(&self, b: &Belt, lane: usize, r: &Rider) -> u8 {
        if lane == 1 {
            b.over
        } else if r.out != NOWHERE {
            r.out
        } else {
            b.dir
        }
    }

    /// Whether a machine will never take a thing at the end of a belt: it has no use for it, or
    /// is full of it while what it lacks waits further back on the same line.
    fn will_not_take(&self, m: usize, item: Item, at: (i32, i32), lane: usize) -> bool {
        self.needs(m).iter().all(|n| n.0 != item)
            || self.needs(m).iter().any(|n| self.works[m].have[n.0 as usize] < n.1 && self.line_holds(at, lane, n.0, &mut { STEPS }))
    }

    /// Whether a thing rides on this tile or anywhere behind it, below or on a bridge.
    fn line_holds(&self, at: (i32, i32), lane: usize, item: Item, steps: &mut u8) -> bool {
        let Some(b) = self.belt(at).filter(|_| *steps > 0) else { return false };
        *steps -= 1;
        b.lanes[lane].iter().flatten().any(|r| r.item == item)
            || (0..4).filter(|&w| (b.over == w) == (lane == 1)).any(|w| {
                let from = next(at, back(w));
                self.belt(from).is_some_and(|f| {
                    let above = f.over == w;
                    (above || f.dir == w || self.branch(from, w)) && self.line_holds(from, above as usize, item, steps)
                })
            })
    }
}

/// Where a thing on a belt tile is, in pixels from the island's corner: from the side it came in
/// to the middle, then out.
pub fn place((x, y): (i32, i32), r: &Rider, out: u8) -> (i32, i32) {
    let f = (r.at - TILE / 2) as i32;
    let d = crate::island::DIRS[(if f < 0 { r.from } else { out }) as usize % 4];
    (x * 16 + 8 + d.0 * f / 16, y * 16 + 8 + d.1 * f / 16)
}
