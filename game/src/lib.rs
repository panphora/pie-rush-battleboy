//! Pie Rush: two players pick apples, build a pie kitchen on each of five islands and lay belts
//! until it runs itself, then buy a shop and a home on the last one.
//!
//! Rules: walk over goods to pick them up, to a machine to drop off what it needs and take what it
//! made, to the stand to sell. A buys what a player stands at: a machine on its stone pad, the
//! raft at the dock, the shop, the home. Holding A lays belts: along the printed trail on the
//! first two islands, and wherever the player walks after that. B takes the belt underfoot back
//! for all it cost. Once the shop is open its pies wait on the counter: a player takes them from
//! the front of the shop to the guests at the tables. Money goes along to the next island. Nothing can be lost.
//! START stops the game and shows how belts work.
#![no_std]

pub mod art;
pub mod belts;
pub mod draw;
pub mod island;
pub mod pilot;
mod plans;

pub use belts::{BELT_PRICE, BRIDGE_PRICE};
use belts::{Belts, Hand};
use island::{back, next, Island, Make, Rect, COLS, DIRS, ISLANDS, NOWHERE, ROWS};

pub const TICKS_PER_S: u32 = 60;
pub const SHOP_PRICE: u32 = 6000;
pub const HOME_PRICE: u32 = 17000;
/// A guest at a table of your own shop pays this many times what the stand did.
pub const SHOP_TIMES: u32 = 2;
/// Pies in a box, and what a box sells for in pies.
pub const BOXED: u8 = 4;
const BOX_WORTH: u32 = 5;
/// Pies the shop keeps for its tables.
pub const COUNTER: u8 = 12;
pub const TABLES: usize = 6;
/// Ticks a guest takes over a pie.
const EAT: u16 = 200;
/// Where guests come from, below the edge of the screen.
const ROAD: i32 = ROWS as i32 * 16 + 22;
pub const CARRY: usize = 10;
pub const PILE: u8 = 5;
/// A machine takes in enough for this many rounds.
const ROUNDS: u8 = 4;
const SHELF: u8 = 5;
/// Ticks between two things a player picks up, drops off or sells.
const HAND: u8 = 5;
/// Sixteenths of a pixel a tick.
const WALK: i32 = 21;
const WALK_SLANT: i32 = 15;

pub const SOURCES: usize = 8;
pub const MACHINES: usize = 8;
pub const POPS: usize = 6;
pub const POP: u8 = 40;
/// How long a machine lacks something before it says so.
pub const STARVED: u8 = 90;
/// Ticks the lit home is shown before the last picture.
pub const MOVE_IN: u16 = 200;

/// One seat's buttons this tick, as directions on the screen; `dirs` bit n is `DIRS[n]`.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Buttons {
    pub dirs: u8,
    pub a: bool,
    pub b: bool,
    pub start: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Title,
    Play,
    /// On the way to the next island; ticks so far.
    Sail(u16),
    /// The home is bought; ticks so far.
    MoveIn(u16),
    Won,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Apple,
    Peeled,
    Wheat,
    Flour,
    Log,
    Pie,
    Box,
}

pub const ITEMS: usize = 7;

impl Make {
    pub fn price(self) -> u32 {
        match self {
            Make::Oven => 100,
            Make::Mill => 150,
            Make::Peeler => 200,
            Make::Wood => 250,
            Make::Packer => 300,
        }
    }
    pub fn makes(self) -> Item {
        match self {
            Make::Oven => Item::Pie,
            Make::Mill => Item::Flour,
            Make::Peeler => Item::Peeled,
            Make::Wood => Item::Log,
            Make::Packer => Item::Box,
        }
    }
    /// Ticks for one.
    pub fn time(self) -> u16 {
        match self {
            Make::Oven => 130,
            Make::Mill => 60,
            Make::Peeler => 22,
            Make::Wood => 60,
            Make::Packer => 60,
        }
    }
    /// What one takes. A pie takes more on every island.
    pub fn needs(self, level: usize) -> &'static [(Item, u8)] {
        match (self, level) {
            (Make::Oven, 0) => &[(Item::Apple, 3)],
            (Make::Oven, 1) => &[(Item::Apple, 3), (Item::Flour, 1)],
            (Make::Oven, 2) => &[(Item::Peeled, 3), (Item::Flour, 1)],
            (Make::Oven, _) => &[(Item::Peeled, 3), (Item::Flour, 1), (Item::Log, 1)],
            (Make::Mill, _) => &[(Item::Wheat, 1)],
            (Make::Peeler, _) => &[(Item::Apple, 1)],
            (Make::Wood, _) => &[],
            (Make::Packer, _) => &[(Item::Pie, BOXED)],
        }
    }
}

/// Ticks for a tree or a field to give one more.
pub fn grow_time(item: Item) -> u16 {
    if item == Item::Wheat { 60 } else { 100 }
}

/// How long the raft takes to an island: long enough to read what is new there.
pub fn sail_time(to: usize) -> u16 {
    if to == 2 || to == 4 { 540 } else { 330 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Water,
    Sand,
    Grass,
    Dock,
    /// A trunk, a field, a machine or a building.
    Solid,
}

#[derive(Clone, Copy)]
pub struct Player {
    /// The feet, in sixteenths of a pixel.
    pub x: i32,
    pub y: i32,
    /// An index into `DIRS`.
    pub dir: usize,
    /// The side a carried stack is held on: 1 right, -1 left.
    pub side: i32,
    /// Ticks walked without a stop.
    pub walked: u16,
    pub held: [Item; CARRY],
    pub n: usize,
    hand: u8,
    a_was: bool,
    b_was: bool,
    /// The A held down has done its work: it lays nothing until it is let go.
    spent: bool,
    lay: Hand,
}

impl Player {
    pub fn px(&self) -> (i32, i32) {
        (self.x >> 4, self.y >> 4)
    }
    pub fn tile(&self) -> (i32, i32) {
        (self.x >> 8, self.y >> 8)
    }
    pub fn held(&self) -> &[Item] {
        &self.held[..self.n]
    }
    fn take(&mut self, item: Item) {
        self.held[self.n] = item;
        self.n += 1;
        self.hand = HAND;
    }
    fn give(&mut self, i: usize) -> Item {
        let item = self.held[i];
        self.held.copy_within(i + 1..self.n, i);
        self.n -= 1;
        self.hand = HAND;
        item
    }
}

/// What lies under a tree or in front of a field.
#[derive(Clone, Copy, Default)]
pub struct Patch {
    pub pile: u8,
    pub grow: u16,
    turn: u8,
}

#[derive(Clone, Copy, Default)]
pub struct Work {
    pub built: bool,
    /// What it has of each thing it needs, by `Item`.
    pub have: [u8; ITEMS],
    pub out: u8,
    /// Ticks left of the one it works on; 0 is idle.
    pub busy: u16,
    pub starved: u8,
    turn: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Away,
    Coming,
    Waiting,
    Eating,
    Going,
}

/// Whoever comes to one of the tables.
#[derive(Clone, Copy)]
pub struct Guest {
    pub mood: Mood,
    /// Pixels walked, or ticks left of the meal or until the next one comes.
    pub t: u16,
    /// Counts up, so that each one looks different.
    pub look: u8,
}

/// Money just earned, rising from the stand; or, without an amount, a puff where something fell
/// off a belt.
#[derive(Clone, Copy, Default)]
pub struct Pop {
    pub amount: u32,
    pub x: i32,
    pub y: i32,
    /// Ticks left.
    pub left: u8,
}

/// What pressing A would do for a player where they stand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Offer {
    Machine(usize),
    Belt,
    Sail,
    Shop,
    Home,
}

pub struct Game {
    pub phase: Phase,
    /// The help picture is up and everything stands still.
    pub paused: bool,
    pub paused_at: u32,
    start_was: [bool; 2],
    pub level: usize,
    pub money: u32,
    pub players: [Player; 2],
    pub patches: [Patch; SOURCES],
    pub works: [Work; MACHINES],
    pub belts: Belts,
    pub ground: [[Ground; COLS]; ROWS],
    pub pops: [Pop; POPS],
    pub shop: bool,
    /// Pies on the counter, for the tables.
    pub counter: u8,
    pub guests: [Guest; TABLES],
    /// Pies sold on this island.
    pub sold: u32,
    pub tick: u32,
    /// Ticks of play, for the time at the end.
    pub played: u32,
    pub pies_sold: u32,
    /// Turns over every tick, so that nothing rides twice in one.
    beat: bool,
    /// The self-player stops to think, about as long as a person does.
    pub unhurried: bool,
    /// It leaves an island as soon as the raft does, without saving up for the next.
    pub hasty: bool,
    pub(crate) pilots: [pilot::Pilot; 2],
}

const NOBODY: Player =
    Player { x: 0, y: 0, dir: 2, side: 1, walked: 0, held: [Item::Apple; CARRY], n: 0, hand: 0, a_was: true, b_was: true, spent: true, lay: Hand::NEW };

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        let mut g = Game {
            phase: Phase::Title,
            paused: false,
            paused_at: 0,
            start_was: [true; 2],
            level: 0,
            money: 0,
            players: [NOBODY; 2],
            patches: [Patch::default(); SOURCES],
            works: [Work::default(); MACHINES],
            belts: [[None; COLS]; ROWS],
            ground: [[Ground::Water; COLS]; ROWS],
            pops: [Pop::default(); POPS],
            shop: false,
            counter: 0,
            guests: [Guest { mood: Mood::Away, t: 0, look: 0 }; TABLES],
            sold: 0,
            tick: 0,
            played: 0,
            pies_sold: 0,
            beat: false,
            unhurried: false,
            hasty: false,
            pilots: [pilot::Pilot::default(); 2],
        };
        g.land(0);
        g
    }

    pub fn island(&self) -> &'static Island {
        &ISLANDS[self.level]
    }

    /// Arrive on an island: nothing is built and a few apples wait under each tree.
    pub fn land(&mut self, level: usize) {
        self.level = level;
        let isle = self.island();
        self.sold = 0;
        self.patches = [Patch { pile: 3, ..Patch::default() }; SOURCES];
        self.works = [Work::default(); MACHINES];
        for row in &mut self.belts {
            row.fill(None);
        }
        self.pops = [Pop::default(); POPS];
        for y in 0..ROWS as i32 {
            for x in 0..COLS as i32 {
                self.ground[y as usize][x as usize] = if isle.is_sand(x, y) {
                    Ground::Sand
                } else if isle.is_land(x, y) {
                    Ground::Grass
                } else {
                    Ground::Water
                };
            }
        }
        for s in isle.sources {
            self.block(Rect { x: s.x, y: s.y - 1, w: 2, h: 1 });
            if s.item == Item::Wheat {
                self.block(Rect { x: s.x, y: s.y - 2, w: 2, h: 1 });
            }
        }
        for &(x, y) in isle.pines {
            self.set(x, y, Ground::Solid);
        }
        self.block(isle.stand);
        if let Some(home) = isle.home {
            self.block(home);
        }
        // Off the raft, or up the path between the shop and the home.
        let mut at = (isle.stand.x + 1, isle.stand.y + isle.stand.h);
        if let Some((x, y)) = isle.dock {
            for j in 0..2 {
                for i in 0..2 {
                    self.set(x + i, y + j, Ground::Dock);
                }
            }
            at = (x, y - 1);
        }
        for (seat, p) in self.players.iter_mut().enumerate() {
            *p = Player { x: (at.0 * 16 + 8 + seat as i32 * 16) << 4, y: (at.1 * 16 + 6) << 4, dir: 0, ..NOBODY };
        }
        self.pilots = [pilot::Pilot::default(); 2];
    }

    fn set(&mut self, x: i32, y: i32, g: Ground) {
        self.ground[y as usize][x as usize] = g;
    }

    fn block(&mut self, r: Rect) {
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                self.set(x, y, Ground::Solid);
            }
        }
    }

    pub fn at(&self, x: i32, y: i32) -> Ground {
        if x < 0 || y < 0 || x >= COLS as i32 || y >= ROWS as i32 {
            return Ground::Water;
        }
        self.ground[y as usize][x as usize]
    }

    pub fn walkable(&self, x: i32, y: i32) -> bool {
        !matches!(self.at(x, y), Ground::Water | Ground::Solid)
    }

    pub fn step(&mut self, input: [Buttons; 2]) {
        self.tick = self.tick.wrapping_add(1);
        let pressed = [0, 1].map(|s| input[s].a && !self.players[s].a_was);
        let start = (0..2).any(|s| input[s].start && !self.start_was[s]);
        self.start_was = input.map(|b| b.start);
        match self.phase {
            Phase::Play if self.paused => {
                if start || pressed.contains(&true) {
                    self.paused = false;
                    self.players.iter_mut().for_each(|p| p.spent = true);
                }
            }
            Phase::Play if start => (self.paused, self.paused_at) = (true, self.tick),
            Phase::Title => {
                if pressed.contains(&true) {
                    self.phase = Phase::Play;
                }
            }
            Phase::Play => self.play(input, pressed),
            Phase::Sail(t) if t >= sail_time(self.level + 1) || (t > 60 && pressed.contains(&true)) => {
                self.land(self.level + 1);
                self.phase = Phase::Play;
            }
            Phase::Sail(t) => self.phase = Phase::Sail(t + 1),
            Phase::MoveIn(MOVE_IN) => self.phase = Phase::Won,
            Phase::MoveIn(t) => self.phase = Phase::MoveIn(t + 1),
            Phase::Won => {
                if pressed.contains(&true) {
                    *self = Game::new();
                }
            }
        }
        for (p, b) in self.players.iter_mut().zip(input) {
            p.a_was = b.a;
            p.b_was = b.b;
        }
    }

    fn play(&mut self, input: [Buttons; 2], pressed: [bool; 2]) {
        self.played += 1;
        for seat in 0..2 {
            let Buttons { dirs, a, b, .. } = input[seat];
            self.players[seat].spent &= a;
            if pressed[seat] {
                self.players[seat].spent = self.buy(seat);
                if self.phase != Phase::Play {
                    return;
                }
            }
            let laying = a && !self.players[seat].spent;
            self.walk(seat, dirs, laying && !self.island().shown);
            if b && !self.players[seat].b_was {
                self.take_back(seat);
            }
            if !laying {
                self.lift(seat);
            } else if self.island().shown {
                self.lay_printed(self.players[seat].tile());
            } else {
                self.lay(seat, dirs != 0);
            }
            self.touch(seat, laying);
        }
        self.grow();
        self.work();
        self.run_belts();
        self.host();
        for p in &mut self.pops {
            p.left = p.left.saturating_sub(1);
        }
    }

    /// Laying a belt keeps to the middle of the tiles and to one way at a time.
    fn walk(&mut self, seat: usize, dirs: u8, laying: bool) {
        let mut p = self.players[seat];
        let (mut dx, mut dy) = (0, 0);
        for (i, d) in DIRS.iter().enumerate() {
            if dirs >> i & 1 == 1 {
                dx += d.0;
                dy += d.1;
            }
        }
        if (dx, dy) == (0, 0) {
            self.players[seat].walked = 0;
            return;
        }
        if laying && dx != 0 && dy != 0 {
            if DIRS[p.dir].0 != 0 { dy = 0 } else { dx = 0 }
        }
        if dx != 0 {
            p.side = dx;
        }
        // Walking on a slant keeps the way the player already looked.
        if dx == 0 || dy == 0 || (DIRS[p.dir].0 != dx && DIRS[p.dir].1 != dy) {
            p.dir = if dx != 0 { if dx > 0 { 1 } else { 3 } } else if dy > 0 { 2 } else { 0 };
        }
        let v = if dx != 0 && dy != 0 { WALK_SLANT } else { WALK };
        let (mut mx, mut my) = (dx * v, dy * v);
        if laying {
            let pull = |at: i32| ((at & !255) + 128 - at).clamp(-v, v);
            if dx == 0 { mx = pull(p.x) } else { my = pull(p.y) }
        }
        let free = |x: i32, y: i32| {
            // Nobody walks half off the screen, or under the blue bar.
            (7..=COLS as i32 * 16 - 7).contains(&(x >> 4)) && y >> 4 >= 8 && [(-4, -3), (4, -3), (-4, 2), (4, 2)].iter().all(|(i, j)| self.walkable(((x >> 4) + i) >> 4, ((y >> 4) + j) >> 4))
        };
        // A machine bought from inside its pad can close around a player: let them walk out.
        let stuck = !free(p.x, p.y);
        let may = |x: i32, y: i32| free(x, y) || (stuck && self.at(x >> 8, y >> 8) != Ground::Water);
        if may(p.x + mx, p.y) {
            p.x += mx;
        }
        if may(p.x, p.y + my) {
            p.y += my;
        }
        p.walked = p.walked.wrapping_add(1);
        self.players[seat] = p;
    }

    /// Whether a player stands within `by` pixels of some tiles.
    fn beside(&self, seat: usize, r: Rect, by: i32) -> bool {
        let (x, y) = self.players[seat].px();
        x >= r.x * 16 - by && y >= r.y * 16 - by && x <= (r.x + r.w) * 16 + by && y <= (r.y + r.h) * 16 + by
    }

    /// What A buys here; a belt is what it lays when there is nothing to buy.
    pub fn offer(&self, seat: usize) -> Option<Offer> {
        let isle = self.island();
        let at = self.players[seat].tile();
        if self.at(at.0, at.1) == Ground::Dock {
            return Some(Offer::Sail);
        }
        if let Some(i) = isle.pad(at).filter(|&i| !self.works[i].built) {
            return Some(Offer::Machine(i));
        }
        if let Some(home) = isle.home {
            if !self.shop && self.beside(seat, isle.stand, 9) {
                return Some(Offer::Shop);
            }
            if self.shop && self.beside(seat, home, 9) {
                return Some(Offer::Home);
            }
        }
        self.can_lay(at).then_some(Offer::Belt)
    }

    pub fn price(&self, offer: Offer) -> u32 {
        match offer {
            Offer::Machine(i) => self.island().machine_price(i),
            Offer::Belt => self.island().belt_price(),
            Offer::Sail => self.island().fare,
            Offer::Shop => SHOP_PRICE,
            Offer::Home => HOME_PRICE,
        }
    }

    /// Whether A would do it now.
    pub fn affords(&self, offer: Offer) -> bool {
        self.money >= self.price(offer) && (offer != Offer::Sail || self.sold >= self.island().goal)
    }

    fn buy(&mut self, seat: usize) -> bool {
        let Some(offer) = self.offer(seat).filter(|&o| o != Offer::Belt && self.affords(o)) else { return false };
        self.money -= self.price(offer);
        match offer {
            Offer::Machine(i) => {
                self.works[i].built = true;
                let m = &self.island().machines[i];
                self.set(m.x, m.y, Ground::Solid);
            }
            Offer::Sail => self.phase = Phase::Sail(0),
            Offer::Shop => self.open_shop(),
            Offer::Home => self.phase = Phase::MoveIn(0),
            Offer::Belt => {}
        }
        true
    }

    pub fn open_shop(&mut self) {
        self.shop = true;
        for (i, &(x, y)) in self.island().tables.iter().enumerate() {
            self.block(Rect { x, y, w: 2, h: 1 });
            self.guests[i] = Guest { mood: Mood::Away, t: 20 + 45 * i as u16, look: i as u8 };
        }
    }

    /// Where a guest is, in pixels, and the way they look: up the path, then along to their table.
    pub fn guest_at(&self, i: usize) -> (i32, i32, usize) {
        let (seat, door, up, far) = self.guest_way(i);
        let g = &self.guests[i];
        let gone = match g.mood {
            Mood::Coming => g.t as i32,
            Mood::Going => far - g.t as i32,
            _ => return (seat.0, seat.1, 2),
        };
        let going = g.mood == Mood::Going;
        if gone < up {
            (door, ROAD - gone, if going { 2 } else { 0 })
        } else {
            let right = seat.0 > door;
            (door + (gone - up) * if right { 1 } else { -1 }, seat.1, if right != going { 1 } else { 3 })
        }
    }

    /// A guest's place behind the table, the door's x, and how far it is up the path and in all.
    fn guest_way(&self, i: usize) -> ((i32, i32), i32, i32, i32) {
        let (x, y) = self.island().tables[i];
        let (seat, door) = ((x * 16 + 16, y * 16 - 1), self.island().door());
        (seat, door, ROAD - seat.1, ROAD - seat.1 + (seat.0 - door).abs())
    }

    fn host(&mut self) {
        if !self.shop {
            return;
        }
        for i in 0..self.island().tables.len() {
            let far = self.guest_way(i).3 as u16;
            let g = &mut self.guests[i];
            match g.mood {
                Mood::Waiting => {}
                Mood::Coming | Mood::Going => {
                    g.t += 1;
                    if g.t >= far {
                        *g = if g.mood == Mood::Coming {
                            Guest { mood: Mood::Waiting, ..*g }
                        } else {
                            Guest { mood: Mood::Away, t: 30 + (self.tick % 90) as u16, look: g.look.wrapping_add(TABLES as u8 + 1) }
                        };
                    }
                }
                Mood::Away | Mood::Eating => {
                    g.t = g.t.saturating_sub(1);
                    if g.t == 0 {
                        g.mood = if g.mood == Mood::Away { Mood::Coming } else { Mood::Going };
                    }
                }
            }
        }
    }

    /// A pie for the guest a player has walked up to.
    fn serve(&mut self, seat: usize) -> bool {
        let Some(k) = self.players[seat].held().iter().rposition(|&h| h == Item::Pie).filter(|_| self.shop) else { return false };
        let tables = self.island().tables;
        let waits = |&i: &usize| self.guests[i].mood == Mood::Waiting && self.beside(seat, Rect { x: tables[i].0, y: tables[i].1, w: 2, h: 1 }, 9);
        let Some(i) = (0..tables.len()).find(waits) else { return false };
        self.players[seat].give(k);
        self.guests[i].mood = Mood::Eating;
        self.guests[i].t = EAT;
        self.earn(Item::Pie, tables[i].0 * 16 + 6, tables[i].1 * 16 - 22);
        true
    }

    /// The stand buys everything. The shop puts pies on its counter, and has no room for more
    /// when that is full.
    pub(crate) fn deliver(&mut self, item: Item) -> bool {
        if !self.shop || item != Item::Pie {
            self.sell(item);
            return true;
        }
        let room = self.counter < COUNTER;
        self.counter += room as u8;
        room
    }

    pub fn needs(&self, m: usize) -> &'static [(Item, u8)] {
        self.island().machines[m].make.needs(self.level)
    }

    /// How many more of a thing a machine takes.
    pub fn room(&self, m: usize, item: Item) -> u8 {
        let need = self.needs(m).iter().find(|n| n.0 == item).map_or(0, |n| n.1);
        if self.works[m].built { (need * ROUNDS).saturating_sub(self.works[m].have[item as usize]) } else { 0 }
    }

    /// Whether a belt carries off what lies on a tile.
    fn carried_off(&self, at: (i32, i32)) -> bool {
        (0..4).any(|d| self.belt(next(at, d)).is_some_and(|b| b.dir != back(d) && b.over == NOWHERE))
    }
    pub fn patch_runs(&self, s: usize) -> bool {
        let s = &self.island().sources[s];
        self.carried_off((s.x, s.y)) || self.carried_off((s.x + 1, s.y))
    }
    pub fn machine_runs(&self, m: usize) -> bool {
        self.ways_out(m).any(|(_, at, _)| self.sends(m, at))
    }

    /// Whether a machine puts what it makes on a belt beside it: only where the other end has use
    /// for it, and no flour between the pies of the oven next door.
    fn sends(&self, m: usize, at: (i32, i32)) -> bool {
        let isle = self.island();
        let goods = |k: usize| isle.machines[k].make.makes();
        let sold = |item: Item| matches!(item, Item::Pie | Item::Box);
        let next_door = |w: u8| {
            let stone = next(at, back(w));
            isle.pad(stone).is_some_and(|k| k != m && self.works[k].built && sold(goods(k)) && self.starts_at(stone, w) && self.takes(at, goods(k)))
        };
        self.takes(at, goods(m)) && (sold(goods(m)) || !(0..4).any(next_door))
    }

    /// The belts that lead away from a machine, each with its number and the side it lies on:
    /// those on the stone, then the lines that start beside it.
    fn ways_out(&self, m: usize) -> impl Iterator<Item = (u8, (i32, i32), u8)> + '_ {
        let m = &self.island().machines[m];
        (0..4).map(|side| ((m.x, m.y), side)).chain(m.rim()).zip(0..).filter_map(|((from, side), n)| {
            let at = next(from, side);
            let leaves = self.belt(at).is_some_and(|b| b.dir != back(side) && b.over == NOWHERE);
            (leaves && (n < 4 || self.starts_at(from, side))).then_some((n, at, side))
        })
    }

    /// Everything a player does by walking up to it. What belts carry off is left to them.
    fn touch(&mut self, seat: usize, building: bool) {
        let isle = self.island();
        self.players[seat].hand = self.players[seat].hand.saturating_sub(1);
        if self.players[seat].hand > 0 || (building && !isle.shown) {
            return;
        }
        if self.serve(seat) {
            return;
        }
        if self.beside(seat, isle.stand, 9) {
            // Pies come out at the front of the shop, and go in on its other sides.
            let front = self.shop && isle.yard(self.players[seat].tile().1);
            let pies = !self.shop || (!front && self.counter < COUNTER);
            if let Some(k) = self.players[seat].held().iter().rposition(|&h| h != Item::Pie || pies) {
                let item = self.players[seat].give(k);
                self.deliver(item);
                return;
            }
            if front && self.counter > 0 && self.players[seat].n < CARRY {
                self.counter -= 1;
                self.players[seat].take(Item::Pie);
                return;
            }
        }
        for (i, m) in isle.machines.iter().enumerate() {
            if !self.works[i].built || !self.beside(seat, Rect { x: m.x - 1, y: m.y - 1, w: 3, h: 3 }, 4) {
                continue;
            }
            if let Some(k) = self.players[seat].held().iter().rposition(|&h| self.room(i, h) > 0) {
                let item = self.players[seat].give(k);
                self.works[i].have[item as usize] += 1;
                return;
            }
            if self.works[i].out > 0 && self.players[seat].n < CARRY && !self.machine_runs(i) {
                self.works[i].out -= 1;
                self.players[seat].take(m.make.makes());
                return;
            }
        }
        if self.players[seat].n == CARRY {
            return;
        }
        for (i, s) in isle.sources.iter().enumerate() {
            if self.patches[i].pile > 0 && self.beside(seat, Rect { x: s.x, y: s.y, w: 2, h: 1 }, 5) && !self.patch_runs(i) {
                self.patches[i].pile -= 1;
                self.players[seat].take(s.item);
                return;
            }
        }
        // What waits at the open end of a belt can be carried on from there.
        if building {
            return;
        }
        let (x, y) = self.players[seat].tile();
        for at in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (x + i, y + j))) {
            if !self.beside(seat, Rect { x: at.0, y: at.1, w: 1, h: 1 }, 4) {
                continue;
            }
            if let Some(item) = self.waiting(at) {
                self.pick_waiting(at);
                self.players[seat].take(item);
                return;
            }
        }
    }

    pub fn worth(&self, item: Item) -> u32 {
        let pie = self.island().pie;
        // Raw goods rise half as fast as prices: a way out for an empty purse, never better than pies.
        let raw = |base: u32| base * (100 + self.island().prices) / 200;
        match item {
            Item::Apple => raw(5),
            Item::Peeled => raw(6),
            Item::Wheat => raw(2),
            Item::Flour => raw(4),
            Item::Log => raw(3),
            Item::Pie => pie * if self.shop { SHOP_TIMES } else { 1 },
            Item::Box => pie * BOX_WORTH,
        }
    }

    fn sell(&mut self, item: Item) {
        let r = self.island().stand;
        let k = self.pops.iter().filter(|p| p.left > 0 && p.amount > 0).count() as i32 % 3;
        self.earn(item, r.x * 16 + r.w * 8 - 22 + k * 15, r.y * 16 - 10);
    }

    pub(crate) fn earn(&mut self, item: Item, x: i32, y: i32) {
        let amount = self.worth(item);
        self.money += amount;
        let pies = match item {
            Item::Pie => 1,
            Item::Box => BOXED as u32,
            _ => 0,
        };
        self.sold += pies;
        self.pies_sold += pies;
        self.pop(amount, x, y);
    }

    pub(crate) fn pop(&mut self, amount: u32, x: i32, y: i32) {
        let oldest = (0..POPS).min_by_key(|&i| self.pops[i].left).unwrap_or(0);
        self.pops[oldest] = Pop { amount, x, y, left: POP };
    }

    /// Trees and fields give, and load the belts beside them in turn.
    fn grow(&mut self) {
        for (i, s) in self.island().sources.iter().enumerate() {
            let p = &mut self.patches[i];
            if p.pile >= PILE {
                p.grow = 0;
            } else {
                p.grow += 1;
                if p.grow == grow_time(s.item) {
                    p.grow = 0;
                    p.pile += 1;
                }
            }
            for k in 1..=8 {
                let side = (self.patches[i].turn + k) % 8;
                if self.patches[i].pile > 0 && self.hand_out((s.x + side as i32 / 4, s.y), side % 4, s.item, -128) {
                    self.patches[i].pile -= 1;
                    self.patches[i].turn = side;
                    break;
                }
            }
        }
    }

    /// Puts something on the belt on one side of a tile, when that leads away and has room.
    fn hand_out(&mut self, from: (i32, i32), side: u8, item: Item, start: i16) -> bool {
        let at = next(from, side);
        self.belt(at).is_some_and(|b| b.dir != back(side)) && self.wanted(at, item) > 0 && self.load(at, item, side, start)
    }

    fn work(&mut self) {
        for (i, m) in self.island().machines.iter().enumerate() {
            if !self.works[i].built {
                continue;
            }
            let needs = self.needs(i);
            // With a belt to take them there is no need to stack them up.
            let shelf = if self.machine_runs(i) { 2 } else { SHELF };
            let w = &mut self.works[i];
            if w.busy > 0 {
                w.busy -= 1;
                w.out += (w.busy == 0) as u8;
            }
            let ready = needs.iter().all(|n| w.have[n.0 as usize] >= n.1);
            if w.busy == 0 && w.out < shelf && ready {
                for n in needs {
                    w.have[n.0 as usize] -= n.1;
                }
                w.busy = m.make.time();
            }
            let waits = w.busy == 0 && !ready && needs.iter().any(|n| w.have[n.0 as usize] >= n.1);
            w.starved = if waits { (w.starved + 1).min(STARVED) } else { 0 };
            if self.works[i].out == 0 {
                continue;
            }
            // Each way out in turn, and only what the other end has use for: goods are too dear to fall off.
            let (item, turn) = (m.make.makes(), self.works[i].turn);
            let ready = self.ways_out(i).filter(|&(_, at, _)| self.sends(i, at) && self.wanted(at, item) > 0 && self.has_room(at, -64));
            if let Some((n, at, side)) = ready.min_by_key(|w| (w.0 + 15 - turn) % 16) {
                self.load(at, item, side, -64);
                self.works[i].out -= 1;
                self.works[i].turn = n;
            }
        }
    }

    /// The first thing a machine lacks for its next round.
    pub fn lacks(&self, m: usize) -> Option<Item> {
        self.needs(m).iter().find(|n| self.works[m].have[n.0 as usize] < n.1).map(|n| n.0)
    }

    pub(crate) fn hand_over(&mut self, m: usize, item: Item) -> bool {
        let room = self.room(m, item) > 0;
        self.works[m].have[item as usize] += room as u8;
        room
    }
}
