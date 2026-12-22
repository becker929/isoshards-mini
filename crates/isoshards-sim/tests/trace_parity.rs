use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use isoshards_sim::{
    slot_from_str, CargoId, Game, IdeaId, LandId, MachType, SimEvent,
};

// ---------------------------------------------------------------------------
// Minimal zero-dependency JSON parser for `rules_trace.json`
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    fn as_obj(&self) -> &BTreeMap<String, Json> {
        match self {
            Json::Obj(m) => m,
            _ => panic!("expected object"),
        }
    }
    fn as_arr(&self) -> &[Json] {
        match self {
            Json::Arr(a) => a,
            _ => panic!("expected array"),
        }
    }
    fn as_str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            _ => panic!("expected string"),
        }
    }
    fn as_f64(&self) -> f64 {
        match self {
            Json::Num(n) => *n,
            _ => panic!("expected number"),
        }
    }
    fn as_u32(&self) -> u32 {
        self.as_f64().round() as u32
    }
    fn as_i32(&self) -> i32 {
        self.as_f64().round() as i32
    }
    fn as_usize(&self) -> usize {
        self.as_f64().round() as usize
    }
    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(&b.to_string()),
            Json::Num(n) => out.push_str(&n.to_string()),
            Json::Str(s) => out.push_str(&format!("{s:?}")),
            Json::Arr(v) => {
                out.push('[');
                for (i, x) in v.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    x.write(out);
                }
                out.push(']');
            }
            Json::Obj(m) => {
                out.push('{');
                for (i, (k, x)) in m.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&format!("{k:?}:"));
                    x.write(out);
                }
                out.push('}');
            }
        }
    }
    fn as_bool(&self) -> bool {
        match self {
            Json::Bool(b) => *b,
            _ => panic!("expected bool"),
        }
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self { b: s.as_bytes(), i: 0 }
    }
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Json {
        self.skip_ws();
        match self.b[self.i] {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => Json::Str(self.parse_str()),
            b't' => {
                self.i += 4;
                Json::Bool(true)
            }
            b'f' => {
                self.i += 5;
                Json::Bool(false)
            }
            b'n' => {
                self.i += 4;
                Json::Null
            }
            _ => self.parse_num(),
        }
    }
    fn parse_str(&mut self) -> String {
        assert_eq!(self.b[self.i], b'"');
        self.i += 1;
        let mut out = Vec::new();
        while self.b[self.i] != b'"' {
            if self.b[self.i] == b'\\' {
                self.i += 1;
                let c = match self.b[self.i] {
                    b'"' => b'"',
                    b'\\' => b'\\',
                    b'/' => b'/',
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    other => other,
                };
                out.push(c);
                self.i += 1;
            } else {
                out.push(self.b[self.i]);
                self.i += 1;
            }
        }
        self.i += 1;
        String::from_utf8(out).unwrap()
    }
    fn parse_num(&mut self) -> Json {
        let start = self.i;
        while self.i < self.b.len() {
            let c = self.b[self.i];
            if c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.i += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).unwrap();
        Json::Num(s.parse::<f64>().unwrap())
    }
    fn parse_arr(&mut self) -> Json {
        self.i += 1;
        let mut v = Vec::new();
        self.skip_ws();
        if self.b[self.i] == b']' {
            self.i += 1;
            return Json::Arr(v);
        }
        loop {
            v.push(self.parse());
            self.skip_ws();
            if self.b[self.i] == b',' {
                self.i += 1;
            } else {
                assert_eq!(self.b[self.i], b']');
                self.i += 1;
                return Json::Arr(v);
            }
        }
    }
    fn parse_obj(&mut self) -> Json {
        self.i += 1;
        let mut m = BTreeMap::new();
        self.skip_ws();
        if self.b[self.i] == b'}' {
            self.i += 1;
            return Json::Obj(m);
        }
        loop {
            self.skip_ws();
            let k = self.parse_str();
            self.skip_ws();
            assert_eq!(self.b[self.i], b':');
            self.i += 1;
            let v = self.parse();
            m.insert(k, v);
            self.skip_ws();
            if self.b[self.i] == b',' {
                self.i += 1;
            } else {
                assert_eq!(self.b[self.i], b'}');
                self.i += 1;
                return Json::Obj(m);
            }
        }
    }
}

fn round6(v: f64) -> f64 {
    format!("{:.6}", v).parse::<f64>().unwrap()
}

/// Twelve recorded games. If this fails and you did not mean to change a rule, you broke one.
/// If you did mean to: `BLESS=1 cargo test --release -p isoshards-sim` records the same orders
/// again under the new rules, and you commit `rules_trace.json` with the change.
#[test]
fn all_12_reference_traces_match_exactly() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let trace_path = manifest_dir.join("../../rules_trace.json");
    let raw = fs::read_to_string(&trace_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {}", trace_path.display(), e));
    let root = Parser::new(&raw).parse();
    let runs = root.as_obj()["runs"].as_arr();
    assert_eq!(runs.len(), 12, "expected 12 reference runs");

    let cols = [
        "tick", "day", "pwr", "h2o", "o2", "bio", "used", "mood", "ore", "idea", "parts",
        "machines", "lands", "crew", "saved",
    ];

    let bless = std::env::var_os("BLESS").is_some();
    let mut blessed: Vec<Json> = Vec::new();

    for run_val in runs {
        let run = run_val.as_obj();
        let seed = run["seed"].as_i32();
        let orders = run["orders"].as_arr();
        let marks = run["marks"].as_arr();

        let mut game = Game::new(seed);
        let mut order_idx = 0usize;
        let mut mark_idx = 0usize;
        let mut new_marks: Vec<Json> = Vec::new();
        let mut events: BTreeMap<String, u32> = BTreeMap::new();

        for t in 1..=48000u32 {
            if game.game_over {
                break;
            }
            if game.hold {
                game.hold = false;
            }
            game.step_sim(0.05, None);

            while order_idx < orders.len() && orders[order_idx].as_arr()[0].as_u32() == t {
                let ord = orders[order_idx].as_arr();
                let cmd = ord[1].as_str();
                match cmd {
                    "takeDrop" => {
                        let s = ord[2].as_str();
                        let id: u32 = s.strip_prefix("drop").unwrap().parse().unwrap();
                        game.take_drop(id);
                    }
                    "takeIdea" => {
                        let id = IdeaId::from_str(ord[2].as_str()).unwrap();
                        game.take_idea(id);
                    }
                    "takeCargo" => {
                        let id = CargoId::from_str(ord[2].as_str()).unwrap();
                        game.take_cargo(id);
                    }
                    "takeCrew" => {
                        game.take_crew_by_name(ord[2].as_str());
                    }
                    "takeDeal" => {
                        let idx = ord[2].as_usize();
                        game.take_deal(idx);
                    }
                    "assign" => {
                        let ci = ord[2].as_usize();
                        let slot = slot_from_str(ord[3].as_str()).unwrap();
                        game.assign_crew_to_slot(ci, slot, true);
                    }
                    "gift" => {
                        game.parts += 60.0;
                        game.ore += 6.0;
                        game.idea += 30.0;
                        game.pwr = game.pwr.max(60.0);
                        game.h2o = game.h2o.max(60.0);
                        game.o2 = game.o2.max(60.0);
                        game.bio = game.bio.max(60.0);
                    }
                    "buyLand" => {
                        let id = LandId::from_str(ord[2].as_str()).unwrap();
                        game.buy_land(id);
                    }
                    "upgrade" => {
                        let slot = slot_from_str(ord[2].as_str()).unwrap();
                        if game
                            .get_machine(slot)
                            .map(|m| m.ty == MachType::Beacon)
                            .unwrap_or(false)
                        {
                            game.parts += 100.0;
                        }
                        game.upgrade_slot(slot);
                    }
                    "tune" => {
                        let slot = slot_from_str(ord[2].as_str()).unwrap();
                        game.tune_slot(slot);
                    }
                    "build" => {
                        let slot = slot_from_str(ord[2].as_str()).unwrap();
                        let ty = MachType::from_str(ord[3].as_str()).unwrap();
                        game.build(slot, ty);
                    }
                    other => panic!("seed {} tick {}: unknown order {}", seed, t, other),
                }
                order_idx += 1;
            }

            for ev in game.events.drain(..) {
                let key = match ev {
                    SimEvent::Sound(s) => s.as_str(),
                    SimEvent::Day(_) => "day",
                    SimEvent::Shift => "shift",
                    SimEvent::Died(_) => "died",
                    SimEvent::Won => "won",
                    SimEvent::Over => "over",
                    SimEvent::Low => continue,
                };
                *events.entry(key.to_string()).or_insert(0) += 1;
            }

            if t % 400 == 0 {
                let got = [
                    t as f64,
                    game.day as f64,
                    round6(game.pwr),
                    round6(game.h2o),
                    round6(game.o2),
                    round6(game.bio),
                    round6(game.used),
                    round6(game.mood),
                    round6(game.ore),
                    round6(game.idea),
                    round6(game.parts),
                    game.machines.len() as f64,
                    game.lands.len() as f64,
                    game.crew_now() as f64,
                    game.saved as f64,
                ];
                if bless {
                    new_marks.push(Json::Arr(got.iter().map(|&n| Json::Num(n)).collect()));
                    continue;
                }
                assert!(
                    mark_idx < marks.len(),
                    "seed {} tick {}: extra mark beyond reference ({})",
                    seed,
                    t,
                    marks.len()
                );
                let exp = marks[mark_idx].as_arr();
                for c in 0..cols.len() {
                    let e = exp[c].as_f64();
                    let g = got[c];
                    assert_eq!(
                        g,
                        e,
                        "seed {} tick {} col '{}' mismatch: expected {} got {} (full exp={:?}, got={:?})",
                        seed,
                        t,
                        cols[c],
                        e,
                        g,
                        exp.iter().map(|v| v.as_f64()).collect::<Vec<_>>(),
                        got
                    );
                }
                mark_idx += 1;
            }
        }

        if bless {
            let text = |v: Vec<String>| Json::Arr(v.into_iter().map(Json::Str).collect());
            let types: BTreeSet<String> = game.machines.iter().map(|m| m.ty.as_str().to_string()).collect();
            let mut new = run.clone();
            new.insert("marks".into(), Json::Arr(new_marks));
            new.insert("orders".into(), Json::Arr(orders[..order_idx].to_vec()));
            new.insert("day".into(), Json::Num(game.day as f64));
            new.insert("won".into(), Json::Num(game.won as f64));
            new.insert("over".into(), Json::Bool(game.game_over));
            new.insert("types".into(), text(types.into_iter().collect()));
            new.insert("ideas".into(), text(game.ideas.iter().map(|i| i.as_str().to_string()).collect()));
            new.insert("events".into(), Json::Obj(events.into_iter().map(|(k, n)| (k, Json::Num(n as f64))).collect()));
            blessed.push(Json::Obj(new));
            continue;
        }

        assert_eq!(
            mark_idx,
            marks.len(),
            "seed {}: mark count mismatch",
            seed
        );
        assert_eq!(
            order_idx,
            orders.len(),
            "seed {}: unconsumed orders ({} of {})",
            seed,
            order_idx,
            orders.len()
        );
        assert_eq!(game.day, run["day"].as_u32(), "seed {}: day mismatch", seed);
        assert_eq!(game.won, run["won"].as_u32(), "seed {}: won mismatch", seed);
        assert_eq!(
            game.game_over,
            run["over"].as_bool(),
            "seed {}: over mismatch",
            seed
        );

        let exp_types: Vec<String> = run["types"]
            .as_arr()
            .iter()
            .map(|v| v.as_str().to_string())
            .collect();
        let got_types: Vec<String> = game
            .machines
            .iter()
            .map(|m| m.ty.as_str().to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        assert_eq!(got_types, exp_types, "seed {}: types mismatch", seed);

        let exp_ideas: Vec<String> = run["ideas"]
            .as_arr()
            .iter()
            .map(|v| v.as_str().to_string())
            .collect();
        let got_ideas: Vec<String> = game
            .ideas
            .iter()
            .map(|i| i.as_str().to_string())
            .collect();
        assert_eq!(got_ideas, exp_ideas, "seed {}: ideas mismatch", seed);

        let exp_events: BTreeMap<String, u32> = run["events"]
            .as_obj()
            .iter()
            .map(|(k, v)| (k.clone(), v.as_u32()))
            .collect();
        assert_eq!(events, exp_events, "seed {}: events mismatch", seed);

        println!(
            "seed {:2}: PASS (day={}, won={}, marks={}, orders={}, machines={}, lands={})",
            seed,
            game.day,
            game.won,
            marks.len(),
            orders.len(),
            game.machines.len(),
            game.lands.len()
        );
    }

    if bless {
        let mut out = root.as_obj().clone();
        out.insert("runs".into(), Json::Arr(blessed));
        let mut text = String::new();
        Json::Obj(out).write(&mut text);
        fs::write(&trace_path, text).unwrap();
        println!("wrote {}", trace_path.display());
    }
}
