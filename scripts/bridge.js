// Made by scripts/build_sim.sh from crates/ and scripts/bridge.js. Do not edit sim_wasm.js by hand.
// Single-source-of-truth Rust simulation engine (__WASM_BYTES__ bytes raw WASM).
(function (root) {
  "use strict";

  const WASM_B64 = "__WASM_B64__";

  const KINDS = ["pwr", "h2o", "o2", "bio", "work", "home", "hab"];
  const UI_COLORS = ["pwr", "h2o", "o2", "bio", "work", "home", "hab", "star", "bad", "ink", "grey"];
  const CREW_STATES = ["idle", "walking", "service", "overdrive", "rest", "dead"];
  const BOT_STATES = ["idle", "fly", "weld"];
  const SHIP_KINDS = ["supply", "crew", "trader"];
  const TRAIT_IDS = ["quick", "handy", "sturdy", "sleeper", "cheer", "owl", "small", "lucky"];
  const SOUNDS = [
    "tap", "dispatch", "weld", "repair", "defuse", "build", "crate",
    "full", "warn", "fault", "eclipse", "dawn", "death"
  ];
  const DEATH_CAUSES = [
    "",
    "The air ran out after the power failed",
    "The air ran out after the water did",
    "The air ran out",
    "The water ran out",
    "The food ran out"
  ];
  // Prices, places, crew and goals all come from the rules (rules_json in Rust)
  let RULES = null, MACH_TYPES, LAND_IDS, WEATHER_IDS, CARGO_IDS, IDEA_IDS, GOAL_IDS, CREW_DEFS, HOMES, DEALS, SLOT_META, SLOT_NAMES;
  let SLOT_IDX, MACH_IDX, LAND_IDX, CARGO_IDX, IDEA_IDX;
  function readRules(ex) {
    if (RULES) return;
    const ptr = ex.sim_rules(), len = ex.sim_rules_len();
    RULES = JSON.parse(new TextDecoder().decode(new Uint8Array(ex.memory.buffer, ptr, len)));
    const ids = (list) => list.map((o) => o.id);
    const index = (list) => Object.fromEntries(list.map((id, i) => [id, i]));
    MACH_TYPES = Object.keys(RULES.types);
    LAND_IDS = ids(RULES.lands);
    WEATHER_IDS = RULES.weather;
    CARGO_IDS = ids(RULES.cargo);
    IDEA_IDS = RULES.ideas;
    GOAL_IDS = ids(RULES.goals);
    CREW_DEFS = RULES.crew;
    HOMES = RULES.homes;
    DEALS = RULES.deals;
    SLOT_META = RULES.slots;
    SLOT_NAMES = ids(SLOT_META);
    SLOT_IDX = index(SLOT_NAMES); MACH_IDX = index(MACH_TYPES); LAND_IDX = index(LAND_IDS); CARGO_IDX = index(CARGO_IDS); IDEA_IDX = index(IDEA_IDS);
  }

  function toSlotId(slot) {
    if (typeof slot === "number") return slot | 0;
    const idx = SLOT_IDX[slot];
    return idx === undefined ? -1 : idx;
  }

  function decodeSite(v) {
    const n = v | 0;
    if (n < 0) return null;
    if (n >= 100) return LAND_IDS[n - 100] || null;
    return SLOT_NAMES[n] || null;
  }

  function decodeHurtCause(mask) {
    if (!mask) return "";
    const lack = [];
    if (mask & 1) lack.push("air");
    if (mask & 2) lack.push("water");
    if (mask & 4) lack.push("food");
    return "No " + lack.join(" or ");
  }

  function decodeBase64(b64) {
    if (typeof Buffer !== "undefined") {
      return Uint8Array.from(Buffer.from(b64, "base64"));
    }
    const bin = atob(b64);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
    return out;
  }

  function encodeBase64(bytes) {
    if (typeof Buffer !== "undefined") {
      return Buffer.from(bytes).toString("base64");
    }
    let bin = "";
    for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
    return btoa(bin);
  }

  class IsoshardsWasmSim {
    constructor(instance) {
      this.ex = instance.exports;
      this.mem = this.ex.memory;
      this.snapLen = this.ex.sim_snapshot_len();
      readRules(this.ex);
      this.rules = RULES;
    }

    init(seed = 1) { this.ex.sim_init(seed | 0); }
    setRecordUiEvents(enabled) { this.ex.sim_set_record_ui_events(enabled ? 1 : 0); }
    fastForwardIntro(dt = 0.05) { this.ex.sim_fast_forward_intro(dt); }
    step(dt, heldCrewNameId = -1) { this.ex.sim_step(dt, heldCrewNameId | 0); }
    nextShift() { this.ex.sim_next_shift(); }

    build(slot, ty) {
      const sid = toSlotId(slot);
      const mid = typeof ty === "number" ? (ty | 0) : (MACH_IDX[ty] ?? -1);
      return sid >= 0 && mid >= 0 && this.ex.sim_build(sid, mid) !== 0;
    }
    upgradeSlot(slot) {
      const sid = toSlotId(slot);
      return sid >= 0 && this.ex.sim_upgrade_slot(sid) !== 0;
    }
    tuneSlot(slot) {
      const sid = toSlotId(slot);
      return sid >= 0 && this.ex.sim_tune_slot(sid) !== 0;
    }
    scrapSlot(slot) {
      const sid = toSlotId(slot);
      return sid >= 0 && this.ex.sim_scrap_slot(sid) !== 0;
    }
    buyLand(land) {
      const lid = typeof land === "number" ? (land | 0) : (LAND_IDX[land] ?? -1);
      return lid >= 0 && this.ex.sim_buy_land(lid) !== 0;
    }
    assignCrew(ci, slot) {
      const sid = toSlotId(slot);
      return sid >= 0 && this.ex.sim_assign_crew(ci | 0, sid) !== 0;
    }
    sendHome(ci) { this.ex.sim_send_home(ci | 0); }
    takeCargo(cargo) {
      const cid = typeof cargo === "number" ? (cargo | 0) : (CARGO_IDX[cargo] ?? -1);
      return cid >= 0 && this.ex.sim_take_cargo(cid) !== 0;
    }
    takeCrew(optIdx) { return this.ex.sim_take_crew(optIdx | 0) !== 0; }
    takeDeal(dealIdx) { return this.ex.sim_take_deal(dealIdx | 0) !== 0; }
    dismissShip() { this.ex.sim_dismiss_ship(); }
    takeDrop(drop) {
      const id = typeof drop === "number" ? (drop >>> 0) : (parseInt(String(drop).replace(/^drop/, ""), 10) >>> 0);
      return this.ex.sim_take_drop(id) !== 0;
    }
    takeIdea(idea) {
      const iid = typeof idea === "number" ? (idea | 0) : (IDEA_IDX[idea] ?? -1);
      return iid >= 0 && this.ex.sim_take_idea(iid) !== 0;
    }
    petCat() { this.ex.sim_pet_cat(); }
    tapCrew(ci) { this.ex.sim_tap_crew(ci | 0); }
    toggleAlone(ci) { this.ex.sim_toggle_alone(ci | 0); }
    keepGoing() { this.ex.sim_keep_going(); }

    // Questions the panels ask. The answers live in Rust only.
    allowed(ty, slot) { return this.ex.sim_allowed(MACH_IDX[ty], toSlotId(slot)) !== 0; }
    landCost(land) { return this.ex.sim_land_cost(LAND_IDX[land]); }
    betterOf(slot) { const ty = this.ex.sim_better_of(toSlotId(slot)); return ty < 0 ? null : MACH_TYPES[ty]; }
    upgradeCost(slot) { return this.ex.sim_upgrade_cost(toSlotId(slot)); }
    canTune(slot) { return this.ex.sim_can_tune(toSlotId(slot)) !== 0; }
    canPayTune(slot) { return this.ex.sim_can_pay_tune(toSlotId(slot)) !== 0; }
    tuneCost(slot) { return this.ex.sim_tune_cost(toSlotId(slot)); }
    tuneOre(slot) { return this.ex.sim_tune_ore(toSlotId(slot)); }
    scrapValue(slot) { return this.ex.sim_scrap_value(toSlotId(slot)); }
    ideaCost() { return this.ex.sim_idea_cost(); }
    ideaReady() { return this.ex.sim_idea_ready() !== 0; }
    capOf(kind) { return this.ex.sim_cap_of(KINDS.indexOf(kind)); }
    maxCrew() { return this.ex.sim_max_crew(); }
    shipDown() { return this.ex.sim_ship_down(); }
    canDeal(dealIdx) { return this.ex.sim_can_deal(dealIdx) !== 0; }
    leavingCrew() { return this.ex.sim_leaving_crew(); }
    bestCrewFor(slot) { return this.ex.sim_best_crew_for(toSlotId(slot)); }
    windNow() { return this.ex.sim_wind_now(); }

    // Set a scene for the film or a test: 'set parts 134', 'machine hill1 beacon'. See stage.rs.
    stage(...lines) {
      for (const line of lines) {
        const bytes = new TextEncoder().encode(line);
        const ptr = this.ex.sim_import_save_ptr(bytes.length);
        new Uint8Array(this.mem.buffer, ptr, bytes.length).set(bytes);
        if (!this.ex.sim_stage(bytes.length)) throw new Error("Cannot stage: " + line);
      }
    }

    exportSaveBytes() {
      const ptr = this.ex.sim_export_save();
      const len = this.ex.sim_export_save_len();
      return new Uint8Array(this.mem.buffer, ptr, len).slice();
    }
    exportSaveB64() {
      return encodeBase64(this.exportSaveBytes());
    }
    importSaveBytes(bytes) {
      const ptr = this.ex.sim_import_save_ptr(bytes.length);
      new Uint8Array(this.mem.buffer, ptr, bytes.length).set(bytes);
      return this.ex.sim_import_save(bytes.length) !== 0;
    }
    importSaveB64(b64) {
      try {
        return this.importSaveBytes(decodeBase64(b64));
      } catch {
        return false;
      }
    }

    rawSnapshot() {
      const ptr = this.ex.sim_snapshot();
      return new Float64Array(this.mem.buffer, ptr, this.snapLen);
    }

    readState() {
      const s = this.rawSnapshot();
      const nMach = s[59] | 0;
      const nCrew = s[60] | 0;
      const nLands = s[61] | 0;
      const nDrops = s[62] | 0;

      const machines = new Array(nMach);
      for (let i = 0; i < nMach; i++) {
        const o = 72 + i * 20;
        const slotId = s[o] | 0;
        const ty = s[o + 1] | 0;
        const sm = SLOT_META[slotId];
        const nextTy = s[o + 14] | 0;
        machines[i] = {
          id: sm.id,
          slotId,
          type: MACH_TYPES[ty],
          kind: KINDS[s[o + 2] | 0],
          name: RULES.types[MACH_TYPES[ty]].name,
          x: sm.x,
          z: sm.z,
          rx: sm.rx,
          rz: sm.rz,
          panel: sm.panel,
          land: sm.land,
          condition: s[o + 3],
          crop: s[o + 4],
          telegraph: s[o + 5],
          buildLeft: s[o + 6],
          buildTotal: s[o + 7],
          buildAnim: s[o + 8],
          stage: s[o + 9] | 0,
          tune: s[o + 10] | 0,
          running: s[o + 11] !== 0,
          bump: s[o + 12],
          shake: s[o + 13],
          q: s[o + 16] | 0,
          next: nextTy >= 0 ? {
            type: MACH_TYPES[nextTy],
            left: s[o + 15],
            total: s[o + 17],
            tune: s[o + 18] | 0,
            paid: s[o + 19]
          } : null
        };
      }

      const crew = new Array(nCrew);
      for (let i = 0; i < nCrew; i++) {
        const o = 552 + i * 20;
        const nameId = s[o] | 0;
        const def = CREW_DEFS[nameId];
        const home = s[o + 3] | 0;
        const hpos = HOMES[home % HOMES.length];
        const targetSlot = s[o + 6] | 0;
        crew[i] = {
          id: "c_" + def[0],
          ci: i,
          nameId,
          name: def[0],
          spec: KINDS[s[o + 1] | 0],
          trait: TRAIT_IDS[s[o + 2] | 0],
          home,
          homeX: hpos[0],
          homeZ: hpos[1],
          alive: s[o + 4] !== 0,
          state: CREW_STATES[s[o + 5] | 0],
          targetId: targetSlot >= 0 ? SLOT_NAMES[targetSlot] : null,
          x: s[o + 7],
          z: s[o + 8],
          hp: s[o + 9],
          stamina: s[o + 10],
          xp: s[o + 11],
          level: s[o + 12] | 0,
          alone: s[o + 13] !== 0,
          sick: s[o + 14],
          hop: s[o + 15],
          walkPhase: s[o + 16],
          taskTime: s[o + 17],
          taskDur: s[o + 18],
          hurtCause: decodeHurtCause(s[o + 19] | 0)
        };
      }

      const lands = new Array(nLands);
      for (let i = 0; i < nLands; i++) {
        const o = 952 + i * 8;
        const lid = s[o] | 0;
        lands[i] = {
          id: LAND_IDS[lid],
          kind: "land",
          name: RULES.lands[lid].name,
          buildLeft: s[o + 1],
          buildTotal: s[o + 2],
          buildAnim: s[o + 3],
          bump: s[o + 4],
          x: s[o + 5],
          z: s[o + 6],
          rx: 2.2,
          rz: 2.2,
          q: s[o + 7] | 0
        };
      }

      const drops = new Array(nDrops);
      for (let i = 0; i < nDrops; i++) {
        const o = 1000 + i * 5;
        const dropId = s[o] >>> 0;
        drops[i] = {
          id: "drop" + dropId,
          dropId,
          x: s[o + 1],
          z: s[o + 2],
          y: s[o + 3],
          life: s[o + 4]
        };
      }

      const doneMask = s[26] >>> 0;
      const done = [];
      for (let i = 0; i < GOAL_IDS.length; i++) {
        if ((doneMask & (1 << i)) !== 0) done.push(GOAL_IDS[i]);
      }

      const ideasMask = s[29] >>> 0;
      const ideas = [];
      for (let i = 0; i < IDEA_IDS.length; i++) {
        if ((ideasMask & (1 << i)) !== 0) ideas.push(IDEA_IDS[i]);
      }

      const poolLen = s[30] | 0;
      const ideaPool = [];
      for (let i = 0; i < Math.min(3, poolLen); i++) {
        const iid = s[31 + i] | 0;
        if (iid >= 0) ideaPool.push(IDEA_IDS[iid]);
      }

      let ship = null;
      if (s[50] !== 0) {
        const sk = SHIP_KINDS[s[51] | 0];
        const shipLen = s[54] | 0;
        ship = { kind: sk, t: s[52], picks: s[53] | 0, cargo: [], crew: [], deals: [] };
        if (sk === "supply") {
          for (let i = 0; i < shipLen; i++) {
            const cid = s[55 + i] | 0;
            if (cid >= 0) ship.cargo.push({ id: CARGO_IDS[cid] });
          }
        } else if (sk === "crew") {
          for (let i = 0; i < shipLen; i++) {
            const nid = s[55 + i] | 0;
            if (nid >= 0) ship.crew.push(CREW_DEFS[nid]);
          }
        } else if (sk === "trader") {
          for (let i = 0; i < shipLen; i++) {
            const di = s[55 + i] | 0;
            if (di >= 0) ship.deals.push({ ...DEALS[di], _idx: i });
          }
        }
      }

      const wid = s[34] | 0;
      const nwid = s[36] | 0;
      const lastDeath = DEATH_CAUSES[s[69] | 0] || "";

      return {
        time: s[0],
        shift: s[1] | 0,
        shiftT: s[2],
        day: s[3] | 0,
        eclipse: s[4] !== 0,
        eclipseMix: s[5],
        gameOver: s[6] !== 0,
        introDone: s[7] !== 0,
        pwr: s[8],
        h2o: s[10],
        o2: s[12],
        bio: s[14],
        used: s[16],
        parts: s[17],
        ore: s[18],
        idea: s[19],
        mood: s[20],
        grief: s[21],
        made: s[22],
        ranLow: s[23] !== 0,
        saved: s[24] | 0,
        storms: s[25] | 0,
        done,
        won: s[27] | 0,
        hold: s[28] !== 0,
        ideas,
        ideaPool,
        weather: wid >= 0 ? { id: WEATHER_IDS[wid], left: s[35] | 0 } : null,
        next: nwid >= 0 ? { id: WEATHER_IDS[nwid], at: s[37] | 0 } : null,
        cat: s[38] !== 0 ? { x: s[39], z: s[40], hop: s[41], wait: s[68], name: "Miso" } : null,
        bot: { x: s[42], z: s[43], y: 0.75, state: BOT_STATES[s[44] | 0], targetMachId: decodeSite(s[45]) },
        bot2: { x: s[46], z: s[47], y: 0.75, state: BOT_STATES[s[48] | 0], targetMachId: decodeSite(s[49]) },
        ship,
        flow: { pwr: s[64], h2o: s[65], o2: s[66], bio: s[67] },
        deathLog: lastDeath ? [lastDeath] : [],
        maxCrew: s[63] | 0,
        nextFaultTimer: s[70],
        machines,
        crew,
        lands,
        drops
      };
    }

    drainUiEvents() {
      const ptr = this.ex.sim_drain_ui_events();
      const len = this.ex.sim_ui_events_len();
      if (len === 0) return [];
      const view = new Float64Array(this.mem.buffer, ptr, len * 6);
      const out = new Array(len);
      for (let i = 0; i < len; i++) {
        const o = i * 6;
        out[i] = [view[o], view[o + 1], view[o + 2], view[o + 3], view[o + 4], view[o + 5]];
      }
      return out;
    }
  }

  async function loadIsoshardsWasmSim() {
    const bytes = decodeBase64(WASM_B64);
    const { instance } = await WebAssembly.instantiate(bytes, {});
    return new IsoshardsWasmSim(instance);
  }

  function loadIsoshardsWasmSimSync() {
    const bytes = decodeBase64(WASM_B64);
    const mod = new WebAssembly.Module(bytes);
    const instance = new WebAssembly.Instance(mod, {});
    return new IsoshardsWasmSim(instance);
  }

  const api = {
    IsoshardsWasmSim,
    loadIsoshardsWasmSim,
    loadIsoshardsWasmSimSync,
    KINDS,
    UI_COLORS,
    SOUNDS
  };

  if (typeof module !== "undefined" && module.exports) {
    module.exports = api;
  } else {
    root.IsoshardsWasm = api;
  }
})(typeof globalThis !== "undefined" ? globalThis : this);
