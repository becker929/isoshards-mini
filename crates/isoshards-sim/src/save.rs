//! Saving a base to bytes and back. A change to what is saved needs a new `SAVE_VERSION`.

use crate::*;

const SAVE_MAGIC: [u8; 4] = *b"ISOS";
const SAVE_VERSION: u16 = 5;

struct BinWriter {
    buf: Vec<u8>,
}

impl BinWriter {
    fn new() -> Self {
        Self { buf: Vec::with_capacity(4096) }
    }
    fn u8(&mut self, v: u8) { self.buf.push(v); }
    fn bool(&mut self, v: bool) { self.buf.push(if v { 1 } else { 0 }); }
    fn u16(&mut self, v: u16) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn u32(&mut self, v: u32) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn i32(&mut self, v: i32) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn f64(&mut self, v: f64) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn bot(&mut self, b: &Bot) {
        self.f64(b.x);
        self.f64(b.z);
        self.f64(b.y);
        self.u8(b.state as u8);
        self.u32(b.queue_idx as u32);
        self.f64(b.build_timer);
        self.f64(b.weld_tick);
        self.f64(b.intro_t);
        match b.target {
            None => { self.u8(0); self.u8(0); }
            Some(SiteId::Machine(s)) => { self.u8(1); self.u8(s); }
            Some(SiteId::Land(l)) => { self.u8(2); self.u8(l); }
        }
    }
}

struct BinReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    fn new(buf: &'a [u8]) -> Self { Self { buf, pos: 0 } }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.pos + n > self.buf.len() { return None; }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> { Some(self.take(1)?[0]) }
    fn bool(&mut self) -> Option<bool> { Some(self.u8()? != 0) }
    fn u16(&mut self) -> Option<u16> { Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?)) }
    fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn i32(&mut self) -> Option<i32> { Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn f64(&mut self) -> Option<f64> { Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?)) }
    fn bot(&mut self) -> Option<Bot> {
        let x = self.f64()?;
        let z = self.f64()?;
        let y = self.f64()?;
        let state = match self.u8()? {
            0 => BotState::Idle,
            1 => BotState::Fly,
            2 => BotState::Weld,
            _ => return None,
        };
        let queue_idx = self.u32()? as usize;
        let build_timer = self.f64()?;
        let weld_tick = self.f64()?;
        let intro_t = self.f64()?;
        let t_kind = self.u8()?;
        let t_val = self.u8()?;
        let target = match t_kind {
            0 => None,
            1 => Some(SiteId::Machine(t_val)),
            2 => Some(SiteId::Land(Some(t_val).filter(|&r| (r as usize) < REGIONS)?)),
            _ => return None,
        };
        Some(Bot { x, z, y, state, queue_idx, build_timer, weld_tick, intro_t, target })
    }
}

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

fn trait_from_u8(v: u8) -> Option<Trait> {
    match v {
        0 => Some(Trait::Quick),
        1 => Some(Trait::Handy),
        2 => Some(Trait::Sturdy),
        3 => Some(Trait::Sleeper),
        4 => Some(Trait::Cheer),
        5 => Some(Trait::Owl),
        6 => Some(Trait::Small),
        7 => Some(Trait::Lucky),
        _ => None,
    }
}

fn weather_from_u8(v: u8) -> Option<WeatherId> {
    match v {
        0 => Some(WeatherId::Storm),
        1 => Some(WeatherId::Cold),
        2 => Some(WeatherId::Bright),
        3 => Some(WeatherId::Rocks),
        4 => Some(WeatherId::Bug),
        5 => Some(WeatherId::Trader),
        _ => None,
    }
}

fn crew_def_by_id(id: u8) -> Option<CrewDef> {
    let idx = id as usize;
    if idx < FIRST_CREW.len() {
        Some(FIRST_CREW[idx])
    } else if idx - FIRST_CREW.len() < ROSTER.len() {
        Some(ROSTER[idx - FIRST_CREW.len()])
    } else {
        None
    }
}

impl Game {
    pub fn export_save(&self) -> Vec<u8> {
        let mut w = BinWriter::new();
        w.buf.extend_from_slice(&SAVE_MAGIC);
        w.u16(SAVE_VERSION);

        w.i32(self.world.seed);
        w.u16(self.seen);
        w.f64(self.light);
        w.bool(self.light_low);
        w.u16(self.notes.len() as u16);
        for n in &self.notes {
            w.u32(n.day);
            w.u8(n.tale);
            w.u8(n.what);
        }
        w.i32(self.rng.dice);
        w.f64(self.time);
        w.u32(self.shift);
        w.f64(self.shift_t);
        w.u32(self.day);
        w.bool(self.eclipse);
        w.f64(self.eclipse_mix);
        w.bool(self.game_over);
        w.bool(self.intro_done);
        w.u32(self.crew_intro_idx as u32);
        w.f64(self.crew_intro_timer);

        w.f64(self.pwr);
        w.f64(self.h2o);
        w.f64(self.o2);
        w.f64(self.bio);
        w.f64(self.used);
        w.f64(self.parts);
        w.f64(self.flow_pwr);
        w.f64(self.flow_h2o);
        w.f64(self.flow_o2);
        w.f64(self.flow_bio);

        w.bool(self.ran_low);
        w.u32(self.saved);
        w.f64(self.next_fault_timer);
        w.u32(self.roster_idx as u32);

        match self.ship {
            None => w.u8(0),
            Some(s) => {
                w.u8(1);
                w.u8(s.kind as u8);
                w.f64(s.t);
                w.u8(s.picks);
                w.u8(s.cargo_len as u8);
                for i in 0..s.cargo_len {
                    w.u8(s.cargo[i] as u8);
                }
                w.u8(s.crew_len as u8);
                for i in 0..s.crew_len {
                    w.u8(s.crew[i].id);
                }
                w.u8(s.deals_len as u8);
                for i in 0..s.deals_len {
                    let di = DEALS.iter().position(|x| x == &s.deals[i]).unwrap_or(0);
                    w.u8(di as u8);
                }
            }
        }

        w.bot(&self.bot);
        w.bot(&self.bot2);
        w.u32(self.queue);

        w.u16(self.machines.len() as u16);
        for m in &self.machines {
            w.u8(m.slot_id);
            w.u8(m.ty as u8);
            w.u8(m.stage);
            w.u8(m.tune);
            w.u32(m.q);
            w.f64(m.condition);
            w.f64(m.crop);
            w.f64(m.shake);
            w.f64(m.bump);
            w.f64(m.telegraph);
            w.f64(m.build_left);
            w.f64(m.build_total);
            w.f64(m.build_anim);
            w.bool(m.running);
            match m.next {
                None => w.u8(0),
                Some(n) => {
                    w.u8(1);
                    w.u8(n.ty as u8);
                    w.u8(n.tune);
                    w.f64(n.paid);
                    w.f64(n.left);
                    w.f64(n.total);
                }
            }
        }

        w.u16(self.crew.len() as u16);
        for c in &self.crew {
            w.u8(c.name_id);
            w.u8(c.spec as u8);
            w.u8(c.trait_kind as u8);
            w.f64(c.xp);
            w.bool(c.alone);
            w.f64(c.sick);
            w.u8(c.path_len as u8);
            for i in 0..c.path_len {
                w.f64(c.path[i].0);
                w.f64(c.path[i].1);
            }
            w.u8(c.home);
            w.f64(c.x);
            w.f64(c.z);
            w.f64(c.hp);
            w.f64(c.stamina);
            w.bool(c.alive);
            w.u8(c.state as u8);
            w.u8(c.target_slot.unwrap_or(255));
            w.u8(c.look.unwrap_or(255));
            w.f64(c.task_time);
            w.f64(c.task_dur);
            w.f64(c.walk_phase);
            w.f64(c.hop);
            w.u8(c.hurt_cause_mask);
        }

        w.u16(self.lands.len() as u16);
        for l in &self.lands {
            w.u8(l.id);
            w.f64(l.build_left);
            w.f64(l.build_total);
            w.f64(l.build_anim);
            w.f64(l.bump);
            w.u32(l.q);
        }

        w.f64(self.ore);
        w.f64(self.idea);
        w.u16(self.ideas.len() as u16);
        for &id in &self.ideas { w.u8(id as u8); }
        w.u16(self.idea_pool.len() as u16);
        for &id in &self.idea_pool { w.u8(id as u8); }
        w.f64(self.mood);
        w.f64(self.grief);
        w.f64(self.made);
        w.f64(self.part_bits);

        match self.weather {
            None => w.u8(0),
            Some(ws) => { w.u8(1); w.u8(ws.id as u8); w.u8(ws.left); }
        }
        match self.next_weather {
            None => w.u8(0),
            Some(nw) => { w.u8(1); w.u8(nw.id as u8); w.u32(nw.at); }
        }
        w.u16(self.bag.len() as u16);
        for &id in &self.bag { w.u8(id as u8); }
        w.u16(self.drops.len() as u16);
        for d in &self.drops {
            w.u32(d.id);
            w.f64(d.x);
            w.f64(d.z);
            w.f64(d.y);
            w.f64(d.life);
        }
        w.f64(self.drop_t);
        w.f64(self.robot_t);
        match self.cat {
            None => w.u8(0),
            Some(c) => {
                w.u8(1);
                w.f64(c.x);
                w.f64(c.z);
                w.f64(c.tx);
                w.f64(c.tz);
                w.f64(c.wait);
                w.f64(c.hop);
            }
        }
        w.u16(self.extras.len() as u16);
        for &id in &self.extras { w.u8(id as u8); }
        w.u32(self.storms);
        w.bool(self.storm_ok);

        w.u32(self.done_mask);
        w.f64(self.goal_t);
        w.u32(self.won);
        w.bool(self.hold);
        w.u8(self.last_death as u8);
        w.u16(self.death_log.len() as u16);
        for &dc in &self.death_log { w.u8(dc as u8); }

        w.buf
    }

    pub fn import_save(&mut self, bytes: &[u8]) -> bool {
        let Some(loaded) = Self::decode_save(bytes, self.record_ui_events) else {
            return false;
        };
        *self = loaded;
        true
    }

    fn decode_save(bytes: &[u8], record_ui_events: bool) -> Option<Self> {
        let mut r = BinReader::new(bytes);
        if r.take(4)? != SAVE_MAGIC || r.u16()? != SAVE_VERSION {
            return None;
        }
        let world = World::new(r.i32()?);
        let seen = r.u16()?;
        let light = r.f64()?;
        let light_low = r.bool()?;
        let n_notes = r.u16()? as usize;
        if n_notes > MAX_NOTES { return None; }
        let mut notes = Vec::with_capacity(n_notes);
        for _ in 0..n_notes {
            notes.push(Note { day: r.u32()?, tale: r.u8()?, what: r.u8()? });
        }
        let rng = Rng::new(r.i32()?);
        let time = r.f64()?;
        let shift = r.u32()?;
        let shift_t = r.f64()?;
        let day = r.u32()?;
        let eclipse = r.bool()?;
        let eclipse_mix = r.f64()?;
        let game_over = r.bool()?;
        let intro_done = r.bool()?;
        let crew_intro_idx = r.u32()? as usize;
        let crew_intro_timer = r.f64()?;

        let pwr = r.f64()?;
        let h2o = r.f64()?;
        let o2 = r.f64()?;
        let bio = r.f64()?;
        let used = r.f64()?;
        let parts = r.f64()?;
        let flow_pwr = r.f64()?;
        let flow_h2o = r.f64()?;
        let flow_o2 = r.f64()?;
        let flow_bio = r.f64()?;

        let ran_low = r.bool()?;
        let saved = r.u32()?;
        let next_fault_timer = r.f64()?;
        let roster_idx = r.u32()? as usize;

        let ship = match r.u8()? {
            0 => None,
            1 => {
                let kind = match r.u8()? {
                    0 => ShipKind::Supply,
                    1 => ShipKind::Crew,
                    2 => ShipKind::Trader,
                    _ => return None,
                };
                let t = r.f64()?;
                let picks = r.u8()?;
                let cargo_len = (r.u8()? as usize).min(4);
                let mut cargo = [CargoId::Parts; 4];
                for i in 0..cargo_len {
                    cargo[i] = CargoId::from_u8(r.u8()?)?;
                }
                let crew_len = (r.u8()? as usize).min(2);
                let mut crew = [ROSTER[0]; 2];
                for i in 0..crew_len {
                    crew[i] = crew_def_by_id(r.u8()?)?;
                }
                let deals_len = (r.u8()? as usize).min(3);
                let mut deals = [DEALS[0]; 3];
                for i in 0..deals_len {
                    let di = r.u8()? as usize;
                    deals[i] = *DEALS.get(di)?;
                }
                Some(Ship { kind, t, picks, cargo, cargo_len, crew, crew_len, deals, deals_len })
            }
            _ => return None,
        };

        let bot = r.bot()?;
        let bot2 = r.bot()?;
        let queue = r.u32()?;

        let n_mach = r.u16()? as usize;
        if n_mach > MAX_MACHINES { return None; }
        let mut machines = Vec::with_capacity(MAX_MACHINES);
        for _ in 0..n_mach {
            let slot_id = r.u8()?;
            let s = world.slots.get(slot_id as usize)?;
            let ty = MachType::from_u8(r.u8()?)?;
            let stage = r.u8()?;
            let tune = r.u8()?;
            let q = r.u32()?;
            let condition = r.f64()?;
            let crop = r.f64()?;
            let shake = r.f64()?;
            let bump = r.f64()?;
            let telegraph = r.f64()?;
            let build_left = r.f64()?;
            let build_total = r.f64()?;
            let build_anim = r.f64()?;
            let running = r.bool()?;
            let next = match r.u8()? {
                0 => None,
                1 => Some(NextUpgrade {
                    ty: MachType::from_u8(r.u8()?)?,
                    tune: r.u8()?,
                    paid: r.f64()?,
                    left: r.f64()?,
                    total: r.f64()?,
                }),
                _ => return None,
            };
            machines.push(Machine {
                slot_id,
                ty,
                kind: ty.spec().kind,
                x: s.x,
                z: s.z,
                rx: s.rx,
                rz: s.rz,
                px: s.px,
                pz: s.pz,
                wx: s.wx,
                wz: s.wz,
                land: s.land,
                stage,
                tune,
                q,
                condition,
                crop,
                shake,
                bump,
                telegraph,
                build_left,
                build_total,
                build_anim,
                running,
                near: 1.0,
                next,
            });
        }

        let n_crew = r.u16()? as usize;
        if n_crew > MAX_CREW { return None; }
        let mut crew = Vec::with_capacity(MAX_CREW);
        for _ in 0..n_crew {
            let name_id = r.u8()?;
            let spec = kind_from_u8(r.u8()?)?;
            let trait_kind = trait_from_u8(r.u8()?)?;
            let xp = r.f64()?;
            let alone = r.bool()?;
            let sick = r.f64()?;
            let path_len = (r.u8()? as usize).min(4);
            let mut path = [(0.0, 0.0); 4];
            for i in 0..path_len {
                path[i] = (r.f64()?, r.f64()?);
            }
            let home = r.u8()?;
            let (home_x, home_z) = HOMES[(home as usize) % HOMES.len()];
            let x = r.f64()?;
            let z = r.f64()?;
            let hp = r.f64()?;
            let stamina = r.f64()?;
            let alive = r.bool()?;
            let state = match r.u8()? {
                0 => CrewState::Idle,
                1 => CrewState::Walking,
                2 => CrewState::Service,
                3 => CrewState::Overdrive,
                4 => CrewState::Rest,
                5 => CrewState::Dead,
                6 => CrewState::Look,
                _ => return None,
            };
            let ts = r.u8()?;
            let target_slot = if ts == 255 { None } else { Some(ts) };
            let look = Some(r.u8()?).filter(|&n| (n as usize) < REGIONS);
            let task_time = r.f64()?;
            let task_dur = r.f64()?;
            let walk_phase = r.f64()?;
            let hop = r.f64()?;
            let hurt_cause_mask = r.u8()?;
            crew.push(Crew {
                name_id,
                spec,
                trait_kind,
                xp,
                alone,
                sick,
                path,
                path_len,
                home,
                home_x,
                home_z,
                x,
                z,
                hp,
                stamina,
                alive,
                state,
                target_slot,
                look,
                task_time,
                task_dur,
                walk_phase,
                hop,
                hurt_cause_mask,
            });
        }

        let n_lands = r.u16()? as usize;
        if n_lands > MAX_LANDS { return None; }
        let mut lands = Vec::with_capacity(MAX_LANDS);
        for _ in 0..n_lands {
            let id = r.u8()?;
            let spec = world.regions.get(id as usize)?;
            let build_left = r.f64()?;
            let build_total = r.f64()?;
            let build_anim = r.f64()?;
            let bump = r.f64()?;
            let q = r.u32()?;
            lands.push(LandState {
                id,
                x: spec.x,
                z: spec.z,
                rx: 2.2,
                rz: 2.2,
                build_left,
                build_total,
                build_anim,
                bump,
                q,
            });
        }

        let ore = r.f64()?;
        let idea = r.f64()?;
        let n_ideas = r.u16()? as usize;
        let mut ideas = Vec::with_capacity(22);
        for _ in 0..n_ideas { ideas.push(IdeaId::from_u8(r.u8()?)?); }
        let n_pool = r.u16()? as usize;
        let mut idea_pool = Vec::with_capacity(22);
        for _ in 0..n_pool { idea_pool.push(IdeaId::from_u8(r.u8()?)?); }
        let mood = r.f64()?;
        let grief = r.f64()?;
        let made = r.f64()?;
        let part_bits = r.f64()?;

        let weather = match r.u8()? {
            0 => None,
            1 => Some(WeatherState { id: weather_from_u8(r.u8()?)?, left: r.u8()? }),
            _ => return None,
        };
        let next_weather = match r.u8()? {
            0 => None,
            1 => Some(NextWeather { id: weather_from_u8(r.u8()?)?, at: r.u32()? }),
            _ => return None,
        };
        let n_bag = r.u16()? as usize;
        let mut bag = Vec::with_capacity(8);
        for _ in 0..n_bag { bag.push(weather_from_u8(r.u8()?)?); }
        let n_drops = r.u16()? as usize;
        if n_drops > MAX_DROPS { return None; }
        let mut drops = Vec::with_capacity(MAX_DROPS);
        for _ in 0..n_drops {
            drops.push(DropRock {
                id: r.u32()?,
                x: r.f64()?,
                z: r.f64()?,
                y: r.f64()?,
                life: r.f64()?,
            });
        }
        let drop_t = r.f64()?;
        let robot_t = r.f64()?;
        let cat = match r.u8()? {
            0 => None,
            1 => Some(Cat {
                x: r.f64()?,
                z: r.f64()?,
                tx: r.f64()?,
                tz: r.f64()?,
                wait: r.f64()?,
                hop: r.f64()?,
            }),
            _ => return None,
        };
        let n_extras = r.u16()? as usize;
        let mut extras = Vec::with_capacity(6);
        for _ in 0..n_extras { extras.push(CargoId::from_u8(r.u8()?)?); }
        let storms = r.u32()?;
        let storm_ok = r.bool()?;

        let done_mask = r.u32()?;
        let goal_t = r.f64()?;
        let won = r.u32()?;
        let hold = r.bool()?;
        let last_death = DeathCause::from_u8(r.u8()?);
        let n_dlog = r.u16()? as usize;
        let mut death_log = Vec::with_capacity(n_dlog);
        for _ in 0..n_dlog { death_log.push(DeathCause::from_u8(r.u8()?)); }

        let mut g = Self {
            world,
            seen,
            near_mood: 0.0,
            light,
            light_low,
            notes,
            rng,
            time,
            shift,
            shift_t,
            day,
            eclipse,
            eclipse_mix,
            game_over,
            intro_done,
            crew_intro_idx,
            crew_intro_timer,
            pwr,
            h2o,
            o2,
            bio,
            used,
            parts,
            flow_pwr,
            flow_h2o,
            flow_o2,
            flow_bio,
            ran_low,
            saved,
            next_fault_timer,
            roster_idx,
            ship,
            bot,
            bot2,
            queue,
            machines,
            crew,
            lands,
            ore,
            idea,
            ideas,
            idea_pool,
            mood,
            grief,
            made,
            part_bits,
            weather,
            next_weather,
            bag,
            drops,
            drop_t,
            robot_t,
            cat,
            extras,
            storms,
            storm_ok,
            done_mask,
            goal_t,
            won,
            hold,
            held_crew: None,
            last_death,
            death_log,
            events: Vec::with_capacity(MAX_EVENTS),
            record_ui_events,
            ui_events: Vec::new(),
        };
        g.relink();
        Some(g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_exact_roundtrip() {
        let mut g = Game::new(42);
        g.record_ui_events = true;
        g.fast_forward_intro(0.05);
        for _ in 0..1500 {
            g.step_sim(0.05, None);
            g.clear_ui_events();
        }
        g.parts = 100.0;
        let next = (1..REGIONS as u8).find(|&r| g.can_look(r)).unwrap();
        assert!(g.look_at(0, next));
        for _ in 0..400 {
            g.step_sim(0.05, None);
        }
        assert!(g.buy_land(next));
        let free = (1..CELLS as u8).find(|&s| g.get_machine(s).is_none()).unwrap();
        assert!(g.build(free, MachType::Battery));
        for _ in 0..400 {
            g.step_sim(0.05, None);
            g.clear_ui_events();
        }

        let bytes = g.export_save();
        let mut g2 = Game::new(999);
        g2.record_ui_events = true;
        assert!(g2.import_save(&bytes));
        assert_eq!(g.rng.dice, g2.rng.dice);

        for _ in 0..1000 {
            g.step_sim(0.05, None);
            g2.step_sim(0.05, None);
        }
        assert_eq!(g.time.to_bits(), g2.time.to_bits());
        assert_eq!(g.pwr.to_bits(), g2.pwr.to_bits());
        assert_eq!(g.h2o.to_bits(), g2.h2o.to_bits());
        assert_eq!(g.o2.to_bits(), g2.o2.to_bits());
        assert_eq!(g.bio.to_bits(), g2.bio.to_bits());
        assert_eq!(g.parts.to_bits(), g2.parts.to_bits());
        assert_eq!(g.mood.to_bits(), g2.mood.to_bits());
        assert_eq!(g.done_mask, g2.done_mask);
        assert_eq!(g.machines.len(), g2.machines.len());
        assert_eq!(g.crew.len(), g2.crew.len());
        assert_eq!(g.lands.len(), g2.lands.len());
        assert_eq!(g.rng.dice, g2.rng.dice);
        assert_eq!(g.notes, g2.notes);
        assert_eq!(g.seen, g2.seen);
    }
}
