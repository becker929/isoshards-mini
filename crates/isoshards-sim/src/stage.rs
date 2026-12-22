//! Setting a scene for the film and for tests. The game itself never calls this.
//! One order per line, for example `set parts 134`, `machine hill1 beacon`, `work hill1 2.5`.

use crate::*;

impl Game {
    /// True when the order was understood and did something.
    pub fn stage(&mut self, line: &str) -> bool {
        self.try_stage(line).is_some()
    }

    fn try_stage(&mut self, line: &str) -> Option<()> {
        let w: Vec<&str> = line.split_whitespace().collect();
        let word = |i: usize| w.get(i).copied();
        let num = |i: usize| word(i)?.parse::<f64>().ok().filter(|n| n.is_finite());
        match word(0)? {
            "set" => {
                let v = num(2)?;
                match word(1)? {
                    "pwr" => self.pwr = v,
                    "h2o" => self.h2o = v,
                    "o2" => self.o2 = v,
                    "bio" => self.bio = v,
                    "parts" => self.parts = v,
                    "ore" => self.ore = v,
                    "idea" => self.idea = v,
                    "mood" => self.mood = v,
                    "fault" => self.next_fault_timer = v,
                    "drop" => self.drop_t = v,
                    "shiftT" => self.shift_t = v,
                    "shift" => {
                        self.shift = v as u32;
                        self.day = self.shift / DAY_SHIFTS + 1;
                        self.eclipse = Self::is_night(self.shift);
                        self.eclipse_mix = if self.eclipse { 1.0 } else { 0.0 };
                    }
                    _ => return None,
                }
            }
            "calm" => {
                self.weather = None;
                self.next_weather = None;
                self.drops.clear();
                self.ship = None;
            }
            "rocks" => {
                self.weather = Some(WeatherState { id: WeatherId::Rocks, left: 1 });
                self.drop_t = 0.1;
            }
            "goals" => self.done_mask = (1 << GOALS.len()) - 1,
            "idea" => {
                let id = IdeaId::from_str(word(1)?)?;
                self.idea_pool.retain(|&i| i != id);
                if !self.ideas.contains(&id) {
                    self.ideas.push(id);
                }
            }
            "land" => {
                let id = LandId::from_str(word(1)?)?;
                if self.own_land(id).is_none() {
                    let l = id.spec();
                    self.queue += 1;
                    self.lands.push(LandState {
                        id, x: l.x, z: l.z, rx: 2.2, rz: 2.2,
                        build_left: 0.0, build_total: 1.0, build_anim: 1.0, bump: 0.0, q: self.queue,
                    });
                }
            }
            "machine" => {
                let slot = slot_from_str(word(1)?).filter(|&s| s != HAB_SLOT)?;
                let ty = MachType::from_str(word(2)?).filter(|&t| t != MachType::Hab)?;
                self.clear_slot(slot);
                self.place_machine(ty, slot, ty.spec().shifts);
                self.finish(slot);
            }
            "clear" => self.clear_slot(slot_from_str(word(1)?).filter(|&s| s != HAB_SLOT)?),
            "finish" => {
                for slot in self.machines.iter().map(|m| m.slot_id).collect::<Vec<_>>() {
                    self.finish(slot);
                }
            }
            "condition" | "surge" | "crop" | "step" | "work" => {
                let v = num(2)?;
                let mi = self.machine_idx(slot_from_str(word(1)?)?)?;
                let m = &mut self.machines[mi];
                match word(0)? {
                    "condition" => m.condition = v,
                    "surge" => m.telegraph = v,
                    "crop" => m.crop = v,
                    "step" => m.stage = v as u8,
                    // Put a job first in line, with at most this many seconds left
                    _ => {
                        m.q = 0;
                        if m.build_left > 0.0 {
                            m.build_left = m.build_left.min(v);
                        } else if let Some(n) = &mut m.next {
                            n.left = n.left.min(v);
                        } else {
                            return None;
                        }
                    }
                }
            }
            "crew" => {
                let who = *ROSTER.iter().find(|c| Some(c.name) == word(1))?;
                if self.crew.iter().any(|c| c.name_id == who.id) || self.crew.len() >= MAX_CREW {
                    return None;
                }
                self.add_crew(who, None);
                let met = ROSTER.iter().position(|c| c.id == who.id)? + 1;
                self.roster_idx = self.roster_idx.max(met);
            }
            "home" => {
                for c in self.crew.iter_mut().filter(|c| c.alive) {
                    c.state = CrewState::Idle;
                    c.target_slot = None;
                    c.path_len = 0;
                    c.x = c.home_x;
                    c.z = c.home_z;
                }
            }
            "skill" => {
                let v = num(1)?;
                self.crew.iter_mut().for_each(|c| c.xp = v);
            }
            "cat" => {
                self.cat = Some(Cat { x: 8.0, z: 7.0, tx: 9.0, tz: 7.0, wait: 0.0, hop: 0.0 });
            }
            _ => return None,
        }
        Some(())
    }

    fn clear_slot(&mut self, slot: u8) {
        self.machines.retain(|m| m.slot_id != slot);
        for c in self.crew.iter_mut().filter(|c| c.target_slot == Some(slot)) {
            c.target_slot = None;
            c.path_len = 0;
            if c.alive {
                c.state = CrewState::Idle;
            }
        }
    }

    fn finish(&mut self, slot: u8) {
        if let Some(mi) = self.machine_idx(slot) {
            let m = &mut self.machines[mi];
            m.build_left = 0.0;
            m.build_anim = 1.0;
            m.next = None;
            m.telegraph = 0.0;
        }
    }
}
