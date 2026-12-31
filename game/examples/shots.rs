//! Writes frames of a self-played game: `shots <dir>` saves one picture of each moment (PPM), and
//! `shots - [skip] [every]` streams raw RGB frames to stdout for ffmpeg, until the game is won.
//! With `unhurried` at the end the player stops to think, as a person does.
use pie_rush_game::draw::{draw, H, PALETTE, W};
use pie_rush_game::{Game, Phase};
use std::io::Write;

fn rgb(g: &Game, px: &mut [u8], out: &mut Vec<u8>) {
    draw(g, px);
    out.clear();
    for &i in px.iter() {
        let c = PALETTE[i as usize];
        let (r, g, b) = (c >> 11, c >> 5 & 63, c & 31);
        out.extend([(r << 3 | r >> 2) as u8, (g << 2 | g >> 4) as u8, (b << 3 | b >> 2) as u8]);
    }
}

fn main() {
    let (words, args): (Vec<String>, Vec<String>) = std::env::args().partition(|a| a == "unhurried");
    let dir = args.get(1).expect("shots <dir>, or shots - to stream");
    let num = |i: usize, d: u32| args.get(i).map_or(d, |s| s.parse().unwrap());
    let (skip, every) = (num(2, 0), num(3, 1));
    let mut g = Game::new();
    g.unhurried = !words.is_empty();
    let (mut px, mut out) = (vec![0u8; W * H], Vec::new());
    let (mut still, mut last) = (0, 0);
    for t in 0..60 * 60 * 30u32 {
        // Leave the last picture up instead of starting over.
        let won = g.phase == Phase::Won;
        let input = if won { Default::default() } else { [g.autopilot(0), g.autopilot(1)] };
        g.step(input);
        if dir == "-" {
            if t >= skip && t % every == 0 {
                rgb(&g, &mut px, &mut out);
                if last != g.level || t == skip {
                    eprintln!("island {} from {:.1} s", g.level + 1, (t - skip) as f32 / 60.0);
                    last = g.level;
                }
                std::io::stdout().write_all(&out).unwrap();
            }
        } else if t % (60 * num(2, 20)) == 59 {
            rgb(&g, &mut px, &mut out);
            let mut f = format!("P6 {W} {H} 255\n").into_bytes();
            f.extend(&out);
            std::fs::write(format!("{dir}/{:04}s.ppm", t / 60), f).unwrap();
            eprintln!("{:4}s {:?} island {} money {} next {:?}", t / 60, g.phase, g.level + 1, g.money, g.next_step());
        }
        if g.phase == Phase::Won {
            still += 1;
            if still > 200 {
                break;
            }
        }
    }
    eprintln!("{:?}, played {} s, {} pies", g.phase, g.played / 60, g.pies_sold);
}
