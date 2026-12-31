# Pie Rush, a BattleBoy game

It runs on the BattleBoy, a two-player handheld, and in a browser. Both need bb_common beside this
directory: if `../bb_common` is missing, `git clone https://github.com/alex-berliner/bb_common ../bb_common`.

- **Someone wants to test, try, play or see the game:** run `../bb_common/tools/web.sh` here. It
  builds the game and opens it in their browser. Do not only tell them the command.
- **After changing the game:** run it again. The open page reloads itself. If the build fails the
  page keeps the last good build, so fix the error before saying it is updated.
- **Someone wants it on the device:** see "Start a game" in `../bb_common/README.md`. This replaces
  the game on the board.

## How it is put together

- `game/`: the rules and the drawing, with no hardware in them. `src/lib.rs` holds the rules and every price and speed (at the top; each island raises them by its `prices` percentage), `src/belts.rs` how belts are laid and how things ride on them, `src/pilot.rs` a player that plays by itself, `src/draw.rs` the picture, `src/island.rs` what an island is made of.
- `fw/`: buttons in, frames out. Type `demo` in the console to let the game play itself, or `island 3` to start on the raft to that island.
- **The five islands are in `tools/route.py`.** Change them there, then run `python3 -I tools/route.py game/src/plans.rs`. It finds belts that solve each island and stops when there are none. Those belts are the printed trails of islands 1 and 2, and what the self-player builds on 3 to 5, where a person lays their own. Never edit `plans.rs` by hand.
- **After changing an island, a price or a speed:** run `cargo +nightly test --release` in `game/`. It lays belts by hand, builds every island and lets it run alone, plays the whole game with two players and with one, and lets two careless players make a mess that then has to be put right. It also times each island for a player who stops to think: two to three minutes, and three to five on the last two.
- **Belts must not back up.** A tree or a machine sends only what the other end of its belt has use for (`wanted` in `belts.rs`). A test measures how much stands still on every finished island.
- **Both players need something to do.** Every island has a tree or two without a belt in the plan, for the player who carries. Island 1 is half an island each: an oven, a tree with a trail and one without. The test of the island times prints how much of the time each self-player finds nothing to do.
- **A belt that touches a machine's stone connects, on any side.** A machine takes in what a belt runs into its stone, and hands out to every line that starts beside it (`intake` and `starts_at` in `belts.rs`). It sends only what the other end has use for (`sends` in `lib.rs`). A line that only goes past takes nothing. The planned lines go one tile further, onto the stone, which works as well.
- **A search along the belts has a limit** (`STEPS` in `belts.rs`): players lay belts in loops, and a frame has to stay short on the chip.
- **START** pauses the game and shows how belts work. It is the only help there is after the raft.
- **The shop on island 5:** buying it puts tables in the yard. Pies wait on the counter, a player takes them from the front of the shop to the guests, and each table pays double. Boxes from the packing table still sell by themselves. The home is at the back of the farm.
- **Nothing may leave a player stuck.** Walking over belts moves nobody, the stand buys everything (the shop puts pies on its counter instead, and guests keep coming for them), a belt taken back returns its full price, and what a machine cannot use falls off the belt.
- **To see frames without a browser:** `cargo +nightly run --release --example shots -- <dir>` in `game/` saves pictures. With `-` in place of the folder it streams raw frames for ffmpeg.
- `art/`: `src/art.rs` and `src/ending.bin` are made from the pictures in `art/gemini-img`. In this order: `python3 -I art/down.py art art`, `python3 -I art/sprites.py art`, `python3 -I art/gen.py art game/src/art.rs --inks`, `python3 -I art/more.py art`, `python3 -I art/gen.py art game/src/art.rs`. Never edit `art.rs` by hand.
- The background has to stand still: the screen sends only the 16x16 tiles that changed. The test stops at 240 of the 600 in one frame; the game now uses about 200 at most, on island 5.
