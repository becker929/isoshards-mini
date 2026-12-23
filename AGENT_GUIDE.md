# Isoshards Mini — Agent Iteration Guide

Use this guide whenever the user says **"improve isoshards mini"** or a parameterized variant such as:
- *"greatly improve isoshards mini graphics for scenario XYZ"*
- *"improve isoshards mini gameplay pacing during eclipses"*
- *"polish isoshards mini audio and particles"*

If `local/NOTES.md` exists, read it first: it holds what is true only on this machine. This repo is public, so keep names, home paths, private addresses and keys out of it.

## 1. Autonomous Execution Protocol
Do not ask for permission to choose improvements unless genuinely blocked. Execute end-to-end:
1. **Inspect live files**: Read `page/` and `render_video.py` before editing.
2. **Scope to parameters**:
   - **Magnitude** (*"improve"* vs *"greatly improve"*): Scale ambition from a focused polish pass to a substantial visual/mechanical upgrade.
   - **Focus** (*"graphics"*, *"gameplay"*, *"audio"*, *"feel"*, *"balance"*): Concentrate changes in that area while preserving everything else.
   - **Scenario** (*"for scenario XYZ"*): Ensure both `page/` and `render_video.py` (via `--scenario`) explicitly showcase scenario `XYZ` in the rendered video.
3. **Change `page/` only (except rules and audio/autoplayer)**: rules are in Rust, see `RULES.md`. `render_video.py` films the real page (`index.html#film`), so there is no second drawing to update. Touch the renderer only for the autoplayer (`PLAYER_JS`), a new `--scenario`, or audio parity (section 0 of `render_video.py` synthesizes the offline MP4 track because headless Chrome runs with `--mute-audio`).
4. **Validate offline (`RequiresNetworkAccess: false`)**:
   - Run `python3 scripts/press_every_button.py`: every button and gesture, in three games.
   - Run `node --check` on each file in `page/`. They are plain scripts sharing one scope, loaded in the order in `index.html`: they must also open from disk, so no modules. A name may be declared only once across them.
5. **Render & deliver video**:
   - Run `python3 render_video.py` (with `--scenario` if tailored) to produce a real-time 1× H.264 `yuv420p` (`-movflags +faststart`) `gameplay.mp4` (about 1.7 s per second of film).
   - Report concisely what changed, the render speed/size, and point the user to `/video.html` (iOS downloadable video) and `/` (live playable build) on the server in `local/NOTES.md`.
   - Commit the change (local git), so `/progress/` lists it as done.

## 2. Design Guardrails
- **Marker look, lofi** (the designer, 21 Dec 2026): paper, wobbly ink lines, streaky marker fills. No pixel art, bitmap fonts, gradients or glow. The point is to focus on the design, so draw less, not more. Use the helpers: `seg`, `oval`, `prism`, `box`, `tank`, `wash`, `pen`.
- **Quiet field** (same request): labels are never always up. Words appear only when something just happened or the player is tapping something, and then they leave.
  - Single tap: the name shows for about 2 seconds. If the thing is in trouble, the tap also sends help. A healthy machine is never disturbed.
  - Tap crew, then a machine: sends them.
  - Double tap: details in the bottom sheet, with its actions (send, rest, build, swap).
  - News is one short line in the toast (`say`), said once when it changes. A name on the field is `pop`.
- **The drawing carries the state**: color level = condition, grey = no power, `!` = worn, rays = surge, drop = tired, z = resting, plus = can build (colored when affordable), dashed ground = can look or open, clouds = nobody has been there, green or red arrow = neighbor, a closing ring = being built. Try a drawing before adding a word.
- **HUD**: four stock bars, parts, and the 12-shift calendar. Numbers live in the sheet behind a tap.
- **Phone**: text 16px or larger, targets 44px or larger, colored text uses `TEXT_HUE`.
- **Plain words**: power, water, air, food, parts. Short sentences.
- **Building** (the designer, 21 Dec 2026): every problem has a cheap, weaker option and a strong, expensive one. Building goes through a menu and is slow. No pushing machines around.
- **Time** (same request): shift < day < delivery window < crew transfer window. Keep that nesting (`SHIFT_SEC`, `DAY_SHIFTS`, `SUPPLY_AT`, `CREW_AT`).
- **The start** (same designer, 22 Dec 2026): the game never sets things up for you. You land with supplies and build everything, the habitat too. Nothing can go wrong before the first base stands, and the crates always hold enough to finish it.
- **Close calls** (same day): being saved by a supply ship was the best moment of a real game. A ship must be able to save people who are still alive, and the story tells it.
- **Say why**: filters cannot help when no used water is left. A real game was lost with three idle filters, because nothing showed it.
- **Flow**: resources should differ in how they move (stream, loop, converted, harvest, shipped), not just in color. Numbers are in `MACH_SPECS` and `step_flow` in the Rust rules.
- **Audio** (the designer, 21 Dec 2026): warm, cozy lofi energy—never harsh 8-bit square/sawtooth waves or stiff classical themes. Both `page/sound.js` (Web Audio API) and `render_video.py` (44.1 kHz stereo Python stdlib, lines 32–529, 192 kbps AAC) share **"Paper Orbit"** (96 BPM, 16-bar / 40s Fmaj9 groove with Rhodes, rosewood marimba A/B melody, warm bass, and soft brushed percussion) plus 13 harmonic F-major-pentatonic tactile SFX (`tap`, `dispatch`, `weld`, `repair`, `defuse`, `build`, `crate`, `full`, `warn`, `fault`, `eclipse`, `dawn`, `death`). Keep `index.html` and `render_video.py` audio in sync; `index.html` also adapts the music low-pass filter to `state.eclipseMix` and ducks on pause via `updateAudio()`.
- **Land** (the designer, 22 Dec 2026): each game has one finite land mass, and home starts somewhere random in it. Expanding means unlocking and preparing (gridding) ground that is already there, never creating it. It costs resources and time.
- **Banned** (the designer, 22 Dec 2026): old ground or old machines failing for good, or anything else that forces the player to leave the early place. Things last for as long as they are kept up. This idea has come up more than once. Do not propose it again, and do not make the first cluster worse than the others.
- **Neighbors** (same day): machines affect the ones beside them. Show it before paying, with lines and a number, not with more text.
- **A different world each game** (same day): land, contents and one big condition change. What is out there stays hidden until someone looks.
- **The beacon is a last stand** (same day): a day of light through a storm, then a picture of the base with its story.
- **Rules live once, in Rust** (`crates/isoshards-sim`). Read `RULES.md` before changing a rule or a price.
- **Balance check**: `./target/release/isoshards-eval`, built by `./scripts/build_sim.sh`. Tune in a copy of the folder, never in the live one.
  - `--ladder --person` plays the whole game with slow, human-like hands. Trust it over the perfect players: they never miss a surge, so surges only make them rich.
  - `--evolve-all --person` searches for the best plans for the whole game (about 30 seconds).
  - `--evolve` is a faster, older search. It knows only the small machines: no land, ideas or beacon.
  - 22 Dec 2026 result with the build-it-yourself start, slow hands, 240 seeds, stopped at day 60 (medians): cheap machines and no new land last 9 days, strong ones 60, a sensible plan that expands 51, and one that ignores neighbors 48. Going for the beacon wins 95% of games, around day 26, and 94 to 97% in every kind of world. Evolved plans can stay home for all 60 days, and that is fine.

## 3. Performance and Stack
- Smooth per-frame `stepSim(dt)` (`dt <= 0.05`). No `backdrop-filter`, no `ctx.setLineDash`, no per-frame gradients.
- Marker fills are cached patterns (`paint(color, tone)`); keep the set of colors and tones small. A tone that changed every frame once filled a phone's memory and made it reload the page. `python3 scripts/check_long_play.py` plays four minutes and checks for that.
- A phone can close the page without warning. The game saves every second, with the camera and the open panel, and time waits for the first touch after coming back. The same script crashes the page to check it.
- Scene `dpr` is capped at `1.5` on phones. Words go on the `#labels` canvas at native `dpr` (max 3).
- `index.html` loads `sim_wasm.js` and `page/`; a new file there needs a lowercase name, or `serve.py` refuses it. `video.html` is a single file. No CDN. `render_video.py`: Python stdlib, Google Chrome and ffmpeg.
- Size bars by `width` (`setBar`), never `scaleX`: scaling slides the marker stripes and reads as flicker.
- The film shows every tap and gesture, and its tour (`BEATS` in `PLAYER_JS`) always pans, twists and pinches the camera. A double tap must read as two taps: the designer could not see it in the first films. The jump to day 18 is a staged base (`GAME.stage`), not a played one. Gestures go through the real pointer handlers.
- Never run live HTTP probes against `serve.py` while iterating. Load `index.html#film` from disk and drive `GAME.frame(dt, now)`.
