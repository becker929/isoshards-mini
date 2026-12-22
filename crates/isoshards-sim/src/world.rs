//! The ground: one finite piece of land per game. It is there from the start, all of it.
//! It is made of clusters of seven honeycomb cells. Opening a cluster draws the grid on it.

use crate::*;

pub const REGIONS: usize = 9;
pub const CELLS: usize = 7;
pub const NUM_SLOTS: usize = REGIONS * CELLS;
/// From the middle of one cell to the middle of the next
pub const CELL: f64 = 4.8;
pub const HAB_SLOT: u8 = 0;
/// The home cluster is always region 0, and always in the middle of the page's view
pub const HOME: u8 = 0;
pub const HOME_POS: (f64, f64) = (9.0, 9.0);

/// The six ways out of a cell, or out of a cluster
const WAYS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub id: u8,
    pub region: u8,
    pub land: LandId,
    /// False: rocks, trees or water stand here, and nothing can be built
    pub plot: bool,
    pub x: f64,
    pub z: f64,
    pub rx: f64,
    pub rz: f64,
    pub px: f64,
    pub pz: f64,
    pub wx: f64,
    pub wz: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub land: LandId,
    pub x: f64,
    pub z: f64,
    /// Bit n: region n touches this one
    pub near: u16,
}

#[derive(Clone, Debug)]
pub struct World {
    pub seed: i32,
    pub kind: WorldKind,
    pub regions: Vec<Region>,
    pub slots: Vec<Slot>,
    /// Bit n: cell n touches this one, also across the edge of a cluster
    pub near: Vec<u64>,
    /// Where the four first machines stand
    pub start: [u8; 4],
}

fn tidy(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Middle of a cell, `(q, r)` in honeycomb steps
fn spot(q: i32, r: i32) -> (f64, f64) {
    (CELL * (q as f64 + r as f64 / 2.0), CELL * 0.75f64.sqrt() * r as f64)
}

impl World {
    pub fn new(seed: i32) -> Self {
        let mut rng = Rng::new(seed ^ 0x51ED_270B);
        // Grow one lump. Spots that touch more of it are likelier, so it has bays but no long arms.
        let mut lump: Vec<(i32, i32)> = vec![(0, 0)];
        while lump.len() < REGIONS {
            let mut edge: Vec<(i32, i32)> = Vec::new();
            for &(i, j) in &lump {
                for (di, dj) in WAYS {
                    let s = (i + di, j + dj);
                    if !lump.contains(&s) {
                        edge.push(s); // once for every side it touches
                    }
                }
            }
            lump.push(edge[rng.idx(edge.len())]);
        }
        let home = rng.idx(REGIONS);
        lump.swap(0, home);

        let touch = |a: (i32, i32), b: (i32, i32)| WAYS.contains(&(b.0 - a.0, b.1 - a.1));
        let near_of = |a: usize| {
            (0..REGIONS)
                .filter(|&b| touch(lump[a], lump[b]))
                .fold(0u16, |m, b| m | 1 << b)
        };
        let nears: Vec<u16> = (0..REGIONS).map(near_of).collect();
        let far = steps_from(&nears, 0);
        let most = *far.iter().max().unwrap();
        let ends: Vec<usize> = (0..REGIONS).filter(|&i| far[i] == most).collect();
        let hill = ends[rng.idx(ends.len())];

        // One of each, and two more of anything
        let mut kinds = vec![LandId::Ice, LandId::Meadow, LandId::Ridge, LandId::Crater, LandId::Spring];
        for _ in 0..REGIONS - 7 {
            let more = [
                LandId::Plain, LandId::Plain, LandId::Ice, LandId::Meadow, LandId::Ridge, LandId::Crater, LandId::Spring,
            ];
            kinds.push(more[rng.idx(more.len())]);
        }
        rng.shuffle(&mut kinds);

        let base = spot(lump[0].0 * 2 - lump[0].1, lump[0].0 + 3 * lump[0].1);
        let mut regions = Vec::with_capacity(REGIONS);
        let mut slots: Vec<Slot> = Vec::with_capacity(NUM_SLOTS);
        for (n, &(i, j)) in lump.iter().enumerate() {
            let land = if n == 0 {
                LandId::Plain
            } else if n == hill {
                LandId::Hill
            } else {
                kinds.pop().unwrap()
            };
            let (q, r) = (i * 2 - j, i + 3 * j);
            let at = |q: i32, r: i32| {
                let (x, z) = spot(q, r);
                (tidy(x - base.0 + HOME_POS.0), tidy(z - base.1 + HOME_POS.1))
            };
            let (x, z) = at(q, r);
            regions.push(Region { land, x, z, near: nears[n] });
            let mut order: Vec<usize> = (0..CELLS).collect();
            rng.shuffle(&mut order);
            let wild = if n == 0 { 0 } else { CELLS - land.spec().plots };
            for k in 0..CELLS {
                let (x, z) = if k == 0 { (x, z) } else { at(q + WAYS[k - 1].0, r + WAYS[k - 1].1) };
                let id = slots.len() as u8;
                let hab = id == HAB_SLOT;
                slots.push(Slot {
                    id,
                    region: n as u8,
                    land,
                    plot: !hab && if land == LandId::Hill { k == 0 } else { !order[..wild].contains(&k) },
                    x,
                    z,
                    rx: if hab { 1.42 } else { 0.94 },
                    rz: if hab { 0.92 } else { 0.94 },
                    px: x,
                    pz: tidy(z + 1.06),
                    wx: x,
                    wz: tidy(z + 1.74),
                });
            }
        }
        let near = slots
            .iter()
            .map(|a| {
                slots
                    .iter()
                    .filter(|b| b.id != a.id && (a.x - b.x).hypot(a.z - b.z) < CELL * 1.2)
                    .fold(0u64, |m, b| m | 1 << b.id)
            })
            .collect();
        let mut ring = [1u8, 2, 3, 4, 5, 6];
        rng.shuffle(&mut ring);
        let kind = ALL_WORLDS[rng.idx(ALL_WORLDS.len())];
        Self { seed, kind, regions, slots, near, start: [ring[0], ring[1], ring[2], ring[3]] }
    }

    #[inline]
    pub fn slot(&self, id: u8) -> &Slot {
        &self.slots[id as usize]
    }

    #[inline]
    pub fn beside(&self, a: u8, b: u8) -> bool {
        self.near[a as usize] >> b & 1 == 1
    }

    /// Clusters to cross from `from` to every other one
    pub fn steps(&self, from: u8) -> Vec<usize> {
        let nears: Vec<u16> = self.regions.iter().map(|r| r.near).collect();
        steps_from(&nears, from as usize)
    }

    pub fn region_at(&self, x: f64, z: f64) -> u8 {
        let d = |r: &Region| (r.x - x).hypot(r.z - z);
        (0..self.regions.len())
            .min_by(|&a, &b| d(&self.regions[a]).total_cmp(&d(&self.regions[b])))
            .unwrap() as u8
    }

    /// Everything the page needs to draw this land
    pub fn json(&self) -> String {
        let regions: Vec<String> = self
            .regions
            .iter()
            .map(|r| format!("{{\"land\":\"{}\",\"x\":{},\"z\":{},\"near\":{}}}", r.land.as_str(), r.x, r.z, r.near))
            .collect();
        let slots: Vec<String> = self
            .slots
            .iter()
            .map(|s| {
                format!(
                    "{{\"id\":\"{}\",\"region\":{},\"land\":\"{}\",\"plot\":{},\"x\":{},\"z\":{},\"rx\":{},\"rz\":{},\"panel\":{{\"px\":{},\"pz\":{},\"wx\":{},\"wz\":{}}}}}",
                    slot_name(s.id), s.region, s.land.as_str(), s.plot, s.x, s.z, s.rx, s.rz, s.px, s.pz, s.wx, s.wz
                )
            })
            .collect();
        format!(
            "{{\"kind\":\"{}\",\"cell\":{CELL},\"regions\":[{}],\"slots\":[{}]}}",
            self.kind.as_str(),
            regions.join(","),
            slots.join(",")
        )
    }
}

fn steps_from(nears: &[u16], from: usize) -> Vec<usize> {
    let mut far = vec![usize::MAX; nears.len()];
    far[from] = 0;
    let mut todo = std::collections::VecDeque::from([from]);
    while let Some(a) = todo.pop_front() {
        for b in 0..nears.len() {
            if nears[a] >> b & 1 == 1 && far[b] == usize::MAX {
                far[b] = far[a] + 1;
                todo.push_back(b);
            }
        }
    }
    far
}

pub fn slot_name(id: u8) -> String {
    if id == HAB_SLOT { "hab".into() } else { format!("s{id}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_land_is_whole_and_playable() {
        let mut homes = std::collections::BTreeSet::new();
        for seed in 0..500 {
            let w = World::new(seed);
            assert_eq!(w.slots.len(), NUM_SLOTS);
            let far = w.steps(HOME);
            assert!(far.iter().all(|&n| n < REGIONS), "seed {seed}: land in two pieces");
            for land in [LandId::Ice, LandId::Meadow, LandId::Ridge, LandId::Crater, LandId::Spring, LandId::Hill] {
                assert!(w.regions.iter().any(|r| r.land == land), "seed {seed}: no {land:?}");
            }
            let hill = w.regions.iter().position(|r| r.land == LandId::Hill).unwrap();
            assert!(far[hill] >= 2, "seed {seed}: the hill is next door");
            for r in 1..REGIONS {
                let n = w.slots.iter().filter(|s| s.region as usize == r && s.plot).count();
                assert_eq!(n, w.regions[r].land.spec().plots);
            }
            for a in &w.slots {
                assert!(w.near[a.id as usize].count_ones() <= 6);
                for b in &w.slots {
                    assert_eq!(w.beside(a.id, b.id), w.beside(b.id, a.id));
                    assert!(a.id == b.id || (a.x - b.x).hypot(a.z - b.z) > CELL * 0.99, "seed {seed}: cells overlap");
                }
            }
            homes.insert((w.regions[0].near.count_ones(), far[hill]));
        }
        assert!(homes.len() > 5, "home always starts in the same kind of place");
    }
}
