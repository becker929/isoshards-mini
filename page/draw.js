// Everything drawn on the field: machines, crew, land, sky, names

function burst(x, y, r, color, nowSec) {
  const k = 1 + Math.sin(nowSec * 11) * 0.12;
  pen(3, color);
  for (let i = 0; i < 7; i++) {
    const a = -Math.PI + (i / 6) * Math.PI;
    const c = Math.cos(a), s = Math.sin(a) * 0.9;
    seg([x + c * r * k, y + s * r * k], [x + c * r * 1.36 * k, y + s * r * 1.36 * k], i + boil);
  }
  ctx.stroke();
}
function bang(x, y, color, big) {
  const h = big ? 17 : 13;
  pen(big ? 8.5 : 7.5, paper);
  ctx.moveTo(x + 1, y - h); ctx.lineTo(x, y - 5); ctx.moveTo(x, y + 1); ctx.lineTo(x, y + 1.2);
  ctx.stroke();
  pen(big ? 4.4 : 3.6, color);
  ctx.moveTo(x + 1, y - h); ctx.lineTo(x, y - 5); ctx.moveTo(x, y + 1); ctx.lineTo(x, y + 1.2);
  ctx.stroke();
}

const CLOUDS = [{ x: 0.5, y: 0.20, s: 1, v: 0.0035 }, { x: 0.78, y: 0.155, s: 0.75, v: 0.005 }, { x: 0.55, y: 0.86, s: 0.9, v: 0.004 }];
function drawSky(nowSec, em) {
  ctx.fillStyle = mixHex('#fbf6ea', '#a7aecb', em);
  ctx.fillRect(0, 0, vw, vh);
  if (em > 0.02) {
    ctx.globalAlpha = em * 0.35;
    ctx.fillStyle = paint('#5a639c', 0.6);
    ctx.fillRect(0, 0, vw, vh);
    ctx.globalAlpha = 1;
  }

  pen(1.8, em > 0.5 ? '#5b628a' : '#b9b5a8');
  for (const c of CLOUDS) {
    const x = (((c.x + nowSec * c.v) % 1.3) - 0.15) * vw, y = c.y * vh, r = 13 * c.s;
    oval(x - r * 1.3, y, r * 0.8, r * 0.7, 3, Math.PI * 0.6, Math.PI * 1.65);
    oval(x, y - r * 0.4, r, r * 0.9, 9, Math.PI * 1.08, Math.PI * 1.95);
    oval(x + r * 1.4, y, r * 0.85, r * 0.7, 15, Math.PI * 1.35, Math.PI * 2.4);
    seg([x - r * 1.6, y + r * 0.6], [x + r * 1.7, y + r * 0.6], 21);
  }
  ctx.stroke();

  const sx = vw * 0.15, sy = Math.max(148, vh * 0.2), r = phone ? 17 : 21;
  ctx.beginPath(); ctx.arc(sx + 1.5, sy + 1, r, 0, Math.PI * 2);
  ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(HUE.star, 1); ctx.fill();
  if (em > 0.04) {
    ctx.save();
    ctx.beginPath(); ctx.arc(sx, sy, r, 0, Math.PI * 2); ctx.clip();
    dot(sx + (1 - em) * r * 2.1 + r * 0.22, sy - r * 0.1, r * 0.95, INK);
    ctx.restore();
  }
  pen(2.3);
  oval(sx, sy, r, r, 40);
  for (let i = 0; i < 9; i++) {
    const a = i / 9 * Math.PI * 2 + 0.2, l = (0.62 - em * 0.4) * r;
    seg([sx + Math.cos(a) * r * 1.35, sy + Math.sin(a) * r * 1.35], [sx + Math.cos(a) * (r * 1.35 + l), sy + Math.sin(a) * (r * 1.35 + l)], 50 + i + boil);
  }
  ctx.stroke();
  if (weatherIs('bright') && em < 0.5) { pen(2.3, HUE.star); for (let i = 0; i < 9; i++) { const a = i / 9 * Math.PI * 2 + 0.55; seg([sx + Math.cos(a) * r * 1.6, sy + Math.sin(a) * r * 1.6], [sx + Math.cos(a) * r * 2.5, sy + Math.sin(a) * r * 2.5], 60 + i + boil); } ctx.stroke(); }
}
// Drawn over everything, but thin
function drawWeather(nowSec) {
  if (weatherIs('storm')) {
    pen(1.7, 'rgba(59, 90, 150, 0.45)');
    for (let i = 0; i < 46; i++) {
      const x = ((nz(i) * 0.5 + 0.5) * 1.3 - ((nowSec * 0.5 + i * 0.13) % 1) * 0.25) * vw, y = ((nowSec * 1.5 + i * 0.371) % 1) * vh * 1.1 - 20;
      ctx.moveTo(x, y); ctx.lineTo(x - 6, y + 17);
    }
    ctx.stroke();
  } else if (weatherIs('cold')) {
    for (let i = 0; i < 34; i++) {
      const x = (((nz(i) * 0.5 + 0.5) + Math.sin(nowSec * 0.7 + i) * 0.02) % 1) * vw, y = ((nowSec * 0.09 + i * 0.317) % 1) * vh;
      dot(x, y, 2.6 + nz(i + 50), '#fffdf6');
      pen(1.1, 'rgba(59, 130, 214, 0.55)'); ctx.arc(x, y, 2.8 + nz(i + 50), 0, Math.PI * 2); ctx.stroke();
    }
  }
}

const LAND_HUE = { ice: '#8cc4ec', ridge: '#f5c022', meadow: '#7dc06a', crater: '#b08a6a', spring: '#f0a0a8', hill: '#b9b3c9', plain: '#cfc6a8' };
// What stands on the cells where nothing can be built. It says what the land is good for.
function landArt(land, x, z, seed, nowSec) {
  const k = 0.95 + nz(seed) * 0.15;
  if (land === 'ice') {
    for (const [ox, oz, r, h] of [[-0.6, -0.5, 0.52, 1.3], [0.6, -0.1, 0.6, 0.85], [-0.2, 0.8, 0.42, 0.6]]) prism([[x + ox - r, z + oz], [x + ox, z + oz - r], [x + ox + r, z + oz], [x + ox, z + oz + r]], 0, h * k, HUE.ice, seed + ox * 9, 1, 1.9);
  } else if (land === 'ridge') {
    for (const [ox, oz, r, h] of [[-0.6, -0.5, 1, 0.6], [0.5, 0.4, 0.8, 1.1]]) prism([[x + ox - r, z + oz + r * 0.4], [x + ox - r * 0.5, z + oz - r], [x + ox + r, z + oz - r * 0.5], [x + ox + r * 0.6, z + oz + r]], 0, h * k, LAND_HUE.ridge, seed + ox * 9, 1, 1.9);
  } else if (land === 'meadow') {
    plants(x, z, 0, 0.6 * k, [[-1.2, -0.7], [0.2, -1.1], [1.1, 0], [-0.7, 0.7], [0.4, 1.1]], false, nowSec);
  } else if (land === 'crater') {
    const c = P(x, 0, z), r = 1.45 * k;
    ctx.beginPath(); ctx.ellipse(c[0], c[1], M.tileW * r, M.tileH * r, 0, 0, Math.PI * 2); ctx.fillStyle = paint('#8a6a50', 0.7); ctx.fill();
    pen(2.2); oval(c[0], c[1], M.tileW * r, M.tileH * r, seed); oval(c[0], c[1] + 3, M.tileW * r * 0.6, M.tileH * r * 0.5, seed + 9); ctx.stroke();
  } else if (land === 'spring') {
    const c = P(x, 0, z), r = 1.35 * k;
    ctx.beginPath(); ctx.ellipse(c[0], c[1], M.tileW * r, M.tileH * r * 0.85, 0, 0, Math.PI * 2); ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint('#6fc3d6', 0.8); ctx.fill();
    pen(2.2); oval(c[0], c[1], M.tileW * r, M.tileH * r * 0.85, seed); ctx.stroke();
    puffs(x, 0.15, z, nowSec * 0.6, 3, 6 * M.ink);
  } else if (land === 'hill') {
    prism([[x - 1.5, z + 0.7], [x - 0.8, z - 1.3], [x + 1.2, z - 1.1], [x + 1.4, z + 1.2]], 0, (0.8 + nz(seed) * 0.35) * k, LAND_HUE.hill, seed, 1, 1.9);
  } else {
    for (const [ox, oz, r] of [[-0.7, 0.2, 0.42], [0.5, -0.4, 0.3], [0.3, 0.8, 0.22]]) box(x + ox, z + oz, r, r * 0.8, 0, r * k, '#b6ad93', seed + ox * 9, 1, 1.7);
  }
}
const flat = (pts) => pts.map((p) => P(p[0], 0, p[1]));
function dashed(pts, seed, gap = 26) {
  for (let i = 0; i < pts.length; i++) {
    const a = pts[i], b = pts[(i + 1) % pts.length], n = Math.max(1, Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / gap));
    for (let j = 0; j < n; j++) { const t = (j + 0.2) / n, u = (j + 0.75) / n; seg([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u], seed + i * 5 + j); }
  }
}
const LAND_THICK = 0.62;
// All of the land, there from the start. Yours has a grid. The rest is a sketch, or unknown.
function drawGround(nowSec, em) {
  const drop = LAND_THICK * M.cubeH, coast = COAST.map(([a, b]) => [P(a[0], 0, a[1]), P(b[0], 0, b[1]), faceTurn(b[1] - a[1], a[0] - b[0])]);
  const cliffs = coast.filter((c) => c[2][0] + c[2][1] > 0.001);
  for (const [a, b, t] of cliffs) fillShape([a, b, [b[0], b[1] + drop], [a[0], a[1] + drop]], HUE.grey, t[0] - t[1] < 0 ? 1 : 0.7, 300);
  pen(2.4);
  cliffs.forEach(([a, b], i) => { seg([a[0], a[1] + drop], [b[0], b[1] + drop], 320 + i); seg(a, [a[0], a[1] + drop], 360 + i); });
  ctx.stroke();
  ctx.beginPath();
  for (const loop of SHORE) { flat(loop).forEach((p, i) => (i ? ctx.lineTo(p[0], p[1]) : ctx.moveTo(p[0], p[1]))); ctx.closePath(); }
  ctx.fillStyle = paper; ctx.fill('evenodd');

  for (const r of REGIONS) {
    const own = ownLand(r.id), open = regionOpen(r), poly = flat(r.poly), done = open ? 1 : own ? workDone(own) : 0;
    if (r.n && seen(r)) wash(poly, LAND_HUE[r.land], open ? 0.36 : 0.14 + done * 0.2, 1210);
    else if (r.n) wash(poly, '#a5a3ae', 0.3, 1230);
    if (done) {
      // The builder draws the grid line by line
      pen(1.7, 'rgba(43, 42, 51, 0.26)');
      const n = r.inner.length * done;
      r.inner.forEach((s, i) => { if (i < n) { const a = P(s.a[0], 0, s.a[1]), b = P(s.b[0], 0, s.b[1]), k = Math.min(1, n - i); seg(a, [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k], 1240 + i); } });
      ctx.stroke();
    }
  }
  // Edges: solid around what is yours, dotted around what you could have
  for (const r of REGIONS) {
    const poly = flat(r.poly);
    if (regionOpen(r)) { pen(2, 'rgba(43, 42, 51, 0.6)'); for (let i = 0; i < poly.length; i++) seg(poly[i], poly[(i + 1) % poly.length], 1260 + i); ctx.stroke(); continue; }
    if (!state.introDone) continue;
    const look = canLook(r), pay = canOpen(r) && state.parts >= landCost(r);
    if (!look && !canOpen(r)) continue;
    ctx.globalAlpha = look || pay ? 0.9 : 0.4;
    pen(look || pay ? 2.6 : 1.8, pay ? HUE.star : INK);
    dashed(poly, 1280, look ? 13 : 26);
    ctx.stroke();
    ctx.globalAlpha = 1;
  }
  pen(2.6);
  coast.forEach(([a, b], i) => seg(a, b, 1300 + i));
  ctx.stroke();
  // Nobody knows what is here: clouds
  pen(1.8, 'rgba(43, 42, 51, 0.32)');
  for (const r of REGIONS) {
    if (seen(r)) continue;
    r.cells.forEach((c, i) => {
      if (i % 2) return;
      const k = M.tileW / 24, [x, y] = P(c.x + Math.sin(nowSec * 0.3 + i + r.n) * 0.25, 0, c.z);
      oval(x - 11 * k, y, 8 * k, 6 * k, 1400 + i, Math.PI * 0.6, Math.PI * 1.65); oval(x, y - 4 * k, 10 * k, 8 * k, 1410 + i, Math.PI * 1.08, Math.PI * 1.95); oval(x + 12 * k, y, 8 * k, 6 * k, 1420 + i, Math.PI * 1.35, Math.PI * 2.4);
      seg([x - 14 * k, y + 5 * k], [x + 15 * k, y + 5 * k], 1430 + i);
    });
  }
  ctx.stroke();
  if (em > 0.02) {
    ctx.globalAlpha = em * 0.4;
    for (const loop of SHORE) wash(flat(loop), '#7b83b8', 0.5, 311);
    ctx.globalAlpha = 1;
  }
}
// A ring that closes as the builder works
function progressRing(x, y, color, done) {
  dot(x, y, 14, paper);
  pen(1.8); oval(x, y, 14, 14, 740); ctx.stroke();
  pen(6, color);
  ctx.moveTo(x, y - 8.5);
  ctx.arc(x, y, 8.5, -Math.PI / 2, -Math.PI / 2 + 0.02 + done * Math.PI * 2);
  ctx.stroke();
}

function drawWire(a, b, live, speed, color, nowSec, seed) {
  const p = P(a.x, 0.02, a.z), q = P(b.x, 0.02, b.z);
  ctx.globalAlpha = live ? 0.45 : 0.3;
  pen(3, live ? color : HUE.grey);
  seg(p, q, seed);
  ctx.stroke();
  ctx.globalAlpha = 1;
  if (!live) return;
  const t = (nowSec * speed * 0.6 + nz(seed) * 0.5 + 0.5) % 1;
  dot(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, 3.4 * M.ink, color);
}

// Machines feed the middle of their cluster, and clusters feed each other all the way home
function drawWires(nowSec) {
  if (!habitat()) return;
  const busy = new Map();
  state.machines.forEach((m, i) => {
    if (m.buildLeft || m.buildAnim < 0.75) return;
    const r = regionOf(m.region), live = m.running || typeOf(m).passive;
    if (live || !busy.has(r.n)) busy.set(r.n, m);
    if (Math.hypot(m.x - r.x, m.z - r.z) > 1) drawWire(m, r, live, 0.25 + 0.3 * m.condition / 100, HUE[m.kind], nowSec, 400 + i * 4);
  });
  const next = new Map(), todo = [0];
  while (todo.length) { const a = todo.shift(); for (const b of REGIONS[a].near) if (b && !next.has(b) && regionOpen(REGIONS[b])) { next.set(b, a); todo.push(b); } }
  const lines = new Map();
  for (const [n, m] of busy) for (let r = n; next.has(r); r = next.get(r)) if (!lines.has(r)) lines.set(r, m);
  for (const [n, m] of lines) drawWire(REGIONS[n], REGIONS[next.get(n)], m.running || typeOf(m).passive, 0.4, HUE[m.kind], nowSec, 470 + n);
}

// What neighbors do for each other. Shown while you choose a plot, or tap a machine.
function drawLinks(slotId, type, nowSec) {
  const here = CELLS.find((s) => s.id === slotId);
  for (const l of linksAt(slotId, type)) {
    const there = CELLS.find((s) => s.id === l.other), good = l.gain + l.mood > 0, color = good ? HUE.bio : HUE.bad;
    const [a, b] = l.out ? [here, there] : [there, here], side = l.out ? 0.28 : -0.28;
    const p = P(a.x, 0.1, a.z + side), q = P(b.x, 0.1, b.z + side), at = (t) => [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
    pen(9, paper); seg(at(0.24), at(0.76), 1500); ctx.stroke();
    pen(5, color); seg(at(0.24), at(0.76), 1500 + boil); ctx.stroke();
    const tip = at(0.8), back = at(0.66), dx = tip[0] - back[0], dy = tip[1] - back[1];
    pen(5, color); seg([back[0] - dy * 0.6, back[1] + dx * 0.6], tip, 1504); seg([back[0] + dy * 0.6, back[1] - dx * 0.6], tip, 1505); ctx.stroke();
    // The number stands on the machine that changes
    const m = getMachine(b.id), what = l.gain || l.mood, top = P(b.x, MACHINE_TOP[m ? m.type : type], b.z);
    addLabel(1, `${what > 0 ? '+' : '−'}${Math.abs(Math.round(l.gain ? l.gain * 100 : l.mood))}% ${l.gain ? '' : 'mood'}`.trim(), top[0], top[1] - 14, good ? TEXT_HUE.bio : TEXT_HUE.bad, 1);
  }
}

function drawPad(pad) {
  if (getMachine(pad.id)) return;
  const ready = landing() || state.parts >= 10, picked = sheet && sheet.kind === 'pad' && sheet.id === pad.id;
  if (picked) wash(flat(pad.hex), HUE.star, 0.5, 500);
  ctx.globalAlpha = ready || picked ? 1 : 0.3;
  pen(ready ? 3.4 : 2, ready ? HUE.star : INK);
  const [x, y] = P(pad.x, 0, pad.z), k = M.tileW * 0.36;
  seg([x - k, y], [x + k, y], 541);
  seg([x, y - k * 0.7], [x, y + k * 0.7], 542);
  ctx.stroke();
  ctx.globalAlpha = 1;
}

const MACHINE_TOP = { hab: 1.75, solar: 1.25, battery: 1.5, reactor: 2.1, filter: 1.6, still: 2.1, maker: 1.75, algae: 2.1, planter: 1.35, greenhouse: 1.95,
  wind: 2.7, bank: 1.6, suntower: 2.7, steam: 2.1, dew: 1.7, tower: 2.3, drill: 2.4, airtank: 1.6, moss: 1.7, pantry: 1.6, pond: 0.9, kitchen: 1.8, orchard: 2, lab: 1.9, shop: 1.6, mine: 2.1, dock: 1.1, robots: 1.5, rod: 2.8, post: 1.7, scope: 2, bunks: 1.7, lounge: 1.5, clinic: 1.6, school: 1.7, beacon: 3 };

function plants(x, z, y, size, spots, wilted, nowSec) {
  for (let i = 0; i < spots.length; i++) {
    const b = P(x + spots[i][0], y, z + spots[i][1]);
    const h = M.cubeH * (0.16 + 0.62 * size), lean = wilted ? 7 : Math.sin(nowSec * 1.4 + i) * 1.4;
    const t = [b[0] + lean, b[1] - h * (wilted ? 0.55 : 1)], l = 0.45 + 0.6 * size;
    pen(2); seg(b, t, 660 + i); ctx.stroke();
    for (const d of [-1, 1]) {
      ctx.beginPath();
      ctx.ellipse(t[0] + d * 3.6 * l, t[1] + 1.5, 4.8 * l, 2.7 * l, d * (wilted ? 0.9 : -0.5), 0, Math.PI * 2);
      ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(wilted ? '#a98b4a' : HUE.bio, 1); ctx.fill();
      ctx.strokeStyle = INK; ctx.lineWidth = 1.3; ctx.stroke();
    }
  }
}
function boltAt(x, y, k, seed) {
  const s = M.tileW / 40 * k;
  const q = [[2, -9], [-6, 2], [-1, 2], [-3, 10], [6, -2], [1, -2]].map((p) => [x + p[0] * s, y + p[1] * s]);
  fillShape(q, HUE.star, 1, seed);
  pen(1.7); for (let i = 0; i < 6; i++) seg(q[i], q[(i + 1) % 6], seed + 1 + i); ctx.stroke();
}
function dropAt(x, y, r) {
  ctx.beginPath(); ctx.moveTo(x, y - r * 1.5);
  ctx.quadraticCurveTo(x + r * 1.5, y + r * 0.7, x, y + r);
  ctx.quadraticCurveTo(x - r * 1.5, y + r * 0.7, x, y - r * 1.5);
  ctx.fillStyle = HUE.h2o; ctx.fill(); ctx.strokeStyle = INK; ctx.lineWidth = 1.4; ctx.stroke();
}
function puffs(x, y, z, nowSec, n, size) {
  pen(1.6);
  for (let i = 0; i < n; i++) {
    const t = (nowSec * 0.5 + i / n) % 1, b = P(x, y + t * 0.8, z), dx = Math.sin(t * 5 + i) * 4, r = size * (0.5 + t * 0.5) * (1 - t * 0.4);
    ctx.moveTo(b[0] + dx + r, b[1]); ctx.arc(b[0] + dx, b[1], r, 0, Math.PI * 2);
  }
  ctx.stroke();
}

// One drawing per type. c: color or grey, l: how much color is left, h: height, u: bump
const DRAW = {
  hab(m, x, z, h, u, c, l, now, seed) {
    box(x, z, m.rx, m.rz, u, 0.72 * h + u, null, seed);
    const side = faceTurn(0, 1)[0] + faceTurn(0, 1)[1] > 0 ? 1 : -1, fz = z + m.rz * side;
    const lit = state.eclipseMix > 0.4 ? HUE.star : HUE.h2o;
    const pane = (a, b, y0, y1, col, s) => {
      const q = [P(x + a, y1 * h + u, fz), P(x + b, y1 * h + u, fz), P(x + b, y0 * h + u, fz), P(x + a, y0 * h + u, fz)];
      wash(q, col, col === HUE.star ? 1 : 0.55, s);
      pen(1.7); for (let i = 0; i < 4; i++) seg(q[i], q[(i + 1) & 3], s + i); ctx.stroke();
    };
    pane(-1.1, -0.55, 0.28, 0.52, lit, 620);
    pane(0.55, 1.1, 0.28, 0.52, lit, 630);
    pane(-0.22, 0.24, 0.02, 0.5, HUE.hab, 640);
    box(x, z, m.rx * 0.72, m.rz * 0.7, 0.72 * h + u, 0.98 * h + u, HUE.hab, seed + 4);
    const a = P(x + 0.5, 0.98 * h + u, z), b = [a[0], a[1] - 15], w = Math.sin(now * 2.2) * 1.6;
    pen(2); seg(a, b, 650); ctx.stroke();
    fillShape([b, [b[0] + 11, b[1] + 3 + w], [b[0], b[1] + 7]], HUE.star, 1, 651);
    pen(1.7); seg(b, [b[0] + 11, b[1] + 3 + w], 652); seg([b[0] + 11, b[1] + 3 + w], [b[0], b[1] + 7], 653); ctx.stroke();
  },
  solar(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.5, 0.5, u, 0.42 * h + u, c, seed, l);
    const y = 0.62 * h + u;
    pen(2.4); seg(P(x, 0.42 * h + u, z), P(x, y, z), seed + 8); ctx.stroke();
    for (const s of depthOf(x, z - 0.5) < depthOf(x, z + 0.5) ? [-1, 1] : [1, -1]) {
      const pz = z + s * 0.5;
      box(x, pz, 0.98, 0.4, y - 0.07, y, state.eclipse ? HUE.grey : HUE.star, seed + 14 + s, 1, 1.9);
      pen(1.4);
      for (const g of [-0.33, 0.33]) seg(P(x + g, y, pz - 0.4), P(x + g, y, pz + 0.4), 697 + s);
      ctx.stroke();
    }
  },
  battery(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.66, 0.66, u, 0.8 * h + u, HUE.pwr, seed, m.thumb ? 0.7 : state.pwr / powerCap());
    for (const o of [-0.3, 0.3]) box(x + o, z, 0.13, 0.13, 0.8 * h + u, 0.92 * h + u, HUE.grey, seed + 9, 1, 1.6);
    const b = P(x, 0.4 * h + u, z);
    boltAt(b[0], b[1] + M.tileH * 0.5, 0.8, 690);
  },
  reactor(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.92, u, 0.14 * h + u, null, seed);
    const back = depthOf(x - 0.5, z) < depthOf(x + 0.5, z) ? -0.56 : 0.56;
    tank(x + back, z - 0.3, 0.24, 0.14 * h + u, 1.3 * h + u, c, seed + 5, l);
    tank(x - back * 0.25, z + 0.12, 0.62, 0.14 * h + u, 0.98 * h + u, c, seed + 3, l);
    const b = P(x - back * 0.25, 0.5 * h + u, z + 0.12);
    boltAt(b[0], b[1] + 6, 1.1, 690);
    if (m.running) puffs(x + back, 1.4 * h + u, z - 0.3, now, 2, 6);
  },
  filter(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.8, 0.6, u, 0.14 * h + u, null, seed);
    tank(x, z, 0.46, 0.14 * h + u, 0.78 * h + u, c, seed + 3, l);
    const a = P(x, 0.78 * h + u, z), b = P(x + 0.66, 0.14 * h + u, z), t = a[1] - 10;
    pen(3.4); seg(a, [a[0], t], 681); seg([a[0], t], [b[0], t + 4], 682); seg([b[0], t + 4], b, 683); ctx.stroke();
    if (m.running) dropAt(b[0], b[1] - 4 - ((now * 0.9) % 1) * 2, 3);
  },
  still(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.8, u, 0.14 * h + u, null, seed);
    const s = depthOf(x - 0.4, z) < depthOf(x + 0.4, z) ? 1 : -1;
    tank(x - 0.38 * s, z - 0.1, 0.44, 0.14 * h + u, 1.12 * h + u, c, seed + 3, l);
    tank(x + 0.46 * s, z + 0.1, 0.36, 0.14 * h + u, 0.7 * h + u, c, seed + 6, l);
    const a = P(x - 0.38 * s, 1.12 * h + u, z - 0.1), b = P(x + 0.46 * s, 0.7 * h + u, z + 0.1);
    pen(1.9); oval(a[0], a[1], M.tileW * 0.44, M.cubeH * 0.5, 676, Math.PI, Math.PI * 2);
    ctx.stroke();
    pen(3); seg([a[0], a[1] - M.cubeH * 0.5], [b[0], a[1] - M.cubeH * 0.3], 684); seg([b[0], a[1] - M.cubeH * 0.3], b, 685); ctx.stroke();
    if (m.running) dropAt(b[0], b[1] - 3 - ((now * 1.4) % 1) * 3, 3.4);
  },
  maker(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.94, 0.55, u, 0.14 * h + u, null, seed);
    const t = [[-0.46, 0.36, 1.1], [0.46, 0.33, 0.86]].sort((a, b) => depthOf(x + a[0], z) - depthOf(x + b[0], z));
    for (const [ox, r, top] of t) tank(x + ox, z, r, 0.14 * h + u, top * h + u, c, seed + 9, l);
    if (m.running) puffs(x - 0.46, 1.16 * h + u, z, now, 2, 4.5);
  },
  algae(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.94, 0.94, u, 0.14 * h + u, null, seed);
    const t = [[-0.44, -0.4, 1.3], [0.48, -0.3, 1.05], [0, 0.44, 0.86]].sort((a, b) => depthOf(a[0], a[1]) - depthOf(b[0], b[1]));
    for (const [ox, oz, top] of t) {
      tank(x + ox, z + oz, 0.36, 0.14 * h + u, top * h + u, c, seed + 9, l);
      const b = P(x + ox, 0.55 * top * h + u, z + oz);
      pen(1.8, TEXT_HUE.bio); for (const d of [-4, 0, 4]) seg([b[0] + d, b[1] + 13], [b[0] + d + Math.sin(now * 1.6 + d + ox) * 2, b[1] + 3], 686 + d); ctx.stroke();
    }
    if (m.running) puffs(x - 0.44, 1.36 * h + u, z - 0.4, now, 3, 5);
  },
  planter(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.9, 0.62, u, 0.34 * h + u, c, seed, l);
    plants(x, z, 0.34 * h + u, m.crop / 100 * m.buildAnim, [[-0.5, 0.05], [0, -0.12], [0.5, 0.12]], l < 0.3, now);
  },
  greenhouse(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.94, 0.94, u, 0.46 * h + u, c, seed, l);
    plants(x, z, 0.46 * h + u, m.crop / 100 * m.buildAnim, [[-0.45, -0.35], [0.4, -0.4], [-0.35, 0.42], [0.42, 0.38], [0, 0]], l < 0.3, now);
    const b = P(x, 0.46 * h + u, z);
    pen(1.9, 'rgba(43, 42, 51, 0.7)');
    oval(b[0], b[1], M.tileW * 0.9, M.cubeH * 1.12 * m.buildAnim, 670, Math.PI, Math.PI * 2);
    oval(b[0] - M.tileW * 0.12, b[1], M.tileW * 0.66, M.cubeH * 0.9 * m.buildAnim, 676, Math.PI * 1.15, Math.PI * 1.36);
    ctx.stroke();
  },
  wind(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.5, 0.5, u, 0.2 * h + u, null, seed);
    const a = P(x, 0.2 * h + u, z), b = P(x, 1.55 * h + u, z), r = M.cubeH * 0.95 * m.buildAnim;
    pen(6.5); seg(a, b, seed + 2); ctx.stroke(); pen(3.2, paper); seg(a, b, seed + 2); ctx.stroke();
    const turn = m.thumb ? 0.5 : now * (m.running ? 1.6 * windNow() : 0.1);
    for (let i = 0; i < 3; i++) {
      const t = turn + i * Math.PI * 2 / 3, ca = Math.cos(t), sa = Math.sin(t);
      const q = [[b[0], b[1]], [b[0] + ca * r * 0.4 - sa * 5, b[1] + sa * r * 0.4 + ca * 5], [b[0] + ca * r, b[1] + sa * r]];
      fillShape(q, c, 0.4 + 0.6 * l, seed + 4 + i);
      pen(1.8); seg(q[0], q[1], 1); seg(q[1], q[2], 2); seg(q[2], q[0], 3); ctx.stroke();
    }
    dot(b[0], b[1], 3.4, INK);
  },
  bank(m, x, z, h, u, c, l, now, seed) {
    const full = m.thumb ? 0.7 : state.pwr / powerCap();
    for (const oz of depthOf(x, z - 0.5) < depthOf(x, z + 0.5) ? [-0.48, 0.48] : [0.48, -0.48]) {
      box(x, z + oz, 0.92, 0.4, u, 0.95 * h + u, HUE.pwr, seed + oz * 4, full);
      for (const o of [-0.5, 0.5]) box(x + o, z + oz, 0.12, 0.12, 0.95 * h + u, 1.05 * h + u, HUE.grey, seed + 9, 1, 1.5);
    }
    const b = P(x, 0.55 * h + u, z + 0.5); boltAt(b[0], b[1] + 6, 1, 690);
  },
  suntower(m, x, z, h, u, c, l, now, seed) {
    for (const [ox, oz] of [[-0.72, -0.6], [0.72, -0.6]]) box(x + ox, z + oz, 0.2, 0.3, u, 0.34 * h + u, HUE.ice, seed + ox * 5, 1, 1.6);
    tank(x, z, 0.3, u, 1.5 * h + u, c, seed + 3, l);
    tank(x, z, 0.42, 1.5 * h + u, 1.78 * h + u, m.running || m.thumb ? HUE.star : HUE.grey, seed + 7, 1);
    for (const [ox, oz] of [[-0.72, 0.6], [0.72, 0.6]]) box(x + ox, z + oz, 0.2, 0.3, u, 0.34 * h + u, HUE.ice, seed + ox * 7, 1, 1.6);
    if (m.running) { const b = P(x, 1.7 * h + u, z); burst(b[0], b[1], M.tileW * 0.6, HUE.star, now * 0.3); }
  },
  steam(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.8, u, 0.3 * h + u, c, seed, l);
    tank(x - 0.35, z, 0.5, 0.3 * h + u, 0.85 * h + u, c, seed + 3, l);
    tank(x + 0.52, z, 0.22, 0.3 * h + u, 1.25 * h + u, null, seed + 5, 1);
    const b = P(x - 0.35, 0.5 * h + u, z); boltAt(b[0], b[1] + 6, 0.9, 690);
    if (m.running) puffs(x + 0.52, 1.35 * h + u, z, now, 3, 7);
  },
  dew(m, x, z, h, u, c, l, now, seed) {
    const a = [-0.85, 0.85].map((o) => [P(x + o, u, z), P(x + o, 1.05 * h + u, z)]);
    const q = [a[0][1], a[1][1], P(x + 0.85, 0.35 * h + u, z), P(x - 0.85, 0.35 * h + u, z)];
    wash(q, HUE.h2o, state.eclipse || m.thumb ? 0.55 : 0.25, seed);
    pen(1.1, 'rgba(43, 42, 51, 0.55)');
    for (let i = 1; i < 7; i++) seg([q[0][0] + (q[1][0] - q[0][0]) * i / 7, q[0][1] + (q[1][1] - q[0][1]) * i / 7], [q[3][0] + (q[2][0] - q[3][0]) * i / 7, q[3][1] + (q[2][1] - q[3][1]) * i / 7], seed + i);
    for (let i = 1; i < 4; i++) seg([q[0][0], q[0][1] + (q[3][1] - q[0][1]) * i / 4], [q[1][0], q[1][1] + (q[2][1] - q[1][1]) * i / 4], seed + 10 + i);
    ctx.stroke();
    pen(3.2); for (const [p0, p1] of a) seg(p0, p1, seed + 20); seg(a[0][1], a[1][1], seed + 22); ctx.stroke();
    box(x, z + 0.1, 0.7, 0.2, u, 0.16 * h + u, HUE.h2o, seed + 6, 1, 1.7);
    if (m.running) for (const o of [-0.4, 0.1, 0.5]) { const b = P(x + o, 0.35 * h, z); dropAt(b[0], b[1] + ((now * 0.8 + o) % 1) * 8, 2.6); }
  },
  tower(m, x, z, h, u, c, l, now, seed) {
    pen(3);
    for (const [ox, oz] of [[-0.42, -0.42], [0.42, -0.42], [-0.42, 0.42], [0.42, 0.42]]) seg(P(x + ox * 1.3, u, z + oz * 1.3), P(x + ox, 0.8 * h + u, z + oz), seed + ox * 4 + oz);
    ctx.stroke();
    tank(x, z, 0.6, 0.75 * h + u, 1.4 * h + u, HUE.h2o, seed + 3, m.thumb ? 0.7 : state.h2o / capOf('h2o'));
    const t = P(x, 1.4 * h + u, z), r = M.tileW * 0.6;
    fillShape([[t[0] - r, t[1]], [t[0], t[1] - M.cubeH * 0.42], [t[0] + r, t[1]], [t[0], t[1] + r * 0.3]], HUE.grey, 0.7, seed + 8);
    pen(2); seg([t[0] - r, t[1]], [t[0], t[1] - M.cubeH * 0.42], 1); seg([t[0], t[1] - M.cubeH * 0.42], [t[0] + r, t[1]], 2); ctx.stroke();
  },
  drill(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.9, u, 0.12 * h + u, HUE.ice, seed, 1);
    const top = P(x, 1.62 * h + u, z), bob = m.running ? Math.abs(Math.sin(now * 3)) * 5 : 0;
    pen(2.6); for (const [ox, oz] of [[-0.7, -0.6], [0.7, -0.6], [-0.7, 0.6], [0.7, 0.6]]) seg(P(x + ox, 0.12 * h + u, z + oz), top, seed + ox * 3 + oz);
    for (const k of [0.35, 0.65]) seg(P(x - 0.7 * (1 - k), 0.12 * h + u + 1.5 * h * k, z + 0.6 * (1 - k)), P(x + 0.7 * (1 - k), 0.12 * h + u + 1.5 * h * k, z + 0.6 * (1 - k)), seed + 9);
    ctx.stroke();
    const b = P(x, 0.12 * h + u, z);
    pen(6.5, INK); seg([b[0], b[1] - M.cubeH * 0.95 + bob], [b[0], b[1] - 4 + bob * 0.3], 3); ctx.stroke();
    const q = [[b[0] - 7, b[1] - M.cubeH * 0.95 + bob], [b[0] + 7, b[1] - M.cubeH * 0.95 + bob], [b[0] + 7, b[1] - M.cubeH * 0.6 + bob], [b[0] - 7, b[1] - M.cubeH * 0.6 + bob]];
    fillShape(q, c, 0.4 + 0.6 * l, 5); pen(1.8); for (let i = 0; i < 4; i++) seg(q[i], q[(i + 1) & 3], i); ctx.stroke();
    if (m.running) dropAt(b[0] + 15, b[1] - 3, 3.4);
  },
  airtank(m, x, z, h, u, c, l, now, seed) {
    const full = m.thumb ? 0.7 : state.o2 / capOf('o2');
    for (const [ox, oz] of [[-0.42, -0.2], [0.42, 0.2]].sort((a, b) => depthOf(a[0], a[1]) - depthOf(b[0], b[1]))) {
      tank(x + ox, z + oz, 0.4, u, 0.95 * h + u, HUE.o2, seed + ox * 5, full);
      const t = P(x + ox, 0.95 * h + u, z + oz);
      pen(2); oval(t[0], t[1], M.tileW * 0.4, M.cubeH * 0.3, 676, Math.PI, Math.PI * 2); seg([t[0], t[1] - M.cubeH * 0.3], [t[0], t[1] - M.cubeH * 0.42], 2); ctx.stroke();
    }
  },
  moss(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.3, u, 1.0 * h + u, HUE.bio, seed, 1);
    const side = faceTurn(0, 1)[0] + faceTurn(0, 1)[1] > 0 ? 1 : -1;
    pen(1.8, TEXT_HUE.bio);
    for (let i = 0; i < 9; i++) { const b = P(x - 0.75 + (i % 3) * 0.72, (0.25 + Math.floor(i / 3) * 0.3) * h + u, z + 0.31 * side); seg([b[0] - 4, b[1]], [b[0], b[1] - 5], i); seg([b[0], b[1] - 5], [b[0] + 4, b[1] + 1], i + 9); }
    ctx.stroke();
    puffs(x, 1.05 * h + u, z, now * 0.6, 1, 4);
  },
  pantry(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.8, 0.68, u, 0.72 * h + u, HUE.bio, seed, m.thumb ? 0.7 : state.bio / capOf('bio'));
    prism([[x - 0.95, z - 0.8], [x + 0.95, z - 0.8], [x + 0.95, z + 0.8], [x - 0.95, z + 0.8]], 0.72 * h + u, 0.9 * h + u, HUE.star, seed + 5, 1, 2);
    const b = P(x, 0.32 * h + u, z + 0.68), k = M.tileW / 34;
    dot(b[0] - 5 * k, b[1], 5 * k, HUE.bad); dot(b[0] + 5 * k, b[1] + 1, 5 * k, HUE.star); pen(1.5); oval(b[0] - 5 * k, b[1], 5 * k, 5 * k, 3); oval(b[0] + 5 * k, b[1] + 1, 5 * k, 5 * k, 8); ctx.stroke();
  },
  pond(m, x, z, h, u, c, l, now, seed) {
    const a = P(x, u, z), rx = M.tileW * 0.98, ry = M.tileH * 0.95, wet = l > 0.3;
    ctx.beginPath(); ctx.ellipse(a[0], a[1] - 4, rx, ry, 0, 0, Math.PI * 2); ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(wet ? HUE.h2o : HUE.grey, 0.4 + 0.4 * l); ctx.fill();
    pen(3.4); oval(a[0], a[1] - 4, rx, ry, seed); ctx.stroke();
    pen(1.4); oval(a[0] - rx * 0.3, a[1] - 6, rx * 0.3, ry * 0.24, 5); ctx.stroke();
    for (let i = 0; i < 2; i++) {
      const t = now * 0.8 + i * 3.1, fx = a[0] + Math.cos(t) * rx * 0.5, fy = a[1] - 4 + Math.sin(t) * ry * 0.45, d = Math.sin(t) > 0 ? -1 : 1;
      ctx.beginPath(); ctx.ellipse(fx, fy, 7, 3.6, 0, 0, Math.PI * 2); ctx.fillStyle = HUE.pwr; ctx.fill(); ctx.strokeStyle = INK; ctx.lineWidth = 1.4; ctx.stroke();
      pen(2.2, HUE.pwr); seg([fx - d * 7, fy], [fx - d * 11, fy - 3], 1); seg([fx - d * 7, fy], [fx - d * 11, fy + 3], 2); ctx.stroke();
    }
    plants(x, z, u, 0.4, [[0.78, 0.5]], !wet, now);
  },
  kitchen(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.9, 0.68, u, 0.74 * h + u, null, seed);
    prism([[x - 1, z - 0.8], [x + 1, z - 0.8], [x + 1, z + 0.8], [x - 1, z + 0.8]], 0.74 * h + u, 0.86 * h + u, HUE.bio, seed + 5, 1, 2);
    box(x + 0.5, z - 0.3, 0.16, 0.16, 0.86 * h + u, 1.18 * h + u, HUE.grey, seed + 7, 1, 1.8);
    const b = P(x - 0.1, 0.34 * h + u, z + 0.68), k = M.tileW / 34;
    ctx.beginPath(); ctx.arc(b[0], b[1], 8 * k, 0, Math.PI); ctx.closePath(); ctx.fillStyle = HUE.pwr; ctx.fill(); pen(1.8); oval(b[0], b[1], 8 * k, 8 * k, 4, 0, Math.PI); seg([b[0] - 11 * k, b[1]], [b[0] + 11 * k, b[1]], 5); ctx.stroke();
    if (m.running || m.thumb) puffs(x + 0.5, 1.25 * h + u, z - 0.3, now, 2, 5);
  },
  orchard(m, x, z, h, u, c, l, now, seed) {
    const ripe = m.crop / 100;
    for (const [ox, oz, s] of [[-0.5, -0.45, 1], [0.55, -0.35, 0.85], [0, 0.5, 0.95]].sort((a, b) => depthOf(a[0], a[1]) - depthOf(b[0], b[1]))) {
      const a = P(x + ox, u, z + oz), t = P(x + ox, 0.85 * h * s + u, z + oz), r = M.tileW * 0.5 * s * (0.4 + 0.6 * m.buildAnim);
      pen(5.5); seg(a, t, seed + ox * 3); ctx.stroke(); pen(2.4, '#b08a6a'); seg(a, t, seed + ox * 3); ctx.stroke();
      ctx.beginPath(); ctx.ellipse(t[0], t[1] - r * 0.4, r, r * 0.86, 0, 0, Math.PI * 2); ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(l < 0.3 ? '#a98b4a' : HUE.bio, 0.5 + 0.5 * l); ctx.fill();
      pen(2.1); oval(t[0], t[1] - r * 0.4, r, r * 0.86, seed + ox * 9); ctx.stroke();
      for (let i = 0; i < Math.round(ripe * 5); i++) { const fx = t[0] + nz(i * 5 + ox * 20 + 90) * r * 0.65, fy = t[1] - r * 0.4 + nz(i * 7 + 33) * r * 0.5; dot(fx, fy, 3.2, HUE.bad); }
    }
  },
  lab(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.9, 0.7, u, 0.62 * h + u, c, seed, l);
    const k = M.tileW / 34, b = P(x, 0.62 * h + u, z), full = m.thumb ? 0.6 : Math.min(1, state.idea / ideaCost());
    const q = [[b[0] - 4 * k, b[1] - 24 * k], [b[0] + 4 * k, b[1] - 24 * k], [b[0] + 4 * k, b[1] - 15 * k], [b[0] + 13 * k, b[1]], [b[0] - 13 * k, b[1]], [b[0] - 4 * k, b[1] - 15 * k]];
    fillShape(q, null);
    const y = 15 * k * full, w = 13 * k - 9 * k * full;
    if (full > 0.03) wash([[b[0] - w, b[1] - y], [b[0] + w, b[1] - y], [b[0] + 13 * k, b[1]], [b[0] - 13 * k, b[1]]], HUE.o2, 1, 3);
    pen(2); for (let i = 0; i < 6; i++) seg(q[i], q[(i + 1) % 6], seed + i); seg([q[0][0] - 2, q[0][1]], [q[1][0] + 2, q[1][1]], 9); ctx.stroke();
    if (m.running) puffs(x, 1.4 * h + u, z, now, 2, 3.5);
    if (!m.thumb && ideaReady()) bulbAt(b[0], b[1] - 44 * k - Math.abs(Math.sin(now * 3)) * 4, k * 1.25);
  },
  shop(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.7, u, 0.6 * h + u, c, seed, l);
    prism([[x - 1, z - 0.8], [x + 0.1, z - 0.8], [x + 0.1, z + 0.8], [x - 1, z + 0.8]], 0.6 * h + u, 0.8 * h + u, HUE.grey, seed + 5, 1, 2);
    const b = P(x + 0.55, 0.6 * h + u, z), k = M.tileW / 34 * 1.1, a = m.running ? now * 2 : 0.3;
    gearAt(b[0], b[1] - 9 * k, 9 * k, a);
  },
  mine(m, x, z, h, u, c, l, now, seed) {
    const e = P(x + 0.2, u, z);
    ctx.beginPath(); ctx.ellipse(e[0], e[1], M.tileW * 0.62, M.tileH * 0.6, 0, 0, Math.PI * 2); ctx.fillStyle = INK; ctx.fill();
    const t = P(x + 0.2, 1.3 * h + u, z);
    pen(4.4); for (const o of [-0.72, 0.72]) { seg(P(x + 0.2 + o, u, z - 0.4), t, seed + o); seg(P(x + 0.2 + o, u, z + 0.4), t, seed + 3 + o); } ctx.stroke();
    pen(2, HUE.work); for (const o of [-0.72, 0.72]) seg(P(x + 0.2 + o, u, z + 0.4), t, seed + 3 + o); ctx.stroke();
    const r = M.tileW * 0.24; dot(t[0], t[1], r, paper); ctx.beginPath(); ctx.arc(t[0], t[1], r, 0, Math.PI * 2); ctx.fillStyle = paint(c, 0.4 + 0.6 * l); ctx.fill();
    pen(2); oval(t[0], t[1], r, r, 6); const a = m.running ? now * 3 : 0; seg([t[0] - Math.cos(a) * r, t[1] - Math.sin(a) * r], [t[0] + Math.cos(a) * r, t[1] + Math.sin(a) * r], 2);
    const y = m.running ? Math.sin(now * 1.5) * 7 : 0; seg(t, [e[0], e[1] - 9 + y], 3); ctx.stroke();
    const n = m.thumb ? 3 : Math.min(4, Math.ceil(state.ore / 14));
    for (let i = 0; i < n; i++) box(x - 0.75 + (i % 2) * 0.3, z + 0.55 - (i >> 1) * 0.35, 0.16, 0.16, u, 0.2 + u, '#b08a6a', 40 + i, 1, 1.5);
  },
  dock(m, x, z, h, u, c, l, now, seed) {
    tank(x, z, 0.86, u, 0.2 * h + u, HUE.work, seed, 1);
    const b = P(x, 0.2 * h + u, z), k = M.tileW / 34;
    pen(3, INK); oval(b[0], b[1], 15 * k, 9 * k, 4); seg([b[0] - 5 * k, b[1] - 4 * k], [b[0] - 5 * k, b[1] + 4 * k], 1); seg([b[0] + 5 * k, b[1] - 4 * k], [b[0] + 5 * k, b[1] + 4 * k], 2); seg([b[0] - 5 * k, b[1]], [b[0] + 5 * k, b[1]], 3); ctx.stroke();
    const a = P(x + 0.7, 0.2 * h + u, z - 0.7), lamp = [a[0], a[1] - 22 * k]; pen(2.4); seg(a, lamp, 5); ctx.stroke(); dot(lamp[0], lamp[1], 4.4, Math.sin(now * 3) > 0 ? HUE.bad : paper); pen(1.6); oval(lamp[0], lamp[1], 4.4, 4.4, 6); ctx.stroke();
  },
  robots(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.9, 0.7, u, 0.72 * h + u, HUE.work, seed, 1);
    const b = P(x, 0.3 * h + u, z + 0.7), k = M.tileW / 34, out = m.running ? Math.sin(now * 1.1) * 3 : 0;
    const q = [[b[0] - 9 * k, b[1] - 9 * k], [b[0] + 9 * k, b[1] - 9 * k], [b[0] + 9 * k, b[1] + 8 * k], [b[0] - 9 * k, b[1] + 8 * k]];
    trace(q, 0, 0, 0); ctx.fillStyle = INK; ctx.fill();
    const y = b[1] + 5 * k + out; dot(b[0], y, 7 * k, paper); ctx.beginPath(); ctx.arc(b[0], y, 7 * k, 0, Math.PI * 2); ctx.fillStyle = paint(HUE.star, 1); ctx.fill(); pen(1.8); oval(b[0], y, 7 * k, 7 * k, 3); seg([b[0], y - 7 * k], [b[0], y - 12 * k], 4); ctx.stroke();
    dot(b[0] - 2.6 * k, y, 1.5 * k, INK); dot(b[0] + 2.6 * k, y, 1.5 * k, INK);
  },
  rod(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.5, 0.5, u, 0.22 * h + u, HUE.grey, seed, 1);
    const a = P(x, 0.22 * h + u, z), b = P(x, 1.75 * h + u, z);
    pen(4.6); seg(a, b, seed + 1); ctx.stroke(); pen(1.9, HUE.star); seg(a, b, seed + 1); ctx.stroke();
    for (const t of [0.35, 0.6]) { const y = a[1] + (b[1] - a[1]) * t; ctx.beginPath(); ctx.ellipse(a[0], y, 9, 4, 0, 0, Math.PI * 2); ctx.fillStyle = paper; ctx.fill(); pen(1.8); oval(a[0], y, 9, 4, 5); ctx.stroke(); }
    dot(b[0], b[1], 5, HUE.star); pen(1.8); oval(b[0], b[1], 5, 5, 7); ctx.stroke();
    if (m.thumb || (weatherIs('storm') && Math.sin(now * 5) > 0.4)) boltAt(b[0] + 13, b[1] - 6, 0.8, 9);
  },
  post(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.92, 0.6, u, 0.42 * h + u, '#b08a6a', seed, 1);
    const p = [[-0.85, -0.5], [0.85, -0.5], [-0.85, 0.5], [0.85, 0.5]]; pen(2.8); for (const [ox, oz] of p) seg(P(x + ox, 0.42 * h + u, z + oz), P(x + ox, 1.02 * h + u, z + oz), seed + ox); ctx.stroke();
    for (let i = 0; i < 4; i++) box(x - 0.75 + i * 0.5, z, 0.25, 0.78, 1.02 * h + u, 1.12 * h + u, i % 2 ? HUE.home : null, seed + i, 1, 1.7);
  },
  scope(m, x, z, h, u, c, l, now, seed) {
    tank(x, z, 0.8, u, 0.55 * h + u, null, seed, 1);
    const b = P(x, 0.55 * h + u, z), rx = M.tileW * 0.8, ry = M.cubeH * 0.8;
    ctx.beginPath(); ctx.ellipse(b[0], b[1], rx, ry, 0, Math.PI, Math.PI * 2); ctx.closePath(); ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(HUE.o2, 0.8); ctx.fill();
    pen(2.1); oval(b[0], b[1], rx, ry, 670, Math.PI, Math.PI * 2); ctx.stroke();
    const a = -0.9 + Math.sin(now * 0.2) * 0.3, x0 = b[0] + Math.cos(a) * rx * 0.4, y0 = b[1] + Math.sin(a) * ry * 0.6, x1 = b[0] + Math.cos(a) * rx * 1.35, y1 = b[1] + Math.sin(a) * ry * 1.7;
    pen(9.5); seg([x0, y0], [x1, y1], 2); ctx.stroke(); pen(5.5, HUE.star); seg([x0, y0], [x1, y1], 2); ctx.stroke();
  },
  bunks(m, x, z, h, u, c, l, now, seed) { house(x, z, h, u, HUE.home, seed); },
  lounge(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.94, 0.8, u, 0.1 * h + u, HUE.o2, seed, 1);
    box(x, z - 0.4, 0.75, 0.16, 0.1 * h + u, 0.62 * h + u, HUE.home, seed + 3, 1, 1.9);
    box(x, z, 0.75, 0.3, 0.1 * h + u, 0.32 * h + u, HUE.home, seed + 4, 1, 1.9);
    for (const o of [-0.72, 0.72]) box(x + o, z - 0.05, 0.1, 0.34, 0.1 * h + u, 0.44 * h + u, HUE.home, seed + 5 + o, 1, 1.7);
    if (m.running || m.thumb) { const b = P(x, 1.0 * h + u, z), t = Math.sin(now * 2) * 3; dot(b[0] - 5, b[1] + t, 3.6, INK); dot(b[0] + 6, b[1] - 2 + t, 3.6, INK); pen(2); seg([b[0] - 2, b[1] + t], [b[0] - 2, b[1] - 13 + t], 1); seg([b[0] + 9, b[1] - 2 + t], [b[0] + 9, b[1] - 15 + t], 2); seg([b[0] - 2, b[1] - 13 + t], [b[0] + 9, b[1] - 15 + t], 3); ctx.stroke(); }
  },
  clinic(m, x, z, h, u, c, l, now, seed) {
    box(x, z, 0.9, 0.72, u, 0.78 * h + u, null, seed);
    const b = P(x, 0.4 * h + u, z + 0.72), k = M.tileW / 34 * 1.1;
    pen(8 * k, HUE.bad); ctx.moveTo(b[0] - 7 * k, b[1]); ctx.lineTo(b[0] + 7 * k, b[1]); ctx.moveTo(b[0], b[1] - 7 * k); ctx.lineTo(b[0], b[1] + 7 * k); ctx.lineCap = 'butt'; ctx.stroke();
    box(x, z, 0.98, 0.8, 0.78 * h + u, 0.88 * h + u, HUE.home, seed + 5, 1, 2);
  },
  school(m, x, z, h, u, c, l, now, seed) {
    house(x, z, h, u, HUE.star, seed);
    const b = P(x, 1.28 * h + u, z); pen(2.4); seg(b, [b[0], b[1] - 12], 1); ctx.stroke(); dot(b[0], b[1] - 13, 5, HUE.star); pen(1.8); oval(b[0], b[1] - 13, 5, 5, 3); ctx.stroke();
  },
  beacon(m, x, z, h, u, c, l, now, seed) {
    const n = m.thumb ? BEACON_STAGES : m.stage;
    for (let i = 0; i < n; i++) tank(x, z, 0.85 - i * 0.16, i * 0.48 * h + u, (i + 1) * 0.48 * h + u, i % 2 ? null : HUE.home, seed + i * 3, 1);
    const t = P(x, n * 0.48 * h + u, z);
    if (n >= BEACON_STAGES) { dot(t[0], t[1] - 9, 8, m.thumb || lighting() && !state.lightLow || state.won ? HUE.star : paper); pen(2); oval(t[0], t[1] - 9, 8, 8, 4); ctx.stroke(); if (m.thumb || state.won || lighting() && !state.lightLow) burst(t[0], t[1] - 8, M.tileW * (state.won ? 1.1 : 0.75), HUE.star, now * 0.4); if (!m.thumb && lighting()) progressRing(t[0], t[1] - 9 - M.tileW * 1.6, HUE.star, state.light / LIGHT_SEC); }
    else { pen(2.4); for (const o of [-9, 0, 9]) seg([t[0] + o, t[1] + 3], [t[0] + o, t[1] - 9], o); ctx.stroke(); }
  },
};
function house(x, z, h, u, color, seed) {
  box(x, z, 0.85, 0.7, u, 0.68 * h + u, null, seed);
  // Gable roof: far slope, gable ends, near slope
  const y0 = 0.68 * h + u, y1 = 1.22 * h + u, near = depthOf(x, z + 0.8) > depthOf(x, z - 0.8) ? 1 : -1;
  const A = P(x - 0.95, y1, z), B = P(x + 0.95, y1, z);
  for (const s of [-near, near]) {
    const q = [A, B, P(x + 0.95, y0, z + 0.85 * s), P(x - 0.95, y0, z + 0.85 * s)];
    fillShape(q, color, s === near ? 1 : 0.6, seed + 3);
    pen(2.1); for (let i = 0; i < 4; i++) seg(q[i], q[(i + 1) & 3], seed + 5 + i); ctx.stroke();
  }
  for (const e of [-0.95, 0.95]) {
    if (depthOf(x + e, z) < depthOf(x, z)) continue;
    const q = [P(x + e, y1, z), P(x + e, y0, z - 0.85), P(x + e, y0, z + 0.85)];
    fillShape(q, null); pen(2.1); for (let i = 0; i < 3; i++) seg(q[i], q[(i + 1) % 3], seed + 11 + i); ctx.stroke();
  }
  const d = P(x, 0.22 * h + u, z + 0.7 * near), k = M.tileW / 34;
  if (near > 0) { const q = [[d[0] - 5 * k, d[1] - 6 * k], [d[0] + 5 * k, d[1] - 6 * k + 3], [d[0] + 5 * k, d[1] + 10 * k], [d[0] - 5 * k, d[1] + 7 * k]]; fillShape(q, color, 0.8, 2); pen(1.7); for (let i = 0; i < 4; i++) seg(q[i], q[(i + 1) & 3], i); ctx.stroke(); }
}
function gearAt(x, y, r, a) {
  pen(5); for (let i = 0; i < 6; i++) { const t = a + i * Math.PI / 3; ctx.moveTo(x + Math.cos(t) * r * 0.7, y + Math.sin(t) * r * 0.7); ctx.lineTo(x + Math.cos(t) * r * 1.25, y + Math.sin(t) * r * 1.25); } ctx.stroke();
  dot(x, y, r, paper); ctx.beginPath(); ctx.arc(x, y, r, 0, Math.PI * 2); ctx.fillStyle = paint(HUE.star, 1); ctx.fill();
  pen(2); oval(x, y, r, r, 5); oval(x, y, r * 0.35, r * 0.35, 9); ctx.stroke();
}
function bulbAt(x, y, k) {
  dot(x, y, 10 * k, paper); ctx.beginPath(); ctx.arc(x, y, 9.5 * k, 0, Math.PI * 2); ctx.fillStyle = paint(HUE.star, 1); ctx.fill();
  pen(2.1); oval(x, y, 9.5 * k, 9.5 * k, 3); seg([x - 4 * k, y + 11 * k], [x + 4 * k, y + 11 * k], 4); seg([x - 3 * k, y + 14.5 * k], [x + 3 * k, y + 14.5 * k], 5);
  for (let i = 0; i < 5; i++) { const a = -Math.PI + i / 4 * Math.PI; seg([x + Math.cos(a) * 13.5 * k, y + Math.sin(a) * 13.5 * k], [x + Math.cos(a) * 18 * k, y + Math.sin(a) * 18 * k], 10 + i + boil); }
  ctx.stroke();
}

function drawMachine(m, nowSec) {
  const t = typeOf(m), surge = m.telegraph > 0;
  const x = m.x + (m.shake > 0 ? Math.sin(nowSec * 60) * 0.08 * m.shake : surge ? Math.sin(nowSec * 42) * 0.05 : 0);
  const up = m.bump > 0 ? Math.sin(m.bump * Math.PI) * 0.14 : 0;
  const starved = !m.thumb && ((t.power && state.pwr <= 1.5) || (t.water && state.h2o <= 1));
  const seed = 600 + m.type.charCodeAt(0) * 3 + (surge ? boil * 5 : 0);

  tile(x + 0.18, m.z + 0.18, m.rx, m.rz, 0, '#77758a', 0.4, 5);
  if (selectedCrewId && !m.thumb && !m.buildLeft && (needsCrew(m) || m.kind === 'hab')) {
    pen(3, HUE[m.kind]);
    oval(projectX(m.x, m.z), projectY(m.x, 0, m.z), M.tileW * (m.rx + 0.42), M.tileH * (m.rx + 0.42), 700 + boil);
    ctx.stroke();
  }
  const post = () => {
    if (m.thumb || !needsCrew(m) || m.buildLeft || m.buildAnim <= 0.6) return;
    box(m.panel.px, m.panel.pz, 0.15, 0.13, 0, 0.62, workerOn(m) ? HUE[m.kind] : null, 720, 1, 1.8);
  };
  const behind = !m.thumb && depthOf(m.panel.px, m.panel.pz) < depthOf(m.x, m.z);
  if (behind) post();
  DRAW[m.type](m, x, m.z, m.buildAnim * TALL, up, starved ? HUE.grey : HUE[m.kind], m.buildLeft ? 0 : m.condition / 100, nowSec, seed);
  if (m.thumb) return;

  const top = P(m.x, MACHINE_TOP[m.type], m.z);
  if (workLeft(m)) {
    progressRing(top[0], top[1] - 14, HUE[m.kind], workDone(m));
    if (m.buildLeft) return;
  }
  if (!needsCrew(m)) return;
  if (m.buildAnim > 0.6) {
    const p = m.panel, busy = !!workerOn(m);
    pen(2, busy ? HUE[m.kind] : 'rgba(43, 42, 51, 0.45)');
    oval(projectX(p.wx, p.wz), projectY(p.wx, 0, p.wz), M.tileW * 0.34, M.tileH * 0.34, 710);
    ctx.stroke();
    if (!behind) post();
  }
  for (let i = 1; i < (m.tune || 1); i++) {
    const f = P(m.x + 0.95, 0, m.z + 0.95 - (i - 1) * 0.42), y = f[1] - M.cubeH * 0.62;
    pen(2); seg(f, [f[0], y], 760 + i); ctx.stroke();
    fillShape([[f[0], y], [f[0] + 11 * M.ink, y + 3.5 * M.ink], [f[0], y + 8 * M.ink]], HUE.star, 1, 5);
    pen(1.6); seg([f[0], y], [f[0] + 11 * M.ink, y + 3.5 * M.ink], 1); seg([f[0] + 11 * M.ink, y + 3.5 * M.ink], [f[0], y + 8 * M.ink], 2); ctx.stroke();
  }
  if (surge) burst(top[0], top[1] + M.cubeH * 0.75, M.tileW * 0.95, HUE.pwr, nowSec);
  else if (m.condition < 55) {
    const bad = m.condition < 25;
    bang(top[0] + Math.sin(nowSec * (bad ? 9 : 3)) * 1.5, top[1] - 5, bad ? HUE.bad : HUE.pwr, bad);
  }
}

// Small drawings for the menus, made with the same pen
const THUMBS = new Map();
// Tall things are drawn smaller so the picture holds all of them
const TALL_ART = { orchard: 0.84, steam: 0.86, reactor: 0.92, still: 0.95, school: 0.92, lounge: 0.92, maker: 0.95, beacon: 0.62, suntower: 0.72, rod: 0.72, wind: 0.86, drill: 0.8, tower: 0.82, algae: 0.92, scope: 0.9, mine: 0.9, lab: 0.86 };
function thumb(key, draw, k = 1) {
  if (THUMBS.has(key)) return THUMBS.get(key);
  const cv = document.createElement('canvas');
  cv.width = cv.height = 216;
  const keep = { ctx, paper, sel: selectedCrewId, mix: state.eclipseMix, night: state.eclipse, M: { ...M } };
  ctx = cv.getContext('2d');
  ctx.setTransform(3, 0, 0, 3, 0, 0);
  paper = '#fffdf6';
  selectedCrewId = null;
  state.eclipse = false;
  Object.assign(M, { tileW: 30 * k, tileH: 18 * k, cubeH: 18.6 * k, cx: 36, cy: 50 + (1 - k) * 20, cos: 1, sin: 0, crewS: 1.35, ink: 1 });
  draw();
  ctx = keep.ctx; paper = keep.paper; selectedCrewId = keep.sel;
  state.eclipse = keep.night;
  Object.assign(M, keep.M);
  THUMBS.set(key, cv.toDataURL());
  return THUMBS.get(key);
}
const machineThumb = (type) => thumb(type, () => drawMachine({ thumb: true, type, kind: TYPES[type].kind, x: MID, z: MID, rx: 0.94, rz: 0.94, condition: 100, crop: 100, stage: BEACON_STAGES, buildAnim: 1, bump: 0, shake: 0, telegraph: 0, running: true }, 0.6), TALL_ART[type]);
const crewThumb = (spec) => thumb('crew' + spec, () => drawCrew({ id: 'thumb', x: MID + 0.5, z: MID + 0.5, spec, alive: true, hp: 100, stamina: 100, xp: 0, sick: 0, state: 'idle', hop: 0, walkPhase: 0 }, 0, 0));
const cargoThumb = (id) => thumb('cargo' + id, () => {
  if (id === 'pwr') id = 'cells';
  if (id === 'bio') { box(MID, MID, 0.7, 0.55, 0, 0.6, HUE.star, 1); plants(MID, MID, 0.6, 0.8, [[-0.3, 0], [0.3, 0]], false, 0); return; }
  if (id === 'cat') { drawCat({ x: MID, z: MID, hop: 0, wait: 1 }, 0, 1.9); return; }
  if (id === 'cells') { DRAW.battery({ thumb: true }, MID, MID, TALL, 0, HUE.pwr, 1, 0, 1); return; }
  if (id === 'tools') { box(MID, MID, 0.9, 0.5, 0, 0.7, HUE.bad, 3); gearAt(36, 26, 8, 0.3); return; }
  if (id === 'seeds') { box(MID, MID, 0.9, 0.6, 0, 0.3, '#b08a6a', 3); plants(MID, MID, 0.3, 0.5, [[-0.6, 0], [0, 0], [0.6, 0]], false, 0); return; }
  if (id === 'treats') { tank(MID, MID, 0.85, 0, 0.7, HUE.home, 3, 0.8); dot(36, 24, 6, HUE.bad); pen(2); oval(36, 24, 6, 6, 3); ctx.stroke(); return; }
  if (id === 'books') { [HUE.h2o, HUE.home, HUE.bio].forEach((c, i) => box(MID + nz(i) * 0.15, MID, 0.85, 0.6, i * 0.34, i * 0.34 + 0.32, c, 3 + i)); return; }
  if (id === 'idea') { bulbAt(36, 34, 1.5); return; }
  if (id === 'ore') { for (const [ox, oz, y] of [[-0.4, -0.3, 0], [0.45, -0.2, 0], [0, 0.45, 0]]) box(MID + ox, MID + oz, 0.36, 0.36, y, y + 0.5, '#b08a6a', 860 + ox * 10); return; }
  if (id === 'boots') { for (const o of [-0.45, 0.45]) { box(MID + o, MID - 0.2, 0.26, 0.3, 0, 1.1, HUE.pwr, 3 + o * 4); box(MID + o, MID + 0.35, 0.26, 0.42, 0, 0.4, HUE.pwr, 4 + o * 4); } return; }
  const c = id === 'h2o' ? HUE.h2o : HUE.star;
  for (const [ox, oz, y] of [[-0.4, -0.3, 0], [0.45, -0.2, 0], [0, 0.45, 0], [0, 0, 0.75]]) box(MID + ox, MID + oz, 0.38, 0.38, y, y + 0.7, c, 860 + ox * 10);
});

// It brought everyone, and stays until the base can stand alone
function drawLander() {
  const { x, z } = SHIP_POS, y = landing() ? 0 : state.time * state.time * 2.2;
  pen(2.4); for (const [ox, oz] of [[-1, 0.5], [1, 0.5], [1, -0.5]]) seg(P(x + ox * 0.6, y + 0.5, z + oz), P(x + ox * 1.05, y, z + oz * 1.4), 970 + ox); ctx.stroke();
  box(x, z, 0.85, 0.62, y + 0.4, y + 1.3, HUE.crew, 975, 1, 2.3);
  box(x, z, 0.5, 0.4, y + 1.3, y + 1.8, null, 979, 1, 2);
  if (y) { const f = P(x, y + 0.3, z); pen(2.6, HUE.pwr); for (const o of [-12, 0, 12]) seg([f[0] + o, f[1] + 6], [f[0] + o, f[1] + 26], 983 + o + boil); ctx.stroke(); }
}

function drawShip(nowSec) {
  const s = state.ship, down = shipDown();
  const y = (1 - down) * 16;
  const { x, z } = SHIP_POS;
  const waiting = s.picks > 0 && down > 0.98;
  const color = s.kind === 'supply' ? HUE.star : s.kind === 'trader' ? HUE.bio : HUE.crew;
  if (s.kind !== 'crew') {
    box(x, z, 1.25, 0.72, y, y + 1.0, color, 930, 1, 2.3);
    for (const o of [-0.6, 0, 0.6]) box(x + o, z, 0.24, 0.5, y + 1.0, y + 1.34, HUE.grey, 940 + o * 5, 1, 1.8);
  } else {
    box(x, z, 1.1, 0.62, y, y + 0.8, color, 930, 1, 2.3);
    box(x + 0.1, z, 0.6, 0.45, y + 0.8, y + 1.25, null, 944, 1, 2);
    for (const o of [-0.5, 0.5]) { const p = P(x + o, y + 0.42, z + 0.62); dot(p[0], p[1], 3.4, paper); pen(1.6); oval(p[0], p[1], 3.4, 3.4, 950); ctx.stroke(); }
  }
  const f = P(x, y, z);
  if (down < 0.98) { pen(2.4, HUE.pwr);
  for (const o of [-14, 0, 14]) seg([f[0] + o, f[1] + 10], [f[0] + o, f[1] + 16 + Math.abs(Math.sin(nowSec * 13 + o)) * 14], 960 + o + boil);
  ctx.stroke(); }
  if (waiting) burst(f[0], f[1] - M.cubeH * 1.1, M.tileW * 1.5, color, nowSec * 0.4);
}

function drawCrew(c, nowSec, idx) {
  const px = projectX(c.x, c.z), py = projectY(c.x, 0, c.z), s = M.crewS;
  const color = HUE[c.spec];
  const lw = Math.max(1.8, 2.3 * s);

  if (!c.alive) {
    pen(lw, '#77758a');
    oval(px - 13 * s, py - 4 * s, 6 * s, 6 * s, 800);
    seg([px - 7 * s, py - 3 * s], [px + 13 * s, py - 1 * s], 801);
    seg([px - 15 * s, py - 6 * s], [px - 11 * s, py - 2 * s], 802);
    seg([px - 11 * s, py - 6 * s], [px - 15 * s, py - 2 * s], 803);
    ctx.stroke();
    return;
  }

  if ((c.targetId || c.look) && c.state === 'walking') {
    const t = getMachine(c.targetId), r = c.look && regionOf(c.look);
    if (r || (t && t.kind !== 'hab')) {
      const a = r ? P(r.x, 0, r.z) : P(t.panel.wx, 0, t.panel.wz), l = Math.hypot(a[0] - px, a[1] - py);
      ctx.globalAlpha = 0.6;
      for (let d = 14; d < l; d += 10) dot(px + (a[0] - px) * d / l, py + (a[1] - py) * d / l, 1.8, color);
      ctx.globalAlpha = 1;
    }
  }

  ctx.beginPath(); ctx.ellipse(px + 2, py + 1, 11 * s, 5 * s, 0, 0, Math.PI * 2);
  ctx.fillStyle = 'rgba(80, 78, 98, 0.2)'; ctx.fill();
  if (selectedCrewId === c.id) {
    pen(3, color);
    oval(px, py, 19 * s, 10 * s, 810 + boil, 0, Math.PI * 3.6);
    ctx.stroke();
  }

  const walk = c.state === 'walking', work = c.state === 'service' || c.state === 'overdrive';
  const hop = c.hop > 0 ? Math.sin(c.hop * Math.PI) * 9 * s : 0;
  const by = py - hop - (walk ? Math.abs(Math.sin(c.walkPhase)) * 4 * s : Math.sin(nowSec * 2.2 + idx * 1.9) * 0.9 * s);
  const step = walk ? Math.sin(c.walkPhase) * 5 * s : 0;
  const arm = work ? Math.sin(nowSec * 9) * 5 * s : walk ? step : 0;

  pen(lw);
  seg([px - 3 * s, by - 11 * s], [px - 4 * s - step, by], 820);
  seg([px + 3 * s, by - 11 * s], [px + 4 * s + step, by], 821);
  seg([px - 6 * s, by - 22 * s], [px - 11 * s, by - 13 * s - arm], 822);
  seg([px + 6 * s, by - 22 * s], [px + 11 * s, by - 13 * s + arm], 823);
  ctx.stroke();

  const w = 7.5 * s, top = by - 27 * s, bot = by - 9 * s;
  ctx.beginPath();
  ctx.moveTo(px - w, bot);
  ctx.quadraticCurveTo(px - w * 1.05, top, px, top);
  ctx.quadraticCurveTo(px + w * 1.05, top, px + w, bot);
  ctx.closePath();
  ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(color, 1); ctx.fill();
  ctx.strokeStyle = INK; ctx.lineWidth = lw; ctx.stroke();

  const hy = by - 33 * s, hr = 8.4 * s;
  dot(px, hy, hr, paper);
  pen(lw); oval(px, hy, hr, hr, 830 + idx * 3); ctx.stroke();
  const sleepy = c.state === 'rest' && c.stamina < 90;
  if (sleepy) {
    pen(lw * 0.7); seg([px - 5 * s, hy], [px - 2 * s, hy], 1); seg([px + 2 * s, hy], [px + 5 * s, hy], 2); ctx.stroke();
    const t = (nowSec * 0.5 + idx * 0.3) % 1, zx = px + 11 * s + t * 6, zy = hy - 8 * s - t * 12, zs = 3 + t * 2.5;
    ctx.globalAlpha = 1 - t;
    pen(1.9); ctx.moveTo(zx - zs, zy - zs); ctx.lineTo(zx + zs, zy - zs); ctx.lineTo(zx - zs, zy + zs); ctx.lineTo(zx + zs, zy + zs); ctx.stroke();
    ctx.globalAlpha = 1;
  } else {
    dot(px - 3 * s, hy - 0.5 * s, 1.4 * s, INK);
    dot(px + 3 * s, hy - 0.5 * s, 1.4 * s, INK);
    // The mouth is the mood
    const smile = c.sick > 0 ? -0.6 : state.mood >= 70 ? 1 : state.mood < 35 ? -1 : 0.1;
    pen(lw * 0.62);
    ctx.moveTo(px - 2.7 * s, hy + (3.6 - smile * 0.7) * s);
    ctx.quadraticCurveTo(px, hy + (3.6 + smile * 2.4) * s, px + 2.7 * s, hy + (3.6 - smile * 0.7) * s);
    ctx.stroke();
  }
  if (c.sick > 0) dot(px, hy + 1.6 * s, 1.9 * s, HUE.bad);
  // A stripe for every level
  for (let i = 0, n = levelOf(c); i < n; i++) { const y = by - (12.5 + i * 3.4) * s; pen(1.7 * s, paper); ctx.moveTo(px - 4.6 * s, y); ctx.lineTo(px + 4.6 * s, y); ctx.stroke(); }

  // Only what needs you: hurt first, then worn out
  if (c.hp < 60 || c.hurtCause) {
    bang(px + 14 * s, hy - 2 * s, HUE.bad, false);
  } else if (c.stamina < 30 && !sleepy && c.state !== 'rest') {
    const dx = px + 12 * s, dy = hy - 3 * s + Math.sin(nowSec * 4) * 1.5;
    ctx.beginPath(); ctx.moveTo(dx, dy - 6 * s);
    ctx.quadraticCurveTo(dx + 6 * s, dy + 3 * s, dx, dy + 4 * s);
    ctx.quadraticCurveTo(dx - 6 * s, dy + 3 * s, dx, dy - 6 * s);
    ctx.fillStyle = HUE.h2o; ctx.fill(); ctx.strokeStyle = INK; ctx.lineWidth = 1.4; ctx.stroke();
  }
  if ((c.state === 'service' || c.state === 'look') && c.taskDur > 0) {
    pen(3.4, color);
    oval(px, hy, hr + 5, hr + 5, 850, -Math.PI / 2, -Math.PI / 2 + Math.min(1, c.taskTime / c.taskDur) * Math.PI * 2 + 0.01);
    ctx.stroke();
  }
}

function drawParts() {
  const n = Math.min(6, Math.ceil(state.parts / 10));
  const { x, z } = PARTS_POS;
  const at = [[0, -0.28, 0], [-0.3, 0.18, 0], [0.32, 0.18, 0], [0, -0.28, 0.42], [-0.3, 0.18, 0.42], [0.32, 0.18, 0.42]];
  for (let i = 0; i < n; i++) box(x + at[i][0], z + at[i][1], 0.24, 0.24, at[i][2], at[i][2] + 0.4, HUE.star, 860 + i * 3, 1, 1.8);
}

function drawDrop(d, nowSec) {
  const g = P(d.x, 0, d.z), y = d.y * M.cubeH;
  ctx.beginPath(); ctx.ellipse(g[0], g[1], 9, 5, 0, 0, Math.PI * 2); ctx.fillStyle = 'rgba(80, 78, 98, 0.25)'; ctx.fill();
  if (d.y > 0) { pen(2.4, HUE.pwr); for (const o of [-5, 0, 5]) seg([g[0] + o + 8, g[1] - y - 22], [g[0] + o + 14, g[1] - y - 40], 3 + o + boil); ctx.stroke(); }
  else if (d.life < 4 && Math.sin(nowSec * 12) > 0.2) return;
  prism([[d.x - 0.42, d.z + 0.1], [d.x - 0.1, d.z - 0.4], [d.x + 0.4, d.z - 0.15], [d.x + 0.3, d.z + 0.36], [d.x - 0.15, d.z + 0.42]], d.y, d.y + 0.5, HUE.star, 1300, 1, 2);
  if (d.y <= 0) burst(g[0], g[1] - M.cubeH * 0.45, M.tileW * 0.55, HUE.star, nowSec * 0.4);
}
function drawCat(c, nowSec, k = 1) {
  const x = projectX(c.x, c.z), y = projectY(c.x, 0, c.z) - (c.hop > 0 ? Math.sin(c.hop * Math.PI) * 9 : 0), s = M.crewS * 0.8 * k, walk = !(c.wait > 0);
  ctx.beginPath(); ctx.ellipse(x + 1, y + 1, 11 * s, 4 * s, 0, 0, Math.PI * 2); ctx.fillStyle = 'rgba(80, 78, 98, 0.2)'; ctx.fill();
  const st = walk ? Math.sin(nowSec * 14) * 2.5 * s : 0;
  pen(2.2 * s); for (const o of [-6, -3, 4, 7]) seg([x + o * s, y - 6 * s], [x + o * s + (o % 2 ? st : -st), y], 1); 
  seg([x - 9 * s, y - 10 * s], [x - 15 * s, y - (17 + Math.sin(nowSec * 2) * 3) * s], 5); ctx.stroke();
  ctx.beginPath(); ctx.ellipse(x, y - 8 * s, 10 * s, 5.4 * s, 0, 0, Math.PI * 2); ctx.fillStyle = paper; ctx.fill(); ctx.fillStyle = paint(HUE.pwr, 0.9); ctx.fill(); pen(2 * s); oval(x, y - 8 * s, 10 * s, 5.4 * s, 5); ctx.stroke();
  const hx = x + 9 * s, hy = y - 13 * s;
  fillShape([[hx - 6 * s, hy - 2 * s], [hx - 5 * s, hy - 9 * s], [hx - 1 * s, hy - 5 * s], [hx + 2 * s, hy - 5 * s], [hx + 5 * s, hy - 9 * s], [hx + 6 * s, hy - 1 * s], [hx + 3 * s, hy + 5 * s], [hx - 3 * s, hy + 5 * s]], HUE.pwr, 0.9, 3);
  pen(1.9 * s); const q = [[-6, -2], [-5, -9], [-1, -5], [2, -5], [5, -9], [6, -1], [3, 5], [-3, 5]].map((p) => [hx + p[0] * s, hy + p[1] * s]); for (let i = 0; i < 8; i++) seg(q[i], q[(i + 1) & 7], i); ctx.stroke();
  dot(hx - 2.4 * s, hy - 0.5 * s, 1.2 * s, INK); dot(hx + 2.6 * s, hy - 0.5 * s, 1.2 * s, INK);
}

function drawBot(b, nowSec) {
  const y = b.y + Math.sin(nowSec * 4 + (b === state.bot2 ? 2 : 0)) * 0.1;
  ctx.beginPath(); ctx.ellipse(projectX(b.x, b.z), projectY(b.x, 0, b.z), 9, 4.5, 0, 0, Math.PI * 2);
  ctx.fillStyle = 'rgba(80, 78, 98, 0.2)'; ctx.fill();
  if (b.state === 'weld') {
    const t = getMachine(b.targetMachId) || ownLand(b.targetMachId);
    if (t) {
      const p = P(b.x, y + 0.2, b.z), q = P(t.x, 0.4 + t.buildAnim * 0.8, t.z);
      pen(2.6, HUE.star);
      ctx.moveTo(p[0], p[1]);
      for (let i = 1; i < 5; i++) ctx.lineTo(p[0] + (q[0] - p[0]) * i / 5 + nz(i + boil * 9) * 6, p[1] + (q[1] - p[1]) * i / 5 + nz(i * 3 + boil * 9) * 6);
      ctx.lineTo(q[0], q[1]); ctx.stroke();
    }
  }
  box(b.x, b.z, 0.32, 0.32, y, y + 0.55, HUE.star, 880, 1, 2);
  const e = P(b.x, y + 0.2, b.z);
  dot(e[0] - 4, e[1] + 4, 1.9, INK); dot(e[0] + 4, e[1] + 4, 1.9, INK);
  pen(1.8); seg(P(b.x, y + 0.55, b.z), P(b.x, y + 1.0, b.z), 890); ctx.stroke();
  const p = P(b.x, y + 1.0, b.z), r = 9 * Math.abs(Math.cos(nowSec * 14)) + 2;
  pen(2); seg([p[0] - r, p[1]], [p[0] + r, p[1]], 891); ctx.stroke();
}

// --- words on the field ---------------------------------------
// Every one of them is temporary. Lower prio places first and keeps its spot.
const LABELS = [];
const LABEL_WIDTHS = new Map();
const labelFont = () => `${phone ? 17 : 16}px "Marker Felt", "Chalkboard SE", "Comic Neue", "Comic Sans MS", cursive`;
function addLabel(prio, text, x, y, color, alpha) {
  let w = LABEL_WIDTHS.get(text);
  if (w === undefined) {
    if (LABEL_WIDTHS.size > 400) LABEL_WIDTHS.clear();
    lctx.font = labelFont();
    w = Math.ceil(lctx.measureText(text).width) + 8;
    LABEL_WIDTHS.set(text, w);
  }
  x = Math.max(w * 0.5 + 6, Math.min(vw - w * 0.5 - 6, x));
  LABELS.push({ prio, text, x, y: Math.max(84, y), w, h: 20, color, alpha });
}
function drawLabels() {
  LABELS.sort((a, b) => a.prio - b.prio);
  for (let i = 1; i < LABELS.length; i++) {
    const l = LABELS[i];
    for (let tries = 0; tries < 6; tries++) {
      let hit = null;
      for (let j = 0; j < i && !hit; j++) {
        const o = LABELS[j];
        if (Math.abs(o.x - l.x) < (o.w + l.w) * 0.5 && Math.abs(o.y - l.y) < l.h) hit = o;
      }
      if (!hit) break;
      l.y = hit.y - l.h - 0.5;
    }
  }
  lctx.clearRect(0, 0, vw, vh);
  lctx.font = labelFont();
  lctx.textAlign = 'center';
  lctx.textBaseline = 'middle';
  lctx.lineJoin = 'round';
  lctx.lineWidth = 6;
  lctx.strokeStyle = '#fffdf6';
  for (const l of LABELS) {
    lctx.globalAlpha = l.alpha;
    lctx.strokeText(l.text, l.x, l.y);
    lctx.fillStyle = l.color;
    lctx.fillText(l.text, l.x, l.y);
  }
  lctx.globalAlpha = 1;
}

// Trouble outside the picture: a mark at the edge, on the side where it is. Tap it to go there.
function farTrouble() {
  const out = [], x1 = vw - 24, y0 = 116, y1 = vh - 84;
  for (const m of state.machines) {
    if (!needsCrew(m) || m.buildLeft || !(m.telegraph > 0 || m.condition < 25)) continue;
    const [px, py] = P(m.x, 0.5, m.z);
    if (px > -10 && px < vw + 10 && py > 84 && py < vh + 10) continue;
    const x = Math.max(24, Math.min(x1, px)), y = Math.max(y0, Math.min(y1, py)), near = out.find((o) => Math.hypot(o.x - x, o.y - y) < 44);
    if (!near) out.push({ x, y, m, a: Math.atan2(py - y, px - x) });
    else if (m.telegraph > 0 && !(near.m.telegraph > 0)) near.m = m;
  }
  return out;
}
function drawFarTrouble() {
  for (const { x, y, m, a } of farTrouble()) {
    const c = m.telegraph > 0 ? HUE.pwr : HUE.bad, tip = (r, d) => [x + Math.cos(a + d) * r, y + Math.sin(a + d) * r];
    fillShape([tip(25, 0), tip(16, 0.55), tip(16, -0.55)], c, 1, 3);
    dot(x, y, 16, paper);
    pen(2.4); oval(x, y, 16, 16, 760 + boil); ctx.stroke();
    bang(x, y + 6, c, false);
  }
}

// The whole picture without words. The postcard uses it too.
function drawField(nowSec, em, card = false) {
  drawSky(nowSec, em);
  drawGround(nowSec, em);
  if (!card) for (const s of plots()) drawPad(s);
  drawWires(nowSec);

  RENDER_ITEMS.length = 0;
  const item = (x, z, draw) => RENDER_ITEMS.push({ d: depthOf(x, z), draw });
  state.machines.forEach((m) => item(m.x, m.z, () => drawMachine(m, nowSec)));
  state.crew.forEach((c, i) => item(c.x, c.z, () => drawCrew(c, nowSec, i)));
  if (state.parts > 0) item(PARTS_POS.x, PARTS_POS.z, drawParts);
  if (state.ship) item(SHIP_POS.x, SHIP_POS.z, () => drawShip(nowSec));
  if (landing() || state.time < 3) item(SHIP_POS.x, SHIP_POS.z, () => drawLander());
  for (const b of builders()) RENDER_ITEMS.push({ d: depthOf(b.x, b.z) + 0.35, draw: () => drawBot(b, nowSec) });
  for (const r of REGIONS) if (r.n && seen(r)) for (const c of r.wild) item(c.x, c.z, () => { ctx.globalAlpha = regionOpen(r) ? 1 : 0.45; landArt(r.land, c.x, c.z, 1000 + c.x * 7 + c.z * 3 | 0, nowSec); ctx.globalAlpha = 1; });
  for (const o of state.lands) if (o.buildLeft) item(o.x, o.z, () => { const p = P(o.x, 0.6, o.z); progressRing(p[0], p[1], HUE.star, workDone(o)); });
  for (const d of state.drops) item(d.x, d.z, () => drawDrop(d, nowSec));
  if (state.cat) item(state.cat.x, state.cat.z, () => drawCat(state.cat, nowSec));
  const ghost = sheet && sheet.kind === 'pad' && sheet.pick && slotOf(sheet.id);
  if (ghost) item(ghost.x, ghost.z, () => { ctx.globalAlpha = 0.55; drawMachine({ thumb: true, type: sheet.pick, kind: TYPES[sheet.pick].kind, x: ghost.x, z: ghost.z, rx: sheet.pick === 'hab' ? 1.42 : 0.94, rz: sheet.pick === 'hab' ? 0.92 : 0.94, condition: 100, crop: 60, stage: 1, buildAnim: 1, bump: 0, shake: 0, telegraph: 0, running: false }, nowSec); ctx.globalAlpha = 1; });
  RENDER_ITEMS.sort((a, b) => a.d - b.d);
  for (const r of RENDER_ITEMS) r.draw();
  if (ghost) drawLinks(sheet.id, sheet.pick, nowSec);
  const asked = sheet && sheet.kind === 'mach' ? sheet : ui.pops.map((p) => p.e).find((e) => e.kind === 'mach');
  const m = asked && getMachine(asked.id);
  if (m && !m.buildLeft) drawLinks(m.id, m.type, nowSec);

  drawWeather(nowSec);
  for (const pg of fx.pings) {
    const f = 1 - pg.life / pg.maxLife, r = 0.4 + f * 0.7;
    ctx.globalAlpha = 1 - f;
    pen(2.6, pg.color);
    oval(projectX(pg.x, pg.z), projectY(pg.x, 0, pg.z), M.tileW * r, M.tileH * r, 900);
    ctx.stroke();
  }
  ctx.globalAlpha = 1;
  for (const sp of fx.sparks) {
    const p = P(sp.x, sp.y, sp.z);
    pen(2.6, sp.color);
    ctx.moveTo(p[0], p[1]); ctx.lineTo(p[0] - sp.vx * 3, p[1] + sp.vy * 2.4);
    ctx.stroke();
  }
}

function renderScene(nowSec) {
  const turn = camTargetYaw - camYaw;
  if (turn) holdGround(vw * 0.5, vh * 0.5, () => { camYaw = Math.abs(turn) > 0.001 ? camYaw + turn * 0.14 : camTargetYaw; });
  stepCamera();
  camLift += (camLiftTarget - camLift) * 0.14;
  boil = Math.floor(nowSec * 3) % 7;

  const em = state.eclipseMix;
  paper = em < 0.01 ? '#fffdf6' : mixHex('#fffdf6', '#dcdfec', em);
  updateMetrics();
  anchorPaints();
  LABELS.length = 0;

  drawField(nowSec, em);
  if (!sheet) drawFarTrouble();

  for (const m of state.machines) {
    if (m.telegraph > 0) { const a = anchorOf({ kind: 'mach', id: m.id }); if (a[0] > 0 && a[0] < vw && a[1] > 60 && a[1] < vh) addLabel(0, 'Surge!', a[0], a[1] - 16, TEXT_HUE.pwr, 1); }
  }
  for (const p of ui.pops) {
    const a = anchorOf(p.e);
    if (a && a[0] > -20 && a[0] < vw + 20 && a[1] > 60 && a[1] < vh + 20) addLabel(1, p.text, a[0], a[1], p.color, Math.min(1, p.t / 0.35));
  }
  for (const fl of fx.floats) {
    const [x, y] = P(fl.x, 0, fl.z);
    if (x < 0 || x > vw || y < 80 || y > vh) continue;
    addLabel(2, fl.text, projectX(fl.x, fl.z), projectY(fl.x, fl.y + 0.6, fl.z), fl.color, Math.min(1, fl.life / fl.maxLife * 1.8));
  }
  drawLabels();
}

// The end of a game, as one picture: the base, and its story underneath
const CARD_W = 780, CARD_MAX = 14, CARD_FIELD = 660;
function postcard(title) {
  const cv = document.createElement('canvas'), keep = { ctx, vw, vh, camPanX, camPanY, camZoom, camYaw, camLift, phone, sheet, pops: ui.pops, fx, weather: state.weather };
  // Too much for one card: the small news goes first
  let lines = story();
  for (const small of ['joined', 'storm', 'strong', 'land']) while (lines.length > CARD_MAX && lines.some((l) => l.tale === small)) lines.splice(lines.findLastIndex((l) => l.tale === small), 1);
  lines = lines.slice(-CARD_MAX);
  const rows = Math.max(1, Math.ceil(lines.length / 2)), height = CARD_FIELD + 104 + rows * 48;
  cv.width = CARD_W; cv.height = height;
  ctx = cv.getContext('2d');
  vw = CARD_W; vh = CARD_FIELD; camYaw = camLift = 0; camZoom = 1; phone = false; sheet = null; ui.pops = []; fx = { pings: [], sparks: [], floats: [] }; state.weather = null;
  camYaw = bestTurn(70, 90);
  jumpTo(wholeLand(70, 90));
  updateMetrics(); anchorPaints();
  drawField(2, state.eclipseMix, true);
  LABELS.length = 0;
  ctx.fillStyle = '#fffdf6'; ctx.fillRect(0, CARD_FIELD, CARD_W, height - CARD_FIELD);
  pen(4); seg([0, CARD_FIELD], [CARD_W, CARD_FIELD], 5); ctx.stroke();
  const face = '"Marker Felt", "Chalkboard SE", "Comic Neue", "Comic Sans MS", cursive';
  ctx.fillStyle = INK; ctx.textBaseline = 'alphabetic';
  ctx.font = `48px ${face}`; ctx.fillText(title, 30, CARD_FIELD + 62);
  lines.forEach((l, i) => {
    const x = 30 + (i >= rows ? 376 : 0), y = CARD_FIELD + 122 + (i % rows) * 48;
    ctx.font = `33px ${face}`;
    ctx.fillStyle = TEXT_HUE.star; ctx.fillText(l.day, x, y);
    ctx.fillStyle = l.tale === 'died' ? TEXT_HUE.bad : INK; ctx.fillText(l.text, x + 48, y, 312);
  });
  ({ ctx, vw, vh, camPanX, camPanY, camZoom, camYaw, camLift, phone, sheet, fx } = keep);
  ui.pops = keep.pops; state.weather = keep.weather;
  updateMetrics(); anchorPaints();
  return { src: cv.toDataURL('image/png'), alt: `${title}. ${lines.map((l) => `Day ${l.day}: ${l.text}.`).join(' ')}` };
}
