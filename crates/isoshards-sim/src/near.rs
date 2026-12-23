//! Neighbors: what a machine does for the ones beside it.

use crate::*;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Heat = 0,
    Shade = 1,
    Water = 2,
    Store = 3,
    Ore = 4,
    Talk = 5,
    Garden = 6,
    Noise = 7,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    /// Added to how much the other machine makes: 0.25 is a quarter more
    pub gain: f64,
    /// Added to everyone's mood
    pub mood: f64,
    pub why: Why,
}

/// One link, seen from the machine you are asking about
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub other: u8,
    pub link: Link,
    /// True when this machine does it to the other one
    pub out: bool,
}

/// What `from` does for `to` when they stand side by side
pub fn link(from: MachType, to: MachType) -> Option<Link> {
    use MachType::*;
    let (f, t) = (from.spec(), to.spec());
    let farm = t.crop > 0.0 || t.feed > 0.0;
    let gain = |gain, why| Some(Link { gain, mood: 0.0, why });
    let mood = |mood, why| Some(Link { gain: 0.0, mood, why });

    if matches!(to, Hab | Bunks | Lounge | Clinic | School) {
        return match from {
            Orchard | Moss | Pond => mood(5.0, Why::Garden),
            Reactor | Shop | Mine | Drill => mood(-6.0, Why::Noise),
            _ => None,
        };
    }
    if t.sun && matches!(from, Suntower | Wind | Tower | Scope | Drill) {
        return gain(-0.25, Why::Shade);
    }
    if matches!(from, Reactor | Steam) && (farm || matches!(to, Still | Algae)) {
        return gain(0.25, Why::Heat);
    }
    if matches!(from, Tower | Pond) && farm && from != to {
        return gain(0.2, Why::Water);
    }
    if from == Mine && to == Shop {
        return gain(0.4, Why::Ore);
    }
    if matches!(from, School | Scope) && to == Lab {
        return gain(0.3, Why::Talk);
    }
    let stores = match t.kind {
        Kind::Pwr => f.store_pwr,
        Kind::H2o => f.store_h2o,
        Kind::O2 => f.store_o2,
        Kind::Bio => f.store_bio,
        _ => 0.0,
    };
    if stores > 0.0 && !t.passive {
        return gain(0.15, Why::Store);
    }
    None
}

impl Game {
    /// Every link a machine has here, or would have
    pub fn links_at(&self, slot: u8, ty: MachType) -> Vec<Seen> {
        let mut out = Vec::new();
        for m in &self.machines {
            if m.build_left > 0.0 || !self.world.beside(slot, m.slot_id) {
                continue;
            }
            if let Some(link) = link(m.ty, ty) {
                out.push(Seen { other: m.slot_id, link, out: false });
            }
            if let Some(link) = link(ty, m.ty) {
                out.push(Seen { other: m.slot_id, link, out: true });
            }
        }
        out
    }

    fn fresh_links(&self) -> (Vec<f64>, f64) {
        let mut mood = 0.0;
        let gains = self
            .machines
            .iter()
            .map(|m| {
                let mut gain = 0.0;
                if m.build_left == 0.0 {
                    for s in self.links_at(m.slot_id, m.ty).iter().filter(|s| !s.out) {
                        gain += s.link.gain;
                        mood += s.link.mood;
                    }
                }
                (1.0f64 + gain).clamp(0.4, 1.75)
            })
            .collect();
        (gains, mood.clamp(-24.0, 20.0))
    }

    /// Call this whenever a machine is finished, swapped or taken down
    pub(crate) fn relink(&mut self) {
        let (gains, mood) = self.fresh_links();
        for (m, g) in self.machines.iter_mut().zip(gains) {
            m.near = g;
        }
        self.near_mood = mood;
    }

    /// For tests: is the remembered sum still right?
    pub fn links_are_fresh(&self) -> bool {
        let (gains, mood) = self.fresh_links();
        mood == self.near_mood && self.machines.iter().zip(gains).all(|(m, g)| m.near == g)
    }
}
