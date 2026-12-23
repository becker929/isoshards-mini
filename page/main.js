// Stocks, calendar, fingers, keys, and the frame loop
// --- news, stocks and the calendar ----------------------------
function setSimSpeed(sp) {
  simSpeed = sp;
  btnSpeed.textContent = `${sp}×`;
  btnSpeed.className = sp > 1 ? 'on' : '';
  wasmSim.speed(sp);
}

// What the first base still needs. Said when it changes, and again if nothing happens for a while.
const andList = (words) => words.length < 2 ? words.join('') : `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}`;
function guideLanding() {
  const need = missing(), step = !habitat() ? 'Tap a plot to place the habitat' : need.length ? `Now tap plots to build ${andList(need.map((k) => WORD[k].toLowerCase()))}` : '';
  if (opening > 0 || sheet || ui.toastT > 0 || !step) return;
  if (step === ui.step && ui.toastT > -9) return;
  ui.step = step;
  say(step, 5);
}

// Speak once, when something changes. After that the drawing carries it.
const OUT = { pwr: 'Power is out', o2: 'Air is running out', bio: 'Food is running out' };
function noticeChanges() {
  const once = (bag, key, is, fn) => { if (is && !bag[key]) fn(); bag[key] = is; };
  if (landing()) { guideLanding(); return; }
  const low = (k) => (k === 'pwr' ? state.pwr <= 1.5 : state[k] < LOW[k]);
  for (const k of KINDS) {
    once(ui.low, k, low(k), () => {
      say(k !== 'h2o' ? OUT[k] : state.used > 12 ? 'Water is running out. The filters are too slow.' : 'Water is running out, and nothing is left to clean.', 3.4, 'bad');
      if (k !== 'pwr') later(`Next supply ship in ${shiftsWord(shiftsUntil(SUPPLY_AT))}`, 3);
    });
  }
  // The crates in the calendar turn red while you need them
  calendar.classList.toggle('need', KINDS.some((k) => k !== 'pwr' && low(k)));
  if (state.day >= 2 && bigShipIn() > 0) once(ui.low, 'big', true, () => later('A big ship comes on day 10. Tap the top to see its wishes.', 4));
  state.wishes.forEach((w, i) => once(ui.low, 'wish' + i, w && bigShipIn() > 0, () => later(`The big ship will like that: ${state.wishes.filter(Boolean).length} of 3`, 3)));
  for (const m of state.machines) {
    if (!needsCrew(m) || m.buildLeft) continue;
    once(ui.failing, m.id, m.condition < 30, () => pop({ kind: 'mach', id: m.id }, `${m.name} is failing`, TEXT_HUE.bad, 2.6));
    if (m.telegraph > 0 && !ui.taughtSurge && state.saved < 1) { ui.taughtSurge = true; say('Tap it before it blows', 2.6); }
  }
  if (state.time > 60) ui.taughtBuild = true;
  if (sheet && sheet.kind === 'pad' && state.time > 0) ui.taughtBuild = true; // already found it
  once(ui.low, 'idea', ideaReady(), () => say('A new idea. Tap the lab.', 3.4));
  once(ui.low, 'look', state.seen === 1 && state.introDone && state.time > 45 && REGIONS.some(canLook), () => later('What is out there? Double tap the dotted ground.', 3.6));
  once(ui.low, 'land', !state.lands.length && REGIONS.some((r) => canOpen(r) && state.parts >= landCost(r)), () => later('You can open new land. Double tap it.', 3.6));
  if (!ui.taughtBuild && !sheet && state.introDone && state.time > 13) { ui.taughtBuild = true; say('Double tap an empty plot to build', 3.2); }
}

// Twelve shifts: the whole pattern, drawn once. The fill shows where you are in it.
const calendar = $('calendar');
const calendarFill = [];
(function drawCalendar() {
  const NS = 'http://www.w3.org/2000/svg';
  const add = (tag, at) => { const n = document.createElementNS(NS, tag); for (const k in at) n.setAttribute(k, at[k]); calendar.appendChild(n); return n; };
  for (let i = 0; i < CYCLE; i++) {
    const x = 4 + Math.floor(i / DAY_SHIFTS) * 81 + (i % DAY_SHIFTS) * 24.500, night = isNight(i);
    const f = add('rect', { x, y: 17, width: 0, height: 8, fill: night ? '#5a639c' : HUE.star, stroke: 'none' });
    calendarFill.push({ f, x, w: 21 });
    add('path', { d: `M${x} 17.400q10-.9 21-.2l.3 8q-11 .7-21.200.1z`, 'stroke-width': 1.7, fill: 'none' });
    if (night) add('path', { d: `M${x + 4} 24.500l5-6.500m1.500 6.500l5-6.500m1 6.500l3-4`, 'stroke-width': 1.1 });
    if (SUPPLY_AT.includes(i)) add('path', { class: 'crate', d: `M${x + 5} 4.500l6-2 6 2v6.500l-6 2-6-2zm0 0l6 2 6-2m-6 2v6.500`, 'stroke-width': 1.5, fill: HUE.star });
    if (CREW_AT.includes(i)) {
      add('circle', { cx: x + 10.5, cy: 4.4, r: 2.8, 'stroke-width': 1.5, fill: '#fffdf6' });
      add('path', { d: `M${x + 6} 13q0-5 4.500-5t4.500 5z`, 'stroke-width': 1.5, fill: HUE.crew });
    }
  }
})();

// What is coming, drawn over its shift. Only while it is known.
const WEATHER_ART = {
  storm: 'M4 7q0-4 4-4 2-3 5-.5 4 0 4 4.500zM9 8l-2 3h3l-2 3', cold: 'M10 2v11M5 4.500l10 6M15 4.500l-10 6', bright: 'M10 5a2.800 2.800 0 1 0 .1 0M10 1v1.500M10 12.500V14M3.500 7.500H5M15 7.500h1.500',
  rocks: 'M12 9l4-7M8 12.500l-3-1.500 1-3.500 4-.5 1.500 3.500z', bug: '', trader: 'M4 7h12v4.500H4zM6 7l1.500-3.500h5L14 7',
};
const elUsed = $('used');
const weatherMark = document.createElementNS('http://www.w3.org/2000/svg', 'path');
for (const [k, v] of [['stroke-width', 1.5], ['fill', '#fffdf6']]) weatherMark.setAttribute(k, v);
calendar.appendChild(weatherMark);
let markKey = '';
function markWeather() {
  const n = state.weather ? { id: state.weather.id, at: state.shift } : knownNext();
  const i = n ? n.at % CYCLE : 0, busy = SUPPLY_AT.includes(i) || CREW_AT.includes(i);
  const key = n && n.at - state.shift < CYCLE ? n.id + i : '';
  if (key === markKey) return;
  markKey = key;
  weatherMark.setAttribute('d', key ? WEATHER_ART[n.id] : '');
  weatherMark.setAttribute('transform', `translate(${calendarFill[i].x + (busy ? 13 : 0.5)} 0)`);
}

// Day 10, and its three wishes, until it has come
const bigMark = document.createElementNS('http://www.w3.org/2000/svg', 'g');
bigMark.innerHTML = `<path d="M5 4l8-2.500 8 2.500v7l-8 2.500-8-2.500zm0 0l8 2.500 8-2.500m-8 2.500v7" stroke-width="1.6" fill="${HUE.star}"/>` + [31, 41, 51].map((x) => `<circle cx="${x}" cy="8" r="3.600" stroke-width="1.6"/>`).join('');
calendar.appendChild(bigMark);
const wishDots = [...bigMark.querySelectorAll('circle')];
function markBigShip() {
  const at = state.weather ? state.shift : (knownNext() || {}).at, crowded = at !== undefined && at % CYCLE < DAY_SHIFTS;
  bigMark.style.display = landing() || bigShipIn() <= 0 || crowded ? 'none' : '';
  wishDots.forEach((d, i) => { const c = state.wishes[i] ? HUE.bio : '#fffdf6'; if (d.getAttribute('fill') !== c) d.setAttribute('fill', c); });
}

function updateHUD() {
  markWeather();
  markBigShip();
  setBar(elUsed, usedPct());
  for (const s of STOCKS) {
    const v = stockPct(s.id);
    setBar(s.fill, v);
    s.el.classList.toggle('low', s.id === 'pwr' ? v < LOW.pwr : state[s.id] < LOW[s.id]);
  }
  setText(elParts, String(Math.floor(state.parts)));
  const at = state.shift % CYCLE;
  calendarFill.forEach((c, i) => {
    const w = String(i < at ? c.w : i > at ? 0 : Math.round(c.w * state.shiftT / SHIFT_SEC));
    if (c.f.getAttribute('width') !== w) c.f.setAttribute('width', w);
  });
  if (!waiting) noticeChanges();
  refreshSheet();
}

function showWin() {
  dropSave();
  closeSheet();
  $('over-title').textContent = 'The beacon is lit!';
  $('over-text').textContent = 'Home can see you now, and more people want to come.';
  $('btn-retry').textContent = 'Keep going';
  showCard(`${world()[0]}, lit on day ${state.won}`);
  wholeBase();
}
function showCard(title) {
  const card = postcard(title), pic = $('over-pic');
  pic.src = card.src;
  pic.alt = card.alt;
  $('btn-pic').href = card.src;
  $('over').classList.remove('hidden');
}
function showGameOver() {
  $('btn-retry').textContent = 'Try again';
  if (state.day > bestDay) { bestDay = state.day; saveBestDay(bestDay); }
  closeSheet();
  $('over-title').textContent = `You made it to day ${state.day}`;
  $('over-text').textContent = `${state.deathLog[state.deathLog.length - 1] || ''}. Best run: day ${bestDay}.${state.won ? ` The beacon still shines.` : ''}`;
  showCard(`${world()[0]}, ${count(state.day, 'day')}`);
}

function resetGame() {
  shareGame();
  state = createGame();
  newGameId();
  fx = { pings: [], sparks: [], floats: [] };
  dropSave();
  ui = freshUi();
  selectedCrewId = null;
  lastTap = null;
  setSimSpeed(1);
  elToast.className = 'toast';
  $('over').classList.add('hidden');
  closeSheet();
  resetCamera();
  updateHUD();
  if (FILM) return;
  // First the whole land, then home
  opening = 2.6;
  jumpTo(wholeLand());
  say(world().join('. ').replace(/\. $/, ''), 2.6);
}
let opening = 0;
let waiting = false;

// --- keep the browser's own gestures away ---------------------
const prevent = (e) => e.preventDefault();
for (const evt of ['gesturestart', 'gesturechange', 'gestureend', 'selectstart', 'dragstart', 'contextmenu']) {
  document.addEventListener(evt, (e) => { if (e.target.id !== 'over-pic') prevent(e); }, { passive: false });
}
document.addEventListener('touchstart', (e) => {
  if (e.touches.length > 1) e.preventDefault();
}, { passive: false });

// --- pointers: drag pans, two fingers pinch and turn ----------
const activePointers = new Map();
let gestureMoved = false;
let primaryStart = null;
let lastMulti = null;

const zoomTo = (z) => Math.max(0.24, Math.min(2.4, z));
function getMultiState() {
  const [a, b] = [...activePointers.values()];
  return { mx: (a.x + b.x) / 2, my: (a.y + b.y) / 2, dist: Math.hypot(b.x - a.x, b.y - a.y), angle: Math.atan2(b.y - a.y, b.x - a.x) };
}

canvas.addEventListener('pointerdown', (e) => {
  activePointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
  if (activePointers.size === 1) {
    gestureMoved = false;
    primaryStart = { x: e.clientX, y: e.clientY };
    lastMulti = null;
  } else if (activePointers.size === 2) {
    gestureMoved = true;
    lastMulti = getMultiState();
  }
});

canvas.addEventListener('pointermove', (e) => {
  const ptr = activePointers.get(e.pointerId);
  if (!ptr) return;
  const dx = e.clientX - ptr.x, dy = e.clientY - ptr.y;
  ptr.x = e.clientX;
  ptr.y = e.clientY;
  if (activePointers.size === 1) {
    if (!gestureMoved && Math.hypot(ptr.x - primaryStart.x, ptr.y - primaryStart.y) > 16) gestureMoved = true;
    if (gestureMoved) { camGoal = null; camPanX += dx; camPanY += dy; clampPan(); }
  } else if (activePointers.size === 2) {
    const cur = getMultiState();
    if (lastMulti) {
      camPanX += cur.mx - lastMulti.mx;
      camPanY += cur.my - lastMulti.my;
      clampPan();
      let d = cur.angle - lastMulti.angle;
      if (d > Math.PI) d -= Math.PI * 2;
      if (d < -Math.PI) d += Math.PI * 2;
      camGoal = null;
      holdGround(cur.mx, cur.my, () => {
        camYaw += d;
        camTargetYaw = camYaw;
        if (lastMulti.dist > 10) camZoom = zoomTo(camZoom * (cur.dist / lastMulti.dist));
      });
    }
    lastMulti = cur;
  }
});

function endPointer(e) {
  const ptr = activePointers.get(e.pointerId);
  const single = activePointers.size === 1;
  activePointers.delete(e.pointerId);
  if (e.type === 'pointerup' && single && !gestureMoved && ptr) handleTap(ptr.x, ptr.y, e.timeStamp);
  if (activePointers.size < 2) lastMulti = null;
}
canvas.addEventListener('pointerup', endPointer);
canvas.addEventListener('pointercancel', endPointer);
canvas.addEventListener('wheel', (e) => {
  e.preventDefault();
  camGoal = null;
  holdGround(e.clientX, e.clientY, () => { camZoom = zoomTo(camZoom * (e.deltaY < 0 ? 1.08 : 0.92)); });
}, { passive: false });

const toggleSheet = (kind) => { unlockAudio(); SFX.tap(); if (sheet && sheet.kind === kind) closeSheet(); else openSheet({ kind, id: kind }); };
$('hud').onclick = () => toggleSheet('station');
$('btn-menu').onclick = () => toggleSheet('menu');
btnSpeed.onclick = () => { unlockAudio(); setSimSpeed(simSpeed === 1 ? 2 : 1); SFX.tap(); };
$('btn-retry').onclick = () => {
  unlockAudio();
  if (state.hold && !state.gameOver) { keepGoing(); $('over').classList.add('hidden'); return; }
  resetGame();
};

window.addEventListener('keydown', (e) => {
  const k = e.key.toLowerCase();
  if (k === 'q') camTargetYaw += Math.PI * 0.5;
  else if (k === 'e') camTargetYaw -= Math.PI * 0.5;
  else if (k === 'r') resetCamera();
  else if (k === 'escape') closeSheet();
  else if (k === ' ') { e.preventDefault(); setSimSpeed(simSpeed === 1 ? 2 : 1); }
});

function resize() {
  vw = window.innerWidth;
  vh = window.innerHeight;
  phone = vw <= 560 || vh <= 500;
  const native = window.devicePixelRatio || 1;
  const fit = (cv, c, r) => {
    cv.width = Math.floor(vw * r);
    cv.height = Math.floor(vh * r);
    cv.style.width = vw + 'px';
    cv.style.height = vh + 'px';
    c.setTransform(r, 0, 0, r, 0, 0);
  };
  dpr = Math.min(native, phone && !FILM ? 1.5 : 2);
  fit(canvas, ctx, dpr);
  fit(labelCanvas, lctx, Math.min(native, 3));
  LABEL_WIDTHS.clear();
  clampPan();
}
window.addEventListener('resize', resize);
resize();
const savedRaw = FILM ? null : (() => { try { return localStorage.getItem(SAVE_KEY); } catch { return null; } })();
resetGame();
const kept = savedRaw ? loadGame(savedRaw) : null;
if (kept) {
  // Welcome back: everything as it was, and time waits for the first touch
  opening = 0;
  waiting = true;
  elToast.className = 'toast';
  ui.toastT = 0;
  resetCamera();
  ui.taughtBuild = ui.taughtSurge = true;
  if (state.hold) keepGoing();
  try { if (kept.view) viewBack(kept.view); else if (state.lands.length) wholeBase(); } catch { resetCamera(); }
  updateHUD();
  say('Welcome back. Tap to go on.', 1e9);
}
const goOn = () => { if (waiting) { waiting = false; ui.toastT = 0; } };
for (const ev of ['pointerdown', 'keydown']) window.addEventListener(ev, goOn, true);
for (const [on, ev] of [[document, 'visibilitychange'], [window, 'pagehide']]) on.addEventListener(ev, () => { if (ev === 'pagehide' || document.hidden) { saveGame(); shareGame(); } });

let hudAccum = 0, sinceSave = 0;
function frame(dt, nowSec) {
  if (opening > 0 && (opening -= dt) <= 0) lookAt(MID, MID, homeZoom());
  if (opening <= 0 && !waiting && !(sheet && sheet.kind === 'menu')) for (let i = 0; i < simSpeed; i++) { stepSim(dt, selectedCrewId); stepFx(dt); }
  for (const p of ui.pops) p.t -= dt;
  ui.pops = ui.pops.filter((p) => p.t > 0);
  if (ui.toastT > -10 && (ui.toastT -= dt) <= 0) elToast.classList.remove('on');
  if (ui.news.length && !sheet && !state.hold && ui.toastT < -0.35) say(...ui.news.shift());
  hudAccum += dt;
  if (hudAccum >= 0.16) { hudAccum = 0; updateHUD(); updateAudio(); }
  renderScene(nowSec);
  if (!waiting && (sinceSave += dt) >= 1) { sinceSave = 0; saveGame(); }
}

if (FILM) {
  // render_video.py drives the game one frame at a time through this
  window.GAME = {
    get state() { return state; }, get sheet() { return sheet; }, get labels() { return LABELS; }, get selected() { return selectedCrewId; },
    get SLOTS() { return SLOTS; }, get REGIONS() { return REGIONS; }, get CELLS() { return CELLS; }, SFX, TYPES, KINDS, CARGO, SHIFT_SEC, LIGHT_SEC, frame, stepSim, updateHUD, handleTap, hitTest, tapEntity, openSheet, closeSheet, build, upgrade, workLeft, scrap,
    assignCrewToMachine, bestCrewFor, workerOn, troubled, needsCrew, getMachine, stockPct, isNight, takeCargo, takeCrew, sendHome, shipDown,
    SHIP_POS, PARTS_POS, anchorOf, updateMetrics, P, resetGame, nextShift, describe,
    regionOf, regionOpen, seen, canLook, canOpen, sendToLook, scoutOf, linksAt, canLight, lightBeacon, lighting, story, postcard, IDEAS, GOALS, OPTIONS, WEATHER, MID, CREW_AT, SUPPLY_AT, buyLand, landCost, landOpen, landsOpen, ownLand, plots, allowed, betterOf, upgradeCost, canTune, tuneCost, tuneOre, canPayTune, tune, takeIdea, ideaReady, ideaCost, takeDrop, takeDeal, canDeal, capOf, levelOf, maxCrew, sites, builders, slotOf, machineThumb, cargoThumb, crewThumb, lookAt, wholeBase, saveGame, loadGame, groundAt, hasRunning, landing, missing, habitat, showWin,
    // Set a scene: see crates/isoshards-sim/src/stage.rs
    stage(...lines) { wasmSim.stage(...lines); syncState(); flushUi(); },
  };
} else {
  let lastTime = performance.now();
  const loop = (now) => {
    const dt = Math.min(0.05, Math.max(0.001, (now - lastTime) / 1000));
    lastTime = now;
    frame(dt, now / 1000);
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
}
