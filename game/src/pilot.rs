//! Plays the game through the same buttons a person has: for the demo, the tests and the videos.
//! It follows each island's building plan. Both build, each their own
//! part of the plan, and both carry while there is nothing to buy.

use crate::island::{next, way, Rect, Step, COLS, ISLANDS, NOWHERE, ROWS};
use crate::{Buttons, Game, Item, Mood, Offer, Phase, CARRY, COUNTER, HOME_PRICE, SHOP_PRICE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Job {
    None,
    Buy(usize),
    Lay(usize),
    /// Take back a belt that is not in the plan.
    Clear(i32, i32),
    Shop,
    Home,
    Dock,
    Sell,
    Feed(usize),
    Fetch(usize),
    Pick(usize),
    /// Take pies off the shop's counter, and bring them to a table.
    Stock,
    Serve(usize),
    /// Take what waits at the open end of a line.
    Haul(i32, i32),
}

#[derive(Clone, Copy)]
pub struct Pilot {
    job: Job,
    /// Ticks to stand still before the next job, so it looks like somebody thinking.
    rest: u8,
    /// The tile of the line being laid, once the walk along it has begun.
    along: Option<usize>,
    /// Ticks on that tile.
    here: u8,
    /// Ticks on this job.
    long: u16,
}

impl Default for Pilot {
    fn default() -> Self {
        Pilot { job: Job::None, rest: 30, along: None, here: 0, long: 0 }
    }
}

/// Somewhere to walk: within `r` tiles of some tiles.
#[derive(Clone, Copy)]
struct Spot {
    at: Rect,
    r: i32,
}

impl Spot {
    fn tile((x, y): (i32, i32), r: i32) -> Self {
        Spot { at: Rect { x, y, w: 1, h: 1 }, r }
    }
    fn has(&self, (x, y): (i32, i32)) -> bool {
        let (a, r) = (self.at, self.r);
        x >= a.x - r && y >= a.y - r && x < a.x + a.w + r && y < a.y + a.h + r
    }
}

impl Game {
    /// The buttons a seat would press now.
    pub fn autopilot(&mut self, seat: usize) -> Buttons {
        let idle = Buttons::default();
        match self.phase {
            Phase::Play if self.paused => return Buttons { start: seat == 0 && self.tick % 60 == 59, ..idle },
            Phase::Play => {}
            // Let every picture stand for a moment, then press A.
            Phase::Title | Phase::Won => return Buttons { a: seat == 0 && self.tick % 240 == 239, ..idle },
            _ => return idle,
        }
        if self.pilots[seat].rest > 0 {
            self.pilots[seat].rest -= 1;
            return idle;
        }
        self.pilots[seat].long = self.pilots[seat].long.saturating_add(1);
        // Two who lay lines through a mess can undo each other's work: stop, so that red clears up.
        let tangled = matches!(self.pilots[seat].job, Job::Lay(_)) && self.pilots[seat].long > 60 * 25 && self.stray(seat).is_some();
        if tangled || self.done(seat, self.pilots[seat].job) {
            let was = self.pilots[seat].job;
            let job = self.choose(seat);
            self.pilots[seat] = Pilot { job, rest: self.pause(was, job), ..Pilot::default() };
            return idle;
        }
        let job = self.pilots[seat].job;
        if let Job::Lay(t) = job {
            return self.lay_line(seat, t);
        }
        let Some(spot) = self.spot(seat, job) else { return idle };
        if let Job::Clear(x, y) = job {
            let there = self.players[seat].tile() == (x, y);
            return Buttons { dirs: if there { 0 } else { self.steer(seat, spot) }, b: there && self.tick % 8 == 0, ..idle };
        }
        let buys = match (job, self.offer(seat)) {
            (Job::Buy(k), Some(Offer::Machine(i))) => i == k,
            (Job::Shop, Some(Offer::Shop)) | (Job::Home, Some(Offer::Home)) | (Job::Dock, Some(Offer::Sail)) => true,
            _ => false,
        };
        Buttons { dirs: if buys { 0 } else { self.steer(seat, spot) }, a: buys && self.tick % 8 == 0, ..idle }
    }

    /// Ticks to think before a job: a second and a half, and four before planning a line of belts.
    fn pause(&self, was: Job, job: Job) -> u8 {
        match job {
            _ if was == job => 0,
            Job::Stock | Job::Serve(_) if self.unhurried => 25,
            Job::Lay(_) if self.unhurried && !self.island().shown => 240,
            _ if self.unhurried => 90,
            _ => 8,
        }
    }

    /// Whether a tile of a planned line lies as planned.
    fn tile_done(&self, t: usize, n: usize) -> bool {
        let trail = &self.island().trails[t];
        let w = way(trail.ways[n]);
        self.belt(trail.tile(n)).is_some_and(|b| b.dir == w || b.over == w)
    }

    fn next_tile(&self, t: usize) -> Option<usize> {
        (0..self.island().trails[t].ways.len()).find(|&n| !self.tile_done(t, n))
    }

    fn step_done(&self, s: Step) -> bool {
        match s {
            Step::Machine(k) => self.works[k].built,
            Step::Trail(t) => self.next_tile(t).is_none(),
            Step::Shop => self.shop,
            Step::Home => false,
        }
    }

    /// The first part of the plan still to build.
    pub fn next_step(&self) -> Option<Step> {
        self.island().build.iter().copied().find(|&s| !self.step_done(s))
    }

    /// The nearest belt that some other hand laid where or how the plan has none.
    fn stray(&self, seat: usize) -> Option<(i32, i32)> {
        let isle = self.island();
        let planned = |at: (i32, i32), w: u8| {
            isle.trails.iter().any(|t| t.ways.iter().scan((t.x, t.y), |c, &d| {
                let here = *c;
                *c = next(here, way(d));
                Some((here, way(d)))
            }).any(|tile| tile == (at, w)))
        };
        let tiles = (0..ROWS as i32).flat_map(|y| (0..COLS as i32).map(move |x| (x, y)));
        let wrong = tiles.filter(|&at| self.belt(at).is_some_and(|b| !planned(at, b.dir) || (b.over != NOWHERE && !planned(at, b.over))));
        wrong.min_by_key(|&at| self.far(seat, at))
    }

    /// Walks along a planned line with A held, the way a person lays one.
    fn lay_line(&mut self, seat: usize, t: usize) -> Buttons {
        let idle = Buttons::default();
        let trail = &self.island().trails[t];
        let c = self.players[seat].tile();
        let Some(n) = self.next_tile(t) else { return idle };
        let Some(at) = self.pilots[seat].along else {
            // Start on the last belt that is not another line's, so that this one goes on from it.
            let mut from = n;
            if n > 0 && !self.island().shown {
                from -= 1;
                while from > 0 && self.belt(trail.tile(from)).is_some_and(|b| b.dir != way(trail.ways[from])) {
                    from -= 1;
                }
            }
            let to = trail.tile(from);
            let (x, y) = self.players[seat].px();
            if c == to && (x - to.0 * 16 - 8).abs() <= 2 && (y - to.1 * 16 - 8).abs() <= 2 {
                self.pilots[seat].along = Some(from);
                self.pilots[seat].here = 0;
                return idle;
            }
            return Buttons { dirs: self.steer(seat, Spot::tile(to, 0)), ..idle };
        };
        let at = if c == trail.tile(at) {
            self.pilots[seat].here = self.pilots[seat].here.saturating_add(1);
            at
        } else if at + 1 < trail.ways.len() && c == trail.tile(at + 1) {
            self.pilots[seat].here = 0;
            at + 1
        } else {
            self.pilots[seat].along = None;
            return idle;
        };
        self.pilots[seat].along = Some(at);
        if self.pilots[seat].here > 60 {
            // Something else lies here: take it back and start again.
            self.pilots[seat].along = None;
            return Buttons { b: !self.tile_done(t, at), ..idle };
        }
        Buttons { dirs: 1 << way(trail.ways[at]), a: true, ..idle }
    }

    /// Whether the self-player finds nothing to do.
    pub fn idles(&self, seat: usize) -> bool {
        self.pilots[seat].job == Job::None
    }

    /// Guests who wait for a pie.
    fn hungry(&self) -> usize {
        self.guests.iter().filter(|g| g.mood == Mood::Waiting).count()
    }

    /// What to have in hand on the next island before the first pie.
    pub fn nest(&self) -> u32 {
        ISLANDS.get(self.level + 1).map_or(0, |isle| {
            let first = isle.build.iter().map_while(|s| if let Step::Machine(k) = s { Some(isle.machine_price(*k)) } else { None });
            first.sum::<u32>() + 10 * isle.belt_price()
        })
    }

    fn choose(&self, seat: usize) -> Job {
        let p = &self.players[seat];
        let theirs = self.pilots[1 - seat].job;
        let mess = seat == 1 && self.stray(seat).is_some();
        let step = self.island().build.iter().copied().find(|&s| {
            // A line can only be laid once the machines at its ends stand.
            let blocked = matches!(s, Step::Trail(t) if (0..self.island().trails[t].ways.len())
                .any(|n| self.island().pad(self.island().trails[t].tile(n)).is_some_and(|k| !self.works[k].built)));
            !self.step_done(s) && !blocked && !(mess && matches!(s, Step::Trail(_))) && theirs != match s {
                Step::Machine(k) => Job::Buy(k),
                Step::Trail(t) => Job::Lay(t),
                Step::Shop => Job::Shop,
                Step::Home => Job::Home,
            }
        });
        if let Some((x, y)) = self.stray(seat).filter(|_| seat == 0 && !matches!(theirs, Job::Lay(_))) {
            return Job::Clear(x, y);
        }
        let host = p.n == 0 && self.shop && self.counter > 0 && self.hungry() > 0 && !matches!(theirs, Job::Stock | Job::Serve(_));
        // Blue sees to the guests first, red builds first.
        if host && seat == 1 {
            return Job::Stock;
        }
        if p.n == 0 {
            match step {
                Some(Step::Machine(k)) if self.money >= self.island().machine_price(k) => return Job::Buy(k),
                Some(Step::Trail(t)) => {
                    let left = (0..self.island().trails[t].ways.len()).filter(|&n| !self.tile_done(t, n)).count() as u32;
                    if self.money >= (left * self.island().belt_price() + self.island().bridge_price()).min(12 * self.island().belt_price()) {
                        return Job::Lay(t);
                    }
                }
                Some(Step::Shop) if self.money >= SHOP_PRICE => return Job::Shop,
                Some(Step::Home) if self.money >= HOME_PRICE => return Job::Home,
                None if theirs != Job::Dock && self.next_step().is_none() && self.sold >= self.island().goal && self.money >= self.island().fare + if self.hasty { 0 } else { self.nest() } => return Job::Dock,
                _ => {}
            }
        }
        if host {
            return Job::Stock;
        }
        if p.n > 0 {
            let pies = self.shop && p.held().contains(&Item::Pie);
            let tables = self.island().tables;
            let waits = (0..tables.len()).filter(|&t| pies && self.guests[t].mood == Mood::Waiting && theirs != Job::Serve(t));
            if let Some(t) = waits.min_by_key(|&t| self.far(seat, tables[t])) {
                return Job::Serve(t);
            }
            let machines = 0..self.island().machines.len();
            let hungry = machines.filter(|&k| p.held().iter().any(|&h| self.room(k, h) > 0 && self.can_run(k)));
            return hungry.min_by_key(|&k| self.far(seat, (self.island().machines[k].x, self.island().machines[k].y))).map_or(if self.keeps(seat) { Job::None } else { Job::Sell }, Job::Feed);
        }
        let mut best = (0, Job::None);
        let mut weigh = |value: i32, at: (i32, i32), job: Job| {
            let v = value * 2 - self.far(seat, at);
            if value > 0 && v > best.0 - 100 && theirs != job && (best.1 == Job::None || v > best.0) {
                best = (v, job);
            }
        };
        for (k, m) in self.island().machines.iter().enumerate() {
            if self.works[k].out > 0 && !self.machine_runs(k) {
                let value = self.value(m.make.makes());
                weigh(value + self.works[k].out as i32 * 2 * (value > 0) as i32, (m.x, m.y), Job::Fetch(k));
            }
        }
        for (k, s) in self.island().sources.iter().enumerate() {
            if self.patches[k].pile > 1 && !self.patch_runs(k) {
                let value = self.value(s.item);
                weigh(value + self.patches[k].pile as i32 * (value > 0) as i32, (s.x, s.y), Job::Pick(k));
            }
        }
        for y in 0..ROWS as i32 {
            for x in 0..COLS as i32 {
                if let Some(item) = self.waiting((x, y)) {
                    weigh(self.value(item), (x, y), Job::Haul(x, y));
                }
            }
        }
        best.1
    }

    /// Whether the shop has no room for what a player holds.
    fn keeps(&self, seat: usize) -> bool {
        self.shop && self.counter == COUNTER && self.players[seat].held().iter().all(|&h| h == Item::Pie)
    }

    /// Whether everything a machine needs can be had with what is built.
    fn can_run(&self, k: usize) -> bool {
        let isle = self.island();
        self.needs(k).iter().all(|n| {
            isle.sources.iter().any(|s| s.item == n.0) || isle.machines.iter().zip(&self.works).any(|(m, w)| w.built && m.make.makes() == n.0)
        })
    }

    /// What carrying a thing is worth now: pies first, then what a machine runs short of.
    fn value(&self, item: Item) -> i32 {
        let machines = 0..self.island().machines.len();
        let wanted = machines.filter(|&k| self.can_run(k)).any(|k| {
            let need = self.needs(k).iter().find(|n| n.0 == item).map_or(0, |n| n.1);
            self.works[k].built && self.works[k].have[item as usize] < need * 2
        });
        match item {
            Item::Pie | Item::Box => 40,
            _ if wanted => 25,
            Item::Apple => 5,
            _ => 0,
        }
    }

    fn far(&self, seat: usize, (x, y): (i32, i32)) -> i32 {
        let (px, py) = self.players[seat].tile();
        (px - x).abs() + (py - y).abs()
    }

    fn done(&self, seat: usize, job: Job) -> bool {
        let p = &self.players[seat];
        match job {
            Job::None => true,
            Job::Buy(k) => self.works[k].built,
            Job::Lay(t) => self.next_tile(t).is_none() || self.money < self.island().belt_price() + self.island().bridge_price(),
            Job::Clear(x, y) => self.belt((x, y)).is_none(),
            Job::Shop => self.shop,
            Job::Home | Job::Dock => false,
            Job::Sell => p.n == 0 || self.keeps(seat),
            Job::Stock => self.counter == 0 || p.n >= self.hungry().clamp(1, CARRY),
            Job::Serve(t) => self.guests[t].mood != Mood::Waiting || !p.held().contains(&Item::Pie),
            Job::Feed(k) => !p.held().iter().any(|&h| self.room(k, h) > 0),
            Job::Fetch(k) => self.works[k].out == 0 || p.n == CARRY || self.machine_runs(k),
            Job::Pick(k) => self.patches[k].pile == 0 || p.n == CARRY || self.patch_runs(k),
            Job::Haul(x, y) => self.waiting((x, y)).is_none() || p.n == CARRY,
        }
    }

    fn spot(&self, seat: usize, job: Job) -> Option<Spot> {
        let isle = self.island();
        let machine = |k: usize| Some(Spot::tile((isle.machines[k].x, isle.machines[k].y), 1));
        match job {
            Job::None | Job::Lay(_) => None,
            Job::Buy(k) | Job::Feed(k) | Job::Fetch(k) => machine(k),
            // Not before the shop, where pies come out.
            Job::Sell if self.shop => Some(Spot { at: Rect { h: isle.stand.h - 1, ..isle.stand }, r: 1 }),
            Job::Sell | Job::Shop => Some(Spot { at: isle.stand, r: 1 }),
            Job::Stock => Some(Spot { at: Rect { y: isle.stand.y + isle.stand.h, h: 1, ..isle.stand }, r: 0 }),
            Job::Serve(t) => Some(Spot { at: Rect { x: isle.tables[t].0, y: isle.tables[t].1, w: 2, h: 1 }, r: 1 }),
            Job::Home => isle.home.map(|at| Spot { at, r: 1 }),
            Job::Pick(k) => Some(Spot::tile((isle.sources[k].x + seat as i32, isle.sources[k].y), 0)),
            Job::Haul(x, y) | Job::Clear(x, y) => Some(Spot::tile((x, y), 0)),
            Job::Dock => isle.dock.map(|(x, y)| Spot::tile((x + seat as i32, y), 0)),
        }
    }

    /// The directions of the shortest way to a spot.
    fn steer(&self, seat: usize, spot: Spot) -> u8 {
        let p = &self.players[seat];
        let start = p.tile();
        // A search from the player, remembering for each tile the one it was reached from.
        let id = |(x, y): (i32, i32)| y as usize * COLS + x as usize;
        let mut from = [u16::MAX; COLS * ROWS];
        let mut queue = [0u16; COLS * ROWS];
        let (mut head, mut tail) = (0, 1);
        queue[0] = id(start) as u16;
        from[id(start)] = id(start) as u16;
        let mut goal = None;
        while head < tail {
            let n = queue[head] as usize;
            head += 1;
            let (x, y) = ((n % COLS) as i32, (n / COLS) as i32);
            if spot.has((x, y)) && self.walkable(x, y) {
                goal = Some(n);
                break;
            }
            for w in 0..NOWHERE {
                let q = next((x, y), w);
                if self.walkable(q.0, q.1) && from[id(q)] == u16::MAX {
                    from[id(q)] = n as u16;
                    queue[tail] = id(q) as u16;
                    tail += 1;
                }
            }
        }
        let Some(mut n) = goal else { return 0 };
        while n != id(start) && from[n] as usize != id(start) {
            n = from[n] as usize;
        }
        let (x, y) = p.px();
        let (dx, dy) = ((n % COLS) as i32 * 16 + 8 - x, (n / COLS) as i32 * 16 + 8 - y);
        ((dy < -1) as u8) | ((dx > 1) as u8) << 1 | ((dy > 1) as u8) << 2 | ((dx < -1) as u8) << 3
    }
}
