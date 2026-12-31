# Pie Rush

Pie Rush is a game for Alex Berliner's BattleBoy handheld, built on unmodified [bb_common](https://github.com/alex-berliner/bb_common). Two players sit at opposite ends of one upright 320x480 screen, with player two's view drawn upside down, and bake their way to a new home.

![The title, island 1, island 3 and island 5](docs/pie-rush.png)

## How to play

Pick apples, buy machines, lay belts, and sell pies at a stand to raft through five bigger islands. Each island clears machines, keeps your shared purse, and adds ovens, a mill, a peeler, a saw, or gift boxes. Island five adds a shop where you serve guests and save for the home. Play solo or together in about 15 minutes, with no game over.

The direction pad walks. Walk up to trees, machines, or stands to pick up or hand over items. `A` buys machines, or lays belts if held while walking. Belts connect once they touch a machine's stone. `B` refunds belts in full, and `START` pauses with a belt guide.

## Play in a browser

Clone `bb_common` beside this repo:

```sh
git clone https://github.com/alex-berliner/bb_common ../bb_common
../bb_common/tools/web.sh
```

- Near: `W A S D`, `Z` (`A`), `X` (`B`), `E` (`START`)
- Far: arrow keys, `,` (`A`), `.` (`B`), `Enter` (`START`)

## Put it on the board

The chip build succeeds, but has not been tried on a real BattleBoy yet. Build in `fw/`, then flash the output (replaces the board's game):

```sh
cargo build --release
../../bb_common/tools/flash.sh <built_file>
```

`flash.sh` needs Linux. On a Mac, hold seat 1's Select while the board powers up, then make a UF2 file in `fw/` and copy it onto the `RP2350` drive:

```sh
python3 ../../bb_common/tools/elf2uf2.py target/thumbv8m.main-none-eabihf/release/pie-rush pie-rush.uf2
cp pie-rush.uf2 /Volumes/RP2350/
```

Board console: `demo` plays itself; `island 3` starts at island 3's raft.

## Where things are

`game/` holds rules and drawing (no hardware), `fw/` connects buttons and screen, `art/` cuts AI images into pixel code, `tools/route.py` lays out islands, and `AGENTS.md` covers changes. MIT license.

Tests (`game/`):

```sh
cargo +nightly test --release
```
