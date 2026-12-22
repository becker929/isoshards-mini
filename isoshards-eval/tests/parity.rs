use isoshards_eval::eval::{post_intro_template, run_fixed};
use isoshards_eval::sim::Rng;

#[test]
fn deterministic_nothing_policy() {
    let (tmpl, _) = post_intro_template();
    let run_once = |sd: i32| {
        let mut g = tmpl.clone();
        g.rng = Rng::new(sd);
        let mut ticks = 0;
        while !g.game_over && g.day <= 30 && ticks < 40000 {
            g.step_sim(0.05, None);
            ticks += 1;
        }
        (g.day, g.saved, g.parts.to_bits())
    };
    for sd in 1..=5 {
        assert_eq!(run_once(sd), run_once(sd), "non-deterministic seed {sd}");
    }
}

#[test]
fn fixed_policies_run_cleanly() {
    let seeds: Vec<i32> = (1..=4).collect();
    let res = run_fixed(&seeds, 30, 0.05, 4);
    assert_eq!(res.len(), 9);
    for (p, runs) in &res {
        assert_eq!(runs.len(), 4, "wrong run count for {}", p.name);
        for r in runs {
            assert!(r.day >= 1 && r.day <= 30, "invalid day for {}", p.name);
        }
    }
}
