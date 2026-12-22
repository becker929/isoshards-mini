//! Parallel fixed-bot & MAP-Elites balance harness for Isoshards Mini.

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::sim::{
    CargoId, CrewState, DeathCause, Game, Kind, MachType, Rng, ShipKind, MAX_MACHINES,
    NUM_BUILD_SLOTS, NUM_MACH_TYPES, SHIFT_SEC, SLOTS,
};

pub const NUM_NICHES: usize = 12;

pub const NICHE_NAMES: [&str; NUM_NICHES] = [
    "solar__lean__cheap",
    "solar__lean__hybrid",
    "solar__lean__high_tech",
    "solar__tall__cheap",
    "solar__tall__hybrid",
    "solar__tall__high_tech",
    "reactor__lean__cheap",
    "reactor__lean__hybrid",
    "reactor__lean__high_tech",
    "reactor__tall__cheap",
    "reactor__tall__hybrid",
    "reactor__tall__high_tech",
];

#[derive(Clone, Copy, Debug)]
pub struct EpLog {
    pub built: [u8; NUM_MACH_TYPES],
    pub upgraded: [u8; NUM_MACH_TYPES],
    pub crew_hired: u32,
    pub peak_crew: usize,
    pub done_mask: u8,
}

impl Default for EpLog {
    fn default() -> Self {
        Self {
            built: [0; NUM_MACH_TYPES],
            upgraded: [0; NUM_MACH_TYPES],
            crew_hired: 0,
            peak_crew: 0,
            done_mask: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct EpResult {
    pub seed: i32,
    pub day: u32,
    pub capped: bool,
    pub saved: u32,
    pub parts_left: i32,
    pub crew_alive: usize,
    pub peak_crew: usize,
    pub death_cause: DeathCause,
    pub built: [u8; NUM_MACH_TYPES],
    pub upgraded: [u8; NUM_MACH_TYPES],
}

#[inline]
fn worked_slot_mask(g: &Game) -> u32 {
    let mut mask = 0u32;
    for c in &g.crew {
        if c.alive
            && matches!(
                c.state,
                CrewState::Walking | CrewState::Service | CrewState::Overdrive
            )
        {
            if let Some(sid) = c.target_slot {
                if sid < 32 {
                    mask |= 1u32 << sid;
                }
            }
        }
    }
    mask
}

#[inline]
fn has_builder_busy(g: &Game) -> bool {
    g.machines.iter().any(|m| m.work_left() > 0.0) || g.lands.iter().any(|l| l.build_left > 0.0)
}

#[inline]
fn free_plot(g: &Game) -> Option<u8> {
    for sid in 0..NUM_BUILD_SLOTS as u8 {
        let s = &SLOTS[sid as usize];
        if let Some(lid) = s.land {
            if !g.land_open(lid) {
                continue;
            }
        }
        if g.get_machine(sid).is_none() {
            return Some(sid);
        }
    }
    None
}

#[inline]
fn count_type(g: &Game, ty: MachType) -> usize {
    g.machines.iter().filter(|m| m.ty == ty).count()
}

#[inline]
fn count_kind(g: &Game, k: Kind) -> usize {
    g.machines.iter().filter(|m| m.kind == k).count()
}

#[inline]
fn best_crew_for(g: &Game, mi: usize) -> Option<usize> {
    let m = &g.machines[mi];
    let mut best: Option<(usize, i32, f64)> = None;
    for (ci, c) in g.crew.iter().enumerate() {
        if !c.alive || c.state == CrewState::Service {
            continue;
        }
        let idle = matches!(c.state, CrewState::Idle | CrewState::Rest);
        if !idle && c.state != CrewState::Overdrive {
            continue;
        }
        let tier = if idle { 2 } else { 1 } + i32::from(c.spec == m.kind);
        let dist = (c.x - m.wx).hypot(c.z - m.wz);
        let score = c.stamina - dist * 1.5;
        let better = match best {
            None => true,
            Some((_, bt, bs)) => tier > bt || (tier == bt && score > bs),
        };
        if better {
            best = Some((ci, tier, score));
        }
    }
    best.map(|(ci, _, _)| ci)
}

#[inline]
fn tend_crew(g: &mut Game, no_overdrive: bool, min_stam: f64, low_bias: f64) {
    if g.crew_now() == 0 {
        return;
    }

    let mut wmask = worked_slot_mask(g);

    let mut urgent = [0usize; MAX_MACHINES];
    let mut n_urgent = 0usize;
    for i in 1..g.machines.len() {
        let m = &g.machines[i];
        if m.troubled() && (wmask & (1u32 << m.slot_id)) == 0 {
            urgent[n_urgent] = i;
            n_urgent += 1;
        }
    }
    if n_urgent > 0 {
        for i in 1..n_urgent {
            let key = urgent[i];
            let mk = &g.machines[key];
            let tk = mk.telegraph > 0.0;
            let ck = mk.condition;
            let mut j = i;
            while j > 0 {
                let prev = urgent[j - 1];
                let mp = &g.machines[prev];
                let tp = mp.telegraph > 0.0;
                let less = (tk && !tp) || (tk == tp && ck < mp.condition);
                if less {
                    urgent[j] = prev;
                    j -= 1;
                } else {
                    break;
                }
            }
            urgent[j] = key;
        }
        for &mi in &urgent[..n_urgent] {
            if let Some(ci) = best_crew_for(g, mi) {
                let prev_slot = if matches!(
                    g.crew[ci].state,
                    CrewState::Walking | CrewState::Service | CrewState::Overdrive
                ) {
                    g.crew[ci].target_slot
                } else {
                    None
                };
                let sid = g.machines[mi].slot_id;
                if g.assign_crew_to_slot(ci, sid, false) {
                    if let Some(ps) = prev_slot {
                        wmask &= !(1u32 << ps);
                    }
                    wmask |= 1u32 << sid;
                }
            }
        }
    }

    if no_overdrive {
        return;
    }

    if g.eclipse {
        for mi in 1..g.machines.len() {
            let m = &g.machines[mi];
            let slot_id = m.slot_id;
            if m.ty.spec().sun
                && m.telegraph <= 0.0
                && m.condition > 65.0
                && (wmask & (1u32 << slot_id)) != 0
            {
                if let Some(wi) = g.worker_on_slot(slot_id) {
                    if g.crew[wi].state == CrewState::Overdrive {
                        g.send_home(wi);
                        wmask &= !(1u32 << slot_id);
                    }
                }
            }
        }
    }

    for ci in 0..g.crew.len() {
        let c = &g.crew[ci];
        if !c.alive
            || !matches!(c.state, CrewState::Idle | CrewState::Rest)
            || c.stamina < min_stam
        {
            continue;
        }
        let c_spec = c.spec;
        let mut best_mi: Option<usize> = None;
        let mut best_key: (u8, u8, f64) = (255, 255, f64::INFINITY);
        for mi in 1..g.machines.len() {
            let m = &g.machines[mi];
            if !m.needs_crew()
                || m.build_left > 0.0
                || (wmask & (1u32 << m.slot_id)) != 0
                || (g.eclipse && m.ty.spec().sun)
            {
                continue;
            }
            let pct = g.stock_pct(m.kind);
            let low_rank = u8::from(pct >= low_bias);
            let spec_rank = u8::from(m.kind != c_spec);
            let better = best_mi.is_none()
                || low_rank < best_key.0
                || (low_rank == best_key.0
                    && (spec_rank < best_key.1
                        || (spec_rank == best_key.1 && pct < best_key.2)));
            if better {
                best_mi = Some(mi);
                best_key = (low_rank, spec_rank, pct);
            }
        }
        if let Some(mi) = best_mi {
            let sid = g.machines[mi].slot_id;
            if g.assign_crew_to_slot(ci, sid, false) {
                wmask |= 1u32 << sid;
            }
        } else {
            break;
        }
    }
}

#[inline]
fn handle_ship(g: &mut Game, log: &mut EpLog, max_crew: usize, h2o_thresh: f64, bio_thresh: f64) {
    let Some(s) = g.ship else {
        return;
    };
    if s.picks < 1 || s.t < 2.2 {
        return;
    }
    match s.kind {
        ShipKind::Supply => {
            while let Some(ship) = g.ship {
                if ship.picks < 1 || ship.cargo_len == 0 {
                    break;
                }
                let avail = &ship.cargo[..ship.cargo_len];
                let want = if g.h2o < h2o_thresh && (g.h2o <= g.bio || g.bio >= bio_thresh) {
                    CargoId::H2o
                } else if g.bio < bio_thresh {
                    CargoId::Bio
                } else {
                    CargoId::Parts
                };
                let pick = if avail.contains(&want) {
                    want
                } else if avail.contains(&CargoId::Parts) {
                    CargoId::Parts
                } else if avail.contains(&CargoId::H2o) {
                    CargoId::H2o
                } else if avail.contains(&CargoId::Bio) {
                    CargoId::Bio
                } else {
                    avail[0]
                };
                if !g.take_cargo(pick) {
                    break;
                }
            }
        }
        ShipKind::Crew => {
            let alive = g.crew_now();
            if alive < max_crew && s.crew_len > 0 {
                let mut pick_idx = 0usize;
                for oi in 0..s.crew_len {
                    let spec = s.crew[oi].spec;
                    let has_spec = g.crew.iter().any(|c| c.alive && c.spec == spec);
                    if !has_spec {
                        pick_idx = oi;
                        break;
                    }
                }
                if g.take_crew(pick_idx) {
                    log.crew_hired += 1;
                }
            } else {
                g.dismiss_ship();
            }
        }
        ShipKind::Trader => {
            g.dismiss_ship();
        }
    }
}

#[inline]
fn try_build(g: &mut Game, log: &mut EpLog, ty: MachType) -> bool {
    let Some(slot) = free_plot(g) else {
        return false;
    };
    if has_builder_busy(g) || g.parts < ty.spec().cost {
        return false;
    }
    if g.build(slot, ty) {
        log.built[ty as usize] += 1;
        true
    } else {
        false
    }
}

#[inline]
fn try_upgrade(g: &mut Game, log: &mut EpLog, from_ty: MachType) -> bool {
    if has_builder_busy(g) {
        return false;
    }
    let Some(to_ty) = from_ty.upgrade_target() else {
        return false;
    };
    for mi in 0..g.machines.len() {
        let m = g.machines[mi];
        if m.ty == from_ty && m.next.is_none() && m.build_left <= 0.0 {
            if g.better_of(&m).is_some() && g.parts >= g.upgrade_cost(&m) {
                if g.upgrade_slot(m.slot_id) {
                    log.upgraded[to_ty as usize] += 1;
                    return true;
                }
            }
            return false;
        }
    }
    false
}

/// Deterministic post-intro baseline snapshot at dt=0.05 (saves ~400 ticks per episode).
pub fn post_intro_template() -> (Game, Rng) {
    post_intro_template_dt(0.05)
}

/// Deterministic post-intro baseline snapshot at arbitrary `dt`.
pub fn post_intro_template_dt(dt: f64) -> (Game, Rng) {
    let mut g = Game::new(0);
    g.fast_forward_intro(dt);
    let rng = g.rng;
    (g, rng)
}

pub fn sim_episode<F>(
    template: &Game,
    seed: i32,
    max_days: u32,
    dt: f64,
    mut step_fn: F,
) -> EpResult
where
    F: FnMut(&mut Game, &mut EpLog),
{
    let mut g = template.clone();
    g.rng = Rng::new(seed);
    let mut log = EpLog {
        peak_crew: 3,
        ..EpLog::default()
    };

    let mut think_accum = 0.0;
    let mut max_ticks = (max_days as f64 * 3.0 * SHIFT_SEC / dt) as i64 + 200;
    while !g.game_over && g.day <= max_days && max_ticks > 0 {
        max_ticks -= 1;
        think_accum += dt;
        if think_accum >= 0.3 {
            think_accum = 0.0;
            let alive = g.crew_now();
            if alive > log.peak_crew {
                log.peak_crew = alive;
            }
            step_fn(&mut g, &mut log);
        }
        g.step_sim(dt, None);
    }
    let capped = !g.game_over && g.day > max_days;
    EpResult {
        seed,
        day: if capped { max_days } else { g.day },
        capped,
        saved: g.saved,
        parts_left: g.parts.floor() as i32,
        crew_alive: g.crew_now(),
        peak_crew: log.peak_crew,
        death_cause: g.last_death,
        built: log.built,
        upgraded: log.upgraded,
    }
}

// ============================================================
// Fixed Policies
// ============================================================
#[derive(Clone, Copy, Debug)]
pub struct FixedPolicy {
    pub name: &'static str,
    pub tier: &'static str,
    pub kind: PolicyKind,
}

#[derive(Clone, Copy, Debug)]
pub enum PolicyKind {
    Nothing,
    TendsOnly,
    ReactiveTriage,
    CheapWide,
    SolarBattery,
    ReactorHeavy,
    CheapThenSwap,
    StrongRush,
    LeanCrew,
}

pub const FIXED_POLICIES: [FixedPolicy; 9] = [
    FixedPolicy { name: "nothing", tier: "baseline", kind: PolicyKind::Nothing },
    FixedPolicy { name: "tends_only", tier: "baseline", kind: PolicyKind::TendsOnly },
    FixedPolicy { name: "reactive_triage", tier: "baseline", kind: PolicyKind::ReactiveTriage },
    FixedPolicy { name: "cheap_wide", tier: "archetype", kind: PolicyKind::CheapWide },
    FixedPolicy { name: "solar_battery", tier: "archetype", kind: PolicyKind::SolarBattery },
    FixedPolicy { name: "reactor_heavy", tier: "archetype", kind: PolicyKind::ReactorHeavy },
    FixedPolicy { name: "cheap_then_swap", tier: "archetype", kind: PolicyKind::CheapThenSwap },
    FixedPolicy { name: "strong_rush", tier: "archetype", kind: PolicyKind::StrongRush },
    FixedPolicy { name: "lean_crew", tier: "archetype", kind: PolicyKind::LeanCrew },
];

pub fn step_policy(kind: PolicyKind, g: &mut Game, log: &mut EpLog) {
    match kind {
        PolicyKind::Nothing => {}
        PolicyKind::TendsOnly => tend_crew(g, true, 72.0, 55.0),
        PolicyKind::ReactiveTriage => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 4, 65.0, 65.0);
            if has_builder_busy(g) {
                return;
            }
            if g.stock_pct(Kind::Pwr) < 38.0 {
                try_build(g, log, MachType::Battery);
            } else if g.h2o < 38.0 {
                try_build(g, log, MachType::Filter);
            } else if g.o2 < 38.0 {
                try_build(g, log, MachType::Maker);
            } else if g.bio < 38.0 {
                try_build(g, log, MachType::Planter);
            }
        }
        PolicyKind::CheapWide => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 6, 42.0, 40.0);
            if has_builder_busy(g) {
                return;
            }
            for (ty, target) in [
                (MachType::Battery, 1),
                (MachType::Planter, 2),
                (MachType::Filter, 2),
            ] {
                if count_type(g, ty) < target {
                    try_build(g, log, ty);
                    return;
                }
            }
        }
        PolicyKind::SolarBattery => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 5, 55.0, 40.0);
            if has_builder_busy(g) {
                return;
            }
            if count_type(g, MachType::Battery) < 1 {
                try_build(g, log, MachType::Battery);
            } else if count_type(g, MachType::Solar) < 2 {
                try_build(g, log, MachType::Solar);
            } else if count_type(g, MachType::Algae) < 1 {
                try_upgrade(g, log, MachType::Maker);
            } else if count_type(g, MachType::Planter) < 2 && free_plot(g).is_some() {
                try_build(g, log, MachType::Planter);
            } else if count_type(g, MachType::Still) < 1 {
                try_upgrade(g, log, MachType::Filter);
            } else if count_type(g, MachType::Greenhouse) < 1 {
                try_upgrade(g, log, MachType::Planter);
            }
        }
        PolicyKind::ReactorHeavy => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 6, 42.0, 40.0);
            if has_builder_busy(g) {
                return;
            }
            if count_type(g, MachType::Reactor) < 1 {
                try_upgrade(g, log, MachType::Solar);
            } else if count_type(g, MachType::Still) < 1 {
                try_upgrade(g, log, MachType::Filter);
            } else if count_type(g, MachType::Greenhouse) < 1 {
                try_upgrade(g, log, MachType::Planter);
            } else if count_type(g, MachType::Algae) < 1 {
                try_upgrade(g, log, MachType::Maker);
            } else if count_type(g, MachType::Battery) < 1 {
                try_build(g, log, MachType::Battery);
            } else if count_type(g, MachType::Reactor) < 2 {
                try_build(g, log, MachType::Reactor);
            } else if count_type(g, MachType::Still) < 2 {
                try_build(g, log, MachType::Still);
            }
        }
        PolicyKind::CheapThenSwap => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 6, 42.0, 40.0);
            if has_builder_busy(g) {
                return;
            }
            if count_type(g, MachType::Battery) < 1 {
                try_build(g, log, MachType::Battery);
                return;
            }
            if count_kind(g, Kind::Bio) < 2 && free_plot(g).is_some() {
                try_build(g, log, MachType::Planter);
                return;
            }
            for from in [
                MachType::Filter,
                MachType::Maker,
                MachType::Solar,
                MachType::Planter,
            ] {
                if try_upgrade(g, log, from) {
                    return;
                }
            }
            if free_plot(g).is_some() {
                try_build(g, log, MachType::Algae);
            }
        }
        PolicyKind::StrongRush => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 6, 42.0, 40.0);
            if has_builder_busy(g) {
                return;
            }
            for from in [
                MachType::Filter,
                MachType::Maker,
                MachType::Solar,
                MachType::Planter,
            ] {
                if try_upgrade(g, log, from) {
                    return;
                }
            }
            if free_plot(g).is_some() {
                if count_type(g, MachType::Battery) < 1 {
                    try_build(g, log, MachType::Battery);
                } else if count_type(g, MachType::Algae) < 2 {
                    try_build(g, log, MachType::Algae);
                } else {
                    try_build(g, log, MachType::Greenhouse);
                }
            }
        }
        PolicyKind::LeanCrew => {
            tend_crew(g, false, 72.0, 55.0);
            handle_ship(g, log, 3, 42.0, 40.0);
            if has_builder_busy(g) {
                return;
            }
            if count_type(g, MachType::Battery) < 1 {
                try_build(g, log, MachType::Battery);
                return;
            }
            for from in [
                MachType::Maker,
                MachType::Filter,
                MachType::Solar,
                MachType::Planter,
            ] {
                if try_upgrade(g, log, from) {
                    return;
                }
            }
            if free_plot(g).is_some() {
                try_build(g, log, MachType::Still);
            }
        }
    }
}

pub fn run_fixed(seeds: &[i32], max_days: u32, dt: f64, jobs: usize) -> Vec<(FixedPolicy, Vec<EpResult>)> {
    let (tmpl, _) = post_intro_template_dt(dt);
    let n_pol = FIXED_POLICIES.len();
    let n_seeds = seeds.len();
    let total = n_pol * n_seeds;
    let jobs = jobs.max(1).min(total.max(1));

    let next_task = AtomicUsize::new(0);
    let mut flat: Vec<Option<EpResult>> = vec![None; total];

    thread::scope(|s| {
        let handles: Vec<_> = (0..jobs)
            .map(|_| {
                let next_ref = &next_task;
                let tmpl_ref = &tmpl;
                s.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let idx = next_ref.fetch_add(1, Ordering::Relaxed);
                        if idx >= total {
                            break;
                        }
                        let pi = idx / n_seeds;
                        let si = idx % n_seeds;
                        let p = FIXED_POLICIES[pi];
                        let r = sim_episode(tmpl_ref, seeds[si], max_days, dt, |g, log| {
                            step_policy(p.kind, g, log)
                        });
                        local.push((idx, r));
                    }
                    local
                })
            })
            .collect();

        for h in handles {
            for (idx, r) in h.join().unwrap() {
                flat[idx] = Some(r);
            }
        }
    });

    FIXED_POLICIES
        .iter()
        .copied()
        .enumerate()
        .map(|(pi, p)| {
            let start = pi * n_seeds;
            let runs = flat[start..start + n_seeds]
                .iter()
                .map(|r| r.unwrap())
                .collect();
            (p, runs)
        })
        .collect()
}

// ============================================================
// MAP-Elites Quality-Diversity Genetic Algorithm
// ============================================================
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Upgrade(MachType),
    Build(MachType),
}

impl Action {
    pub fn fmt_short(self) -> String {
        match self {
            Action::Upgrade(t) => format!("U:{}", t.as_str()),
            Action::Build(t) => format!("B:{}", t.as_str()),
        }
    }
}

const ACTIONS: [Action; 13] = [
    Action::Upgrade(MachType::Reactor),
    Action::Upgrade(MachType::Still),
    Action::Upgrade(MachType::Algae),
    Action::Upgrade(MachType::Greenhouse),
    Action::Build(MachType::Solar),
    Action::Build(MachType::Battery),
    Action::Build(MachType::Reactor),
    Action::Build(MachType::Filter),
    Action::Build(MachType::Still),
    Action::Build(MachType::Maker),
    Action::Build(MachType::Algae),
    Action::Build(MachType::Planter),
    Action::Build(MachType::Greenhouse),
];

const MAX_CREW_OPTS: [usize; 4] = [3, 4, 5, 6];
const THRESH_OPTS: [f64; 5] = [25.0, 40.0, 55.0, 70.0, 85.0];
const STAM_OPTS: [f64; 4] = [50.0, 65.0, 80.0, 90.0];
const BIAS_OPTS: [f64; 4] = [35.0, 50.0, 65.0, 80.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Genome {
    pub queue: [Action; 8],
    pub save_for_next: bool,
    pub max_crew: usize,
    pub h2o_thresh: f64,
    pub bio_thresh: f64,
    pub min_stamina: f64,
    pub low_stock_bias: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct GenomeKey {
    queue: [Action; 8],
    save_for_next: bool,
    max_crew: u8,
    h2o_thresh: u8,
    bio_thresh: u8,
    min_stamina: u8,
    low_stock_bias: u8,
}

impl Genome {
    #[inline]
    fn key(&self) -> GenomeKey {
        GenomeKey {
            queue: self.queue,
            save_for_next: self.save_for_next,
            max_crew: self.max_crew as u8,
            h2o_thresh: self.h2o_thresh as u8,
            bio_thresh: self.bio_thresh as u8,
            min_stamina: self.min_stamina as u8,
            low_stock_bias: self.low_stock_bias as u8,
        }
    }

    pub fn random(rng: &mut Rng) -> Self {
        let mut queue = [ACTIONS[0]; 8];
        for q in &mut queue {
            *q = ACTIONS[rng.idx(ACTIONS.len())];
        }
        Self {
            queue,
            save_for_next: rng.next_f64() < 0.7,
            max_crew: MAX_CREW_OPTS[rng.idx(MAX_CREW_OPTS.len())],
            h2o_thresh: THRESH_OPTS[rng.idx(THRESH_OPTS.len())],
            bio_thresh: THRESH_OPTS[rng.idx(THRESH_OPTS.len())],
            min_stamina: STAM_OPTS[rng.idx(STAM_OPTS.len())],
            low_stock_bias: BIAS_OPTS[rng.idx(BIAS_OPTS.len())],
        }
    }

    pub fn crossover(&self, other: &Self, rng: &mut Rng) -> Self {
        let cut = 1 + rng.idx(self.queue.len() - 1);
        let mut queue = self.queue;
        queue[cut..].copy_from_slice(&other.queue[cut..]);
        Self {
            queue,
            save_for_next: if rng.next_f64() < 0.5 { self.save_for_next } else { other.save_for_next },
            max_crew: if rng.next_f64() < 0.5 { self.max_crew } else { other.max_crew },
            h2o_thresh: if rng.next_f64() < 0.5 { self.h2o_thresh } else { other.h2o_thresh },
            bio_thresh: if rng.next_f64() < 0.5 { self.bio_thresh } else { other.bio_thresh },
            min_stamina: if rng.next_f64() < 0.5 { self.min_stamina } else { other.min_stamina },
            low_stock_bias: if rng.next_f64() < 0.5 { self.low_stock_bias } else { other.low_stock_bias },
        }
    }

    pub fn mutate(&self, rng: &mut Rng) -> Self {
        let mut g = *self;
        let n_ops = 1 + usize::from(rng.next_f64() < 0.45);
        for _ in 0..n_ops {
            let r = rng.next_f64();
            if r < 0.35 {
                let i = rng.idx(g.queue.len());
                g.queue[i] = ACTIONS[rng.idx(ACTIONS.len())];
            } else if r < 0.55 {
                let i = rng.idx(g.queue.len());
                let j = rng.idx(g.queue.len());
                g.queue.swap(i, j);
            } else if r < 0.65 {
                g.save_for_next = !g.save_for_next;
            } else if r < 0.76 {
                g.max_crew = MAX_CREW_OPTS[rng.idx(MAX_CREW_OPTS.len())];
            } else if r < 0.86 {
                g.h2o_thresh = THRESH_OPTS[rng.idx(THRESH_OPTS.len())];
            } else if r < 0.93 {
                g.bio_thresh = THRESH_OPTS[rng.idx(THRESH_OPTS.len())];
            } else if r < 0.97 {
                g.min_stamina = STAM_OPTS[rng.idx(STAM_OPTS.len())];
            } else {
                g.low_stock_bias = BIAS_OPTS[rng.idx(BIAS_OPTS.len())];
            }
        }
        g
    }

    #[inline]
    pub fn step(&self, g: &mut Game, log: &mut EpLog) {
        tend_crew(g, false, self.min_stamina, self.low_stock_bias);
        handle_ship(g, log, self.max_crew, self.h2o_thresh, self.bio_thresh);
        if log.done_mask == 0xFF || has_builder_busy(g) {
            return;
        }
        for i in 0..self.queue.len() {
            let bit = 1u8 << i;
            if (log.done_mask & bit) != 0 {
                continue;
            }
            match self.queue[i] {
                Action::Upgrade(to_ty) => {
                    let Some(from_ty) = to_ty.upgraded_from() else {
                        log.done_mask |= bit;
                        continue;
                    };
                    let mut target_cost = None;
                    for mi in 1..g.machines.len() {
                        let m = &g.machines[mi];
                        if m.ty == from_ty && m.next.is_none() && m.build_left <= 0.0 && g.better_of(m).is_some() {
                            target_cost = Some(g.upgrade_cost(m));
                            break;
                        }
                    }
                    let Some(cost) = target_cost else {
                        log.done_mask |= bit;
                        continue;
                    };
                    if g.parts >= cost {
                        if try_upgrade(g, log, from_ty) {
                            log.done_mask |= bit;
                            return;
                        }
                    } else if self.save_for_next {
                        return;
                    }
                }
                Action::Build(ty) => {
                    if free_plot(g).is_none() {
                        log.done_mask |= bit;
                        continue;
                    }
                    if g.parts >= ty.spec().cost {
                        if try_build(g, log, ty) {
                            log.done_mask |= bit;
                            return;
                        }
                    } else if self.save_for_next {
                        return;
                    }
                }
            }
        }
    }

    pub fn format_queue(&self) -> String {
        let mut s = String::from("[");
        for (i, a) in self.queue.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            s.push('\'');
            s.push_str(&a.fmt_short());
            s.push('\'');
        }
        s.push(']');
        s
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ArchiveEntry {
    pub niche_id: usize,
    pub niche: &'static str,
    pub genome: Genome,
    pub fitness: f64,
    pub train_mean: f64,
    pub found_at: usize,
}

#[derive(Clone, Debug)]
pub struct ValidatedNiche {
    pub entry: ArchiveEntry,
    pub runs: Vec<EpResult>,
}

#[derive(Clone, Debug)]
pub struct EvolvePayload {
    pub total_evals: usize,
    pub total_episodes: usize,
    pub improvements: usize,
    pub validated: Vec<ValidatedNiche>,
}

#[inline]
fn classify_niche_accum(
    used_reactor: bool,
    peak_crew_sum: usize,
    strong_sum: u32,
    n_seeds: usize,
) -> usize {
    let inv_n = 1.0 / n_seeds as f64;
    let avg_peak_crew = peak_crew_sum as f64 * inv_n;
    let avg_strong = strong_sum as f64 * inv_n;
    let pwr_idx = usize::from(used_reactor);
    let crew_idx = usize::from(avg_peak_crew > 4.2);
    let tech_idx = if avg_strong < 1.5 {
        0
    } else if avg_strong < 3.5 {
        1
    } else {
        2
    };
    pwr_idx * 6 + crew_idx * 3 + tech_idx
}

#[inline]
fn eval_genome(
    tmpl: &Game,
    genome: &Genome,
    seeds: &[i32],
    max_days: u32,
    dt: f64,
) -> (f64, f64, usize) {
    let mut day_sum = 0u64;
    let mut saved_sum = 0u64;
    let mut used_reactor = false;
    let mut peak_crew_sum = 0usize;
    let mut strong_sum = 0u32;

    for &sd in seeds {
        let r = sim_episode(tmpl, sd, max_days, dt, |g, log| genome.step(g, log));
        day_sum += r.day as u64;
        saved_sum += r.saved as u64;
        peak_crew_sum += r.peak_crew;
        if r.built[MachType::Reactor as usize] + r.upgraded[MachType::Reactor as usize] > 0 {
            used_reactor = true;
        }
        strong_sum += (r.built[MachType::Reactor as usize]
            + r.upgraded[MachType::Reactor as usize]
            + r.built[MachType::Still as usize]
            + r.upgraded[MachType::Still as usize]
            + r.built[MachType::Algae as usize]
            + r.upgraded[MachType::Algae as usize]
            + r.built[MachType::Greenhouse as usize]
            + r.upgraded[MachType::Greenhouse as usize]) as u32;
    }
    let inv_n = 1.0 / seeds.len() as f64;
    let mean_day = day_sum as f64 * inv_n;
    let avg_saved = saved_sum as f64 * inv_n;
    let niche_id = classify_niche_accum(used_reactor, peak_crew_sum, strong_sum, seeds.len());
    (mean_day + avg_saved * 0.001, mean_day, niche_id)
}

fn expand_starters(base: &[Genome]) -> Vec<Genome> {
    let mut out = Vec::new();
    for g in base {
        out.push(*g);
        for &n in &MAX_CREW_OPTS {
            if n != g.max_crew {
                let mut c = *g;
                c.max_crew = n;
                out.push(c);
            }
        }
        let has_reactor = g
            .queue
            .iter()
            .any(|a| matches!(a, Action::Build(MachType::Reactor) | Action::Upgrade(MachType::Reactor)));
        if has_reactor {
            let mut c = *g;
            for a in &mut c.queue {
                if matches!(a, Action::Build(MachType::Reactor) | Action::Upgrade(MachType::Reactor))
                {
                    *a = Action::Build(MachType::Battery);
                }
            }
            out.push(c);
        } else {
            for at in [1usize, 3usize] {
                let mut c = *g;
                for i in (at + 1..c.queue.len()).rev() {
                    c.queue[i] = c.queue[i - 1];
                }
                c.queue[at] = Action::Upgrade(MachType::Reactor);
                out.push(c);
            }
        }
    }
    out
}

struct SearchArchive {
    total_evals: usize,
    total_episodes: usize,
    improvements: usize,
    archive: [Option<ArchiveEntry>; NUM_NICHES],
}

fn run_single_search(
    tmpl: &Game,
    evo_seed: i32,
    evals: usize,
    train_seeds: &[i32],
    max_days: u32,
    dt: f64,
    base_starters: &[Genome],
) -> SearchArchive {
    let mut evo_rng = Rng::new(evo_seed);
    let starters = expand_starters(base_starters);
    let total_evals = evals + starters.len();
    let init_pop = if starters.is_empty() {
        (total_evals / 4).clamp(24, 80)
    } else {
        starters.len()
    };

    let mut archive: [Option<ArchiveEntry>; NUM_NICHES] = [None; NUM_NICHES];
    let mut filled: [usize; NUM_NICHES] = [0; NUM_NICHES];
    let mut n_filled = 0usize;
    let mut improvements = 0usize;
    let mut seen: HashSet<GenomeKey> = HashSet::with_capacity(total_evals * 2);

    for i in 0..total_evals {
        let g = if i < init_pop || n_filled == 0 {
            if i < starters.len() {
                starters[i]
            } else {
                let mut cand = Genome::random(&mut evo_rng);
                for _ in 0..8 {
                    if !seen.contains(&cand.key()) {
                        break;
                    }
                    cand = Genome::random(&mut evo_rng);
                }
                cand
            }
        } else {
            let mut cand = {
                let ia = filled[evo_rng.idx(n_filled)];
                if evo_rng.next_f64() < 0.3 && n_filled >= 2 {
                    let ib = filled[evo_rng.idx(n_filled)];
                    archive[ia]
                        .unwrap()
                        .genome
                        .crossover(&archive[ib].unwrap().genome, &mut evo_rng)
                        .mutate(&mut evo_rng)
                } else {
                    archive[ia].unwrap().genome.mutate(&mut evo_rng)
                }
            };
            for _ in 0..8 {
                if !seen.contains(&cand.key()) {
                    break;
                }
                let ia = filled[evo_rng.idx(n_filled)];
                cand = archive[ia].unwrap().genome.mutate(&mut evo_rng);
            }
            cand
        };
        seen.insert(g.key());

        let (fitness, train_mean, niche_id) = eval_genome(tmpl, &g, train_seeds, max_days, dt);
        let replace = match archive[niche_id] {
            None => {
                filled[n_filled] = niche_id;
                n_filled += 1;
                true
            }
            Some(cur) => fitness > cur.fitness,
        };
        if replace {
            archive[niche_id] = Some(ArchiveEntry {
                niche_id,
                niche: NICHE_NAMES[niche_id],
                genome: g,
                fitness,
                train_mean,
                found_at: i,
            });
            improvements += 1;
        }
    }

    SearchArchive {
        total_evals,
        total_episodes: total_evals * train_seeds.len(),
        improvements,
        archive,
    }
}

fn merge_raw_archives(archives: Vec<SearchArchive>) -> SearchArchive {
    let mut best: [Option<ArchiveEntry>; NUM_NICHES] = [None; NUM_NICHES];
    let mut total_evals = 0usize;
    let mut total_episodes = 0usize;
    let mut improvements = 0usize;
    for a in archives {
        total_evals += a.total_evals;
        total_episodes += a.total_episodes;
        improvements += a.improvements;
        for nid in 0..NUM_NICHES {
            if let Some(entry) = a.archive[nid] {
                let replace = match best[nid] {
                    None => true,
                    Some(cur) => entry.fitness > cur.fitness,
                };
                if replace {
                    best[nid] = Some(entry);
                }
            }
        }
    }
    SearchArchive {
        total_evals,
        total_episodes,
        improvements,
        archive: best,
    }
}

fn validate_archive(
    tmpl: &Game,
    merged: SearchArchive,
    test_seeds: &[i32],
    max_days: u32,
    dt: f64,
    jobs: usize,
) -> EvolvePayload {
    let entries: Vec<ArchiveEntry> = merged.archive.into_iter().flatten().collect();
    let n_entries = entries.len();
    let n_seeds = test_seeds.len();
    let total = n_entries * n_seeds;
    let jobs = jobs.max(1).min(total.max(1));

    let next_task = AtomicUsize::new(0);
    let mut flat: Vec<Option<EpResult>> = vec![None; total];

    thread::scope(|s| {
        let handles: Vec<_> = (0..jobs)
            .map(|_| {
                let next_ref = &next_task;
                let entries_ref = &entries;
                s.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let idx = next_ref.fetch_add(1, Ordering::Relaxed);
                        if idx >= total {
                            break;
                        }
                        let ei = idx / n_seeds;
                        let si = idx % n_seeds;
                        let genome = entries_ref[ei].genome;
                        let r = sim_episode(tmpl, test_seeds[si], max_days, dt, |g, log| {
                            genome.step(g, log)
                        });
                        local.push((idx, r));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            for (idx, r) in h.join().unwrap() {
                flat[idx] = Some(r);
            }
        }
    });

    let validated = entries
        .into_iter()
        .enumerate()
        .map(|(ei, entry)| {
            let start = ei * n_seeds;
            let runs = flat[start..start + n_seeds]
                .iter()
                .map(|r| r.unwrap())
                .collect();
            ValidatedNiche { entry, runs }
        })
        .collect();

    EvolvePayload {
        total_evals: merged.total_evals,
        total_episodes: merged.total_episodes + total,
        improvements: merged.improvements,
        validated,
    }
}

pub struct EvolveConfig {
    pub evals: usize,
    pub train_seeds: usize,
    pub test_seeds: Vec<i32>,
    pub max_days: u32,
    pub dt: f64,
    pub evo_seed: i32,
    pub restarts: usize,
    pub polish: usize,
    pub jobs: usize,
}

pub fn run_evolve(cfg: &EvolveConfig) -> EvolvePayload {
    let (tmpl, _) = post_intro_template_dt(cfg.dt);
    let n = cfg.restarts.max(1);
    let jobs = cfg.jobs.max(1).min(n);
    let train1: Vec<i32> = (101..101 + cfg.train_seeds as i32).collect();

    let next_restart = AtomicUsize::new(0);
    let mut first: Vec<Option<SearchArchive>> = (0..n).map(|_| None).collect();
    thread::scope(|s| {
        let handles: Vec<_> = (0..jobs)
            .map(|_| {
                let train_ref = &train1;
                let next_ref = &next_restart;
                let tmpl_ref = &tmpl;
                s.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let i = next_ref.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            break;
                        }
                        let a = run_single_search(
                            tmpl_ref,
                            cfg.evo_seed + i as i32,
                            cfg.evals,
                            train_ref,
                            cfg.max_days,
                            cfg.dt,
                            &[],
                        );
                        local.push((i, a));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            for (i, a) in h.join().unwrap() {
                first[i] = Some(a);
            }
        }
    });
    let first: Vec<SearchArchive> = first.into_iter().map(|v| v.unwrap()).collect();

    if cfg.polish == 0 {
        let merged = merge_raw_archives(first);
        return validate_archive(&tmpl, merged, &cfg.test_seeds, cfg.max_days, cfg.dt, cfg.jobs);
    }

    let first_evals: usize = first.iter().map(|a| a.total_evals).sum();
    let first_eps: usize = first.iter().map(|a| a.total_episodes).sum();
    let mut champs: Vec<Genome> = Vec::new();
    let mut champ_keys: HashSet<GenomeKey> = HashSet::new();
    for a in &first {
        for entry in a.archive.iter().flatten() {
            if champ_keys.insert(entry.genome.key()) {
                champs.push(entry.genome);
            }
        }
    }

    let train2: Vec<i32> = (201..201 + (cfg.train_seeds * 2) as i32).collect();
    let next_polish = AtomicUsize::new(0);
    let mut second: Vec<Option<SearchArchive>> = (0..n).map(|_| None).collect();
    thread::scope(|s| {
        let handles: Vec<_> = (0..jobs)
            .map(|_| {
                let train_ref = &train2;
                let champs_ref = &champs;
                let next_ref = &next_polish;
                let tmpl_ref = &tmpl;
                s.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let i = next_ref.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            break;
                        }
                        let slice: Vec<Genome> = champs_ref
                            .iter()
                            .skip(i)
                            .step_by(n)
                            .copied()
                            .collect();
                        let a = run_single_search(
                            tmpl_ref,
                            cfg.evo_seed + 1000 + i as i32,
                            cfg.polish,
                            train_ref,
                            cfg.max_days,
                            cfg.dt,
                            &slice,
                        );
                        local.push((i, a));
                    }
                    local
                })
            })
            .collect();
        for h in handles {
            for (i, a) in h.join().unwrap() {
                second[i] = Some(a);
            }
        }
    });
    let mut merged = merge_raw_archives(second.into_iter().map(|v| v.unwrap()).collect());
    merged.total_evals += first_evals;
    merged.total_episodes += first_eps;
    validate_archive(&tmpl, merged, &cfg.test_seeds, cfg.max_days, cfg.dt, cfg.jobs)
}

pub fn median_u32(vals: &mut [u32]) -> f64 {
    vals.sort_unstable();
    let n = vals.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        vals[n / 2] as f64
    } else {
        (vals[n / 2 - 1] + vals[n / 2]) as f64 * 0.5
    }
}
