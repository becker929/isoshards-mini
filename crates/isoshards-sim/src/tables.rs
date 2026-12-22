//! Every price, number and list in the game. Change the balance here.

pub const GRID_SIZE: usize = 19;
pub const SHIFT_SEC: f64 = 20.0;
pub const DAY_SHIFTS: u32 = 3;
pub const CYCLE: u32 = 12;
pub const SUPPLY_AT: [u32; 2] = [3, 9];
pub const CREW_AT: [u32; 1] = [10];
pub const POST_AT: u32 = 6;
pub const BEACON_STAGES: u8 = 4;

pub const PARTS_POS: (f64, f64) = (3.3, 6.7);
pub const BOT_DOCK: (f64, f64) = (1.4, 7.4);
pub const SHIP_POS: (f64, f64) = (0.2, 0.2);

pub const LOW_PWR: f64 = 12.0;
pub const LOW_H2O: f64 = 12.0;
pub const LOW_O2: f64 = 20.0;
pub const LOW_BIO: f64 = 15.0;

/// Below this condition a machine needs help.
pub const WORN: f64 = 55.0;

pub const LEVELS: [f64; 3] = [55.0, 170.0, 400.0];

pub const MAX_MACHINES: usize = 24;
pub const MAX_LANDS: usize = 6;
pub const MAX_CREW: usize = 20;
pub const MAX_DROPS: usize = 6;
pub const MAX_EVENTS: usize = 128;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Pwr = 0,
    H2o = 1,
    O2 = 2,
    Bio = 3,
    Work = 4,
    Home = 5,
    Hab = 6,
}

pub const STOCK_KINDS: [Kind; 4] = [Kind::Pwr, Kind::H2o, Kind::O2, Kind::Bio];

impl Kind {
    #[inline]
    pub fn low_threshold(self) -> f64 {
        match self {
            Kind::Pwr => LOW_PWR,
            Kind::H2o => LOW_H2O,
            Kind::O2 => LOW_O2,
            Kind::Bio => LOW_BIO,
            _ => 0.0,
        }
    }

    #[inline]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Pwr => "pwr",
            Kind::H2o => "h2o",
            Kind::O2 => "o2",
            Kind::Bio => "bio",
            Kind::Work => "work",
            Kind::Home => "home",
            Kind::Hab => "hab",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Good {
    Parts = 0,
    H2o = 1,
    Bio = 2,
    Pwr = 3,
    O2 = 4,
    Ore = 5,
    Idea = 6,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LandId {
    Ice = 0,
    Meadow = 1,
    Ridge = 2,
    Crater = 3,
    Spring = 4,
    Hill = 5,
}

pub const ALL_LANDS: [LandId; 6] = [
    LandId::Ice,
    LandId::Meadow,
    LandId::Ridge,
    LandId::Crater,
    LandId::Spring,
    LandId::Hill,
];

impl LandId {
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(LandId::Ice),
            1 => Some(LandId::Meadow),
            2 => Some(LandId::Ridge),
            3 => Some(LandId::Crater),
            4 => Some(LandId::Spring),
            5 => Some(LandId::Hill),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "ice" => Some(LandId::Ice),
            "meadow" => Some(LandId::Meadow),
            "ridge" => Some(LandId::Ridge),
            "crater" => Some(LandId::Crater),
            "spring" => Some(LandId::Spring),
            "hill" => Some(LandId::Hill),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LandId::Ice => "ice",
            LandId::Meadow => "meadow",
            LandId::Ridge => "ridge",
            LandId::Crater => "crater",
            LandId::Spring => "spring",
            LandId::Hill => "hill",
        }
    }

    pub fn spec(self) -> &'static LandSpec {
        &LAND_SPECS[self as usize]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LandSpec {
    pub id: LandId,
    pub name: &'static str,
    pub cost: f64,
    pub shifts: u8,
    pub needs: usize,
    pub box_rect: [f64; 4], // [a, b, c, d]
    pub near: (f64, f64),
    pub far: (f64, f64),
    pub x: f64,
    pub z: f64,
}

pub const LAND_SPECS: [LandSpec; 6] = [
    LandSpec {
        id: LandId::Ice,
        name: "Ice field",
        cost: 26.0,
        shifts: 2,
        needs: 0,
        box_rect: [-12.4, 3.4, -2.6, 13.2],
        near: (-0.2, 6.0),
        far: (-3.0, 6.0),
        x: (-12.4 + -2.6) / 2.0,
        z: (3.4 + 13.2) / 2.0,
    },
    LandSpec {
        id: LandId::Meadow,
        name: "Meadow",
        cost: 28.0,
        shifts: 2,
        needs: 0,
        box_rect: [4.4, 20.6, 14.2, 30.4],
        near: (11.8, 18.2),
        far: (11.8, 21.0),
        x: (4.4 + 14.2) / 2.0,
        z: (20.6 + 30.4) / 2.0,
    },
    LandSpec {
        id: LandId::Ridge,
        name: "Sunny ridge",
        cost: 32.0,
        shifts: 2,
        needs: 0,
        box_rect: [3.4, -12.4, 13.2, -2.6],
        near: (6.2, -0.2),
        far: (6.2, -3.0),
        x: (3.4 + 13.2) / 2.0,
        z: (-12.4 + -2.6) / 2.0,
    },
    LandSpec {
        id: LandId::Crater,
        name: "Crater",
        cost: 34.0,
        shifts: 2,
        needs: 0,
        box_rect: [20.6, 4.4, 30.4, 14.2],
        near: (18.2, 11.8),
        far: (21.0, 11.8),
        x: (20.6 + 30.4) / 2.0,
        z: (4.4 + 14.2) / 2.0,
    },
    LandSpec {
        id: LandId::Spring,
        name: "Hot spring",
        cost: 40.0,
        shifts: 3,
        needs: 0,
        box_rect: [20.4, 20.4, 30.2, 30.2],
        near: (16.6, 16.6),
        far: (21.4, 21.4),
        x: (20.4 + 30.2) / 2.0,
        z: (20.4 + 30.2) / 2.0,
    },
    LandSpec {
        id: LandId::Hill,
        name: "Lookout hill",
        cost: 60.0,
        shifts: 3,
        needs: 3,
        box_rect: [21.2, -10.4, 30.4, -0.6],
        near: (17.0, 4.0),
        far: (22.0, -1.2),
        x: (21.2 + 30.4) / 2.0,
        z: (-10.4 + -0.6) / 2.0,
    },
];

/// Exact 36 machine types in JS `TYPES` declaration order.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MachType {
    Hab = 0,
    Solar = 1,
    Battery = 2,
    Reactor = 3,
    Wind = 4,
    Bank = 5,
    Suntower = 6,
    Steam = 7,
    Filter = 8,
    Still = 9,
    Dew = 10,
    Tower = 11,
    Drill = 12,
    Maker = 13,
    Algae = 14,
    Airtank = 15,
    Moss = 16,
    Planter = 17,
    Greenhouse = 18,
    Pantry = 19,
    Pond = 20,
    Kitchen = 21,
    Orchard = 22,
    Lab = 23,
    Shop = 24,
    Mine = 25,
    Dock = 26,
    Robots = 27,
    Rod = 28,
    Post = 29,
    Scope = 30,
    Bunks = 31,
    Lounge = 32,
    Clinic = 33,
    School = 34,
    Beacon = 35,
}

pub const NUM_MACH_TYPES: usize = 36;

impl MachType {
    pub fn from_u8(v: u8) -> Option<Self> {
        if (v as usize) < NUM_MACH_TYPES {
            // SAFETY: MachType is repr(u8) with contiguous discriminants 0..36.
            Some(unsafe { core::mem::transmute::<u8, MachType>(v) })
        } else {
            None
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "hab" => Some(Self::Hab),
            "solar" => Some(Self::Solar),
            "battery" => Some(Self::Battery),
            "reactor" => Some(Self::Reactor),
            "wind" => Some(Self::Wind),
            "bank" => Some(Self::Bank),
            "suntower" => Some(Self::Suntower),
            "steam" => Some(Self::Steam),
            "filter" => Some(Self::Filter),
            "still" => Some(Self::Still),
            "dew" => Some(Self::Dew),
            "tower" => Some(Self::Tower),
            "drill" => Some(Self::Drill),
            "maker" => Some(Self::Maker),
            "algae" => Some(Self::Algae),
            "airtank" => Some(Self::Airtank),
            "moss" => Some(Self::Moss),
            "planter" => Some(Self::Planter),
            "greenhouse" => Some(Self::Greenhouse),
            "pantry" => Some(Self::Pantry),
            "pond" => Some(Self::Pond),
            "kitchen" => Some(Self::Kitchen),
            "orchard" => Some(Self::Orchard),
            "lab" => Some(Self::Lab),
            "shop" => Some(Self::Shop),
            "mine" => Some(Self::Mine),
            "dock" => Some(Self::Dock),
            "robots" => Some(Self::Robots),
            "rod" => Some(Self::Rod),
            "post" => Some(Self::Post),
            "scope" => Some(Self::Scope),
            "bunks" => Some(Self::Bunks),
            "lounge" => Some(Self::Lounge),
            "clinic" => Some(Self::Clinic),
            "school" => Some(Self::School),
            "beacon" => Some(Self::Beacon),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        MACH_SPECS[self as usize].id
    }

    #[inline]
    pub fn spec(self) -> &'static MachSpec {
        &MACH_SPECS[self as usize]
    }

    #[inline]
    pub fn upgrade_target(self) -> Option<MachType> {
        match self {
            MachType::Solar => Some(MachType::Reactor),
            MachType::Battery => Some(MachType::Bank),
            MachType::Filter => Some(MachType::Still),
            MachType::Maker => Some(MachType::Algae),
            MachType::Planter => Some(MachType::Greenhouse),
            _ => None,
        }
    }

    /// The cheap machine that `self` replaces.
    pub fn upgraded_from(self) -> Option<MachType> {
        [Self::Solar, Self::Battery, Self::Filter, Self::Maker, Self::Planter]
            .into_iter()
            .find(|m| m.upgrade_target() == Some(self))
    }

    #[inline]
    pub fn required_idea(self) -> Option<IdeaId> {
        match self {
            MachType::Wind => Some(IdeaId::Wind),
            MachType::Bank => Some(IdeaId::Bank),
            MachType::Moss => Some(IdeaId::Moss),
            MachType::Pond => Some(IdeaId::Pond),
            MachType::Kitchen => Some(IdeaId::Kitchen),
            MachType::Dock => Some(IdeaId::Dock),
            MachType::Robots => Some(IdeaId::Robots),
            MachType::Rod => Some(IdeaId::Rod),
            MachType::Post => Some(IdeaId::Post),
            MachType::Scope => Some(IdeaId::Scope),
            MachType::Clinic => Some(IdeaId::Clinic),
            MachType::School => Some(IdeaId::School),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MachSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub cost: f64,
    pub shifts: u8,
    pub passive: bool,
    pub one: bool,
    pub sun: bool,
    pub night: bool,
    pub wind: bool,
    pub idea: bool,
    pub land: Option<LandId>,
    pub wear: f64,
    pub out: f64,
    pub keeps: f64,
    pub raw: f64,
    pub grow: f64,
    pub crop: f64,
    pub feed: f64,
    pub think: f64,
    pub shop: f64,
    pub dig: f64,
    pub power: f64,
    pub water: f64,
    pub mood: f64,
    pub store_pwr: f64,
    pub store_h2o: f64,
    pub store_o2: f64,
    pub store_bio: f64,
}

const DEFAULT_SPEC: MachSpec = MachSpec {
    id: "",
    name: "",
    kind: Kind::Hab,
    cost: 0.0,
    shifts: 0,
    passive: false,
    one: false,
    sun: false,
    night: false,
    wind: false,
    idea: false,
    land: None,
    wear: 0.0,
    out: 0.0,
    keeps: 0.0,
    raw: 0.0,
    grow: 0.0,
    crop: 0.0,
    feed: 0.0,
    think: 0.0,
    shop: 0.0,
    dig: 0.0,
    power: 0.0,
    water: 0.0,
    mood: 0.0,
    store_pwr: 0.0,
    store_h2o: 0.0,
    store_o2: 0.0,
    store_bio: 0.0,
};

pub const MACH_SPECS: [MachSpec; NUM_MACH_TYPES] = [
    MachSpec { id: "hab", name: "Habitat", kind: Kind::Hab, passive: true, ..DEFAULT_SPEC },
    MachSpec { id: "solar", name: "Solar panels", kind: Kind::Pwr, cost: 12.0, shifts: 1, wear: 0.6, out: 4.2, sun: true, ..DEFAULT_SPEC },
    MachSpec { id: "battery", name: "Battery", kind: Kind::Pwr, cost: 10.0, shifts: 1, passive: true, store_pwr: 80.0, ..DEFAULT_SPEC },
    MachSpec { id: "reactor", name: "Reactor", kind: Kind::Pwr, cost: 40.0, shifts: 3, wear: 0.95, out: 6.5, water: 0.05, ..DEFAULT_SPEC },
    MachSpec { id: "wind", name: "Windmill", kind: Kind::Pwr, cost: 20.0, shifts: 1, wear: 0.8, out: 3.0, wind: true, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "bank", name: "Power bank", kind: Kind::Pwr, cost: 30.0, shifts: 2, passive: true, store_pwr: 260.0, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "suntower", name: "Sun tower", kind: Kind::Pwr, cost: 50.0, shifts: 3, wear: 0.9, out: 7.0, sun: true, land: Some(LandId::Ridge), ..DEFAULT_SPEC },
    MachSpec { id: "steam", name: "Steam plant", kind: Kind::Pwr, cost: 34.0, shifts: 2, wear: 0.6, out: 5.5, land: Some(LandId::Spring), ..DEFAULT_SPEC },
    MachSpec { id: "filter", name: "Filter", kind: Kind::H2o, cost: 12.0, shifts: 1, wear: 0.8, out: 1.15, keeps: 0.82, power: 0.5, ..DEFAULT_SPEC },
    MachSpec { id: "still", name: "Still", kind: Kind::H2o, cost: 36.0, shifts: 2, wear: 0.7, out: 3.0, keeps: 0.98, power: 1.5, ..DEFAULT_SPEC },
    MachSpec { id: "dew", name: "Dew net", kind: Kind::H2o, cost: 14.0, shifts: 1, passive: true, raw: 0.8, night: true, ..DEFAULT_SPEC },
    MachSpec { id: "tower", name: "Water tower", kind: Kind::H2o, cost: 14.0, shifts: 1, passive: true, store_h2o: 60.0, ..DEFAULT_SPEC },
    MachSpec { id: "drill", name: "Ice drill", kind: Kind::H2o, cost: 34.0, shifts: 2, wear: 0.9, raw: 0.75, power: 1.2, land: Some(LandId::Ice), ..DEFAULT_SPEC },
    MachSpec { id: "maker", name: "Air maker", kind: Kind::O2, cost: 12.0, shifts: 1, wear: 0.9, out: 1.35, water: 0.3, power: 0.8, ..DEFAULT_SPEC },
    MachSpec { id: "algae", name: "Algae tank", kind: Kind::O2, cost: 38.0, shifts: 2, wear: 0.7, out: 2.8, water: 0.42, power: 1.0, ..DEFAULT_SPEC },
    MachSpec { id: "airtank", name: "Air tank", kind: Kind::O2, cost: 12.0, shifts: 1, passive: true, store_o2: 60.0, ..DEFAULT_SPEC },
    MachSpec { id: "moss", name: "Moss wall", kind: Kind::O2, cost: 16.0, shifts: 1, passive: true, out: 0.45, water: 0.05, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "planter", name: "Planter", kind: Kind::Bio, cost: 12.0, shifts: 1, wear: 0.6, grow: 2.0, crop: 40.0, sun: true, water: 0.14, ..DEFAULT_SPEC },
    MachSpec { id: "greenhouse", name: "Greenhouse", kind: Kind::Bio, cost: 40.0, shifts: 3, wear: 0.8, grow: 1.7, crop: 75.0, water: 0.24, power: 1.1, ..DEFAULT_SPEC },
    MachSpec { id: "pantry", name: "Pantry", kind: Kind::Bio, cost: 12.0, shifts: 1, passive: true, store_bio: 60.0, ..DEFAULT_SPEC },
    MachSpec { id: "pond", name: "Fish pond", kind: Kind::Bio, cost: 30.0, shifts: 2, wear: 0.6, feed: 0.9, water: 0.2, power: 0.3, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "kitchen", name: "Kitchen", kind: Kind::Bio, cost: 26.0, shifts: 2, passive: true, one: true, power: 0.8, mood: 8.0, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "orchard", name: "Orchard", kind: Kind::Bio, cost: 36.0, shifts: 3, wear: 0.4, grow: 1.1, crop: 90.0, water: 0.1, mood: 8.0, land: Some(LandId::Meadow), ..DEFAULT_SPEC },
    MachSpec { id: "lab", name: "Lab", kind: Kind::Work, cost: 20.0, shifts: 1, wear: 0.5, think: 1.3, power: 0.6, one: true, ..DEFAULT_SPEC },
    MachSpec { id: "shop", name: "Workshop", kind: Kind::Work, cost: 22.0, shifts: 1, wear: 0.7, shop: 0.25, power: 0.8, ..DEFAULT_SPEC },
    MachSpec { id: "mine", name: "Mine", kind: Kind::Work, cost: 24.0, shifts: 2, wear: 1.0, dig: 0.22, power: 0.5, land: Some(LandId::Crater), ..DEFAULT_SPEC },
    MachSpec { id: "dock", name: "Drone dock", kind: Kind::Work, cost: 40.0, shifts: 2, passive: true, one: true, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "robots", name: "Robot shed", kind: Kind::Work, cost: 46.0, shifts: 3, passive: true, one: true, power: 1.0, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "rod", name: "Lightning rod", kind: Kind::Work, cost: 14.0, shifts: 1, passive: true, one: true, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "post", name: "Trading post", kind: Kind::Work, cost: 24.0, shifts: 2, passive: true, one: true, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "scope", name: "Star scope", kind: Kind::Work, cost: 26.0, shifts: 2, passive: true, one: true, power: 0.3, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "bunks", name: "Bunk house", kind: Kind::Home, cost: 18.0, shifts: 1, passive: true, ..DEFAULT_SPEC },
    MachSpec { id: "lounge", name: "Lounge", kind: Kind::Home, cost: 16.0, shifts: 1, passive: true, one: true, power: 0.3, mood: 18.0, ..DEFAULT_SPEC },
    MachSpec { id: "clinic", name: "Clinic", kind: Kind::Home, cost: 24.0, shifts: 2, passive: true, one: true, power: 0.4, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "school", name: "School", kind: Kind::Home, cost: 26.0, shifts: 2, passive: true, one: true, power: 0.3, idea: true, ..DEFAULT_SPEC },
    MachSpec { id: "beacon", name: "Beacon", kind: Kind::Home, cost: 60.0, shifts: 3, passive: true, one: true, power: 0.8, land: Some(LandId::Hill), ..DEFAULT_SPEC },
];

/// Slot indices: 0..23 are the 23 buildable `SLOTS` in exact JS order; 23 is `HAB`.
pub const NUM_BUILD_SLOTS: usize = 23;
pub const HAB_SLOT: u8 = 23;

#[derive(Clone, Copy, Debug)]
pub struct SlotSpec {
    pub id: u8,
    pub name: &'static str,
    pub x: f64,
    pub z: f64,
    pub rx: f64,
    pub rz: f64,
    pub land: Option<LandId>,
    pub px: f64,
    pub pz: f64,
    pub wx: f64,
    pub wz: f64,
}

const fn deck_slot(id: u8, name: &'static str, x: f64, z: f64, px: f64, pz: f64, wx: f64, wz: f64) -> SlotSpec {
    SlotSpec { id, name, x, z, rx: 0.94, rz: 0.94, land: None, px, pz, wx, wz }
}

const fn land_slot(id: u8, name: &'static str, x: f64, z: f64, land: LandId) -> SlotSpec {
    SlotSpec {
        id,
        name,
        x,
        z,
        rx: 0.94,
        rz: 0.94,
        land: Some(land),
        px: x,
        pz: z + 1.06,
        wx: x,
        wz: z + 1.74,
    }
}

pub const SLOTS: [SlotSpec; 24] = [
    // 7 deck slots
    deck_slot(0, "east", 14.0, 9.0, 12.94, 9.15, 12.25, 9.15),
    deck_slot(1, "west", 3.5, 3.5, 3.5, 4.56, 3.5, 5.24),
    deck_slot(2, "north", 9.0, 3.5, 9.0, 4.56, 9.0, 5.24),
    deck_slot(3, "mid", 9.0, 9.5, 9.0, 10.56, 9.0, 11.24),
    deck_slot(4, "far", 14.5, 3.5, 14.5, 4.56, 14.5, 5.24),
    deck_slot(5, "south", 9.0, 15.0, 9.0, 13.94, 9.0, 13.26),
    deck_slot(6, "corner", 14.5, 15.0, 13.44, 15.0, 12.76, 15.0),
    // 16 land slots
    land_slot(7, "ice1", -9.8, 5.8, LandId::Ice),
    land_slot(8, "ice2", -5.0, 5.8, LandId::Ice),
    land_slot(9, "ice3", -9.8, 10.4, LandId::Ice),
    land_slot(10, "meadow1", 7.0, 23.2, LandId::Meadow),
    land_slot(11, "meadow2", 11.8, 23.2, LandId::Meadow),
    land_slot(12, "meadow3", 7.0, 27.8, LandId::Meadow),
    land_slot(13, "ridge1", 5.8, -9.8, LandId::Ridge),
    land_slot(14, "ridge2", 10.6, -9.8, LandId::Ridge),
    land_slot(15, "ridge3", 5.8, -5.2, LandId::Ridge),
    land_slot(16, "crater1", 23.2, 6.8, LandId::Crater),
    land_slot(17, "crater2", 27.8, 6.8, LandId::Crater),
    land_slot(18, "crater3", 23.2, 11.4, LandId::Crater),
    land_slot(19, "spring1", 27.4, 22.8, LandId::Spring),
    land_slot(20, "spring2", 22.9, 25.4, LandId::Spring),
    land_slot(21, "spring3", 23.1, 28.2, LandId::Spring),
    land_slot(22, "hill1", 25.6, -4.8, LandId::Hill),
    // HAB
    SlotSpec {
        id: 23,
        name: "hab",
        x: 3.5,
        z: 9.0,
        rx: 1.42,
        rz: 0.92,
        land: None,
        px: 3.5,
        pz: 10.02,
        wx: 3.5,
        wz: 11.4,
    },
];

pub fn slot_from_str(s: &str) -> Option<u8> {
    for sl in &SLOTS {
        if sl.name == s {
            return Some(sl.id);
        }
    }
    None
}

pub const INTRO: [(MachType, u8); 5] = [
    (MachType::Hab, HAB_SLOT),
    (MachType::Solar, 0),   // east
    (MachType::Filter, 1),  // west
    (MachType::Maker, 2),   // north
    (MachType::Planter, 3), // mid
];

pub const HOMES: [(f64, f64); 15] = [
    (1.8, 11.5),
    (3.5, 11.5),
    (5.2, 11.5),
    (1.8, 12.9),
    (3.5, 12.9),
    (5.2, 12.9),
    (2.4, 14.2),
    (4.1, 14.2),
    (5.8, 14.2),
    (6.7, 11.7),
    (6.8, 13.1),
    (4.9, 15.4),
    (6.6, 15.4),
    (6.9, 16.6),
    (8.1, 17.2),
];

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    Quick = 0,
    Handy = 1,
    Sturdy = 2,
    Sleeper = 3,
    Cheer = 4,
    Owl = 5,
    Small = 6,
    Lucky = 7,
}

#[derive(Clone, Copy, Debug)]
pub struct CrewDef {
    pub id: u8,
    pub name: &'static str,
    pub spec: Kind,
    pub trait_kind: Trait,
}

pub const FIRST_CREW: [CrewDef; 3] = [
    CrewDef { id: 0, name: "Maya", spec: Kind::O2, trait_kind: Trait::Quick },
    CrewDef { id: 1, name: "Sora", spec: Kind::Bio, trait_kind: Trait::Cheer },
    CrewDef { id: 2, name: "Leo", spec: Kind::Pwr, trait_kind: Trait::Handy },
];

pub const ROSTER: [CrewDef; 16] = [
    CrewDef { id: 3, name: "Tavi", spec: Kind::H2o, trait_kind: Trait::Sturdy },
    CrewDef { id: 4, name: "Nora", spec: Kind::Bio, trait_kind: Trait::Small },
    CrewDef { id: 5, name: "Kael", spec: Kind::Pwr, trait_kind: Trait::Owl },
    CrewDef { id: 6, name: "Iris", spec: Kind::O2, trait_kind: Trait::Handy },
    CrewDef { id: 7, name: "Juno", spec: Kind::Work, trait_kind: Trait::Quick },
    CrewDef { id: 8, name: "Omar", spec: Kind::Bio, trait_kind: Trait::Sleeper },
    CrewDef { id: 9, name: "Wren", spec: Kind::Pwr, trait_kind: Trait::Lucky },
    CrewDef { id: 10, name: "Ezra", spec: Kind::O2, trait_kind: Trait::Cheer },
    CrewDef { id: 11, name: "Lena", spec: Kind::H2o, trait_kind: Trait::Quick },
    CrewDef { id: 12, name: "Pax", spec: Kind::Work, trait_kind: Trait::Handy },
    CrewDef { id: 13, name: "Bo", spec: Kind::H2o, trait_kind: Trait::Owl },
    CrewDef { id: 14, name: "Mika", spec: Kind::Bio, trait_kind: Trait::Sturdy },
    CrewDef { id: 15, name: "Ravi", spec: Kind::Work, trait_kind: Trait::Small },
    CrewDef { id: 16, name: "Ines", spec: Kind::Pwr, trait_kind: Trait::Sleeper },
    CrewDef { id: 17, name: "Otis", spec: Kind::O2, trait_kind: Trait::Lucky },
    CrewDef { id: 18, name: "Yuki", spec: Kind::Work, trait_kind: Trait::Cheer },
];

pub fn crew_def_name(id: u8) -> &'static str {
    if (id as usize) < FIRST_CREW.len() {
        FIRST_CREW[id as usize].name
    } else {
        ROSTER[(id as usize) - FIRST_CREW.len()].name
    }
}

/// Supply cargo & extras combined into one enum for `take_cargo`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CargoId {
    Parts = 0,
    H2o = 1,
    Bio = 2,
    Tools = 3,
    Seeds = 4,
    Treats = 5,
    Cells = 6,
    Books = 7,
    Cat = 8,
}

pub const EXTRAS_ORDER: [CargoId; 6] = [
    CargoId::Tools,
    CargoId::Seeds,
    CargoId::Treats,
    CargoId::Cells,
    CargoId::Books,
    CargoId::Cat,
];

impl CargoId {
    /// What a plain crate holds. The other crates do something instead.
    pub fn give(self) -> Option<(Good, f64)> {
        match self {
            CargoId::Parts => Some((Good::Parts, 24.0)),
            CargoId::H2o => Some((Good::H2o, 50.0)),
            CargoId::Bio => Some((Good::Bio, 45.0)),
            CargoId::Cells => Some((Good::Pwr, 120.0)),
            _ => None,
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Parts),
            1 => Some(Self::H2o),
            2 => Some(Self::Bio),
            3 => Some(Self::Tools),
            4 => Some(Self::Seeds),
            5 => Some(Self::Treats),
            6 => Some(Self::Cells),
            7 => Some(Self::Books),
            8 => Some(Self::Cat),
            _ => None,
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "parts" => Some(Self::Parts),
            "h2o" => Some(Self::H2o),
            "bio" => Some(Self::Bio),
            "tools" => Some(Self::Tools),
            "seeds" => Some(Self::Seeds),
            "treats" => Some(Self::Treats),
            "cells" => Some(Self::Cells),
            "books" => Some(Self::Books),
            "cat" => Some(Self::Cat),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Parts => "parts",
            Self::H2o => "h2o",
            Self::Bio => "bio",
            Self::Tools => "tools",
            Self::Seeds => "seeds",
            Self::Treats => "treats",
            Self::Cells => "cells",
            Self::Books => "books",
            Self::Cat => "cat",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deal {
    pub give_good: Good,
    pub give_amt: f64,
    pub get_good: Good,
    pub get_amt: f64,
}

pub const DEALS: [Deal; 7] = [
    Deal { give_good: Good::Bio, give_amt: 35.0, get_good: Good::Parts, get_amt: 20.0 },
    Deal { give_good: Good::H2o, give_amt: 35.0, get_good: Good::Parts, get_amt: 20.0 },
    Deal { give_good: Good::Parts, give_amt: 14.0, get_good: Good::Bio, get_amt: 45.0 },
    Deal { give_good: Good::Parts, give_amt: 14.0, get_good: Good::H2o, get_amt: 50.0 },
    Deal { give_good: Good::Ore, give_amt: 16.0, get_good: Good::Parts, get_amt: 24.0 },
    Deal { give_good: Good::Pwr, give_amt: 70.0, get_good: Good::Parts, get_amt: 16.0 },
    Deal { give_good: Good::Parts, give_amt: 20.0, get_good: Good::Idea, get_amt: 90.0 },
];

/// Exact 22 ideas in JS `IDEAS` order.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdeaId {
    Wind = 0,
    Bank = 1,
    Moss = 2,
    Pond = 3,
    Kitchen = 4,
    Dock = 5,
    Robots = 6,
    Rod = 7,
    Post = 8,
    Scope = 9,
    Clinic = 10,
    School = 11,
    Panels = 12,
    Walls = 13,
    Showers = 14,
    Breath = 15,
    Soil = 16,
    Boots = 17,
    Hands = 18,
    Hold = 19,
    Alarm = 20,
    Pillows = 21,
}

pub const ALL_IDEAS: [IdeaId; 22] = [
    IdeaId::Wind,
    IdeaId::Bank,
    IdeaId::Moss,
    IdeaId::Pond,
    IdeaId::Kitchen,
    IdeaId::Dock,
    IdeaId::Robots,
    IdeaId::Rod,
    IdeaId::Post,
    IdeaId::Scope,
    IdeaId::Clinic,
    IdeaId::School,
    IdeaId::Panels,
    IdeaId::Walls,
    IdeaId::Showers,
    IdeaId::Breath,
    IdeaId::Soil,
    IdeaId::Boots,
    IdeaId::Hands,
    IdeaId::Hold,
    IdeaId::Alarm,
    IdeaId::Pillows,
];

impl IdeaId {
    pub fn from_u8(v: u8) -> Option<Self> {
        if (v as usize) < ALL_IDEAS.len() {
            Some(ALL_IDEAS[v as usize])
        } else {
            None
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "wind" => Some(Self::Wind),
            "bank" => Some(Self::Bank),
            "moss" => Some(Self::Moss),
            "pond" => Some(Self::Pond),
            "kitchen" => Some(Self::Kitchen),
            "dock" => Some(Self::Dock),
            "robots" => Some(Self::Robots),
            "rod" => Some(Self::Rod),
            "post" => Some(Self::Post),
            "scope" => Some(Self::Scope),
            "clinic" => Some(Self::Clinic),
            "school" => Some(Self::School),
            "panels" => Some(Self::Panels),
            "walls" => Some(Self::Walls),
            "showers" => Some(Self::Showers),
            "breath" => Some(Self::Breath),
            "soil" => Some(Self::Soil),
            "boots" => Some(Self::Boots),
            "hands" => Some(Self::Hands),
            "hold" => Some(Self::Hold),
            "alarm" => Some(Self::Alarm),
            "pillows" => Some(Self::Pillows),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wind => "wind",
            Self::Bank => "bank",
            Self::Moss => "moss",
            Self::Pond => "pond",
            Self::Kitchen => "kitchen",
            Self::Dock => "dock",
            Self::Robots => "robots",
            Self::Rod => "rod",
            Self::Post => "post",
            Self::Scope => "scope",
            Self::Clinic => "clinic",
            Self::School => "school",
            Self::Panels => "panels",
            Self::Walls => "walls",
            Self::Showers => "showers",
            Self::Breath => "breath",
            Self::Soil => "soil",
            Self::Boots => "boots",
            Self::Hands => "hands",
            Self::Hold => "hold",
            Self::Alarm => "alarm",
            Self::Pillows => "pillows",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeatherId {
    Storm = 0,
    Cold = 1,
    Bright = 2,
    Rocks = 3,
    Bug = 4,
    Trader = 5,
}

impl WeatherId {
    #[inline]
    pub fn shifts(self) -> u8 {
        match self {
            Self::Storm | Self::Rocks => 1,
            Self::Cold | Self::Bright => 2,
            Self::Bug | Self::Trader => 0,
        }
    }
}

pub const WEATHER_BAG: [WeatherId; 8] = [
    WeatherId::Storm,
    WeatherId::Bright,
    WeatherId::Rocks,
    WeatherId::Cold,
    WeatherId::Trader,
    WeatherId::Bug,
    WeatherId::Rocks,
    WeatherId::Storm,
];

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalId {
    Save = 0,
    Build = 1,
    Land1 = 2,
    Lab = 3,
    Swap = 4,
    Four = 5,
    Idea1 = 6,
    Learn = 7,
    Special = 8,
    Mood = 9,
    Day10 = 10,
    Land3 = 11,
    Ore = 12,
    Storm = 13,
    Six = 14,
    Twelve = 15,
    Idea6 = 16,
    Hill = 17,
    Day20 = 18,
    Beacon = 19,
    Expert = 20,
    Nine = 21,
    Win = 22,
    Land6 = 23,
    Day40 = 24,
}

pub const GOALS: [(GoalId, f64); 25] = [
    (GoalId::Save, 4.0),
    (GoalId::Build, 6.0),
    (GoalId::Land1, 10.0),
    (GoalId::Lab, 8.0),
    (GoalId::Swap, 8.0),
    (GoalId::Four, 8.0),
    (GoalId::Idea1, 10.0),
    (GoalId::Learn, 8.0),
    (GoalId::Special, 12.0),
    (GoalId::Mood, 10.0),
    (GoalId::Day10, 12.0),
    (GoalId::Land3, 14.0),
    (GoalId::Ore, 12.0),
    (GoalId::Storm, 12.0),
    (GoalId::Six, 12.0),
    (GoalId::Twelve, 16.0),
    (GoalId::Idea6, 16.0),
    (GoalId::Hill, 16.0),
    (GoalId::Day20, 20.0),
    (GoalId::Beacon, 20.0),
    (GoalId::Expert, 16.0),
    (GoalId::Nine, 20.0),
    (GoalId::Win, 30.0),
    (GoalId::Land6, 30.0),
    (GoalId::Day40, 40.0),
];
