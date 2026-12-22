//! Getting around: flying, orbiting, and walking over the bridges.

use crate::*;

#[inline]
pub(crate) fn fly_to(x: &mut f64, z: &mut f64, tx: f64, tz: f64, speed: f64, dt: f64) -> bool {
    let dx = tx - *x;
    let dz = tz - *z;
    let d = dx.hypot(dz);
    if d <= speed * dt + 0.05 {
        *x = tx;
        *z = tz;
        true
    } else {
        *x += dx / d * speed * dt;
        *z += dz / d * speed * dt;
        false
    }
}

#[inline]
pub(crate) fn orbit_bot(b: &mut Bot, mx: f64, mz: f64, mrx: f64, mrz: f64, dt: f64) -> bool {
    b.build_timer += dt;
    let a = -core::f64::consts::PI * 0.75 - 1.1 + (b.build_timer * 0.9).sin() * 0.35;
    b.x = mx + a.cos() * (mrx + 0.45);
    b.z = mz + a.sin() * (mrz + 0.45);
    b.weld_tick += dt;
    if b.weld_tick > 0.3 {
        b.weld_tick = 0.0;
        true
    } else {
        false
    }
}

pub(crate) fn land_at(x: f64, z: f64) -> Option<LandId> {
    for l in &LAND_SPECS {
        if x > l.box_rect[0] - 0.4
            && x < l.box_rect[2] + 0.4
            && z > l.box_rect[1] - 0.4
            && z < l.box_rect[3] + 0.4
        {
            return Some(l.id);
        }
    }
    None
}

pub(crate) fn bridge_at(x: f64, z: f64) -> Option<LandId> {
    for l in &LAND_SPECS {
        let (ax, az) = l.near;
        let (bx, bz) = l.far;
        let dx = bx - ax;
        let dz = bz - az;
        let t = ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz);
        if t > 0.02 && t < 0.98 && (x - ax - dx * t).hypot(z - az - dz * t) < 0.5 {
            return Some(l.id);
        }
    }
    None
}

pub fn route(cx: f64, cz: f64, x: f64, z: f64) -> ([(f64, f64); 4], usize) {
    let from = land_at(cx, cz);
    let to = land_at(x, z);
    let on = if from.is_none() { bridge_at(cx, cz) } else { None };
    let mut path = [(0.0, 0.0); 4];
    let mut len = 0;
    if from == to && on.is_none() {
        return (path, 0);
    }
    if let Some(f) = from {
        let s = f.spec();
        path[len] = s.far;
        len += 1;
        path[len] = s.near;
        len += 1;
    } else if let Some(o) = on {
        if on != to {
            path[len] = o.spec().near;
            len += 1;
        }
    }
    if let Some(t) = to {
        let s = t.spec();
        if on != to {
            path[len] = s.near;
            len += 1;
        }
        path[len] = s.far;
        len += 1;
    }
    (path, len)
}
