# Isoshards Mini

A small isometric life-support game, drawn in marker (`index.html` and `page/`, with its rules in `sim_wasm.js`), with a gameplay film made from the real game (`render_video.py`) and a page to watch or save it (`video.html`).

This is the engine behind **Honeycluster**. **Play it:** https://anthonybecker.me/honeycluster/

Or download the repo and open `index.html` in a browser. Nothing to install.

## How it plays
Keep the crew alive, open up the land around you, and light the beacon.

| Resource | How it flows |
| --- | --- |
| Power | A stream. Sun, wind or steam, and batteries keep some for the night. |
| Water | A loop. Crew drink it, a filter or still cleans it, and some is always lost. Ice drills and dew nets add new water. |
| Air | Made from water. |
| Food | Comes in harvests. Farms drink water. |
| Parts | Come by ship, from goals, and from a workshop. They pay for building and land. |
| Ore | Dug up in the crater, or falls from the sky. Makes parts, and pays to improve machines. |
| Ideas | A lab thinks them up. Pick one of three each time. |
| Mood | Happy crew work faster. |

**Land.** Six pieces, each good for something. A piece costs parts, and the builder needs 2 or 3 shifts to open it.

| Land | What it is good for |
| --- | --- |
| Ice field | Machines wear slower. Ice drill. |
| Meadow | Food grows half again as fast. Orchard. |
| Sunny ridge | Half again as much sun and wind. Sun tower. |
| Crater | Mine for ore. |
| Hot spring | Steam plant. Lifts the mood. |
| Lookout hill | The beacon. Needs three open lands first. |

The old deck wears machines out faster every day, and its machines can be improved once. New ground is kinder, and machines there can be improved twice.

**Time**, shortest loop to longest: a shift (20 s), a day (3 shifts, the last is night), a supply ship (every 2 days), a crew shuttle (every 4 days). Weather and visitors come in between, and show on the calendar one shift ahead.

**Building**: 35 machines. Double tap an empty plot, pick what you need, then pick a machine. Every need has cheap, weak options and strong, expensive ones. There is one builder until you have a drone dock.

**Crew**: each has a trait, and gets better at their own kind of work. A skilled one looks after those machines alone.

**The beacon** has four steps. Finish them and you win, then keep going if you like. The base is saved every shift.

**Touch**
- **Tap** something to see its name. If it is in trouble, the tap also sends help. Tap a docked ship, a fallen rock, or a lab with an idea to deal with it.
- **Tap a crew member, then a machine** to send them. Each works best with their own color.
- **Double tap** for details and actions. That includes the dotted ground: it is land you can open.
- Rays mean a surge: get someone there in 3.4 seconds and earn parts.
- Drag to pan, pinch to zoom, twist to turn.

## Files
| File | Purpose |
| --- | --- |
| `index.html` | The game's page (served at `/`): the bars, buttons and sheet |
| `page/` | What the page does: `sound`, `rules` (words, and a copy of the state), `pen` (marker lines), `draw` (the field), `panel` (details), `main` (fingers, frame loop), `style.css` |
| `render_video.py` | Films the real game with headless Chrome and `ffmpeg` -> `gameplay.mp4` |
| `video.html` | Minimal iOS-downloadable video wrapper (served at `/video.html`) |
| `gameplay.mp4` | The film. Not in git: make it with `render_video.py` |
| `serve.py` | Small local server: the game, the video and a read-only `/progress/` page |
| `crates/` | The rules, in Rust. One copy for the page and the search |
| `sim_wasm.js` | The rules as the page loads them. Made by `scripts/build_sim.sh` |
| `isoshards-eval/` | Automatic players: simple ones, evolved ones, and a slow, human-like one |
| `rules_trace.json` | 12 reference games that catch any change to the rules |
| `RULES.md` | How to change a rule |
| `AGENT_GUIDE.md` | Design pillars and autonomous iteration playbook for `"improve isoshards mini"` |

## Commands
Building the rules needs Rust with the `wasm32-unknown-unknown` target, and Node for the checks. Filming needs Google Chrome on a Mac, and `ffmpeg`.

```bash
# Serve it at http://localhost:8086/
python3 serve.py

# Build the rules after changing them, and run the tests
./scripts/build_sim.sh

# Simple players, with slow, human-like hands
./target/release/isoshards-eval --ladder --person

# Film 88 s of gameplay (takes about two and a half minutes)
python3 render_video.py

# Optional parameterized render
python3 render_video.py --scenario eclipse --duration 30 --seed 7
```

## License
MIT. See `LICENSE`.
