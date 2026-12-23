//! The start: three people, a lander, a pile of crates. And the big ship they wait for.
//!
//! Until the base can keep people alive, the lander does: no clock, no hunger, no wear, and
//! everyone helps to build. It leaves once there is a habitat and something for power, water,
//! air and food.

use crate::*;

/// Seconds to build something while everyone helps, for each shift it takes later
pub const HELPED_SEC: f64 = 3.0;
/// The shift the big ship lands on: the supply ship of day 10
pub const BIG_SHIFT: u32 = 27;
/// Parts it brings for each wish kept
pub const BIG_PARTS: f64 = 20.0;
/// A supply ship opens its doors: there is at least this much air afterwards
pub const SHIP_AIR: f64 = 35.0;

impl MachType {
    /// The stock this machine keeps going, day after day. Stores and night-only nets do not.
    pub fn keeps_going(self) -> Option<Kind> {
        let t = self.spec();
        let makes = match t.kind {
            Kind::Pwr | Kind::O2 => t.out > 0.0,
            Kind::H2o => t.keeps > 0.0,
            Kind::Bio => t.crop > 0.0 || t.feed > 0.0,
            _ => false,
        };
        makes.then_some(t.kind)
    }
}

impl Game {
    #[inline]
    pub fn landing(&self) -> bool {
        !self.intro_done
    }

    pub fn hab(&self) -> Option<&Machine> {
        self.machines.iter().find(|m| m.kind == Kind::Hab)
    }

    /// Where the crew member with this bed rests: beside the habitat, wherever that is
    pub(crate) fn rest_spot(&self, home: u8) -> (f64, f64) {
        rest_spot(&self.machines, home)
    }

    /// What nothing keeps going yet
    pub fn missing(&self) -> Vec<Kind> {
        let has = |k: Kind| self.machines.iter().any(|m| m.ty.keeps_going() == Some(k));
        STOCK_KINDS.into_iter().filter(|&k| !has(k)).collect()
    }

    /// Parts that must stay in the crates, so the first base can always be finished
    pub fn reserve(&self, ty: MachType) -> f64 {
        if !self.landing() {
            return 0.0;
        }
        let gives = ty.keeps_going();
        let missing = self.missing();
        FIRST_MACHINES
            .iter()
            .map(|m| m.spec())
            .filter(|t| missing.contains(&t.kind) && gives != Some(t.kind))
            .map(|t| t.cost)
            .sum()
    }

    pub fn can_pay(&self, ty: MachType) -> bool {
        self.parts >= ty.spec().cost + self.reserve(ty)
    }

    pub(crate) fn step_landing(&mut self, dt: f64) {
        self.step_builders(dt);
        let site = match self.bot.target {
            Some(SiteId::Machine(s)) => self.get_machine(s).map(|m| (m.x, m.z)),
            _ => None,
        };
        for (i, c) in self.crew.iter_mut().enumerate() {
            c.hop = (c.hop - dt * 4.5).max(0.0);
            let (x, z) = site.map_or((c.home_x, c.home_z), |(x, z)| (x + (i as f64 - 1.0) * 1.3, z + 1.9));
            if fly_to(&mut c.x, &mut c.z, x, z, 3.65, dt) {
                c.state = CrewState::Idle;
            } else {
                c.state = CrewState::Walking;
                c.walk_phase += dt * 11.5;
            }
        }
        if self.hab().is_none() || !self.missing().is_empty() || !self.sites().is_empty() {
            return;
        }
        self.intro_done = true;
        for ci in 0..self.crew.len() {
            self.crew[ci].state = CrewState::Idle;
            self.send_home(ci);
        }
        self.note(Tale::Landed, 0);
        self.push_ui(UI_SAY, 1.0, 0.0, 0.0, 3.4, 0.0);
        self.emit(SimEvent::Sound(Sound::Dawn));
        self.emit(SimEvent::Shift);
    }

    /// The plain start, for tests and automatic players: the habitat on `hab`, one of each around it
    pub fn settle(&mut self, hab: u8, dt: f64) {
        assert!(self.build(hab, MachType::Hab), "no habitat on {hab}");
        for (slot, ty) in (0..CELLS as u8).filter(|&s| s != hab).zip(FIRST_MACHINES) {
            assert!(self.build(slot, ty));
        }
        while self.landing() {
            self.step_sim(dt, None);
        }
    }

    /// What the big ship hopes to find: open land, a strong machine, a crew of five
    pub fn wishes(&self) -> [bool; 3] {
        [self.goal_met(GoalId::Land1), self.goal_met(GoalId::Swap), self.crew_now() >= 5]
    }

    /// The supply ship of day 10 is a big one. It pays for every wish, and three make a faster builder.
    pub(crate) fn land_big_ship(&mut self) {
        let n = self.wishes().iter().filter(|&&w| w).count();
        self.parts += BIG_PARTS * n as f64;
        if let Some(s) = &mut self.ship {
            s.picks = (s.picks as usize + n).min(s.cargo_len) as u8;
        }
        self.helper = n == 3;
        self.note(Tale::Big, n as u8);
        self.push_ui(UI_SAY, 18.0, n as f64, 0.0, 4.0, 0.0);
    }

    /// Somebody is about to be in real trouble
    pub(crate) fn close_call(&self) -> bool {
        [Kind::H2o, Kind::O2, Kind::Bio].into_iter().any(|k| self.stock_pct(k) < k.low_threshold())
            || self.crew.iter().any(|c| c.alive && c.hp < 50.0)
    }
}

pub(crate) fn rest_spot(machines: &[Machine], home: u8) -> (f64, f64) {
    let (x, z) = HOMES[home as usize % HOMES.len()];
    let hab = machines.iter().find(|m| m.kind == Kind::Hab);
    let (hx, hz) = hab.map_or(HOME_POS, |m| (m.x, m.z));
    (x + (hx - HOME_POS.0), z + (hz - HOME_POS.1))
}
