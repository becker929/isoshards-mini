# Isoshards Mini

A small isometric life-support game, drawn in marker (`index.html` and `page/`, with its rules in `sim_wasm.js`), with a gameplay film made from the real game (`render_video.py`) and a page to watch or save it (`video.html`).

This is the engine behind **Honeycluster**. **Play it:** https://anthonybecker.me/honeycluster/

Or download the repo and open `index.html` in a browser. Nothing to install.

## How it plays
Keep the crew alive, open up the land around you, and light the beacon. Every game has its own land.

**The start.** Three people land with a pile of crates. Place the habitat on any plot at home, then build something for power, water, air and food. Time waits until that first base stands, and everyone helps, so building is quick. Then the lander leaves.

**The big ship.** It comes on day 10 and hopes for three things: open land, a strong machine, and a crew of five. Each one is worth 20 parts, and all three get you a faster builder.

| Resource | How it flows |
| --- | --- |
| Power | A stream. Sun, wind or steam, and batteries keep some for the night. |
| Water | A loop. Crew drink it, a filter or still cleans it, and some is always lost. Farms keep what they drink. The bar shows used water beside the clean. Ice drills and dew nets add new water. |
| Air | Made from water. |
| Food | Comes in harvests. Farms drink water. |
| Parts | Come by ship, from goals, and from a workshop. They pay for building and land. |
| Ore | Dug up in the crater, or falls from the sky. Makes parts, and pays to improve machines. |
| Ideas | A lab thinks them up. Pick one of three each time. |
| Mood | Happy crew work faster. |

**Land.** Each game has one finite piece of land, made of nine clusters of seven cells. All of it is there from the start, and you begin somewhere random in it. Clouds cover what nobody has seen. Send someone to look at the ground next to yours, then open it for parts: in 1 to 3 shifts the builder draws the grid. Some cells hold ice, trees or craters, and stay as they are.

| Land | What it is good for |
| --- | --- |
| Ice field | Machines wear slower. Ice drill. |
| Meadow | Food grows half again as fast. Orchard. |
| Sunny ridge | Half again as much sun and wind. Sun tower. |
| Crater | Mine for ore. |
| Hot spring | Steam plant. Lifts the mood. |
| Lookout hill | The beacon. Always one of the furthest places from home. |
| Open ground | Nothing special, but more room. |

Your first ground stays as good as any other. Nothing breaks for good while you keep it up, and nobody has to move.

**Worlds.** One thing is true for the whole game: gentle, dim, dry, stormy, rocky or cold. Each makes something harder and something else better.

**Neighbors.** Machines on touching cells can help or bother each other.

| This | next to | does |
| --- | --- | --- |
| Reactor, steam plant | farms, still, algae tank | Warmth: a quarter more |
| Water tower, fish pond | other farms | Watering: a fifth more |
| Storage of any kind | what fills it | 15% more |
| Mine | workshop | 40% more parts |
| School, telescope | lab | Ideas come 30% faster |
| Sun tower, windmill, water tower, telescope, ice drill | solar panels, sun tower | Shade: a quarter less |
| Orchard, moss, fish pond | places for people | Better mood |
| Reactor, workshop, mine, ice drill | places for people | Noise: worse mood |

Tap a machine in the build menu once to see it on the plot, with lines to its neighbors. Tap it again to build it.

**Time**, shortest loop to longest: a shift (20 s), a day (3 shifts, the last is night), a supply ship (every 2 days), a crew shuttle (every 4 days). Weather and visitors come in between, and show on the calendar one shift ahead.

**Building**: 35 machines. Double tap an empty plot, pick what you need, then pick a machine. Every need has cheap, weak options and strong, expensive ones. There is one builder until you have a drone dock.

**Crew**: each has a trait, and gets better at their own kind of work. A skilled one looks after those machines alone.

**The beacon** has four steps. Then you light it, and it has to shine for a whole day, with a heavy draw on your power and a storm overhead. If the power goes out it waits, and nothing is lost. At the end you get a picture of your base with its story. Then keep going if you like. The base is saved every shift.

**Touch**
- **Tap** something to see its name. If it is in trouble, the tap also sends help. Tap a docked ship, a fallen rock, or a lab with an idea to deal with it.
- **Tap a crew member, then a machine** to send them. Each works best with their own color.
- **Double tap** for details and actions. That includes the dotted ground: someone can go and look at it, and then you can open it.
- **Tap a crew member, then dotted ground** to send that one to look.
- A mark at the edge of the screen is trouble out of sight. Tap it to go there.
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
| `rules_trace.txt` | 12 reference games that catch any change to the rules |
| `scripts/replay.py` | Plays recorded games again, each under its own rules |
| `RULES.md` | How to change a rule, and how games are recorded |
| `AGENT_GUIDE.md` | Design pillars and autonomous iteration playbook for `"improve isoshards mini"` |

## Commands
The game can record itself: its seed and every order, never who is playing. This repo sends nothing anywhere. A site that hosts the game can ask for the recordings, and then the menu has a switch. See `RULES.md`.

Building the rules needs Rust with the `wasm32-unknown-unknown` target, and Node for the checks. Filming needs Google Chrome on a Mac, and `ffmpeg`.

```bash
# Serve it at http://localhost:8086/
python3 serve.py

# Build the rules after changing them, and run the tests
./scripts/build_sim.sh

# Press every button by touch, in three games (needs Google Chrome)
python3 scripts/press_every_button.py

# Simple players, with slow, human-like hands
./target/release/isoshards-eval --ladder --person

# Film 88 s of gameplay (takes about two and a half minutes)
python3 render_video.py

# Optional parameterized render
python3 render_video.py --scenario eclipse --duration 30 --seed 7
```

## License
MIT. See `LICENSE`.
