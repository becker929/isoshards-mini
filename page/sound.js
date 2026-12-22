// Music and sounds, made in the page with Web Audio
// - "Paper Orbit" 96 BPM Fmaj9 groove (Rhodes, Marimba, Sub Bass, Soft Brush)
// - Harmonic tactile SFX (wood, glass, soft synth, zero harsh squares)

let audioCtx = null;
let sfxEnabled = true;
let masterGain = null, sfxBus = null, musicBus = null, musicFilter = null, revSend = null, noiseBuf = null;
let musicStep = 0, musicNextTime = 0, musicTimer = null;
const midiHz = (m) => 440 * Math.pow(2, (m - 69) / 12);

function initAudioGraph() {
  if (audioCtx) return;
  const AC = window.AudioContext || window.webkitAudioContext;
  if (!AC) return;
  audioCtx = new AC();

  const comp = audioCtx.createDynamicsCompressor();
  comp.threshold.value = -16;
  comp.knee.value = 18;
  comp.ratio.value = 3;
  comp.attack.value = 0.008;
  comp.release.value = 0.18;

  const masterLP = audioCtx.createBiquadFilter();
  masterLP.type = 'lowpass';
  masterLP.frequency.value = 9600;
  masterLP.Q.value = 0.5;

  masterGain = audioCtx.createGain();
  masterGain.gain.value = 0.85;
  masterGain.connect(masterLP);
  masterLP.connect(comp);
  comp.connect(audioCtx.destination);

  sfxBus = audioCtx.createGain();
  sfxBus.gain.value = 0.92;
  sfxBus.connect(masterGain);

  musicFilter = audioCtx.createBiquadFilter();
  musicFilter.type = 'lowpass';
  musicFilter.frequency.value = 2600;
  musicFilter.Q.value = 0.6;
  musicBus = audioCtx.createGain();
  musicBus.gain.value = 0.72;
  musicBus.connect(musicFilter);
  musicFilter.connect(masterGain);

  // Warm stereo cross-delay space send (zero heavy convolver CPU)
  revSend = audioCtx.createGain();
  revSend.gain.value = 0.24;
  const dL = audioCtx.createDelay(0.5), dR = audioCtx.createDelay(0.5);
  dL.delayTime.value = 0.19; dR.delayTime.value = 0.27;
  const fbL = audioCtx.createGain(), fbR = audioCtx.createGain();
  fbL.gain.value = 0.34; fbR.gain.value = 0.32;
  const damp = audioCtx.createBiquadFilter();
  damp.type = 'lowpass'; damp.frequency.value = 2100;
  const merger = audioCtx.createChannelMerger(2);
  revSend.connect(damp);
  damp.connect(dL); damp.connect(dR);
  dL.connect(fbL); fbL.connect(dR);
  dR.connect(fbR); fbR.connect(dL);
  dL.connect(merger, 0, 0); dR.connect(merger, 0, 1);
  merger.connect(masterGain);

  // Cached 0.4s soft white noise buffer for brushed percussion & gentle sparks
  const nLen = Math.floor(audioCtx.sampleRate * 0.4);
  noiseBuf = audioCtx.createBuffer(1, nLen, audioCtx.sampleRate);
  const ch = noiseBuf.getChannelData(0);
  for (let i = 0; i < nLen; i++) ch[i] = Math.random() * 2 - 1;
}

function setAudioEnabled(on) {
  sfxEnabled = on;
  if (!audioCtx) return;
  const now = audioCtx.currentTime;
  if (masterGain) masterGain.gain.setTargetAtTime(on ? 0.85 : 0.0001, now, 0.04);
  if (on) {
    if (audioCtx.state === 'suspended') audioCtx.resume();
    startMusicLoop();
  } else {
    if (musicTimer) { clearInterval(musicTimer); musicTimer = null; }
  }
}

function unlockAudio() {
  if (!sfxEnabled) return;
  initAudioGraph();
  if (!audioCtx) return;
  if (audioCtx.state === 'suspended') audioCtx.resume();
  if (location.hash !== '#film') startMusicLoop();
}

document.addEventListener('visibilitychange', () => {
  if (!audioCtx) return;
  if (document.hidden) audioCtx.suspend(); else if (sfxEnabled) audioCtx.resume();
});

// Warm band-limited voices (Rhodes, Marimba, Round Bass, Soft Brush)
function playMarimba(freq, dur, gain, t0, dest = sfxBus, rev = 0.25, endFreq = 0) {
  const g = audioCtx.createGain();
  g.gain.setValueAtTime(0.0001, t0);
  g.gain.linearRampToValueAtTime(gain, t0 + 0.005);
  g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
  g.connect(dest);
  if (rev > 0 && revSend) {
    const rg = audioCtx.createGain(); rg.gain.value = rev;
    g.connect(rg); rg.connect(revSend);
  }
  const o1 = audioCtx.createOscillator();
  o1.type = 'sine';
  o1.frequency.setValueAtTime(freq, t0);
  if (endFreq > 0) o1.frequency.exponentialRampToValueAtTime(endFreq, t0 + dur * 0.72);
  o1.connect(g);
  o1.start(t0); o1.stop(t0 + dur + 0.03);

  // Woody 4th-harmonic mallet click (decays quickly so it feels organic, never harsh)
  const o2 = audioCtx.createOscillator(), g2 = audioCtx.createGain();
  o2.type = 'sine';
  o2.frequency.setValueAtTime(freq * 4, t0);
  g2.gain.setValueAtTime(0.0001, t0);
  g2.gain.linearRampToValueAtTime(gain * 0.14, t0 + 0.003);
  g2.gain.exponentialRampToValueAtTime(0.0001, t0 + Math.min(0.045, dur * 0.45));
  o2.connect(g2); g2.connect(dest);
  o2.start(t0); o2.stop(t0 + 0.06);
}

function playRhodes(freq, dur, gain, t0, dest = musicBus) {
  const g = audioCtx.createGain();
  g.gain.setValueAtTime(0.0001, t0);
  g.gain.linearRampToValueAtTime(gain, t0 + 0.018);
  g.gain.exponentialRampToValueAtTime(gain * 0.42, t0 + dur * 0.55);
  g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
  g.connect(dest);
  if (revSend) {
    const rg = audioCtx.createGain(); rg.gain.value = 0.35;
    g.connect(rg); rg.connect(revSend);
  }
  const o1 = audioCtx.createOscillator();
  o1.type = 'sine'; o1.frequency.setValueAtTime(freq, t0);
  const o2 = audioCtx.createOscillator(), g2 = audioCtx.createGain();
  o2.type = 'sine'; o2.frequency.setValueAtTime(freq * 2, t0);
  g2.gain.setValueAtTime(0.20, t0);
  g2.gain.exponentialRampToValueAtTime(0.02, t0 + dur * 0.6);
  const o3 = audioCtx.createOscillator(), g3 = audioCtx.createGain();
  o3.type = 'sine'; o3.frequency.setValueAtTime(freq * 3, t0);
  g3.gain.setValueAtTime(0.08, t0);
  g3.gain.exponentialRampToValueAtTime(0.001, t0 + 0.14);
  o1.connect(g); o2.connect(g2); g2.connect(g); o3.connect(g3); g3.connect(g);
  o1.start(t0); o2.start(t0); o3.start(t0);
  o1.stop(t0 + dur + 0.04); o2.stop(t0 + dur + 0.04); o3.stop(t0 + 0.18);
}

function playBass(freq, dur, gain, t0) {
  const g = audioCtx.createGain();
  g.gain.setValueAtTime(0.0001, t0);
  g.gain.linearRampToValueAtTime(gain, t0 + 0.012);
  g.gain.exponentialRampToValueAtTime(gain * 0.5, t0 + dur * 0.65);
  g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
  g.connect(musicBus);
  const o1 = audioCtx.createOscillator();
  o1.type = 'sine'; o1.frequency.setValueAtTime(freq, t0);
  const o2 = audioCtx.createOscillator(), g2 = audioCtx.createGain();
  o2.type = 'triangle'; o2.frequency.setValueAtTime(freq, t0);
  g2.gain.value = 0.24;
  o1.connect(g); o2.connect(g2); g2.connect(g);
  o1.start(t0); o2.start(t0);
  o1.stop(t0 + dur + 0.03); o2.stop(t0 + dur + 0.03);
}

function playNoise(freq, q, dur, gain, t0, dest = musicBus) {
  if (!noiseBuf) return;
  const src = audioCtx.createBufferSource();
  src.buffer = noiseBuf;
  const flt = audioCtx.createBiquadFilter();
  flt.type = 'bandpass'; flt.frequency.setValueAtTime(freq, t0); flt.Q.value = q;
  const g = audioCtx.createGain();
  g.gain.setValueAtTime(0.0001, t0);
  g.gain.linearRampToValueAtTime(gain, t0 + 0.004);
  g.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
  src.connect(flt); flt.connect(g); g.connect(dest);
  src.start(t0); src.stop(t0 + dur + 0.02);
}

// "Paper Orbit" — 96 BPM, 16-bar (256 16th-note) cozy lofi Rhodes & Marimba groove in F Major
const STEP_SEC = 60 / 96 / 4; // 0.15625s per 16th
const CHORDS = [
  [53, 57, 60, 64, 67], // Bar 1: Fmaj9
  [55, 59, 62, 64, 69], // Bar 2: G6/9 (Lydian lift)
  [52, 55, 59, 62],     // Bar 3: Em7
  [50, 53, 57, 60, 64], // Bar 4: Dm9
  [46, 53, 57, 62],     // Bar 5: Bbmaj7
  [45, 52, 55, 60],     // Bar 6: Am7
  [43, 53, 57, 58, 62], // Bar 7: Gm9
  [48, 55, 58, 62, 69], // Bar 8: C13sus4
];
const BASS_ROOTS = [41, 43, 40, 38, 34, 33, 31, 36];
// Sparse, playful marimba melody: [stepIn8Bars (0..127), midi, durSteps]
const MELODY_A = [
  [0, 72, 3], [6, 74, 2], [10, 76, 4],
  [16, 79, 4], [22, 76, 2], [26, 74, 4],
  [32, 71, 3], [38, 72, 2], [42, 74, 4],
  [48, 72, 4], [54, 69, 2], [58, 67, 4],
  [64, 69, 3], [70, 72, 2], [74, 74, 4],
  [80, 76, 3], [86, 72, 2], [90, 69, 4],
  [96, 70, 3], [102, 72, 2], [106, 74, 4],
  [112, 72, 6], [122, 69, 4],
];
const MELODY_B = [
  [0, 77, 3], [6, 76, 2], [10, 72, 4],
  [16, 74, 3], [20, 76, 2], [24, 79, 4], [30, 81, 2],
  [32, 79, 4], [38, 76, 2], [42, 74, 4],
  [48, 76, 3], [54, 72, 3], [60, 69, 3],
  [64, 74, 4], [70, 72, 2], [74, 69, 4],
  [80, 72, 3], [86, 76, 3], [92, 74, 3],
  [96, 74, 3], [100, 72, 2], [104, 70, 4], [110, 69, 2],
  [112, 67, 4], [118, 69, 3], [122, 72, 5],
];

function scheduleMusicStep(step, t) {
  const bar = (step >> 4) & 7;
  const pos = step & 15;
  const secB = (step >> 7) & 1;
  const swing = (pos & 1) ? STEP_SEC * 0.12 : 0;
  const t0 = t + swing;

  // Warm strummed Rhodes on beat 1 (and gentle syncopated push on beat 3.5 in B)
  if (pos === 0 || (secB && pos === 10)) {
    const chord = CHORDS[bar];
    const amp = pos === 0 ? 0.068 : 0.042;
    const dur = pos === 0 ? STEP_SEC * (secB ? 9.5 : 15.2) : STEP_SEC * 5.8;
    for (let i = 0; i < chord.length; i++) playRhodes(midiHz(chord[i]), dur, amp, t0 + i * 0.016);
  }

  // Buoyant round bass groove
  const root = BASS_ROOTS[bar];
  if (pos === 0) playBass(midiHz(root), STEP_SEC * 5.5, 0.145, t0);
  else if (pos === 6) playBass(midiHz(root + 7), STEP_SEC * 3.2, 0.105, t0);
  else if (pos === 10) playBass(midiHz(root + 12), STEP_SEC * 3.8, 0.095, t0);
  else if (pos === 14 && (bar === 3 || bar === 7)) playBass(midiHz(root + 7), STEP_SEC * 1.8, 0.085, t0);

  // Soft brushed lofi percussion
  if (pos === 0 || pos === 10) {
    const k = audioCtx.createOscillator(), kg = audioCtx.createGain();
    k.type = 'sine';
    k.frequency.setValueAtTime(104, t0);
    k.frequency.exponentialRampToValueAtTime(46, t0 + 0.085);
    kg.gain.setValueAtTime(0.0001, t0);
    kg.gain.linearRampToValueAtTime(pos === 0 ? 0.16 : 0.10, t0 + 0.004);
    kg.gain.exponentialRampToValueAtTime(0.0001, t0 + 0.13);
    k.connect(kg); kg.connect(musicBus);
    k.start(t0); k.stop(t0 + 0.15);
  }
  if (pos === 4 || pos === 12) {
    playNoise(1350, 1.4, 0.042, 0.048, t0, musicBus);
    playMarimba(390, 0.035, 0.045, t0, musicBus, 0.05, 250);
  }
  if ((pos & 1) === 0) {
    playNoise(4600, 2.2, 0.028, (pos & 3) === 2 ? 0.024 : 0.013, t0, musicBus);
  }

  // Rosewood marimba melody
  const mel = secB ? MELODY_B : MELODY_A;
  const in8 = step & 127;
  for (let i = 0; i < mel.length; i++) {
    if (mel[i][0] === in8) {
      playMarimba(midiHz(mel[i][1]), STEP_SEC * mel[i][2] * 1.15, 0.115, t0, musicBus, 0.36);
      break;
    }
  }
}

function startMusicLoop() {
  if (musicTimer || !audioCtx || !sfxEnabled || location.hash === '#film') return;
  musicNextTime = Math.max(musicNextTime, audioCtx.currentTime + 0.08);
  musicTimer = setInterval(() => {
    if (!sfxEnabled || !audioCtx || audioCtx.state !== 'running') return;
    while (musicNextTime < audioCtx.currentTime + 0.18) {
      scheduleMusicStep(musicStep, musicNextTime);
      musicNextTime += STEP_SEC;
      musicStep = (musicStep + 1) & 255;
    }
  }, 65);
}

function updateAudio() {
  if (!audioCtx || !musicFilter || !musicBus || audioCtx.state !== 'running') return;
  const now = audioCtx.currentTime;
  const em = state ? state.eclipseMix : 0;
  const paused = sheet && sheet.kind === 'menu';
  musicFilter.frequency.setTargetAtTime(2600 - em * 1450, now, 0.18);
  musicBus.gain.setTargetAtTime(paused ? 0.28 : 0.72 - em * 0.10, now, 0.12);
}

function sfxReady() { return sfxEnabled && audioCtx && audioCtx.state === 'running'; }

const SFX = {
  tap() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playMarimba(523.25, 0.065, 0.16, t, sfxBus, 0.15, 587.33);
    playMarimba(783.99, 0.055, 0.08, t + 0.018, sfxBus, 0.12);
  },
  dispatch() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playMarimba(349.23, 0.11, 0.16, t, sfxBus, 0.22, 440.0);
    playMarimba(523.25, 0.15, 0.17, t + 0.065, sfxBus, 0.28);
  },
  weld() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playNoise(3400, 2.0, 0.032, 0.045, t, sfxBus);
    playMarimba(880.0, 0.055, 0.075, t + 0.012, sfxBus, 0.20);
  },
  repair() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playMarimba(440.0, 0.14, 0.17, t, sfxBus, 0.30);
    playMarimba(698.46, 0.32, 0.19, t + 0.075, sfxBus, 0.42);
    playRhodes(1046.5, 0.36, 0.06, t + 0.09, sfxBus);
  },
  defuse() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    [392.0, 523.25, 659.25].forEach((f, i) => playMarimba(f, 0.24, 0.17, t + i * 0.055, sfxBus, 0.35));
  },
  build() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    [349.23, 440.0, 523.25, 659.25, 783.99].forEach((f, i) => {
      playMarimba(f, 0.28 + i * 0.04, 0.15, t + i * 0.055, sfxBus, 0.40);
    });
  },
  crate() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playMarimba(174.61, 0.10, 0.15, t, sfxBus, 0.10, 130.81);
    [349.23, 440.0, 523.25, 698.46].forEach((f, i) => playMarimba(f, 0.26, 0.16, t + 0.02 + i * 0.065, sfxBus, 0.38));
  },
  full() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playMarimba(196.0, 0.09, 0.18, t, sfxBus, 0.08, 146.83);
    playMarimba(146.83, 0.11, 0.16, t + 0.065, sfxBus, 0.08, 116.54);
  },
  warn() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playRhodes(659.25, 0.22, 0.14, t, sfxBus);
    playRhodes(587.33, 0.28, 0.14, t + 0.14, sfxBus);
  },
  fault() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    playMarimba(220.0, 0.13, 0.18, t, sfxBus, 0.15, 146.83);
    playMarimba(146.83, 0.22, 0.20, t + 0.09, sfxBus, 0.18, 98.0);
    playNoise(900, 1.1, 0.12, 0.08, t + 0.02, sfxBus);
  },
  eclipse() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    [440.0, 349.23, 293.66, 261.63].forEach((f, i) => playRhodes(f, 0.48, 0.11, t + i * 0.11, sfxBus));
  },
  dawn() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    [261.63, 349.23, 392.0, 440.0, 523.25].forEach((f, i) => playMarimba(f, 0.38, 0.14, t + i * 0.075, sfxBus, 0.42));
  },
  death() {
    if (!sfxReady()) return;
    const t = audioCtx.currentTime;
    [220.0, 174.61, 146.83].forEach((f, i) => playRhodes(f, 0.55, 0.13, t + i * 0.18, sfxBus));
  },
};
