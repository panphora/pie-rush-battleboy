//! Draws a [`Game`] into a 320x480 frame of palette indices. The island is drawn once; everything
//! written stands at both ends, the second time turned round for seat 2.

use crate::art::{self, dress, ink, Art, CLEAR};
use crate::belts::{place, Belt, TILE};
use crate::island::{back, next, Make, COLS, DIRS, NOWHERE, ROWS};
use crate::{grow_time, sail_time, Game, Item, Mood, Offer, Phase, Player, HOME_PRICE, POP, SHOP_PRICE, STARVED};

pub use crate::art::PALETTE;

pub const W: usize = 320;
pub const H: usize = 480;
/// The strips above and below the island hold what each player reads.
const STRIP: i32 = 24;

const WATER: u8 = ink(b'A');
const FOAM: u8 = ink(b'B');
const SAND: u8 = ink(b'C');
const GRASS: [u8; 2] = [ink(b'E'), ink(b'F')];
const SHADE: u8 = ink(b'G');
const TRAIL: u8 = ink(b'H');
const DIRT: u8 = ink(b'I');
const DIRT_DOT: u8 = ink(b'J');
const NAVY: u8 = ink(b'K');
const CREAM: u8 = ink(b'L');
const STONE: u8 = ink(b'V');
const STONE_DOT: u8 = ink(b'W');
const SOOT: u8 = ink(b'f');
const DIM: u8 = ink(b'i');
const BELT: u8 = ink(b'2');
const BELT_SHADE: u8 = ink(b'3');
const BELT_RIM: u8 = ink(b'4');
const GOLD: u8 = ink(b'5');
const WOOD: u8 = ink(b'I');
const WOOD_LIT: u8 = ink(b'n');
const WOOD_DARK: u8 = ink(b'M');
const AWNING: u8 = ink(b'R');
const HAIR: [[u8; 2]; 5] = [[b'1', b'/'], [b'v', b'I'], [b'`', b'K'], [b'[', b'i'], [b'd', b'J']];
const SHIRT: [[u8; 2]; 6] = [[b'5', b'*'], [b'G', b'Z'], [b'D', b'@'], [b'd', b'J'], [b'B', b'h'], [b'^', b'r']];
const SEAT: [u8; 2] = [ink(b'6'), ink(b'7')];

/// 5x7 letters, a byte a row, the leftmost dot in bit 4.
fn glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [14, 17, 16, 16, 16, 17, 14],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [14, 17, 16, 23, 17, 17, 14],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 21, 19, 17, 17, 17],
        b'O' | b'0' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 30, 1, 1, 17, 14],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'$' => [4, 15, 20, 14, 5, 30, 4],
        b'!' => [4, 4, 4, 4, 4, 0, 4],
        b':' => [0, 4, 4, 0, 4, 4, 0],
        b'.' => [0, 0, 0, 0, 0, 12, 12],
        b',' => [0, 0, 0, 0, 12, 4, 8],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        _ => [0; 7],
    }
}

/// A short line of text put together without an allocator.
struct Words {
    buf: [u8; 26],
    n: usize,
}

impl Words {
    fn new(s: &str) -> Self {
        Words { buf: [0; 26], n: 0 }.and(s)
    }
    fn and(mut self, s: &str) -> Self {
        for &b in s.as_bytes() {
            self.buf[self.n] = b;
            self.n += 1;
        }
        self
    }
    fn num(self, v: u32) -> Self {
        self.digits(v, 1)
    }
    fn digits(mut self, mut v: u32, least: usize) -> Self {
        let mut d = [0u8; 10];
        let mut k = 0;
        while v > 0 || k < least {
            d[k] = b'0' + (v % 10) as u8;
            v /= 10;
            k += 1;
        }
        for i in (0..k).rev() {
            self.buf[self.n] = d[i];
            self.n += 1;
        }
        self
    }
    fn get(&self) -> &[u8] {
        &self.buf[..self.n]
    }
}

struct Canvas<'a> {
    px: &'a mut [u8],
    /// Turn everything half round, for seat 2.
    turned: bool,
}

impl Canvas<'_> {
    fn at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 { CLEAR } else { self.px[y as usize * W + x as usize] }
    }
    fn dot(&mut self, x: i32, y: i32, c: u8) {
        let (x, y) = if self.turned { (W as i32 - 1 - x, H as i32 - 1 - y) } else { (x, y) };
        if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
            self.px[y as usize * W + x as usize] = c;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        let (x, y) = if self.turned { (W as i32 - x - w, H as i32 - y - h) } else { (x, y) };
        let (x0, x1) = (x.max(0), (x + w).min(W as i32));
        if x0 >= x1 {
            return;
        }
        for yy in y.max(0)..(y + h).min(H as i32) {
            let row = yy as usize * W;
            self.px[row + x0 as usize..row + x1 as usize].fill(c);
        }
    }
    fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u8) {
        // Half a pixel wider than asked, so the four ends are flat and not a single dot.
        let (a, b) = (2 * rx + 1, 2 * ry + 1);
        for j in -ry..=ry {
            for i in -rx..=rx {
                if 4 * (i * i * b * b + j * j * a * a) < a * a * b * b {
                    self.dot(cx + i, cy + j, c);
                }
            }
        }
    }
    fn art(&mut self, art: Art, x: i32, y: i32, scale: i32, flip: bool, color: impl Fn(u8, usize) -> u8) {
        for (v, row) in art.iter().enumerate() {
            for (u, &ch) in row.iter().enumerate() {
                let c = color(ch, v);
                if c != CLEAR {
                    let u = if flip { row.len() - 1 - u } else { u } as i32;
                    if scale == 1 {
                        self.dot(x + u, y + v as i32, c);
                    } else {
                        self.rect(x + u * scale, y + v as i32 * scale, scale, scale, c);
                    }
                }
            }
        }
    }
    fn plain(&mut self, art: Art, x: i32, y: i32) {
        self.art(art, x, y, 1, false, |ch, _| ink(ch));
    }
    fn item(&mut self, item: Item, cx: i32, cy: i32) {
        let art = match item {
            Item::Apple => art::APPLE,
            Item::Peeled => art::PEELED,
            Item::Wheat => art::WHEAT,
            Item::Flour => art::FLOUR,
            Item::Log => art::LOG,
            Item::Pie => art::PIE,
            Item::Box => art::BOX,
        };
        self.plain(art, cx - art[0].len() as i32 / 2, cy - art.len() as i32 / 2 - 1);
    }
    fn text(&mut self, x: i32, y: i32, scale: i32, c: u8, s: &[u8]) {
        for (i, &ch) in s.iter().enumerate() {
            for (row, bits) in glyph(ch).into_iter().enumerate() {
                for col in (0..5).filter(|b| bits >> (4 - b) & 1 == 1) {
                    self.rect(x + (i as i32 * 6 + col) * scale, y + row as i32 * scale, scale, scale, c);
                }
            }
        }
    }
    fn centred(&mut self, y: i32, scale: i32, c: u8, s: &[u8]) {
        self.text((W as i32 - (s.len() as i32 * 6 - 1) * scale) / 2, y, scale, c, s);
    }
    fn button(&mut self, cx: i32, cy: i32, letter: &[u8]) {
        self.oval(cx, cy, 8, 8, GOLD);
        self.text(cx - 2, cy - 3, 1, NAVY, letter);
        self.text(cx - 1, cy - 3, 1, NAVY, letter);
    }
    fn headline(&mut self, y: i32, scale: i32, s: &[u8]) {
        let x = (W as i32 - (s.len() as i32 * 6 - 1) * scale) / 2;
        self.text(x, y + scale / 2 + 1, scale, NAVY, s);
        self.text(x, y, scale, GOLD, s);
    }
}

pub fn draw(g: &Game, px: &mut [u8]) {
    px.fill(WATER);
    let mut c = Canvas { px, turned: false };
    match g.phase {
        Phase::Title => title(&mut c, g),
        Phase::Play if g.paused => help(&mut c, g),
        Phase::Play | Phase::MoveIn(_) => {
            island(&mut c, g);
            both(&mut c, |c, seat| strip(c, g, seat));
        }
        Phase::Sail(t) => sail(&mut c, g, t),
        Phase::Won => won(&mut c, g),
    }
}

fn both(c: &mut Canvas, mut f: impl FnMut(&mut Canvas, usize)) {
    for seat in 0..2 {
        c.turned = seat == 1;
        f(c, seat);
    }
    c.turned = false;
}

fn strip(c: &mut Canvas, g: &Game, seat: usize) {
    let y = H as i32 - STRIP;
    c.rect(0, y, W as i32, STRIP, NAVY);
    c.rect(0, y, W as i32, 2, SEAT[seat]);
    c.text(8, y + 7, 2, CREAM, Words::new("$").num(g.money).get());
    let p = &g.players[seat];
    let laid = || g.belts.iter().flatten().flatten().count();
    // Belts can go nearly anywhere on the later islands, so they are only offered to begin with.
    let offer = g.offer(seat).filter(|&o| o != Offer::Belt || g.island().shown || p.a_was || laid() < 3);
    let lifts = offer.is_none() && !g.island().shown && p.walked == 0 && g.belt(p.tile()).is_some();
    let short = offer == Some(Offer::Sail) && g.sold < g.island().goal;
    let (words, color, button): (Words, u8, &[u8]) = if let Phase::MoveIn(_) = g.phase {
        (Words::new("HOME AT LAST"), GOLD, b"")
    } else if let (Some(o), false) = (offer, short) {
        let name = match o {
            Offer::Machine(k) => Words::new(name(g.island().machines[k].make)),
            Offer::Belt => Words::new("BELT"),
            Offer::Sail => Words::new("SAIL"),
            Offer::Shop => Words::new("THE SHOP"),
            Offer::Home => Words::new("THE HOME"),
        };
        let can = g.affords(o);
        (name.and(" $").num(g.price(o)), if can { CREAM } else { DIM }, if can { b"A" } else { b"" })
    } else if lifts {
        (Words::new("TAKE BACK"), CREAM, b"B")
    } else {
        let goal = |name: &str, price: u32| (Words::new(name).num(price), if g.money >= price { GOLD } else { CREAM });
        let (words, color) = match g.island().home {
            Some(_) if g.shop => goal("HOME $", HOME_PRICE),
            Some(_) => goal("SHOP $", SHOP_PRICE),
            None if g.sold < g.island().goal => (Words::new("PIES ").num(g.sold).and("/").num(g.island().goal), CREAM),
            // What the next island takes to get going, before the raft is worth boarding.
            None if g.money < g.island().fare + g.nest() => goal("SAVE $", g.island().fare + g.nest()),
            None => goal("RAFT $", g.island().fare),
        };
        (words, color, b"")
    };
    let x = W as i32 - 7 - words.n as i32 * 12;
    c.text(x, y + 7, 2, color, words.get());
    if !button.is_empty() {
        c.button(x - 14, y + 13, button);
    }
}

fn name(make: Make) -> &'static str {
    match make {
        Make::Oven => "OVEN",
        Make::Mill => "MILL",
        Make::Peeler => "PEELER",
        Make::Wood => "SAW",
        Make::Packer => "PACKING",
    }
}

fn small(c: &mut Canvas, cx: i32, y: i32, color: u8, s: &[u8]) {
    c.text(cx - (s.len() as i32 * 6 - 1) / 2, y, 1, color, s);
}

fn island(c: &mut Canvas, g: &Game) {
    ground(c, g);
    let isle = g.island();
    if let Some((dx, dy)) = isle.dock {
        c.plain(art::RAFT, dx * 16 - 7, STRIP + dy * 16 + 34);
        c.plain(art::DOCK, dx * 16 - 1, STRIP + dy * 16 - 1);
    }
    for (i, (m, w)) in isle.machines.iter().zip(&g.works).enumerate() {
        let (px, py) = (m.x * 16 - 16, STRIP + m.y * 16 - 16);
        c.plain(art::SLAB, px, py);
        if !w.built {
            // What stands here one day: its name, what it makes and its price.
            c.rect(px + 3, py + 4, 42, 40, STONE);
            small(c, px + 24, py + 6, NAVY, name(m.make).as_bytes());
            c.item(m.make.makes(), px + 24, py + 25);
            small(c, px + 24, py + 35, NAVY, Words::new("$").num(isle.machine_price(i)).get());
        }
    }
    printed(c, g);
    let tiles = || (0..ROWS as i32).flat_map(|y| (0..COLS as i32).map(move |x| (x, y))).filter_map(|at| g.belt(at).map(|b| (at, b)));
    tiles().for_each(|(at, b)| belt(c, g, at, b));
    tiles().for_each(|(at, b)| riders(c, g, at, b, 0));
    tiles().filter(|(_, b)| b.over != NOWHERE).for_each(|(at, b)| bridge(c, at, b.over));
    tiles().for_each(|(at, b)| riders(c, g, at, b, 1));
    for (p, s) in g.patches.iter().zip(isle.sources) {
        for n in 0..p.pile as usize {
            let (i, j) = PILE[n];
            c.item(s.item, s.x * 16 + i, STRIP + s.y * 16 + j);
        }
    }
    aims(c, g);
    standing(c, g);
    for p in g.pops.iter().filter(|p| p.left > 0) {
        let up = (POP - p.left) as i32 / 2;
        let (x, y) = (p.x, STRIP + p.y - up);
        if p.amount == 0 {
            let r = 1 + up / 6;
            for (i, j) in [(-5, 0), (4, -2), (0, 3)] {
                c.oval(x + i + i * up / 12, STRIP + p.y + j - up / 3, 4 - r.min(3), 4 - r.min(3), CREAM);
            }
            continue;
        }
        c.plain(art::COIN, x, y);
        let words = Words::new("").num(p.amount);
        c.text(x + 10, y + 1, 1, NAVY, words.get());
        c.text(x + 9, y, 1, CREAM, words.get());
    }
    arrows(c, g);
}

/// Points at what the money is enough for: the next part of the plan, or the raft.
fn arrows(c: &mut Canvas, g: &Game) {
    let isle = g.island();
    let bob = [0, 1, 2, 1][(g.tick / 10 % 4) as usize];
    for (i, m) in isle.machines.iter().enumerate() {
        if !g.works[i].built && g.money >= isle.machine_price(i) {
            c.plain(art::ARROW, m.x * 16 + 4, STRIP + m.y * 16 - 27 + bob);
        }
    }
    if let Some((x, y)) = isle.dock.filter(|_| g.affords(Offer::Sail) && g.money >= isle.fare + g.nest()) {
        c.plain(art::ARROW, x * 16 + 12, STRIP + y * 16 - 14 + bob);
    }
    let carried = || g.players.iter().any(|p| p.held().contains(&Item::Pie));
    if g.counter > 0 && g.guests.iter().any(|w| w.mood == Mood::Waiting) && !carried() {
        // Pies for the guests, at the front of the shop.
        c.plain(art::ARROW, isle.stand.x * 16 + 21, STRIP + (isle.stand.y + isle.stand.h) * 16 - 38 + bob);
    }
    if let Some(home) = isle.home.filter(|_| g.phase == Phase::Play) {
        let (r, up) = if g.shop { (home, 95) } else { (isle.stand, 108) };
        if g.money >= if g.shop { HOME_PRICE } else { SHOP_PRICE } {
            c.plain(art::ARROW, r.x * 16 + r.w * 8 - 4, STRIP + (r.y + r.h) * 16 - up + bob);
        }
    }
}

/// Where each apple of a pile lies on its two dirt tiles.
const PILE: [(i32, i32); 5] = [(6, 6), (16, 5), (26, 7), (11, 13), (21, 13)];

fn ground(c: &mut Canvas, g: &Game) {
    let isle = g.island();
    for y in 0..ROWS as i32 {
        let (a, b) = isle.land[y as usize];
        if a <= b {
            let (x, w) = (a as i32 * 16, (b - a + 1) as i32 * 16);
            c.rect(x - 2, STRIP + y * 16 - 3, w + 4, 22, FOAM);
            c.rect(x - 3, STRIP + y * 16 - 2, w + 6, 20, FOAM);
        }
    }
    for y in 0..ROWS as i32 {
        let (a, b) = isle.land[y as usize];
        for x in a as i32..=b as i32 {
            let color = if isle.is_sand(x, y) { SAND } else { GRASS[(x + y) as usize % 2] };
            c.rect(x * 16, STRIP + y * 16, 16, 16, color);
        }
    }
    if isle.home.is_some() {
        // The path up to the shop from the road below the screen.
        let (door, top) = (isle.door(), STRIP + (isle.stand.y + isle.stand.h) * 16);
        c.rect(isle.stand.x * 16 + 2, top, isle.stand.w * 16 - 4, 9, SAND);
        c.rect(door - 15, top, 30, H as i32, SAND);
        for n in 0..9 {
            c.rect(door - 11 + n * 7 % 22, top + 5 + n * 11, 2, 1, WOOD_LIT);
        }
    }
    for s in isle.sources {
        let (px, py) = (s.x * 16, STRIP + s.y * 16);
        if s.item == Item::Apple {
            c.oval(px + 16, py - 3, 13, 5, SHADE);
        }
        c.rect(px, py, 32, 16, DIRT);
        for (i, j) in [(3, 11), (8, 3), (14, 12), (20, 8), (25, 3), (28, 12)] {
            c.rect(px + i, py + j, 1 + i % 2, 1, DIRT_DOT);
        }
    }
}

/// The square a player would lay a belt on, where they choose it themselves.
fn aims(c: &mut Canvas, g: &Game) {
    for (seat, p) in g.players.iter().enumerate() {
        if !g.island().shown && g.offer(seat) == Some(Offer::Belt) && g.affords(Offer::Belt) {
            let (x, y) = (p.tile().0 * 16, STRIP + p.tile().1 * 16);
            for (i, j, w, h) in [(0, 0, 16, 1), (0, 15, 16, 1), (0, 0, 1, 16), (15, 0, 1, 16)] {
                c.rect(x + i, y + j, w, h, SEAT[seat]);
            }
        }
    }
}

/// The dotted trails of the first islands, where no belt lies yet.
fn printed(c: &mut Canvas, g: &Game) {
    let isle = g.island();
    if !isle.shown {
        return;
    }
    for trail in isle.trails {
        for n in 0..trail.ways.len() {
            let (at, w) = (trail.tile(n), crate::island::way(trail.ways[n]));
            if g.belt(at).is_some() || isle.pad(at).is_some() {
                continue; // a belt that touches the stone is enough
            }
            let from = if n > 0 { crate::island::way(trail.ways[n - 1]) } else { w };
            for (d, f) in [(DIRS[from as usize], -4), (DIRS[w as usize], 4)] {
                let (x, y) = (at.0 * 16 + 8 + d.0 * f, STRIP + at.1 * 16 + 8 + d.1 * f);
                c.rect(x - 2, y - 2, 4, 4, TRAIL);
            }
        }
    }
}

/// The ways other belts lead into a tile, as bits.
fn feeds(g: &Game, at: (i32, i32)) -> u8 {
    (0..4).filter(|&w| g.belt(next(at, back(w))).is_some_and(|b| b.dir == w || b.over == w)).fold(0, |s, w| s | 1 << w)
}

/// The ways a machine hands its goods over to a line that starts beside its stone.
fn handed(g: &Game, at: (i32, i32)) -> u8 {
    let isle = g.island();
    let from = |w: u8| {
        let stone = next(at, back(w));
        isle.pad(stone).is_some_and(|k| g.works[k].built && isle.pad(at) != Some(k)) && g.starts_at(stone, w)
    };
    (0..4).filter(|&w| from(w)).fold(0, |s, w| s | 1 << w)
}

fn belt(c: &mut Canvas, g: &Game, at: (i32, i32), b: &Belt) {
    let (px, py) = (at.0 * 16, STRIP + at.1 * 16);
    let into = (feeds(g, at) | handed(g, at)) & !(1 << back(b.dir)) & if b.over != NOWHERE { !(1 << b.over) } else { 15 };
    // The sides that lead on to a neighbour are open; the others have a rim.
    let mut open = 1u8 << b.dir;
    for w in 0..4 {
        if into >> w & 1 == 1 || (into == 0 && w == b.dir) {
            open |= 1 << back(w);
        }
        if g.branch(at, w) {
            open |= 1 << w;
        }
    }
    for (inset, color) in [(1, BELT_RIM), (3, BELT)] {
        c.rect(px + inset, py + inset, 16 - 2 * inset, 16 - 2 * inset, color);
        for (d, &(dx, dy)) in DIRS.iter().enumerate() {
            if open >> d & 1 == 1 {
                let (w, h) = if dx != 0 { (inset, 16 - 2 * inset) } else { (16 - 2 * inset, inset) };
                let side = |v: i32| if v > 0 { 16 - inset } else if v < 0 { 0 } else { inset };
                c.rect(px + side(dx), py + side(dy), w, h, color);
            }
        }
    }
    if open >> 2 & 1 == 0 {
        let (l, r) = (if open >> 3 & 1 == 1 { 0 } else { 1 }, if open >> 1 & 1 == 1 { 16 } else { 15 });
        c.rect(px + l, py + 14, r - l, 2, BELT_SHADE);
    }
    // An arrow runs along between the things that ride. Every other tile moves in the same frame:
    // that halves what a long empty line sends to the screen.
    let tick = (g.tick + (at.0 + at.1) as u32 % 2) & !1;
    let phase = (tick * 11 % TILE as u32) as i32;
    if b.over != NOWHERE || b.lanes[0].iter().flatten().any(|r| (r.at as i32 - phase).abs() < 150) {
        return;
    }
    let from = if into == 0 || into >> b.dir & 1 == 1 { b.dir } else { into.trailing_zeros() as u8 };
    let d = if phase < 128 { from } else { b.dir };
    let v = DIRS[d as usize];
    let (x, y) = (px + 8 + v.0 * (phase - 128) / 16, py + 8 + v.1 * (phase - 128) / 16);
    for (k, w) in [(-2, 0), (-1, 1), (0, 2), (1, 1)] {
        // Across the way the belt runs, narrower towards the point and the tail.
        for s in -w..=w {
            let (i, j) = [(s, k), (-k, s), (s, -k), (k, s)][d as usize];
            c.dot(x + i, y + j, GOLD);
        }
    }
}

fn riders(c: &mut Canvas, g: &Game, at: (i32, i32), b: &Belt, lane: usize) {
    for r in b.lanes[lane].iter().rev().flatten() {
        let (x, y) = place(at, r, g.exit(b, lane, r));
        c.item(r.item, x, STRIP + y - 3 * lane as i32);
    }
}

/// Planks across a belt, with a rail along both sides.
fn bridge(c: &mut Canvas, (x, y): (i32, i32), over: u8) {
    let (px, py) = (x * 16, STRIP + y * 16);
    let across = over % 2 == 1;
    let mut r = |x: i32, y: i32, w: i32, h: i32, color: u8| if across { c.rect(px + x, py + y, w, h, color) } else { c.rect(px + y, py + x, h, w, color) };
    r(-3, 0, 22, 16, WOOD_DARK);
    r(-2, 1, 20, 14, WOOD);
    for n in 0..5 {
        r(-2 + n * 4, 3, 1, 10, WOOD_DARK);
    }
    r(-2, 1, 20, 2, WOOD_LIT);
    r(-2, 13, 20, 2, WOOD_LIT);
}

/// Whatever stands up is drawn from the back to the front.
fn standing(c: &mut Canvas, g: &Game) {
    #[derive(Clone, Copy)]
    enum Thing {
        Source(usize),
        Pine(i32, i32),
        Machine(usize),
        Stand,
        Home,
        Player(usize),
        Table(usize),
        Guest(usize),
    }
    let isle = g.island();
    let mut all = [(i32::MAX, Thing::Stand); 64];
    let mut n = 0;
    let mut add = |y: i32, t: Thing| {
        all[n] = (y, t);
        n += 1;
    };
    add((isle.stand.y + isle.stand.h) * 16, Thing::Stand);
    if let Some(home) = isle.home {
        add((home.y + home.h) * 16, Thing::Home);
    }
    for (i, s) in isle.sources.iter().enumerate() {
        add(s.y * 16, Thing::Source(i));
    }
    for &(x, y) in isle.pines {
        add(y * 16 + 14, Thing::Pine(x, y));
    }
    for (i, m) in isle.machines.iter().enumerate().filter(|(i, _)| g.works[*i].built) {
        add(m.y * 16 + 14, Thing::Machine(i));
    }
    for (seat, p) in g.players.iter().enumerate() {
        add(p.px().1, Thing::Player(seat));
    }
    for (i, &(_, y)) in isle.tables.iter().enumerate().filter(|_| g.shop) {
        add(y * 16 + 14, Thing::Table(i));
        if g.guests[i].mood != Mood::Away {
            add(g.guest_at(i).1, Thing::Guest(i));
        }
    }
    all[..n].sort_unstable_by_key(|t| t.0);
    let mut seen = [[CLEAR; FIGURE * FIGURE]; 2];
    for (_, thing) in &all[..n] {
        match *thing {
            Thing::Stand => stand(c, g),
            Thing::Home => {
                let Some(r) = isle.home else { continue };
                let lit = g.phase != Phase::Play;
                let art = if lit { art::HOME } else { art::HOME_OLD };
                let (x, y) = (r.x * 16, STRIP + (r.y + r.h) * 16);
                c.plain(art, x, y - art.len() as i32);
                if lit {
                    smoke(c, x + 63, y - 84, g.tick);
                } else {
                    sign(c, x + 40, y - 14, HOME_PRICE);
                }
            }
            Thing::Pine(x, y) => {
                c.oval(x * 16 + 8, STRIP + y * 16 + 13, 9, 3, SHADE);
                c.plain(art::PINE, x * 16 - 6, STRIP + y * 16 - 29);
            }
            Thing::Source(i) => {
                let s = &isle.sources[i];
                let (x, y) = (s.x * 16, STRIP + s.y * 16);
                if s.item == Item::Wheat {
                    c.plain(art::FIELD, x, y - 41);
                    continue;
                }
                c.plain(art::TREE, x - 5, y - 43);
                let p = &g.patches[i];
                if p.grow > 50 {
                    let (sx, sy) = PILE[p.pile as usize % PILE.len()];
                    let fall = (p.grow as i32 - (grow_time(s.item) as i32 - 22)).max(0);
                    c.item(s.item, x + sx, y + sy - 30 + 30 * fall * fall / (22 * 22));
                }
            }
            Thing::Machine(i) => machine(c, g, i),
            Thing::Table(i) => {
                let (x, y) = isle.tables[i];
                table(c, x * 16 + 16, STRIP + y * 16 + 14, g.guests[i].mood == Mood::Eating);
            }
            Thing::Guest(i) => {
                let (x, y, dir) = g.guest_at(i);
                let (guest, walks) = (&g.guests[i], matches!(g.guests[i].mood, Mood::Coming | Mood::Going));
                let p = Player { walked: if walks { guest.t + 1 } else { 0 }, ..still(dir) };
                player(c, &p, 2 + guest.look as usize, x, STRIP + y);
                if guest.mood == Mood::Waiting {
                    bubble(c, x + 13, STRIP + y - 26, Item::Pie);
                }
            }
            Thing::Player(seat) => {
                let (x, y) = g.players[seat].px();
                player(c, &g.players[seat], seat, x, STRIP + y);
                figure(&g.players[seat], |n, i, j| seen[seat][n] = c.at(x + i, STRIP + y + j));
            }
        }
    }
    shine(c, g, &seen);
}

/// Where a player is mostly hidden behind a tree, a roof or a machine, their shape shows through
/// in their color. `seen` is what their dots were when they were drawn.
fn shine(c: &mut Canvas, g: &Game, seen: &[[u8; FIGURE * FIGURE]; 2]) {
    for (seat, p) in g.players.iter().enumerate() {
        let (x, y) = p.px();
        let (mut all, mut gone) = (0, 0);
        let hidden = |c: &Canvas, n: usize, i: i32, j: i32| {
            let now = c.at(x + i, STRIP + y + j);
            let (ox, oy) = g.players[1 - seat].px();
            // Behind the other player nobody is lost.
            let near = (ox - x).abs() < 12 && (0..18).contains(&(oy - y));
            now != seen[seat][n] && !near
        };
        figure(p, |n, i, j| {
            all += 1;
            gone += hidden(c, n, i, j) as i32;
        });
        if gone * 2 > all {
            let mut dots = [false; FIGURE * FIGURE];
            figure(p, |n, i, j| dots[n] = hidden(c, n, i, j));
            figure(p, |n, i, j| if dots[n] {
                c.dot(x + i, STRIP + y + j, SEAT[seat]);
            });
        }
    }
}

/// No side of a player's picture is longer than this.
const FIGURE: usize = 20;

/// The dots of a player's picture without what they carry: a number for each, and where it is from the feet.
fn figure(p: &Player, mut dot: impl FnMut(usize, i32, i32)) {
    for (v, row) in pose(p).iter().enumerate() {
        for (u, _) in row.iter().enumerate().filter(|(_, &ch)| ch != b'.') {
            let i = if p.dir == 3 { row.len() - 1 - u } else { u } as i32;
            dot(v * FIGURE + u, i - 7, v as i32 - 18);
        }
    }
}

fn pose(p: &Player) -> Art {
    let step = if p.walked == 0 { 0 } else { [1, 0, 2, 0][(p.walked / 6 % 4) as usize] };
    match p.dir {
        0 => art::BACK[step],
        2 => art::FRONT[step],
        _ if p.n > 0 => art::SIDE_HOLD[step],
        _ => art::SIDE[step],
    }
}

/// The market stand. On the last island it stands before the empty shop until that is bought.
fn stand(c: &mut Canvas, g: &Game) {
    let r = g.island().stand;
    let (x, y) = (r.x * 16, STRIP + (r.y + r.h) * 16);
    if g.shop {
        c.plain(art::SHOP, x, y - 100);
        for n in 0..g.counter as i32 {
            c.item(Item::Pie, x + 10 + n % 6 * 6, y - 6 - n / 6 * 6);
        }
        return;
    }
    if g.island().home.is_some() {
        c.plain(art::SHOP_OLD, x, y - 98);
        small(c, x + 39, y - 45, CREAM, Words::new("$").num(SHOP_PRICE).get());
    }
    c.plain(art::STAND, x + (r.w - 3) * 8, y - 48);
}

fn sign(c: &mut Canvas, cx: i32, y: i32, price: u32) {
    let words = Words::new("$").num(price);
    let w = words.n as i32 * 6 + 5;
    c.rect(cx - w / 2 - 1, y - 2, w + 2, 13, WOOD_DARK);
    c.rect(cx - w / 2, y - 1, w, 11, CREAM);
    small(c, cx, y + 1, NAVY, words.get());
}

fn machine(c: &mut Canvas, g: &Game, i: usize) {
    let m = &g.island().machines[i];
    let w = &g.works[i];
    let (cx, cy) = (m.x * 16 + 8, STRIP + m.y * 16 + 8);
    // How far left of the middle each picture starts.
    let (art, left) = match m.make {
        Make::Oven => (art::OVEN, 12),
        Make::Mill => (art::MILL, 18),
        Make::Peeler => (art::PEELER, 20),
        Make::Wood => (art::WOOD, 21),
        Make::Packer => (art::TABLE, 21),
    };
    let top = cy + 13 - art.len() as i32;
    if m.make == Make::Oven {
        oven_art(c, cx - left, top, w.busy > 0, g.tick);
    } else {
        // A machine at work shakes a little.
        c.plain(art, cx - left, top + (w.busy > 0 && g.tick / 8 % 2 == 0) as i32);
    }
    for (k, need) in g.needs(i).iter().enumerate() {
        for n in 0..(w.have[need.0 as usize] as i32).min(2) {
            c.item(need.0, cx - 19 + k as i32 * 10, cy + 20 - n * 5);
        }
    }
    for n in 0..w.out as i32 {
        c.item(m.make.makes(), cx + 17, cy + 20 - n * 4);
    }
    if w.busy > 0 && m.make.time() > 40 {
        let k = ((m.make.time() - w.busy) as i32 * 13 / m.make.time() as i32).min(13);
        c.rect(cx - 8, cy + 14, 17, 4, NAVY);
        c.rect(cx - 7, cy + 15, 2 + k, 2, GOLD);
    }
    if let Some(item) = g.lacks(i).filter(|_| w.starved == STARVED) {
        bubble(c, cx, top - 7, item);
    }
}

/// What a machine or a guest asks for.
fn bubble(c: &mut Canvas, x: i32, y: i32, item: Item) {
    c.oval(x, y, 11, 10, NAVY);
    c.oval(x, y, 10, 9, CREAM);
    c.rect(x - 1, y + 10, 3, 3, CREAM);
    c.item(item, x, y + 1);
}

/// A round table in the red and cream of the shop's awning; `y` is where its foot stands.
fn table(c: &mut Canvas, x: i32, y: i32, served: bool) {
    c.oval(x, y, 9, 3, SHADE);
    c.rect(x - 1, y - 8, 3, 8, WOOD_DARK);
    c.oval(x, y - 9, 14, 6, AWNING);
    c.oval(x, y - 11, 14, 6, CREAM);
    if served {
        c.item(Item::Pie, x, y - 11);
    }
}

fn smoke(c: &mut Canvas, x: i32, y: i32, tick: u32) {
    for n in 0..3 {
        let k = (tick / 2 + n * 9) as i32 % 27;
        c.oval(x + k / 6, y - k, 1 + k / 9, 1 + k / 9, if k < 14 { STONE } else { BELT_RIM });
    }
}

fn oven_art(c: &mut Canvas, x: i32, y: i32, lit: bool, tick: u32) {
    let fire = |ch: u8| matches!(ch, b'd' | b'O' | b'c' | b'R' | b'5' | b'S' | b'b' | b'0' | b'z' | b'n' | b'D' | b'q');
    c.art(art::OVEN, x, y, 1, false, |ch, row| match ch {
        _ if row < 24 || !fire(ch) => ink(ch),
        _ if !lit => SOOT,
        b'O' if tick / 8 % 2 == 0 => GOLD,
        _ => ink(ch),
    });
    if lit {
        smoke(c, x + 7, y - 1, tick);
    }
}

fn player(c: &mut Canvas, p: &Player, seat: usize, x: i32, y: i32) {
    c.oval(x, y + 1, 5, 2, SHADE);
    body(c, p, seat, x, y);
}

/// The two players' clothes, and after those the guests'.
fn clothes(ch: u8, look: usize) -> u8 {
    let Some(guest) = look.checked_sub(2) else { return dress(ch, look) };
    let (hair, shirt) = (HAIR[guest % HAIR.len()], SHIRT[guest % SHIRT.len()]);
    match ch {
        b'h' => ink(hair[0]),
        b'H' => ink(hair[1]),
        b'r' => ink(shirt[0]),
        b'R' => ink(shirt[1]),
        _ => dress(ch, look % 2),
    }
}

fn body(c: &mut Canvas, p: &Player, seat: usize, x: i32, y: i32) {
    let person = |c: &mut Canvas| c.art(pose(p), x - 7, y - 18, 1, p.dir == 3, |ch, _| if ch == b'.' { CLEAR } else { clothes(ch, seat) });
    let stack = |c: &mut Canvas| {
        let mut top = y - 6;
        for (n, &item) in p.held[..p.n].iter().enumerate() {
            let sway = if p.walked == 0 { 0 } else { [0, 1, 0, -1][(p.walked / 8 % 4) as usize] * (n as i32 / 3) };
            c.item(item, x + p.side * 9 + sway, top);
            top -= if matches!(item, Item::Pie | Item::Box) { 5 } else { 8 };
        }
    };
    if p.dir == 0 {
        stack(c);
        person(c);
    } else {
        person(c);
        stack(c);
    }
}

fn still(dir: usize) -> Player {
    Player { dir, ..crate::NOBODY }
}

/// A strip of land across the middle of the sea.
fn land_strip(c: &mut Canvas) {
    c.rect(0, 173, W as i32, 134, FOAM);
    c.rect(0, 176, W as i32, 128, SAND);
    for y in 0..6 {
        for x in 0..COLS as i32 {
            c.rect(x * 16, 192 + y * 16, 16, 16, GRASS[(x + y) as usize % 2]);
        }
    }
}

fn title(c: &mut Canvas, g: &Game) {
    land_strip(c);
    // One whole factory: a tree, an oven and the stand on a single belt.
    let (belt, t) = (254, g.tick as i32);
    c.oval(34, belt - 19, 13, 5, SHADE);
    c.rect(18, belt - 16, 32, 32, DIRT);
    c.rect(50, belt - 7, 220, 14, BELT_RIM);
    c.rect(50, belt - 5, 220, 10, BELT);
    c.rect(50, belt + 6, 220, 2, BELT_SHADE);
    let run = t * 11 / 16;
    for n in 0..14 {
        let x = 34 + (run + n * 18) % 252;
        if x < 262 {
            c.item(if x < 160 { Item::Apple } else { Item::Pie }, x, belt - 1);
        }
    }
    c.plain(art::TREE, 13, belt - 59);
    c.rect(136, belt - 24, 48, 48, STONE_DOT);
    c.rect(138, belt - 22, 44, 44, STONE);
    c.rect(136, belt - 7, 48, 14, BELT_RIM);
    c.rect(136, belt - 5, 48, 10, BELT);
    oven_art(c, 148, belt - 21, true, g.tick);
    c.plain(art::STAND, 254, belt - 24);
    player(c, &still(2), 0, 108, belt + 34);
    player(c, &still(2), 1, 212, belt - 18);
    both(c, |c, _| {
        c.headline(326, 6, b"PIE RUSH");
        c.centred(384, 2, CREAM, b"BAKE YOUR WAY");
        c.centred(404, 2, CREAM, b"TO A NEW HOME");
        c.text(110, 442, 2, CREAM, b"PRESS");
        c.button(188, 449, b"A");
    });
}

/// The game stands still: a belt is laid from one machine to the next, over and over.
fn help(c: &mut Canvas, g: &Game) {
    land_strip(c);
    let (left, right, y) = (80, 240, 240);
    c.plain(art::SLAB, left - 48, y - 24);
    c.plain(art::SLAB, right, y - 24);
    // Three seconds to walk across, and four to watch what rides.
    let (t, walk) = ((g.tick.wrapping_sub(g.paused_at) % 420) as i32, 180);
    let x = left + 8 + (right - left - 16) * t.min(walk) / walk;
    let end = if t < walk { (x - left) / 16 * 16 + 16 } else { right - left };
    c.rect(left, y - 8, end, 16, BELT_RIM);
    c.rect(left, y - 5, end, 10, BELT);
    c.rect(left, y + 6, end, 2, BELT_SHADE);
    for n in 0..8 {
        let at = (t - walk) * 11 / 16 - n * 24;
        if t > walk && at > 0 && at < right - left {
            c.item(Item::Flour, left + at, y);
        }
    }
    let baking = t > walk + (right - left) * 16 / 11;
    c.plain(art::MILL, left - 42, y + 13 - art::MILL.len() as i32);
    oven_art(c, right + 12, y + 13 - art::OVEN.len() as i32, baking, g.tick);
    if t < walk + 40 {
        let walked = if t < walk { t as u16 + 1 } else { 0 };
        player(c, &Player { walked, ..still(1) }, 0, x, y + 5);
        if t < walk {
            c.button(x, y - 28, b"A");
        }
    }
    both(c, |c, _| {
        c.headline(318, 4, b"PAUSED");
        c.centred(358, 2, CREAM, b"HOLD A AND WALK TO LAY");
        c.centred(378, 2, CREAM, b"BELTS. TOUCH THE STONE");
        c.centred(398, 2, CREAM, b"OF A MACHINE TO CONNECT");
        c.centred(418, 2, CREAM, b"B TAKES ONE BACK");
        c.centred(448, 2, GOLD, b"START: PLAY ON");
    });
}

/// What is new on each island.
const NEWS: [&[&[u8]]; 5] = [
    &[],
    &[b"A PIE NEEDS FLOUR", b"GRIND IT FROM WHEAT"],
    &[b"PEEL THE APPLES", b"NO TRAILS FROM HERE ON:", b"HOLD A AND WALK TO LAY", b"BELTS. B TAKES ONE BACK"],
    &[b"THE OVENS NEED FIREWOOD", b"CROSS A BELT FOR A BRIDGE"],
    &[b"BUY THE SHOP, THEN BRING", b"ITS PIES TO THE TABLES", b"PACK GIFTS TO EARN MORE", b"SAVE FOR THE HOME BEHIND"],
];

fn sail(c: &mut Canvas, g: &Game, t: u16) {
    let to = g.level + 1;
    let x = -40 + t as i32 * 400 / sail_time(to) as i32;
    for n in 1..5 {
        c.rect(x - 24 - n * 15, 236 + (n % 2) * 14, 9, 2, FOAM);
    }
    c.plain(art::RAFT, x - 23, 226);
    body(c, &still(1), 1, x - 10, 246);
    body(c, &still(1), 0, x + 9, 250);
    both(c, |c, seat| {
        c.headline(318, 3, Words::new("ISLAND ").num(to as u32 + 1).and(" OF 5").get());
        for (n, line) in NEWS[to].iter().enumerate() {
            c.centred(358 + n as i32 * 20, 2, CREAM, line);
        }
        let y = H as i32 - STRIP;
        c.rect(0, y, W as i32, STRIP, NAVY);
        c.rect(0, y, W as i32, 2, SEAT[seat]);
        c.text(8, y + 7, 2, CREAM, Words::new("$").num(g.money).get());
    });
}

/// The farm in the evening. The sky and the field are wide enough for a text at both ends.
fn won(c: &mut Canvas, g: &Game) {
    let rows = art::ENDING.len() / W;
    let top = art::ENDING_TOP as usize;
    c.px[..top * W].fill(art::ENDING_SKY);
    c.px[top * W..(top + rows) * W].copy_from_slice(art::ENDING);
    c.px[(top + rows) * W..].fill(art::ENDING_FIELD);
    let s = g.played / crate::TICKS_PER_S;
    both(c, |c, _| {
        c.headline(374, 4, b"HOME AT LAST");
        c.centred(414, 2, CREAM, Words::new("").num(g.pies_sold).and(" PIES IN ").num(s / 60).and(":").digits(s % 60, 2).get());
        c.text(110, 442, 2, CREAM, b"PRESS");
        c.button(188, 449, b"A");
    });
}
