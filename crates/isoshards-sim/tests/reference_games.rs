//! Twelve games played by dice. If this fails and you did not mean to change a rule, you broke one.
//! If you did mean to: `BLESS=1 cargo test --release -p isoshards-sim` records them again under
//! the new rules, and you commit `rules_trace.txt` with the change.

use std::fmt::Write;

use isoshards_sim::*;

/// One order at random. Most fail, as most taps would; the ones that work make the game.
fn poke(g: &mut Game, d: &mut Rng) {
    let slot = d.idx(NUM_SLOTS) as u8;
    let region = d.idx(REGIONS) as u8;
    match d.idx(16) {
        0 | 1 => {
            let ty = MachType::from_u8(d.idx(NUM_MACH_TYPES) as u8).unwrap();
            g.build(slot, ty);
        }
        2 => drop(g.upgrade_slot(slot)),
        3 => drop(g.tune_slot(slot)),
        4 => {
            let who = g.best_scout(region);
            who.map(|c| g.look_at(c, region));
        }
        5 | 6 => drop(g.buy_land(region)),
        7 => {
            if g.idea_ready() {
                g.take_idea(g.idea_pool[0]);
            }
        }
        8 => {
            if let Some(s) = g.ship {
                match s.kind {
                    ShipKind::Supply if s.cargo_len > 0 => drop(g.take_cargo(s.cargo[d.idx(s.cargo_len)])),
                    ShipKind::Crew => drop(g.take_crew(0)),
                    _ => drop(g.take_deal(0)),
                }
            }
        }
        9 => {
            if let Some(id) = g.drops.first().map(|r| r.id) {
                g.take_drop(id);
            }
        }
        10 => drop(g.light_beacon()),
        11 if d.idx(30) == 0 => drop(g.scrap_slot(slot)),
        _ => {
            let bad = g.machines.iter().find(|m| m.troubled() && g.worker_on_slot(m.slot_id).is_none());
            if let Some(m) = bad.map(|m| m.slot_id) {
                if let Some(c) = g.best_crew_for(m) {
                    g.assign_crew_to_slot(c, m, true);
                }
            }
        }
    }
}

fn play(seed: i32) -> String {
    let mut g = Game::new(seed);
    g.settle(seed as u8 % CELLS as u8, 0.05);
    let mut d = Rng::new(seed + 9000);
    let mut out = format!("game {seed}, {} world\n", g.world.kind.as_str());
    let mut seen = 0u32;
    for t in 1..=48000u32 {
        if g.game_over {
            break;
        }
        g.hold = false;
        g.step_sim(0.05, None);
        seen += g.events.len() as u32;
        g.clear_events();
        if t % 4 == 0 {
            poke(&mut g, &mut d);
        }
        if t % 1200 == 0 {
            // A push, so the games get far enough to touch every rule
            g.parts += 45.0;
            g.ore += 6.0;
            g.idea += 30.0;
            for k in [&mut g.pwr, &mut g.h2o, &mut g.o2, &mut g.bio] {
                *k = k.max(60.0);
            }
        }
        if t % 2400 == 0 {
            assert!(g.links_are_fresh(), "game {seed}, step {t}: neighbors changed and nobody counted again");
            writeln!(
                out,
                "{t} day {} pwr {:.4} h2o {:.4} o2 {:.4} bio {:.4} used {:.4} mood {:.4} ore {:.4} parts {:.4} machines {} lands {} seen {} crew {} saved {} ideas {} light {:.2} events {seen}",
                g.day, g.pwr, g.h2o, g.o2, g.bio, g.used, g.mood, g.ore, g.parts,
                g.machines.len(), g.lands.len(), g.seen.count_ones(), g.crew_now(), g.saved, g.ideas.len(), g.light,
            )
            .unwrap();
        }
    }
    writeln!(out, "end: day {}, won {}, over {}, goals {}", g.day, g.won, g.game_over, g.done_mask.count_ones()).unwrap();
    out
}

#[test]
fn twelve_reference_games_have_not_changed() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../rules_trace.txt");
    let now: String = (1..=12).map(play).collect();
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(path, &now).unwrap();
        return;
    }
    let before = std::fs::read_to_string(path).unwrap();
    for (n, (a, b)) in before.lines().zip(now.lines()).enumerate() {
        assert_eq!(a, b, "rules_trace.txt line {}", n + 1);
    }
    assert_eq!(before.lines().count(), now.lines().count());
}
