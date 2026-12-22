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
    sim.fastForwardIntro(0.05);
    let st = sim.readState();
    if (!st.introDone || st.machines.length !== 5 || st.crew.length !== 1) {
      throw new Error("Intro state mismatch: " + JSON.stringify({ introDone: st.introDone, m: st.machines.length, c: st.crew.length }));
    }
    // Step 10 seconds so all 3 starter crew arrive and UI events fire
    let uiCount = 0;
    for (let i = 0; i < 200; i++) {
      sim.step(0.05, -1);
      uiCount += sim.drainUiEvents().length;
    }
    st = sim.readState();
    if (st.crew.length !== 3 || uiCount === 0) {
      throw new Error("Post-intro crew/ui mismatch: crew=" + st.crew.length + " ui=" + uiCount);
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
  '
fi
echo "Done."
