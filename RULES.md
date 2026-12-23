# The rules live once

`crates/isoshards-sim` holds every rule and every number. The search runs it as native code. The page runs the same code as WebAssembly (`sim_wasm.js`). `page/` adds words, drawings, touch and sound.

## Changing a rule or a price
1. Edit `crates/isoshards-sim/src/tables.rs` (numbers) or `step.rs` (what happens each moment). Prices are in `MACH_SPECS`, `LAND_SPECS`, `DEALS` and `GOALS`.
2. Run `BLESS=1 cargo test --release -p isoshards-sim`. It records the 12 reference games in `rules_trace.txt` again, under the new rules.
3. Run `./scripts/build_sim.sh`. It builds, runs the tests, and writes `sim_wasm.js`. The live page uses that file at once, so tune in a copy of the folder.
4. Commit the Rust, `rules_trace.txt` and `sim_wasm.js` together.

If the reference games fail and you did not mean to change a rule, you broke one. Do not bless it.

## Who owns what
| File | Holds |
| --- | --- |
| `crates/isoshards-sim/src/tables.rs` | Every price, number and list |
| `game.rs`, `entities.rs` | The state of a base, and questions about it |
| `world.rs` | The land of one game, made from its seed: clusters, cells, what touches what |
| `near.rs` | What neighbors do for each other |
| `orders.rs` | What a player can do |
| `step.rs`, `workers.rs`, `route.rs` | Time passing, robots and crew, walking |
| `tape.rs` | Records a game as its seed and orders, and plays it back |
| `maths.rs` | Sine, cosine and distance that give the same digits everywhere |
| `save.rs`, `events.rs`, `rng.rs` | Saves, news for the page, dice |
| `rules_json.rs` | Hands the numbers to the page |
| `landing.rs` | The start, before the clock runs, and the big ship of day 10 |
| `stage.rs` | Sets a scene for the film and tests: `set parts 134`, `machine hill1 beacon` |
| `crates/isoshards-wasm/src/lib.rs` | The functions the page can call |
| `scripts/bridge.js` | Wraps those functions for JavaScript. `sim_wasm.js` is made from it, so never edit that one |
| `page/` | Words (`TYPE_LINES`, `LAND_WORDS`, `GOAL_WORDS`), drawing, touch, sound |

## Recorded games
The page records each game: its seed, and every order with the moment it was given. The same rules then play the same game, to the last digit, in a browser or in the native program.

- `./target/release/isoshards-eval --replay FOLDER [--orders] [--json PATH]` replays games played under today's rules.
- `python3 scripts/replay.py FOLDER` also handles older ones: it builds the rules each game was played with. Add `--now` to try those players' orders under today's rules.
- The page sends its games only if the host adds `<meta name="games" content="URL">` (`page/share.js`). It posts `{id, rules, tape}`. The id is random and new for each game. The menu has a switch.
- A new thing a player can do needs a line in `Order` (`tape.rs`), at the end of `code` and `from_code`. In `isoshards-wasm`, orders go through `order(...)`, or they are missing from the recording.
- Commit rules before anyone plays them, or their games cannot be replayed later.

## Traps
- Use `maths.rs`, never `x.sin()` or `x.hypot(y)`: the built-in ones can differ between a browser and a computer. A test checks this.
- Do not let anything outside the rules (the clock, the page's dice, the frame rate) change a game. Time only moves in ticks.
- `state` in the page is a copy, made again after every step. Writing to it changes nothing. Use an order, or `GAME.stage(...)` in the film.
- Panels ask Rust (`allowed`, `landCost`, `betterOf`, `canPayTune`...). Do not work out a price in the page.
- A new machine needs its line in `TYPE_LINES` and a drawing in `DRAW`.
- A few sentences in the page still say a number in words, such as "a quarter more". Change those by hand.
- The land belongs to a game, not to the rules table. The page reads it with `readLand()` after a new game and after loading one. Clusters are `r0` (home) to `r8`, cells `hab` and `s1` to `s62`.
- A save holds the land's seed, not the land. A change to `World::new` moves the ground under old saves, so it needs a new save version too.
- Neighbor sums are kept on each machine. Call `relink()` when a machine is finished, swapped or taken down.
- A change to what a save holds needs a new `SAVE_VERSION` in Rust and a new `SAVE_KEY` in the page.
