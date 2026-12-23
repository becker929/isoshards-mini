// The rules, as the page sees them: a copy of the state, and words for everything
// Flow: sun > power > (clean water > air), (water > food). Crew use air, water, food.
// Water is a loop, power is a stream, food comes in harvests, parts come by ship.
// Ore is dug up and turned into parts. Ideas unlock machines and habits. Mood speeds the work.
// Time: shift < day (3 shifts, last one night) < supply ship (2 days) < crew shuttle (4 days)
// Land: one finite piece, different every game. Look at ground next to yours, then open it: the builder draws the grid.
// Neighbors: some machines help or bother the ones beside them.
// The rules and every number live in crates/isoshards-sim. This page adds words, drawings and touch.

const W = window.IsoshardsWasm;
const wasmSim = W.loadIsoshardsWasmSimSync();
const RULES = wasmSim.rules;
const { shiftSec: SHIFT_SEC, dayShifts: DAY_SHIFTS, cycle: CYCLE, supplyAt: SUPPLY_AT, crewAt: CREW_AT, low: LOW, bigShift: BIG_SHIFT, bigParts: BIG_PARTS, beaconStages: BEACON_STAGES, levels: LEVELS, lightSec: LIGHT_SEC } = RULES;
const toXZ = ([x, z]) => ({ x, z });
const PARTS_POS = toXZ(RULES.partsPos), SHIP_POS = toXZ(RULES.shipPos);
const BEST_KEY = 'isoshards_mini_best_day_v2';

const TYPES = RULES.types;
const TYPE_LINES = {
  hab: 'Crew rest and heal here.',
  solar: 'Sun only.',
  battery: 'Keeps extra power for the night.',
  reactor: 'Day and night. Uses a little water.',
  wind: 'Day and night, but the wind comes and goes. Loves storms.',
  bank: 'Holds three batteries and more.',
  suntower: 'Mirrors catch a lot of sun.',
  steam: 'Day and night, and uses nothing.',
  filter: 'Cleans used water. Loses some.',
  still: 'Cleans fast, loses almost none. Hungry for power.',
  dew: 'A little new water every night. Needs nothing.',
  tower: 'Room for more water.',
  drill: 'Digs up new water. Needs power.',
  maker: 'Turns water into air. Needs power.',
  algae: 'Twice the air. Needs power.',
  airtank: 'Room for more air.',
  moss: 'A little air. No power, no work.',
  planter: 'Small harvests. Grows in the sun.',
  greenhouse: 'Big harvests, day and night. Needs power.',
  pantry: 'Room for more food.',
  pond: 'A little food all the time. Gives most of its water back.',
  kitchen: 'Food goes further, and everyone is happier.',
  orchard: 'Slow, huge harvests. A nice place to walk.',
  lab: 'Comes up with new ideas.',
  shop: 'Turns ore into parts.',
  mine: 'Digs up ore for the workshop.',
  dock: 'A second builder.',
  robots: 'Little robots patch up worn machines.',
  rod: 'Turns storm surges into power.',
  post: 'A trader stops by every four days.',
  scope: 'Sees weather early. Ideas come faster at night.',
  bunks: 'Room for three more crew.',
  lounge: 'Music and a sofa. Happy crew work faster.',
  clinic: 'Heals twice as fast and clears up colds.',
  school: 'Crew get better at their work twice as fast.',
  beacon: 'Finish it and light it, and home can see you.',
};
for (const id in TYPES) TYPES[id].line = TYPE_LINES[id];
const OPTIONS = { pwr: [], h2o: [], o2: [], bio: [], work: [], home: [] };
for (const id in TYPES) if (TYPES[id].cost) OPTIONS[TYPES[id].kind].push(id);
const KINDS = ['pwr', 'h2o', 'o2', 'bio'];

const LAND_WORDS = {
  ice: 'Machines wear out slower in the cold. You can drill for new water.',
  meadow: 'Food grows half again as fast. Good ground for an orchard.',
  ridge: 'Half again as much power from sun and wind. Room for a sun tower.',
  crater: 'The only place with ore. A workshop turns it into parts.',
  spring: 'Steam makes power day and night. The warm water lifts the mood.',
  hill: 'High enough to be seen from home. Build a beacon here.',
  plain: 'Nothing special, but plenty of room.',
};
const WORLD_WORDS = {
  gentle: ['A gentle world', ''],
  dim: ['A dim world', 'Weak sun, strong wind.'],
  dry: ['A dry world', 'Water gets lost, but the nights bring dew.'],
  stormy: ['A stormy world', 'Storms keep coming, and the wind is strong.'],
  rocky: ['A rocky world', 'Dust wears machines out. Mines dig up more ore.'],
  cold: ['A cold world', 'Machines need more power, but last longer.'],
};
// The machine named is the one doing it
const LINK_WORDS = {
  heat: (n) => `${n} next door keeps it warm.`, shade: (n) => `${n} next door throws a shadow on it.`, water: (n) => `${n} next door waters it.`,
  store: (n) => `${n} next door takes what it makes.`, ore: (n) => `${n} next door brings ore straight in.`, talk: (n) => `${n} next door gives it ideas.`,
  garden: (n) => `${n} next door is lovely to look at.`, noise: (n) => `${n} next door is noisy.`,
};

// --- this game's land -----------------------------------------
// SLOTS: every cell that can hold a machine. REGIONS: clusters of seven cells, home first.
let SLOTS = [], CELLS = [], REGIONS = [], COAST = [], SHORE = [];
function readLand() {
  const w = wasmSim.world, R = w.cell / Math.sqrt(3), key = (p) => p.map((v) => Math.round(v * 20)).join();
  CELLS = w.slots.map((s) => ({ ...s, region: 'r' + s.region, hex: Array.from({ length: 6 }, (_, i) => [s.x + R * Math.cos((i + 0.5) * Math.PI / 3), s.z + R * Math.sin((i + 0.5) * Math.PI / 3)]) }));
  SLOTS = CELLS.filter((s) => s.plot);
  // Every side of every cell, and the cells that share it
  const sides = new Map();
  for (const c of CELLS) for (let i = 0; i < 6; i++) {
    const a = c.hex[i], b = c.hex[(i + 1) % 6], k = key([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]);
    if (!sides.has(k)) sides.set(k, { a, b, cells: [] });
    sides.get(k).cells.push(c);
  }
  const all = [...sides.values()];
  // Loose sides, joined end to end into closed outlines. All of them run the same way round.
  const loops = (list) => {
    const from = new Map(list.map((s) => [key(s[0]), s])), out = [];
    while (from.size) {
      const loop = [];
      for (let s = from.values().next().value; s && from.delete(key(s[0])); s = from.get(key(s[1]))) loop.push(s[0]);
      out.push(loop);
    }
    return out;
  };
  REGIONS = w.regions.map((r, n) => {
    const id = 'r' + n, terrain = RULES.lands.find((l) => l.id === r.land), cells = CELLS.filter((c) => c.region === id);
    const edge = [];
    for (const s of all) {
      const mine = s.cells.filter((c) => c.region === id);
      if (mine.length === 1) edge.push(s.cells[0] === mine[0] ? [s.a, s.b] : [s.b, s.a]);
    }
    return { ...terrain, id, n, land: r.land, line: LAND_WORDS[r.land], x: r.x, z: r.z, cells, wild: cells.filter((c) => !c.plot), at: cells.filter((c) => c.plot),
      near: w.regions.map((_, i) => i).filter((i) => r.near >> i & 1), poly: loops(edge)[0], inner: all.filter((s) => s.cells.length === 2 && s.cells.every((c) => c.region === id)) };
  });
  COAST = all.filter((s) => s.cells.length === 1).map((s) => [s.a, s.b]);
  SHORE = loops(COAST);
}
const regionOf = (id) => REGIONS[+id.slice(1)];
const regionAt = (x, z) => { const c = CELLS.find((o) => Math.hypot(o.x - x, o.z - z) < wasmSim.world.cell * 0.55); return c ? regionOf(c.region) : null; };
const slotOf = (id) => SLOTS.find((s) => s.id === id);
const world = () => WORLD_WORDS[wasmSim.world.kind];
const seen = (r) => (state.seen >> r.n & 1) === 1;
const regionOpen = (r) => r.n === 0 || landOpen(r.id);
const canLook = (r) => wasmSim.canLook(r.n);
const canOpen = (r) => wasmSim.canOpen(r.n);
const scoutOf = (r) => state.crew.find((c) => c.alive && c.look === r.id) || null;
const linksAt = (slotId, type) => wasmSim.links(slotId, type);
const canLight = () => wasmSim.canLight();
const lighting = () => state.light > 0 && !state.won;
// Until the first base stands, the lander keeps everyone alive and time waits
const landing = () => !state.introDone;
const habitat = () => state.machines.find((m) => m.kind === 'hab') || null;
const keepsGoing = (id) => { const t = TYPES[id]; return t.kind === 'h2o' ? t.keeps > 0 : t.out > 0 || t.crop > 0 || t.feed > 0; };
const missing = () => KINDS.filter((k) => !state.machines.some((m) => m.kind === k && keepsGoing(m.type)));
const canPay = (type) => wasmSim.canPay(type);
// The big ship of day 10, and what it hopes to find
const WISHES = ['Open new land', 'Finish a strong machine', 'Have five crew'];
const bigShipIn = () => BIG_SHIFT - state.shift;
const TRAITS = {
  quick: 'Walks fast.', handy: 'Fixes things fast.', sturdy: 'Slow to tire.', sleeper: 'Rests fast.', cheer: 'Keeps everyone smiling.',
  owl: 'Does the best work at night.', small: 'Eats and drinks little.', lucky: 'Finds 3 extra parts in every surge.',
};
const CARGO_WORDS = {
  parts: ['Parts', (n) => `${n} more parts to build with.`],
  h2o: ['Ice', (n) => `${n} clean water.`],
  bio: ['Rations', (n) => `${n} food.`],
  // One of these comes along with every supply ship
  tools: ['Tool kit', () => 'Patches up every machine.'],
  seeds: ['Seedlings', () => 'Every farm jumps ahead.'],
  treats: ['Treats', () => 'Everyone cheers up.'],
  cells: ['Full cells', (n) => `${n} power, right away.`],
  books: ['Books', () => 'The lab gets most of an idea.'],
  cat: ['A cat', () => 'Does nothing useful. Everyone loves it.'],
};
const CARGO = RULES.cargo.map((c) => ({ ...c, name: CARGO_WORDS[c.id][0], line: CARGO_WORDS[c.id][1](c.give) }));

// type: unlocks a machine. The rest are habits that last. pic: what the card shows.
const IDEAS = [
  ...Object.keys(TYPES).filter((id) => TYPES[id].idea).map((id) => ({ id, type: id, pic: id, name: TYPES[id].name, line: TYPES[id].line })),
  { id: 'panels', pic: 'solar', name: 'Better panels', line: 'Solar panels make a quarter more.' },
  { id: 'walls', pic: 'filter', name: 'Thicker walls', line: 'Machines wear out a fifth slower.' },
  { id: 'showers', pic: 'tower', name: 'Short showers', line: 'Crew use a fifth less water.' },
  { id: 'breath', pic: 'airtank', name: 'Calm breathing', line: 'Crew use a tenth less air.' },
  { id: 'soil', pic: 'planter', name: 'Rich soil', line: 'Harvests are a fifth bigger.' },
  { id: 'boots', pic: 'boots', name: 'Good boots', line: 'Everyone walks a third faster.' },
  { id: 'hands', pic: 'dock', name: 'Quick builder', line: 'Building takes a quarter less time.' },
  { id: 'hold', pic: 'parts', name: 'Bigger ship', line: 'Supply ships bring 8 more parts.' },
  { id: 'alarm', pic: 'rod', name: 'Early alarm', line: 'Twice as long to save a surge.' },
  { id: 'pillows', pic: 'bunks', name: 'Soft pillows', line: 'Crew rest a third faster.' },
].sort((a, b) => RULES.ideas.indexOf(a.id) - RULES.ideas.indexOf(b.id));

const WEATHER = {
  storm: { name: 'Storm', now: 'Storm. Little sun, strong wind, more surges.' },
  cold: { name: 'Cold spell', now: 'Cold spell. Machines need more power.' },
  bright: { name: 'Clear sky', now: 'Clear sky. Panels make half again as much.' },
  rocks: { name: 'Falling rocks', now: 'Falling rocks. Tap them for parts.' },
  bug: { name: 'A cold going around', now: '' },
  trader: { name: 'Trader', now: '' },
};
const GOAL_WORDS = {
  save: 'Save a machine from a surge',
  build: 'Build something new',
  near: 'Put two machines that help each other side by side',
  look: 'Send someone to look at new ground',
  land1: 'Open up new land',
  lab: 'Build a lab',
  swap: 'Finish a strong machine',
  four: 'Welcome a fourth crew member',
  idea1: 'Try out an idea',
  learn: 'See someone get better at their work',
  special: 'Build something only one land allows',
  mood: 'Get the mood to 80%',
  day10: 'Reach day 10',
  land3: 'Open three lands',
  ore: 'Make 20 parts in the workshop',
  storm: 'Get through a storm with the power on',
  six: 'Have six crew',
  twelve: 'Have twelve machines standing',
  idea6: 'Try out six ideas',
  hill: 'Open the lookout hill',
  day20: 'Reach day 20',
  beacon: 'Start the beacon',
  expert: 'Have a master on the crew',
  nine: 'Have nine crew',
  win: 'Light the beacon',
  land6: 'Open six lands',
  day40: 'Reach day 40',
};
const GOALS = RULES.goals.map((g) => ({ ...g, text: GOAL_WORDS[g.id] }));
const GOODS = { parts: 'parts', h2o: 'water', bio: 'food', pwr: 'power', o2: 'air', ore: 'ore', idea: 'ideas' };
const RANK = ['new', 'good', 'very good', 'a master'];

let state = null;

// The rules never touch the page. They say what happened, and the page (or nobody) listens.
// Colours are names here: a kind, or star, bad, ink, grey.
const host = {};
const emit = (what, ...a) => { if (host[what]) host[what](...a); };

function syncState() {
  state = wasmSim.readState();
  return state;
}

function flushUi() {
  const evs = wasmSim.drainUiEvents();
  for (let i = 0; i < evs.length; i++) {
    const [kind, a, b, x, y, z] = evs[i];
    const ia = a | 0, ib = b | 0;
    if (kind === 1) emit('ping', x, z, W.UI_COLORS[ia]);
    else if (kind === 2) emit('sparks', x, z, W.UI_COLORS[ia], ib, y);
    else if (kind === 3) emit('working', { panel: { px: x, pz: z } }, y);
    else if (kind === 4) emit('sound', W.SOUNDS[ia]);
    else if (kind === 5) {
      let text = '', color = 'ink';
      if (ia === 0) { text = `${RULES.crew[ib][0]} is on it`; color = RULES.crew[ib][1]; }
      else if (ia === 1) { text = CARGO[ib].name; color = 'ink'; }
      else if (ia === 2) { const cm = CARGO[ib]; text = `+${cm.give} ${GOODS[cm.id]}`; color = cm.id === 'parts' ? 'ink' : cm.id; }
      else if (ia === 3) { const d = RULES.deals[ib]; text = `+${d.get[1]} ${GOODS[d.get[0]]}`; color = 'ink'; }
      else if (ia === 4) { text = '+3 parts'; color = 'ink'; }
      else if (ia === 5) { text = `+${ib} parts`; color = 'ink'; }
      else if (ia === 6) { text = 'Fixed'; color = W.KINDS[ib]; }
      else if (ia === 7) { text = `Saved +${ib} parts`; color = 'bio'; }
      else if (ia === 8) { text = `+${ib} food`; color = 'bio'; }
      else if (ia === 9) { text = '+2 parts'; color = 'ink'; }
      else if (ia === 10) { text = 'Fault'; color = 'bad'; }
      else if (ia === 11) { text = 'Patched'; color = 'ink'; }
      emit('float', x, y, z, text, color);
    } else if (kind === 6) {
      let text = '';
      if (ia === 1) { text = 'The lander is leaving. Good luck!'; emit('later', 'Tap Maya, then a machine', 3); emit('later', 'Double tap anything for details', 3); }
      else if (ia === 3) text = ib === 0 ? 'Supply ship is here. Tap it.' : ib === 1 ? 'New crew are here. Tap the shuttle.' : 'A trader is here. Tap the ship.';
      else if (ia === 4) text = (x | 0) >= 0 ? `${RULES.crew[ib][0]} is here. ${RULES.crew[x | 0][0]} is going home.` : `${RULES.crew[ib][0]} joined the crew`;
      else if (ia === 5) text = 'Night shift. No sun.';
      else if (ia === 6) text = `Day ${ib}`;
      else if (ia === 7) { const idea = IDEAS[ib]; text = idea.type ? `${idea.name}: now in the build menu` : idea.name; }
      else if (ia === 8) text = `${RULES.lands[ib].name} is open`;
      else if (ia === 9) text = `Beacon, step ${ib} of ${BEACON_STAGES}`;
      else if (ia === 10) text = `${Object.values(TYPES)[ib].name} is better now`;
      else if (ia === 11) text = `${Object.values(TYPES)[ib].name} ready`;
      else if (ia === 12) text = 'The beacon stands. Double tap it when you are ready.';
      else if (ia === 13) text = 'The beacon is on. Keep it shining for a day.';
      else if (ia === 14) text = 'The light went out. It needs power.';
      else if (ia === 15) text = `${ib === 1 ? 'One more shift' : ib + ' more shifts'} of light`;
      else if (ia === 16) text = `New ground: ${RULES.lands[ib].name.toLowerCase()}`;
      else if (ia === 17) text = 'Just in time! The supply ship is here. Tap it.';
      else if (ia === 18) text = ib === 3 ? 'The big ship! It loves this place. Your builder works faster now.' : ib ? `The big ship! ${ib} of 3 wishes: +${ib * BIG_PARTS} parts` : 'The big ship is here. Tap it.';
      emit('say', text, y);
    } else if (kind === 7) {
      let text = '';
      if (ia === 0) text = WEATHER[RULES.weather[ib]].now;
      else if (ia === 1) text = `${RULES.crew[ib][0]} has a cold`;
      else if (ia === 2) text = `${WEATHER[RULES.weather[ib]].name} next shift`;
      else if (ia === 3) { const g = GOALS[ib]; text = `${g.text}: done. +${g.pay} parts`; }
      else if (ia === 4) { const lv = x | 0; text = lv > 1 ? `${RULES.crew[ib][0]} is now ${RANK[lv]}` : `${RULES.crew[ib][0]} can now look after things alone`; }
      emit('later', text, y);
    } else if (kind === 8) emit('day', ia);
    else if (kind === 9) emit('shift');
    else if (kind === 10) emit('died', { id: 'c_' + RULES.crew[ia][0], name: RULES.crew[ia][0] });
    else if (kind === 11) emit('low');
    else if (kind === 12) emit('won');
    else if (kind === 13) emit('over');
  }
}

function createGame(seed = Math.floor(Math.random() * 4294967296)) {
  wasmSim.init(seed >>> 0);
  wasmSim.drainUiEvents();
  readLand();
  return syncState();
}

function stepSim(dt, held = null) {
  const heldObj = typeof held === 'string' ? getCrew(held) : held;
  wasmSim.step(dt, heldObj ? heldObj.nameId : -1);
  syncState();
  flushUi();
}

function build(slotId, type) {
  const ok = wasmSim.build(slotId, type);
  if (ok) { syncState(); flushUi(); }
  return ok;
}
function upgrade(m) {
  const ok = wasmSim.upgradeSlot(m.id);
  if (ok) { syncState(); flushUi(); }
  return ok;
}
function tune(m) {
  const ok = wasmSim.tuneSlot(m.id);
  if (ok) { syncState(); flushUi(); }
  return ok;
}
function scrap(m) {
  const ok = wasmSim.scrapSlot(m.id);
  if (ok) { syncState(); flushUi(); }
  return ok;
}
function buyLand(id) {
  const ok = wasmSim.buyLand(id);
  if (ok) { syncState(); flushUi(); }
  return ok;
}
// Without a crew member, whoever is best placed goes
function sendToLook(r, c = null) {
  const ok = wasmSim.lookAt(r.n, c ? c.ci : 255);
  if (ok) { syncState(); flushUi(); }
  return ok;
}
function lightBeacon() {
  const ok = wasmSim.lightBeacon();
  if (ok) { syncState(); flushUi(); }
  return ok;
}
function assignCrewToMachine(crew, m) {
  if (!crew || !m) return;
  wasmSim.assignCrew(crew.ci, m.id);
  syncState();
  flushUi();
}
function sendHome(c) {
  if (!c) return;
  wasmSim.sendHome(c.ci);
  syncState();
  flushUi();
}
function takeCargo(c) {
  if (!c) return;
  wasmSim.takeCargo(c.id);
  syncState();
  flushUi();
}
function takeDeal(d) {
  if (!d) return;
  wasmSim.takeDeal(d._idx);
  syncState();
  flushUi();
}
function takeCrew(who) {
  const s = state && state.ship;
  if (!s || !s.crew || !who) return;
  let idx = s.crew.indexOf(who);
  if (idx < 0) idx = s.crew.findIndex((x) => x[0] === who[0]);
  if (idx < 0) return;
  wasmSim.takeCrew(idx);
  syncState();
  flushUi();
}
function takeDrop(d) {
  if (!d) return;
  wasmSim.takeDrop(d.dropId);
  syncState();
  flushUi();
}
function takeIdea(id) {
  wasmSim.takeIdea(id);
  syncState();
  flushUi();
}
function petCat() {
  wasmSim.petCat();
  syncState();
  flushUi();
}
function toggleAlone(c) {
  if (!c) return;
  wasmSim.toggleAlone(c.ci);
  syncState();
  flushUi();
}
function keepGoing() {
  wasmSim.keepGoing();
  syncState();
  flushUi();
}
function nextShift() {
  wasmSim.nextShift();
  syncState();
  flushUi();
}
function dismissShip() {
  wasmSim.dismissShip();
  syncState();
  flushUi();
}
function tapCrew(c) {
  if (!c) return;
  wasmSim.tapCrew(c.ci);
  syncState();
  flushUi();
}

// Read-only UI helpers over the current WASM state snapshot
const running = (n) => state.machines.filter((m) => m.kind !== 'hab' && !m.buildLeft).length >= n;
const crewNow = () => state.crew.filter((c) => c.alive).length;
const getMachine = (id) => state.machines.find((m) => m.id === id) || null;
const getCrew = (id) => state.crew.find((c) => c.id === id) || null;
const typeOf = (m) => TYPES[m.type];
const needsCrew = (m) => !typeOf(m).passive;
const troubled = (m) => needsCrew(m) && !m.buildLeft && (m.telegraph > 0 || m.condition < RULES.worn);
const count = (n, one, many = one + 's') => `${n} ${n === 1 ? one : many}`;
const capOf = (k) => wasmSim.capOf(k);
const powerCap = () => capOf('pwr');
const stockPct = (k) => (KINDS.includes(k) ? state[k] / capOf(k) * 100 : 100);
const hasRunning = (type) => state.machines.some((m) => m.type === type && !m.buildLeft);
const has = (idea) => state.ideas.includes(idea);
const levelOf = (c) => c.level || 0;
const maxCrew = () => state.maxCrew;
const weatherIs = (id) => !!state.weather && state.weather.id === id;
const ownLand = (id) => state.lands.find((l) => l.id === id) || null;
const landOpen = (id) => { const l = ownLand(id); return !!l && !l.buildLeft; };
const landsOpen = () => state.lands.filter((l) => !l.buildLeft).length;
const landCost = (l) => wasmSim.landCost(l.id);
const plots = () => SLOTS.filter((s) => regionOpen(regionOf(s.region)));
const allowed = (type, slotId) => wasmSim.allowed(type, slotId);
const isNight = (n) => n % DAY_SHIFTS === DAY_SHIFTS - 1;
const workerOn = (m) => state.crew.find((c) => c.alive && c.targetId === m.id && (c.state === 'walking' || c.state === 'service' || c.state === 'overdrive'));
const betterOf = (m) => wasmSim.betterOf(m.id);
const upgradeCost = (m) => wasmSim.upgradeCost(m.id);
const canTune = (m) => wasmSim.canTune(m.id);
const tuneCost = (m) => wasmSim.tuneCost(m.id);
const tuneOre = (m) => wasmSim.tuneOre(m.id);
const canPayTune = (m) => wasmSim.canPayTune(m.id);
const workLeft = (m) => m.buildLeft || (m.next ? m.next.left : 0);
const workDone = (m) => 1 - workLeft(m) / (m.next ? m.next.total : m.buildTotal);
const scrapValue = (m) => wasmSim.scrapValue(m.id);
const canDeal = (d) => wasmSim.canDeal(d._idx);
const leavingCrew = () => state.crew[wasmSim.leavingCrew()] || null;
const shipDown = () => wasmSim.shipDown();
const knownNext = () => state.next && (state.next.at - state.shift <= 1 || hasRunning('scope')) ? state.next : null;
const ideaCost = () => wasmSim.ideaCost();
const ideaReady = () => wasmSim.ideaReady();
const sites = () => state.machines.concat(state.lands).filter((m) => workLeft(m) > 0).sort((a, b) => a.q - b.q);
const builders = () => (hasRunning('dock') ? [state.bot, state.bot2] : [state.bot]);
const windNow = () => wasmSim.windNow();

// The story so far, one line for each thing worth telling
function story() {
  const mach = Object.values(TYPES), who = (n) => RULES.crew[n][0];
  const words = {
    land: (n) => `Opened the ${RULES.lands[n].name.toLowerCase().replace('open ground', 'plains')}`, joined: (n) => `${who(n)} joined`, died: (n) => `Lost ${who(n)}`,
    storm: () => 'The first big storm', beacon: () => 'Started the beacon', lit: () => 'Lit the beacon', strong: (n) => `Finished the ${mach[n].name.toLowerCase()}`, cat: () => 'A cat moved in',
    landed: () => 'The lander left', saved: () => 'A ship came just in time', big: (n) => `The big ship: ${n} of 3 wishes`,
  };
  return wasmSim.notes().map((n) => ({ day: n.day, tale: n.tale, text: words[n.tale](n.what) }));
}
