//! Setting a scene for the film and for tests. The game itself never calls this.
//! One order per line, for example `set parts 134`, `machine hill1 beacon`, `work hill1 2.5`.
//! `hill1` is the first plot on the first hill, `home2` the second plot at home, counted from the last, `s12` cell 12.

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
            "settle" => self.settle(word(1).map_or(Some(0), |w| self.slot_from_str(w))?, 0.03),
            "set" => {
                let v = num(2)?;
                match word(1)? {
                    "pwr" => self.pwr = v,
                    "h2o" => self.h2o = v,
                    "used" => self.used = v,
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
                let id = self.region_from_str(word(1)?)?;
                self.seen |= 1 << id;
                if self.own_land(id).is_none() {
                    let l = self.world.regions[id as usize];
                    self.queue += 1;
                    self.lands.push(LandState {
                        id, x: l.x, z: l.z, rx: 2.2, rz: 2.2,
                        build_left: 0.0, build_total: 1.0, build_anim: 1.0, bump: 0.0, q: self.queue,
                    });
                }
            }
            "seen" => self.seen |= 1 << self.region_from_str(word(1)?)?,
            "light" => {
                self.light = num(1)?;
                self.weather = Some(WeatherState { id: WeatherId::Storm, left: 1 });
            }
            "machine" => {
                let hab = self.hab().map(|m| m.slot_id);
                let slot = self.slot_from_str(word(1)?).filter(|&s| Some(s) != hab)?;
                let ty = MachType::from_str(word(2)?).filter(|&t| t != MachType::Hab)?;
                self.clear_slot(slot);
                self.place_machine(ty, slot, ty.spec().shifts);
                self.finish(slot);
            }
            "clear" => {
                let hab = self.hab().map(|m| m.slot_id);
                self.clear_slot(self.slot_from_str(word(1)?).filter(|&s| Some(s) != hab)?);
            }
            "finish" => {
                for slot in self.machines.iter().map(|m| m.slot_id).collect::<Vec<_>>() {
                    self.finish(slot);
                }
            }
            "condition" | "surge" | "crop" | "step" | "work" => {
                let v = num(2)?;
                let mi = self.machine_idx(self.slot_from_str(word(1)?)?)?;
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
                    c.look = None;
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
                self.cat = Some(Cat { x: 7.0, z: 11.6, tx: 10.0, tz: 11.6, wait: 0.0, hop: 0.0 });
            }
            _ => return None,
        }
        Some(())
    }

    fn clear_slot(&mut self, slot: u8) {
        self.machines.retain(|m| m.slot_id != slot);
        self.relink();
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
        self.relink();
    }

    /// "ice" is the nearest ice field, "ice2" the next one, "r4" region 4
    fn region_from_str(&self, s: &str) -> Option<u8> {
        let (word, n) = split_number(s);
        if word == "r" {
            return Some(n as u8).filter(|&r| (r as usize) < REGIONS);
        }
        let land = LandId::from_str(word)?;
        let far = self.world.steps(HOME);
        let mut all: Vec<u8> = (1..REGIONS as u8).filter(|&r| self.world.regions[r as usize].land == land).collect();
        all.sort_by_key(|&r| (far[r as usize], r));
        all.get(n.max(1) - 1).copied()
    }

    pub fn slot_from_str(&self, s: &str) -> Option<u8> {
        let (word, n) = split_number(s);
        let region = match word {
            "hab" => return self.hab().map(|m| m.slot_id),
            "s" => return Some(n as u8).filter(|&s| (s as usize) < NUM_SLOTS),
            "home" => {
                // The first machines usually stand in the first cells, so count from the other end
                let hab = self.hab().map(|m| m.slot_id);
                return (0..CELLS as u8).rev().filter(|&s| Some(s) != hab).nth(n.max(1) - 1);
            }
            _ => self.region_from_str(word)?,
        };
        self.world.slots.iter().filter(|s| s.region == region && s.plot).nth(n.max(1) - 1).map(|s| s.id)
    }
}

fn split_number(s: &str) -> (&str, usize) {
    let cut = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
    (&s[..cut], s[cut..].parse().unwrap_or(0))
}
