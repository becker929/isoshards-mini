//! Getting around: flying, orbiting, and walking.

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

impl Game {
    /// Straight there if it is this cluster or the next one. Otherwise through the clusters
    /// between, so nobody walks across a bay.
    pub fn route(&self, x0: f64, z0: f64, x1: f64, z1: f64) -> ([(f64, f64); 4], usize) {
        let (from, to) = (self.world.region_at(x0, z0), self.world.region_at(x1, z1));
        let mut path = [(0.0, 0.0); 4];
        let mut len = 0;
        let left = self.world.steps(to);
        let mut at = from;
        while left[at as usize] > 1 && len < path.len() {
            at = (0..REGIONS as u8)
                .filter(|&r| self.world.regions[at as usize].near >> r & 1 == 1)
                .min_by_key(|&r| left[r as usize])
                .unwrap();
            let r = self.world.regions[at as usize];
            path[len] = (r.x, r.z + CELL * 0.5); // around the machine in the middle
            len += 1;
        }
        (path, len)
    }
}
