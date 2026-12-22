//! What the rules tell the page: sounds, sparks, words, news.

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    Tap = 0,
    Dispatch = 1,
    Weld = 2,
    Repair = 3,
    Defuse = 4,
    Build = 5,
    Crate = 6,
    Full = 7,
    Warn = 8,
    Fault = 9,
    Eclipse = 10,
    Dawn = 11,
    Death = 12,
}

impl Sound {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tap => "tap",
            Self::Dispatch => "dispatch",
            Self::Weld => "weld",
            Self::Repair => "repair",
            Self::Defuse => "defuse",
            Self::Build => "build",
            Self::Crate => "crate",
            Self::Full => "full",
            Self::Warn => "warn",
            Self::Fault => "fault",
            Self::Eclipse => "eclipse",
            Self::Dawn => "dawn",
            Self::Death => "death",
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathCause {
    None = 0,
    AirAfterPower = 1,
    AirAfterWater = 2,
    Air = 3,
    Water = 4,
    Food = 5,
}

impl DeathCause {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::AirAfterPower,
            2 => Self::AirAfterWater,
            3 => Self::Air,
            4 => Self::Water,
            5 => Self::Food,
            _ => Self::None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::AirAfterPower => "Air ran out after power failed",
            Self::AirAfterWater => "Air ran out after water ran dry",
            Self::Air => "Air ran out",
            Self::Water => "Water ran out",
            Self::Food => "Food ran out",
        }
    }
}

/// Color IDs for UI events (0..6 match `Kind as u8`).
pub const COL_STAR: u8 = 7;
pub const COL_BAD: u8 = 8;
pub const COL_INK: u8 = 9;
pub const COL_GREY: u8 = 10;

/// Compact 6-f64 UI event payload `[kind, a, b, x, y, z]`.
pub const UI_EVENT_STRIDE: usize = 6;
pub const MAX_UI_EVENTS: usize = 512;

pub const UI_PING: f64 = 1.0;
pub const UI_SPARKS: f64 = 2.0;
pub const UI_WORKING: f64 = 3.0;
pub const UI_SOUND: f64 = 4.0;
pub const UI_FLOAT: f64 = 5.0;
pub const UI_SAY: f64 = 6.0;
pub const UI_LATER: f64 = 7.0;
pub const UI_DAY: f64 = 8.0;
pub const UI_SHIFT: f64 = 9.0;
pub const UI_DIED: f64 = 10.0;
pub const UI_LOW: f64 = 11.0;
pub const UI_WON: f64 = 12.0;
pub const UI_OVER: f64 = 13.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimEvent {
    Sound(Sound),
    Day(u32),
    Shift,
    Died(u8), // crew name_id
    Low,
    Won,
    Over,
}
