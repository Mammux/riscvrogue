//! Sites, choices and opponents of the threads in `plotlines`.

use super::*;

impl DungeonState {
    /// The Last Survey's boon marks only the stairs, not the floor's contents.
    pub(super) fn apply_completed_chart(&mut self) {
        if !self.threads.iter().any(|thread| {
            thread.id == plotlines::LAST_SURVEY_ID && thread.is_complete()
        }) {
            return;
        }
        if let Some((sx, sy)) = self.stairs_pos() {
            self.explored[sy * W + sx] = true;
        }
    }

    pub(super) fn place_plot_sites(&mut self, rooms: &[Room]) {
        self.plot_sites.clear();
        let due: Vec<(usize, plotlines::PlotSiteKind)> = self
            .threads
            .iter()
            .enumerate()
            .filter_map(|(index, thread)| {
                thread
                    .site_for_depth(self.depth)
                    .map(|kind| (index, kind))
            })
            .collect();
        let mut used_rooms: Vec<usize> = Vec::new();
        for (slot_index, (thread_index, kind)) in due.into_iter().enumerate() {
            let Some(room_index) = self.pick_plot_room(rooms, slot_index, &used_rooms) else {
                continue;
            };
            used_rooms.push(room_index);
            let room = rooms[room_index];
            let thread = self.threads[thread_index];
            let mut rng = GameRng::new(
                self.seed
                    ^ 0x706c_6f74_7369_7465
                    ^ ((self.depth as u64) << 24)
                    ^ slot_index as u64,
            );
            let mut occupied: Vec<(usize, usize)> = self
                .items
                .iter()
                .map(|item| (item.x, item.y))
                .chain(self.hidden_items.iter().map(|item| (item.x, item.y)))
                .chain(self.monsters.iter().map(|monster| (monster.x, monster.y)))
                .chain(self.chests.iter().map(|chest| (chest.x, chest.y)))
                .chain(self.plot_sites.iter().map(|site| (site.x, site.y)))
                .collect();
            occupied.push((self.px, self.py));
            if let Some(stairs) = self.stairs_pos() {
                occupied.push(stairs);
            }
            let Some((x, y)) = find_free_floor_spot(&self.tiles, &room, &occupied, &mut rng) else {
                continue;
            };
            self.plot_sites.push(plotlines::PlotSite { x, y, kind });
            occupied.push((x, y));

            match kind {
                plotlines::PlotSiteKind::BlankSpot => {
                    self.spawn_plot_opponent(
                        plotlines::UNMAPPED_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                }
                plotlines::PlotSiteKind::Larder => {
                    self.spawn_plot_opponent(
                        plotlines::COOK_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                }
                plotlines::PlotSiteKind::CountingHouse => {
                    self.spawn_plot_opponent(
                        plotlines::TALLYMAN_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                    if thread.branch == plotlines::TOLL_BRANCH_REFUSED {
                        self.spawn_plot_adds(
                            MonsterKind::Hobgoblin,
                            2,
                            &room,
                            &mut occupied,
                            &mut rng,
                        );
                    }
                }
                plotlines::PlotSiteKind::HeadOfTable => {
                    self.spawn_plot_opponent(
                        plotlines::HOST_NAME_ID,
                        &room,
                        (x, y),
                        &mut occupied,
                        &mut rng,
                    );
                    if thread.seat_proofs() == 2 {
                        self.spawn_plot_adds(
                            MonsterKind::Skeleton,
                            2,
                            &room,
                            &mut occupied,
                            &mut rng,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn spawn_plot_opponent(
        &mut self,
        name_id: u8,
        room: &Room,
        fallback: (usize, usize),
        occupied: &mut Vec<(usize, usize)>,
        rng: &mut GameRng,
    ) {
        let Some(def) = plotlines::opponent_by_name_id(name_id) else {
            return;
        };
        let mut monster = Monster::new(def.kind, 0, 0, self.depth);
        monster.hp += def.hp_bonus;
        monster.max_hp += def.hp_bonus;
        monster.attack += def.attack_bonus;
        monster.name_id = def.name_id;
        let (x, y) =
            find_free_floor_spot(&self.tiles, room, occupied, rng).unwrap_or(fallback);
        monster.x = x;
        monster.y = y;
        self.monsters.push(monster);
        occupied.push((x, y));
    }

    pub(super) fn spawn_plot_adds(
        &mut self,
        kind: MonsterKind,
        count: usize,
        room: &Room,
        occupied: &mut Vec<(usize, usize)>,
        rng: &mut GameRng,
    ) {
        for _ in 0..count {
            let Some((x, y)) = find_free_floor_spot(&self.tiles, room, occupied, rng) else {
                break;
            };
            self.monsters
                .push(Monster::new(kind, x, y, self.depth));
            occupied.push((x, y));
        }
    }

    /// Spawn generic guards around a point in the room the player currently
    /// occupies. Used when a prompt turns into a fight.
    pub(super) fn spawn_plot_adds_near(&mut self, center: (usize, usize), kind: MonsterKind, count: usize) {
        for _ in 0..count {
            if let Some((x, y)) = self.find_plot_spawn_spot_near(center) {
                self.monsters
                    .push(Monster::new(kind, x, y, self.depth));
            }
        }
    }

    pub(super) fn spawn_plot_opponent_near(&mut self, name_id: u8, center: (usize, usize)) -> bool {
        let Some(def) = plotlines::opponent_by_name_id(name_id) else {
            return false;
        };
        let Some((x, y)) = self.find_plot_spawn_spot_near(center) else {
            return false;
        };
        let mut monster = Monster::new(def.kind, x, y, self.depth);
        monster.hp += def.hp_bonus;
        monster.max_hp += def.hp_bonus;
        monster.attack += def.attack_bonus;
        monster.name_id = def.name_id;
        self.monsters.push(monster);
        true
    }

    pub(super) fn find_plot_spawn_spot_near(&self, center: (usize, usize)) -> Option<(usize, usize)> {
        for radius in 1..=8i32 {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs().max(dy.abs()) != radius {
                        continue;
                    }
                    let x = center.0 as i32 + dx;
                    let y = center.1 as i32 + dy;
                    if !self.is_walkable(x, y) {
                        continue;
                    }
                    let (x, y) = (x as usize, y as usize);
                    if (x, y) == (self.px, self.py)
                        || self.tile(x, y) == TILE_STAIRS
                        || self.find_monster_at(x, y).is_some()
                        || self.plot_site_at(x, y).is_some()
                    {
                        continue;
                    }
                    return Some((x, y));
                }
            }
        }
        None
    }

    pub(super) fn pick_plot_room(
        &self,
        rooms: &[Room],
        slot_index: usize,
        used_rooms: &[usize],
    ) -> Option<usize> {
        let mut candidates: Vec<usize> = Vec::new();
        for (allow_themed, require_big, exclude_used) in [
            (false, true, true),
            (false, true, false),
            (true, false, true),
            (true, false, false),
        ] {
            candidates = rooms
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(index, room)| {
                    !room.treasure
                        && (!exclude_used || !used_rooms.contains(index))
                        && (allow_themed || room.theme == RoomTheme::Ordinary)
                        && (!require_big
                            || (room.x2 - room.x1 >= 4 && room.y2 - room.y1 >= 4))
                })
                .map(|(index, _)| index)
                .collect();
            if !candidates.is_empty() {
                break;
            }
        }
        if candidates.is_empty() {
            candidates = rooms
                .iter()
                .enumerate()
                .filter(|(index, room)| *index > 0 && !room.treasure)
                .map(|(index, _)| index)
                .collect();
        }
        if candidates.is_empty() {
            candidates = rooms
                .iter()
                .enumerate()
                .filter(|(_, room)| !room.treasure)
                .map(|(index, _)| index)
                .collect();
        }
        if candidates.is_empty() {
            return None;
        }
        let mut rng = GameRng::new(
            self.seed ^ 0x726f_6f6d_7069_636b ^ ((self.depth as u64) << 16) ^ slot_index as u64,
        );
        Some(candidates[(rng.next_u32() as usize) % candidates.len()])
    }

    pub(super) fn plot_site_at(&self, x: usize, y: usize) -> Option<plotlines::PlotSite> {
        self.plot_sites
            .iter()
            .copied()
            .find(|site| site.x == x && site.y == y)
    }

    pub(super) fn interactive_plot_site_at(&self, x: usize, y: usize) -> bool {
        self.plot_site_at(x, y)
            .map(|site| site.kind.is_interactive())
            .unwrap_or(false)
    }

    pub(super) fn trigger_plot_site(&mut self) {
        let Some(site) = self.plot_site_at(self.px, self.py) else {
            return;
        };
        match site.kind {
            plotlines::PlotSiteKind::SurveyCamp => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::LAST_SURVEY_ID
                        && thread.stage == 0
                        && thread.sites[0] as u32 == self.depth
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_STARTED;
                self.plot_sites
                    .retain(|s| s.kind != plotlines::PlotSiteKind::SurveyCamp);
                self.set_message(
                    "A surveyor's camp, abandoned in a hurry. You take the unfinished chart.",
                );
                self.set_message(
                    "One landmark is missing from it: the cairn that should come next.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player discovered the thread The Last Survey.",
                ));
            }
            plotlines::PlotSiteKind::SurveyCairn => {
                let ready = self.threads.iter().any(|thread| {
                    thread.id == plotlines::LAST_SURVEY_ID
                        && thread.stage == plotlines::STAGE_STARTED
                        && thread.sites[1] as u32 == self.depth
                });
                if !ready {
                    return;
                }
                self.item_prompt = Some(ItemPrompt::SurveyCairn);
                self.replace_message(
                    "Take the surveyor's kit [k] or copy the bearings [b]? Esc leaves it.",
                );
            }
            plotlines::PlotSiteKind::WreckedWagon => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::UNPAID_TOLL_ID
                        && thread.stage == 0
                        && thread.sites[0] as u32 == self.depth
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_STARTED;
                self.plot_sites
                    .retain(|s| s.kind != plotlines::PlotSiteKind::WreckedWagon);
                self.set_message(
                    "The wagon's waybill is made out to Nib's counting house. The caravan never arrived.",
                );
                self.set_message(
                    "If the toll was not delivered, somebody below is still collecting it.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player discovered the thread The Unpaid Toll.",
                ));
            }
            plotlines::PlotSiteKind::TollHouse => {
                let ready = self.threads.iter().any(|thread| {
                    thread.id == plotlines::UNPAID_TOLL_ID
                        && thread.stage == plotlines::STAGE_STARTED
                        && thread.sites[1] as u32 == self.depth
                });
                if !ready {
                    return;
                }
                self.item_prompt = Some(ItemPrompt::TollHouse);
                self.replace_message(
                    "Pay the 60-gold toll [p] or tear up the demand [r]? Esc steps away.",
                );
            }
            plotlines::PlotSiteKind::LaidTable => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && thread.stage == 0
                        && thread.sites[0] as u32 == self.depth
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_STARTED;
                self.plot_sites
                    .retain(|s| s.kind != plotlines::PlotSiteKind::LaidTable);
                self.set_message(
                    "The place card bears your name. You take your seat and pocket the card.",
                );
                self.set_message(
                    "One more proof of invitation will admit you at the head of the table.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player discovered the thread The Empty Seat.",
                ));
            }
            plotlines::PlotSiteKind::Cellar => {
                let ready = self.threads.iter().any(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && matches!(
                            thread.stage,
                            plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                        )
                        && thread.sites[2] as u32 == self.depth
                        && thread.flags & plotlines::SEAT_PROOF_CELLAR == 0
                });
                if !ready {
                    return;
                }
                self.item_prompt = Some(ItemPrompt::Cellar);
                self.replace_message(
                    "Drink the Steward's toast [d] or take the bottle [t]? Esc leaves it.",
                );
            }
            plotlines::PlotSiteKind::BlankSpot
            | plotlines::PlotSiteKind::CountingHouse
            | plotlines::PlotSiteKind::Larder
            | plotlines::PlotSiteKind::HeadOfTable => {}
        }
    }

    /// Resolve the cairn's choice. The site is only removed once a choice is
    /// actually taken, so cancelling the prompt lets the player come back.
    pub(super) fn resolve_survey_cairn(&mut self, letter: u8) -> bool {
        if self.plot_site_at(self.px, self.py).map(|site| site.kind)
            != Some(plotlines::PlotSiteKind::SurveyCairn)
        {
            return false;
        }
        let Some(slot) = self.threads.iter().position(|thread| {
            thread.id == plotlines::LAST_SURVEY_ID
                && thread.stage == plotlines::STAGE_STARTED
                && thread.sites[1] as u32 == self.depth
        }) else {
            return false;
        };
        let branch = match letter {
            b'k' => plotlines::SURVEY_BRANCH_KIT,
            b'b' => plotlines::SURVEY_BRANCH_BEARINGS,
            _ => return false,
        };
        if branch == plotlines::SURVEY_BRANCH_KIT {
            let potion = Item {
                x: self.px,
                y: self.py,
                kind: ItemKind::Potion,
                amount: 0,
                bonus: 0,
                unique: 0,
                myth_id: 0,
                blessing: None,
                bonus_known: false,
            };
            if self.add_potion(&potion).is_ok() {
                self.set_message("You take a healing potion from the surveyor's kit.");
            } else {
                self.items.push(potion);
                self.set_message(
                    "The kit holds a healing potion, but your pack is full. You leave it at your feet.",
                );
            }
        } else {
            if let Some((sx, sy)) = self.stairs_pos() {
                self.explored[sy * W + sx] = true;
            }
            self.set_message("You copy the bearings. The stairs on this floor appear on your map.");
        }
        self.threads[slot].stage = plotlines::STAGE_MIDDLE;
        self.threads[slot].branch = branch;
        self.plot_sites
            .retain(|site| site.kind != plotlines::PlotSiteKind::SurveyCairn);
        self.record_debug(alloc::format!(
            "Player chose {} at the survey cairn.",
            if branch == plotlines::SURVEY_BRANCH_KIT {
                "the kit"
            } else {
                "the bearings"
            }
        ));
        true
    }

    /// Resolve the toll house's pay-or-fight choice. Insufficient gold leaves
    /// the prompt open so the player can refuse or walk away.
    pub(super) fn resolve_toll_house(&mut self, letter: u8) -> bool {
        if self.plot_site_at(self.px, self.py).map(|site| site.kind)
            != Some(plotlines::PlotSiteKind::TollHouse)
        {
            return false;
        }
        let Some(slot) = self.threads.iter().position(|thread| {
            thread.id == plotlines::UNPAID_TOLL_ID
                && thread.stage == plotlines::STAGE_STARTED
                && thread.sites[1] as u32 == self.depth
        }) else {
            return false;
        };
        let branch = match letter {
            b'p' => {
                if self.money < plotlines::TOLL_PRICE {
                    self.item_prompt = Some(ItemPrompt::TollHouse);
                    self.replace_message(
                        "You cannot afford the 60-gold toll. Refuse [r], or Esc to step away.",
                    );
                    return false;
                }
                self.money -= plotlines::TOLL_PRICE;
                plotlines::TOLL_BRANCH_PAID
            }
            b'r' => plotlines::TOLL_BRANCH_REFUSED,
            _ => return false,
        };
        self.threads[slot].stage = plotlines::STAGE_MIDDLE;
        self.threads[slot].branch = branch;
        self.plot_sites
            .retain(|site| site.kind != plotlines::PlotSiteKind::TollHouse);
        if branch == plotlines::TOLL_BRANCH_PAID {
            self.set_message(
                "You pay 60 gold and receive a stamped receipt. The bailiffs stand down.",
            );
        } else {
            self.set_message("You tear up the demand. The bailiffs draw steel.");
            self.spawn_plot_adds_near((self.px, self.py), MonsterKind::Hobgoblin, 2);
        }
        self.record_debug(alloc::format!(
            "Player chose {} at the toll house.",
            if branch == plotlines::TOLL_BRANCH_PAID {
                "to pay"
            } else {
                "to refuse"
            }
        ));
        true
    }

    /// Resolve the cellar's toast-or-bottle choice. Both choices grant the
    /// proof of invitation; taking the bottle also wakes the Steward.
    pub(super) fn resolve_cellar(&mut self, letter: u8) -> bool {
        if self.plot_site_at(self.px, self.py).map(|site| site.kind)
            != Some(plotlines::PlotSiteKind::Cellar)
        {
            return false;
        }
        let Some(slot) = self.threads.iter().position(|thread| {
            thread.id == plotlines::EMPTY_SEAT_ID
                && matches!(
                    thread.stage,
                    plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                )
                && thread.sites[2] as u32 == self.depth
                && thread.flags & plotlines::SEAT_PROOF_CELLAR == 0
        }) else {
            return false;
        };
        match letter {
            b'd' => {
                self.threads[slot].flags |= plotlines::SEAT_PROOF_CELLAR;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.bless_turns = self.bless_turns.max(12);
                self.set_message(
                    "You drink the Steward's toast. A warm blessing settles over you.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player drank the Steward's toast for the second proof.",
                ));
            }
            b't' => {
                self.threads[slot].flags |= plotlines::SEAT_PROOF_CELLAR;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.set_message(
                    "You take the bottle as proof. The Steward rises slowly from his chair.",
                );
                self.spawn_plot_opponent_near(plotlines::STEWARD_NAME_ID, (self.px, self.py));
                self.record_debug(alloc::string::String::from(
                    "Player took the cellar bottle and woke the Steward.",
                ));
            }
            _ => return false,
        }
        self.plot_sites
            .retain(|site| site.kind != plotlines::PlotSiteKind::Cellar);
        true
    }

    pub(super) fn complete_plot_opponent_if_needed(&mut self, monster_name: &str) {
        let Some(def) = plotlines::opponent_by_name(monster_name) else {
            return;
        };
        match def.name_id {
            plotlines::UNMAPPED_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::LAST_SURVEY_ID
                        && thread.stage == plotlines::STAGE_MIDDLE
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_COMPLETE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::BlankSpot);
                self.set_message(
                    "The Unmapped unravels. The blank spaces on the chart fill themselves in.",
                );
                self.set_message(
                    "Thread complete: The Last Survey. New floors will show their stairs.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player completed the thread The Last Survey.",
                ));
            }
            plotlines::TALLYMAN_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::UNPAID_TOLL_ID
                        && thread.stage == plotlines::STAGE_MIDDLE
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_COMPLETE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::CountingHouse);
                self.set_message(
                    "Nib's ledger falls open. Every name in it is crossed out but yours.",
                );
                self.set_message(
                    "Thread complete: The Unpaid Toll. Gold finds are worth 20% more.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player completed the thread The Unpaid Toll.",
                ));
            }
            plotlines::COOK_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && matches!(
                            thread.stage,
                            plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                        )
                        && thread.flags & plotlines::SEAT_PROOF_LARDER == 0
                }) else {
                    return;
                };
                self.threads[slot].flags |= plotlines::SEAT_PROOF_LARDER;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::Larder);
                self.set_message(
                    "The Cook falls. You take the larder key as proof of invitation.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player defeated the Cook for the second proof.",
                ));
            }
            plotlines::STEWARD_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && matches!(
                            thread.stage,
                            plotlines::STAGE_STARTED | plotlines::STAGE_MIDDLE
                        )
                        && thread.flags & plotlines::SEAT_PROOF_CELLAR == 0
                }) else {
                    return;
                };
                self.threads[slot].flags |= plotlines::SEAT_PROOF_CELLAR;
                self.threads[slot].stage = plotlines::STAGE_MIDDLE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::Cellar);
                self.set_message(
                    "The Steward falls. The bottle in your hand is proof of invitation.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player defeated the Steward for the second proof.",
                ));
            }
            plotlines::HOST_NAME_ID => {
                let Some(slot) = self.threads.iter().position(|thread| {
                    thread.id == plotlines::EMPTY_SEAT_ID
                        && thread.stage == plotlines::STAGE_MIDDLE
                }) else {
                    return;
                };
                self.threads[slot].stage = plotlines::STAGE_COMPLETE;
                self.plot_sites
                    .retain(|site| site.kind != plotlines::PlotSiteKind::HeadOfTable);
                self.set_message("The Host slumps in his chair. The dinner is over.");
                self.set_message(
                    "Thread complete: The Empty Seat. Death will wait once.",
                );
                self.record_debug(alloc::string::String::from(
                    "Player completed the thread The Empty Seat.",
                ));
            }
            _ => {}
        }
    }

    pub(super) fn consume_empty_seat_boon(&mut self) -> bool {
        let Some(thread) = self.threads.iter_mut().find(|thread| {
            thread.id == plotlines::EMPTY_SEAT_ID
                && thread.stage == plotlines::STAGE_COMPLETE
                && thread.flags & plotlines::SEAT_BOON_SPENT == 0
        }) else {
            return false;
        };
        thread.flags |= plotlines::SEAT_BOON_SPENT;
        true
    }

    /// Gold in a pile or chest, with the bonus from The Unpaid Toll.
    pub(super) fn gold_value(&self, item: &Item) -> u32 {
        let amount = item.amount.max(1) as u32;
        if self
            .threads
            .iter()
            .any(|thread| thread.id == plotlines::UNPAID_TOLL_ID && thread.is_complete())
        {
            plotlines::gold_with_toll_bonus(amount)
        } else {
            amount
        }
    }
}
