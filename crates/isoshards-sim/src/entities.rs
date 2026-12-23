//! The things in a base: machines, land, crew, ships, weather, robots, the cat.

use crate::*;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotState {
    Idle = 0,
    Fly = 1,
    Weld = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteId {
    Machine(u8), // slot_id
    Land(u8), // region
}

#[derive(Clone, Copy, Debug)]
pub struct Bot {
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub state: BotState,
    pub build_timer: f64,
    pub weld_tick: f64,
    pub target: Option<SiteId>,
}

impl Bot {
    pub(crate) fn new(x: f64) -> Self {
        Self {
            x,
            z: 9.0,
            y: 0.75,
            state: BotState::Fly,
            build_timer: 0.0,
            weld_tick: 0.0,
            target: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NextUpgrade {
    pub ty: MachType,
    pub tune: u8, // 0 if upgrade, >= 2 if tune
    pub paid: f64,
    pub left: f64,
    pub total: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Machine {
    pub slot_id: u8,
    pub ty: MachType,
    pub kind: Kind,
    pub x: f64,
    pub z: f64,
    pub rx: f64,
    pub rz: f64,
    pub px: f64,
    pub pz: f64,
    pub wx: f64,
    pub wz: f64,
    pub land: LandId,
    pub stage: u8,
    pub tune: u8, // 1 = base, 2 = improved once, 3 = improved twice
    pub q: u32,
    pub condition: f64,
    pub crop: f64,
    pub shake: f64,
    pub bump: f64,
    pub telegraph: f64,
    pub build_left: f64,
    pub build_total: f64,
    pub build_anim: f64,
    pub running: bool,
    /// What the neighbors do for it: 1 is nothing, 1.25 a quarter more
    pub near: f64,
    pub next: Option<NextUpgrade>,
}

impl Machine {
    #[inline]
    pub fn spec(&self) -> &'static MachSpec {
        self.ty.spec()
    }

    #[inline]
    pub fn needs_crew(&self) -> bool {
        !self.spec().passive
    }

    #[inline]
    pub fn troubled(&self) -> bool {
        self.needs_crew() && self.build_left == 0.0 && (self.telegraph > 0.0 || self.condition < WORN)
    }

    #[inline]
    pub fn work_left(&self) -> f64 {
        if self.build_left > 0.0 {
            self.build_left
        } else if let Some(n) = self.next {
            n.left
        } else {
            0.0
        }
    }

    #[inline]
    pub fn effect(&self) -> f64 {
        if self.build_left > 0.0 || self.condition <= 5.0 {
            0.0
        } else {
            0.35 + 0.65 * self.condition / 100.0
        }
    }

    #[inline]
    pub fn tuned(&self) -> f64 {
        1.0 + 0.35 * ((self.tune as f64) - 1.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LandState {
    pub id: u8, // region
    pub x: f64,
    pub z: f64,
    pub rx: f64,
    pub rz: f64,
    pub build_left: f64,
    pub build_total: f64,
    pub build_anim: f64,
    pub bump: f64,
    pub q: u32,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrewState {
    Idle = 0,
    Walking = 1,
    Service = 2,
    Overdrive = 3,
    Rest = 4,
    Dead = 5,
    Look = 6,
}

#[derive(Clone, Copy, Debug)]
pub struct Crew {
    pub name_id: u8,
    pub spec: Kind,
    pub trait_kind: Trait,
    pub xp: f64,
    pub alone: bool,
    pub sick: f64,
    pub path: [(f64, f64); 4],
    pub path_len: usize,
    pub home: u8,
    pub home_x: f64,
    pub home_z: f64,
    pub x: f64,
    pub z: f64,
    pub hp: f64,
    pub stamina: f64,
    pub alive: bool,
    pub state: CrewState,
    pub target_slot: Option<u8>,
    /// The region they are off to look at
    pub look: Option<u8>,
    pub task_time: f64,
    pub task_dur: f64,
    pub walk_phase: f64,
    pub hop: f64,
    pub hurt_cause_mask: u8, // bit0=air, bit1=water, bit2=food
}

impl Crew {
    #[inline]
    pub fn level(&self) -> u8 {
        let mut lv = 0u8;
        for &n in &LEVELS {
            if self.xp >= n {
                lv += 1;
            }
        }
        lv
    }

    #[inline]
    pub fn name(&self) -> &'static str {
        crew_def_name(self.name_id)
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipKind {
    Supply = 0,
    Crew = 1,
    Trader = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct Ship {
    pub kind: ShipKind,
    pub t: f64,
    pub picks: u8,
    pub cargo: [CargoId; 4],
    pub cargo_len: usize,
    pub crew: [CrewDef; 2],
    pub crew_len: usize,
    pub deals: [Deal; 3],
    pub deals_len: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct WeatherState {
    pub id: WeatherId,
    pub left: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct NextWeather {
    pub id: WeatherId,
    pub at: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct DropRock {
    pub id: u32, // numeric part of `'drop' + id`
    pub x: f64,
    pub z: f64,
    pub y: f64,
    pub life: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Cat {
    pub x: f64,
    pub z: f64,
    pub tx: f64,
    pub tz: f64,
    pub wait: f64,
    pub hop: f64,
}

/// What goes into the story at the end
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tale {
    Land = 0,  // terrain
    Joined = 1, // crew
    Died = 2,  // crew
    Storm = 3,
    Beacon = 4,
    Lit = 5,
    Strong = 6, // machine
    Cat = 7,
    Landed = 8,
    /// A supply ship came when something had run out
    Saved = 9,
    Big = 10, // wishes kept
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub day: u32,
    pub tale: u8,
    pub what: u8,
}
pub const MAX_NOTES: usize = 64;
