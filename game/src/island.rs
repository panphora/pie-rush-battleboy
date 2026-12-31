//! What an island is made of. The five of them are in `plans.rs`, laid out by tools/route.py.

pub use crate::plans::ISLANDS;
use crate::Item;

pub const COLS: usize = 20;
pub const ROWS: usize = 27;

/// Up, right, down, left. A way is an index into this.
pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// No way at all.
pub const NOWHERE: u8 = 4;

pub const fn back(way: u8) -> u8 {
    (way + 2) % 4
}

pub fn next((x, y): (i32, i32), way: u8) -> (i32, i32) {
    let d = DIRS[way as usize % 4];
    (x + d.0, y + d.1)
}

pub fn way(ch: u8) -> u8 {
    match ch {
        b'U' => 0,
        b'R' => 1,
        b'D' => 2,
        _ => 3,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Make {
    Oven,
    Mill,
    Peeler,
    Wood,
    Packer,
}

/// A 3x3 stone pad around a tile. The machine stands on the middle one. A belt that touches the
/// pad connects to it; belts can also lie on the four tiles beside the middle.
pub struct Machine {
    pub make: Make,
    pub x: i32,
    pub y: i32,
}

impl Machine {
    /// The stones along the edge of the pad, each with the side it looks out on.
    pub fn rim(&self) -> impl Iterator<Item = ((i32, i32), u8)> + '_ {
        (0..12).map(|n| {
            let (side, along) = (n / 3, n % 3 - 1);
            let (d, e) = (DIRS[side as usize], DIRS[(side as usize + 1) % 4]);
            ((self.x + d.0 + e.0 * along, self.y + d.1 + e.1 * along), side as u8)
        })
    }
}

/// A tree or a wheat field: goods land on two dirt tiles, this one and the one right of it.
pub struct Source {
    pub item: Item,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn has(&self, (x, y): (i32, i32)) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// A line of belts, as its first tile and the way out of each.
pub struct Trail {
    pub x: i32,
    pub y: i32,
    pub ways: &'static [u8],
}

impl Trail {
    pub fn tile(&self, n: usize) -> (i32, i32) {
        self.ways[..n].iter().fold((self.x, self.y), |at, &c| next(at, way(c)))
    }
}

/// What to build, in an order that starts to earn early.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Machine(usize),
    Trail(usize),
    Shop,
    Home,
}

pub struct Island {
    pub fare: u32,
    /// What machines and belts cost here, in percent of the first island.
    pub prices: u32,
    /// Pies to sell before the raft leaves.
    pub goal: u32,
    /// What a pie sells for.
    pub pie: u32,
    /// The trails are printed on the ground, and belts go only there.
    pub shown: bool,
    /// The first and last land tile of each row; (1, 0) is all water.
    pub land: [(u8, u8); ROWS],
    pub sources: &'static [Source],
    pub machines: &'static [Machine],
    pub pines: &'static [(i32, i32)],
    pub stand: Rect,
    pub home: Option<Rect>,
    /// The top left one of the dock's 2x2 tiles; the raft lies below it.
    pub dock: Option<(i32, i32)>,
    /// Where guests eat once the shop is open: the left one of a table's two tiles.
    pub tables: &'static [(i32, i32)],
    pub trails: &'static [Trail],
    pub build: &'static [Step],
}

impl Island {
    pub fn machine_price(&self, m: usize) -> u32 {
        self.machines[m].make.price() * self.prices / 100
    }
    pub fn belt_price(&self) -> u32 {
        crate::BELT_PRICE * self.prices / 100
    }
    pub fn bridge_price(&self) -> u32 {
        crate::BRIDGE_PRICE * self.prices / 100
    }
    pub fn is_land(&self, x: i32, y: i32) -> bool {
        y >= 0 && y < ROWS as i32 && {
            let (a, b) = self.land[y as usize];
            x >= a as i32 && x <= b as i32
        }
    }
    pub fn is_sand(&self, x: i32, y: i32) -> bool {
        // The last farm goes on past the edge of the screen.
        self.dock.is_some() && self.is_land(x, y) && (-1..=1).any(|j| (-1..=1).any(|i| !self.is_land(x + i, y + j)))
    }
    /// The ground before the shop is for its guests, and belts keep off it.
    pub fn yard(&self, y: i32) -> bool {
        self.home.is_some() && y >= self.stand.y + self.stand.h
    }
    /// The middle of the shop's door and of the path to it, in pixels.
    pub fn door(&self) -> i32 {
        self.stand.x * 16 + 56
    }
    pub fn machine_at(&self, at: (i32, i32)) -> Option<usize> {
        self.machines.iter().position(|m| (m.x, m.y) == at)
    }
    /// The machine whose pad a tile belongs to.
    pub fn pad(&self, (x, y): (i32, i32)) -> Option<usize> {
        self.machines.iter().position(|m| (m.x - x).abs() <= 1 && (m.y - y).abs() <= 1)
    }
    pub fn patch(&self, (x, y): (i32, i32)) -> Option<usize> {
        self.sources.iter().position(|s| s.y == y && (s.x == x || s.x + 1 == x))
    }
}
