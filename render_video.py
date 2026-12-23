#!/usr/bin/env python3
"""Film Isoshards Mini: a vertical gameplay video of the real index.html.

Headless Chrome plays the game one frame at a time (index.html#film), a small
autoplayer taps it like a person would, and ffmpeg encodes the frames. There is
no second drawing engine, so the video always looks like the game.
Needs Python's stdlib, Google Chrome and ffmpeg. Writes a 30 fps H.264 + AAC MP4.
"""
import argparse
import array
import base64
import json
import math
import os
import random
import shutil
import subprocess
import sys
import tempfile
import time
import wave

BASE_DIR = os.path.dirname(os.path.abspath(__file__))
OUT_MP4 = os.path.join(BASE_DIR, "gameplay.mp4")
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"

VIEW_W, VIEW_H, SCALE = 360, 640, 2  # phone-sized page, filmed at 720x1280
W, H = VIEW_W * SCALE, VIEW_H * SCALE
FPS = 30
DURATION_SEC = 88  # Real-time length of output film (seconds)

# ============================================================
# 0. PYTHON STDLIB 44.1 kHz STEREO AUDIO ENGINE:
#    - "Paper Orbit" 96 BPM Fmaj9 cozy lofi Rhodes, Marimba, Bass & Brush
#    - 13 harmonic tactile SFX (marimba, Rhodes, soft band-passed noise)
# ============================================================
SAMPLE_RATE = 44100
_LUT_SIZE = 4096
_LUT_MASK = _LUT_SIZE - 1
_SINE_LUT = [math.sin(2.0 * math.pi * i / _LUT_SIZE) for i in range(_LUT_SIZE)]


def _midi_to_hz(midi):
    return 440.0 * (2.0 ** ((midi - 69.0) / 12.0))


def _pan_gains(pan):
    ang = (max(-1.0, min(1.0, pan)) + 1.0) * (math.pi * 0.25)
    return math.cos(ang), math.sin(ang)


def _add_marimba(buf_l, buf_r, t0, freq, dur, amp, pan=0.0, end_freq=0.0):
    sr = SAMPLE_RATE
    i0 = int(t0 * sr)
    n = max(1, int(dur * sr))
    n_max = len(buf_l)
    if i0 >= n_max:
        return
    i1 = min(n_max, i0 + n)
    n_run = i1 - i0
    gl, gr = _pan_gains(pan)
    gl *= amp
    gr *= amp
    lut = _SINE_LUT
    mask = _LUT_MASK
    scale = _LUT_SIZE / float(sr)
    inc = freq * scale
    if end_freq > 0.0 and end_freq != freq:
        glide_n = max(1, int(n * 0.72))
        ratio = (end_freq / freq) ** (1.0 / glide_n)
    else:
        glide_n = 0
        ratio = 1.0
    atk = max(1, int(0.005 * sr))
    inv_atk = 1.0 / atk
    dec = 0.0015 ** (1.0 / max(1, n - atk))
    # Woody 4th-harmonic mallet transient (~38ms decay)
    dec4 = 0.001 ** (1.0 / max(1, min(int(0.042 * sr), int(n * 0.45))))
    env = 1.0
    env4 = 0.14
    ph = 0.0
    ph4 = 0.0
    for k in range(n_run):
        if k < atk:
            e = k * inv_atk
        else:
            e = env
            env *= dec
        s = lut[int(ph) & mask] * e
        if env4 > 0.0005:
            s += lut[int(ph4) & mask] * env4 * (e if k < atk else 1.0)
            env4 *= dec4
            ph4 += inc * 4.0
        idx = i0 + k
        buf_l[idx] += s * gl
        buf_r[idx] += s * gr
        ph += inc
        if k < glide_n:
            inc *= ratio


def _add_rhodes(buf_l, buf_r, t0, freq, dur, amp, pan=0.0):
    sr = SAMPLE_RATE
    i0 = int(t0 * sr)
    n = max(1, int(dur * sr))
    n_max = len(buf_l)
    if i0 >= n_max:
        return
    i1 = min(n_max, i0 + n)
    n_run = i1 - i0
    gl, gr = _pan_gains(pan)
    gl *= amp
    gr *= amp
    lut = _SINE_LUT
    mask = _LUT_MASK
    scale = _LUT_SIZE / float(sr)
    inc1 = freq * scale
    inc2 = inc1 * 2.0
    inc3 = inc1 * 3.0
    atk = max(1, int(0.018 * sr))
    inv_atk = 1.0 / atk
    dec1 = 0.004 ** (1.0 / max(1, n - atk))
    dec2 = 0.05 ** (1.0 / max(1, int(n * 0.6)))
    dec3 = 0.004 ** (1.0 / max(1, int(0.14 * sr)))
    e1 = 1.0
    e2 = 0.20
    e3 = 0.08
    ph1 = ph2 = ph3 = 0.0
    for k in range(n_run):
        if k < atk:
            a = k * inv_atk
            s = (lut[int(ph1) & mask] + lut[int(ph2) & mask] * e2 + lut[int(ph3) & mask] * e3) * a
        else:
            s = lut[int(ph1) & mask] + lut[int(ph2) & mask] * e2
            if e3 > 0.0004:
                s += lut[int(ph3) & mask] * e3
                e3 *= dec3
            s *= e1
            e1 *= dec1
            e2 *= dec2
        idx = i0 + k
        buf_l[idx] += s * gl
        buf_r[idx] += s * gr
        ph1 += inc1
        ph2 += inc2
        ph3 += inc3


def _add_bass(buf_l, buf_r, t0, freq, dur, amp):
    sr = SAMPLE_RATE
    i0 = int(t0 * sr)
    n = max(1, int(dur * sr))
    n_max = len(buf_l)
    if i0 >= n_max:
        return
    i1 = min(n_max, i0 + n)
    n_run = i1 - i0
    g = amp * 0.7071
    lut = _SINE_LUT
    mask = _LUT_MASK
    scale = _LUT_SIZE / float(sr)
    inc1 = freq * scale
    inc2 = inc1 * 2.0
    inc3 = inc1 * 3.0
    atk = max(1, int(0.012 * sr))
    inv_atk = 1.0 / atk
    dec = 0.006 ** (1.0 / max(1, n - atk))
    env = 1.0
    ph1 = ph2 = ph3 = 0.0
    for k in range(n_run):
        if k < atk:
            e = k * inv_atk
        else:
            e = env
            env *= dec
        s = (lut[int(ph1) & mask] + 0.18 * lut[int(ph2) & mask] + 0.05 * lut[int(ph3) & mask]) * e * g
        idx = i0 + k
        buf_l[idx] += s
        buf_r[idx] += s
        ph1 += inc1
        ph2 += inc2
        ph3 += inc3


def _add_kick(buf_l, buf_r, t0, amp):
    sr = SAMPLE_RATE
    i0 = int(t0 * sr)
    n = max(1, int(0.135 * sr))
    n_max = len(buf_l)
    if i0 >= n_max:
        return
    i1 = min(n_max, i0 + n)
    n_run = i1 - i0
    g = amp * 0.7071
    lut = _SINE_LUT
    mask = _LUT_MASK
    scale = _LUT_SIZE / float(sr)
    inc = 104.0 * scale
    sweep_n = max(1, int(0.085 * sr))
    ratio = (46.0 / 104.0) ** (1.0 / sweep_n)
    atk = max(1, int(0.004 * sr))
    inv_atk = 1.0 / atk
    dec = 0.002 ** (1.0 / max(1, n - atk))
    env = 1.0
    ph = 0.0
    for k in range(n_run):
        if k < atk:
            e = k * inv_atk
        else:
            e = env
            env *= dec
        s = lut[int(ph) & mask] * e * g
        idx = i0 + k
        buf_l[idx] += s
        buf_r[idx] += s
        ph += inc
        if k < sweep_n:
            inc *= ratio


def _add_noise_burst(buf_l, buf_r, t0, freq, q, dur, amp, pan=0.0, seed=1337):
    sr = float(SAMPLE_RATE)
    i0 = int(t0 * sr)
    n = max(1, int(dur * sr))
    n_max = len(buf_l)
    if i0 >= n_max:
        return
    i1 = min(n_max, i0 + n)
    n_run = i1 - i0
    gl, gr = _pan_gains(pan)
    gl *= amp
    gr *= amp
    # RBJ constant-skirt bandpass biquad
    w0 = 2.0 * math.pi * min(freq, sr * 0.42) / sr
    alpha = math.sin(w0) / (2.0 * max(0.3, q))
    a0 = 1.0 + alpha
    b0 = alpha / a0
    b2 = -alpha / a0
    a1 = (-2.0 * math.cos(w0)) / a0
    a2 = (1.0 - alpha) / a0
    atk = max(1, int(0.004 * sr))
    inv_atk = 1.0 / atk
    dec = 0.002 ** (1.0 / max(1, n - atk))
    env = 1.0
    x1 = x2 = y1 = y2 = 0.0
    rng = seed & 0x7FFFFFFF
    for k in range(n_run):
        rng = (rng * 1103515245 + 12345) & 0x7FFFFFFF
        x0 = (rng / 1073741824.0) - 1.0
        y0 = b0 * x0 + b2 * x2 - a1 * y1 - a2 * y2
        x2, x1 = x1, x0
        y2, y1 = y1, y0
        if k < atk:
            e = k * inv_atk
        else:
            e = env
            env *= dec
        s = y0 * e
        idx = i0 + k
        buf_l[idx] += s * gl
        buf_r[idx] += s * gr


def _apply_stereo_reverb(dry_l, dry_r, wet=0.28):
    """Warm stereo Schroeder reverb with slightly offset L/R comb delays."""
    n = len(dry_l)
    sr = SAMPLE_RATE
    out_l = [0.0] * n
    out_r = [0.0] * n
    dry_g = 1.0 - wet * 0.35
    for dry, out, delays in (
        (dry_l, out_l, (int(0.0297 * sr), int(0.0371 * sr), int(0.0437 * sr), int(0.0051 * sr))),
        (dry_r, out_r, (int(0.0311 * sr), int(0.0389 * sr), int(0.0453 * sr), int(0.0057 * sr))),
    ):
        d1, d2, d3, da = delays
        c1, c2, c3, ap = [0.0] * d1, [0.0] * d2, [0.0] * d3, [0.0] * da
        p1 = p2 = p3 = pa = 0
        f1 = f2 = f3 = 0.0
        for i in range(n):
            x = dry[i]
            y1 = c1[p1]
            f1 = 0.66 * y1 + 0.34 * f1
            c1[p1] = x + f1 * 0.74
            p1 += 1
            if p1 == d1:
                p1 = 0

            y2 = c2[p2]
            f2 = 0.66 * y2 + 0.34 * f2
            c2[p2] = x + f2 * 0.72
            p2 += 1
            if p2 == d2:
                p2 = 0

            y3 = c3[p3]
            f3 = 0.66 * y3 + 0.34 * f3
            c3[p3] = x + f3 * 0.70
            p3 += 1
            if p3 == d3:
                p3 = 0

            csum = (y1 + y2 + y3) * 0.34
            ab = ap[pa]
            aout = -0.5 * csum + ab
            ap[pa] = csum + 0.5 * aout
            pa += 1
            if pa == da:
                pa = 0

            out[i] = x * dry_g + aout * wet
    return out_l, out_r


def _render_sfx_clip(dur_s, render_fn):
    n = int(dur_s * SAMPLE_RATE)
    bl = [0.0] * n
    br = [0.0] * n
    render_fn(bl, br)
    return bl, br


def build_tactile_sfx_bank():
    def _tap(bl, br):
        _add_marimba(bl, br, 0.000, 523.25, 0.070, 0.22, -0.08, 587.33)
        _add_marimba(bl, br, 0.018, 783.99, 0.060, 0.11, 0.08)

    def _dispatch(bl, br):
        _add_marimba(bl, br, 0.000, 349.23, 0.115, 0.22, -0.10, 440.0)
        _add_marimba(bl, br, 0.065, 523.25, 0.160, 0.23, 0.10)

    def _weld(bl, br):
        _add_noise_burst(bl, br, 0.000, 3400.0, 2.0, 0.035, 0.06, 0.12, seed=401)
        _add_marimba(bl, br, 0.012, 880.0, 0.060, 0.10, -0.10)

    def _repair(bl, br):
        _add_marimba(bl, br, 0.000, 440.0, 0.150, 0.23, -0.12)
        _add_marimba(bl, br, 0.075, 698.46, 0.330, 0.25, 0.12)
        _add_rhodes(bl, br, 0.090, 1046.5, 0.360, 0.08, 0.0)

    def _defuse(bl, br):
        for i, f in enumerate((392.0, 523.25, 659.25)):
            _add_marimba(bl, br, i * 0.055, f, 0.25, 0.22, (i - 1) * 0.15)

    def _build(bl, br):
        for i, f in enumerate((349.23, 440.0, 523.25, 659.25, 783.99)):
            _add_marimba(bl, br, i * 0.055, f, 0.28 + i * 0.04, 0.20, (i - 2) * 0.12)

    def _crate(bl, br):
        _add_marimba(bl, br, 0.000, 174.61, 0.105, 0.20, 0.0, 130.81)
        for i, f in enumerate((349.23, 440.0, 523.25, 698.46)):
            _add_marimba(bl, br, 0.02 + i * 0.065, f, 0.27, 0.21, (i - 1.5) * 0.12)

    def _full(bl, br):
        _add_marimba(bl, br, 0.000, 196.0, 0.095, 0.23, 0.0, 146.83)
        _add_marimba(bl, br, 0.065, 146.83, 0.115, 0.20, 0.0, 116.54)

    def _warn(bl, br):
        _add_rhodes(bl, br, 0.000, 659.25, 0.23, 0.18, -0.15)
        _add_rhodes(bl, br, 0.140, 587.33, 0.29, 0.18, 0.15)

    def _fault(bl, br):
        _add_marimba(bl, br, 0.000, 220.0, 0.135, 0.24, -0.10, 146.83)
        _add_marimba(bl, br, 0.090, 146.83, 0.225, 0.26, 0.10, 98.0)
        _add_noise_burst(bl, br, 0.020, 900.0, 1.1, 0.13, 0.11, 0.0, seed=909)

    def _eclipse(bl, br):
        for i, f in enumerate((440.0, 349.23, 293.66, 261.63)):
            _add_rhodes(bl, br, i * 0.11, f, 0.50, 0.15, (i - 1.5) * 0.14)

    def _dawn(bl, br):
        for i, f in enumerate((261.63, 349.23, 392.0, 440.0, 523.25)):
            _add_marimba(bl, br, i * 0.075, f, 0.40, 0.19, (i - 2) * 0.12)

    def _death(bl, br):
        for i, f in enumerate((220.0, 174.61, 146.83)):
            _add_rhodes(bl, br, i * 0.18, f, 0.56, 0.18, (i - 1) * 0.10)

    return {
        "tap": _render_sfx_clip(0.14, _tap),
        "dispatch": _render_sfx_clip(0.28, _dispatch),
        "weld": _render_sfx_clip(0.12, _weld),
        "repair": _render_sfx_clip(0.50, _repair),
        "defuse": _render_sfx_clip(0.42, _defuse),
        "build": _render_sfx_clip(0.72, _build),
        "crate": _render_sfx_clip(0.56, _crate),
        "full": _render_sfx_clip(0.24, _full),
        "warn": _render_sfx_clip(0.48, _warn),
        "fault": _render_sfx_clip(0.38, _fault),
        "eclipse": _render_sfx_clip(0.92, _eclipse),
        "dawn": _render_sfx_clip(0.78, _dawn),
        "death": _render_sfx_clip(0.98, _death),
    }


def build_paper_orbit_track(duration_sec):
    """'Paper Orbit' — 96 BPM, 16-bar (40.0s) Fmaj9 cozy lofi groove in stereo."""
    step_sec = 60.0 / 96.0 / 4.0  # 0.15625s per 16th -> 256 steps = 40.0s
    loop_steps = 256
    loop_samples = int(round(loop_steps * step_sec * SAMPLE_RATE))
    tail_samples = int(1.6 * SAMPLE_RATE)
    buf_n = loop_samples + tail_samples

    chords = [
        (53, 57, 60, 64, 67),  # Bar 1: Fmaj9
        (55, 59, 62, 64, 69),  # Bar 2: G6/9 (Lydian lift)
        (52, 55, 59, 62),      # Bar 3: Em7
        (50, 53, 57, 60, 64),  # Bar 4: Dm9
        (46, 53, 57, 62),      # Bar 5: Bbmaj7
        (45, 52, 55, 60),      # Bar 6: Am7
        (43, 53, 57, 58, 62),  # Bar 7: Gm9
        (48, 55, 58, 62, 69),  # Bar 8: C13sus4
    ]
    bass_roots = (41, 43, 40, 38, 34, 33, 31, 36)
    melody_a = {
        0: (72, 3), 6: (74, 2), 10: (76, 4),
        16: (79, 4), 22: (76, 2), 26: (74, 4),
        32: (71, 3), 38: (72, 2), 42: (74, 4),
        48: (72, 4), 54: (69, 2), 58: (67, 4),
        64: (69, 3), 70: (72, 2), 74: (74, 4),
        80: (76, 3), 86: (72, 2), 90: (69, 4),
        96: (70, 3), 102: (72, 2), 106: (74, 4),
        112: (72, 6), 122: (69, 4),
    }
    melody_b = {
        0: (77, 3), 6: (76, 2), 10: (72, 4),
        16: (74, 3), 20: (76, 2), 24: (79, 4), 30: (81, 2),
        32: (79, 4), 38: (76, 2), 42: (74, 4),
        48: (76, 3), 54: (72, 3), 60: (69, 3),
        64: (74, 4), 70: (72, 2), 74: (69, 4),
        80: (72, 3), 86: (76, 3), 92: (74, 3),
        96: (74, 3), 100: (72, 2), 104: (70, 4), 110: (69, 2),
        112: (67, 4), 118: (69, 3), 122: (72, 5),
    }

    # Separate wet-routed melodic bus and tighter rhythm/bass bus
    mel_l = [0.0] * buf_n
    mel_r = [0.0] * buf_n
    rhy_l = [0.0] * buf_n
    rhy_r = [0.0] * buf_n

    for step in range(loop_steps):
        bar = (step >> 4) & 7
        pos = step & 15
        sec_b = (step >> 7) & 1
        swing = step_sec * 0.12 if (pos & 1) else 0.0
        t0 = step * step_sec + swing

        if pos == 0 or (sec_b and pos == 10):
            chord = chords[bar]
            amp = 0.072 if pos == 0 else 0.046
            dur = step_sec * (9.5 if sec_b else 15.2) if pos == 0 else step_sec * 5.8
            for i, m in enumerate(chord):
                pan = -0.35 + (0.70 * i / max(1, len(chord) - 1))
                _add_rhodes(mel_l, mel_r, t0 + i * 0.016, _midi_to_hz(m), dur, amp, pan)

        root = bass_roots[bar]
        if pos == 0:
            _add_bass(rhy_l, rhy_r, t0, _midi_to_hz(root), step_sec * 5.5, 0.185)
        elif pos == 6:
            _add_bass(rhy_l, rhy_r, t0, _midi_to_hz(root + 7), step_sec * 3.2, 0.135)
        elif pos == 10:
            _add_bass(rhy_l, rhy_r, t0, _midi_to_hz(root + 12), step_sec * 3.8, 0.120)
        elif pos == 14 and bar in (3, 7):
            _add_bass(rhy_l, rhy_r, t0, _midi_to_hz(root + 7), step_sec * 1.8, 0.110)

        if pos in (0, 10):
            _add_kick(rhy_l, rhy_r, t0, 0.21 if pos == 0 else 0.13)
        if pos in (4, 12):
            _add_noise_burst(rhy_l, rhy_r, t0, 1350.0, 1.4, 0.044, 0.068, 0.14, seed=100 + step)
            _add_marimba(rhy_l, rhy_r, t0, 390.0, 0.036, 0.055, -0.14, 250.0)
        if (pos & 1) == 0:
            _add_noise_burst(rhy_l, rhy_r, t0, 4600.0, 2.2, 0.028, 0.032 if (pos & 3) == 2 else 0.018, -0.22 if (pos & 3) == 2 else 0.20, seed=500 + step)

        in8 = step & 127
        note = (melody_b if sec_b else melody_a).get(in8)
        if note is not None:
            midi, dur_steps = note
            pan = 0.22 if (in8 & 8) else -0.18
            _add_marimba(mel_l, mel_r, t0, _midi_to_hz(midi), step_sec * dur_steps * 1.15, 0.145, pan)

    wet_l, wet_r = _apply_stereo_reverb(mel_l, mel_r, wet=0.30)
    # Combine rhythm + wet melodies and wrap tail seamlessly onto start of 40s loop
    loop_l = [wet_l[i] + rhy_l[i] for i in range(loop_samples)]
    loop_r = [wet_r[i] + rhy_r[i] for i in range(loop_samples)]
    for i in range(tail_samples):
        loop_l[i] += wet_l[loop_samples + i] + rhy_l[loop_samples + i]
        loop_r[i] += wet_r[loop_samples + i] + rhy_r[loop_samples + i]

    n_total = int(duration_sec * SAMPLE_RATE)
    track_l = [loop_l[i % loop_samples] for i in range(n_total)]
    track_r = [loop_r[i % loop_samples] for i in range(n_total)]
    fade_n = int(1.5 * SAMPLE_RATE)
    for i in range(max(0, n_total - fade_n), n_total):
        g = (n_total - i) / float(fade_n)
        track_l[i] *= g
        track_r[i] *= g
    return track_l, track_r


def write_audio_wav(wav_path, duration_sec, events):
    bank = build_tactile_sfx_bank()
    mix_l, mix_r = build_paper_orbit_track(duration_sec)
    n_samples = len(mix_l)
    for t_sec, name in events:
        clip = bank.get(name)
        if not clip:
            continue
        cl, cr = clip
        start = int(t_sec * SAMPLE_RATE)
        end = min(n_samples, start + len(cl))
        for i in range(max(0, start), end):
            k = i - start
            mix_l[i] += cl[k]
            mix_r[i] += cr[k]
    # Interleaved 16-bit stereo PCM with warm soft-clipping headroom
    pcm = array.array("h", [0] * (n_samples * 2))
    tanh = math.tanh
    for i in range(n_samples):
        vl = int(tanh(mix_l[i] * 2.35) * 30000.0)
        vr = int(tanh(mix_r[i] * 2.35) * 30000.0)
        pcm[i * 2] = -32767 if vl < -32767 else (32767 if vl > 32767 else vl)
        pcm[i * 2 + 1] = -32767 if vr < -32767 else (32767 if vr > 32767 else vr)
    with wave.open(wav_path, "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SAMPLE_RATE)
        wf.writeframes(pcm.tobytes())


# ============================================================
# 1. HEADLESS CHROME OVER A PIPE (DevTools protocol, no sockets)
# ============================================================
class Chrome:
    def __init__(self, profile):
        to_r, self.to_w = os.pipe()
        self.from_r, from_w = os.pipe()
        args = [CHROME, "--headless=new", "--remote-debugging-pipe", f"--user-data-dir={profile}",
                "--no-first-run", "--mute-audio", "--hide-scrollbars", "about:blank"]
        # Chrome reads commands on fd 3 and answers on fd 4
        self.proc = subprocess.Popen(
            ["/bin/bash", "-c", f'exec "$@" 3<&{to_r} 4>&{from_w}', "chrome"] + args,
            pass_fds=(to_r, from_w), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        os.close(to_r)
        os.close(from_w)
        self.buf = b""
        self.next_id = 0
        self.session = None
        target = self.call("Target.createTarget", url="about:blank")["targetId"]
        self.session = self.call("Target.attachToTarget", targetId=target, flatten=True)["sessionId"]

    def call(self, method, **params):
        self.next_id += 1
        msg = {"id": self.next_id, "method": method, "params": params}
        if self.session:
            msg["sessionId"] = self.session
        data = json.dumps(msg).encode() + b"\0"
        while data:
            data = data[os.write(self.to_w, data):]
        while True:
            while b"\0" not in self.buf:
                chunk = os.read(self.from_r, 1 << 20)
                if not chunk:
                    raise RuntimeError("Chrome closed")
                self.buf += chunk
            raw, self.buf = self.buf.split(b"\0", 1)
            reply = json.loads(raw)
            if reply.get("id") != self.next_id:
                continue
            if "error" in reply:
                raise RuntimeError(f"{method}: {reply['error']['message']}")
            return reply["result"]

    def js(self, code):
        out = self.call("Runtime.evaluate", expression=code, returnByValue=True)
        if "exceptionDetails" in out:
            raise RuntimeError(out["exceptionDetails"].get("exception", {}).get("description", "page error"))
        return out["result"].get("value")

    def close(self):
        self.proc.terminate()
        self.proc.wait()


# ============================================================
# 2. AUTOPLAYER: taps the field like a person, and shows each tap
# ============================================================
SEED_JS = """
(() => { let a = %d; Math.random = () => {
  a = (a + 0x6D2B79F5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; })();
"""

PLAYER_JS = r"""
(() => {
  const G = GAME, S = () => G.state;
  const film = { clock: 0, sfx: [], nextMove: 0, queue: [], beat: 0, card: null, tourAt: 0, gesture: null };
  window.FILM_PLAYER = film;
  for (const k of Object.keys(G.SFX)) {
    const f = G.SFX[k];
    G.SFX[k] = (...a) => { film.sfx.push([film.clock, k]); f(...a); };
  }
  // --- fingers: a fingertip while touching, a ring for every tap, a trail for every drag
  const field = document.getElementById('scene');
  const marks = [];
  const css = 'position:fixed;left:0;top:0;border-radius:50%;pointer-events:none;z-index:20;box-sizing:border-box;';
  function mark(x, y, size, style, life, draw) {
    const el = document.createElement('div');
    el.style.cssText = css + `width:${size}px;height:${size}px;margin:${-size / 2}px;` + style;
    document.body.appendChild(el);
    const m = { el, x, y, t: 0, life, draw };
    marks.push(m);
    place(m);
    return m;
  }
  function place(m) {
    const u = Math.min(1, m.t / m.life), d = m.draw(u);
    m.el.style.transform = `translate(${m.x}px,${m.y}px) scale(${d[0]})`;
    m.el.style.opacity = d[1];
  }
  const TIP = 'background:rgba(255,253,246,.6);border:3px solid #2b2a33;box-shadow:0 0 0 3px #fffdf6;';
  function show(x, y) {
    mark(x, y, 38, TIP, 0.42, (u) => [u < 0.25 ? 1.15 - u : 0.9, u < 0.5 ? 1 : 2 - u * 2]);
    mark(x, y, 38, 'border:3px solid #2b2a33;', 0.55, (u) => [1 + (1 - (1 - u) * (1 - u)) * 1.1, 1 - u]);
  }
  // A double tap has to read as two: down, clearly up, down again, and the second one rings twice in yellow
  function showFirst(x, y) {
    mark(x, y, 38, TIP, 0.12, () => [1, 1]);
    mark(x, y, 38, 'border:3px solid #2b2a33;', 0.7, (u) => [1 + u * 0.9, 1 - u]);
  }
  function showSecond(x, y) {
    mark(x, y, 38, TIP.replace('rgba(255,253,246,.6)', '#f5c022'), 0.6, (u) => [u < 0.2 ? 1.25 - u : 1.05, u < 0.6 ? 1 : (1 - u) * 2.5]);
    for (const [size, life] of [[42, 0.7], [62, 0.95]]) mark(x, y, size, 'border:4px solid #f5c022;box-shadow:0 0 0 2px #2b2a33,inset 0 0 0 2px #2b2a33;', life, (u) => [1 + (1 - (1 - u) * (1 - u)) * 0.9, 1 - u * u]);
  }

  // A real one- or two-finger gesture, sent through the game's own pointer handlers
  const ease = (u) => u * u * (3 - 2 * u);
  function gesture(secs, path, done) { film.gesture = { t: 0, secs, path, done, tips: null, last: 0 }; }
  function send(type, pts) {
    pts.forEach((p, i) => field.dispatchEvent(new PointerEvent(type, { pointerId: i + 1, clientX: p[0], clientY: p[1], bubbles: true })));
  }
  function moveGesture(dt) {
    const g = film.gesture;
    const pts = g.path(ease(Math.min(1, g.t / g.secs)));
    if (!g.tips) {
      g.tips = pts.map((p) => mark(p[0], p[1], 40, TIP, 1e9, () => [1, 1]));
      send('pointerdown', pts);
    } else send('pointermove', pts);
    pts.forEach((p, i) => { g.tips[i].x = p[0]; g.tips[i].y = p[1]; });
    if (g.t - g.last > 0.05) { g.last = g.t; pts.forEach((p) => mark(p[0], p[1], 12, 'background:#2b2a33;box-shadow:0 0 0 2px #fffdf6;', 0.7, (u) => [1 - u * 0.5, (1 - u) * 0.8])); }
    g.t += dt;
    if (g.t > g.secs + 0.1) {
      send('pointerup', pts);
      g.tips.forEach((m) => { m.t = 0; m.life = 0.25; m.draw = (u) => [1 + u * 0.3, 1 - u]; });
      film.gesture = null;
      if (g.done) g.done();
    }
  }
  const CX = innerWidth / 2, CY = innerHeight * 0.56;
  const drag = (dx, dy, done) => gesture(1.0, (u) => [[CX - dx / 2 + dx * u, CY - dy / 2 + dy * u]], done);
  // Two fingers: turn by `angle`, and spread to `zoom`
  const twist = (secs, angle, zoom, done) => gesture(secs, (u) => {
    const a = -0.5 + angle * u, r = (zoom >= 1 ? 72 : 72 / zoom) * (1 + (zoom - 1) * u);
    return [[CX - Math.cos(a) * r, CY - Math.sin(a) * r], [CX + Math.cos(a) * r, CY + Math.sin(a) * r]];
  }, done);

  function spot(e) {
    G.updateMetrics();
    const s = S();
    if (e.kind === 'crew') { const c = s.crew.find((c) => c.id === e.id); return G.P(c.x, 0.9, c.z); }
    if (e.kind === 'mach') { const m = G.getMachine(e.id); return G.P(m.x, 0.6, m.z); }
    if (e.kind === 'pad') { const p = G.SLOTS.find((p) => p.id === e.id); return G.P(p.x, 0, p.z); }
    if (e.kind === 'land') { const l = G.regionOf(e.id); return G.P(l.x, 0, l.z); }
    if (e.kind === 'drop') { const d = s.drops.find((d) => d.id === e.id); return G.P(d.x, 0.2, d.z); }
    return G.P(G.SHIP_POS.x, 1.1, G.SHIP_POS.z);
  }
  const tap = (e) => { const p = spot(e); show(p[0], p[1]); G.handleTap(p[0], p[1], film.clock * 1000); };
  const after = (secs, fn) => film.queue.push([film.clock + secs, fn]);
  const twice = (e) => {
    const one = (ring) => { const p = spot(e); ring(p[0], p[1]); G.handleTap(p[0], p[1], film.clock * 1000); };
    one(showFirst);
    after(0.26, () => one(showSecond));
  };
  const press2 = (word) => { const i = [...document.querySelectorAll('#sheet .btn')].findIndex((b) => b.textContent.startsWith(word)); press('.btn', i); };
  const press = (sel, i = 0) => {
    const b = document.querySelectorAll('#sheet ' + sel)[i];
    if (!b || b.disabled) return G.closeSheet();
    const r = b.getBoundingClientRect(); show(r.left + r.width / 2, r.top + r.height / 2); b.click();
  };
  // Double tap a plot, pick what you need, look at both options, pick one
  function buildAt(id, need, option) {
    twice({ kind: 'pad', id });
    after(1.4, () => press('.needs .card', [...G.KINDS, 'work', 'home'].indexOf(need)));
    after(3.4, () => press('.cards .card', option)); // sketched on the plot, with its neighbors
    after(5.6, () => press('.cards .card', option)); // paid for
    film.nextMove = film.clock + 6.4;
  }

  const byType = (type) => S().machines.find((m) => m.type === type);
  const freePlots = () => G.plots().filter((p) => p.region === 'r0' && !G.getMachine(p.id));
  // The plot at home where a machine gets on best with its neighbors
  const bestPlot = (type) => freePlots().map((p) => [p, G.linksAt(p.id, type).reduce((n, l) => n + l.gain + l.mood / 40, 0)]).sort((a, b) => b[1] - a[1])[0][0];
  const towards = (r, zoom) => G.lookAt(G.MID * 0.3 + r.x * 0.7, G.MID * 0.3 + r.z * 0.7, zoom);
  const wait = (secs) => { film.nextMove = film.clock + secs; };
  const BEATS = [
    [0, () => { twice({ kind: 'mach', id: byType('planter').id }); after(3.4, () => G.closeSheet()); wait(3.9); }],
    [4, () => drag(-150, -50, () => drag(150, 50, () => twist(2.0, Math.PI / 2, 1, () => wait(0.5))))],
    [13, () => { film.land = G.REGIONS.find(G.canLook); towards(film.land, 1.1); after(0.9, () => twice({ kind: 'land', id: film.land.id })); after(3, () => press2('Send')); wait(4); }],
    [18, () => { G.lookAt(G.MID, G.MID, 1.4); after(0.9, () => { buildAt(bestPlot('battery').id, 'pwr', 1); }); wait(8); }],
    [28, () => { G.stage('seen ' + film.land.id); towards(film.land, 1.1); after(0.9, () => twice({ kind: 'land', id: film.land.id })); after(4, () => press('.cards .card')); wait(6.5); }],
    [38, () => later12(), true],
    [44, () => { tap({ kind: 'mach', id: byType('lab').id }); after(2.6, () => press('.cards .card', 0)); wait(3.6); }, true],
    [50, () => { G.wholeBase(); after(1.2, () => twist(2.2, Math.PI / 2, 1.25, () => wait(0.3))); wait(3.6); }, true],
    [54, () => { G.lookAt(G.MID, G.MID, 1.05); G.stage('rocks'); wait(2.2); }, true],
    [56, () => grab(), true],
    [57.5, () => grab(), true],
    [59.5, () => { const b = byType('beacon'); G.lookAt(b.x, b.z, 1.2); G.stage('calm'); after(1.2, () => twice({ kind: 'mach', id: b.id })); after(3.6, () => { press2('Light it'); }); wait(5.6); }, true],
    [65.5, () => { G.stage('light ' + (G.LIGHT_SEC - 2.5)); wait(20); }, true],
  ];
  function grab() { const d = S().drops.find((d) => d.y <= 0); if (d) tap({ kind: 'drop', id: d.id }); wait(1); }
  // Skip ahead under a sheet of paper, to a base that has grown
  function later12() {
    const card = document.createElement('div');
    card.style.cssText = 'position:fixed;inset:0;z-index:30;background:#fffdf6;display:grid;place-items:center;font:34px "Marker Felt","Chalkboard SE",cursive;color:#2b2a33;opacity:0';
    card.textContent = 'Day 18';
    document.body.appendChild(card);
    film.card = { el: card, t: 0 };
    after(0.7, grown);
    wait(4.2);
  }
  // The rules hold the base, so a scene is a list of orders: see crates/isoshards-sim/src/stage.rs
  function grown() {
    G.closeSheet();
    const all = { home1: 'bunks', home2: 'dock', plain1: 'robots', ice1: 'drill', ice2: 'tower', ice3: 'still', ridge1: 'suntower', ridge2: 'wind', ridge3: 'battery', meadow1: 'orchard', meadow2: 'greenhouse', meadow3: 'pond', meadow4: 'kitchen', crater1: 'mine', crater2: 'shop', crater3: 'lab', spring1: 'steam', spring2: 'clinic', spring3: 'lounge', hill1: 'beacon' };
    if (!G.REGIONS.some((r) => r.n && r.land === 'plain')) delete all.plain1;
    G.stage('calm', 'finish', 'goals', 'cat',
      ...['wind', 'moss', 'pond', 'kitchen', 'dock', 'robots', 'clinic', 'soil'].map((i) => 'idea ' + i),
      ...G.REGIONS.slice(1).map((r) => 'land ' + r.id),
      ...Object.entries(all).map(([slot, type]) => `machine ${slot} ${type}`),
      'step hill1 4',
      ...['Tavi', 'Nora', 'Kael', 'Iris'].filter((n) => !S().crew.some((c) => c.name === n)).map((n) => 'crew ' + n),
      'home', 'skill 200',
      ...Object.entries({ parts: 134, ore: 22, idea: 999, mood: 82, shift: 52, shiftT: 1, pwr: 150, h2o: 120, o2: 95, bio: 90, fault: 14 }).map(([k, v]) => `set ${k} ${v}`));
    G.stage(...S().machines.filter((m) => G.needsCrew(m)).flatMap((m) => [`condition ${m.id} ${82 + (m.x * 7 % 17)}`, `crop ${m.id} 40`]));
    G.wholeBase();
  }

  function think() {
    const s = S();
    if (G.sheet || film.queue.length || film.gesture) return;
    if (!s.introDone) {
      // Everyone has landed: build the first base
      if (s.machines.some(G.workLeft)) return;
      const pad = (id) => tap({ kind: 'pad', id });
      if (!G.habitat()) { pad(G.plots()[0].id); after(1.6, () => press('.cards .card')); film.nextMove = film.clock + 2.4; return; }
      const need = G.missing()[0];
      if (!need) return;
      pad(freePlots()[0].id);
      after(0.8, () => press('.needs .card', [...G.KINDS, 'work', 'home'].indexOf(need)));
      after(1.6, () => press('.cards .card', 0));
      after(2.6, () => press('.cards .card', 0));
      film.nextMove = film.clock + 3;
      return;
    }
    // The tour, one beat at a time. In between, the player just plays.
    const calm = !s.machines.some((m) => m.telegraph > 0) && s.nextFaultTimer > 3.5;
    const beat = BEATS[film.beat];
    if (beat && s.crew.length >= 3 && film.clock - film.tourAt >= beat[0] && (calm || beat[2])) { film.beat++; beat[1](s); return; }
    const free = (c) => c.alive && (c.state === 'idle' || c.state === 'rest');
    const urgent = s.machines.filter((m) => G.troubled(m) && !G.workerOn(m)).sort((a, b) => (b.telegraph > 0) - (a.telegraph > 0) || a.condition - b.condition)[0];
    if (urgent && s.crew.some((c) => c.alive)) { tap({ kind: 'mach', id: urgent.id }); film.nextMove = film.clock + 0.7; return; }
    // A docked ship waits for nobody
    if (s.ship && s.ship.picks > 0 && s.ship.t > 2.6 && s.ship.t < 12) {
      const n = s.ship.picks, supply = s.ship.kind === 'supply';
      tap({ kind: 'ship', id: 'ship' });
      for (let i = 0; i < n; i++) after(1.8 + i * 1.3, () => press('.cards .card', 0));
      if (supply) after(1.9 + n * 1.3, () => { if (G.sheet) G.closeSheet(); });
      film.nextMove = film.clock + 2.6 + n * 1.3;
      return;
    }
    if (!s.machines.some(G.workLeft) && film.beat > 3 && film.beat < 5) {
      const plot = (freePlots()[0] || {}).id;
      const filter = s.machines.find((m) => m.type === 'filter');
      if (filter && s.parts >= 30) {
        twice({ kind: 'mach', id: filter.id });
        after(2.2, () => { const i = [...document.querySelectorAll('#sheet .btn')].findIndex((b) => b.textContent.startsWith('Swap')); press('.btn', i); });
        after(3.2, () => G.closeSheet());
        film.nextMove = film.clock + 3.8;
        return;
      }
      if (plot && s.parts >= 12 && !film.built) { film.built = true; buildAt(plot, 'bio', 0); return; }
    }
    for (const c of s.crew) {
      if (!free(c) || c.stamina < 78) continue;
      const want = c.spec;
      const open = s.machines.filter((m) => G.needsCrew(m) && !m.buildLeft && !G.workerOn(m) && !(s.eclipse && G.TYPES[m.type].sun));
      const m = open.find((m) => m.kind === want) || open[0];
      if (!m) break;
      tap({ kind: 'crew', id: c.id });
      after(0.55, () => tap({ kind: 'mach', id: m.id }));
      film.nextMove = film.clock + 1.5;
      return;
    }
  }

  film.start = (scenario) => {
    if (scenario !== 'default') {
      G.stage('settle');
      film.sfx.length = 0;
      G.stage('home');
    }
    if (scenario === 'eclipse') G.stage('set shift 1', 'set shiftT 17', 'set pwr 58', 'set fault 6');
    if (scenario === 'expansion') G.stage('set parts 70', 'set fault 9');
    if (scenario === 'crisis') G.stage('set o2 34', 'set bio 40', 'set pwr 36', `condition ${byType('solar').id} 44`, `surge ${byType('maker').id} 2.6`, 'set fault 4');
  };

  film.frame = (dt) => {
    film.clock += dt;
    const s = S();
    if (s.introDone && !film.tourAt) {
      film.tourAt = film.clock;
      if (s.parts < 48) G.stage('set parts 48'); // enough to open land on camera
      if (s.shift === 0) G.stage('set shift 1', 'set shiftT 8'); // join in the afternoon, so a film sees a night and a ship
    }
    const due = film.queue.filter((q) => q[0] <= film.clock);
    film.queue = film.queue.filter((q) => q[0] > film.clock);
    due.forEach((q) => q[1]());
    if (film.clock >= film.nextMove) { film.nextMove = film.clock + 0.3; think(); }
    if (film.gesture) moveGesture(dt);
    if (film.card) {
      const c = film.card, t = (c.t += dt);
      c.el.style.opacity = Math.max(0, Math.min(1, t / 0.5, (2.3 - t) / 0.6));
      if (t > 2.3) { c.el.remove(); film.card = null; }
    }
    for (let i = marks.length - 1; i >= 0; i--) {
      const m = marks[i];
      m.t += dt;
      if (m.t >= m.life) { m.el.remove(); marks.splice(i, 1); } else place(m);
    }
    G.frame(dt, film.clock);
  };
})();
"""


# ============================================================
# 3. FILM
# ============================================================
def main():
    ap = argparse.ArgumentParser(description="Film vertical Isoshards Mini gameplay from the real game.")
    ap.add_argument("--scenario", default="default", choices=("default", "eclipse", "expansion", "crisis"))
    ap.add_argument("--duration", type=int, default=DURATION_SEC)
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--out", default=OUT_MP4)
    args = ap.parse_args()

    t0 = time.perf_counter()
    random.seed(args.seed)
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    for tool in (ffmpeg, CHROME):
        if not os.path.exists(tool):
            sys.exit(f"{tool} not found")

    tmp_dir = tempfile.mkdtemp(prefix="isoshards_vid_")
    tmp_vid = os.path.join(tmp_dir, "silent.mp4")
    tmp_wav = os.path.join(tmp_dir, "audio.wav")
    chrome = Chrome(os.path.join(tmp_dir, "profile"))
    try:
        chrome.call("Page.enable")
        chrome.call("Emulation.setDeviceMetricsOverride", width=VIEW_W, height=VIEW_H, deviceScaleFactor=SCALE, mobile=True)
        chrome.call("Page.addScriptToEvaluateOnNewDocument", source=SEED_JS % args.seed)
        chrome.call("Page.navigate", url="file://" + os.path.join(BASE_DIR, "index.html") + "#film")
        for _ in range(100):
            if chrome.js("document.readyState === 'complete' && typeof GAME !== 'undefined'"):
                break
            time.sleep(0.05)
        else:
            sys.exit("index.html#film did not load")
        chrome.js(PLAYER_JS)
        chrome.js(f"FILM_PLAYER.start({json.dumps(args.scenario)})")

        enc = subprocess.Popen([
            ffmpeg, "-y", "-loglevel", "error",
            "-f", "image2pipe", "-c:v", "mjpeg", "-r", str(FPS), "-i", "-",
            "-vf", f"scale={W}:{H}:out_range=tv", "-c:v", "libx264", "-preset", "fast", "-crf", "20", "-pix_fmt", "yuv420p",
            tmp_vid,
        ], stdin=subprocess.PIPE)
        for _ in range(FPS * max(1, args.duration)):
            chrome.js(f"FILM_PLAYER.frame({1.0 / FPS})")
            shot = chrome.call("Page.captureScreenshot", format="jpeg", quality=92, optimizeForSpeed=True)
            enc.stdin.write(base64.b64decode(shot["data"]))
        enc.stdin.close()
        if enc.wait() != 0:
            sys.exit("ffmpeg video pass failed")
        events = chrome.js("FILM_PLAYER.sfx")

        write_audio_wav(tmp_wav, args.duration, events)
        if subprocess.run([
            ffmpeg, "-y", "-loglevel", "error", "-i", tmp_vid, "-i", tmp_wav,
            "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", "-shortest", args.out,
        ]).returncode != 0:
            sys.exit("ffmpeg audio mux failed")
    finally:
        chrome.close()
        shutil.rmtree(tmp_dir, ignore_errors=True)

    elapsed = time.perf_counter() - t0
    print(f"Filmed {args.duration}s at {W}x{H} [{args.scenario}] with {len(events)} sounds in {elapsed:.1f}s -> {args.out} ({os.path.getsize(args.out) / 1024:.0f} KB)")


def log_render(status, started, detail=""):
    line = f"{time.strftime('%d %b %H:%M')} {status} {time.perf_counter() - started:.1f}s {' '.join(sys.argv[1:])} {detail}"
    with open(os.path.join(BASE_DIR, "renders.log"), "a") as f:
        f.write(line.rstrip() + "\n")


if __name__ == "__main__":
    _t0 = time.perf_counter()
    try:
        main()
    except BaseException as e:
        if not (isinstance(e, SystemExit) and e.code in (0, None)):
            log_render("FAILED", _t0, f"{type(e).__name__}: {e}")
        raise
    log_render("ok", _t0)
