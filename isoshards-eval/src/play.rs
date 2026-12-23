//! Automatic players for the whole game: land, ideas, weather, beacon.
//! `eval.rs` tests the small core of the game very fast. This one plays all of it,
//! and can play like a person: it looks up every two seconds and gives one order at a time.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::sim::*;

const DT: f64 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Build(MachType),
    Land(LandId),
    Swap(MachType),
}

impl Act {
    pub fn label(self) -> String {
        match self {
            Act::Build(t) => format!("B:{}", t.as_str()),
            Act::Land(l) => format!("L:{}", l.as_str()),
            Act::Swap(t) => format!("U:{}", t.as_str()),
        }
    }
}

/// "B:solar L:ice U:filter": build, open land, swap for the strong one.
pub fn acts(text: &str) -> Vec<Act> {
    text.split_whitespace()
        .map(|w| {
            let (op, x) = w.split_once(':').expect("an order looks like B:solar");
            match op {
                "B" => Act::Build(MachType::from_str(x).expect("unknown machine")),
                "L" => Act::Land(LandId::from_str(x).expect("unknown land")),
                "U" => Act::Swap(MachType::from_str(x).expect("unknown machine")),
                _ => panic!("unknown order {w}"),
            }
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub queue: Vec<Act>,
    /// Last is best liked
    pub habits: Vec<IdeaId>,
    pub crew: usize,
    pub h2o: f64,
    pub bio: f64,
    pub rest: f64,
    /// 0 never, 1 alongside the plan, 2 before anything else
    pub beacon: u8,
    /// Look at the neighbors before choosing a plot
    pub near: bool,
    pub idle: bool,
    pub tend_only: bool,
    pub no_boost: bool,
    /// Seconds between looks, and orders for the crew per look
    pub look: f64,
    pub thumbs: usize,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            queue: vec![], habits: vec![], crew: 6, h2o: 55.0, bio: 50.0, rest: 70.0, beacon: 0,
            near: true,
            idle: false, tend_only: false, no_boost: false, look: 0.4, thumbs: 2,
        }
    }
}

impl Plan {
    pub fn person(mut self) -> Self {
        self.look = 2.0;
        self.thumbs = 1;
        self
    }
}

#[derive(Clone, Debug, Default)]
pub struct Run {
    pub world: &'static str,
    pub day: u32,
    pub won: u32,
    pub parts: i64,
    pub saved: u32,
    pub goals: u32,
    pub machines: usize,
    pub why: &'static str,
    pub lands: u32,
    pub ideas: u32,
    pub peak: usize,
    pub used: BTreeMap<&'static str, u32>,
}

enum Did {
    Done,
    Wait,
    Later,
    Never,
}

fn plots(g: &Game) -> impl Iterator<Item = &Slot> + '_ {
    g.world.slots.iter().filter(|s| s.plot && g.region_open(s.region))
}

fn free_plots(g: &Game) -> impl Iterator<Item = &Slot> + '_ {
    plots(g).filter(|s| g.get_machine(s.id).is_none())
}

fn tend(g: &mut Game, p: &Plan) {
    if let Some(id) = g.drops.iter().find(|d| d.y <= 0.0).map(|d| d.id) {
        g.take_drop(id);
    }
    let mut orders = p.thumbs;
    let mut bad: Vec<Machine> = g
        .machines
        .iter()
        .filter(|m| m.troubled() && g.worker_on_slot(m.slot_id).is_none())
        .copied()
        .collect();
    bad.sort_by(|a, b| {
        (b.telegraph > 0.0)
            .cmp(&(a.telegraph > 0.0))
            .then(a.condition.total_cmp(&b.condition))
    });
    for m in bad {
        if orders == 0 {
            return;
        }
        if let Some(c) = g.best_crew_for(m.slot_id) {
            if g.assign_crew_to_slot(c, m.slot_id, false) {
                orders -= 1;
            }
        }
    }
    if p.no_boost {
        return;
    }
    for ci in 0..g.crew.len() {
        let c = g.crew[ci];
        if !c.alive {
            continue;
        }
        if orders == 0 {
            return;
        }
        if !matches!(c.state, CrewState::Idle | CrewState::Rest) || c.stamina < p.rest {
            continue;
        }
        let score = |m: &Machine| {
            let need = match m.kind {
                k if STOCK_KINDS.contains(&k) => g.stock_pct(k),
                _ if m.ty == MachType::Lab => 55.0,
                _ => 62.0,
            };
            need - if m.kind == c.spec { 14.0 } else { 0.0 } - if m.condition < 75.0 { 8.0 } else { 0.0 }
        };
        let slot = g
            .machines
            .iter()
            .filter(|m| {
                m.needs_crew()
                    && m.build_left == 0.0
                    && g.worker_on_slot(m.slot_id).is_none()
                    && !(g.eclipse && m.spec().sun)
            })
            .min_by(|a, b| score(a).total_cmp(&score(b)))
            .map(|m| m.slot_id);
        if let Some(slot) = slot {
            if g.assign_crew_to_slot(ci, slot, false) {
                orders -= 1;
            }
        }
    }
}

fn ships(g: &mut Game, p: &Plan) {
    let Some(s) = g.ship else { return };
    if s.picks < 1 || s.t < 2.2 {
        return;
    }
    match s.kind {
        ShipKind::Supply => {
            while let Some(s) = g.ship.filter(|s| s.picks > 0 && s.cargo_len > 0) {
                let want = if g.h2o < p.h2o {
                    CargoId::H2o
                } else if g.bio < p.bio {
                    CargoId::Bio
                } else {
                    CargoId::Parts
                };
                let on = &s.cargo[..s.cargo_len];
                let nice = [CargoId::Cat, CargoId::Books, CargoId::Tools, CargoId::Treats];
                let c = on
                    .iter()
                    .find(|&&c| c == want)
                    .or_else(|| on.iter().find(|c| nice.contains(c)))
                    .unwrap_or(&on[0]);
                if !g.take_cargo(*c) {
                    break;
                }
            }
        }
        ShipKind::Trader => {
            for d in &s.deals[..s.deals_len] {
                let fair = if d.give_good == Good::Parts {
                    g.good_amount(d.get_good) < 40.0
                } else {
                    d.give_good == Good::Ore || g.good_amount(d.give_good) > 75.0
                };
                if fair && g.can_deal(d) {
                    let i = g.ship.and_then(|s| s.deals[..s.deals_len].iter().position(|x| x == d));
                    if let Some(i) = i {
                        g.take_deal(i);
                    }
                }
            }
            g.dismiss_ship();
        }
        ShipKind::Crew => {
            if g.crew_now() < p.crew.min(g.max_crew()) && s.crew_len > 0 {
                let fresh = s.crew[..s.crew_len]
                    .iter()
                    .position(|w| !g.crew.iter().any(|c| c.alive && c.spec == w.spec));
                g.take_crew(fresh.unwrap_or(0));
            } else {
                g.dismiss_ship();
            }
        }
    }
}

fn plot_for(g: &Game, ty: MachType, near: bool) -> Option<u8> {
    let t = ty.spec();
    let want = t.land.or(match ty {
        MachType::Solar | MachType::Wind => Some(LandId::Ridge),
        _ if t.crop > 0.0 || t.feed > 0.0 => Some(LandId::Meadow),
        _ => None,
    });
    let score = |s: &Slot| {
        let links = if near { g.links_at(s.id, ty) } else { vec![] };
        let good: f64 = links.iter().map(|l| l.link.gain + l.link.mood / 40.0).sum();
        good + if want == Some(s.land) { 0.5 } else if s.land == LandId::Plain { 0.05 } else { 0.0 }
    };
    // The first one wins a tie
    let mut best: Option<(u8, f64)> = None;
    for s in free_plots(g).filter(|s| g.allowed(ty, s.id)) {
        let v = score(s);
        if best.map_or(true, |b| v > b.1) {
            best = Some((s.id, v));
        }
    }
    best.map(|b| b.0)
}

fn act(g: &mut Game, p: &Plan, a: Act, log: &mut Run) -> Did {
    match a {
        Act::Land(l) => {
            let regions = 1..REGIONS as u8;
            if !regions.clone().any(|r| g.world.regions[r as usize].land == l && g.own_land(r).is_none()) {
                return Did::Never;
            }
            let open: Vec<u8> = regions.clone().filter(|&r| g.can_open(r)).collect();
            if let Some(&r) = open.iter().find(|&&r| g.world.regions[r as usize].land == l) {
                if !g.buy_land(r) {
                    return Did::Wait;
                }
                log.lands += 1;
                return Did::Done;
            }
            // Not found yet: look at everything in reach first, then open a way further out
            if regions.clone().any(|r| g.can_look(r)) || g.crew.iter().any(|c| c.look.is_some()) {
                return Did::Later;
            }
            let new = |r: u8| (g.world.regions[r as usize].near & !g.seen).count_ones();
            let Some(&r) = open.iter().filter(|&&r| new(r) > 0).max_by_key(|&&r| new(r)) else {
                return Did::Later;
            };
            log.lands += u32::from(g.buy_land(r));
            return Did::Wait;
        }
        Act::Swap(from) => {
            let m = g
                .machines
                .iter()
                .find(|m| m.ty == from && m.next.is_none() && m.build_left == 0.0)
                .copied();
            let Some((m, to)) = m.and_then(|m| Some((m, g.better_of(&m)?))) else {
                return Did::Later;
            };
            if !g.upgrade_slot(m.slot_id) {
                return Did::Wait;
            }
            *log.used.entry(to.as_str()).or_default() += 1;
        }
        Act::Build(ty) => {
            if ty.spec().one && g.machines.iter().any(|m| m.ty == ty) {
                return Did::Never;
            }
            let Some(slot) = plot_for(g, ty, p.near) else { return Did::Later };
            if !g.build(slot, ty) {
                return Did::Wait;
            }
            *log.used.entry(ty.as_str()).or_default() += 1;
        }
    }
    Did::Done
}

fn plan(g: &mut Game, p: &Plan, done: &mut [bool], log: &mut Run) {
    if g.idea_ready() {
        let shown = &g.idea_pool[..g.idea_pool.len().min(3)];
        let planned = shown.iter().find(|i| {
            p.queue
                .iter()
                .any(|a| matches!(a, Act::Build(t) if t.required_idea() == Some(**i)))
        });
        let liking = |i: &IdeaId| p.habits.iter().position(|h| h == i).map_or(-1, |n| n as i32);
        // The first one wins a tie
        let pick = *planned.unwrap_or_else(|| shown.iter().rev().max_by_key(|i| liking(i)).unwrap());
        g.take_idea(pick);
        log.ideas += 1;
    }
    if p.beacon > 0 && g.can_light() && g.stock_pct(Kind::Pwr) > 85.0 {
        g.light_beacon();
    }
    let wants_land = p.beacon > 0 || p.queue.iter().zip(&*done).any(|(a, d)| !d && matches!(a, Act::Land(_)));
    let unseen = (1..REGIONS as u8).find(|&r| g.can_look(r));
    if let Some(r) = unseen.filter(|_| wants_land && !g.crew.iter().any(|c| c.look.is_some())) {
        let free = g.best_scout(r).filter(|&c| matches!(g.crew[c].state, CrewState::Idle | CrewState::Rest) && g.crew[c].stamina > 50.0);
        if let Some(c) = free {
            g.look_at(c, r);
            return;
        }
    }
    let jobs = g.machines.iter().filter(|m| m.work_left() > 0.0).count()
        + g.lands.iter().filter(|l| l.build_left > 0.0).count();
    if jobs >= if g.has_running(MachType::Dock) { 2 } else { 1 } {
        return;
    }
    let beacon = g.machines.iter().find(|m| m.ty == MachType::Beacon).copied();
    if p.beacon > 0 {
        match beacon {
            Some(b) if b.next.is_none() && b.build_left == 0.0 && g.better_of(&b).is_some() => {
                g.upgrade_slot(b.slot_id);
                if p.beacon > 1 {
                    return;
                }
            }
            None if g.land_open(LandId::Hill) => {
                if let Some(slot) = plot_for(g, MachType::Beacon, p.near) {
                    g.build(slot, MachType::Beacon);
                }
                if p.beacon > 1 {
                    return;
                }
            }
            _ => {}
        }
    }
    for (i, &a) in p.queue.iter().enumerate() {
        if done[i] {
            continue;
        }
        match act(g, p, a, log) {
            Did::Done => {
                done[i] = true;
                return;
            }
            Did::Never => done[i] = true,
            Did::Wait => return,
            Did::Later => {}
        }
    }
    // Plan finished: the hill, then better machines for whatever is scarcest
    if p.beacon > 0 && g.lands_open() >= 2 && !g.lands.iter().any(|l| g.world.regions[l.id as usize].land == LandId::Hill) {
        act(g, p, Act::Land(LandId::Hill), log);
        return;
    }
    let low = *STOCK_KINDS
        .iter()
        .min_by(|a, b| g.stock_pct(**a).total_cmp(&g.stock_pct(**b)))
        .unwrap();
    let need = |k: Kind| if STOCK_KINDS.contains(&k) { g.stock_pct(k) } else { 120.0 };
    let tune = g
        .machines
        .iter()
        .filter(|m| g.can_tune(m) && m.next.is_none() && m.build_left == 0.0)
        .min_by(|a, b| need(a.kind).total_cmp(&need(b.kind)).then(a.tune.cmp(&b.tune)))
        .copied();
    if let Some(m) = tune {
        let full = !free_plots(g).any(|s| s.land != LandId::Hill);
        if g.can_pay_tune(&m) && (m.kind == low || full) {
            g.tune_slot(m.slot_id);
            *log.used.entry("tune").or_default() += 1;
            return;
        }
    }
    if g.parts > 60.0 {
        let ty = match low {
            Kind::Pwr => MachType::Reactor,
            Kind::H2o => MachType::Still,
            Kind::O2 => MachType::Algae,
            _ => MachType::Greenhouse,
        };
        act(g, p, Act::Build(ty), log);
    }
}

pub fn play(p: &Plan, seed: i32, days: u32) -> Run {
    // The page draws its seed from one roll of the dice; do the same, so runs compare
    let first = (Rng::new(seed).next_f64() * 4294967296.0) as u32;
    let mut g = Game::new(first as i32);
    let mut n = 0;
    while (!g.intro_done || g.crew.len() < 3) && n < 4000 {
        g.step_sim(DT, None);
        n += 1;
    }
    let mut log = Run { peak: 3, world: g.world.kind.as_str(), ..Run::default() };
    let mut done = vec![false; p.queue.len()];
    let mut t = 0.0;
    while !g.game_over && g.day <= days {
        g.hold = false;
        t += DT;
        if t >= p.look {
            t = 0.0;
            log.peak = log.peak.max(g.crew_now());
            if !p.idle {
                tend(&mut g, p);
                if !p.tend_only {
                    ships(&mut g, p);
                    plan(&mut g, p, &mut done, &mut log);
                }
            }
        }
        g.step_sim(DT, None);
        g.clear_events();
    }
    log.day = g.day.min(days);
    log.won = g.won;
    log.parts = g.parts.floor() as i64;
    log.saved = g.saved;
    log.goals = g.done_mask.count_ones();
    log.machines = g.machines.len() - 1;
    log.why = g.death_log.last().map_or("alive", |d| d.as_str());
    log
}

/// Run `f` over the items on several threads and keep the order.
fn spread<T: Sync, R: Send>(items: &[T], jobs: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let out = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|sc| {
        for _ in 0..jobs.clamp(1, items.len().max(1)) {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(it) = items.get(i) else { break };
                let r = f(it);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|(i, _)| *i);
    v.into_iter().map(|(_, r)| r).collect()
}

const SENSIBLE: &str = "B:solar B:planter L:ice B:lab U:filter B:battery U:maker B:drill L:meadow B:orchard B:lounge U:planter L:ridge B:suntower B:bunks L:crater B:mine B:shop B:tower L:spring B:steam B:airtank B:pantry";

/// From doing nothing to a sensible plan.
pub fn ladder() -> Vec<(&'static str, Plan)> {
    let base = Plan::default;
    vec![
        ("nothing", Plan { idle: true, ..base() }),
        ("tends only", Plan { tend_only: true, no_boost: true, ..base() }),
        ("cheap, no land", Plan { queue: acts("B:solar B:planter B:battery"), ..base() }),
        ("strong, no land", Plan { queue: acts("B:battery U:filter U:maker B:planter U:planter U:solar B:algae"), crew: 5, ..base() }),
        ("sensible", Plan { queue: acts(SENSIBLE), crew: 7, ..base() }),
        ("ignores neighbors", Plan { queue: acts(SENSIBLE), crew: 7, near: false, ..base() }),
        ("sensible + beacon", Plan { queue: acts(SENSIBLE), crew: 7, beacon: 1, ..base() }),
        ("land first", Plan { queue: acts("L:ice L:meadow L:ridge B:drill B:orchard B:suntower B:lab U:maker U:filter B:lounge B:battery"), crew: 5, ..base() }),
    ]
}

pub struct Setup {
    pub seeds: Vec<i32>,
    pub days: u32,
    pub jobs: usize,
    pub person: bool,
}

fn run_all(plans: &[(String, Plan)], s: &Setup) -> Vec<Vec<Run>> {
    let games: Vec<(usize, i32)> = (0..plans.len())
        .flat_map(|i| s.seeds.iter().map(move |&q| (i, q)))
        .collect();
    let mut runs = spread(&games, s.jobs, |&(i, q)| play(&plans[i].1, q, s.days)).into_iter();
    plans.iter().map(|_| runs.by_ref().take(s.seeds.len()).collect()).collect()
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 { 0.0 } else { (v[(n - 1) / 2] + v[n / 2]) / 2.0 }
}

fn mean(r: &[Run], f: impl Fn(&Run) -> f64) -> f64 {
    r.iter().map(f).sum::<f64>() / r.len() as f64
}

fn print_line(name: &str, r: &[Run]) {
    let wins: Vec<f64> = r.iter().filter(|x| x.won > 0).map(|x| x.won as f64).collect();
    let mut why: BTreeMap<&str, usize> = BTreeMap::new();
    r.iter().for_each(|x| *why.entry(x.why).or_default() += 1);
    let first = r
        .iter()
        .map(|x| x.why)
        .rev()
        .max_by_key(|w| why[w])
        .unwrap_or("");
    println!(
        "{name:<18}{:5.0} {:>3}-{:<3} win {:3}%{:<8} lands {:3.1} crew {:4.1} ideas {:4.1} mach {:4.1} goals {:4.1} parts {:4.0}  {first}",
        median(r.iter().map(|x| x.day as f64).collect()),
        r.iter().map(|x| x.day).min().unwrap_or(0),
        r.iter().map(|x| x.day).max().unwrap_or(0),
        100 * wins.len() / r.len(),
        if wins.is_empty() { String::new() } else { format!(" day {:.0}", median(wins)) },
        mean(r, |x| x.lands as f64),
        mean(r, |x| x.peak as f64),
        mean(r, |x| x.ideas as f64),
        mean(r, |x| x.machines as f64),
        mean(r, |x| x.goals as f64),
        median(r.iter().map(|x| x.parts as f64).collect()),
    );
}

pub fn print_ladder(s: &Setup) {
    let plans: Vec<(String, Plan)> = ladder()
        .into_iter()
        .map(|(n, p)| (n.to_string(), if s.person { p.person() } else { p }))
        .collect();
    for ((name, _), runs) in plans.iter().zip(run_all(&plans, s)) {
        print_line(name, &runs);
        if name == "sensible + beacon" {
            for w in ALL_WORLDS {
                let some: Vec<Run> = runs.iter().filter(|r| r.world == w.as_str()).cloned().collect();
                if !some.is_empty() {
                    print_line(&format!("  {} world", w.as_str()), &some);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Evolving plans for the whole game
// ---------------------------------------------------------------------------

struct Dice(Rng);

impl Dice {
    fn n(&mut self, n: usize) -> usize {
        self.0.idx(n)
    }
    fn p(&mut self) -> f64 {
        self.0.next_f64()
    }
    fn pick<T: Clone>(&mut self, v: &[T]) -> T {
        v[self.n(v.len())].clone()
    }
    fn act(&mut self) -> Act {
        // Land and swaps matter more than any one machine, so they come up more often
        match self.n(56) {
            i @ 0..=33 => Act::Build(MachType::from_u8(1 + i as u8).unwrap()),
            i @ 34..=45 => Act::Land(ALL_LANDS[i % ALL_LANDS.len()]),
            i @ 46..=52 => Act::Swap(
                [MachType::Solar, MachType::Filter, MachType::Maker, MachType::Planter, MachType::Filter, MachType::Maker, MachType::Battery][i - 46],
            ),
            53 | 54 => Act::Build(MachType::Lab),
            _ => Act::Build(MachType::Bunks),
        }
    }
    fn fresh(&mut self) -> Plan {
        let queue = if self.p() < 0.35 {
            let mut q = acts(SENSIBLE);
            self.0.shuffle(&mut q);
            q
        } else {
            (0..22).map(|_| self.act()).collect()
        };
        let mut habits: Vec<IdeaId> = ALL_IDEAS
            .into_iter()
            .filter(|i| !(0..NUM_MACH_TYPES as u8).any(|t| MachType::from_u8(t).unwrap().required_idea() == Some(*i)))
            .collect();
        self.0.shuffle(&mut habits);
        Plan {
            queue,
            habits,
            crew: 3 + self.n(8),
            h2o: self.pick(&[25.0, 40.0, 55.0, 70.0]),
            bio: self.pick(&[25.0, 40.0, 55.0, 70.0]),
            rest: self.pick(&[50.0, 65.0, 80.0, 90.0]),
            beacon: self.n(3) as u8,
            ..Plan::default()
        }
    }
    fn mutate(&mut self, mut g: Plan) -> Plan {
        for _ in 0..1 + self.n(3) {
            let (r, i, j) = (self.p(), self.n(g.queue.len()), self.n(g.queue.len()));
            if r < 0.3 {
                g.queue[i] = self.act();
            } else if r < 0.5 {
                g.queue.swap(i, j);
            } else if r < 0.65 {
                let a = g.queue.remove(i);
                g.queue.insert(j, a);
            } else if r < 0.78 {
                g.crew = (g.crew as i32 + self.pick(&[-2, -1, 1, 2])).clamp(3, 12) as usize;
            } else if r < 0.84 {
                g.h2o = self.pick(&[25.0, 40.0, 55.0, 70.0]);
            } else if r < 0.9 {
                g.bio = self.pick(&[25.0, 40.0, 55.0, 70.0]);
            } else if r < 0.95 {
                g.rest = self.pick(&[50.0, 65.0, 80.0, 90.0]);
            } else {
                g.beacon = self.n(3) as u8;
            }
        }
        g
    }
    fn cross(&mut self, a: &Plan, b: &Plan) -> Plan {
        let c = 1 + self.n(20);
        let mut g = if self.p() < 0.5 { a.clone() } else { b.clone() };
        g.queue = a.queue.iter().take(c).chain(b.queue.iter().skip(c)).copied().collect();
        g
    }
}

type Best = BTreeMap<String, (Plan, f64)>;

fn niche(r: &[Run]) -> String {
    let lands = mean(r, |x| x.lands as f64);
    format!(
        "{}-{}-{}",
        if lands < 1.5 { "home" } else if lands < 3.5 { "some" } else { "wide" },
        if mean(r, |x| x.peak as f64) < 5.5 { "small" } else { "big" },
        if mean(r, |x| x.ideas as f64) >= 1.0 { "lab" } else { "plain" }
    )
}

fn search(evo: i32, seeds: &[i32], evals: usize, start: &[Plan], s: &Setup) -> Best {
    let mut d = Dice(Rng::new(evo));
    let mut best = Best::new();
    let fresh_for = if start.is_empty() { evals / 4 } else { 0 };
    for i in 0..evals + start.len() {
        let g = if let Some(p) = start.get(i) {
            p.clone()
        } else if i < fresh_for || best.is_empty() {
            d.fresh()
        } else {
            let pool: Vec<Plan> = best.values().map(|b| b.0.clone()).collect();
            let a = d.pick(&pool);
            let a = if d.p() < 0.3 { let b = d.pick(&pool); d.cross(&a, &b) } else { a };
            d.mutate(a)
        };
        let g = if s.person { g.person() } else { g };
        let runs: Vec<Run> = seeds.iter().map(|&q| play(&g, q, s.days)).collect();
        // Lasting long and finishing the beacon both count
        let fit = mean(&runs, |x| {
            x.day as f64 + if x.won > 0 { 12.0 + (s.days as f64 - x.won as f64) * 0.25 } else { 0.0 }
        });
        keep(&mut best, niche(&runs), g, fit);
    }
    best
}

fn keep(best: &mut Best, k: String, g: Plan, fit: f64) {
    if best.get(&k).map_or(true, |b| fit > b.1) {
        best.insert(k, (g, fit));
    }
}

pub fn print_evolved(s: &Setup, restarts: usize, evals: usize, polish: usize, evo: i32) {
    let ids: Vec<usize> = (0..restarts).collect();
    let champs: Vec<Plan> = spread(&ids, s.jobs, |&i| search(evo + i as i32, &[101, 102, 103], evals, &[], s))
        .into_iter()
        .flat_map(|b| b.into_values().map(|v| v.0))
        .collect();
    let mut best = Best::new();
    for b in spread(&ids, s.jobs, |&i| {
        let mine: Vec<Plan> = champs.iter().skip(i).step_by(restarts).cloned().collect();
        search(evo + 500 + i as i32, &[201, 202, 203, 204, 205], polish, &mine, s)
    }) {
        for (k, (g, f)) in b {
            keep(&mut best, k, g, f);
        }
    }
    let mut order: Vec<(String, (Plan, f64))> = best.into_iter().collect();
    order.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
    let plans: Vec<(String, Plan)> = order.into_iter().map(|(k, v)| (k, v.0)).collect();
    let mut total: BTreeMap<&str, u32> = BTreeMap::new();
    for ((name, p), runs) in plans.iter().zip(run_all(&plans, s)) {
        print_line(name, &runs);
        let mut used: BTreeMap<&str, u32> = BTreeMap::new();
        runs.iter().flat_map(|r| &r.used).for_each(|(k, n)| *used.entry(k).or_default() += n);
        let mut top: Vec<(&str, u32)> = used.into_iter().collect();
        top.sort_by_key(|t| std::cmp::Reverse(t.1));
        for (t, n) in &top {
            if *n as usize * 2 >= s.seeds.len() {
                *total.entry(t).or_default() += 1;
            }
        }
        let each: Vec<String> = top.iter().take(14).map(|(t, n)| format!("{t}{:.1}", *n as f64 / s.seeds.len() as f64)).collect();
        println!("                   {}", each.join(", "));
        println!("                   crew {} beacon {} plan {}", p.crew, p.beacon, p.queue.iter().map(|a| a.label()).collect::<Vec<_>>().join(" "));
    }
    let mut total: Vec<(&str, u32)> = total.into_iter().collect();
    total.sort_by_key(|t| std::cmp::Reverse(t.1));
    println!("built by how many of {} plans: {total:?}", plans.len());
}
