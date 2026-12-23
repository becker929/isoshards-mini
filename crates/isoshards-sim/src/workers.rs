//! Who does the work: build robots and crew.

use crate::*;

impl Game {
    pub(crate) fn sites(&self) -> Vec<(SiteId, u32)> {
        let mut out = Vec::with_capacity(8);
        for m in &self.machines {
            if m.work_left() > 0.0 {
                out.push((SiteId::Machine(m.slot_id), m.q));
            }
        }
        for l in &self.lands {
            if l.build_left > 0.0 {
                out.push((SiteId::Land(l.id), l.q));
            }
        }
        out.sort_by_key(|&(_, q)| q);
        out
    }

    pub(crate) fn step_builders(&mut self, dt: f64) {
        let todo = self.sites();
        let two_bots = self.has_running(MachType::Dock);
        if let Some(t) = self.bot.target {
            if !todo.iter().any(|&(id, _)| id == t) {
                self.bot.target = None;
            }
        }
        if two_bots {
            if let Some(t) = self.bot2.target {
                if !todo.iter().any(|&(id, _)| id == t) {
                    self.bot2.target = None;
                }
            }
        }

        // Bot 0
        let other0 = if two_bots { self.bot2.target } else { None };
        let site0 = self
            .bot
            .target
            .filter(|t| todo.iter().any(|&(id, _)| id == *t))
            .or_else(|| {
                todo.iter()
                    .map(|&(id, _)| id)
                    .find(|&id| other0 != Some(id))
            });
        self.step_one_builder(false, site0, dt);

        if two_bots {
            let other1 = self.bot.target;
            let site1 = self
                .bot2
                .target
                .filter(|t| todo.iter().any(|&(id, _)| id == *t))
                .or_else(|| {
                    todo.iter()
                        .map(|&(id, _)| id)
                        .find(|&id| other1 != Some(id))
                });
            self.step_one_builder(true, site1, dt);
        }
    }

    pub(crate) fn step_one_builder(&mut self, is_bot2: bool, site: Option<SiteId>, dt: f64) {
        let Some(site_id) = site else {
            let b = if is_bot2 { &mut self.bot2 } else { &mut self.bot };
            b.state = BotState::Idle;
            b.target = None;
            let dock_x = BOT_DOCK.0 - if is_bot2 { 1.0 } else { 0.0 };
            fly_to(&mut b.x, &mut b.z, dock_x, BOT_DOCK.1, 5.0, dt);
            return;
        };

        let (sx, sz, srx, srz, banim) = match site_id {
            SiteId::Machine(slot) => {
                let m = self.get_machine(slot).unwrap();
                (m.x, m.z, m.rx, m.rz, m.build_anim)
            }
            SiteId::Land(lid) => {
                let l = self.own_land(lid).unwrap();
                (l.x, l.z, l.rx, l.rz, l.build_anim)
            }
        };

        let spark = {
            let b = if is_bot2 { &mut self.bot2 } else { &mut self.bot };
            if b.state != BotState::Weld || b.target != Some(site_id) {
                b.state = BotState::Fly;
                b.target = Some(site_id);
                if !fly_to(&mut b.x, &mut b.z, sx + srx + 0.55, sz, 7.0, dt) {
                    return;
                }
                b.state = BotState::Weld;
                b.build_timer = 0.0;
            }
            orbit_bot(b, sx, sz, srx, srz, dt)
        };
        if spark {
            self.push_ui(UI_SPARKS, COL_STAR as f64, 2.0, sx, 0.4 + banim * 0.6, sz);
        }

        match site_id {
            SiteId::Machine(slot) => {
                let mi = self.machine_idx(slot).unwrap();
                let mut was_tune = false;
                let mut was_upgrade = false;
                if let Some(mut next) = self.machines[mi].next {
                    next.left = (next.left - dt).max(0.0);
                    if next.left > 0.0 {
                        self.machines[mi].next = Some(next);
                        return;
                    }
                    let m = &mut self.machines[mi];
                    if m.ty == MachType::Beacon {
                        m.stage += 1;
                    }
                    if next.tune > 0 {
                        m.tune = next.tune;
                        was_tune = true;
                    } else {
                        m.crop = 0.0;
                        was_upgrade = true;
                    }
                    m.ty = next.ty;
                    m.next = None;
                    m.condition = 100.0;
                    m.telegraph = 0.0;
                }
                let m = &mut self.machines[mi];
                m.build_left = (m.build_left - dt).max(0.0);
                if m.build_total > 0.0 {
                    m.build_anim = 0.12 + 0.78 * (1.0 - m.build_left / m.build_total);
                }
                if m.build_left > 0.0 {
                    return;
                }
                m.build_anim = 1.0;
                m.bump = 1.0;
                let (mx, mz, mkind, mty, mstage) = (m.x, m.z, m.kind, m.ty, m.stage);
                let beacon_done = mty == MachType::Beacon && mstage >= BEACON_STAGES;
                self.relink();
                if mty == MachType::Beacon && mstage == 1 {
                    self.note(Tale::Beacon, 0);
                } else if !was_tune && mty != MachType::Beacon && mty.spec().cost >= 30.0 && !self.notes.iter().any(|n| n.tale == Tale::Strong as u8) {
                    self.note(Tale::Strong, mty as u8);
                }
                self.push_ui(UI_PING, mkind as u8 as f64, 0.0, mx, 0.0, mz);
                self.push_ui(UI_SPARKS, mkind as u8 as f64, 12.0, mx, 0.9, mz);
                self.emit(SimEvent::Sound(Sound::Build));
                if beacon_done {
                    self.push_ui(UI_SAY, 12.0, 0.0, 0.0, 3.4, 0.0);
                } else if mty == MachType::Beacon && was_upgrade {
                    self.push_ui(UI_SAY, 9.0, mstage as f64, 0.0, 2.8, 0.0);
                } else if was_tune {
                    self.push_ui(UI_SAY, 10.0, mty as u8 as f64, 0.0, 2.8, 0.0);
                } else {
                    self.push_ui(UI_SAY, 11.0, mty as u8 as f64, 0.0, 2.8, 0.0);
                }
            }
            SiteId::Land(lid) => {
                let li = self.lands.iter().position(|l| l.id == lid).unwrap();
                let l = &mut self.lands[li];
                l.build_left = (l.build_left - dt).max(0.0);
                l.build_anim = 0.12 + 0.78 * (1.0 - l.build_left / l.build_total);
                if l.build_left > 0.0 {
                    return;
                }
                l.build_anim = 1.0;
                l.bump = 1.0;
                let (lx, lz) = (l.x, l.z);
                self.push_ui(UI_PING, COL_STAR as f64, 0.0, lx, 0.0, lz);
                self.push_ui(UI_SPARKS, COL_STAR as f64, 12.0, lx, 0.9, lz);
                self.emit(SimEvent::Sound(Sound::Build));
                let land = self.world.regions[lid as usize].land;
                self.note(Tale::Land, land as u8);
                self.push_ui(UI_SAY, 8.0, land as u8 as f64, 0.0, 2.8, 0.0);
            }
        }
    }

    pub(crate) fn learn_crew(&mut self, ci: usize, dt: f64) {
        let was = self.crew[ci].level();
        let mult = if self.runs(MachType::School) { 2.0 } else { 1.0 };
        self.crew[ci].xp += dt * mult;
        let now = self.crew[ci].level();
        if now == was {
            return;
        }
        self.crew[ci].hop = 1.0;
        let (cx, cz, cspec, cid) = (
            self.crew[ci].x,
            self.crew[ci].z,
            self.crew[ci].spec,
            self.crew[ci].name_id,
        );
        self.push_ui(UI_PING, cspec as u8 as f64, 0.0, cx, 0.0, cz);
        self.emit(SimEvent::Sound(Sound::Defuse));
        self.push_ui(UI_LATER, 4.0, cid as f64, now as f64, 3.0, 0.0);
    }

    pub(crate) fn look_around(&mut self, ci: usize) {
        let c = self.crew[ci];
        if !c.alone || c.level() < 1 || c.stamina < 55.0 || self.held_crew == Some(c.name_id) {
            return;
        }
        let lv = c.level();
        let mut target = None;
        for m in &self.machines {
            if (m.kind == c.spec || lv >= 3)
                && m.troubled()
                && self.worker_on_slot(m.slot_id).is_none()
            {
                target = Some(m.slot_id);
                break;
            }
        }
        if let Some(slot_id) = target {
            self.assign_crew_to_slot(ci, slot_id, false);
        }
    }

    #[inline]
    fn walk_speed(&self, ci: usize, weak: f64) -> f64 {
        3.65 * weak
            * if self.crew[ci].trait_kind == Trait::Quick { 1.4 } else { 1.0 }
            * if self.has_idea(IdeaId::Boots) { 1.33 } else { 1.0 }
    }

    /// Off to see new land: walk there, look around, come home and tell
    fn step_look(&mut self, ci: usize, region: u8, weak: f64, tire: f64, dt: f64) {
        let speed = self.walk_speed(ci, weak);
        let r = self.world.regions[region as usize];
        let c = &mut self.crew[ci];
        c.stamina = (c.stamina - tire).max(0.0);
        if c.state == CrewState::Walking {
            c.walk_phase += dt * 11.5 * weak;
            let (vx, vz) = if c.path_len > 0 { c.path[0] } else { (r.x, r.z + CELL * 0.5) };
            if fly_to(&mut c.x, &mut c.z, vx, vz, speed, dt) {
                if c.path_len > 0 {
                    c.path.copy_within(1.., 0);
                    c.path_len -= 1;
                } else {
                    c.state = CrewState::Look;
                    c.task_time = 0.0;
                    c.task_dur = LOOK_SEC;
                }
            }
            return;
        }
        c.task_time += dt;
        if c.task_time < c.task_dur {
            return;
        }
        c.look = None;
        c.state = CrewState::Idle;
        self.seen |= 1 << region;
        self.push_ui(UI_PING, COL_STAR as f64, 0.0, r.x, 0.0, r.z);
        self.push_ui(UI_SAY, 16.0, r.land as u8 as f64, 0.0, 3.2, 0.0);
        self.emit(SimEvent::Sound(Sound::Defuse));
        self.send_home(ci);
    }

    pub(crate) fn step_crew_one(&mut self, ci: usize, dt: f64) {
        if self.crew[ci].hop > 0.0 {
            self.crew[ci].hop = (self.crew[ci].hop - dt * 4.5).max(0.0);
        }
        let weak = (if self.o2 < LOW_O2 { 0.7 } else { 1.0 })
            * (if self.crew[ci].stamina < 12.0 { 0.6 } else { 1.0 })
            * (if self.crew[ci].sick > 0.0 { 0.8 } else { 1.0 });
        let tire = (if self.crew[ci].trait_kind == Trait::Sturdy { 0.7 } else { 1.0 }) * dt;
        if self.crew[ci].sick > 0.0 {
            let mult = if self.runs(MachType::Clinic) { 3.0 } else { 1.0 };
            self.crew[ci].sick = (self.crew[ci].sick - dt * mult).max(0.0);
        }

        let mi_opt = self.crew[ci]
            .target_slot
            .and_then(|sid| self.machine_idx(sid));
        let busy = matches!(
            self.crew[ci].state,
            CrewState::Walking | CrewState::Service | CrewState::Overdrive
        );
        let looking = self.crew[ci].look;
        if let Some(region) = looking {
            self.step_look(ci, region, weak, tire, dt);
        } else if busy && mi_opt.is_none() {
            self.crew[ci].target_slot = None;
            self.crew[ci].state = CrewState::Idle;
        }

        match self.crew[ci].state {
            _ if looking.is_some() => {}
            CrewState::Walking => {
                let mi = mi_opt.unwrap();
                let m = self.machines[mi];
                let home = m.kind == Kind::Hab;
                let speed = self.walk_speed(ci, weak);
                let c = &mut self.crew[ci];
                c.stamina = (c.stamina - tire).max(0.0);
                c.walk_phase += dt * 11.5 * weak;
                if c.path_len > 0 {
                    let (vx, vz) = c.path[0];
                    if fly_to(&mut c.x, &mut c.z, vx, vz, speed, dt) {
                        for i in 0..c.path_len - 1 {
                            c.path[i] = c.path[i + 1];
                        }
                        c.path_len -= 1;
                    }
                } else {
                    let (tx, tz) = if home { (c.home_x, c.home_z) } else { (m.wx, m.wz) };
                    if fly_to(&mut c.x, &mut c.z, tx, tz, speed, dt) {
                        c.state = if home { CrewState::Rest } else { CrewState::Overdrive };
                    }
                }
            }
            CrewState::Service => {
                let mi = mi_opt.unwrap();
                let (m_kind, m_slot, m_px, m_pz, m_x, m_z) = (
                    self.machines[mi].kind,
                    self.machines[mi].slot_id,
                    self.machines[mi].px,
                    self.machines[mi].pz,
                    self.machines[mi].x,
                    self.machines[mi].z,
                );
                let mult = (if self.crew[ci].spec == m_kind { 1.55 } else { 1.0 })
                    * (if self.crew[ci].trait_kind == Trait::Handy { 1.6 } else { 1.0 });
                self.crew[ci].task_time += dt * weak * mult;
                self.learn_crew(ci, dt);
                self.crew[ci].stamina = (self.crew[ci].stamina - 2.2 * tire).max(0.0);
                self.push_ui(UI_WORKING, m_slot as f64, 0.0, m_px, dt, m_pz);
                if self.crew[ci].task_time >= self.crew[ci].task_dur {
                    self.machines[mi].condition = 100.0;
                    self.machines[mi].bump = 1.0;
                    self.crew[ci].state = CrewState::Overdrive;
                    self.push_ui(UI_PING, Kind::Bio as u8 as f64, 0.0, m_px, 0.0, m_pz);
                    self.push_ui(UI_FLOAT, 6.0, m_kind as u8 as f64, m_x, 1.6, m_z);
                    self.emit(SimEvent::Sound(Sound::Repair));
                }
            }
            CrewState::Overdrive => {
                let mi = mi_opt.unwrap();
                self.learn_crew(ci, dt);
                self.crew[ci].stamina = (self.crew[ci].stamina - 1.9 * tire).max(0.0);
                if self.machines[mi].condition < 72.0 {
                    let c = &mut self.crew[ci];
                    c.state = CrewState::Service;
                    c.task_time = 0.0;
                    c.task_dur = 3.4;
                } else if self.crew[ci].stamina <= 10.0 {
                    self.send_home(ci);
                }
            }
            CrewState::Idle | CrewState::Rest | CrewState::Dead | CrewState::Look => {
                let safe = self.o2 >= LOW_O2 && self.bio >= LOW_BIO && self.h2o >= LOW_H2O;
                let rest_rate = (if safe { 9.0 } else { 3.5 })
                    * (if self.crew[ci].trait_kind == Trait::Sleeper { 1.5 } else { 1.0 })
                    * (if self.has_idea(IdeaId::Pillows) { 1.33 } else { 1.0 })
                    * (if self.crew[ci].sick > 0.0 { 0.5 } else { 1.0 });
                self.crew[ci].stamina = (self.crew[ci].stamina + rest_rate * dt).min(100.0);
                if safe {
                    let heal = if self.runs(MachType::Clinic) { 12.0 } else { 6.0 };
                    self.crew[ci].hp = (self.crew[ci].hp + heal * dt).min(100.0);
                }
                self.look_around(ci);
            }
        }

        if matches!(self.crew[ci].state, CrewState::Service | CrewState::Overdrive) {
            if let Some(mi) = mi_opt {
                if self.machines[mi].telegraph > 0.0 {
                    self.machines[mi].telegraph = 0.0;
                    self.machines[mi].bump = 0.9;
                    let found = if self.crew[ci].trait_kind == Trait::Lucky { 5.0 } else { 2.0 };
                    self.parts += found;
                    self.saved += 1;
                    let (m_px, m_pz, m_x, m_z) = (
                        self.machines[mi].px,
                        self.machines[mi].pz,
                        self.machines[mi].x,
                        self.machines[mi].z,
                    );
                    self.push_ui(UI_PING, Kind::Bio as u8 as f64, 0.0, m_px, 0.0, m_pz);
                    self.push_ui(UI_FLOAT, 7.0, found, m_x, 1.7, m_z);
                    self.emit(SimEvent::Sound(Sound::Defuse));
                }
            }
        }

        let mut drain = 0.0;
        let mut hurt_mask = 0u8;
        if self.o2 < LOW_O2 {
            drain += 1.6 + 2.4 * (1.0 - self.o2 / LOW_O2);
            hurt_mask |= 1;
        }
        if self.h2o < 2.0 {
            drain += 1.8;
            hurt_mask |= 2;
        }
        if self.bio < 2.0 {
            drain += 1.5;
            hurt_mask |= 4;
        }
        self.crew[ci].hurt_cause_mask = hurt_mask;
        self.crew[ci].hp = (self.crew[ci].hp - drain * dt).max(0.0);
        if self.crew[ci].hp > 0.0 {
            return;
        }
        let cause = if self.o2 < LOW_O2 {
            if self.pwr < 5.0 {
                DeathCause::AirAfterPower
            } else if self.h2o < 5.0 {
                DeathCause::AirAfterWater
            } else {
                DeathCause::Air
            }
        } else if self.h2o < 5.0 {
            DeathCause::Water
        } else {
            DeathCause::Food
        };
        self.last_death = cause;
        self.death_log.push(cause);
        let (name_id, cx, cz) = (self.crew[ci].name_id, self.crew[ci].x, self.crew[ci].z);
        self.crew[ci].alive = false;
        self.crew[ci].state = CrewState::Dead;
        self.crew[ci].target_slot = None;
        self.crew[ci].look = None;
        self.note(Tale::Died, name_id);
        self.grief = (self.grief + 30.0).min(60.0);
        self.push_ui(UI_PING, COL_BAD as f64, 0.0, cx, 0.0, cz);
        self.emit(SimEvent::Sound(Sound::Death));
        self.emit(SimEvent::Died(name_id));
    }
}
