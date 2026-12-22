//! The state of one base, and questions about it. Nothing here moves time.

use crate::*;

#[derive(Clone)]
pub struct Game {
    pub rng: Rng,
    pub time: f64,
    pub shift: u32,
    pub shift_t: f64,
    pub day: u32,
    pub eclipse: bool,
    pub eclipse_mix: f64,
    pub game_over: bool,
    pub intro_done: bool,
    pub crew_intro_idx: usize,
    pub crew_intro_timer: f64,

    pub pwr: f64,
    pub h2o: f64,
    pub o2: f64,
    pub bio: f64,
    pub used: f64,
    pub parts: f64,
    pub flow_pwr: f64,
    pub flow_h2o: f64,
    pub flow_o2: f64,
    pub flow_bio: f64,

    pub ran_low: bool,
    pub saved: u32,
    pub next_fault_timer: f64,
    pub roster_idx: usize,
    pub ship: Option<Ship>,
    pub bot: Bot,
    pub bot2: Bot,
    pub queue: u32,

    pub machines: Vec<Machine>,
    pub crew: Vec<Crew>,
    pub lands: Vec<LandState>,

    pub ore: f64,
    pub idea: f64,
    pub ideas: Vec<IdeaId>,
    pub idea_pool: Vec<IdeaId>,
    pub mood: f64,
    pub grief: f64,
    pub made: f64,
    pub part_bits: f64,

    pub weather: Option<WeatherState>,
    pub next_weather: Option<NextWeather>,
    pub bag: Vec<WeatherId>,
    pub drops: Vec<DropRock>,
    pub drop_t: f64,
    pub robot_t: f64,
    pub cat: Option<Cat>,
    pub extras: Vec<CargoId>,
    pub storms: u32,
    pub storm_ok: bool,

    pub done_mask: u32,
    pub goal_t: f64,
    pub won: u32,
    pub hold: bool,

    pub held_crew: Option<u8>, // name_id of held crew
    pub last_death: DeathCause,
    pub death_log: Vec<DeathCause>,
    pub events: Vec<SimEvent>,
    pub record_ui_events: bool,
    pub ui_events: Vec<[f64; UI_EVENT_STRIDE]>,
}

impl Game {
    pub fn new(seed: i32) -> Self {
        let mut rng = Rng::new(seed);
        let mut idea_pool = ALL_IDEAS.to_vec();
        rng.shuffle(&mut idea_pool);
        Self {
            rng,
            time: 0.0,
            shift: 0,
            shift_t: 0.0,
            day: 1,
            eclipse: false,
            eclipse_mix: 0.0,
            game_over: false,
            intro_done: false,
            crew_intro_idx: 0,
            crew_intro_timer: 0.0,
            pwr: 80.0,
            h2o: 85.0,
            o2: 90.0,
            bio: 85.0,
            used: 15.0,
            parts: 18.0,
            flow_pwr: 0.0,
            flow_h2o: 0.0,
            flow_o2: 0.0,
            flow_bio: 0.0,
            ran_low: false,
            saved: 0,
            next_fault_timer: 26.0,
            roster_idx: 0,
            ship: None,
            bot: Bot::new(-1.2),
            bot2: Bot::new(0.0),
            queue: 0,
            machines: Vec::with_capacity(MAX_MACHINES),
            crew: Vec::with_capacity(MAX_CREW),
            lands: Vec::with_capacity(MAX_LANDS),
            ore: 0.0,
            idea: 0.0,
            ideas: Vec::with_capacity(22),
            idea_pool,
            mood: 60.0,
            grief: 0.0,
            made: 0.0,
            part_bits: 0.0,
            weather: None,
            next_weather: None,
            bag: Vec::with_capacity(8),
            drops: Vec::with_capacity(MAX_DROPS),
            drop_t: 0.0,
            robot_t: 0.0,
            cat: None,
            extras: Vec::with_capacity(6),
            storms: 0,
            storm_ok: false,
            done_mask: 0,
            goal_t: 0.0,
            won: 0,
            hold: false,
            held_crew: None,
            last_death: DeathCause::None,
            death_log: Vec::new(),
            events: Vec::with_capacity(MAX_EVENTS),
            record_ui_events: false,
            ui_events: Vec::new(),
        }
    }

    #[inline]
    pub(crate) fn push_ui(&mut self, kind: f64, a: f64, b: f64, x: f64, y: f64, z: f64) {
        if self.record_ui_events && self.ui_events.len() < MAX_UI_EVENTS {
            self.ui_events.push([kind, a, b, x, y, z]);
        }
    }

    #[inline]
    pub(crate) fn emit(&mut self, ev: SimEvent) {
        if self.events.len() < MAX_EVENTS {
            self.events.push(ev);
        }
        if self.record_ui_events {
            match ev {
                SimEvent::Sound(s) => self.push_ui(UI_SOUND, s as u8 as f64, 0.0, 0.0, 0.0, 0.0),
                SimEvent::Day(d) => self.push_ui(UI_DAY, d as f64, 0.0, 0.0, 0.0, 0.0),
                SimEvent::Shift => self.push_ui(UI_SHIFT, 0.0, 0.0, 0.0, 0.0, 0.0),
                SimEvent::Died(c) => self.push_ui(UI_DIED, c as f64, 0.0, 0.0, 0.0, 0.0),
                SimEvent::Low => self.push_ui(UI_LOW, 0.0, 0.0, 0.0, 0.0, 0.0),
                SimEvent::Won => self.push_ui(UI_WON, 0.0, 0.0, 0.0, 0.0, 0.0),
                SimEvent::Over => self.push_ui(UI_OVER, 0.0, 0.0, 0.0, 0.0, 0.0),
            }
        }
    }

    pub fn clear_events(&mut self) {
        self.events.clear();
    }

    pub fn clear_ui_events(&mut self) {
        self.ui_events.clear();
    }

    // --- Queries ---------------------------------------------------------

    #[inline]
    pub fn machine_idx(&self, slot_id: u8) -> Option<usize> {
        self.machines.iter().position(|m| m.slot_id == slot_id)
    }

    #[inline]
    pub fn get_machine(&self, slot_id: u8) -> Option<&Machine> {
        self.machines.iter().find(|m| m.slot_id == slot_id)
    }

    #[inline]
    pub fn cap_of(&self, k: Kind) -> f64 {
        let mut sum = 100.0;
        for m in &self.machines {
            if m.build_left == 0.0 {
                let s = m.spec();
                sum += match k {
                    Kind::Pwr => s.store_pwr,
                    Kind::H2o => s.store_h2o,
                    Kind::O2 => s.store_o2,
                    Kind::Bio => s.store_bio,
                    _ => 0.0,
                };
            }
        }
        sum
    }

    #[inline]
    pub fn stock(&self, k: Kind) -> f64 {
        match k {
            Kind::Pwr => self.pwr,
            Kind::H2o => self.h2o,
            Kind::O2 => self.o2,
            Kind::Bio => self.bio,
            _ => 0.0,
        }
    }

    #[inline]
    pub fn stock_pct(&self, k: Kind) -> f64 {
        match k {
            Kind::Pwr | Kind::H2o | Kind::O2 | Kind::Bio => self.stock(k) / self.cap_of(k) * 100.0,
            _ => 100.0,
        }
    }

    #[inline]
    pub fn fill(&mut self, g: Good, n: f64) {
        match g {
            Good::Parts => self.parts += n,
            Good::Idea => self.idea += n,
            Good::Ore => self.ore += n,
            Good::Pwr => self.pwr = (self.pwr + n).min(self.cap_of(Kind::Pwr)),
            Good::H2o => self.h2o = (self.h2o + n).min(self.cap_of(Kind::H2o)),
            Good::O2 => self.o2 = (self.o2 + n).min(self.cap_of(Kind::O2)),
            Good::Bio => self.bio = (self.bio + n).min(self.cap_of(Kind::Bio)),
        }
    }

    #[inline]
    pub fn good_amount(&self, g: Good) -> f64 {
        match g {
            Good::Parts => self.parts,
            Good::Idea => self.idea,
            Good::Ore => self.ore,
            Good::Pwr => self.pwr,
            Good::H2o => self.h2o,
            Good::O2 => self.o2,
            Good::Bio => self.bio,
        }
    }

    #[inline]
    pub(crate) fn sub_good(&mut self, g: Good, n: f64) {
        match g {
            Good::Parts => self.parts -= n,
            Good::Idea => self.idea -= n,
            Good::Ore => self.ore -= n,
            Good::Pwr => self.pwr -= n,
            Good::H2o => self.h2o -= n,
            Good::O2 => self.o2 -= n,
            Good::Bio => self.bio -= n,
        }
    }

    #[inline]
    pub fn has_running(&self, ty: MachType) -> bool {
        self.machines.iter().any(|m| m.ty == ty && m.build_left == 0.0)
    }

    #[inline]
    pub fn runs(&self, ty: MachType) -> bool {
        self.machines
            .iter()
            .any(|m| m.ty == ty && m.build_left == 0.0 && m.running)
    }

    #[inline]
    pub fn has_idea(&self, idea: IdeaId) -> bool {
        self.ideas.contains(&idea)
    }

    #[inline]
    pub fn max_crew(&self) -> usize {
        let bunks = self
            .machines
            .iter()
            .filter(|m| m.ty == MachType::Bunks && m.build_left == 0.0)
            .count();
        6 + 3 * bunks
    }

    #[inline]
    pub fn crew_now(&self) -> usize {
        self.crew.iter().filter(|c| c.alive).count()
    }

    #[inline]
    pub fn weather_is(&self, id: WeatherId) -> bool {
        matches!(self.weather, Some(w) if w.id == id)
    }

    #[inline]
    pub fn own_land(&self, id: LandId) -> Option<&LandState> {
        self.lands.iter().find(|l| l.id == id)
    }

    #[inline]
    pub fn land_open(&self, id: LandId) -> bool {
        matches!(self.own_land(id), Some(l) if l.build_left == 0.0)
    }

    #[inline]
    pub fn lands_open(&self) -> usize {
        self.lands.iter().filter(|l| l.build_left == 0.0).count()
    }

    #[inline]
    pub fn land_cost(&self, id: LandId) -> f64 {
        id.spec().cost + (self.lands.len() as f64) * 8.0
    }

    #[inline]
    pub fn build_secs(&self, shifts: u8) -> f64 {
        (shifts as f64) * SHIFT_SEC * if self.has_idea(IdeaId::Hands) { 0.75 } else { 1.0 }
    }

    #[inline]
    pub fn is_night(shift: u32) -> bool {
        shift % DAY_SHIFTS == DAY_SHIFTS - 1
    }

    #[inline]
    pub fn worker_on_slot(&self, slot_id: u8) -> Option<usize> {
        self.crew.iter().position(|c| {
            c.alive
                && c.target_slot == Some(slot_id)
                && matches!(c.state, CrewState::Walking | CrewState::Service | CrewState::Overdrive)
        })
    }

    #[inline]
    pub fn allowed(&self, ty: MachType, slot_id: u8) -> bool {
        let t = ty.spec();
        let s = &SLOTS[slot_id as usize];
        if let Some(req_land) = t.land {
            if s.land != Some(req_land) {
                return false;
            }
        }
        if s.land == Some(LandId::Hill) && ty != MachType::Beacon {
            return false;
        }
        if let Some(req_idea) = ty.required_idea() {
            if !self.has_idea(req_idea) {
                return false;
            }
        }
        if ty == MachType::Shop && !self.land_open(LandId::Crater) && self.ore < 6.0 {
            return false;
        }
        !(t.one && self.machines.iter().any(|m| m.ty == ty))
    }

    #[inline]
    pub fn better_of(&self, m: &Machine) -> Option<MachType> {
        if m.ty == MachType::Beacon {
            if m.stage < BEACON_STAGES {
                Some(MachType::Beacon)
            } else {
                None
            }
        } else if let Some(up) = m.ty.upgrade_target() {
            if let Some(req_idea) = up.required_idea() {
                if self.has_idea(req_idea) {
                    Some(up)
                } else {
                    None
                }
            } else {
                Some(up)
            }
        } else {
            None
        }
    }

    #[inline]
    pub fn upgrade_cost(&self, m: &Machine) -> f64 {
        if m.ty == MachType::Beacon {
            40.0 + 20.0 * (m.stage as f64)
        } else {
            let up = m.ty.upgrade_target().unwrap();
            up.spec().cost - (m.spec().cost * 0.5).floor()
        }
    }

    #[inline]
    pub fn max_tune(m: &Machine) -> u8 {
        if m.land.is_some() { 3 } else { 2 }
    }

    #[inline]
    pub fn can_tune(&self, m: &Machine) -> bool {
        m.needs_crew()
            && self.better_of(m).is_none()
            && m.ty.upgrade_target().is_none()
            && m.tune < Self::max_tune(m)
    }

    #[inline]
    pub fn tune_cost(m: &Machine) -> f64 {
        8.0 + 22.0 * (m.tune as f64)
    }

    #[inline]
    pub fn tune_ore(m: &Machine) -> f64 {
        8.0 * (m.tune as f64)
    }

    #[inline]
    pub fn can_pay_tune(&self, m: &Machine) -> bool {
        self.parts >= Self::tune_cost(m) && self.ore >= Self::tune_ore(m)
    }

    #[inline]
    pub fn scrap_value(m: &Machine) -> f64 {
        (m.spec().cost * if m.build_left > 0.0 { 1.0 } else { 0.5 }).floor()
            + m.next.map_or(0.0, |n| n.paid)
    }

    #[inline]
    pub fn idea_cost(&self) -> f64 {
        90.0 + 22.0 * (self.ideas.len() as f64)
    }

    #[inline]
    pub fn idea_ready(&self) -> bool {
        !self.idea_pool.is_empty() && self.idea >= self.idea_cost() && self.has_running(MachType::Lab)
    }

    #[inline]
    pub fn can_deal(&self, d: &Deal) -> bool {
        self.good_amount(d.give_good) >= d.give_amt
    }

    #[inline]
    pub fn ship_down(&self) -> f64 {
        let Some(s) = self.ship else { return 0.0 };
        let u = (s.t / 2.2).min(((SHIFT_SEC - s.t) / 2.0).max(0.0)).min(1.0);
        1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u)
    }

    /// Who a tap on a machine sends: near, rested, and good at it.
    pub fn best_crew_for(&self, slot_id: u8) -> Option<usize> {
        let m = self.get_machine(slot_id)?;
        let mut best: Option<(usize, f64)> = None;
        for (i, c) in self.crew.iter().enumerate() {
            let free = matches!(c.state, CrewState::Idle | CrewState::Rest);
            if !c.alive || (c.target_slot == Some(slot_id) && !free) {
                continue;
            }
            let tier = if free { 0.0 } else if c.state == CrewState::Overdrive { 100.0 } else { 200.0 };
            let score = tier
                + (c.x - m.x).hypot(c.z - m.z)
                + if c.spec == m.kind { -18.0 } else { 0.0 }
                + (100.0 - c.stamina) * 0.08
                + if c.sick > 0.0 { 12.0 } else { 0.0 };
            if best.map_or(true, |(_, b)| score < b) {
                best = Some((i, score));
            }
        }
        best.map(|(i, _)| i)
    }
}
