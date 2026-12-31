use pie_rush_game::draw::{draw, H, W};
use pie_rush_game::island::{next, way, Step, ISLANDS, NOWHERE};
use pie_rush_game::*;

const IDLE: [Buttons; 2] = [Buttons { dirs: 0, a: false, b: false, start: false }; 2];
const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

fn on(level: usize) -> Game {
    let mut g = Game::new();
    g.step(IDLE);
    g.step([Buttons { a: true, ..IDLE[0] }, IDLE[1]]);
    g.land(level);
    g.step(IDLE);
    assert_eq!(g.phase, Phase::Play);
    g
}

fn wait(g: &mut Game, ticks: u32) {
    (0..ticks).for_each(|_| g.step(IDLE));
}

fn stand_on(g: &mut Game, seat: usize, (x, y): (i32, i32)) {
    g.players[seat].x = (x * 16 + 8) << 4;
    g.players[seat].y = (y * 16 + 8) << 4;
}

fn press(g: &mut Game, dirs: u8, a: bool, b: bool) {
    g.step([Buttons { dirs, a, b, start: false }, IDLE[1]]);
}

/// Seat 1 walks a number of tiles each way with A held, then lets go.
fn draw_line(g: &mut Game, from: (i32, i32), legs: &[(u8, i32)]) {
    stand_on(g, 0, from);
    press(g, 0, false, false);
    let mut at = from;
    for &(dirs, tiles) in legs {
        for _ in 0..tiles {
            at = next(at, dirs.trailing_zeros() as u8);
            for _ in 0..40 {
                if g.players[0].tile() == at {
                    break;
                }
                press(g, dirs, true, false);
            }
            assert_eq!(g.players[0].tile(), at, "stuck on the way");
        }
    }
    press(g, 0, false, false);
}

/// Buys everything on an island and lays the planned belts, by hand of the self-player.
fn build_all(g: &mut Game) {
    for _ in 0..60 * 60 * 6 {
        g.money = g.money.max(9000);
        if matches!(g.next_step(), None | Some(Step::Shop | Step::Home)) {
            if g.next_step() == Some(Step::Shop) {
                g.open_shop();
                continue;
            }
            return;
        }
        let input = [g.autopilot(0), IDLE[1]];
        g.step(input);
    }
    panic!("island {} is not built: {:?} at {:?}", g.level + 1, g.next_step(), g.players[0].tile());
}

#[test]
fn goods_are_picked_up_and_sold_for_the_shared_purse() {
    let mut g = on(0);
    let s = &g.island().sources[0];
    stand_on(&mut g, 1, (s.x, s.y));
    wait(&mut g, 60);
    assert_eq!((g.players[1].n, g.money), (3, 0));
    let r = g.island().stand;
    stand_on(&mut g, 1, (r.x + 1, r.y + r.h));
    wait(&mut g, 60);
    assert_eq!((g.players[1].n, g.money), (0, 3 * g.worth(Item::Apple)));
}

#[test]
fn nothing_is_bought_without_the_money_and_the_raft_waits_for_the_pies() {
    let mut g = on(0);
    let m = &g.island().machines[0];
    stand_on(&mut g, 0, (m.x + 1, m.y + 1));
    let price = g.price(Offer::Machine(0));
    g.money = price - 1;
    press(&mut g, 0, true, false);
    assert!(!g.works[0].built);
    press(&mut g, 0, false, false);
    g.money = price;
    press(&mut g, 0, true, false);
    assert_eq!((g.works[0].built, g.money), (true, 0));
    let dock = g.island().dock.unwrap();
    stand_on(&mut g, 0, dock);
    g.money = g.island().fare + 300;
    press(&mut g, 0, false, false);
    press(&mut g, 0, true, false);
    assert_eq!(g.phase, Phase::Play);
    g.sold = g.island().goal;
    press(&mut g, 0, false, false);
    press(&mut g, 0, true, false);
    assert_eq!((g.phase, g.money), (Phase::Sail(0), 300));
}

/// A person holds A for a good while longer than one tick.
#[test]
fn one_press_buys_one_thing() {
    for level in 0..ISLANDS.len() {
        let mut g = on(level);
        g.money = 9000;
        for (k, m) in g.island().machines.iter().enumerate() {
            let sides = (0..4).map(|w| next((m.x, m.y), w));
            let at = sides.into_iter().find(|&at| !g.island().shown || g.printed(at).is_some()).unwrap();
            stand_on(&mut g, 0, at);
            press(&mut g, 0, false, false);
            let left = g.money - g.price(Offer::Machine(k));
            (0..30).for_each(|_| press(&mut g, 0, true, false));
            assert_eq!((g.works[k].built, g.money), (true, left), "island {} machine {k}", level + 1);
            press(&mut g, 0, false, false);
            press(&mut g, 0, true, false);
            assert_eq!(g.money, left - g.island().belt_price(), "the next press lays a belt");
        }
    }
}

#[test]
fn players_stay_whole_at_the_edge() {
    let mut g = on(4);
    for (dirs, y) in [(LEFT, 18), (RIGHT, 18), (LEFT, 26), (RIGHT, 26)] {
        stand_on(&mut g, 0, (if dirs == LEFT { 1 } else { 18 }, y));
        (0..120).for_each(|_| press(&mut g, dirs, false, false));
        let x = g.players[0].px().0;
        assert!((7..=W as i32 - 7).contains(&x), "at {x}");
    }
    stand_on(&mut g, 0, (9, 2));
    (0..120).for_each(|_| press(&mut g, UP, false, false));
    assert_eq!((g.players[0].tile().1, g.players[0].px().1), (0, 8));
}

#[test]
fn money_goes_along_and_everything_else_stays() {
    let mut g = on(1);
    build_all(&mut g);
    g.money = 777;
    g.phase = Phase::Sail(0);
    wait(&mut g, sail_time(2) as u32 + 2);
    assert_eq!((g.level, g.money, g.phase), (2, 777, Phase::Play));
    assert!(g.works.iter().all(|w| !w.built) && g.belts.iter().flatten().all(|b| b.is_none()));
}

#[test]
fn a_finished_island_earns_with_nobody_touching_it() {
    for level in 0..ISLANDS.len() {
        let mut g = on(level);
        build_all(&mut g);
        for (t, trail) in g.island().trails.iter().enumerate() {
            for (n, &w) in trail.ways.iter().enumerate() {
                let b = g.belt(trail.tile(n)).expect("a belt");
                assert!(b.dir == way(w) || b.over == way(w), "island {} trail {t} tile {n}", level + 1);
            }
        }
        // Both stand still out of the way, first until everything runs and then for two minutes.
        g.players[0].n = 0;
        wait(&mut g, 60 * 60);
        let (sold, money) = (g.sold, g.money);
        wait(&mut g, 60 * 60);
        let first = g.sold - sold;
        wait(&mut g, 60 * 60);
        let second = g.sold - sold - first;
        println!("island {}: {first} then {second} pies a minute, ${} a minute", level + 1, (g.money - money) / 2);
        assert!(first >= 8 && second >= 8 && second * 10 >= first * 7, "island {} slows down: {first}, {second}", level + 1);
    }
}

/// The shop's pies wait on its counter until a player brings them to the tables.
#[test]
fn guests_come_get_their_pies_and_pay_double() {
    let mut g = on(4);
    g.open_shop();
    let r = g.island().stand;
    stand_on(&mut g, 1, (19, 0));
    stand_on(&mut g, 0, (r.x - 1, r.y + 1));
    g.players[0].held = [Item::Pie; CARRY];
    g.players[0].n = 2;
    wait(&mut g, 60 * 15);
    assert_eq!((g.counter, g.players[0].n, g.money), (2, 0, 0));
    assert!(g.guests.iter().all(|w| w.mood == Mood::Waiting));
    stand_on(&mut g, 0, (r.x + 1, r.y + r.h));
    wait(&mut g, 60);
    assert_eq!((g.counter, g.players[0].n), (0, 2));
    let (x, y) = g.island().tables[2];
    stand_on(&mut g, 0, (x, y - 1));
    wait(&mut g, 60);
    assert_eq!((g.players[0].n, g.money, g.guests[2].mood), (1, g.island().pie * SHOP_TIMES, Mood::Eating));
    let look = g.guests[2].look;
    stand_on(&mut g, 0, (0, 0));
    wait(&mut g, 60 * 20);
    assert!(g.guests[2].look != look && g.guests[2].mood == Mood::Waiting);
}

/// On a finished island what rides keeps moving: few things stand still behind a full machine.
#[test]
fn belts_do_not_back_up() {
    let mut all = vec![];
    for level in 0..ISLANDS.len() {
        let mut g = on(level);
        build_all(&mut g);
        for p in &mut g.players {
            p.n = 0;
        }
        // Blue serves the tables, or the counter fills up.
        let run = |g: &mut Game, ticks: u32| (0..ticks).for_each(|_| {
            let blue = if g.shop { g.autopilot(1) } else { IDLE[1] };
            g.step([IDLE[0], blue]);
            g.money = 0; // or blue buys the home
        });
        run(&mut g, 60 * 60);
        let places = |g: &Game| -> Vec<_> {
            let mut v = vec![];
            for (y, row) in g.belts.iter().enumerate() {
                for (x, b) in row.iter().enumerate() {
                    for (lane, riders) in b.iter().flat_map(|b| b.lanes.iter().enumerate()) {
                        v.extend(riders.iter().flatten().map(|r| (x, y, lane, r.item as u8, r.at)));
                    }
                }
            }
            v
        };
        let (mut ride, mut still, sold) = (0, 0, g.sold);
        for _ in 0..120 {
            run(&mut g, 29);
            let was = places(&g);
            run(&mut g, 1);
            let now = places(&g);
            ride += now.len();
            still += now.iter().filter(|p| was.contains(p)).count();
        }
        all.push((ride / 120, still * 100 / ride.max(1), g.sold - sold));
    }
    println!("riding, percent standing still, pies a minute: {all:?}");
    assert!(all.iter().all(|a| a.1 <= 12 && a.2 >= 20), "{all:?}");
}

#[test]
fn a_belt_runs_the_way_it_is_walked() {
    let mut g = on(2);
    g.money = 5000;
    draw_line(&mut g, (4, 9), &[(RIGHT, 3), (DOWN, 2), (LEFT, 1)]);
    let dirs: Vec<_> = [(4, 9), (5, 9), (6, 9), (7, 9), (7, 10), (7, 11), (6, 11)].iter().map(|&at| g.belt(at).map(|b| b.dir)).collect();
    assert_eq!(dirs, [Some(1), Some(1), Some(1), Some(2), Some(2), Some(3), Some(3)]);
    assert_eq!(g.money, 5000 - 7 * g.island().belt_price());
    // Walking over a finished line, with or without A, leaves it as it is and moves nobody.
    draw_line(&mut g, (6, 11), &[(RIGHT, 1), (UP, 2), (LEFT, 3)]);
    assert_eq!(g.belt((7, 10)).unwrap().dir, 2);
    assert_eq!(g.belt((5, 9)).unwrap().dir, 1);
    stand_on(&mut g, 0, (5, 9));
    let at = g.players[0].px();
    wait(&mut g, 100);
    assert_eq!(g.players[0].px(), at);
}

#[test]
fn lines_join_cross_and_come_back_up_for_the_full_price() {
    let mut g = on(2);
    g.money = 5000;
    draw_line(&mut g, (4, 10), &[(RIGHT, 3)]);
    // Walked onto from the side: it joins.
    draw_line(&mut g, (5, 12), &[(UP, 2)]);
    assert_eq!((g.belt((5, 11)).unwrap().dir, g.belt((5, 10)).unwrap().dir, g.belt((5, 10)).unwrap().over), (0, 1, NOWHERE));
    // Walked on over: it crosses on a bridge.
    draw_line(&mut g, (6, 12), &[(UP, 3)]);
    assert_eq!((g.belt((6, 10)).unwrap().dir, g.belt((6, 10)).unwrap().over, g.belt((6, 9)).unwrap().dir), (1, 0, 0));
    // A belt taken up from between two others and laid again gets its bridge back.
    stand_on(&mut g, 0, (6, 10));
    press(&mut g, 0, false, true);
    assert!(g.belt((6, 10)).is_none());
    draw_line(&mut g, (5, 10), &[(RIGHT, 2)]);
    draw_line(&mut g, (6, 12), &[(UP, 3)]);
    assert_eq!((g.belt((6, 10)).unwrap().dir, g.belt((6, 10)).unwrap().over), (1, 0));
    let belts = g.belts.iter().flatten().flatten().count() as u32;
    assert_eq!(g.money, 5000 - belts * g.island().belt_price() - g.island().bridge_price());
    let mut back = 0;
    for y in 0..27 {
        for x in 0..20 {
            stand_on(&mut g, 0, (x, y));
            press(&mut g, 0, false, false);
            let (was, money) = (g.belt((x, y)).is_some(), g.money);
            press(&mut g, 0, false, true);
            if was {
                back += g.money - money;
            }
        }
    }
    assert_eq!((g.belts.iter().flatten().flatten().count() as u32, back), (0, belts * g.island().belt_price() + g.island().bridge_price()));
}

/// Tapping A on one tile after the other lays the same line as holding it.
#[test]
fn a_line_can_be_tapped_out_and_still_turns_and_crosses() {
    let tap = |g: &mut Game, dirs: u8, tiles: i32, on_belts: bool| {
        for _ in 0..tiles {
            let to = next(g.players[0].tile(), dirs.trailing_zeros() as u8);
            for _ in 0..40 {
                if g.players[0].tile() == to {
                    break;
                }
                press(g, dirs, false, false);
            }
            if on_belts || g.belt(to).is_none() {
                (0..6).for_each(|_| press(g, 0, true, false));
            }
            press(g, 0, false, false);
        }
    };
    for on_belts in [true, false] {
        let mut g = on(2);
        g.money = 5000;
        draw_line(&mut g, (4, 10), &[(RIGHT, 3)]);
        stand_on(&mut g, 0, (5, 13));
        press(&mut g, 0, false, false);
        tap(&mut g, UP, 4, on_belts);
        tap(&mut g, RIGHT, 1, on_belts);
        let under = g.belt((5, 10)).unwrap();
        assert_eq!((under.dir, under.over), (1, 0), "on belts too: {on_belts}");
        assert_eq!([(5, 11), (5, 9), (6, 9)].map(|at| g.belt(at).unwrap().dir), [0, 1, 1]);
        let belts = g.belts.iter().flatten().flatten().count() as u32;
        assert_eq!(g.money, 5000 - belts * g.island().belt_price() - g.island().bridge_price());
        // Another line that starts beside its end, laid from elsewhere, leaves it alone.
        stand_on(&mut g, 0, (9, 9));
        press(&mut g, 0, false, false);
        draw_line(&mut g, (6, 8), &[(UP, 1)]);
        assert_eq!(g.belt((6, 9)).unwrap().dir, 1);
    }
}

#[test]
fn a_belt_that_touches_a_machine_connects() {
    let isle = &ISLANDS[2];
    let k = isle.machines.iter().position(|m| m.make == pie_rush_game::island::Make::Peeler).unwrap();
    for (stone, side) in isle.machines[k].rim() {
        let at = next(stone, side);
        for w in 0..4u8 {
            let mut g = on(2);
            g.works[k].built = true;
            g.works[k].have[Item::Apple as usize] = 3;
            g.money = 5000;
            stand_on(&mut g, 0, at);
            press(&mut g, 1 << w, true, false);
            assert_eq!(g.belt(at).map(|b| b.dir), Some(w), "{at:?}");
            stand_on(&mut g, 0, (3, 19));
            let holds = |g: &Game, item| g.belt(at).unwrap().lanes[0].iter().flatten().any(|r| r.item == item);
            if w == (side + 2) % 4 {
                assert!(!g.machine_runs(k));
                g.works[k] = Work::default();
                g.works[k].built = true;
                g.put(at, Item::Apple);
                wait(&mut g, 120);
                assert_eq!((g.works[k].out, holds(&g, Item::Apple)), (1, false), "into {stone:?} from side {side}");
            } else {
                assert!(g.machine_runs(k));
                wait(&mut g, 60);
                assert!(holds(&g, Item::Peeled), "out of {stone:?} on side {side}, belt {w}");
            }
        }
    }
}

/// The line comes from elsewhere and only goes past, so it keeps to its own goods.
#[test]
fn a_line_that_passes_a_machine_takes_nothing_from_it() {
    let mut g = on(2);
    g.money = 5000;
    let k = 1;
    let m = &g.island().machines[k];
    g.works[k].built = true;
    draw_line(&mut g, (m.x + 2, m.y - 3), &[(DOWN, 6), (RIGHT, 1)]);
    g.works[k].have[Item::Apple as usize] = 8;
    wait(&mut g, 400);
    assert!(!g.machine_runs(k) && g.works[k].out == 5);
    assert!(g.belts.iter().flatten().flatten().all(|b| b.lanes[0][0].is_none()));
}

/// How a tester of the first version built it: every belt touches the stone, and none lies on it.
#[test]
fn a_kitchen_that_only_touches_its_machines_runs() {
    let mut g = on(2);
    g.money = 20000;
    (0..4).for_each(|k| g.works[k].built = true);
    for (from, legs) in [
        ((10, 8), &[(DOWN, 1)][..]),
        ((12, 12), &[(RIGHT, 2), (DOWN, 0)]),
        ((8, 12), &[(LEFT, 3), (DOWN, 0)]),
        ((9, 20), &[(RIGHT, 1), (UP, 2)]),
        ((8, 15), &[(LEFT, 1)]),
        ((14, 16), &[(DOWN, 1)]),
    ] {
        draw_line(&mut g, from, legs);
        // The last belt of a line turns the way the player looks.
        let &(dirs, tiles) = legs.last().unwrap();
        if tiles == 0 {
            press(&mut g, dirs, true, false);
            press(&mut g, 0, false, false);
        }
    }
    stand_on(&mut g, 0, (12, 15));
    press(&mut g, 0, false, false);
    press(&mut g, RIGHT, true, false);
    stand_on(&mut g, 0, (3, 20));
    wait(&mut g, 60 * 60);
    let sold = g.sold;
    wait(&mut g, 60 * 60);
    // One tree gives apples for twelve.
    assert!(g.sold - sold >= 10 && g.works[3].out > 0, "{} pies a minute, {} at the second oven", g.sold - sold, g.works[3].out);
}

#[test]
fn start_stops_the_game_and_nothing_is_lost() {
    let mut g = on(2);
    g.money = 5000;
    stand_on(&mut g, 0, (4, 10));
    let push = |g: &mut Game, b: Buttons| g.step([IDLE[0], b]);
    push(&mut g, Buttons { start: true, ..IDLE[0] });
    let (played, at) = (g.played, g.players[0].px());
    (0..90).for_each(|_| press(&mut g, RIGHT, false, false));
    assert!(g.paused && g.played == played && g.players[0].px() == at);
    let (mut help, mut play) = (vec![0u8; W * H], vec![0u8; W * H]);
    draw(&g, &mut help);
    g.paused = false;
    draw(&g, &mut play);
    g.paused = true;
    assert!(help.iter().zip(&play).filter(|(a, b)| a != b).count() > W * H / 4, "no help to see");
    // A goes on as well, and that press lays no belt.
    (0..20).for_each(|_| press(&mut g, 0, true, false));
    assert_eq!((g.paused, g.money, g.played > played), (false, 5000, true));
    push(&mut g, Buttons { start: true, ..IDLE[0] });
    push(&mut g, IDLE[0]);
    push(&mut g, Buttons { start: true, ..IDLE[0] });
    assert!(!g.paused);
}

#[test]
fn a_press_that_skips_the_raft_lays_no_belt() {
    let mut g = on(1);
    g.money = 5000;
    g.phase = Phase::Sail(100);
    (0..20).for_each(|_| press(&mut g, 0, true, false));
    assert_eq!((g.level, g.phase, g.money), (2, Phase::Play, 5000));
}

/// Walks without laying anything, or with A held.
fn walk_to(g: &mut Game, to: (i32, i32), dirs: u8, a: bool) {
    for _ in 0..60 {
        if g.players[0].tile() == to {
            return;
        }
        press(g, dirs, a, false);
    }
    panic!("never at {to:?}");
}

/// What fell off a belt in a number of ticks.
fn fell(g: &mut Game, ticks: u32, mut each: impl FnMut(&mut Game)) -> usize {
    (0..ticks)
        .map(|_| {
            each(g);
            g.step(IDLE);
            g.pops.iter().filter(|p| p.left == POP - 1 && p.amount == 0).count()
        })
        .sum()
}

/// Every tile of these lines leads to itself again, by several ways.
#[test]
fn belts_in_a_loop_do_not_slow_the_game_down() {
    let mut g = on(2);
    g.money = 5000;
    draw_line(&mut g, (4, 8), &[(RIGHT, 1), (DOWN, 1), (LEFT, 1), (UP, 1)]);
    draw_line(&mut g, (6, 9), &[(RIGHT, 1), (DOWN, 2), (LEFT, 3), (UP, 1)]);
    assert!(g.branch((5, 9), 1) && g.belt((4, 10)).unwrap().dir == 0);
    let t = std::time::Instant::now();
    wait(&mut g, 120);
    assert!(t.elapsed().as_millis() < 100, "two seconds of play took {:?}", t.elapsed());
}

/// Apples in on one side of an oven's corner, pies out right beside them, and the mill next door
/// keeps its flour.
#[test]
fn a_line_out_may_start_beside_the_end_of_a_line_in() {
    let mut g = on(2);
    g.money = 5000;
    g.works[0].built = true;
    g.works[2].built = true;
    g.works[2].have[Item::Wheat as usize] = 4;
    draw_line(&mut g, (10, 14), &[(RIGHT, 2)]);
    draw_line(&mut g, (12, 15), &[(DOWN, 2)]);
    g.money = 0;
    stand_on(&mut g, 0, (3, 10));
    let off = fell(&mut g, 60 * 60, |g| {
        g.works[0].have[Item::Flour as usize] = 4;
        g.put((10, 14), Item::Peeled);
    });
    assert!(off == 0 && g.sold >= 8 && g.money == g.sold * g.island().pie, "{off} fell off, {} pies, ${}", g.sold, g.money);
}

#[test]
fn a_finished_line_stays_when_the_next_one_starts_beside_it() {
    for (from, leg, aside, dirs) in [((10, 14), (RIGHT, 2), (12, 15), DOWN), ((13, 16), (DOWN, 1), (12, 17), LEFT)] {
        let mut g = on(2);
        g.money = 5000;
        g.works[0].built = true;
        draw_line(&mut g, from, &[leg]);
        let end = g.players[0].tile();
        walk_to(&mut g, aside, dirs, false);
        (0..10).for_each(|_| press(&mut g, 0, true, false));
        assert_eq!(g.belt(end).unwrap().dir, leg.0.trailing_zeros() as u8, "the belt at {end:?} turned");
        assert!(g.belt(aside).is_some());
    }
}

#[test]
fn a_printed_trail_can_be_walked_backwards() {
    let mut g = on(1);
    g.money = 9000;
    (0..2).for_each(|k| g.works[k].built = true);
    for t in g.island().trails {
        for n in (0..t.ways.len()).rev() {
            stand_on(&mut g, 0, t.tile(n));
            press(&mut g, 0, false, false);
            press(&mut g, 0, true, false);
        }
    }
    stand_on(&mut g, 0, (15, 19));
    let off = fell(&mut g, 60 * 120, |_| ());
    assert!(off == 0 && g.sold >= 30, "{off} fell off, {} pies", g.sold);
}

/// The line to the second oven starts between the peeler and the first oven.
#[test]
fn a_machine_sends_nothing_where_it_is_of_no_use() {
    let mut g = on(3);
    g.money = 9000;
    [0, 1, 4].into_iter().for_each(|k| g.works[k].built = true);
    draw_line(&mut g, (10, 10), &[(DOWN, 2)]);
    stand_on(&mut g, 0, (3, 10));
    g.works[0].out = 3;
    g.works[1].have[Item::Apple as usize] = 4;
    let off = fell(&mut g, 60 * 20, |_| ());
    assert_eq!((off, g.works[0].out, g.machine_runs(0)), (0, 3, false));
    assert!(g.machine_runs(1) && g.works[4].have[Item::Peeled as usize] > 0);
}

#[test]
fn nobody_pays_for_a_bridge_that_is_not_built() {
    let mut g = on(2);
    g.money = 5000;
    draw_line(&mut g, (13, 9), &[(DOWN, 3)]);
    stand_on(&mut g, 0, (12, 10));
    press(&mut g, 0, false, false);
    g.money = g.island().belt_price();
    walk_to(&mut g, (15, 10), RIGHT, true);
    assert_eq!((g.money, g.belt((14, 10)).is_none()), (0, true));
    g.money = 1000;
    press(&mut g, RIGHT, true, false);
    assert_eq!((g.belt((13, 10)).unwrap().over, g.money), (NOWHERE, 1000 - g.island().belt_price()));
}

/// Around the machine a line has just reached, with A still held.
#[test]
fn a_belt_stays_on_its_machine_when_the_player_walks_around_it() {
    let mut g = on(2);
    g.money = 5000;
    g.works[1].built = true;
    draw_line(&mut g, (10, 8), &[(DOWN, 2)]);
    stand_on(&mut g, 0, (10, 9));
    press(&mut g, 0, false, false);
    walk_to(&mut g, (10, 10), DOWN, true);
    walk_to(&mut g, (11, 10), RIGHT, true);
    assert_eq!(g.belt((10, 10)).unwrap().dir, 2);
    // Where a belt can follow, the line turns with the player.
    let mut g = on(2);
    g.money = 5000;
    g.works[1].built = true;
    draw_line(&mut g, (10, 8), &[(DOWN, 1), (RIGHT, 2)]);
    assert_eq!(g.belt((10, 9)).unwrap().dir, 1);
}

#[test]
fn a_belt_taken_back_with_full_hands_loses_nothing() {
    let mut g = on(4);
    g.money = 5000;
    draw_line(&mut g, (10, 12), &[(DOWN, 1)]);
    g.put((10, 12), Item::Box);
    stand_on(&mut g, 0, (10, 12));
    (g.players[0].held, g.players[0].n) = ([Item::Apple; CARRY], CARRY);
    let money = g.money;
    press(&mut g, 0, false, true);
    assert_eq!((g.belt((10, 12)).is_none(), g.money), (true, money + g.island().belt_price() + 5 * g.island().pie));
}

/// Every other apple goes each way.
#[test]
fn a_line_that_leads_away_from_another_is_a_branch() {
    let mut g = on(2);
    g.money = 5000;
    draw_line(&mut g, (6, 9), &[(DOWN, 3)]);
    draw_line(&mut g, (7, 10), &[(RIGHT, 1)]);
    assert!(g.branch((6, 10), 1));
    stand_on(&mut g, 0, (3, 12)); // or the player picks up what waits at the end
    for _ in 0..4 {
        g.put((6, 9), Item::Apple);
        wait(&mut g, 90);
    }
    let on = |g: &Game, tiles: &[(i32, i32)]| tiles.iter().map(|&t| g.belt(t).unwrap().lanes[0].iter().flatten().count()).sum::<usize>();
    assert_eq!((on(&g, &[(6, 11), (6, 12)]), on(&g, &[(7, 10), (8, 10)])), (2, 2));
}

/// The oven is full of apples, and the flour it lacks is behind more of them, before a bridge.
#[test]
fn a_mixed_line_does_not_jam_behind_a_bridge() {
    let mut g = on(2);
    g.money = 5000;
    g.works[0].built = true;
    draw_line(&mut g, (11, 13), &[(DOWN, 1)]);
    draw_line(&mut g, (8, 14), &[(RIGHT, 4)]);
    assert_eq!(g.belt((11, 14)).unwrap().over, 1);
    stand_on(&mut g, 0, (3, 10));
    while g.room(0, Item::Peeled) > 0 {
        g.works[0].have[Item::Peeled as usize] += 1;
    }
    for item in [Item::Peeled, Item::Peeled, Item::Peeled, Item::Peeled, Item::Flour, Item::Flour] {
        while !g.put((8, 14), item) {
            g.step(IDLE);
        }
    }
    wait(&mut g, 60 * 30);
    assert!(g.works[0].out > 0, "jammed");
}

#[test]
fn no_belt_is_laid_on_the_stone_of_a_machine_nobody_bought() {
    let mut g = on(0);
    let m = &g.island().machines[0];
    g.money = g.price(Offer::Machine(0)) - 1;
    let money = g.money;
    stand_on(&mut g, 0, (m.x, m.y - 1));
    press(&mut g, 0, false, false);
    press(&mut g, 0, true, false);
    assert!(g.money == money && g.belt((m.x, m.y - 1)).is_none());
}

#[test]
fn what_a_machine_has_no_use_for_falls_off_and_nothing_jams() {
    let mut g = on(2);
    let isle = g.island();
    // Unpeeled apples led straight into an oven.
    let k = isle.machines.iter().position(|m| m.make == pie_rush_game::island::Make::Oven).unwrap();
    g.works[k].built = true;
    g.money = 5000;
    let m = &isle.machines[k];
    draw_line(&mut g, (m.x, m.y - 4), &[(DOWN, 3)]);
    let top = (m.x, m.y - 4);
    let mut puffs = 0;
    for _ in 0..60 * 20 {
        g.belts[top.1 as usize][top.0 as usize].as_ref().unwrap();
        g.put(top, Item::Apple);
        g.step(IDLE);
        puffs += g.pops.iter().any(|p| p.left == POP - 1 && p.amount == 0) as u32;
    }
    assert!(puffs >= 5, "{puffs} fell off");
}

/// Two careless players push buttons at random for two minutes; after that the island can still
/// be finished, by the same buttons.
#[test]
fn a_mess_can_always_be_put_right() {
    let mut seed = 7u32;
    let mut random = |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % n
    };
    for round in 0..60 {
        let level = round % ISLANDS.len();
        let mut g = on(level);
        g.money = 1500 * g.island().prices / 100;
        let mut input = IDLE;
        for t in 0..60 * 120 {
            for (seat, b) in input.iter_mut().enumerate() {
                if (t + seat * 9) % 18 == 0 && random(3) > 0 {
                    *b = Buttons { dirs: 1 << random(4), a: random(3) > 0, b: random(12) == 0, start: random(40) == 0 };
                }
            }
            g.step(input);
            if g.phase != Phase::Play {
                break;
            }
        }
        let belts = g.belts.iter().flatten().flatten().count();
        let mut left = 60 * 60 * 12;
        while g.phase == Phase::Play {
            let input = [g.autopilot(0), g.autopilot(1)];
            g.step(input);
            left -= 1;
            assert!(left > 0, "round {round}, island {}: stuck with ${}, {} sold, next {:?}, {belts} stray belts, at {:?}", level + 1, g.money, g.sold, g.next_step(), g.players[0].tile());
        }
    }
}

/// Plays the whole game through the buttons. The screen sends the 16x16 tiles that changed, so
/// their number is what a frame costs; a new scene repaints everything once and does not count.
#[test]
fn the_game_can_be_won_and_stays_cheap_to_send() {
    let mut g = Game::new();
    let (mut old, mut new) = (vec![0u8; W * H], vec![0u8; W * H]);
    let mut shown = None;
    let (mut worst, mut since) = ([0; 5], 0);
    for _ in 0..60 * 60 * 40 {
        let input = [g.autopilot(0), g.autopilot(1)];
        let money = g.money;
        g.step(input);
        assert!(g.money >= money || input.iter().any(|b| b.a), "money went without a press");
        draw(&g, &mut new);
        let scene = (std::mem::discriminant(&g.phase), g.level);
        if shown == Some(scene) {
            let differs = |t: usize| (0..16).any(|r| {
                let at = (t / 20 * 16 + r) * W + t % 20 * 16;
                old[at..at + 16] != new[at..at + 16]
            });
            worst[g.level] = worst[g.level].max((0..600).filter(|&t| differs(t)).count());
        } else if matches!(g.phase, Phase::Sail(_) | Phase::MoveIn(_)) {
            println!("island {} took {} s, ${} left", g.level + 1, (g.played - since) / 60, g.money);
            since = g.played;
        }
        shown = Some(scene);
        std::mem::swap(&mut old, &mut new);
        if g.phase == Phase::Won {
            println!("won in {} s, {} pies; most tiles in a frame {worst:?}", g.played / 60, g.pies_sold);
            assert!(worst.iter().all(|&w| w > 0 && w < 240), "{worst:?} tiles changed in one frame");
            return;
        }
    }
    panic!("not won: island {} money {} sold {} next {:?}", g.level + 1, g.money, g.sold, g.next_step());
}

/// How long each island takes someone who stops to think: two to three minutes, and three to five
/// for the last two. Leaving with an empty purse costs time on the next one, but not the game.
#[test]
fn every_island_takes_a_few_minutes() {
    let runs = [false, true].map(|hasty| {
        let mut g = Game::new();
        (g.unhurried, g.hasty) = (true, hasty);
        let (mut took, mut since, mut idle, mut idled) = (vec![], 0, [0; 2], vec![]);
        while g.phase != Phase::Won {
            let was = g.phase;
            let input = [g.autopilot(0), g.autopilot(1)];
            (0..2).for_each(|s| idle[s] += (was == Phase::Play && g.idles(s)) as u32);
            g.step(input);
            if was == Phase::Play && g.phase != was {
                took.push((g.played - since) / 60);
                idled.push(idle.map(|n| n * 100 / (g.played - since)));
                idle = [0; 2];
                since = g.played;
            }
            assert!(g.played < 60 * 60 * 60, "island {} money {}", g.level + 1, g.money);
        }
        println!("hasty {hasty}: {took:?} s, percent idle {idled:?}");
        (hasty, took)
    });
    for (hasty, took) in runs {
        for (n, s) in took.into_iter().enumerate() {
            let (least, most) = if n < 3 { (120, 180) } else { (180, 300) };
            assert!((hasty || s >= least) && s <= if hasty { most * 3 / 2 } else { most }, "island {} takes {s} s", n + 1);
        }
    }
}

#[test]
fn one_player_alone_can_win() {
    let mut g = Game::new();
    for _ in 0..60 * 60 * 60 {
        let input = [g.autopilot(0), IDLE[1]];
        g.step(input);
        if g.phase == Phase::Won {
            println!("won alone in {} s", g.played / 60);
            return;
        }
    }
    panic!("not won: island {} money {} sold {} next {:?}", g.level + 1, g.money, g.sold, g.next_step());
}
