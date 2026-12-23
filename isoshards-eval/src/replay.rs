//! Plays recorded games again: `isoshards-eval --replay FILE_OR_FOLDER [--orders] [--json PATH]`.
//! Each file is what the page sent: `{"id": "...", "rules": "...", "tape": "base64"}`.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::sim::*;

/// The base at the end of one shift, or at the end of the game
pub struct Moment {
    day: u32,
    shift: u32,
    stocks: [f64; 4],
    parts: f64,
    ore: f64,
    mood: f64,
    crew: usize,
    machines: usize,
    lands: usize,
}

impl Moment {
    fn of(g: &Game) -> Self {
        Self {
            day: g.day, shift: g.shift, stocks: [g.pwr, g.h2o, g.o2, g.bio], parts: g.parts, ore: g.ore, mood: g.mood,
            crew: g.crew_now(), machines: g.machines.len(), lands: g.lands.len(),
        }
    }
}

pub struct Told {
    pub at: f64,
    pub day: u32,
    pub text: String,
    pub worked: bool,
}

pub struct Played {
    pub id: String,
    pub seed: i32,
    pub world: &'static str,
    pub game: Game,
    pub seconds: f64,
    pub moments: Vec<Moment>,
    pub orders: Vec<Told>,
    /// None: every fingerprint matched. Otherwise the day the replay went its own way.
    pub lost_on: Option<u32>,
    pub rules: String,
    pub reloads: u32,
}

impl Played {
    pub fn end(&self) -> &'static str {
        if self.game.won > 0 { "won" } else if self.game.game_over { "lost" } else { "left" }
    }
}

fn field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let rest = json.split_once(&format!("\"{key}\""))?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(&rest[..rest.find('"')?])
}

fn from_base64(text: &str) -> Option<Vec<u8>> {
    let (mut out, mut hold, mut bits) = (Vec::new(), 0u32, 0);
    for c in text.bytes().filter(|&c| c != b'=') {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        hold = (hold << 6 | u32::from(v)) & 0xffff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((hold >> bits) as u8);
        }
    }
    Some(out)
}

/// The order in words, told before it happens. None: nothing a reader cares about.
fn words(g: &Game, o: Order) -> Option<String> {
    let mach = |s: u8| g.get_machine(s).map_or("empty plot", |m| m.ty.as_str());
    let name = |c: u8| g.crew.get(c as usize).map_or("someone", |c| crew_name(c.name_id));
    let ground = |r: u8| g.world.regions.get(r as usize).map_or("?", |r| r.land.as_str());
    let place = |s: u8| g.world.slots.get(s as usize).map_or("?", |s| s.land.as_str());
    let ship = g.ship.as_ref();
    Some(match o {
        Order::Build(s, ty) => format!("build {} at s{s} ({})", ty.as_str(), place(s)),
        Order::Swap(s) => format!("make {} at s{s} stronger", mach(s)),
        Order::Improve(s) => format!("improve {} at s{s}", mach(s)),
        Order::TakeDown(s) => format!("take down {} at s{s}", mach(s)),
        Order::Open(r) => format!("open r{r} ({})", ground(r)),
        Order::Look(NOBODY, r) => format!("send someone to look at r{r} ({})", ground(r)),
        Order::Look(c, r) => format!("send {} to look at r{r} ({})", name(c), ground(r)),
        Order::Light => "light the beacon".into(),
        Order::Send(c, s) => format!("send {} to {} at s{s}", name(c), mach(s)),
        Order::Rest(c) => format!("send {} to rest", name(c)),
        Order::Cargo(id) => format!("take {} from the ship", id.as_str()),
        Order::Crew(n) => format!("welcome {}", ship.and_then(|s| s.crew[..s.crew_len].get(n as usize)).map_or("someone", |c| c.name)),
        Order::Deal(n) => format!("take deal {}", n + 1),
        Order::Dismiss => "send the ship away".into(),
        Order::Drop(_) => "pick up a rock".into(),
        Order::Idea(id) => format!("choose idea {}", id.as_str()),
        Order::PetCat => "pet the cat".into(),
        Order::Alone(c) => format!("change whether {} works alone", name(c)),
        Order::KeepGoing => "keep going".into(),
        Order::Speed(n) => format!("speed {n}x"),
        Order::Reload => "close the page and come back".into(),
        Order::Check(_) | Order::Hold(_) | Order::TapCrew(_) => return None,
    })
}

fn crew_name(id: u8) -> &'static str {
    FIRST_CREW.iter().chain(ROSTER.iter()).find(|c| c.id == id).map_or("someone", |c| c.name)
}

pub fn play(json: &str) -> Option<Played> {
    let id = field(json, "id")?.to_string();
    let rules = field(json, "rules")?.to_string();
    let mut r = Replay::new(&from_base64(field(json, "tape")?)?)?;
    let (mut moments, mut orders, mut reloads) = (Vec::new(), Vec::new(), 0);
    let mut shift = 0;
    loop {
        // Words need the game as it was just before the order, so look at a copy of the next one
        let before = r.peek(|g| {
            if g.shift != shift {
                shift = g.shift;
                moments.push(Moment::of(g));
            }
        });
        let Some(next) = before else { break };
        let text = words(&r.game, next);
        let (at, day) = (r.ticks as f64 * TICK, r.game.day);
        let worked = r.obey_next();
        reloads += u32::from(next == Order::Reload);
        if let Some(text) = text {
            orders.push(Told { at, day, text, worked });
        }
    }
    moments.push(Moment::of(&r.game));
    Some(Played {
        id, seed: r.seed, world: r.game.world.kind.as_str(), seconds: r.ticks as f64 * TICK, moments, orders, lost_on: r.lost_on, rules, reloads, game: r.game,
    })
}

fn files(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.into()];
    }
    let mut all: Vec<_> = std::fs::read_dir(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    all.sort();
    all
}

fn to_json(p: &Played) -> String {
    let moments: Vec<String> = p.moments.iter().map(|m| {
        let [pwr, h2o, o2, bio] = m.stocks;
        format!(
            "{{\"day\":{},\"shift\":{},\"pwr\":{pwr:.1},\"h2o\":{h2o:.1},\"o2\":{o2:.1},\"bio\":{bio:.1},\"parts\":{:.1},\"ore\":{:.1},\"mood\":{:.1},\"crew\":{},\"machines\":{},\"lands\":{}}}",
            m.day, m.shift, m.parts, m.ore, m.mood, m.crew, m.machines, m.lands
        )
    }).collect();
    let orders: Vec<String> = p.orders.iter()
        .map(|o| format!("{{\"at\":{:.2},\"day\":{},\"order\":\"{}\",\"worked\":{}}}", o.at, o.day, o.text, o.worked))
        .collect();
    format!(
        "{{\"id\":\"{}\",\"rules\":\"{}\",\"exact\":{},\"seed\":{},\"world\":\"{}\",\"end\":\"{}\",\"day\":{},\"seconds\":{:.1},\"reloads\":{},\"moments\":[{}],\"orders\":[{}]}}",
        p.id, p.rules, p.lost_on.is_none(), p.seed, p.world, p.end(), p.game.day, p.seconds, p.reloads, moments.join(","), orders.join(",")
    )
}

/// Replays them all and prints what happened. False: a game played under these rules did not replay.
pub fn run(path: &Path, show_orders: bool, json_out: Option<&str>) -> bool {
    let (mut all, mut broken) = (Vec::new(), 0);
    for f in files(path) {
        match std::fs::read_to_string(&f).ok().and_then(|s| play(&s)) {
            Some(p) => all.push(p),
            None => { broken += 1; println!("{}: not a recorded game", f.display()); }
        }
    }
    println!("{:10}{:8}{:>5} {:5}{:>8}{:>8}{:>10}{:>7}  replay", "game", "world", "day", "end", "minutes", "orders", "machines", "lands");
    for p in &all {
        let same = p.rules == RULES_ID;
        let note = match (p.lost_on, same) {
            (None, _) => "exact".to_string(),
            (Some(d), true) => format!("WENT WRONG on day {d}"),
            (Some(d), false) => format!("other rules, differs from day {d}"),
        };
        println!(
            "{:10}{:8}{:>5} {:5}{:>8.1}{:>8}{:>10}{:>7}  {note}",
            &p.id[..p.id.len().min(8)], p.world, p.game.day, p.end(), p.seconds / 60.0, p.orders.len(), p.game.machines.len(), p.game.lands.len()
        );
        if show_orders {
            for o in &p.orders {
                println!("    day {:>2} {:>7.1}s  {}{}", o.day, o.at, o.text, if o.worked { "" } else { "  (could not)" });
            }
        }
    }
    if !all.is_empty() {
        let mut days: Vec<u32> = all.iter().map(|p| p.game.day).collect();
        days.sort_unstable();
        let count = |end| all.iter().filter(|p| p.end() == end).count();
        println!("\n{} games: {} won, {} lost, {} left. Median last day {}.", all.len(), count("won"), count("lost"), count("left"), days[days.len() / 2]);
    }
    if broken > 0 {
        println!("{broken} files could not be read.");
    }
    if let Some(out) = json_out {
        let mut s = String::from("[\n");
        for (i, p) in all.iter().enumerate() {
            let _ = writeln!(s, "{}{}", to_json(p), if i + 1 < all.len() { "," } else { "" });
        }
        std::fs::write(out, s + "]\n").expect("cannot write the JSON");
    }
    all.iter().all(|p| p.lost_on.is_none() || p.rules != RULES_ID)
}
