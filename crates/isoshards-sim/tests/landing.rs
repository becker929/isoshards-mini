//! The start of a game: nothing happens to you until your base stands.

use isoshards_sim::*;

fn wait(g: &mut Game, secs: f64) {
    for _ in 0..(secs / 0.05) as u32 {
        g.step_sim(0.05, None);
    }
}

#[test]
fn an_untouched_game_waits_forever() {
    let mut g = Game::new(7);
    wait(&mut g, 3600.0);
    assert!(g.landing() && !g.game_over && g.crew_now() == 3);
    assert_eq!((g.time, g.h2o, g.o2), (0.0, 85.0, 90.0));
}

#[test]
fn the_habitat_comes_first_and_stays_at_home() {
    let mut g = Game::new(7);
    assert!(!g.build(1, MachType::Solar));
    assert!(!g.build(CELLS as u8, MachType::Hab));
    assert!(g.build(3, MachType::Hab));
    assert!(!g.build(4, MachType::Hab));
    wait(&mut g, 10.0);
    let (h, s) = (*g.hab().unwrap(), *g.world.slot(3));
    assert_eq!((h.x, h.z), (s.x, s.z));
    assert!(g.crew.iter().all(|c| (c.home_x - h.x).hypot(c.home_z - h.z) < 3.0));
}

#[test]
fn nobody_can_spend_the_parts_the_base_needs() {
    // Any order of builds must end in a base that keeps going
    for seed in 0..60 {
        let mut g = Game::new(seed);
        let mut d = Rng::new(seed + 77);
        assert!(g.build(d.idx(CELLS) as u8, MachType::Hab));
        for _ in 0..4000 {
            if !g.landing() {
                break;
            }
            let ty = MachType::from_u8(d.idx(NUM_MACH_TYPES) as u8).unwrap();
            g.build(d.idx(CELLS) as u8, ty);
            wait(&mut g, 0.2);
        }
        assert!(!g.landing(), "seed {seed}: stuck with {} parts, missing {:?}", g.parts, g.missing());
        assert!(g.missing().is_empty());
    }
}

#[test]
fn the_big_ship_pays_for_wishes() {
    let mut g = Game::new(3);
    g.settle(0, 0.05);
    g.stage("set shift 26");
    g.stage("land r1");
    g.stage("crew Tavi");
    g.stage("crew Nora");
    g.stage("machine home1 reactor");
    assert_eq!(g.wishes(), [true; 3]);
    let before = g.parts;
    g.next_shift();
    assert_eq!(g.parts, before + 16.0 + 3.0 * BIG_PARTS);
    assert!(g.helper && g.build_secs(1) < SHIFT_SEC);
}

/// A real game ended like this: the ice came, but the air was gone and one air maker was too slow
#[test]
fn a_supply_ship_saves_people_who_can_still_be_saved() {
    let mut g = Game::new(3);
    g.settle(0, 0.05);
    for line in ["set shift 20", "set h2o 0", "set o2 10", "set bio 50", "set pwr 100"] {
        assert!(g.stage(line), "{line}");
    }
    g.crew.iter_mut().for_each(|c| c.hp = 15.0);
    g.next_shift();
    wait(&mut g, 12.0);
    assert_eq!(g.crew_now(), 3);
    assert!(g.crew.iter().all(|c| c.hp > 50.0), "{:?}", g.crew.iter().map(|c| c.hp).collect::<Vec<_>>());
    assert!(g.notes.iter().any(|n| n.tale == Tale::Saved as u8));
}
