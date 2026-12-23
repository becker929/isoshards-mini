//! A whole game as a short recording: the seed, and every order with the moment it was given.
//! Play it back through the same rules and you get the same game, to the last digit.
//!
//! Time in a recorded game moves in ticks. The bytes: `HC1`, the seed, then for each entry the
//! ticks since the last one, what it is, and its numbers. `Check` holds a fingerprint of the whole
//! state, so a replay can tell whether it is still the same game.

use crate::*;

/// Seconds in a tick
pub const TICK: f64 = 1.0 / 120.0;
/// Which rules these are: a fingerprint of this crate's source (build.rs)
pub const RULES_ID: &str = env!("RULES_ID");
const MAGIC: [u8; 3] = *b"HC1";
pub const NOBODY: u8 = 255;

/// Everything a player can do. Add new ones at the end of `code` and `from_code`: old recordings
/// hold these numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// The state right now. Not an order.
    Check(u32),
    /// The page was closed here and opened again later
    Reload,
    /// Name id of the crew member waiting to be sent, or NOBODY
    Hold(u8),
    Build(u8, MachType),
    Swap(u8),
    Improve(u8),
    TakeDown(u8),
    Open(u8),
    /// Crew index (NOBODY: whoever is best placed), region
    Look(u8, u8),
    Light,
    /// Crew index, slot
    Send(u8, u8),
    Rest(u8),
    Cargo(CargoId),
    Crew(u8),
    Deal(u8),
    Dismiss,
    Drop(u32),
    Idea(IdeaId),
    PetCat,
    TapCrew(u8),
    Alone(u8),
    KeepGoing,
    /// The speed button. Changes nothing in the rules.
    Speed(u8),
}

impl Order {
    /// Its number, how many numbers follow, and those numbers
    fn code(self) -> (u8, usize, [u32; 2]) {
        let one = |n, a: u8| (n, 1, [u32::from(a), 0]);
        let two = |n, a: u8, b: u8| (n, 2, [u32::from(a), u32::from(b)]);
        match self {
            Order::Check(h) => (0, 1, [h, 0]),
            Order::Reload => (1, 0, [0; 2]),
            Order::Hold(c) => one(2, c),
            Order::Build(s, ty) => two(3, s, ty as u8),
            Order::Swap(s) => one(4, s),
            Order::Improve(s) => one(5, s),
            Order::TakeDown(s) => one(6, s),
            Order::Open(r) => one(7, r),
            Order::Look(c, r) => two(8, c, r),
            Order::Light => (9, 0, [0; 2]),
            Order::Send(c, s) => two(10, c, s),
            Order::Rest(c) => one(11, c),
            Order::Cargo(id) => one(12, id as u8),
            Order::Crew(n) => one(13, n),
            Order::Deal(n) => one(14, n),
            Order::Dismiss => (15, 0, [0; 2]),
            Order::Drop(id) => (16, 1, [id, 0]),
            Order::Idea(id) => one(17, id as u8),
            Order::PetCat => (18, 0, [0; 2]),
            Order::TapCrew(c) => one(19, c),
            Order::Alone(c) => one(20, c),
            Order::KeepGoing => (21, 0, [0; 2]),
            Order::Speed(n) => one(22, n),
        }
    }

    fn from_code(code: u8, next: &mut impl FnMut() -> Option<u32>) -> Option<Self> {
        let mut byte = || u8::try_from(next()?).ok();
        Some(match code {
            0 => Order::Check(next()?),
            1 => Order::Reload,
            2 => Order::Hold(byte()?),
            3 => Order::Build(byte()?, MachType::from_u8(byte()?)?),
            4 => Order::Swap(byte()?),
            5 => Order::Improve(byte()?),
            6 => Order::TakeDown(byte()?),
            7 => Order::Open(byte()?),
            8 => Order::Look(byte()?, byte()?),
            9 => Order::Light,
            10 => Order::Send(byte()?, byte()?),
            11 => Order::Rest(byte()?),
            12 => Order::Cargo(CargoId::from_u8(byte()?)?),
            13 => Order::Crew(byte()?),
            14 => Order::Deal(byte()?),
            15 => Order::Dismiss,
            16 => Order::Drop(next()?),
            17 => Order::Idea(IdeaId::from_u8(byte()?)?),
            18 => Order::PetCat,
            19 => Order::TapCrew(byte()?),
            20 => Order::Alone(byte()?),
            21 => Order::KeepGoing,
            22 => Order::Speed(byte()?),
            _ => return None,
        })
    }
}

impl Game {
    /// Does what the player asked. False: it could not be done.
    pub fn obey(&mut self, order: Order) -> bool {
        let on_land = |s: u8| (s as usize) < NUM_SLOTS;
        match order {
            Order::Build(s, ty) => on_land(s) && self.build(s, ty),
            Order::Swap(s) => self.upgrade_slot(s),
            Order::Improve(s) => self.tune_slot(s),
            Order::TakeDown(s) => self.scrap_slot(s),
            Order::Open(r) => (r as usize) < REGIONS && self.buy_land(r),
            Order::Look(c, r) => {
                let who = if c == NOBODY { self.best_scout(r) } else { Some(c as usize) };
                (r as usize) < REGIONS && who.is_some_and(|c| self.look_at(c, r))
            }
            Order::Light => self.light_beacon(),
            Order::Send(c, s) => self.assign_crew_to_slot(c as usize, s, true),
            Order::Rest(c) => { self.send_home(c as usize); true }
            Order::Cargo(id) => self.take_cargo(id),
            Order::Crew(n) => self.take_crew(n as usize),
            Order::Deal(n) => self.take_deal(n as usize),
            Order::Dismiss => { self.dismiss_ship(); true }
            Order::Drop(id) => self.take_drop(id),
            Order::Idea(id) => self.take_idea(id),
            Order::PetCat => { self.pet_cat(); true }
            Order::TapCrew(c) => { self.tap_crew(c as usize); true }
            Order::Alone(c) => { self.toggle_alone(c as usize); true }
            Order::KeepGoing => { self.keep_going(); true }
            Order::Reload => { let bytes = self.export_save(); self.import_save(&bytes) }
            Order::Check(_) | Order::Hold(_) | Order::Speed(_) => true,
        }
    }

    /// A fingerprint of everything a save holds
    pub fn fingerprint(&self) -> u32 {
        self.export_save().iter().fold(0x811c_9dc5, |h, &b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
    }
}

fn put(out: &mut Vec<u8>, mut n: u32) {
    while n > 127 {
        out.push(n as u8 | 128);
        n >>= 7;
    }
    out.push(n as u8);
}

/// Records a game while it is played
#[derive(Clone)]
pub struct Tape {
    bytes: Vec<u8>,
    /// Ticks since the last entry
    wait: u32,
    day: u32,
    held: u8,
}

impl Tape {
    pub fn new(seed: i32) -> Self {
        let mut bytes = MAGIC.to_vec();
        bytes.extend_from_slice(&seed.to_le_bytes());
        Self { bytes, wait: 0, day: 1, held: NOBODY }
    }

    pub fn note(&mut self, order: Order) {
        let (code, n, args) = order.code();
        put(&mut self.bytes, self.wait);
        self.bytes.push(code);
        for a in &args[..n] {
            put(&mut self.bytes, *a);
        }
        self.wait = 0;
    }

    /// One tick of a recorded game. False: time stands still.
    pub fn tick(&mut self, g: &mut Game, held: u8) -> bool {
        if g.game_over || g.hold {
            return false;
        }
        if held != self.held {
            self.held = held;
            self.note(Order::Hold(held));
        }
        g.step_sim(TICK, Some(held).filter(|&h| h != NOBODY));
        self.wait += 1;
        if g.day != self.day || g.game_over {
            self.day = g.day;
            self.note(Order::Check(g.fingerprint()));
        }
        true
    }

    /// The recording up to now
    pub fn cut(&self, g: &Game) -> Vec<u8> {
        let mut t = self.clone();
        t.note(Order::Check(g.fingerprint()));
        t.bytes
    }

    /// Carry on with a recording after loading the save that was made with it.
    /// None: it belongs to another moment or another game.
    pub fn resume(bytes: &[u8], g: &Game) -> Option<Self> {
        let (_, entries) = read_tape(bytes)?;
        if entries.last()?.1 != Order::Check(g.fingerprint()) {
            return None;
        }
        let mut t = Self { bytes: bytes.to_vec(), wait: 0, day: g.day, held: NOBODY };
        t.note(Order::Reload);
        Some(t)
    }
}

/// The seed, and each entry with the ticks to wait before it
pub fn read_tape(bytes: &[u8]) -> Option<(i32, Vec<(u32, Order)>)> {
    let rest = bytes.strip_prefix(&MAGIC)?;
    let seed = i32::from_le_bytes(rest.get(..4)?.try_into().ok()?);
    let mut left = rest[4..].iter();
    let mut out = Vec::new();
    while !left.as_slice().is_empty() {
        let mut number = || {
            let mut n = 0u64;
            for shift in (0..35).step_by(7) {
                let b = *left.next()?;
                n |= u64::from(b & 127) << shift;
                if b < 128 {
                    return u32::try_from(n).ok();
                }
            }
            None
        };
        let wait = number()?;
        let code = u8::try_from(number()?).ok()?;
        out.push((wait, Order::from_code(code, &mut number)?));
    }
    Some((seed, out))
}

/// Plays a recording back: `peek` runs up to the next entry, `obey_next` does it
pub struct Replay {
    pub game: Game,
    pub seed: i32,
    entries: std::vec::IntoIter<(u32, Order)>,
    next: Option<Order>,
    held: u8,
    pub ticks: u64,
    /// Fingerprints that matched, and the day of the first that did not
    pub checks: u32,
    pub lost_on: Option<u32>,
}

impl Replay {
    pub fn new(bytes: &[u8]) -> Option<Self> {
        let (seed, entries) = read_tape(bytes)?;
        Some(Self {
            game: Game::new(seed), seed, entries: entries.into_iter(), next: None, held: NOBODY, ticks: 0, checks: 0, lost_on: None,
        })
    }

    /// Lets time pass until the next order, and says which. `each` sees the game after every tick.
    pub fn peek(&mut self, mut each: impl FnMut(&Game)) -> Option<Order> {
        let (wait, order) = self.entries.next()?;
        for _ in 0..wait {
            if self.game.game_over {
                break; // only under other rules than it was played with
            }
            self.game.hold = false;
            self.game.step_sim(TICK, Some(self.held).filter(|&h| h != NOBODY));
            self.game.clear_events();
            self.ticks += 1;
            each(&self.game);
        }
        self.next = Some(order);
        self.next
    }

    /// False: it could not be done
    pub fn obey_next(&mut self) -> bool {
        let Some(order) = self.next.take() else { return false };
        match order {
            Order::Hold(h) => self.held = h,
            // `Tape::resume` starts with nobody held
            Order::Reload => self.held = NOBODY,
            Order::Check(h) if h == self.game.fingerprint() => self.checks += 1,
            Order::Check(_) => self.lost_on = self.lost_on.or(Some(self.game.day)),
            _ => {}
        }
        self.game.obey(order)
    }
}
