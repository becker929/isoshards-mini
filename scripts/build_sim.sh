#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export PATH="$CARGO_HOME/bin:/opt/homebrew/bin:$PATH"

echo "[1/4] Building native isoshards-eval (release)..."
cargo build --release -p isoshards-eval

echo "[2/4] Building isoshards-wasm (wasm32-unknown-unknown, release)..."
cargo build --release -p isoshards-wasm --target wasm32-unknown-unknown

WASM_PATH="target/wasm32-unknown-unknown/release/isoshards_wasm.wasm"
WASM_BYTES=$(wc -c < "$WASM_PATH" | tr -d ' ')
echo "      WASM size: ${WASM_BYTES} bytes"

echo "[3/4] Generating sim_wasm.js (scripts/bridge.js with the WASM inside)..."
python3 - "$WASM_PATH" "$ROOT_DIR/sim_wasm.js" <<'PY'
import base64, sys

wasm_path, out_path = sys.argv[1], sys.argv[2]
raw = open(wasm_path, "rb").read()
b64 = base64.b64encode(raw).decode("ascii")

js = open("scripts/bridge.js", encoding="utf-8").read()
js = js.replace("__WASM_B64__", b64).replace("__WASM_BYTES__", str(len(raw)))

with open(out_path, "w", encoding="utf-8") as f:
    f.write(js)
print(f"      Wrote {out_path} ({len(js)} bytes)")
PY

echo "[4/4] Running the tests (12 reference games in rules_trace.txt) + Node.js WASM smoke test..."
cargo test --release --workspace --quiet
if command -v node >/dev/null 2>&1; then
  for f in sim_wasm.js page/*.js; do node --check "$f"; done
  node -e '
    const { loadIsoshardsWasmSimSync } = require("./sim_wasm.js");
    const sim = loadIsoshardsWasmSimSync();
    sim.init(42);
    let uiCount = 0;
    // Nothing runs until the first base stands
    for (let i = 0; i < 400; i++) sim.step(0.05);
    if (sim.readState().introDone || sim.readState().time !== 0) throw new Error("the clock did not wait for the habitat");
    if (sim.build("s1", "solar") || !sim.build("s0", "hab")) throw new Error("the habitat must come first");
    ["solar", "filter", "maker", "planter"].forEach((type, i) => { if (!sim.build("s" + (i + 1), type)) throw new Error("cannot build the first " + type); });
    for (let i = 0; i < 2000 && !sim.readState().introDone; i++) sim.step(0.05);
    let st = sim.readState();
    if (!st.introDone || st.machines.length !== 5 || st.crew.length !== 3) {
      throw new Error("First base mismatch: " + JSON.stringify({ introDone: st.introDone, m: st.machines.length, c: st.crew.length }));
    }
    for (let i = 0; i < 200; i++) {
      sim.step(0.05, -1);
      uiCount += sim.drainUiEvents().length;
    }
    st = sim.readState();
    if (st.crew.length !== 3 || uiCount === 0) {
      throw new Error("First base crew/ui mismatch: crew=" + st.crew.length + " ui=" + uiCount);
    }
    // Every method the page calls must exist, or a button dies quietly
    const fs = require("fs");
    const page = fs.readdirSync("page").filter((f) => f.endsWith(".js")).map((f) => fs.readFileSync("page/" + f, "utf8")).join("\n");
    if (!page.includes("wasmSim.")) throw new Error("page/ never calls the rules: is this check looking in the right place?");
    const gone = [...new Set([...page.matchAll(/wasmSim\.(\w+)\(/g)].map((m) => m[1]))].filter((k) => typeof sim[k] !== "function");
    if (gone.length) throw new Error("page/ calls missing bridge methods: " + gone.join(", "));
    // Put Maya (ci=0) on the panels, send someone to look around, and build a battery
    const taken = st.machines.map((m) => m.id);
    const free = sim.world.slots.find((s) => s.region === 0 && s.plot && !taken.includes(s.id)).id;
    if (!sim.assignCrew(0, st.machines.find((m) => m.type === "solar").id)) throw new Error("assignCrew failed");
    if (!sim.lookAt(sim.world.regions.findIndex((_, i) => sim.canLook(i)))) throw new Error("lookAt failed");
    if (!sim.build(free, "battery")) throw new Error("build battery failed");
    for (let i = 0; i < 100; i++) { sim.step(0.05, -1); sim.drainUiEvents(); }

    // Exact save/load roundtrip via base64
    const b64 = sim.exportSaveB64();
    const sim2 = loadIsoshardsWasmSimSync();
    if (!sim2.importSaveB64(b64)) throw new Error("importSaveB64 failed");
    for (let i = 0; i < 400; i++) {
      sim.step(0.05, -1); sim.drainUiEvents();
      sim2.step(0.05, -1); sim2.drainUiEvents();
    }
    const a = sim.readState(), b = sim2.readState();
    for (const k of ["time", "day", "shift", "pwr", "h2o", "o2", "bio", "parts", "mood"]) {
      if (a[k] !== b[k]) throw new Error(`Save/load mismatch on ${k}: ${a[k]} !== ${b[k]}`);
    }
    console.log(`      Node.js WASM smoke + save/load roundtrip OK (day=${a.day}, machines=${a.machines.length}, crew=${a.crew.length}, save=${b64.length} b64 chars)`);

    // Games played by dice in WebAssembly, at uneven frame rates, closed and opened again half way.
    // The native program must replay each of them exactly.
    fs.rmSync("target/tapes", { recursive: true, force: true });
    fs.mkdirSync("target/tapes", { recursive: true });
    for (let seed = 1; seed <= 8; seed++) {
      let roll = seed * 7919;
      const dice = (n) => { roll = (Math.imul(roll, 1103515245) + 12345) >>> 0; return Math.floor(roll / 4294967296 * n); };
      let g = loadIsoshardsWasmSimSync(), held = -1;
      g.init(seed * 1234567);
      const rule = g.rules, types = Object.keys(rule.types);
      for (let frame = 1; frame < 60000; frame++) {
        g.step([1 / 120, 1 / 60, 0.0173, 0.05][dice(4)], held);
        g.drainUiEvents();
        if (frame % 20) continue;
        const s = g.readState();
        if (s.gameOver) break;
        if (s.hold) g.keepGoing();
        const spot = g.world.slots[dice(s.introDone ? 63 : 7)].id;
        if (!s.machines.length) g.build(spot, "hab");
        [() => g.build(spot, s.introDone ? types[dice(types.length)] : ["solar", "filter", "maker", "planter", "battery"][dice(5)]), () => g.lookAt(dice(9)), () => g.buyLand(dice(9)), () => g.upgradeSlot(spot), () => g.tuneSlot(spot),
          () => { const m = s.machines.filter((m) => m.condition < 50 || m.telegraph > 0)[0]; if (m) g.assignCrew(dice(3), m.id); },
          () => { if (s.ship) { s.ship.cargo.forEach((c) => g.takeCargo(c.id)); g.takeCrew(0); g.takeDeal(0); } },
          () => { if (s.drops[0]) g.takeDrop(s.drops[0].dropId); }, () => { if (s.ideaPool[0]) g.takeIdea(s.ideaPool[0]); },
          () => g.petCat(), () => { held = held < 0 && s.crew.length ? s.crew[0].nameId : -1; }, () => g.sendHome(dice(3))][dice(12)]();
        if (frame === 6000) {
          const save = g.exportSaveB64(), tape = g.exportTapeB64();
          g = loadIsoshardsWasmSimSync();
          g.init(99);
          if (!g.importSaveB64(save) || !g.resumeTapeB64(tape)) throw new Error("the recording did not go on after loading");
          held = -1;
        }
      }
      fs.writeFileSync(`target/tapes/${seed}.json`, JSON.stringify({ id: "dice" + seed, rules: rule.id, tape: g.exportTapeB64() }));
    }
  '
  ./target/release/isoshards-eval --replay target/tapes
fi
echo "Done."
