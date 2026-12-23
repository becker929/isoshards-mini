// The marker: camera, wobbly ink lines, streaky fills, solids

const canvas = document.getElementById('scene');
let ctx = canvas.getContext('2d', { alpha: false }); // swapped while drawing menu thumbnails
const labelCanvas = document.getElementById('labels');
const lctx = labelCanvas.getContext('2d');
const FILM = location.hash === '#film';
let vw = window.innerWidth;
let vh = window.innerHeight;
let dpr = 1;
let phone = false;

const INK = '#2b2a33';
const HUE = { used: '#93a06b', h2o: '#3b82d6', o2: '#a08ae6', bio: '#3fa35b', pwr: '#f08a24', hab: '#e8707a', home: '#e8707a', work: '#d9a21b', ice: '#8cc4ec', crew: '#e58fb5', star: '#f5c022', bad: '#e0453f', grey: '#a5a3ae' };
// Darker versions for text on paper (4.5:1 or better)
const TEXT_HUE = { h2o: '#1f5fae', o2: '#6247bd', bio: '#24743d', pwr: '#a85208', hab: '#b03a46', home: '#b03a46', work: '#7d5a00', crew: '#6a41b5', star: '#8a6400', bad: '#b3261e', ink: INK };
const WORD = { h2o: 'Water', o2: 'Air', bio: 'Food', pwr: 'Power', work: 'Tools', home: 'People' };

const homeZoom = () => (vw <= 560 && vh > vw ? 1.5 : 1.7); // the whole home cluster fits
let selectedCrewId = null;
let camPanX = 0, camPanY = 0, camYaw = 0, camTargetYaw = 0, camZoom = 1.5;
let camLift = 0, camLiftTarget = 0;

const MID = 9; // the habitat stands here, whatever the land looks like
const TALL = 1.4;
const M = { tileW: 34, tileH: 17, cubeH: 21, cx: 0, cy: 0, cos: 1, sin: 0, crewS: 0.74, ink: 1 };
const RENDER_ITEMS = [];

function clampPan() {
  // Far enough to put any land in the middle of the screen
  const mx = Math.max(vw * 0.72, M.tileW * 48), my = Math.max(vh * 0.72, M.tileH * 48);
  camPanX = Math.max(-mx, Math.min(mx, camPanX));
  camPanY = Math.max(-my, Math.min(my, camPanY));
}
// Ground point under a spot on the screen, and the pan that puts it back there after a turn or zoom
function groundAt(sx, sy) {
  const a = (sx - M.cx) / (M.tileW * 0.5), b = (sy - M.cy) / (M.tileH * 0.5);
  const u = (a + b) / 2, v = (b - a) / 2;
  return [u * M.cos + v * M.sin + MID, v * M.cos - u * M.sin + MID];
}
function holdGround(sx, sy, change) {
  updateMetrics();
  const g = groundAt(sx, sy);
  change();
  updateMetrics();
  camPanX += sx - projectX(g[0], g[1]);
  camPanY += sy - projectY(g[0], 0, g[1]);
  clampPan();
}
let camGoal = null; // { x, z, zoom }: the camera glides there until a finger takes over
function lookAt(x, z, zoom = camZoom) { camGoal = { x, z, zoom }; }
// The spot and zoom that show all of the land between the calendar and the buttons
function wholeLand(padX = 44, padY = 270) {
  updateMetrics();
  const pts = SHORE.flat().map((p) => P(p[0], 0, p[1]));
  const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
  const [x, z] = groundAt((x0 + x1) / 2, (y0 + y1) / 2);
  return { x, z, zoom: Math.min(homeZoom(), camZoom * Math.min((vw - padX) / (x1 - x0), (vh - padY) / (y1 - y0))) };
}
// Long land lies along the long side of the screen. Both views show the front of every machine.
function bestTurn(padX, padY) {
  const keep = camYaw, zoomAt = (yaw) => { camYaw = yaw; return wholeLand(padX, padY).zoom; };
  const turn = zoomAt(0) >= zoomAt(-Math.PI / 2) ? 0 : -Math.PI / 2;
  camYaw = keep;
  updateMetrics();
  return turn;
}
function wholeBase() { camGoal = wholeLand(); }
function jumpTo(g) {
  camZoom = g.zoom;
  camPanX = camPanY = 0;
  updateMetrics();
  camPanX = vw * 0.5 - projectX(g.x, g.z);
  camPanY = vh * 0.5 - camLift - projectY(g.x, 0, g.z);
}
function stepCamera() {
  if (!camGoal) return;
  const g = camGoal;
  camZoom += (g.zoom - camZoom) * 0.09;
  updateMetrics();
  const dx = vw * 0.5 - projectX(g.x, g.z), dy = vh * 0.5 - camLift - projectY(g.x, 0, g.z);
  camPanX += dx * 0.09;
  camPanY += dy * 0.09;
  if (Math.abs(dx) + Math.abs(dy) < 2 && Math.abs(g.zoom - camZoom) < 0.004) camGoal = null;
}

// Where you were looking, for the save. Turning the phone moves the middle, so pans are kept as a share of the screen.
const cameraNow = () => ({ x: camPanX / vw, y: camPanY / vh, yaw: camYaw, turn: camTargetYaw, zoom: camZoom, lift: camLift, goal: camGoal });
function cameraBack(c) {
  camPanX = c.x * vw; camPanY = c.y * vh;
  camYaw = c.yaw; camTargetYaw = c.turn;
  camZoom = c.zoom;
  camLift = camLiftTarget = c.lift;
  camGoal = c.goal;
  clampPan();
}
function resetCamera() {
  camPanX = camPanY = 0;
  camGoal = null;
  camZoom = homeZoom();
  camYaw = camTargetYaw = bestTurn();
}

function updateMetrics() {
  const portrait = vw <= 560 && vh > vw;
  M.tileW = Math.min(vw / 19.5, vh / 14.5) * camZoom * 1.12;
  M.tileH = M.tileW * (portrait ? 0.6 : 0.5);
  M.cubeH = M.tileW * 0.62;
  M.cx = vw * 0.5 + camPanX;
  M.cy = vh * (portrait ? 0.5 : 0.54) + camPanY - camLift;
  M.cos = Math.cos(camYaw);
  M.sin = Math.sin(camYaw);
  M.crewS = M.tileW / 46 * (phone ? 1.35 : 1.1);
  M.ink = Math.max(0.55, Math.min(1, M.tileW / 21)); // thinner lines from far away
  return M;
}

function projectX(x, z) {
  const rx = x - MID, rz = z - MID;
  return M.cx + ((rx * M.cos - rz * M.sin) - (rx * M.sin + rz * M.cos)) * (M.tileW * 0.5);
}
function depthOf(x, z) {
  const rx = x - MID, rz = z - MID;
  return (rx * M.cos - rz * M.sin) + (rx * M.sin + rz * M.cos);
}
function projectY(x, y, z) { return M.cy + depthOf(x, z) * (M.tileH * 0.5) - y * M.cubeH; }
const P = (x, y, z) => [projectX(x, z), projectY(x, y, z)];

function mixHex(a, b, t) {
  const f = (h, i) => parseInt(h.substr(i, 2), 16);
  return `rgb(${[1, 3, 5].map((i) => Math.round(f(a, i) + (f(b, i) - f(a, i)) * t)).join(',')})`;
}

// --- the hand -------------------------------------------------
// Fixed noise, so a line keeps its wobble. Living things redraw 3 times a second.
const NOISE = new Float32Array(1024);
for (let i = 0; i < 1024; i++) {
  const s = Math.sin(i * 127.1 + 311.7) * 43758.5453;
  NOISE[i] = (s - Math.floor(s)) * 2 - 1;
}
const nz = (i) => NOISE[i & 1023];
let boil = 0;
let paper = '#fffdf6';

// Marker ink: one flat color plus overlapping diagonal strokes, cached as a pattern.
// Each one is a quarter of a megabyte, so tones come in 16 steps and the cache has a limit:
// a tone that changed every frame once filled a phone's memory.
const PAINTS = new Map(), PAINTS_MAX = 200;
let paintAX = NaN, paintAY = NaN, paintMx = null;
function paint(color, tone) {
  tone = Math.round(tone * 16) / 16;
  const key = color + tone;
  let p = PAINTS.get(key);
  if (!p) {
    const S = 256, N = 14, c = document.createElement('canvas');
    c.width = c.height = S;
    const g = c.getContext('2d');
    g.globalAlpha = tone * 0.72;
    g.fillStyle = color;
    g.fillRect(0, 0, S, S);
    g.strokeStyle = color;
    for (let i = -N; i < N * 2; i++) {
      const k = ((i % N) + N) % N;
      g.globalAlpha = tone * (0.16 + 0.16 * nz(k * 3 + 5));
      g.lineWidth = 13 + nz(k * 5 + 2) * 6;
      const x = i * S / N + nz(k * 7) * 4;
      g.beginPath(); g.moveTo(x - 20, S + 20); g.lineTo(x + S + 20, -20); g.stroke();
    }
    p = ctx.createPattern(c, 'repeat');
    if (PAINTS.size >= PAINTS_MAX) PAINTS.clear();
    if (paintMx) p.setTransform(paintMx);
    PAINTS.set(key, p);
  }
  return p;
}
// Keep the strokes stuck to the drawing while the camera pans
function anchorPaints() {
  if (M.cx === paintAX && M.cy === paintAY) return;
  paintAX = M.cx; paintAY = M.cy;
  paintMx = new DOMMatrix([0.5, 0, 0, 0.5, M.cx % 128, M.cy % 128]);
  PAINTS.forEach((p) => p.setTransform(paintMx));
}

function trace(pts, ox, oy, seed) {
  ctx.beginPath();
  for (let i = 0; i < pts.length; i++) {
    const x = pts[i][0] + ox + (seed ? nz(seed + i * 2) * 1.1 : 0);
    const y = pts[i][1] + oy + (seed ? nz(seed + i * 2 + 1) * 1.1 : 0);
    if (i) ctx.lineTo(x, y); else ctx.moveTo(x, y);
  }
  ctx.closePath();
}
// Paper first so shapes cover what is behind them, then color a little off the lines
function fillShape(pts, color, tone, seed) {
  trace(pts, 0, 0, 0);
  ctx.fillStyle = paper;
  ctx.fill();
  if (color) wash(pts, color, tone, seed);
}
function wash(pts, color, tone, seed) {
  trace(pts, 1.3, 0.9, seed + 11);
  ctx.fillStyle = paint(color, tone);
  ctx.fill();
}
function seg(a, b, seed) {
  const dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy) || 1;
  const w = Math.min(2.4, 0.4 + len * 0.014), o = Math.min(1.4, len * 0.04);
  const s = seed * 7;
  ctx.moveTo(a[0] - dx / len * o + nz(s) * 0.6, a[1] - dy / len * o + nz(s + 1) * 0.6);
  ctx.quadraticCurveTo((a[0] + b[0]) * 0.5 + nz(s + 2) * w, (a[1] + b[1]) * 0.5 + nz(s + 3) * w,
    b[0] + dx / len * o + nz(s + 4) * 0.6, b[1] + dy / len * o + nz(s + 5) * 0.6);
}
function oval(cx, cy, rx, ry, seed, a0 = 0, a1 = Math.PI * 2 + 0.25) {
  const n = Math.max(6, Math.ceil((a1 - a0) * 2.4));
  let px = 0, py = 0;
  for (let i = 0; i <= n; i++) {
    const a = a0 + (a1 - a0) * i / n, r = 1 + nz(seed + i) * 0.035;
    const x = cx + Math.cos(a) * rx * r, y = cy + Math.sin(a) * ry * r;
    if (i === 0) ctx.moveTo(x, y);
    else if (i === 1) ctx.lineTo((px + x) / 2, (py + y) / 2);
    else ctx.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
    px = x; py = y;
  }
  ctx.lineTo(px, py);
}
function pen(width, color = INK) {
  ctx.strokeStyle = color;
  ctx.lineWidth = width * M.ink;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.beginPath();
}
function dot(x, y, r, color) {
  ctx.beginPath(); ctx.arc(x, y, r, 0, Math.PI * 2); ctx.fillStyle = color; ctx.fill();
}

// --- solids ---------------------------------------------------
const faceTurn = (nx, nzv) => [nx * M.cos - nzv * M.sin, nx * M.sin + nzv * M.cos];

// Upright solid from a ground outline. level: how far up the color reaches (0 to 1)
function prism(poly, yb, yt, color, seed, level = 1, width = 2.1, topTone = 0.4) {
  const n = poly.length;
  const top = poly.map((p) => P(p[0], yt, p[1]));
  const h = (yt - yb) * M.cubeH;
  const vis = [];
  for (let i = 0; i < n; i++) {
    const a = poly[i], b = poly[(i + 1) % n];
    const t = faceTurn(b[1] - a[1], a[0] - b[0]);
    vis.push(t[0] + t[1] > 0.001);
    if (!vis[i]) continue;
    const ta = top[i], tb = top[(i + 1) % n];
    fillShape([ta, tb, [tb[0], tb[1] + h], [ta[0], ta[1] + h]], null);
    if (color && level > 0.02) {
      const d = h * (1 - level);
      wash([[ta[0], ta[1] + d], [tb[0], tb[1] + d], [tb[0], tb[1] + h], [ta[0], ta[1] + h]], color, t[0] - t[1] < 0 ? 1 : 0.7, seed + i * 9);
    }
  }
  fillShape(top, level > 0.96 ? color : null, topTone, seed + 77);
  pen(width);
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    seg(top[i], top[j], seed + i);
    if (!vis[i]) continue;
    const ba = [top[i][0], top[i][1] + h], bb = [top[j][0], top[j][1] + h];
    seg(ba, bb, seed + i + 20);
    seg(top[i], ba, seed + i + 40);
    if (!vis[j]) seg(top[j], bb, seed + j + 40);
  }
  ctx.stroke();
}
const rect = (x, z, rx, rz) => [[x - rx, z - rz], [x + rx, z - rz], [x + rx, z + rz], [x - rx, z + rz]];
const box = (x, z, rx, rz, yb, yt, color, seed, level, width) => prism(rect(x, z, rx, rz), yb, yt, color, seed, level, width);

function tank(x, z, r, yb, yt, color, seed, level) {
  const px = projectX(x, z), by = projectY(x, yb, z), ty = projectY(x, yt, z);
  const rx = M.tileW * r, ry = M.tileH * r;
  const body = (y) => {
    ctx.beginPath();
    ctx.ellipse(px, by, rx, ry, 0, 0, Math.PI);
    ctx.lineTo(px - rx, y);
    ctx.ellipse(px, y, rx, ry, 0, Math.PI, 0, true);
    ctx.closePath();
  };
  body(ty); ctx.fillStyle = paper; ctx.fill();
  ctx.beginPath(); ctx.ellipse(px, ty, rx, ry, 0, 0, Math.PI * 2); ctx.fill();
  if (color && level > 0.02) {
    const ly = by + (ty - by) * level;
    body(ly); ctx.fillStyle = paint(color, 0.85); ctx.fill();
    ctx.beginPath(); ctx.ellipse(px, ly, rx, ry, 0, 0, Math.PI * 2); ctx.fillStyle = paint(color, 0.4); ctx.fill();
  }
  pen(2.1);
  oval(px, ty, rx, ry, seed);
  oval(px, by, rx, ry, seed + 30, 0, Math.PI);
  seg([px - rx, ty], [px - rx, by], seed + 1);
  seg([px + rx, ty], [px + rx, by], seed + 2);
  ctx.stroke();
}

function tile(x, z, rx, rz, y, color, tone, seed) {
  wash(rect(x, z, rx, rz).map((p) => P(p[0], y, p[1])), color, tone, seed);
}
