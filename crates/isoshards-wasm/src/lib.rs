//! Zero-dependency WebAssembly C-ABI bridge for `isoshards-sim` (expansion rules).
//! Compiled to `wasm32-unknown-unknown`.

use std::cell::UnsafeCell;

use isoshards_sim::{
    rules_json,
    CargoId, Game, IdeaId, Kind, MachType, Order, ShipKind, SiteId, Tape, DEALS, NOBODY, TICK, MAX_CREW, MAX_DROPS,
    MAX_LANDS, MAX_MACHINES, MAX_UI_EVENTS, UI_EVENT_STRIDE,
};

struct WasmState {
    game: Game,
    snap: [f64; SNAP_LEN],
    ui_events: Vec<f64>,
    n_ui_events: usize,
    save_buf: Vec<u8>,
    /// Records the game. None once it was staged, or loaded without its recording.
    tape: Option<Tape>,
    text: String,
}

/// One flat list of numbers that the page reads after every step. First the scalars, in the order
/// `sim_snapshot` writes them, then the machines, crew, lands and drops. `sim_layout` tells the
/// page where each part starts and how long one entry is. scripts/bridge.js reads it all back.
pub const SCALAR_LEN: usize = 76;
pub const MACH_OFFSET: usize = SCALAR_LEN;
pub const MACH_STRIDE: usize = 21;
pub const CREW_OFFSET: usize = MACH_OFFSET + MAX_MACHINES * MACH_STRIDE;
pub const CREW_STRIDE: usize = 21;
pub const LAND_OFFSET: usize = CREW_OFFSET + MAX_CREW * CREW_STRIDE;
pub const LAND_STRIDE: usize = 8;
pub const DROP_OFFSET: usize = LAND_OFFSET + MAX_LANDS * LAND_STRIDE;
pub const DROP_STRIDE: usize = 5;
pub const SNAP_LEN: usize = DROP_OFFSET + MAX_DROPS * DROP_STRIDE;

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}

static STATE: SyncCell<Option<WasmState>> = SyncCell(UnsafeCell::new(None));

#[inline]
fn with_state<R>(f: impl FnOnce(&mut WasmState) -> R) -> R {
    // SAFETY: wasm32-unknown-unknown is single-threaded; no re-entrant calls occur.
    let slot = unsafe { &mut *STATE.0.get() };
    let st = slot.get_or_insert_with(|| {
        let mut game = Game::new(1);
        game.record_ui_events = true;
        WasmState {
            game,
            tape: Some(Tape::new(1)),
            snap: [0.0; SNAP_LEN],
            ui_events: vec![0.0; MAX_UI_EVENTS * UI_EVENT_STRIDE],
            n_ui_events: 0,
            save_buf: Vec::new(),
            text: String::new(),
        }
    });
    f(st)
}

#[inline]
fn encode_site(target: Option<SiteId>) -> f64 {
    match target {
        None => -1.0,
        Some(SiteId::Machine(slot)) => slot as f64,
        Some(SiteId::Land(lid)) => (100 + lid) as f64,
    }
}

#[inline]
fn kind_from_u8(v: u8) -> Option<Kind> {
    match v {
        0 => Some(Kind::Pwr),
        1 => Some(Kind::H2o),
        2 => Some(Kind::O2),
        3 => Some(Kind::Bio),
        4 => Some(Kind::Work),
        5 => Some(Kind::Home),
        6 => Some(Kind::Hab),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Lifecycle & step
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn sim_init(seed: i32) {
    with_state(|st| {
        st.game = Game::new(seed);
        st.tape = Some(Tape::new(seed));
        st.game.record_ui_events = true;
        st.n_ui_events = 0;
    });
}

#[no_mangle]
pub extern "C" fn sim_set_record_ui_events(enabled: u8) {
    with_state(|st| {
        st.game.record_ui_events = enabled != 0;
        if enabled == 0 {
            st.game.clear_ui_events();
            st.n_ui_events = 0;
        }
    });
}

/// Time only moves here, in whole ticks (`TICK`), so that a recorded game can be replayed
#[no_mangle]
pub extern "C" fn sim_ticks(n: u32, held_crew_id: i32) {
    with_state(|st| {
        let held = u8::try_from(held_crew_id).unwrap_or(NOBODY);
        for _ in 0..n {
            match &mut st.tape {
                Some(t) => { t.tick(&mut st.game, held); }
                None => st.game.step_sim(TICK, Some(held).filter(|&h| h != NOBODY)),
            }
        }
    });
}

/// Every order goes through here, and onto the recording
fn order(o: Order) -> u8 {
    with_state(|st| {
        if let Some(t) = &mut st.tape {
            t.note(o);
        }
        u8::from(st.game.obey(o))
    })
}

#[no_mangle]
pub extern "C" fn sim_speed(n: u8) {
    order(Order::Speed(n));
}

#[no_mangle]
pub extern "C" fn sim_next_shift() {
    with_state(|st| {
        st.tape = None;
        st.game.next_shift();
    });
}

// ---------------------------------------------------------------------------
// Player actions
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn sim_build(slot_id: u8, ty: u8) -> u8 {
    MachType::from_u8(ty).map_or(0, |ty| order(Order::Build(slot_id, ty)))
}

#[no_mangle]
pub extern "C" fn sim_upgrade_slot(slot_id: u8) -> u8 {
    order(Order::Swap(slot_id))
}

#[no_mangle]
pub extern "C" fn sim_tune_slot(slot_id: u8) -> u8 {
    order(Order::Improve(slot_id))
}

#[no_mangle]
pub extern "C" fn sim_scrap_slot(slot_id: u8) -> u8 {
    order(Order::TakeDown(slot_id))
}

#[no_mangle]
pub extern "C" fn sim_buy_land(region: u8) -> u8 {
    order(Order::Open(region))
}

/// `ci` 255: whoever is best placed to go
#[no_mangle]
pub extern "C" fn sim_look_at(ci: u8, region: u8) -> u8 {
    order(Order::Look(ci, region))
}

#[no_mangle]
pub extern "C" fn sim_light_beacon() -> u8 {
    order(Order::Light)
}

#[no_mangle]
pub extern "C" fn sim_assign_crew(ci: u8, slot_id: u8) -> u8 {
    order(Order::Send(ci, slot_id))
}

#[no_mangle]
pub extern "C" fn sim_send_home(ci: u8) {
    order(Order::Rest(ci));
}

#[no_mangle]
pub extern "C" fn sim_take_cargo(cargo_id: u8) -> u8 {
    CargoId::from_u8(cargo_id).map_or(0, |id| order(Order::Cargo(id)))
}

#[no_mangle]
pub extern "C" fn sim_take_crew(opt_idx: u8) -> u8 {
    order(Order::Crew(opt_idx))
}

#[no_mangle]
pub extern "C" fn sim_take_deal(deal_idx: u8) -> u8 {
    order(Order::Deal(deal_idx))
}

#[no_mangle]
pub extern "C" fn sim_dismiss_ship() {
    order(Order::Dismiss);
}

#[no_mangle]
pub extern "C" fn sim_take_drop(drop_id: u32) -> u8 {
    order(Order::Drop(drop_id))
}

#[no_mangle]
pub extern "C" fn sim_take_idea(idea_id: u8) -> u8 {
    IdeaId::from_u8(idea_id).map_or(0, |id| order(Order::Idea(id)))
}

#[no_mangle]
pub extern "C" fn sim_pet_cat() {
    order(Order::PetCat);
}

#[no_mangle]
pub extern "C" fn sim_tap_crew(ci: u8) {
    order(Order::TapCrew(ci));
}

#[no_mangle]
pub extern "C" fn sim_toggle_alone(ci: u8) {
    order(Order::Alone(ci));
}

#[no_mangle]
pub extern "C" fn sim_keep_going() {
    order(Order::KeepGoing);
}

// ---------------------------------------------------------------------------
// Binary save/load
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn sim_export_save() -> *const u8 {
    with_state(|st| {
        st.save_buf = st.game.export_save();
        st.save_buf.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_export_save_len() -> usize {
    with_state(|st| st.save_buf.len())
}

/// The recording so far, in the save buffer. 0: there is none.
#[no_mangle]
pub extern "C" fn sim_tape_len() -> usize {
    with_state(|st| {
        st.save_buf = st.tape.as_ref().map_or(Vec::new(), |t| t.cut(&st.game));
        st.save_buf.len()
    })
}

/// After loading a save: the recording made with it, from the save buffer
#[no_mangle]
pub extern "C" fn sim_resume_tape(len: usize) -> u8 {
    with_state(|st| {
        st.tape = st.save_buf.get(..len).and_then(|b| Tape::resume(b, &st.game));
        u8::from(st.tape.is_some())
    })
}

#[no_mangle]
pub extern "C" fn sim_import_save_ptr(len: usize) -> *mut u8 {
    with_state(|st| {
        st.save_buf.resize(len, 0);
        st.save_buf.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_import_save(len: usize) -> u8 {
    with_state(|st| {
        if len > st.save_buf.len() {
            return 0;
        }
        let ok = st.game.import_save(&st.save_buf[..len]);
        if ok {
            st.tape = None; // until sim_resume_tape brings it back
            st.game.clear_events();
            st.game.clear_ui_events();
            st.n_ui_events = 0;
        }
        u8::from(ok)
    })
}

// ---------------------------------------------------------------------------
// Panel query helpers (single source of truth for UI panels)
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn sim_allowed(ty: u8, slot_id: u8) -> u8 {
    with_state(|st| {
        let Some(mt) = MachType::from_u8(ty) else {
            return 0;
        };
        u8::from(st.game.allowed(mt, slot_id))
    })
}

#[no_mangle]
pub extern "C" fn sim_land_cost(region: u8) -> f64 {
    with_state(|st| if (region as usize) < MAX_LANDS { st.game.land_cost(region) } else { -1.0 })
}

#[no_mangle]
pub extern "C" fn sim_can_look(region: u8) -> u8 {
    with_state(|st| u8::from(st.game.can_look(region)))
}

#[no_mangle]
pub extern "C" fn sim_can_open(region: u8) -> u8 {
    with_state(|st| u8::from(st.game.can_open(region)))
}

/// Enough parts, and enough left over to finish the first base?
#[no_mangle]
pub extern "C" fn sim_can_pay(ty: u8) -> u8 {
    with_state(|st| u8::from(MachType::from_u8(ty).is_some_and(|t| st.game.can_pay(t))))
}

#[no_mangle]
pub extern "C" fn sim_can_light() -> u8 {
    with_state(|st| u8::from(st.game.can_light()))
}

#[no_mangle]
pub extern "C" fn sim_better_of(slot_id: u8) -> i32 {
    with_state(|st| {
        st.game
            .get_machine(slot_id)
            .and_then(|m| st.game.better_of(m))
            .map(|ty| ty as i32)
            .unwrap_or(-1)
    })
}

#[no_mangle]
pub extern "C" fn sim_upgrade_cost(slot_id: u8) -> f64 {
    with_state(|st| {
        st.game
            .get_machine(slot_id)
            .filter(|m| st.game.better_of(m).is_some())
            .map(|m| st.game.upgrade_cost(m))
            .unwrap_or(-1.0)
    })
}

#[no_mangle]
pub extern "C" fn sim_can_tune(slot_id: u8) -> u8 {
    with_state(|st| {
        u8::from(
            st.game
                .get_machine(slot_id)
                .map(|m| st.game.can_tune(m))
                .unwrap_or(false),
        )
    })
}

#[no_mangle]
pub extern "C" fn sim_can_pay_tune(slot_id: u8) -> u8 {
    with_state(|st| {
        u8::from(
            st.game
                .get_machine(slot_id)
                .map(|m| st.game.can_pay_tune(m))
                .unwrap_or(false),
        )
    })
}

#[no_mangle]
pub extern "C" fn sim_tune_cost(slot_id: u8) -> f64 {
    with_state(|st| {
        st.game
            .get_machine(slot_id)
            .map(Game::tune_cost)
            .unwrap_or(-1.0)
    })
}

#[no_mangle]
pub extern "C" fn sim_tune_ore(slot_id: u8) -> f64 {
    with_state(|st| {
        st.game
            .get_machine(slot_id)
            .map(Game::tune_ore)
            .unwrap_or(-1.0)
    })
}

#[no_mangle]
pub extern "C" fn sim_scrap_value(slot_id: u8) -> f64 {
    with_state(|st| {
        st.game
            .get_machine(slot_id)
            .map(Game::scrap_value)
            .unwrap_or(0.0)
    })
}

#[no_mangle]
pub extern "C" fn sim_idea_cost() -> f64 {
    with_state(|st| st.game.idea_cost())
}

#[no_mangle]
pub extern "C" fn sim_idea_ready() -> u8 {
    with_state(|st| u8::from(st.game.idea_ready()))
}

#[no_mangle]
pub extern "C" fn sim_cap_of(kind_id: u8) -> f64 {
    with_state(|st| {
        kind_from_u8(kind_id)
            .map(|k| st.game.cap_of(k))
            .unwrap_or(100.0)
    })
}

#[no_mangle]
pub extern "C" fn sim_max_crew() -> u32 {
    with_state(|st| st.game.max_crew() as u32)
}

#[no_mangle]
pub extern "C" fn sim_can_deal(deal_idx: u8) -> u8 {
    with_state(|st| {
        u8::from(st.game.ship.is_some_and(|s| {
            s.deals[..s.deals_len]
                .get(deal_idx as usize)
                .is_some_and(|d| st.game.can_deal(d))
        }))
    })
}

/// Crew index, or -1.
#[no_mangle]
pub extern "C" fn sim_leaving_crew() -> i32 {
    with_state(|st| st.game.leaving_crew_idx().map_or(-1, |i| i as i32))
}

/// Crew index, or -1.
#[no_mangle]
pub extern "C" fn sim_best_crew_for(slot_id: u8) -> i32 {
    with_state(|st| st.game.best_crew_for(slot_id).map_or(-1, |i| i as i32))
}

#[no_mangle]
pub extern "C" fn sim_wind_now() -> f64 {
    with_state(|st| st.game.wind_now())
}

// ---------------------------------------------------------------------------
// Rules table for the page, and scene setting for the film
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn sim_rules() -> *const u8 {
    with_state(|st| {
        st.text = rules_json();
        st.text.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_text_len() -> usize {
    with_state(|st| st.text.len())
}

/// This game's land. It never changes during a game.
#[no_mangle]
pub extern "C" fn sim_world() -> *const u8 {
    with_state(|st| {
        st.text = st.game.world.json();
        st.text.as_ptr()
    })
}

/// What a machine here does for its neighbors, and they for it: `[[slot, gain, mood, why, out], ...]`
#[no_mangle]
pub extern "C" fn sim_links(slot_id: u8, ty: u8) -> *const u8 {
    with_state(|st| {
        let all = MachType::from_u8(ty)
            .filter(|_| (slot_id as usize) < st.game.world.slots.len())
            .map_or(Vec::new(), |mt| st.game.links_at(slot_id, mt));
        let each: Vec<String> = all
            .iter()
            .map(|s| format!("[{},{},{},{},{}]", s.other, s.link.gain, s.link.mood, s.link.why as u8, u8::from(s.out)))
            .collect();
        st.text = format!("[{}]", each.join(","));
        st.text.as_ptr()
    })
}

/// The story so far: `[[day, tale, what], ...]`
#[no_mangle]
pub extern "C" fn sim_notes() -> *const u8 {
    with_state(|st| {
        let each: Vec<String> = st.game.notes.iter().map(|n| format!("[{},{},{}]", n.day, n.tale, n.what)).collect();
        st.text = format!("[{}]", each.join(","));
        st.text.as_ptr()
    })
}

/// Write one order into the buffer from `sim_import_save_ptr` first.
#[no_mangle]
pub extern "C" fn sim_stage(len: usize) -> u8 {
    with_state(|st| {
        st.tape = None;
        let ok = st
            .save_buf
            .get(..len)
            .and_then(|b| core::str::from_utf8(b).ok())
            .is_some_and(|line| st.game.stage(line));
        u8::from(ok)
    })
}

#[no_mangle]
pub extern "C" fn sim_ship_down() -> f64 {
    with_state(|st| st.game.ship_down())
}

// ---------------------------------------------------------------------------
// Snapshot & events
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn sim_snapshot_len() -> usize {
    SNAP_LEN
}

#[no_mangle]
pub extern "C" fn sim_layout(i: u8) -> usize {
    [
        MACH_OFFSET, MACH_STRIDE, CREW_OFFSET, CREW_STRIDE, LAND_OFFSET, LAND_STRIDE, DROP_OFFSET, DROP_STRIDE,
    ][i as usize]
}

#[no_mangle]
pub extern "C" fn sim_snapshot() -> *const f64 {
    with_state(|st| {
        let g = &st.game;
        let s = &mut st.snap;
        s[0] = g.time;
        s[1] = g.shift as f64;
        s[2] = g.shift_t;
        s[3] = g.day as f64;
        s[4] = if g.eclipse { 1.0 } else { 0.0 };
        s[5] = g.eclipse_mix;
        s[6] = if g.game_over { 1.0 } else { 0.0 };
        s[7] = if g.intro_done { 1.0 } else { 0.0 };
        s[8] = g.pwr;
        s[9] = g.cap_of(Kind::Pwr);
        s[10] = g.h2o;
        s[11] = g.cap_of(Kind::H2o);
        s[12] = g.o2;
        s[13] = g.cap_of(Kind::O2);
        s[14] = g.bio;
        s[15] = g.cap_of(Kind::Bio);
        s[16] = g.used;
        s[17] = g.parts;
        s[18] = g.ore;
        s[19] = g.idea;
        s[20] = g.mood;
        s[21] = g.grief;
        s[22] = g.made;
        s[23] = if g.ran_low { 1.0 } else { 0.0 };
        s[24] = g.saved as f64;
        s[25] = g.storms as f64;
        s[26] = g.done_mask as f64;
        s[27] = g.won as f64;
        s[28] = if g.hold { 1.0 } else { 0.0 };

        let mut ideas_mask = 0u32;
        for &id in &g.ideas {
            ideas_mask |= 1u32 << (id as u32);
        }
        s[29] = ideas_mask as f64;
        s[30] = g.idea_pool.len() as f64;
        for i in 0..3 {
            s[31 + i] = g.idea_pool.get(i).map(|&id| id as u8 as f64).unwrap_or(-1.0);
        }

        if let Some(w) = g.weather {
            s[34] = w.id as u8 as f64;
            s[35] = w.left as f64;
        } else {
            s[34] = -1.0;
            s[35] = 0.0;
        }
        if let Some(nw) = g.next_weather {
            s[36] = nw.id as u8 as f64;
            s[37] = nw.at as f64;
        } else {
            s[36] = -1.0;
            s[37] = 0.0;
        }

        if let Some(c) = g.cat {
            s[38] = 1.0;
            s[39] = c.x;
            s[40] = c.z;
            s[41] = c.hop;
            s[68] = c.wait;
        } else {
            s[38..42].fill(0.0);
            s[68] = 0.0;
        }

        s[42] = g.bot.x;
        s[43] = g.bot.z;
        s[44] = g.bot.state as u8 as f64;
        s[45] = encode_site(g.bot.target);

        s[46] = g.bot2.x;
        s[47] = g.bot2.z;
        s[48] = g.bot2.state as u8 as f64;
        s[49] = encode_site(g.bot2.target);

        if let Some(ship) = g.ship {
            s[50] = 1.0;
            s[51] = ship.kind as u8 as f64;
            s[52] = ship.t;
            s[53] = ship.picks as f64;
            match ship.kind {
                ShipKind::Supply => {
                    s[54] = ship.cargo_len as f64;
                    for i in 0..4 {
                        s[55 + i] = if i < ship.cargo_len {
                            ship.cargo[i] as u8 as f64
                        } else {
                            -1.0
                        };
                    }
                }
                ShipKind::Crew => {
                    s[54] = ship.crew_len as f64;
                    for i in 0..4 {
                        s[55 + i] = if i < ship.crew_len {
                            ship.crew[i].id as f64
                        } else {
                            -1.0
                        };
                    }
                }
                ShipKind::Trader => {
                    s[54] = ship.deals_len as f64;
                    for i in 0..4 {
                        s[55 + i] = if i < ship.deals_len {
                            DEALS
                                .iter()
                                .position(|x| x == &ship.deals[i])
                                .map(|idx| idx as f64)
                                .unwrap_or(-1.0)
                        } else {
                            -1.0
                        };
                    }
                }
            }
        } else {
            s[50..59].fill(0.0);
        }

        s[59] = g.machines.len() as f64;
        s[60] = g.crew.len() as f64;
        s[61] = g.lands.len() as f64;
        s[62] = g.drops.len() as f64;
        s[63] = g.max_crew() as f64;

        s[64] = g.flow_pwr;
        s[65] = g.flow_h2o;
        s[66] = g.flow_o2;
        s[67] = g.flow_bio;
        // s[68] set above with cat
        s[69] = g.last_death as u8 as f64;
        s[70] = g.next_fault_timer;
        s[71] = g.light;
        s[72] = g.seen as f64;
        s[73] = g.near_mood;
        s[74] = f64::from(g.light_low);
        // One bit for each wish of the big ship, then: did it leave a better builder?
        s[75] = g.wishes().iter().enumerate().map(|(i, &w)| f64::from(u8::from(w) << i)).sum::<f64>() + if g.helper { 8.0 } else { 0.0 };

        for i in 0..MAX_MACHINES {
            let off = MACH_OFFSET + i * MACH_STRIDE;
            if let Some(m) = g.machines.get(i) {
                s[off] = m.slot_id as f64;
                s[off + 1] = m.ty as u8 as f64;
                s[off + 2] = m.kind as u8 as f64;
                s[off + 3] = m.condition;
                s[off + 4] = m.crop;
                s[off + 5] = m.telegraph;
                s[off + 6] = m.build_left;
                s[off + 7] = m.build_total;
                s[off + 8] = m.build_anim;
                s[off + 9] = m.stage as f64;
                s[off + 10] = m.tune as f64;
                s[off + 11] = if m.running { 1.0 } else { 0.0 };
                s[off + 12] = m.bump;
                s[off + 13] = m.shake;
                s[off + 20] = m.near;
                if let Some(n) = m.next {
                    s[off + 14] = n.ty as u8 as f64;
                    s[off + 15] = n.left;
                    s[off + 16] = m.q as f64;
                    s[off + 17] = n.total;
                    s[off + 18] = n.tune as f64;
                    s[off + 19] = n.paid;
                } else {
                    s[off + 14] = -1.0;
                    s[off + 15] = 0.0;
                    s[off + 16] = m.q as f64;
                    s[off + 17] = 0.0;
                    s[off + 18] = 0.0;
                    s[off + 19] = 0.0;
                }
            } else {
                s[off..off + MACH_STRIDE].fill(0.0);
            }
        }

        for i in 0..MAX_CREW {
            let off = CREW_OFFSET + i * CREW_STRIDE;
            if let Some(c) = g.crew.get(i) {
                s[off] = c.name_id as f64;
                s[off + 1] = c.spec as u8 as f64;
                s[off + 2] = c.trait_kind as u8 as f64;
                s[off + 3] = c.home as f64;
                s[off + 4] = if c.alive { 1.0 } else { 0.0 };
                s[off + 5] = c.state as u8 as f64;
                s[off + 6] = c.target_slot.map(|v| v as f64).unwrap_or(-1.0);
                s[off + 7] = c.x;
                s[off + 8] = c.z;
                s[off + 9] = c.hp;
                s[off + 10] = c.stamina;
                s[off + 11] = c.xp;
                s[off + 12] = c.level() as f64;
                s[off + 13] = if c.alone { 1.0 } else { 0.0 };
                s[off + 14] = c.sick;
                s[off + 15] = c.hop;
                s[off + 16] = c.walk_phase;
                s[off + 17] = c.task_time;
                s[off + 18] = c.task_dur;
                s[off + 19] = c.hurt_cause_mask as f64;
                s[off + 20] = c.look.map_or(-1.0, |r| r as f64);
            } else {
                s[off..off + CREW_STRIDE].fill(0.0);
            }
        }

        for i in 0..MAX_LANDS {
            let off = LAND_OFFSET + i * LAND_STRIDE;
            if let Some(l) = g.lands.get(i) {
                s[off] = l.id as f64;
                s[off + 1] = l.build_left;
                s[off + 2] = l.build_total;
                s[off + 3] = l.build_anim;
                s[off + 4] = l.bump;
                s[off + 5] = l.x;
                s[off + 6] = l.z;
                s[off + 7] = l.q as f64;
            } else {
                s[off..off + LAND_STRIDE].fill(0.0);
            }
        }

        for i in 0..MAX_DROPS {
            let off = DROP_OFFSET + i * DROP_STRIDE;
            if let Some(d) = g.drops.get(i) {
                s[off] = d.id as f64;
                s[off + 1] = d.x;
                s[off + 2] = d.z;
                s[off + 3] = d.y;
                s[off + 4] = d.life;
            } else {
                s[off..off + DROP_STRIDE].fill(0.0);
            }
        }

        s.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_drain_ui_events() -> *const f64 {
    with_state(|st| {
        let n = st.game.ui_events.len().min(MAX_UI_EVENTS);
        for i in 0..n {
            let base = i * UI_EVENT_STRIDE;
            st.ui_events[base..base + UI_EVENT_STRIDE].copy_from_slice(&st.game.ui_events[i]);
        }
        st.n_ui_events = n;
        st.game.clear_ui_events();
        st.ui_events.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn sim_ui_events_len() -> usize {
    with_state(|st| st.n_ui_events)
}
