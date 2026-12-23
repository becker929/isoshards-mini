use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::time::Instant;

use isoshards_eval::eval::{
    median_u32, run_evolve, run_fixed, EpResult, EvolveConfig, EvolvePayload, FixedPolicy,
    NUM_NICHES,
};
use isoshards_eval::play::{print_evolved, print_ladder, Setup};
use isoshards_eval::sim::{DeathCause, MachType, NUM_MACH_TYPES};

struct Args {
    ladder: bool,
    evolve_all: bool,
    person: bool,
    evolve: bool,
    evals: usize,
    train_seeds: usize,
    seeds: usize,
    first_seed: i32,
    max_days: u32,
    evo_seed: i32,
    restarts: usize,
    polish: usize,
    jobs: usize,
    dt: f64,
    json_out: Option<String>,
    replay: Option<String>,
    orders: bool,
}

fn parse_args() -> Args {
    let default_jobs = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(6);
    let mut a = Args {
        ladder: false,
        evolve_all: false,
        person: false,
        evolve: false,
        evals: 320,
        train_seeds: 4,
        seeds: 20,
        first_seed: 1,
        max_days: 50,
        evo_seed: 7,
        restarts: 1,
        polish: 0,
        jobs: default_jobs,
        dt: 0.05,
        json_out: None,
        replay: None,
        orders: false,
    };
    let mut days_given = false;
    let argv: Vec<String> = env::args().collect();
    let mut i = 1;
    while i < argv.len() {
        let flag = argv[i].as_str();
        let next = |i: &mut usize| -> &str {
            *i += 1;
            argv.get(*i)
                .map(|s| s.as_str())
                .unwrap_or_else(|| panic!("Missing value for {flag}"))
        };
        match flag {
            "--evolve" => a.evolve = true,
            "--ladder" => a.ladder = true,
            "--evolve-all" => a.evolve_all = true,
            "--person" => a.person = true,
            "--evals" => a.evals = next(&mut i).parse().expect("invalid --evals"),
            "--train-seeds" => {
                a.train_seeds = next(&mut i).parse().expect("invalid --train-seeds")
            }
            "--seeds" => a.seeds = next(&mut i).parse().expect("invalid --seeds"),
            "--first-seed" => a.first_seed = next(&mut i).parse().expect("invalid --first-seed"),
            "--max-days" => {
                a.max_days = next(&mut i).parse().expect("invalid --max-days");
                days_given = true;
            }
            "--evo-seed" => a.evo_seed = next(&mut i).parse().expect("invalid --evo-seed"),
            "--restarts" => a.restarts = next(&mut i).parse().expect("invalid --restarts"),
            "--polish" => a.polish = next(&mut i).parse().expect("invalid --polish"),
            "--jobs" => a.jobs = next(&mut i).parse().expect("invalid --jobs"),
            "--dt" => a.dt = next(&mut i).parse().expect("invalid --dt"),
            "--replay" => a.replay = Some(next(&mut i).to_string()),
            "--orders" => a.orders = true,
            "--json" => a.json_out = Some(next(&mut i).to_string()),
            "-h" | "--help" => {
                eprintln!(
                    "Usage: isoshards-eval [--evolve] [--evals N] [--train-seeds N] [--seeds N] \
                     [--first-seed N] [--max-days N] [--evo-seed N] [--restarts N] [--polish N] \
                     [--jobs N] [--dt F] [--json PATH]\n\
                     The whole game, with land, ideas and the beacon (60 days unless --max-days):\n  \
                     isoshards-eval --ladder [--person]        simple players, from nothing to a sensible plan\n  \
                     isoshards-eval --evolve-all [--person]    evolve plans in 12 niches, check them on unseen seeds\n  \
                     --person plays with slow, human-like hands\n\
                     Games people played, as the page recorded them:\n  \
                     isoshards-eval --replay FILE_OR_FOLDER [--orders] [--json PATH]"
                );
                std::process::exit(0);
            }
            other => panic!("Unknown flag: {other}"),
        }
        i += 1;
    }
    if (a.ladder || a.evolve_all) && !days_given {
        a.max_days = 60;
    }
    a
}

fn top_death(runs: &[EpResult]) -> &'static str {
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for r in runs {
        let key = if r.death_cause != DeathCause::None {
            r.death_cause.as_str()
        } else if r.capped {
            "survived"
        } else {
            "unknown"
        };
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(_, c)| c)
        .map(|(k, _)| k)
        .unwrap_or("unknown")
}

fn avg_builds_str(runs: &[EpResult]) -> String {
    let n = runs.len() as f64;
    let mut totals = [0u32; NUM_MACH_TYPES];
    for r in runs {
        for i in 0..NUM_MACH_TYPES {
            totals[i] += (r.built[i] + r.upgraded[i]) as u32;
        }
    }
    let mut items: Vec<(u32, usize)> = totals
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(i, &c)| (c, i))
        .collect();
    items.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    items.truncate(4);
    if items.is_empty() {
        return "none".to_string();
    }
    items
        .into_iter()
        .map(|(c, i)| {
            let name = MachType::from_u8(i as u8).map_or("?", MachType::as_str);
            format!("{}:{:.1}", name, c as f64 / n)
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_fixed(
    data: &[(FixedPolicy, Vec<EpResult>)],
    seeds: &[i32],
    max_days: u32,
    elapsed_ms: f64,
) {
    let total_eps = data.len() * seeds.len();
    let eps_per_s = total_eps as f64 / (elapsed_ms / 1000.0).max(1e-9);
    println!(
        "\n=== Isoshards Mini Rust Balance Harness ({} seeds, cap {}d, {:.2}ms, {:.0} ep/s) ===\n",
        seeds.len(),
        max_days,
        elapsed_ms,
        eps_per_s
    );
    println!(
        "{:<18} {:<10} {:>5} {:>5} {:>8} {:>6}  Top Death Cause",
        "Policy", "Tier", "Med", "Mean", "Range", "Win%"
    );
    println!("{}", "-".repeat(86));

    let arch_indices: Vec<usize> = data
        .iter()
        .enumerate()
        .filter(|(_, (p, _))| p.tier == "archetype")
        .map(|(i, _)| i)
        .collect();
    let mut win_share = vec![0.0f64; data.len()];
    for si in 0..seeds.len() {
        let best_day = arch_indices
            .iter()
            .map(|&pi| data[pi].1[si].day)
            .max()
            .unwrap_or(0);
        let winners: Vec<usize> = arch_indices
            .iter()
            .copied()
            .filter(|&pi| data[pi].1[si].day == best_day)
            .collect();
        let share = 1.0 / winners.len() as f64;
        for w in winners {
            win_share[w] += share;
        }
    }

    let mut medians = vec![0.0f64; data.len()];
    for (pi, (p, runs)) in data.iter().enumerate() {
        let mut days: Vec<u32> = runs.iter().map(|r| r.day).collect();
        let med = median_u32(&mut days);
        medians[pi] = med;
        let mean = days.iter().sum::<u32>() as f64 / days.len() as f64;
        let min_d = *days.first().unwrap_or(&0);
        let max_d = *days.last().unwrap_or(&0);
        let rng = format!("{min_d}-{max_d}");
        let win_str = if p.tier == "archetype" {
            format!("{:5.1}%", win_share[pi] / seeds.len() as f64 * 100.0)
        } else {
            "    -".to_string()
        };
        println!(
            "{:<18} {:<10} {:5.1} {:5.1} {:>8} {:>6}  {}",
            p.name,
            p.tier,
            med,
            mean,
            rng,
            win_str,
            top_death(runs)
        );
    }

    let top_arch = *arch_indices
        .iter()
        .max_by(|&&a, &&b| win_share[a].total_cmp(&win_share[b]))
        .unwrap();
    let best_arch = *arch_indices
        .iter()
        .max_by(|&&a, &&b| medians[a].total_cmp(&medians[b]))
        .unwrap();
    let top_pct = win_share[top_arch] / seeds.len() as f64 * 100.0;
    let viable = arch_indices
        .iter()
        .filter(|&&i| win_share[i] / seeds.len() as f64 >= 0.10)
        .count();
    let reactive_med = data
        .iter()
        .position(|(p, _)| p.name == "reactive_triage")
        .map(|i| medians[i].max(1.0))
        .unwrap_or(1.0);
    let ladder = medians[best_arch] / reactive_med;
    let flag = top_pct > 60.0 || viable < 3;
    println!(
        "\nVerdict: {} — top winner {} ({:.1}%), ladder {:.2}x\n",
        if flag {
            "FLAG (dominant)"
        } else {
            "PASS (diverse)"
        },
        data[top_arch].0.name,
        top_pct,
        ladder
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_fixed_json(path: &str, data: &[(FixedPolicy, Vec<EpResult>)], seeds: &[i32], max_days: u32) {
    let mut s = String::from("{\n  \"seeds\": ");
    s.push_str(&format!("{},\n  \"max_days\": {},\n  \"stats\": {{\n", seeds.len(), max_days));
    for (pi, (p, runs)) in data.iter().enumerate() {
        let mut days: Vec<u32> = runs.iter().map(|r| r.day).collect();
        let med = median_u32(&mut days);
        let mean = days.iter().sum::<u32>() as f64 / days.len() as f64;
        if pi > 0 {
            s.push_str(",\n");
        }
        s.push_str(&format!(
            "    \"{}\": {{\"tier\": \"{}\", \"median\": {:.1}, \"mean\": {:.1}, \"min\": {}, \"max\": {}, \"top_death\": \"{}\"}}",
            p.name, p.tier, med, mean, days[0], days[days.len() - 1], json_escape(top_death(runs))
        ));
    }
    s.push_str("\n  }\n}\n");
    fs::write(path, s).expect("failed to write JSON");
    println!("Wrote JSON report -> {path}");
}

struct EvolveRow<'a> {
    niche: &'a str,
    med: f64,
    mean: f64,
    min_d: u32,
    max_d: u32,
    win_pct: f64,
    builds: String,
    top_death: &'static str,
    idx: usize,
}

fn compute_evolve_rows<'a>(payload: &'a EvolvePayload, n_test: usize) -> Vec<EvolveRow<'a>> {
    let mut win_share = vec![0.0f64; payload.validated.len()];
    for si in 0..n_test {
        let best_day = payload
            .validated
            .iter()
            .map(|v| v.runs[si].day)
            .max()
            .unwrap_or(0);
        let winners: Vec<usize> = payload
            .validated
            .iter()
            .enumerate()
            .filter(|(_, v)| v.runs[si].day == best_day)
            .map(|(i, _)| i)
            .collect();
        let share = 1.0 / winners.len() as f64;
        for w in winners {
            win_share[w] += share;
        }
    }

    let mut rows: Vec<EvolveRow> = payload
        .validated
        .iter()
        .enumerate()
        .map(|(idx, v)| {
            let mut days: Vec<u32> = v.runs.iter().map(|r| r.day).collect();
            let med = median_u32(&mut days);
            let mean = days.iter().sum::<u32>() as f64 / days.len() as f64;
            EvolveRow {
                niche: v.entry.niche,
                med,
                mean,
                min_d: *days.first().unwrap_or(&0),
                max_d: *days.last().unwrap_or(&0),
                win_pct: win_share[idx] / n_test as f64 * 100.0,
                builds: avg_builds_str(&v.runs),
                top_death: top_death(&v.runs),
                idx,
            }
        })
        .collect();
    rows.sort_by(|a, b| b.med.total_cmp(&a.med).then_with(|| b.mean.total_cmp(&a.mean)));
    rows
}

fn print_evolve(payload: &EvolvePayload, rows: &[EvolveRow], cfg: &EvolveConfig, elapsed_ms: f64) {
    let n_test = cfg.test_seeds.len();
    let eps_per_s = payload.total_episodes as f64 / (elapsed_ms / 1000.0).max(1e-9);
    println!(
        "\n=== Rust MAP-Elites ({} genomes x {} train seeds -> {} test seeds, cap {}d, {:.1}ms, {:.0} ep/s) ===",
        payload.total_evals, cfg.train_seeds, n_test, cfg.max_days, elapsed_ms, eps_per_s
    );
    println!(
        "Archive filled: {}/{} niches ({} archive updates)\n",
        payload.validated.len(),
        NUM_NICHES,
        payload.improvements
    );

    println!(
        "{:<26} {:>5} {:>5} {:>7} {:>6}  Avg Builds / Upgrades",
        "Niche (pwr__crew__tech)", "Med", "Mean", "Range", "Win%"
    );
    println!("{}", "-".repeat(92));
    for r in rows {
        let rng = format!("{}-{}", r.min_d, r.max_d);
        println!(
            "{:<26} {:5.1} {:5.1} {:>7} {:5.1}%  {}",
            r.niche, r.med, r.mean, rng, r.win_pct, r.builds
        );
    }

    if let Some(top) = rows.first() {
        let best_med = top.med;
        let within: Vec<&str> = rows
            .iter()
            .filter(|r| r.med >= best_med * 0.90)
            .map(|r| r.niche)
            .collect();
        let viable: Vec<&str> = rows
            .iter()
            .filter(|r| r.win_pct >= 10.0)
            .map(|r| r.niche)
            .collect();
        let top_win = rows
            .iter()
            .max_by(|a, b| a.win_pct.total_cmp(&b.win_pct))
            .unwrap();
        let peak_of = |pat: &str| {
            rows.iter()
                .filter(|r| r.niche.contains(pat))
                .map(|r| r.med)
                .fold(0.0f64, f64::max)
        };
        let share_of = |pat: &str| -> f64 {
            rows.iter()
                .filter(|r| r.niche.contains(pat))
                .map(|r| r.win_pct)
                .sum()
        };
        println!("\n--- Unbiased Dominant-Strategy Verdict (Held-Out Seeds) ---");
        println!("Peak niche:             {} (median {:.1}d)", top.niche, top.med);
        println!("Top seed winner:        {} ({:.1}% of test seeds)", top_win.niche, top_win.win_pct);
        println!("Niches within 10% peak: {} ({})", within.len(), within.join(", "));
        println!("Niches >=10% seed wins: {} ({})", viable.len(), viable.join(", "));
        println!(
            "Axis peaks (median d):  solar {:.1}d vs reactor {:.1}d  |  lean(<=4) {:.1}d vs tall(>=5) {:.1}d",
            peak_of("solar__"),
            peak_of("reactor__"),
            peak_of("__lean__"),
            peak_of("__tall__")
        );
        println!(
            "Axis seed wins:         solar {:.1}% vs reactor {:.1}%  |  lean {:.1}% vs tall {:.1}%",
            share_of("solar__"),
            share_of("reactor__"),
            share_of("__lean__"),
            share_of("__tall__")
        );
        let g = &payload.validated[top.idx].entry.genome;
        println!("\nBest evolved genome [{}]:", top.niche);
        println!(
            "  queue={}  saveForNext={}  maxCrew={}  h2o<{:.0}  bio<{:.0}  stam>={:.0}  bias<{:.0}\n",
            g.format_queue(),
            g.save_for_next,
            g.max_crew,
            g.h2o_thresh,
            g.bio_thresh,
            g.min_stamina,
            g.low_stock_bias
        );
    }
}

fn write_evolve_json(
    path: &str,
    payload: &EvolvePayload,
    rows: &[EvolveRow],
    cfg: &EvolveConfig,
    elapsed_ms: f64,
) {
    let eps_per_s = payload.total_episodes as f64 / (elapsed_ms / 1000.0).max(1e-9);
    let mut s = format!(
        "{{\n  \"total_evals\": {},\n  \"total_episodes\": {},\n  \"improvements\": {},\n  \"max_days\": {},\n  \"elapsed_ms\": {:.2},\n  \"eps_per_sec\": {:.1},\n  \"niches\": [\n",
        payload.total_evals, payload.total_episodes, payload.improvements, cfg.max_days, elapsed_ms, eps_per_s
    );
    for (i, r) in rows.iter().enumerate() {
        let entry = &payload.validated[r.idx].entry;
        let g = &entry.genome;
        if i > 0 {
            s.push_str(",\n");
        }
        s.push_str(&format!(
            "    {{\"niche\": \"{}\", \"train_mean\": {:.2}, \"median\": {:.1}, \"mean\": {:.1}, \"min\": {}, \"max\": {}, \"win_pct\": {:.1}, \"top_death\": \"{}\", \"avg_builds\": \"{}\", \"queue\": \"{}\", \"save_for_next\": {}, \"max_crew\": {}, \"h2o_thresh\": {:.0}, \"bio_thresh\": {:.0}, \"min_stamina\": {:.0}, \"low_stock_bias\": {:.0}}}",
            r.niche,
            entry.train_mean,
            r.med,
            r.mean,
            r.min_d,
            r.max_d,
            r.win_pct,
            json_escape(r.top_death),
            json_escape(&r.builds),
            json_escape(&g.format_queue()),
            g.save_for_next,
            g.max_crew,
            g.h2o_thresh,
            g.bio_thresh,
            g.min_stamina,
            g.low_stock_bias
        ));
    }
    s.push_str("\n  ]\n}\n");
    fs::write(path, s).expect("failed to write JSON");
    println!("Wrote JSON report -> {path}");
}

fn main() {
    let args = parse_args();
    if let Some(path) = &args.replay {
        let fine = isoshards_eval::replay::run(path.as_ref(), args.orders, args.json_out.as_deref());
        std::process::exit(i32::from(!fine));
    }
    if args.ladder || args.evolve_all {
        let t0 = Instant::now();
        let setup = Setup {
            seeds: (args.first_seed..args.first_seed + args.seeds as i32).collect(),
            days: args.max_days,
            jobs: args.jobs,
            person: args.person,
        };
        if args.ladder {
            print_ladder(&setup);
        }
        if args.evolve_all {
            let polish = if args.polish > 0 { args.polish } else { 120 };
            print_evolved(&setup, args.restarts.max(6), args.evals, polish, args.evo_seed);
        }
        println!("{:.1}s", t0.elapsed().as_secs_f64());
        return;
    }
    let t0 = Instant::now();
    let seeds: Vec<i32> = (args.first_seed..args.first_seed + args.seeds as i32).collect();

    if args.evolve {
        let cfg = EvolveConfig {
            evals: args.evals,
            train_seeds: args.train_seeds,
            test_seeds: seeds,
            max_days: args.max_days,
            dt: args.dt,
            evo_seed: args.evo_seed,
            restarts: args.restarts,
            polish: args.polish,
            jobs: args.jobs,
        };
        let payload = run_evolve(&cfg);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let rows = compute_evolve_rows(&payload, cfg.test_seeds.len());
        print_evolve(&payload, &rows, &cfg, ms);
        if let Some(p) = &args.json_out {
            write_evolve_json(p, &payload, &rows, &cfg, ms);
        }
    } else {
        let data = run_fixed(&seeds, args.max_days, args.dt, args.jobs);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        print_fixed(&data, &seeds, args.max_days, ms);
        if let Some(p) = &args.json_out {
            write_fixed_json(p, &data, &seeds, args.max_days);
        }
    }
}
