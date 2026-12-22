//! Time passing: shifts, ships, weather, goals, flows, trouble. `step_sim` runs it all.

use crate::*;

impl Game {
    pub(crate) fn add_crew(&mut self, def: CrewDef, pos: Option<(f64, f64)>) -> usize {
        let mut home = 0usize;
        let mut found = false;
        for i in 0..HOMES.len() {
            if !self.crew.iter().any(|c| c.home as usize == i) {
                home = i;
                found = true;
                break;
            }
        }
        if !found {
            home = 0;
        }
        let (hx, hz) = HOMES[home];
        let (x, z) = pos.unwrap_or((hx, hz));
        self.crew.push(Crew {
            name_id: def.id,
            spec: def.spec,
            trait_kind: def.trait_kind,
            xp: 0.0,
            alone: true,
            sick: 0.0,
            path: [(0.0, 0.0); 4],
            path_len: 0,
            home: home as u8,
            home_x: hx,
            home_z: hz,
            x,
            z,
            hp: 100.0,
            stamina: 100.0,
            alive: true,
            state: CrewState::Idle,
            target_slot: None,
            look: None,
            task_time: 0.0,
            task_dur: 0.0,
            walk_phase: 0.0,
            hop: 1.0,
            hurt_cause_mask: 0,
        });
        self.push_ui(UI_PING, def.spec as u8 as f64, 0.0, x, 0.0, z);
        self.crew.len() - 1
    }

    pub(crate) fn extra_allowed(&self, id: CargoId) -> bool {
        match id {
            CargoId::Books => self.has_running(MachType::Lab),
            CargoId::Cat => self.cat.is_none(),
            _ => true,
        }
    }

    pub(crate) fn open_window(&mut self, kind: ShipKind) {
        let mut ship = Ship {
            kind,
            t: 0.0,
            picks: 1,
            cargo: [CargoId::Parts; 4],
            cargo_len: 0,
            crew: [ROSTER[0]; 2],
            crew_len: 0,
            deals: [DEALS[0]; 3],
            deals_len: 0,
        };
        match kind {
            ShipKind::Supply => {
                ship.picks = if self.ran_low { 1 } else { 2 };
                if self.extras.is_empty() {
                    let mut ex = EXTRAS_ORDER.to_vec();
                    self.rng.shuffle(&mut ex);
                    self.extras = ex;
                }
                let pos = self.extras.iter().position(|&id| self.extra_allowed(id));
                let extra_id = match pos {
                    Some(i) => self.extras.remove(i),
                    None => {
                        self.extras.clear();
                        CargoId::Tools
                    }
                };
                ship.cargo = [CargoId::Parts, CargoId::H2o, CargoId::Bio, extra_id];
                ship.cargo_len = 4;
                self.ran_low = false;
                self.parts += if self.has_idea(IdeaId::Hold) { 24.0 } else { 16.0 };
                self.fill(Good::H2o, 34.0);
            }
            ShipKind::Trader => {
                ship.picks = 3;
                let lab = self.has_running(MachType::Lab);
                let mut pool: Vec<Deal> = DEALS
                    .iter()
                    .copied()
                    .filter(|d| {
                        (d.give_good != Good::Ore || self.ore >= 8.0)
                            && (d.get_good != Good::Idea || lab)
                    })
                    .collect();
                self.rng.shuffle(&mut pool);
                let n = pool.len().min(3);
                for i in 0..n {
                    ship.deals[i] = pool[i];
                }
                ship.deals_len = n;
            }
            ShipKind::Crew => {
                let mut len = 0;
                for i in 0..2 {
                    let def = ROSTER[(self.roster_idx + i) % ROSTER.len()];
                    if !self.crew.iter().any(|c| c.alive && c.name_id == def.id) {
                        ship.crew[len] = def;
                        len += 1;
                    }
                }
                ship.crew_len = len;
                self.roster_idx += 2;
            }
        }
        self.ship = Some(ship);
        self.push_ui(UI_SAY, 3.0, kind as u8 as f64, 0.0, 3.6, 0.0);
        self.emit(SimEvent::Sound(Sound::Dawn));
    }

    pub fn next_shift(&mut self) {
        self.shift += 1;
        self.shift_t = 0.0;
        let at = self.shift % CYCLE;
        let day = (self.shift / DAY_SHIFTS) + 1;
        let was_night = self.eclipse;
        self.eclipse = Self::is_night(self.shift);
        if self.ship.is_some() {
            self.ship = None;
        }
        if self.eclipse {
            self.emit(SimEvent::Sound(Sound::Eclipse));
            self.push_ui(UI_SAY, 5.0, 0.0, 0.0, 2.8, 0.0);
        }
        if day != self.day {
            self.day = day;
            self.push_ui(UI_SAY, 6.0, day as f64, 0.0, 2.8, 0.0);
            self.emit(SimEvent::Day(day));
        }
        if was_night {
            self.emit(SimEvent::Sound(Sound::Dawn));
        }
        if SUPPLY_AT.contains(&at) {
            self.open_window(ShipKind::Supply);
        }
        if CREW_AT.contains(&at) {
            self.open_window(ShipKind::Crew);
        }
        if at == POST_AT && self.has_running(MachType::Post) {
            self.open_window(ShipKind::Trader);
        }
        self.step_weather();
        self.change_over();
        self.emit(SimEvent::Shift);
    }

    pub(crate) fn step_weather(&mut self) {
        if self.lighting() {
            return; // the storm stays as long as the light does
        }
        if let Some(mut w) = self.weather {
            w.left = w.left.saturating_sub(1);
            if w.left == 0 {
                if w.id == WeatherId::Storm && self.storm_ok {
                    self.storms += 1;
                    if self.storms == 1 {
                        self.note(Tale::Storm, 0);
                    }
                }
                self.weather = None;
            } else {
                self.weather = Some(w);
            }
        }
        if let Some(n) = self.next_weather {
            if self.shift >= n.at {
                let id = n.id;
                let shifts = id.shifts();
                self.next_weather = None;
                if shifts > 0 {
                    self.weather = Some(WeatherState { id, left: shifts });
                    self.storm_ok = true;
                    self.drop_t = 0.0;
                    self.push_ui(UI_LATER, 0.0, id as u8 as f64, 0.0, 3.4, 0.0);
                }
                if id == WeatherId::Trader && self.ship.is_none() {
                    self.open_window(ShipKind::Trader);
                }
                if id == WeatherId::Bug {
                    let mut eligible: Vec<usize> = self
                        .crew
                        .iter()
                        .enumerate()
                        .filter(|(_, c)| c.alive && c.sick == 0.0)
                        .map(|(i, _)| i)
                        .collect();
                    self.rng.shuffle(&mut eligible);
                    if let Some(&ci) = eligible.first() {
                        self.crew[ci].sick = 60.0;
                        let nid = self.crew[ci].name_id;
                        self.push_ui(UI_LATER, 1.0, nid as f64, 0.0, 3.0, 0.0);
                    }
                }
            }
        }
        if self.next_weather.is_none() && self.shift >= 5 {
            if self.bag.is_empty() {
                let mut b = self.world.kind.weather().to_vec();
                self.rng.shuffle(&mut b);
                self.bag = b;
            }
            let id = self.bag.pop().unwrap();
            let mut at = self.shift + 3 + (self.rng.next_f64() * 3.0).floor() as u32;
            while id == WeatherId::Trader
                && (SUPPLY_AT.contains(&(at % CYCLE))
                    || CREW_AT.contains(&(at % CYCLE))
                    || (at % CYCLE) == POST_AT)
            {
                at += 1;
            }
            self.next_weather = Some(NextWeather { id, at });
        }
        if let Some(n) = self.next_weather {
            if n.at == self.shift + 1 && !matches!(n.id, WeatherId::Bug | WeatherId::Trader) {
                self.push_ui(UI_LATER, 2.0, n.id as u8 as f64, 0.0, 3.0, 0.0);
            }
        }
    }

    pub(crate) fn step_drops(&mut self, dt: f64) {
        if self.weather_is(WeatherId::Rocks) {
            self.drop_t -= dt;
            if self.drop_t <= 0.0 && self.drops.len() < MAX_DROPS {
                self.drop_t = 2.2 + self.rng.next_f64() * 1.6;
                for _ in 0..20 {
                    let x = HOME_POS.0 + (self.rng.next_f64() - 0.5) * 13.0;
                    let z = HOME_POS.1 + (self.rng.next_f64() - 0.5) * 13.0;
                    let near_slot = self.world.slots[1..CELLS].iter().any(|p| (p.x - x).hypot(p.z - z) < 1.9);
                    let near_hab = (x - HOME_POS.0).hypot(z - HOME_POS.1) < 2.4;
                    let near_drop = self.drops.iter().any(|d| (d.x - x).hypot(d.z - z) < 1.5);
                    if near_slot || near_hab || near_drop {
                        continue;
                    }
                    self.queue += 1;
                    self.drops.push(DropRock {
                        id: self.queue,
                        x,
                        z,
                        y: 11.0,
                        life: 17.0,
                    });
                    break;
                }
            }
        }
        let mut landed: Vec<(f64, f64)> = Vec::new();
        for d in &mut self.drops {
            if d.y > 0.0 {
                d.y -= dt * 13.0;
                if d.y <= 0.0 {
                    d.y = 0.0;
                    if self.record_ui_events {
                        landed.push((d.x, d.z));
                    }
                }
            }
            d.life -= dt;
        }
        for (lx, lz) in landed {
            self.push_ui(UI_SPARKS, COL_GREY as f64, 6.0, lx, 0.1, lz);
        }
        if self.drops.iter().any(|d| d.life <= 0.0) {
            self.drops.retain(|d| d.life > 0.0);
        }
    }

    pub(crate) fn step_cat(&mut self, dt: f64) {
        let Some(mut c) = self.cat else { return };
        if c.hop > 0.0 {
            c.hop = (c.hop - dt * 4.0).max(0.0);
        }
        if c.wait > 0.0 {
            c.wait -= dt;
            self.cat = Some(c);
            return;
        }
        if !fly_to(&mut c.x, &mut c.z, c.tx, c.tz, 1.5, dt) {
            self.cat = Some(c);
            return;
        }
        c.wait = 3.0 + self.rng.next_f64() * 9.0;
        c.tx = 6.2 + self.rng.next_f64() * 5.6;
        c.tz = 10.9 + self.rng.next_f64() * 1.4;
        self.cat = Some(c);
    }

    pub(crate) fn goal_met(&self, g: GoalId) -> bool {
        let running_at_least = |n: usize| {
            self.machines
                .iter()
                .filter(|m| m.kind != Kind::Hab && m.build_left == 0.0)
                .count()
                >= n
        };
        match g {
            GoalId::Save => self.saved >= 1,
            GoalId::Build => running_at_least(5),
            GoalId::Near => self.machines.iter().any(|m| m.near > 1.0) || self.near_mood > 0.0,
            GoalId::Look => self.seen & !1 != 0,
            GoalId::Land1 => self.lands_open() >= 1,
            GoalId::Lab => self.has_running(MachType::Lab),
            GoalId::Swap => self
                .machines
                .iter()
                .any(|m| m.build_left == 0.0 && m.spec().cost >= 30.0),
            GoalId::Four => self.crew_now() >= 4,
            GoalId::Idea1 => self.ideas.len() >= 1,
            GoalId::Learn => self.crew.iter().any(|c| c.level() >= 1),
            GoalId::Special => self
                .machines
                .iter()
                .any(|m| m.build_left == 0.0 && m.spec().land.is_some()),
            GoalId::Mood => self.mood >= 80.0,
            GoalId::Day10 => self.day >= 10,
            GoalId::Land3 => self.lands_open() >= 3,
            GoalId::Ore => self.made >= 20.0,
            GoalId::Storm => self.storms >= 1,
            GoalId::Six => self.crew_now() >= 6,
            GoalId::Twelve => running_at_least(12),
            GoalId::Idea6 => self.ideas.len() >= 6,
            GoalId::Hill => self.land_open(LandId::Hill),
            GoalId::Day20 => self.day >= 20,
            GoalId::Beacon => self.has_running(MachType::Beacon),
            GoalId::Expert => self.crew.iter().any(|c| c.alive && c.level() >= 3),
            GoalId::Nine => self.crew_now() >= 9,
            GoalId::Win => self.won != 0,
            GoalId::Land6 => self.lands_open() >= 6,
            GoalId::Day40 => self.day >= 40,
        }
    }

    pub(crate) fn step_goals(&mut self, dt: f64) {
        self.goal_t -= dt;
        if self.goal_t > 0.0 {
            return;
        }
        self.goal_t = 0.7;
        let mut checked = 0;
        for &(gid, pay) in &GOALS {
            let bit = 1u32 << (gid as u32);
            if (self.done_mask & bit) != 0 {
                continue;
            }
            checked += 1;
            if self.goal_met(gid) {
                self.done_mask |= bit;
                self.parts += pay;
                self.push_ui(UI_LATER, 3.0, gid as u8 as f64, 0.0, 3.2, 0.0);
                self.push_ui(UI_FLOAT, 5.0, pay, PARTS_POS.0, 1.1, PARTS_POS.1);
                self.emit(SimEvent::Sound(Sound::Crate));
                return;
            }
            if checked >= 3 {
                break;
            }
        }
    }

    pub(crate) fn change_over(&mut self) {
        let n_m = self.machines.len();
        for mi in 0..n_m {
            let m = self.machines[mi];
            if !m.needs_crew() || m.build_left > 0.0 {
                continue;
            }
            let Some(wi) = self.worker_on_slot(m.slot_id) else {
                continue;
            };
            if self.crew[wi].stamina > 45.0 {
                continue;
            }
            let mut fresh: Vec<usize> = self
                .crew
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    c.alive
                        && matches!(c.state, CrewState::Idle | CrewState::Rest)
                        && c.stamina > 75.0
                })
                .map(|(i, _)| i)
                .collect();
            if fresh.is_empty() {
                continue;
            }
            let m_kind = m.kind;
            fresh.sort_by(|&a, &b| {
                let sa = i32::from(self.crew[a].spec == m_kind);
                let sb = i32::from(self.crew[b].spec == m_kind);
                sb.cmp(&sa).then_with(|| {
                    self.crew[b]
                        .stamina
                        .partial_cmp(&self.crew[a].stamina)
                        .unwrap_or(core::cmp::Ordering::Equal)
                })
            });
            let fi = fresh[0];
            self.send_home(wi);
            self.assign_crew_to_slot(fi, m.slot_id, false);
        }
    }

    pub(crate) fn step_intro(&mut self, dt: f64) {
        let (ty, slot_id) = match self.bot.queue_idx {
            0 => (MachType::Hab, HAB_SLOT),
            n => (FIRST_MACHINES[n - 1], self.world.start[n - 1]),
        };
        let s = *self.world.slot(slot_id);
        if self.bot.state == BotState::Fly {
            if !fly_to(
                &mut self.bot.x,
                &mut self.bot.z,
                s.x - s.rx - 0.55,
                s.z + s.rz * 0.4,
                8.0,
                dt,
            ) {
                return;
            }
            self.bot.state = BotState::Weld;
            let placed = self.place_machine(ty, slot_id, 0);
            self.bot.target = Some(SiteId::Machine(placed));
            self.bot.intro_t = 0.0;
            let qidx = self.bot.queue_idx;
            self.push_ui(UI_SAY, 0.0, qidx as f64, 0.0, 2.4, 0.0);
        }
        let Some(SiteId::Machine(tid)) = self.bot.target else {
            return;
        };
        let mi = self.machine_idx(tid).unwrap();
        let (mx, mz, mrx, mrz, mkind, banim) = (
            self.machines[mi].x,
            self.machines[mi].z,
            self.machines[mi].rx,
            self.machines[mi].rz,
            self.machines[mi].kind,
            self.machines[mi].build_anim,
        );
        if orbit_bot(&mut self.bot, mx, mz, mrx, mrz, dt) {
            self.push_ui(UI_SPARKS, COL_STAR as f64, 2.0, mx, 0.4 + banim * 0.6, mz);
            self.emit(SimEvent::Sound(Sound::Weld));
        }
        self.bot.intro_t += dt;
        self.machines[mi].build_anim = (0.05 + self.bot.intro_t / 1.7).min(1.0);
        if self.bot.intro_t < 1.9 {
            return;
        }
        self.machines[mi].condition = 92.0;
        self.machines[mi].bump = 0.7;
        self.relink();
        self.push_ui(UI_PING, mkind as u8 as f64, 0.0, mx, 0.0, mz);
        self.emit(SimEvent::Sound(Sound::Build));
        self.bot.queue_idx += 1;
        self.bot.state = BotState::Fly;
        if self.bot.queue_idx <= FIRST_MACHINES.len() {
            return;
        }
        self.bot.state = BotState::Idle;
        self.intro_done = true;
        self.add_crew(FIRST_CREW[0], None);
        self.crew_intro_idx = 1;
        self.crew_intro_timer = 2.6;
        self.push_ui(UI_SAY, 1.0, 0.0, 0.0, 3.0, 0.0);
    }

    #[inline]
    pub(crate) fn boost_of(&self, m: &Machine) -> f64 {
        let Some(wi) = self.worker_on_slot(m.slot_id) else {
            return 1.0;
        };
        let w = &self.crew[wi];
        if w.state != CrewState::Overdrive {
            return 1.0;
        }
        let skill = (if w.spec == m.kind { 0.9 } else { 0.6 })
            + 0.1 * (w.level() as f64)
            + (if w.trait_kind == Trait::Owl && self.eclipse { 0.3 } else { 0.0 });
        let stam_mult = if w.stamina < 12.0 { 0.5 } else { 1.0 };
        let mood_mult = if self.mood >= 70.0 {
            1.15
        } else if self.mood < 35.0 {
            0.75
        } else {
            1.0
        };
        1.0 + skill * stam_mult * mood_mult
    }

    #[inline]
    pub fn wind_now(&self) -> f64 {
        (0.85 + 0.35 * (self.time * 0.21).sin() + 0.2 * (self.time * 0.57 + 1.0).sin())
            * if self.weather_is(WeatherId::Storm) { 1.8 } else { 1.0 }
            * self.world.kind.spec().wind
    }

    #[inline]
    pub(crate) fn sun_now(&self) -> f64 {
        let sky = if self.eclipse {
            0.0
        } else if self.weather_is(WeatherId::Storm) {
            0.35
        } else if self.weather_is(WeatherId::Bright) {
            1.5
        } else {
            1.0
        };
        sky * self.world.kind.spec().sun
    }

    #[inline]
    pub(crate) fn land_bonus(m: &Machine, t: &MachSpec) -> f64 {
        if m.land == LandId::Ridge && m.kind == Kind::Pwr && (t.sun || t.wind) {
            1.5
        } else if m.land == LandId::Meadow && (t.crop > 0.0 || t.feed > 0.0) {
            1.5
        } else {
            1.0
        }
    }

    pub(crate) fn step_flow(&mut self, dt: f64, alive: usize) {
        let sun = !self.eclipse;
        let (had_pwr, had_h2o, had_o2) = (self.pwr, self.h2o, self.o2);
        let cap_pwr = self.cap_of(Kind::Pwr);
        let cap_h2o = self.cap_of(Kind::H2o);
        let cap_o2 = self.cap_of(Kind::O2);
        let cap_bio = self.cap_of(Kind::Bio);
        let powered = self.pwr > DARK;
        let wet = self.h2o > 1.0;
        let demand = 1.0 + ((self.day - 1) as f64) * 0.035;
        let mouths = if alive > 0 {
            let small = self
                .crew
                .iter()
                .filter(|c| c.alive && c.trait_kind == Trait::Small)
                .count();
            2.25 + (alive as f64) * 0.25 - (small as f64) * 0.12
        } else {
            0.0
        };
        let world = self.world.kind.spec();
        let draw = world.draw * if self.weather_is(WeatherId::Cold) { 1.35 } else { 1.0 };
        let soil = if self.has_idea(IdeaId::Soil) { 1.2 } else { 1.0 };
        let has_panels = self.has_idea(IdeaId::Panels);
        let mut food_rate = 0.0;

        self.pwr -= 0.5 * dt;
        if self.lighting() && powered {
            self.pwr -= LIGHT_DRAW * dt;
        }

        let n_m = self.machines.len();
        for mi in 0..n_m {
            let m = self.machines[mi];
            let t = m.spec();
            self.machines[mi].running = false;
            if m.build_left > 0.0 || (t.passive && t.power == 0.0 && t.out == 0.0 && t.raw == 0.0) {
                continue;
            }
            if (t.sun && !sun) || (t.night && sun) || (t.power > 0.0 && !powered) || (t.water > 0.0 && !wet) {
                continue;
            }
            let e = if t.passive { 1.0 } else { m.effect() * self.boost_of(&m) };
            if e == 0.0 {
                continue;
            }
            let g = e * Self::land_bonus(&m, t) * m.tuned() * m.near;
            if m.kind == Kind::O2 && self.o2 >= cap_o2 {
                continue;
            }
            if (t.raw > 0.0 && self.h2o >= cap_h2o) || (t.feed > 0.0 && self.bio >= cap_bio) {
                continue;
            }
            if t.crop > 0.0 && m.crop >= 100.0 && self.bio + t.crop * soil > cap_bio + 5.0 {
                continue;
            }
            if (t.think > 0.0 && (self.idea_ready() || self.idea_pool.is_empty()))
                || (t.dig > 0.0 && self.ore >= 60.0)
                || (t.shop > 0.0 && self.ore < 0.01)
            {
                continue;
            }

            self.machines[mi].running = true;
            let stage_mult = if m.ty == MachType::Beacon { m.stage as f64 } else { 1.0 };
            self.pwr -= t.power * stage_mult * draw * dt;
            self.h2o -= t.water * e * dt;

            if m.kind == Kind::Pwr {
                let factor = if t.sun {
                    self.sun_now() * if m.ty == MachType::Solar && has_panels { 1.25 } else { 1.0 }
                } else if t.wind {
                    self.wind_now()
                } else {
                    1.0
                };
                self.pwr += t.out * g * dt * factor;
            } else if m.kind == Kind::O2 {
                self.o2 += t.out * g * dt;
                self.used += t.water * 0.7 * e * dt;
            } else if t.keeps > 0.0 {
                let w = self.used.min(t.out * g * dt);
                self.used -= w;
                self.h2o += w * (t.keeps - world.lost);
                if self.used < 0.01 {
                    self.machines[mi].running = false;
                }
            } else if t.raw > 0.0 {
                self.h2o += t.raw * g * dt * if t.night { world.dew } else { 1.0 };
            } else if t.feed > 0.0 {
                self.bio += t.feed * g * dt;
                self.used += t.water * 0.8 * e * dt;
                food_rate += t.feed * g;
            } else if t.crop > 0.0 {
                let new_crop = (self.machines[mi].crop + t.grow * g * dt).min(100.0);
                self.machines[mi].crop = new_crop;
                food_rate += t.grow * g * t.crop * soil / 100.0;
                if new_crop >= 100.0 && self.bio + t.crop * soil <= cap_bio + 5.0 {
                    self.machines[mi].crop = 0.0;
                    self.machines[mi].bump = 1.0;
                    let amt = t.crop * soil;
                    self.bio += amt;
                    self.push_ui(UI_FLOAT, 8.0, amt.round(), m.x, 1.7, m.z);
                    self.emit(SimEvent::Sound(Sound::Repair));
                }
            } else if t.think > 0.0 {
                let scope_mult = if self.eclipse && self.runs(MachType::Scope) { 1.6 } else { 1.0 };
                self.idea += t.think * g * dt * scope_mult;
            } else if t.dig > 0.0 {
                self.ore += t.dig * g * dt * world.dig;
            } else if t.shop > 0.0 {
                let o = self.ore.min(t.shop * g * dt);
                self.ore -= o;
                self.part_bits += o;
                if self.part_bits >= 2.0 {
                    self.part_bits -= 2.0;
                    self.parts += 2.0;
                    self.made += 2.0;
                    self.push_ui(UI_FLOAT, 9.0, 0.0, m.x, 1.7, m.z);
                }
            }
        }

        let showers_mult = if self.has_idea(IdeaId::Showers) { 0.8 } else { 1.0 };
        let kitchen_mult = if self.runs(MachType::Kitchen) { 0.8 } else { 1.0 };
        let breath_mult = if self.has_idea(IdeaId::Breath) { 0.9 } else { 1.0 };

        let drink = self.h2o.min(mouths * 0.34 * demand * showers_mult * dt);
        let eat = mouths * 0.33 * demand * kitchen_mult;
        self.h2o -= drink;
        self.used += drink;
        self.o2 -= mouths * 0.48 * demand * breath_mult * dt;
        self.bio -= eat * dt;

        let k = (dt * 0.8).min(1.0);
        self.flow_pwr += ((self.pwr - had_pwr) / dt - self.flow_pwr) * k;
        self.flow_h2o += ((self.h2o - had_h2o) / dt - self.flow_h2o) * k;
        self.flow_o2 += ((self.o2 - had_o2) / dt - self.flow_o2) * k;
        self.flow_bio += (food_rate - eat - self.flow_bio) * k;

        self.pwr = self.pwr.min(cap_pwr).max(0.0);
        self.h2o = self.h2o.min(cap_h2o).max(0.0);
        self.o2 = self.o2.min(cap_o2).max(0.0);
        self.bio = self.bio.min(cap_bio).max(0.0);
        self.used = self.used.min(140.0);
        if self.pwr < DARK {
            self.storm_ok = false;
        }

        // Mood
        self.grief = (self.grief - dt * 0.35).max(0.0);
        let mut goal = 52.0 - self.grief + self.near_mood
            + if self.cat.is_some() { 8.0 } else { 0.0 }
            + if self.land_open(LandId::Spring) { 8.0 } else { 0.0 };
        for m in &self.machines {
            let t = m.spec();
            if t.mood > 0.0 && m.build_left == 0.0 && (m.running || t.power == 0.0) {
                goal += t.mood;
            }
        }
        if let Some(beacon) = self
            .machines
            .iter()
            .find(|m| m.ty == MachType::Beacon && m.build_left == 0.0)
        {
            goal += (beacon.stage as f64) * 3.0;
        }
        for c in &self.crew {
            if c.alive {
                goal += if c.trait_kind == Trait::Cheer { 7.0 } else { 0.0 }
                    - if c.sick > 0.0 { 6.0 } else { 0.0 }
                    - if c.hp < 50.0 { 8.0 } else { 0.0 };
            }
        }
        for id in STOCK_KINDS {
            if self.stock_pct(id) < id.low_threshold() {
                goal -= 14.0;
            }
        }
        self.mood += (goal.min(100.0).max(0.0) - self.mood) * (dt * 0.035).min(1.0);
        for id in STOCK_KINDS {
            if self.stock_pct(id) < id.low_threshold() {
                self.ran_low = true;
            }
        }
    }

    pub(crate) fn step_trouble(&mut self, dt: f64) {
        let walls_mult = if self.has_idea(IdeaId::Walls) { 0.8 } else { 1.0 };
        let storm = self.weather_is(WeatherId::Storm);
        let rod = self.has_running(MachType::Rod);
        let day_f = self.day as f64;

        let n_m = self.machines.len();
        for mi in 0..n_m {
            if self.machines[mi].shake > 0.0 {
                self.machines[mi].shake = (self.machines[mi].shake - dt * 2.4).max(0.0);
            }
            let m = self.machines[mi];
            if !m.needs_crew() || m.build_left > 0.0 {
                continue;
            }
            let age = (1.0 + (day_f - 1.0) * AGE) * walls_mult * self.world.kind.spec().wear;
            let ice_mult = if m.land == LandId::Ice { 0.75 } else { 1.0 };
            let boost_mult = if self.boost_of(&m) > 1.0 { 1.15 } else { 1.0 };
            self.machines[mi].condition =
                (m.condition - m.spec().wear * age * ice_mult * boost_mult * dt).max(0.0);
            if self.machines[mi].telegraph <= 0.0 {
                continue;
            }
            self.machines[mi].telegraph -= dt;
            if self.machines[mi].telegraph > 0.0 {
                continue;
            }
            self.machines[mi].telegraph = 0.0;
            let dmg = (30.0 + day_f * 1.5).min(50.0);
            self.machines[mi].condition = (self.machines[mi].condition - dmg).max(0.0);
            self.machines[mi].shake = 1.0;
            self.push_ui(UI_PING, COL_BAD as f64, 0.0, m.x, 0.0, m.z);
            self.push_ui(UI_SPARKS, COL_BAD as f64, 8.0, m.x, 0.9, m.z);
            self.push_ui(UI_FLOAT, 10.0, 0.0, m.x, 1.5, m.z);
            self.emit(SimEvent::Sound(Sound::Fault));
        }

        let active_count = self.machines.iter().filter(|m| m.needs_crew()).count();
        let crowd = 1.0 + (active_count.saturating_sub(6) as f64) * 0.07;
        self.next_fault_timer -= dt * crowd * if storm && !rod { 2.0 } else { 1.0 };
        if storm && rod {
            self.fill(Good::Pwr, 2.5 * dt);
        }
        if self.next_fault_timer > 0.0 {
            return;
        }
        let base = if self.day < 15 {
            22.0 - day_f * 0.9
        } else {
            9.0 - (day_f - 14.0) * 0.1
        };
        self.next_fault_timer = base.max(6.0) + self.rng.next_f64() * 6.0;
        let can: Vec<usize> = self
            .machines
            .iter()
            .enumerate()
            .filter(|(_, m)| m.needs_crew() && m.build_left == 0.0 && m.telegraph <= 0.0)
            .map(|(i, _)| i)
            .collect();
        if can.is_empty() {
            return;
        }
        let pick = can[(self.rng.next_f64() * (can.len() as f64)).floor() as usize];
        self.machines[pick].telegraph = if self.has_idea(IdeaId::Alarm) { 6.8 } else { 3.4 };
        self.machines[pick].shake = 0.55;
        let (px, pz) = (self.machines[pick].x, self.machines[pick].z);
        self.push_ui(UI_PING, Kind::Pwr as u8 as f64, 0.0, px, 0.0, pz);
        self.emit(SimEvent::Sound(Sound::Warn));
    }

    pub(crate) fn step_robots(&mut self, dt: f64) {
        if !self.runs(MachType::Robots) {
            return;
        }
        self.robot_t -= dt;
        if self.robot_t > 0.0 {
            return;
        }
        let mut best: Option<(usize, f64)> = None;
        for (mi, m) in self.machines.iter().enumerate() {
            if !m.needs_crew()
                || m.build_left > 0.0
                || m.condition >= 70.0
                || self.worker_on_slot(m.slot_id).is_some()
            {
                continue;
            }
            if best.map_or(true, |(_, bc)| m.condition < bc) {
                best = Some((mi, m.condition));
            }
        }
        let Some((mi, _)) = best else { return };
        self.robot_t = 7.0;
        self.machines[mi].condition = (self.machines[mi].condition + 35.0).min(100.0);
        self.machines[mi].bump = 0.6;
        let (mx, mz) = (self.machines[mi].x, self.machines[mi].z);
        self.push_ui(UI_SPARKS, COL_STAR as f64, 6.0, mx, 0.4, mz);
        self.push_ui(UI_FLOAT, 11.0, 0.0, mx, 1.6, mz);
    }

    /// The beacon has been lit. It counts the seconds it shines, and waits when the power is out.
    pub(crate) fn step_light(&mut self, dt: f64) {
        if !self.lighting() {
            return;
        }
        if self.pwr <= DARK {
            if !self.light_low {
                self.light_low = true;
                self.push_ui(UI_SAY, 14.0, 0.0, 0.0, 3.2, 0.0);
                self.emit(SimEvent::Sound(Sound::Fault));
            }
            return;
        }
        if self.light_low && self.pwr > 12.0 {
            self.light_low = false; // say it again next time
        }
        let was = self.light;
        self.light += dt;
        for n in 1..DAY_SHIFTS {
            let at = SHIFT_SEC * n as f64;
            if was < at && self.light >= at {
                self.push_ui(UI_SAY, 15.0, (DAY_SHIFTS - n) as f64, 0.0, 2.8, 0.0);
            }
        }
        if self.light < LIGHT_SEC {
            return;
        }
        self.weather = None;
        self.won = self.day;
        self.hold = true;
        self.note(Tale::Lit, 0);
        self.emit(SimEvent::Won);
    }

    pub(crate) fn step_effects(&mut self, dt: f64) {
        for l in &mut self.lands {
            if l.bump > 0.0 {
                l.bump = (l.bump - dt * 2.0).max(0.0);
            }
        }
        for m in &mut self.machines {
            if m.bump > 0.0 {
                m.bump = (m.bump - dt * 3.2).max(0.0);
            }
        }
    }

    pub fn step_sim(&mut self, dt: f64, held_crew: Option<u8>) {
        if self.game_over || self.hold {
            return;
        }
        self.held_crew = held_crew;
        self.step_effects(dt);
        if !self.intro_done {
            self.step_intro(dt);
            return;
        }
        self.time += dt;
        if self.crew_intro_idx < FIRST_CREW.len() {
            self.crew_intro_timer -= dt;
            if self.crew_intro_timer <= 0.0 {
                let def = FIRST_CREW[self.crew_intro_idx];
                self.crew_intro_idx += 1;
                self.add_crew(def, None);
                self.emit(SimEvent::Sound(Sound::Tap));
                self.crew_intro_timer = 2.6;
                if self.crew_intro_idx == FIRST_CREW.len() {
                    self.push_ui(UI_SAY, 2.0, 0.0, 0.0, 3.0, 0.0);
                }
            }
        }
        if let Some(ref mut s) = self.ship {
            s.t += dt;
        }
        self.shift_t += dt;
        if self.shift_t >= SHIFT_SEC {
            self.next_shift();
        }
        let target_mix = if self.eclipse { 1.0 } else { 0.0 };
        self.eclipse_mix += (target_mix - self.eclipse_mix) * (dt * 2.4).min(1.0);
        self.step_builders(dt);
        self.step_trouble(dt);
        self.step_robots(dt);
        self.step_drops(dt);
        self.step_cat(dt);
        self.step_goals(dt);
        let n_crew = self.crew.len();
        for ci in 0..n_crew {
            if self.crew[ci].alive {
                self.step_crew_one(ci, dt);
            }
        }
        let alive = self.crew_now();
        self.step_flow(dt, alive);
        self.step_light(dt);
        if STOCK_KINDS
            .iter()
            .any(|&k| self.stock_pct(k) < k.low_threshold())
        {
            self.emit(SimEvent::Low);
        }
        if self.crew_intro_idx > 0 && alive == 0 {
            self.game_over = true;
            self.emit(SimEvent::Over);
        }
    }

    pub fn fast_forward_intro(&mut self, dt: f64) {
        while !self.intro_done && !self.game_over {
            self.step_sim(dt, None);
        }
    }
}
