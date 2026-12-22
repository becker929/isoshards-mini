//! Every number the page needs to show, as JSON. The page keeps only its words and drawings,
//! so a price changed in `tables.rs` changes in the menus too.

use crate::*;

fn list<T>(items: impl IntoIterator<Item = T>, f: impl Fn(T) -> String) -> String {
    format!("[{}]", items.into_iter().map(f).collect::<Vec<_>>().join(","))
}

fn low<T: core::fmt::Debug>(v: T) -> String {
    format!("\"{}\"", format!("{v:?}").to_lowercase())
}

fn pair(p: (f64, f64)) -> String {
    format!("[{},{}]", p.0, p.1)
}

fn goods(g: Good, n: f64) -> String {
    format!("[{},{}]", low(g), n)
}

fn machine(ty: MachType) -> String {
    let t = ty.spec();
    let mut o = format!(
        "\"{}\":{{\"kind\":\"{}\",\"name\":\"{}\",\"cost\":{},\"shifts\":{}",
        t.id, t.kind.as_str(), t.name, t.cost, t.shifts
    );
    for (k, on) in [
        ("passive", t.passive), ("one", t.one), ("sun", t.sun), ("night", t.night), ("wind", t.wind), ("idea", t.idea),
    ] {
        if on {
            o += &format!(",\"{k}\":true");
        }
    }
    for (k, v) in [
        ("wear", t.wear), ("out", t.out), ("keeps", t.keeps), ("raw", t.raw), ("grow", t.grow), ("crop", t.crop),
        ("feed", t.feed), ("think", t.think), ("shop", t.shop), ("dig", t.dig), ("power", t.power),
        ("water", t.water), ("mood", t.mood),
    ] {
        if v != 0.0 {
            o += &format!(",\"{k}\":{v}");
        }
    }
    if let Some(l) = t.land {
        o += &format!(",\"land\":\"{}\"", l.as_str());
    }
    if let Some(up) = ty.upgrade_target() {
        o += &format!(",\"up\":\"{}\"", up.as_str());
    }
    o + "}"
}

pub fn rules_json() -> String {
    let types = (0..NUM_MACH_TYPES as u8)
        .filter_map(MachType::from_u8)
        .map(machine)
        .collect::<Vec<_>>()
        .join(",");
    let low_marks = STOCK_KINDS
        .iter()
        .map(|k| format!("\"{}\":{}", k.as_str(), k.low_threshold()))
        .collect::<Vec<_>>()
        .join(",");
    let lands = list(&LAND_SPECS, |l| {
        format!(
            "{{\"id\":\"{}\",\"name\":\"{}\",\"cost\":{},\"shifts\":{},\"needs\":{},\"box\":{:?},\"near\":{},\"far\":{}}}",
            l.id.as_str(), l.name, l.cost, l.shifts, l.needs, l.box_rect, pair(l.near), pair(l.far)
        )
    });
    let slots = list(&SLOTS, |s| {
        format!(
            "{{\"id\":\"{}\",\"x\":{},\"z\":{},\"rx\":{},\"rz\":{},\"land\":\"{}\",\"panel\":{{\"px\":{},\"pz\":{},\"wx\":{},\"wz\":{}}}}}",
            s.name, s.x, s.z, s.rx, s.rz, s.land.map_or("", |l| l.as_str()), s.px, s.pz, s.wx, s.wz
        )
    });
    let crew = list(FIRST_CREW.iter().chain(&ROSTER), |c| {
        format!("[\"{}\",\"{}\",{}]", c.name, c.spec.as_str(), low(c.trait_kind))
    });
    let cargo = list((0..=CargoId::Cat as u8).filter_map(CargoId::from_u8), |c| match c.give() {
        Some((g, n)) => format!("{{\"id\":\"{}\",\"good\":{},\"give\":{}}}", c.as_str(), low(g), n),
        None => format!("{{\"id\":\"{}\"}}", c.as_str()),
    });
    let deals = list(&DEALS, |d| {
        format!("{{\"give\":{},\"get\":{}}}", goods(d.give_good, d.give_amt), goods(d.get_good, d.get_amt))
    });
    format!(
        "{{\"shiftSec\":{SHIFT_SEC},\"dayShifts\":{DAY_SHIFTS},\"cycle\":{CYCLE},\"supplyAt\":{SUPPLY_AT:?},\"crewAt\":{CREW_AT:?},\
         \"beaconStages\":{BEACON_STAGES},\"worn\":{WORN},\"levels\":{LEVELS:?},\"low\":{{{low_marks}}},\
         \"partsPos\":{},\"shipPos\":{},\"types\":{{{types}}},\"lands\":{lands},\"slots\":{slots},\"homes\":{},\
         \"crew\":{crew},\"cargo\":{cargo},\"deals\":{deals},\"ideas\":{},\"goals\":{},\"weather\":{}}}",
        pair(PARTS_POS),
        pair(SHIP_POS),
        list(HOMES, pair),
        list(ALL_IDEAS, |i| format!("\"{}\"", i.as_str())),
        list(GOALS, |(g, pay)| format!("{{\"id\":{},\"pay\":{}}}", low(g), pay)),
        list(
            [WeatherId::Storm, WeatherId::Cold, WeatherId::Bright, WeatherId::Rocks, WeatherId::Bug, WeatherId::Trader],
            low
        ),
    )
}
