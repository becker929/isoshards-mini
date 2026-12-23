//! What a player can do. Each order says whether it worked.

use crate::*;

impl Game {
    pub fn buy_land(&mut self, region: u8) -> bool {
        if !self.can_open(region) || self.parts < self.land_cost(region) {
            return false;
        }
        let r = self.world.regions[region as usize];
        self.parts -= self.land_cost(region);
        let secs = self.build_secs(r.land.spec().shifts);
        self.queue += 1;
        self.lands.push(LandState {
            id: region,
            x: r.x,
            z: r.z,
            rx: 2.2,
            rz: 2.2,
            build_left: secs,
            build_total: secs,
            build_anim: 0.1,
            bump: 0.0,
            q: self.queue,
        });
        self.push_ui(UI_PING, COL_STAR as f64, 0.0, r.x, 0.0, r.z);
        self.emit(SimEvent::Sound(Sound::Dispatch));
        true
    }

    /// Send someone to see what a piece of land is good for
    pub fn look_at(&mut self, ci: usize, region: u8) -> bool {
        if !self.can_look(region) || !self.crew.get(ci).is_some_and(|c| c.alive) {
            return false;
        }
        let r = self.world.regions[region as usize];
        let c = self.crew[ci];
        let (path, path_len) = self.route(c.x, c.z, r.x, r.z);
        let c = &mut self.crew[ci];
        c.target_slot = None;
        c.look = Some(region);
        c.path = path;
        c.path_len = path_len;
        c.state = CrewState::Walking;
        c.task_time = 0.0;
        c.hop = 1.0;
        let spec = c.spec;
        self.push_ui(UI_PING, spec as u8 as f64, 0.0, r.x, 0.0, r.z);
        self.emit(SimEvent::Sound(Sound::Dispatch));
        true
    }

    /// Who should go and look: free, rested and near
    pub fn best_scout(&self, region: u8) -> Option<usize> {
        let r = self.world.regions.get(region as usize)?;
        let score = |c: &Crew| {
            (if matches!(c.state, CrewState::Idle | CrewState::Rest) { 0.0 } else { 100.0 })
                + hypot(c.x - r.x, c.z - r.z)
                + (100.0 - c.stamina) * 0.3
        };
        (0..self.crew.len())
            .filter(|&i| self.crew[i].alive && self.crew[i].look.is_none())
            .min_by(|&a, &b| score(&self.crew[a]).total_cmp(&score(&self.crew[b])))
    }

    /// The last stand: a day of light, in a storm
    pub fn light_beacon(&mut self) -> bool {
        if !self.can_light() {
            return false;
        }
        self.light = 0.001;
        self.light_low = false;
        self.next_weather = None;
        self.weather = Some(WeatherState { id: WeatherId::Storm, left: 1 });
        self.storm_ok = true;
        self.push_ui(UI_SAY, 13.0, 0.0, 0.0, 3.6, 0.0);
        self.emit(SimEvent::Sound(Sound::Eclipse));
        true
    }

    pub(crate) fn place_machine(&mut self, ty: MachType, slot_id: u8, shifts: u8) -> u8 {
        let t = ty.spec();
        let s = *self.world.slot(slot_id);
        let secs = self.build_secs(shifts);
        self.queue += 1;
        let m = Machine {
            slot_id: s.id,
            ty,
            kind: t.kind,
            x: s.x,
            z: s.z,
            rx: if ty == MachType::Hab { 1.42 } else { s.rx },
            rz: if ty == MachType::Hab { 0.92 } else { s.rz },
            px: s.px,
            pz: s.pz,
            wx: s.wx,
            wz: s.wz,
            land: s.land,
            stage: 1,
            tune: 1,
            q: self.queue,
            condition: 100.0,
            crop: 0.0,
            shake: 0.0,
            bump: 0.0,
            telegraph: 0.0,
            build_left: secs,
            build_total: secs,
            build_anim: 0.1,
            running: false,
            near: 1.0,
            next: None,
        };
        self.machines.push(m);
        if ty == MachType::Hab {
            for ci in 0..self.crew.len() {
                (self.crew[ci].home_x, self.crew[ci].home_z) = self.rest_spot(self.crew[ci].home);
            }
        }
        self.relink();
        s.id
    }

    pub fn build(&mut self, slot_id: u8, ty: MachType) -> bool {
        let t = ty.spec();
        if self.get_machine(slot_id).is_some()
            || !self.can_pay(ty)
            || !self.allowed(ty, slot_id)
        {
            return false;
        }
        self.parts -= t.cost;
        self.place_machine(ty, slot_id, t.shifts);
        let s = *self.world.slot(slot_id);
        self.push_ui(UI_PING, t.kind as u8 as f64, 0.0, s.x, 0.0, s.z);
        self.emit(SimEvent::Sound(Sound::Dispatch));
        true
    }

    pub fn tune_slot(&mut self, slot_id: u8) -> bool {
        let Some(mi) = self.machine_idx(slot_id) else {
            return false;
        };
        let m = self.machines[mi];
        if self.landing() || !self.can_tune(&m) || m.next.is_some() || m.build_left > 0.0 || !self.can_pay_tune(&m) {
            return false;
        }
        let secs = self.build_secs(1 + m.tune);
        let paid = Self::tune_cost(&m);
        let ore_cost = Self::tune_ore(&m);
        self.parts -= paid;
        self.ore -= ore_cost;
        self.queue += 1;
        let m_mut = &mut self.machines[mi];
        m_mut.next = Some(NextUpgrade {
            ty: m_mut.ty,
            tune: m_mut.tune + 1,
            paid,
            left: secs,
            total: secs,
        });
        m_mut.q = self.queue;
        self.push_ui(UI_PING, m.kind as u8 as f64, 0.0, m.x, 0.0, m.z);
        self.emit(SimEvent::Sound(Sound::Dispatch));
        true
    }

    pub fn upgrade_slot(&mut self, slot_id: u8) -> bool {
        let Some(mi) = self.machine_idx(slot_id) else {
            return false;
        };
        let m = self.machines[mi];
        let Some(up_ty) = self.better_of(&m) else {
            return false;
        };
        let paid = self.upgrade_cost(&m);
        if self.landing() || m.next.is_some() || m.build_left > 0.0 || self.parts < paid {
            return false;
        }
        let secs = self.build_secs(up_ty.spec().shifts);
        self.parts -= paid;
        self.queue += 1;
        let m_mut = &mut self.machines[mi];
        m_mut.next = Some(NextUpgrade {
            ty: up_ty,
            tune: 0,
            paid,
            left: secs,
            total: secs,
        });
        m_mut.q = self.queue;
        self.push_ui(UI_PING, m.kind as u8 as f64, 0.0, m.x, 0.0, m.z);
        self.emit(SimEvent::Sound(Sound::Dispatch));
        true
    }

    pub fn scrap_slot(&mut self, slot_id: u8) -> bool {
        let Some(mi) = self.machine_idx(slot_id) else {
            return false;
        };
        if self.landing() || self.machines[mi].kind == Kind::Hab {
            return false;
        }
        self.parts += Self::scrap_value(&self.machines[mi]);
        for ci in 0..self.crew.len() {
            if self.crew[ci].target_slot == Some(slot_id) {
                self.send_home(ci);
            }
        }
        let (mx, mz) = (self.machines[mi].x, self.machines[mi].z);
        self.machines.remove(mi);
        self.relink();
        self.push_ui(UI_SPARKS, COL_GREY as f64, 10.0, mx, 0.9, mz);
        self.emit(SimEvent::Sound(Sound::Fault));
        true
    }

    pub fn assign_crew_to_slot(&mut self, ci: usize, slot_id: u8, play_sfx: bool) -> bool {
        if self.landing() || ci >= self.crew.len() || !self.crew[ci].alive {
            return false;
        }
        let Some(mi) = self.machine_idx(slot_id) else {
            return false;
        };
        let m = self.machines[mi];
        if m.build_left > 0.0 || (m.kind != Kind::Hab && !m.needs_crew()) {
            return false;
        }
        if m.kind != Kind::Hab {
            if let Some(wi) = self.worker_on_slot(slot_id) {
                if wi != ci {
                    if play_sfx {
                        let w_id = self.crew[wi].name_id;
                        self.push_ui(UI_FLOAT, 0.0, w_id as f64, m.px, 1.3, m.pz);
                        self.emit(SimEvent::Sound(Sound::Full));
                    }
                    return false;
                }
                if self.crew[ci].state != CrewState::Walking {
                    return true;
                }
            }
        }
        let (dest_x, dest_z) = if m.kind == Kind::Hab {
            (self.crew[ci].home_x, self.crew[ci].home_z)
        } else {
            (m.wx, m.wz)
        };
        let (path, path_len) = self.route(self.crew[ci].x, self.crew[ci].z, dest_x, dest_z);
        let c_spec = self.crew[ci].spec;
        let c = &mut self.crew[ci];
        c.target_slot = Some(slot_id);
        c.look = None;
        c.path = path;
        c.path_len = path_len;
        c.state = CrewState::Walking;
        c.task_time = 0.0;
        c.hop = 1.0;
        self.machines[mi].bump = 0.45;
        self.push_ui(UI_PING, c_spec as u8 as f64, 0.0, dest_x, 0.0, dest_z);
        if play_sfx {
            self.emit(SimEvent::Sound(Sound::Dispatch));
        }
        true
    }

    pub fn send_home(&mut self, ci: usize) {
        if let Some(hab) = self.hab() {
            let slot_id = hab.slot_id;
            self.assign_crew_to_slot(ci, slot_id, false);
        }
    }

    pub fn take_cargo(&mut self, id: CargoId) -> bool {
        let Some(mut s) = self.ship else { return false };
        if s.picks < 1 {
            return false;
        }
        let Some(pos) = s.cargo[..s.cargo_len].iter().position(|&c| c == id) else {
            return false;
        };
        s.picks -= 1;
        for i in pos..s.cargo_len - 1 {
            s.cargo[i] = s.cargo[i + 1];
        }
        s.cargo_len -= 1;
        self.ship = Some(s);

        if let Some((good, n)) = id.give() {
            self.fill(good, n);
        }
        match id {
            CargoId::Tools => {
                for m in &mut self.machines {
                    if m.needs_crew() && m.build_left == 0.0 {
                        m.condition = (m.condition + 40.0).min(100.0);
                    }
                }
            }
            CargoId::Seeds => {
                for m in &mut self.machines {
                    if m.spec().crop > 0.0 && m.build_left == 0.0 {
                        m.crop = (m.crop + 70.0).min(100.0);
                    }
                }
            }
            CargoId::Treats => {
                self.mood = (self.mood + 35.0).min(100.0);
            }
            CargoId::Books => {
                let inc = self.idea_cost() * 0.7;
                self.idea += inc;
            }
            CargoId::Cat => {
                self.cat = Some(Cat {
                    x: SHIP_POS.0,
                    z: SHIP_POS.1 + 1.0,
                    tx: 11.0,
                    tz: 11.6,
                    wait: 2.0,
                    hop: 1.0,
                });
                self.note(Tale::Cat, 0);
            }
            _ => {}
        }
        let fk = if matches!(id, CargoId::Parts | CargoId::H2o | CargoId::Bio) { 2.0 } else { 1.0 };
        self.push_ui(UI_FLOAT, fk, id as u8 as f64, PARTS_POS.0, 1.1, PARTS_POS.1);
        self.emit(SimEvent::Sound(Sound::Crate));
        true
    }

    pub fn take_deal(&mut self, deal_idx: usize) -> bool {
        let Some(mut s) = self.ship else { return false };
        if s.kind != ShipKind::Trader || deal_idx >= s.deals_len {
            return false;
        }
        let d = s.deals[deal_idx];
        if !self.can_deal(&d) {
            return false;
        }
        self.sub_good(d.give_good, d.give_amt);
        self.fill(d.get_good, d.get_amt);
        for i in deal_idx..s.deals_len - 1 {
            s.deals[i] = s.deals[i + 1];
        }
        s.deals_len -= 1;
        s.picks = s.deals_len as u8;
        self.ship = Some(s);
        let global_idx = DEALS.iter().position(|x| x == &d).unwrap_or(0);
        self.push_ui(UI_FLOAT, 3.0, global_idx as f64, PARTS_POS.0, 1.1, PARTS_POS.1);
        self.emit(SimEvent::Sound(Sound::Crate));
        true
    }

    pub fn dismiss_ship(&mut self) {
        if let Some(ref mut s) = self.ship {
            s.picks = 0;
        }
    }

    pub fn tap_crew(&mut self, ci: usize) {
        if let Some(c) = self.crew.get_mut(ci) {
            c.hop = 0.75;
        }
    }

    pub fn leaving_crew_idx(&self) -> Option<usize> {
        let alive_count = self.crew.iter().filter(|c| c.alive).count();
        if alive_count < self.max_crew() {
            return None;
        }
        let mut best_i = None;
        let mut best_score = f64::INFINITY;
        for (i, c) in self.crew.iter().enumerate() {
            if !c.alive {
                continue;
            }
            let sc = c.hp + c.stamina;
            if best_i.is_none() || sc < best_score {
                best_i = Some(i);
                best_score = sc;
            }
        }
        best_i
    }

    pub fn take_crew_by_name(&mut self, name: &str) -> bool {
        let Some(s) = self.ship else { return false };
        if s.kind != ShipKind::Crew || s.picks < 1 {
            return false;
        }
        let Some(idx) = s.crew[..s.crew_len].iter().position(|c| c.name == name) else {
            return false;
        };
        self.take_crew(idx)
    }

    pub fn take_crew(&mut self, opt_idx: usize) -> bool {
        let Some(mut s) = self.ship else { return false };
        if s.kind != ShipKind::Crew || s.picks < 1 || opt_idx >= s.crew_len {
            return false;
        }
        let who = s.crew[opt_idx];
        s.picks -= 1;
        self.ship = Some(s);
        let out_idx = self.leaving_crew_idx();
        let out_name_id = out_idx.map(|i| self.crew[i].name_id);
        self.crew
            .retain(|c| c.alive && Some(c.name_id) != out_name_id);
        let ci = self.add_crew(who, Some((SHIP_POS.0 + 1.6, SHIP_POS.1 + 0.7)));
        self.send_home(ci);
        self.note(Tale::Joined, who.id);
        self.push_ui(
            UI_SAY,
            4.0,
            who.id as f64,
            out_name_id.map_or(-1.0, |v| v as f64),
            3.0,
            0.0,
        );
        self.emit(SimEvent::Sound(Sound::Build));
        true
    }

    pub fn take_drop(&mut self, drop_id: u32) -> bool {
        let Some(pos) = self.drops.iter().position(|d| d.id == drop_id) else {
            return false;
        };
        let d = self.drops.remove(pos);
        self.parts += 3.0;
        self.ore += 2.0;
        self.push_ui(UI_PING, COL_STAR as f64, 0.0, d.x, 0.0, d.z);
        self.push_ui(UI_FLOAT, 4.0, 0.0, d.x, 0.8, d.z);
        self.emit(SimEvent::Sound(Sound::Crate));
        true
    }

    pub fn take_idea(&mut self, id: IdeaId) -> bool {
        if !self.idea_ready() {
            return false;
        }
        let shown_len = self.idea_pool.len().min(3);
        if !self.idea_pool[..shown_len].contains(&id) {
            return false;
        }
        let cost = self.idea_cost();
        self.idea -= cost;
        self.ideas.push(id);
        let mut leftover = [IdeaId::Wind; 3];
        let mut leftover_len = 0;
        for &o in &self.idea_pool[..shown_len] {
            if o != id {
                leftover[leftover_len] = o;
                leftover_len += 1;
            }
        }
        self.idea_pool.drain(..shown_len);
        self.idea_pool.extend_from_slice(&leftover[..leftover_len]);
        self.push_ui(UI_SAY, 7.0, id as u8 as f64, 0.0, 3.0, 0.0);
        self.emit(SimEvent::Sound(Sound::Build));
        true
    }

    pub fn pet_cat(&mut self) {
        if let Some(ref mut c) = self.cat {
            c.hop = 1.0;
            c.wait = 2.0;
            self.mood = (self.mood + 1.0).min(100.0);
        }
    }

    pub fn toggle_alone(&mut self, ci: usize) {
        if let Some(c) = self.crew.get_mut(ci) {
            c.alone = !c.alone;
        }
    }

    pub fn keep_going(&mut self) {
        self.hold = false;
    }
}
