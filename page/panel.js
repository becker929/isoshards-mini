// Saves, sparks and news from the rules, and the details sheet

const $ = (id) => document.getElementById(id);
function loadBestDay() {
  try { return Math.max(1, parseInt(localStorage.getItem(BEST_KEY) || '1', 10) || 1); } catch { return 1; }
}
// The whole base is plain data, so a run survives closing the page
const SAVE_KEY = 'isoshards_mini_save_v6';
function saveGame() {
  if (FILM || !state || !state.machines.length || state.gameOver) return;
  try { localStorage.setItem(SAVE_KEY, JSON.stringify({ v: 6, wasm: wasmSim.exportSaveB64(), tape: wasmSim.exportTapeB64(), id: gameId, rules: RULES.id, view: viewNow() })); } catch {}
}
// A phone can close the page without warning. The save holds what was on screen too, so coming back looks the same.
const viewNow = () => (opening > 0 ? null : {
  camera: cameraNow(), speed: simSpeed, sheet, crew: selectedCrewId,
  told: { low: ui.low, failing: ui.failing, taughtSurge: ui.taughtSurge, taughtBuild: ui.taughtBuild, step: ui.step },
});
function viewBack(v) {
  Object.assign(ui, v.told);
  setSimSpeed(v.speed);
  if (v.crew && getCrew(v.crew)) selectedCrewId = v.crew;
  if (v.sheet) openSheet(v.sheet);
  cameraBack(v.camera);
  if (sheet) liftField();
}
function dropSave() { if (!FILM) try { localStorage.removeItem(SAVE_KEY); } catch {} }
function loadGame(raw = null) {
  try {
    const s = JSON.parse(raw ?? localStorage.getItem(SAVE_KEY));
    if (!s || s.v !== 6 || typeof s.wasm !== 'string') return null;
    if (!wasmSim.importSaveB64(s.wasm)) return null;
    // A recording holds for one set of rules. After a change the game goes on without one.
    if (s.id && s.rules === RULES.id && wasmSim.resumeTapeB64(s.tape)) gameId = s.id;
    wasmSim.drainUiEvents();
    readLand();
    syncState();
    return !state.gameOver ? s : null;
  } catch { return null; }
}
function saveBestDay(d) { try { localStorage.setItem(BEST_KEY, String(d)); } catch {} }
let bestDay = loadBestDay();
let simSpeed = 1;

// --- what the rules tell us ------------------------------------
let fx = { pings: [], sparks: [], floats: [] };
function addPing(x, z, color) { fx.pings.push({ x, z, color, life: 0.6, maxLife: 0.6 }); }
function addFloat(x, y, z, text, color) {
  if (fx.floats.length > 18) fx.floats.shift();
  fx.floats.push({ x, y, z, text, color, life: 1.4, maxLife: 1.4 });
}
function addSparks(x, z, color, count = 4, y0 = 0.9) {
  if (fx.sparks.length > 48) return;
  for (let i = 0; i < count; i++) {
    const a = Math.random() * Math.PI * 2, sp = 0.8 + Math.random() * 1.5;
    fx.sparks.push({ x, y: y0, z, vx: Math.cos(a) * sp, vy: 1.4 + Math.random() * 1.4, vz: Math.sin(a) * sp, color, life: 0.38 + Math.random() * 0.24 });
  }
}

function stepFx(dt) {
  for (const p of fx.pings) p.life -= dt;
  for (const p of fx.sparks) { p.life -= dt; p.vy -= 6.5 * dt; p.x += p.vx * dt; p.y += p.vy * dt; p.z += p.vz * dt; }
  for (const f of fx.floats) { f.life -= dt; f.y += dt * 0.65; }
  for (const k of ['pings', 'sparks', 'floats']) fx[k] = fx[k].filter((o) => o.life > 0);
}
Object.assign(host, {
  ping: (x, z, c) => addPing(x, z, HUE[c]),
  float: (x, y, z, text, c) => addFloat(x, y, z, text, TEXT_HUE[c]),
  sparks: (x, z, c, n, y0) => addSparks(x, z, HUE[c], n, y0),
  working: (m, dt) => { if (Math.random() < dt * 5) addSparks(m.panel.px, m.panel.pz, HUE.star, 1, 0.7); },
  sound: (name) => SFX[name](),
  say: (...a) => say(...a),
  later: (...a) => later(...a),
  day: (d) => { shareGame(); if (d > bestDay) { bestDay = d; saveBestDay(d); } },
  shift: () => saveGame(),
  died: (c) => { if (selectedCrewId === c.id) selectedCrewId = null; },
  low: () => { if (simSpeed > 1) setSimSpeed(1); },
  won: () => { shareGame(); showWin(); },
  over: () => { dropSave(); shareGame(); showGameOver(); },
});

const elToast = $('toast'), elSheet = $('sheet'), elParts = $('parts');
const btnSpeed = $('btn-speed');
const STOCKS = KINDS.map((id) => ({ id, el: $('s-' + id), fill: $('s-' + id).querySelector('i') }));
const freshUi = () => ({ pops: [], toastT: 0, news: [], low: {}, failing: {}, taughtSurge: false, taughtBuild: false });
let ui = freshUi();
let sheet = null;
let sheetKey = '';
let confirmTap = '';

function say(text, secs = 2.8, tone = '') {
  elToast.textContent = text;
  elToast.className = 'toast on ' + tone;
  ui.toastT = secs;
}

// Waits its turn behind whatever is being said now
function later(text, secs = 2.8) { if (ui && ui.news.length < 4) ui.news.push([text, secs]); }

function pop(e, text, color = INK, secs = 1.9) {
  ui.pops = ui.pops.filter((p) => p.e.id !== e.id);
  ui.pops.push({ e, text, color, t: secs });
}

function anchorOf(e) {
  if (e.kind === 'crew') { const c = getCrew(e.id); return c && [projectX(c.x, c.z), projectY(c.x, 0, c.z) - 54 * M.crewS]; }
  if (e.kind === 'mach') { const m = getMachine(e.id); return m && [projectX(m.x, m.z), projectY(m.x, MACHINE_TOP[m.type], m.z) - (troubled(m) ? 32 : 12)]; }
  if (e.kind === 'land') { const l = regionOf(e.id); return [projectX(l.x, l.z), projectY(l.x, 1.2, l.z)]; }
  if (e.kind === 'drop') { const d = state.drops.find((o) => o.id === e.id); return d && [projectX(d.x, d.z), projectY(d.x, 1, d.z)]; }
  if (e.kind === 'cat') { const c = state.cat; return c && [projectX(c.x, c.z), projectY(c.x, 0, c.z) - 26 * M.crewS]; }
  if (e.kind === 'pad') { const p = slotOf(e.id); return [projectX(p.x, p.z), projectY(p.x, 0.9, p.z)]; }
  if (e.kind === 'ship') return [projectX(SHIP_POS.x, SHIP_POS.z), projectY(SHIP_POS.x, 2.4, SHIP_POS.z)];
  return [projectX(PARTS_POS.x, PARTS_POS.z), projectY(PARTS_POS.x, 1.5, PARTS_POS.z)];
}

function nameTag(e) {
  if (e.kind === 'crew') { const c = getCrew(e.id); return pop(e, c.name, TEXT_HUE[c.spec]); }
  if (e.kind === 'mach') {
    const m = getMachine(e.id);
    return pop(e, !needsCrew(m) || m.buildLeft ? m.name : `${m.name} ${Math.round(m.condition)}%`, TEXT_HUE[m.kind]);
  }
  if (e.kind === 'land') { const r = regionOf(e.id); return pop(e, seen(r) ? r.name : canLook(r) || scoutOf(r) ? 'New ground' : 'Too far for now', INK); }
  if (e.kind === 'cat') return pop(e, state.cat.name, TEXT_HUE.pwr);
  pop(e, e.kind === 'pad' ? 'Empty plot' : `${state.parts} parts`, INK);
}

function hitTest(sx, sy) {
  updateMetrics();
  const far = sheet ? null : farTrouble().find((o) => Math.hypot(sx - o.x, sy - o.y) < 28);
  if (far) return { kind: 'far', id: far.m.id };
  let best = null, bestScore = 1;
  const test = (kind, id, x, y, r, bias = 1) => {
    const score = Math.hypot(sx - x, sy - y) / r * bias;
    if (score < bestScore) { bestScore = score; best = { kind, id }; }
  };
  for (const c of state.crew) if (c.alive) test('crew', c.id, projectX(c.x, c.z), projectY(c.x, 0, c.z) - 20 * M.crewS, 34);
  for (const m of state.machines) {
    test('mach', m.id, projectX(m.x, m.z), projectY(m.x, 0.6, m.z), 38 + m.rx * M.tileW * 0.4, selectedCrewId ? 0.6 : 1);
  }
  for (const d of state.drops) if (d.y <= 0) test('drop', d.id, projectX(d.x, d.z), projectY(d.x, 0.2, d.z), 34, 0.7);
  if (state.cat) test('cat', 'cat', projectX(state.cat.x, state.cat.z), projectY(state.cat.x, 0.3, state.cat.z), 22);
  for (const s of plots()) if (!getMachine(s.id)) test('pad', s.id, projectX(s.x, s.z), projectY(s.x, 0, s.z), 40);
  if (state.parts > 0) test('parts', 'parts', projectX(PARTS_POS.x, PARTS_POS.z), projectY(PARTS_POS.x, 0.3, PARTS_POS.z), 26);
  if (state.ship && state.ship.picks > 0 && shipDown() > 0.5) test('ship', 'ship', projectX(SHIP_POS.x, SHIP_POS.z), projectY(SHIP_POS.x, 1.1, SHIP_POS.z), 58);
  // Land is big, so it only answers when nothing smaller was hit
  if (!best && state.introDone) {
    const [gx, gz] = groundAt(sx, sy);
    const r = regionAt(gx, gz);
    if (r && !regionOpen(r)) best = { kind: 'land', id: r.id };
  }
  return best;
}

const bestCrewFor = (m) => state.crew[wasmSim.bestCrewFor(m.id)] || null;

function tapEntity(e) {
  // A waiting ship is news, so one tap opens it
  if (e.kind === 'ship') { selectedCrewId = null; SFX.tap(); openSheet(e); return; }
  if (e.kind === 'drop') { takeDrop(state.drops.find((d) => d.id === e.id)); return; }
  // The first base: every plot is an invitation
  if (e.kind === 'pad' && landing()) { selectedCrewId = null; SFX.tap(); openSheet(e); return; }
  if (e.kind === 'cat') { petCat(); nameTag(e); SFX.tap(); return; }
  // So is a new idea
  if (e.kind === 'mach' && !selectedCrewId && ideaReady() && getMachine(e.id).type === 'lab') { SFX.tap(); openSheet({ kind: 'idea', id: 'idea' }); return; }
  nameTag(e);
  if (e.kind === 'crew') {
    const c = getCrew(e.id);
    selectedCrewId = c.id;
    tapCrew(c);
    SFX.tap();
    return;
  }
  if (e.kind === 'mach') {
    const m = getMachine(e.id);
    const c = selectedCrewId ? getCrew(selectedCrewId) : troubled(m) && !workerOn(m) ? bestCrewFor(m) : null;
    selectedCrewId = null;
    if (c && c.alive && !m.buildLeft && (needsCrew(m) || m.kind === 'hab')) assignCrewToMachine(c, m); else SFX.tap();
    return;
  }
  const scout = e.kind === 'land' && selectedCrewId && getCrew(selectedCrewId);
  selectedCrewId = null;
  if (!scout || !sendToLook(regionOf(e.id), scout)) SFX.tap();
}

let lastTap = null;
function handleTap(sx, sy, t) {
  unlockAudio();
  if (state.gameOver) return;
  if (lastTap && t - lastTap.t < 340 && Math.hypot(sx - lastTap.x, sy - lastTap.y) < 36) {
    const e = lastTap.e;
    lastTap = null;
    if (e) { selectedCrewId = null; if (!['ship', 'drop', 'cat'].includes(e.kind) && !(sheet && sheet.kind === 'idea')) openSheet(e); }
    return;
  }
  const e = hitTest(sx, sy);
  // The crew member you picked stays picked on the way there
  if (e && e.kind === 'far') { lastTap = null; SFX.tap(); const m = getMachine(e.id); lookAt(m.x, m.z); return; }
  lastTap = { t, x: sx, y: sy, e };
  if (!e) { selectedCrewId = null; closeSheet(); return; }
  tapEntity(e);
  if (sheet && !['ship', 'drop', 'cat'].includes(e.kind) && sheet.kind !== 'idea') openSheet(e);
}

// --- details sheet --------------------------------------------
const shiftsWord = (n) => `${n} shift${n === 1 ? '' : 's'}`;
const whole = (n) => Math.max(1, Math.ceil(n / SHIFT_SEC - 0.02));
const trend = (k) => (state.flow[k] > 0.12 ? ' ↑' : state.flow[k] < -0.12 ? ' ↓' : '');
const stockMeter = (k) => [WORD[k], stockPct(k), HUE[k], trend(k)];
const an = (name) => (/^[aeiou]/i.test(name) ? 'an ' : 'a ') + name.toLowerCase();
// Water people have used. A filter can clean it, and nothing else can use it.
const usedPct = () => Math.min(100 - stockPct('h2o'), state.used / capOf('h2o') * 100);
const usedMeter = () => ['Used water', usedPct(), HUE.used];
const moodMeter = () => ['Mood', state.mood, HUE.home];

function doing(c) {
  const m = c.targetId && getMachine(c.targetId);
  const at = m ? 'the ' + m.name.toLowerCase() : '';
  if (c.look) return c.state === 'look' ? 'Looking around.' : 'Off to look at new ground.';
  return c.state === 'walking' ? `Walking to ${at}.` : c.state === 'service' ? `Fixing ${at}.`
    : c.state === 'overdrive' ? `Running ${at} at full speed.` : c.state === 'rest' ? 'Resting.' : 'Free.';
}
function skillPct(c) {
  const n = levelOf(c), from = LEVELS[n - 1] || 0;
  return n >= LEVELS.length ? 100 : (c.xp - from) / (LEVELS[n] - from) * 100;
}
function shiftsUntil(list) {
  for (let n = 1; n <= CYCLE; n++) if (list.includes((state.shift + n) % CYCLE)) return n;
  return CYCLE;
}

function weatherLine() {
  if (state.weather) return ` ${WEATHER[state.weather.id].now}`;
  const n = knownNext();
  return n ? ` ${WEATHER[n.id].name} in ${shiftsWord(n.at - state.shift)}.` : '';
}

function describe(e) {
  if (e.kind === 'idea') {
    if (!ideaReady()) return null;
    return {
      title: 'A new idea. Which one?', color: HUE.o2, line: '', meters: [], acts: [],
      cards: state.ideaPool.slice(0, 3).map((id) => {
        const i = IDEAS.find((o) => o.id === id);
        return { img: TYPES[i.pic] ? machineThumb(i.pic) : cargoThumb(i.pic), name: i.name, line: i.line, side: i.type ? 'To build' : 'For good', color: HUE.o2, go: () => { takeIdea(id); closeSheet(); } };
      }),
    };
  }
  if (e.kind === 'land') {
    const l = regionOf(e.id), own = ownLand(l.id);
    if (regionOpen(l)) return null;
    if (!seen(l)) {
      const c = scoutOf(l);
      if (!c && !canLook(l)) return null;
      return { title: 'New ground', color: HUE.grey, line: c ? `${c.name} is having a look.` : 'Nobody has been here yet.', meters: [], acts: c ? [] : [['Send someone to look', () => { sendToLook(l); closeSheet(); }, true]] };
    }
    if (own) return { title: l.name, color: LAND_HUE[l.land], line: sites().indexOf(own) < builders().length ? `Open in ${shiftsWord(whole(own.buildLeft))}.` : 'Waiting for the builder.', meters: [['Built', workDone(own) * 100, HUE.star]], acts: [] };
    const cost = landCost(l), special = Object.keys(TYPES).find((id) => TYPES[id].land === l.land), art = special ? machineThumb(special) : thumb('plain', () => landArt('plain', MID, MID, 1000, 0));
    return {
      title: l.name, color: LAND_HUE[l.land], line: `${l.line}${l.at.length > 1 ? ` Room for ${l.at.length} machines.` : ''}`, meters: [],
      cards: [{ img: art, name: 'Open it up', line: `You have ${count(state.parts, 'part')}.`, side: `${cost} parts`, small: shiftsWord(l.shifts), color: LAND_HUE[l.land], off: state.parts < cost, go: () => { if (buyLand(l.n)) { closeSheet(); lookAt(l.x, l.z, camZoom); } } }],
      acts: [],
    };
  }
  if (e.kind === 'station') {
    const s = shiftsUntil(SUPPLY_AT), c = shiftsUntil(CREW_AT);
    return {
      title: `Day ${state.day}, ${['morning', 'afternoon', 'night'][state.shift % DAY_SHIFTS]}`, color: HUE.star,
      line: `${world()[0]}. ${world()[1]} Supply ship in ${shiftsWord(s)}. Crew shuttle in ${shiftsWord(c)}.${weatherLine()}`,
      meters: [...KINDS.flatMap((k) => (k === 'h2o' ? [stockMeter(k), usedMeter()] : [stockMeter(k)])), moodMeter()], acts: [],
      wishes: bigShipIn() > 0 ? WISHES.map((w, i) => [w, state.wishes[i]]) : [],
      goals: GOALS.filter((g) => !state.done.includes(g.id)).slice(0, 3).map((g) => [g.text, `+${g.pay}`]),
    };
  }
  if (e.kind === 'menu') {
    return {
      title: 'Paused', color: HUE.star, line: `Best run: day ${bestDay}. Your base is saved every shift.${GAMES_URL ? ' Shared games help make this one better: your moves, never who you are.' : ''}`, meters: [],
      acts: [
        ['Keep playing', closeSheet, true],
        [sfxEnabled ? 'Sound off' : 'Sound on', () => { setAudioEnabled(!sfxEnabled); if (sfxEnabled) { unlockAudio(); SFX.tap(); } }],
        ...(GAMES_URL ? [[sharing ? 'Share my games: yes' : 'Share my games: no', () => setSharing(!sharing)]] : []),
        ['Turn view', () => { camTargetYaw += Math.PI * 0.5; }],
        ['See it all', () => { closeSheet(); wholeBase(); }],
        [confirmTap === 'reset' ? 'Really start over?' : 'Start over', () => { if (confirmTap === 'reset') resetGame(); else confirmTap = 'reset'; }],
      ],
    };
  }
  if (e.kind === 'crew') {
    const c = getCrew(e.id);
    if (!c || !c.alive) return null;
    return {
      title: c.name, color: HUE[c.spec],
      line: `${doing(c)} ${levelOf(c) ? `${RANK[levelOf(c)][0].toUpperCase() + RANK[levelOf(c)].slice(1)} with` : 'Best with'} ${WORD[c.spec].toLowerCase()}. ${TRAITS[c.trait]}${c.sick > 0 ? ' Has a cold, and tires fast.' : ''}`,
      meters: [['Health', c.hp, HUE.bad], ['Energy', c.stamina, HUE.star], ['Skill', skillPct(c), HUE[c.spec]]],
      acts: [
        ['Send somewhere', () => { selectedCrewId = c.id; closeSheet(); say(`Tap a machine for ${c.name}`, 2.6); }, true],
        ['Rest', () => { sendHome(c); closeSheet(); }, false, c.state === 'rest'],
        ...(levelOf(c) ? [[c.alone ? 'Works alone: yes' : 'Works alone: no', () => toggleAlone(c)]] : []),
      ],
    };
  }
  if (e.kind === 'mach') {
    const m = getMachine(e.id);
    if (!m) return null;
    if (m.kind === 'hab') {
      return { title: m.name, color: HUE.hab, line: `${crewNow()} of ${maxCrew()} beds taken.${crewNow() >= maxCrew() ? ' A bunk house adds three.' : ''}`, meters: [moodMeter(), ...state.crew.filter((c) => c.alive).slice(0, 9).map((c) => [c.name, c.stamina, HUE[c.spec]])], acts: [] };
    }
    const gone = ['scrap' + m.id === confirmTap ? 'Really take it down?' : `Take down, +${scrapValue(m)} parts`,
      () => { if (confirmTap === 'scrap' + m.id) { confirmTap = ''; scrap(m); openSheet({ kind: 'pad', id: m.id }); } else confirmTap = 'scrap' + m.id; }];
    if (m.buildLeft) {
      const first = sites().indexOf(m) < builders().length;
      return {
        title: m.name, color: HUE[m.kind], line: first ? `Ready in ${shiftsWord(whole(m.buildLeft))}.` : 'Waiting for the builder.',
        meters: [['Built', (1 - m.buildLeft / m.buildTotal) * 100, HUE[m.kind]]], acts: [gone],
      };
    }
    const t = typeOf(m);
    const idle = t.power && state.pwr <= 1.5 ? ' No power right now.' : '';
    if (m.type === 'beacon') {
      const more = !m.next && betterOf(m);
      return {
        title: m.name, color: HUE.home, line: state.won ? 'It shines. Home can see you.' : lighting() ? 'Keep the power on, and it keeps shining.' : canLight() ? 'Ready. It has to shine for a whole day, and it needs a lot of power. A storm is close.' : `Step ${m.stage} of ${BEACON_STAGES} is done. ${t.line}`,
        meters: lighting() || canLight() ? [['Shining', state.light / LIGHT_SEC * 100, HUE.star], stockMeter('pwr')] : [['Beacon', (m.stage + (m.next ? workDone(m) : 0)) / BEACON_STAGES * 100, HUE.star]],
        acts: canLight() ? [['Light it', () => { if (lightBeacon()) closeSheet(); }, true]] : more ? [[`Next step, ${upgradeCost(m)} parts`, () => upgrade(m), true, state.parts < upgradeCost(m)]] : [],
      };
    }
    const better = !m.next && TYPES[betterOf(m)];
    const swap = better ? [[`Swap, ${upgradeCost(m)} parts`, () => upgrade(m), false, state.parts < upgradeCost(m)]] : [];
    const tuneUp = !m.next && canTune(m) ? [[`Improve, ${tuneCost(m)} parts + ${tuneOre(m)} ore`, () => tune(m), false, !canPayTune(m)]] : [];
    const beside = [...new Set(linksAt(m.id, m.type).filter((l) => !l.out).map((l) => LINK_WORDS[l.why](TYPES[getMachine(l.other).type].name)))].map((s) => ' ' + s).join('');
    const own = KINDS.includes(m.kind) ? [stockMeter(m.kind)] : m.kind === 'home' ? [moodMeter()] : [];
    if (t.passive) return { title: m.name, color: HUE[m.kind], line: `${t.line}${better ? ` You can swap it for ${an(better.name)}.` : ''}${beside}${idle}`, meters: [...own, ...(m.next ? [[TYPES[m.next.type].name, workDone(m) * 100, HUE.star]] : [])], acts: [...swap, gone] };
    const w = workerOn(m), c = w ? null : bestCrewFor(m);
    const meters = [['Condition', m.condition, HUE[m.kind]]];
    if (m.next) meters.push([m.next.tune ? 'Better' : TYPES[m.next.type].name, workDone(m) * 100, HUE.star]);
    if (t.crop) meters.push(['Harvest', m.crop, HUE.bio]);
    if (t.think && state.ideaPool.length) meters.push(['Idea', Math.min(100, state.idea / ideaCost() * 100), HUE.o2]);
    if (t.dig || t.shop) meters.push(['Ore', state.ore / 60 * 100, '#b08a6a']);
    meters.push(...own);
    return {
      title: m.tune > 1 ? `${m.name}, improved${m.tune > 2 ? ' twice' : ''}` : m.name, color: HUE[m.kind], line: better ? `${t.line} You can swap it for ${an(better.name)}. It keeps running until then.${beside}` : `${t.line}${w ? ` ${w.name} is on it.` : ''}${beside}${idle}`, meters,
      acts: [...(c ? [[`Send ${c.name}`, () => assignCrewToMachine(c, m), true]] : []), ...swap, ...tuneUp, gone],
    };
  }
  if (e.kind === 'pad') {
    if (getMachine(e.id) || !regionOpen(regionOf(slotOf(e.id).region))) return null;
    if (!habitat()) {
      e.pick = 'hab';
      return { title: 'Habitat', color: HUE.hab, line: '', meters: [], acts: [], cards: [{ img: machineThumb('hab'), name: 'Put it here', line: 'Everyone sleeps here. It likes quiet neighbors.', picked: true, side: 'Build it', color: HUE.hab, go: () => { if (build(e.id, 'hab')) closeSheet(); } }] };
    }
    const kinds = Object.keys(OPTIONS).filter((k) => OPTIONS[k].some((id) => allowed(id, e.id)));
    if (kinds.length === 1) e.need = kinds[0];
    if (!e.need) {
      return {
        title: 'What do you need?', color: HUE.star, line: '', meters: [], acts: [],
        cards: kinds.map((k) => ({ need: k, poor: landing() && !missing().includes(k), name: WORD[k] + (KINDS.includes(k) ? trend(k) : ''), pct: k === 'home' ? state.mood : KINDS.includes(k) ? stockPct(k) : null, color: HUE[k], go: () => { e.need = k; } })),
      };
    }
    const queue = sites().length >= builders().length;
    const list = OPTIONS[e.need].filter((id) => allowed(id, e.id)).sort((a, b) => !!TYPES[b].land - !!TYPES[a].land);
    return {
      title: WORD[e.need], color: HUE[e.need],
      line: landing() ? `You have ${state.parts} parts. Everyone helps, so building is quick.` : queue ? `You have ${state.parts} parts. The builder is busy, so this will wait.` : `You have ${state.parts} parts.`,
      meters: e.need === 'h2o' && !landing() ? [stockMeter('h2o'), usedMeter()] : [],
      cards: list.map((id) => {
        const t = TYPES[id], sum = linksAt(e.id, id).reduce((n, l) => n + l.gain + l.mood / 40, 0), picked = e.pick === id;
        // The first tap sketches it on the plot, with lines to its neighbors. The second one pays.
        const dry = t.keeps && !landing() && state.used < 3 && hasRunning('filter');
        return { img: machineThumb(id), name: t.name, line: dry ? 'No used water is waiting for it now.' : t.line, mark: dry ? 'bad' : sum > 0.01 ? 'good' : sum < -0.01 ? 'bad' : '', picked, side: state.parts >= t.cost && !canPay(id) ? 'Basics first' : picked && canPay(id) ? 'Build it' : `${t.cost} parts`, small: landing() ? '' : shiftsWord(t.shifts), color: HUE[t.kind], poor: !canPay(id), go: () => { if (!picked) e.pick = id; else if (build(e.id, id)) closeSheet(); } };
      }),
      acts: kinds.length > 1 ? [['Back', () => { e.need = e.pick = null; }]] : [],
    };
  }
  if (e.kind === 'ship') {
    const s = state.ship;
    if (!s || s.picks < 1 || s.t > SHIFT_SEC - 2) return null;
    const left = `Leaves in ${Math.ceil(SHIFT_SEC - 2 - s.t)}s.`;
    if (s.kind === 'supply') {
      return {
        title: s.picks > 1 ? 'Take two crates' : 'Take one crate', color: HUE.star,
        line: s.picks > 1 ? `Nothing ran low. ${left}` : left, meters: [], acts: [],
        cards: s.cargo.map(({ id }) => CARGO.find((c) => c.id === id)).map((c) => ({ img: cargoThumb(c.id), name: c.name, line: c.line, color: c.id === 'parts' ? HUE.star : HUE[c.id], go: () => { takeCargo(c); if (state.ship.picks < 1) closeSheet(); } })),
      };
    }
    if (s.kind === 'trader') {
      const what = (g) => `${g[1]} ${GOODS[g[0]]}`;
      return {
        title: 'Anything to swap?', color: HUE.bio, line: `You have ${count(state.parts, 'part')}. ${left}`, meters: [],
        cards: s.deals.map((d) => ({ img: cargoThumb(d.get[0]), name: what(d.get)[0].toUpperCase() + what(d.get).slice(1), line: `You give ${what(d.give)}.`, color: HUE.bio, off: !canDeal(d), go: () => { takeDeal(d); if (!state.ship.picks) closeSheet(); } })),
        acts: [['No, thanks', () => { dismissShip(); closeSheet(); }]],
      };
    }
    const out = leavingCrew();
    return {
      title: 'Who should stay?', color: HUE.crew,
      line: `${out ? `${out.name} goes home in return.` : 'One more pair of hands, one more to feed.'} ${left}`, meters: [],
      cards: s.crew.map((who) => ({ img: crewThumb(who[1]), name: who[0], line: `Best with ${WORD[who[1]].toLowerCase()}. ${TRAITS[who[2]]}`, color: HUE[who[1]], go: () => { takeCrew(who); closeSheet(); } })),
      acts: [['Nobody', () => { dismissShip(); closeSheet(); }]],
    };
  }
  return { title: count(state.parts, 'part'), color: HUE.star, line: `They pay for building. More come by ship in ${shiftsWord(shiftsUntil(SUPPLY_AT))}.${state.ore >= 1 ? ` You also have ${Math.floor(state.ore)} ore.` : ''}`, meters: [], acts: [] };
}

function openSheet(e) {
  sheet = { ...e };
  sheetKey = '';
  confirmTap = '';
  ui.pops = ui.pops.filter((p) => p.e.id !== e.id);
  refreshSheet();
  if (sheet) { elSheet.classList.add('on'); ui.toastT = 0; elToast.classList.remove('on'); }
}
// Slide the field up if the sheet would cover what was tapped
function liftField() {
  const m = sheet.kind === 'mach' ? getMachine(sheet.id) : sheet.kind === 'crew' ? getCrew(sheet.id) : sheet.kind === 'pad' ? slotOf(sheet.id) : sheet.kind === 'land' ? regionOf(sheet.id) : null;
  updateMetrics();
  camLiftTarget = m ? Math.max(0, projectY(m.x, 0, m.z) + camLift + (sheet.kind === 'pad' ? 60 + M.tileH * 2.4 : 60) - (vh - elSheet.offsetHeight)) : 0;
}
function closeSheet() {
  sheet = null;
  confirmTap = '';
  camLiftTarget = 0;
  elSheet.classList.remove('on');
}

// Whole percents only, and by width: scaling would slide the marker stripes
function setBar(el, value) {
  const w = Math.round(value) + '%';
  if (el.style.width !== w) el.style.width = w;
}
function setText(el, text) { if (el.textContent !== text) el.textContent = text; }

const LINK_ART = {
  good: '<svg class="link good" viewBox="0 0 20 20" role="img" aria-label="Helps here"><path d="M10 17V4M4.500 9.500 10 3.500l5.500 6"/></svg>',
  bad: '<svg class="link bad" viewBox="0 0 20 20" role="img" aria-label="Bothers here"><path d="M10 3v13M4.500 10.500 10 16.500l5.500-6"/></svg>',
};
const NEED_ART = {
  work: '<svg viewBox="0 0 24 24"><path d="M14.500 6.500a4.500 4.500 0 0 1 5.600-3l-2.700 2.900.6 2.200 2.300.5 2.600-2.600a4.600 4.600 0 0 1-6.400 5L7.500 20.500a2.300 2.300 0 0 1-3.600-3L13 9.600"/></svg>',
  home: '<svg viewBox="0 0 24 24"><path d="M8.500 10.500a3.300 3.300 0 1 0-.2 0M3 20c0-5 2-7 5.500-7s5.500 2 5.500 7M16 10.300a2.700 2.700 0 1 0-1-5M16.500 13c3 0 4.700 2 4.700 6"/></svg>',
};
function refreshSheet() {
  if (!sheet) return;
  const d = describe(sheet);
  if (!d) { closeSheet(); return; }
  const cards = d.cards || [];
  const key = [sheet.kind, d.title, d.meters.map((m) => m[0]), d.acts.map((a) => a[0] + !!a[3]), cards.map((c) => (c.need || c.name) + !!c.off + !!c.poor + !!c.picked + (c.mark || '')), (d.goals || []).join(), (d.wishes || []).join()].join('|');
  if (key !== sheetKey) {
    sheetKey = key;
    elSheet.style.setProperty('--c', d.color);
    const listTop = (elSheet.querySelector('.cards') || {}).scrollTop || 0, sameList = elSheet.dataset.title === d.title;
    elSheet.dataset.title = d.title;
    elSheet.replaceChildren();
    const add = (tag, cls, text, to = elSheet) => {
      const n = document.createElement(tag);
      if (cls) n.className = cls;
      if (text) n.textContent = text;
      to.appendChild(n);
      return n;
    };
    const press = (find) => () => { unlockAudio(); const now = sheet && describe(sheet); const go = now && find(now); if (go) go(); refreshSheet(); };
    add('div', 'grab');
    add('h2', '', d.title);
    add('p');
    for (const [name, , color] of d.meters) {
      const r = add('div', 'meter');
      r.style.setProperty('--c', color);
      add('span', '', name, r);
      add('i', '', '', add('span', 'bar', '', r));
      add('b', '', '', r);
    }
    if (cards.length) {
      const box = add('div', cards[0].need ? 'needs' : 'cards');
      cards.forEach((c, i) => {
        const b = add('button', c.picked ? 'card picked' : 'card', '', box);
        b.type = 'button';
        b.disabled = !!c.off;
        b.classList.toggle('poor', !!c.poor);
        b.style.setProperty('--c', c.color);
        if (c.need) {
          b.insertAdjacentHTML('beforeend', NEED_ART[c.need] || document.querySelector('#s-' + c.need + ' svg').outerHTML);
          add('strong', '', c.name, b);
          if (c.pct !== null) add('i', '', '', add('span', 'bar', '', b));
        } else {
          const im = add('img', '', '', b);
          im.src = c.img;
          im.alt = '';
          const t = add('span', 'what', '', b);
          const s = add('strong', '', c.name, t);
          if (c.mark) s.insertAdjacentHTML('beforeend', LINK_ART[c.mark]);
          add('span', '', c.line, t);
          if (c.side) { const s = add('span', 'cost', '', b); add('strong', '', c.side, s); if (c.small) add('span', '', c.small, s); }
        }
        b.onclick = press((now) => now.cards && now.cards[i] && now.cards[i].go);
      });
    }
    const list = elSheet.querySelector('.cards');
    if (list) {
      const more = () => list.classList.toggle('more', list.scrollTop + list.clientHeight < list.scrollHeight - 6);
      if (sameList) list.scrollTop = listTop;
      list.onscroll = more;
      more();
    }
    if (d.wishes && d.wishes.length) {
      add('h3', '', `Big ship on day 10: ${BIG_PARTS} parts for each, and a faster builder for all three`);
      const ul = add('ul', 'goals wishes');
      for (const [text, done] of d.wishes) { const li = add('li', done ? 'done' : '', '', ul); add('span', '', text, li); }
    }
    if (d.goals && d.goals.length) {
      const ul = add('ul', 'goals');
      for (const [text, pay] of d.goals) { const li = add('li', '', '', ul); add('span', '', text, li); add('b', '', `${pay} parts`, li); }
    }
    const acts = add('div', 'acts');
    d.acts.forEach(([name, , main, off], i) => {
      const b = add('button', main ? 'btn main' : 'btn', name, acts);
      b.type = 'button';
      b.disabled = !!off;
      b.onclick = press((now) => now.acts[i] && now.acts[i][1]);
    });
    liftField();
  }
  const p = elSheet.querySelector('p');
  setText(p, d.line);
  p.hidden = !d.line;
  elSheet.querySelectorAll('.meter').forEach((r, i) => {
    setBar(r.querySelector('i'), d.meters[i][1]);
    setText(r.querySelector('b'), `${Math.round(d.meters[i][1])}%${d.meters[i][3] || ''}`);
  });
  elSheet.querySelectorAll('.needs .card').forEach((b, i) => {
    if (cards[i].pct !== null) setBar(b.querySelector('i'), cards[i].pct);
    setText(b.querySelector('strong'), cards[i].name);
  });
}

// Swipe the sheet down to put it away
let swipeY = null;
elSheet.addEventListener('pointerdown', (e) => { const l = e.target.closest && e.target.closest('.cards'); swipeY = l && l.scrollHeight > l.clientHeight + 4 ? null : e.clientY; });
elSheet.addEventListener('pointermove', (e) => { if (swipeY !== null && e.clientY - swipeY > 36) { swipeY = null; closeSheet(); } });
for (const ev of ['pointerup', 'pointercancel']) elSheet.addEventListener(ev, () => { swipeY = null; });
