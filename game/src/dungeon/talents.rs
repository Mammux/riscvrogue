//! Talent trees, passive hooks, and prepared active loadouts.

use super::*;

pub(crate) const TALENT_COUNT: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PassiveKind {
    Might,
    Warding,
    Toughness,
    Focus,
    Swift,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ActiveKind {
    PowerStrike,
    Shield,
    Heal,
    Bolt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TalentCost {
    Mana(u8),
    Cooldown(u8),
}

impl ActiveKind {
    pub(crate) fn cost(self) -> TalentCost {
        match self {
            ActiveKind::PowerStrike => TalentCost::Cooldown(3),
            ActiveKind::Shield => TalentCost::Cooldown(5),
            ActiveKind::Heal => TalentCost::Cooldown(4),
            ActiveKind::Bolt => TalentCost::Mana(4),
        }
    }

    pub(crate) fn aims(self) -> bool {
        matches!(self, ActiveKind::PowerStrike | ActiveKind::Bolt)
    }

    pub(crate) fn description(self) -> &'static str {
        match self {
            ActiveKind::PowerStrike => {
                "Aimed melee strike in a direction: weapon damage + rank*3 + STR/4."
            }
            ActiveKind::Shield => {
                "Self: grants +4 AC for 4 + rank turns."
            }
            ActiveKind::Heal => {
                "Self: restores 8 + rank*4 HP. Refuses at full health."
            }
            ActiveKind::Bolt => {
                "Aimed bolt in a direction: 1d6 + primary stat/3 + rank*2 fire damage."
            }
        }
    }
}

impl PassiveKind {
    pub(crate) fn description(self) -> &'static str {
        match self {
            PassiveKind::Might => "+rank melee and ranged damage.",
            PassiveKind::Warding => "+rank AC.",
            PassiveKind::Toughness => "+4*rank maximum HP.",
            PassiveKind::Focus => "+2*rank maximum mana.",
            PassiveKind::Swift => "Talent cooldowns are rank turns shorter.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TalentKind {
    Passive(PassiveKind),
    Active(ActiveKind),
}

#[derive(Clone, Copy)]
pub(crate) struct TalentDef {
    pub(crate) id: u8,
    pub(crate) class: CharacterClass,
    pub(crate) branch: &'static str,
    pub(crate) name: &'static str,
    pub(crate) kind: TalentKind,
    pub(crate) max_rank: u8,
    pub(crate) prereq: Option<(u8, u8)>,
    pub(crate) required_path: Option<ClassPath>,
}

impl TalentDef {
    pub(crate) fn is_active(&self) -> bool {
        matches!(self.kind, TalentKind::Active(_))
    }

    pub(crate) fn description(&self) -> &'static str {
        match self.kind {
            TalentKind::Passive(kind) => kind.description(),
            TalentKind::Active(kind) => kind.description(),
        }
    }
}

macro_rules! talent {
    ($id:expr, $class:ident, $branch:expr, $name:expr, $kind:expr, $max:expr, $prereq:expr, $path:expr) => {
        TalentDef {
            id: $id,
            class: CharacterClass::$class,
            branch: $branch,
            name: $name,
            kind: $kind,
            max_rank: $max,
            prereq: $prereq,
            required_path: $path,
        }
    };
}

macro_rules! class_block {
    ($base:expr, $class:ident, $b1:expr, $b2:expr, $b3:expr, $p1:ident, $p2:ident,
     $n0:expr, $n1:expr, $n2:expr, $n3:expr, $n4:expr, $n5:expr, $n6:expr, $n7:expr,
     $p3:expr, $a3:expr, $a6:expr, $a7:expr) => {
        [
            talent!($base + 0, $class, $b1, $n0, TalentKind::Passive(PassiveKind::Might), 3, None, None),
            talent!($base + 1, $class, $b1, $n1, TalentKind::Active(ActiveKind::PowerStrike), 2, Some(($base + 0, 1)), None),
            talent!($base + 2, $class, $b2, $n2, TalentKind::Passive(PassiveKind::Warding), 3, None, None),
            talent!($base + 3, $class, $b2, $n3, TalentKind::Active(ActiveKind::Shield), 1, Some(($base + 2, 1)), None),
            talent!($base + 4, $class, $b3, $n4, TalentKind::Passive($p3), 3, None, None),
            talent!($base + 5, $class, $b3, $n5, TalentKind::Active($a3), 2, Some(($base + 4, 1)), None),
            talent!($base + 6, $class, $b3, $n6, TalentKind::Active($a6), 1, Some(($base + 1, 1)), Some(ClassPath::$p1)),
            talent!($base + 7, $class, $b3, $n7, TalentKind::Active($a7), 1, Some(($base + 3, 1)), Some(ClassPath::$p2)),
        ]
    };
}

use ActiveKind::{Bolt, Heal, PowerStrike, Shield};
use PassiveKind::{Focus, Toughness};

const WARRIOR_TALENTS: [TalentDef; 8] = class_block!(0, Warrior, "Arms", "Fortress", "Discipline", Berserker, Bulwark,
    "Warrior's Might", "Crushing Blow", "Iron Skin", "Bulwark Guard", "Battle Hardened", "Second Wind",
    "Berserk Strike", "Shield Wall", Toughness, Heal, PowerStrike, Shield);
const ROGUE_TALENTS: [TalentDef; 8] = class_block!(8, Rogue, "Blades", "Shadows", "Opportunism", Assassin, Shadowdancer,
    "Keen Edge", "Backstab", "Nimble Defense", "Smoke Guard", "Street Tough", "Field Dressing",
    "Assassin's Strike", "Shadow Cloak", Toughness, Heal, PowerStrike, Shield);
const PALADIN_TALENTS: [TalentDef; 8] = class_block!(16, Paladin, "Zeal", "Aegis", "Devotion", Crusader, Warden,
    "Righteous Force", "Holy Strike", "Blessed Armor", "Sacred Aegis", "Lay on Hands", "Crusader's Bolt",
    "Crusader Smite", "Warden's Ward", Toughness, Bolt, PowerStrike, Shield);
const WIZARD_TALENTS: [TalentDef; 8] = class_block!(24, Wizard, "Evocation", "Abjuration", "Arcana", Arcanist, Necromancer,
    "Arcane Power", "Arcane Strike", "Mage Armor", "Arcane Shielding", "Deep Reservoir", "Fire Bolt",
    "Arcanist's Blast", "Necromancer's Shroud", Focus, Bolt, Bolt, Shield);
const CLERIC_TALENTS: [TalentDef; 8] = class_block!(32, Cleric, "Faith", "Mercy", "Judgment", Bishop, Exorcist,
    "Zealous Might", "Mace of Faith", "Sacred Ward", "Sanctuary Guard", "Deep Faith", "Prayer of Healing",
    "Bishop's Bolt", "Exorcist's Shield", Focus, Heal, Bolt, Shield);
const RANGER_TALENTS: [TalentDef; 8] = class_block!(40, Ranger, "Marksmanship", "Survival", "Beasts", Hunter, Beastmaster,
    "Steady Aim", "Power Shot", "Wilderness Ward", "Camouflage", "Trail Hardened", "Field Medicine",
    "Hunter's Strike", "Beast Guard", Toughness, Heal, PowerStrike, Heal);
const BARD_TALENTS: [TalentDef; 8] = class_block!(48, Bard, "Song", "Grace", "Lore", Minstrel, Swordsinger,
    "Inspiring Might", "Dissonant Strike", "Graceful Ward", "Refrain Shield", "Arcane Lore", "Soothing Resonance",
    "Minstrel's Bolt", "Swordsinger's Guard", Focus, Bolt, Bolt, Shield);
const DRUID_TALENTS: [TalentDef; 8] = class_block!(56, Druid, "Wilds", "Roots", "Seasons", Shapeshifter, GroveWarden,
    "Primal Force", "Thorn Strike", "Bark Skin", "Root Guard", "Seasoned Vitality", "Nature's Mend",
    "Shapeshifter's Strike", "Grove Warden's Bolt", Toughness, Heal, PowerStrike, Bolt);

macro_rules! flatten_classes {
    ($($name:ident),*) => {
        [
            $( $name[0], $name[1], $name[2], $name[3], $name[4], $name[5], $name[6], $name[7] ),*
        ]
    };
}

pub(crate) static TALENTS: [TalentDef; TALENT_COUNT] = flatten_classes!(
    WARRIOR_TALENTS,
    ROGUE_TALENTS,
    PALADIN_TALENTS,
    WIZARD_TALENTS,
    CLERIC_TALENTS,
    RANGER_TALENTS,
    BARD_TALENTS,
    DRUID_TALENTS
);

pub(crate) fn talent_def(id: u8) -> Option<&'static TalentDef> {
    TALENTS.get(id as usize)
}

impl DungeonState {
    pub(crate) fn talent_rank(&self, id: u8) -> u8 {
        self.talent_ranks.get(id as usize).copied().unwrap_or(0)
    }

    pub(crate) fn talent_bonus(&self, passive: PassiveKind) -> i32 {
        let mut total = 0i32;
        for def in TALENTS.iter() {
            if def.class != self.class {
                continue;
            }
            if def.kind == TalentKind::Passive(passive) {
                total += self.talent_rank(def.id) as i32;
            }
        }
        total
    }

    pub(crate) fn talent_slots(&self) -> usize {
        (2 + self.level / 10).min(8) as usize
    }

    pub(crate) fn class_talents(&self) -> impl Iterator<Item = &'static TalentDef> + '_ {
        TALENTS.iter().filter(|def| def.class == self.class)
    }

    pub(crate) fn spend_talent(&mut self, id: u8) -> bool {
        let Some(def) = talent_def(id) else {
            self.set_message("No such talent.");
            return false;
        };
        if def.class != self.class {
            self.set_message("That talent belongs to another class.");
            return false;
        }
        if self.talent_points == 0 {
            self.set_message("You have no talent points.");
            return false;
        }
        if self.talent_rank(id) >= def.max_rank {
            self.set_message("That talent is already at maximum rank.");
            return false;
        }
        if let Some((prereq_id, needed)) = def.prereq {
            if self.talent_rank(prereq_id) < needed {
                self.set_message("You have not met that talent's prerequisite.");
                return false;
            }
        }
        if let Some(path) = def.required_path {
            if self.class_path != Some(path) {
                self.set_message("You have not chosen that path.");
                return false;
            }
        }
        self.talent_points -= 1;
        if let Some(slot) = self.talent_ranks.get_mut(id as usize) {
            *slot = slot.saturating_add(1);
        }
        let rank = self.talent_rank(id);
        self.set_message(&alloc::format!(
            "You learn {} (rank {}/{}).",
            def.name, rank, def.max_rank
        ));
        self.record_debug(alloc::format!(
            "Player learned talent {} (rank {}/{}).",
            def.name,
            rank,
            def.max_rank
        ));
        true
    }

    pub(crate) fn toggle_prepared_talent(&mut self, id: u8) -> bool {
        let Some(def) = talent_def(id) else {
            self.set_message("No such talent.");
            return false;
        };
        if def.class != self.class || !def.is_active() || self.talent_rank(id) == 0 {
            self.set_message("You have not learned that active talent.");
            return false;
        }
        if self.monster_in_sight() {
            self.set_message("You cannot change your loadout with enemies in sight.");
            return false;
        }
        if let Some(position) = self
            .prepared_actives
            .iter()
            .position(|&prepared| prepared == id)
        {
            self.prepared_actives.remove(position);
            self.set_message(&alloc::format!("You unprepared {}.", def.name));
            return true;
        }
        if self.prepared_actives.len() >= self.talent_slots() {
            self.set_message("All active talent slots are full.");
            return false;
        }
        self.prepared_actives.push(id);
        self.set_message(&alloc::format!("You prepared {}.", def.name));
        true
    }

    pub(crate) fn prepared_talent_key(index: usize) -> u8 {
        b'A' + index as u8
    }

    pub(crate) fn active_talent_for_key(&self, key: u8) -> Option<&'static TalentDef> {
        if !key.is_ascii_uppercase() {
            return None;
        }
        let index = (key - b'A') as usize;
        let id = *self.prepared_actives.get(index)?;
        let def = talent_def(id)?;
        if def.class == self.class
            && def.is_active()
            && self.talent_rank(id) > 0
        {
            Some(def)
        } else {
            None
        }
    }

    pub(crate) fn talent_cost_label(def: &TalentDef) -> alloc::string::String {
        match def.kind {
            TalentKind::Passive(_) => alloc::string::String::from("passive"),
            TalentKind::Active(kind) => match kind.cost() {
                TalentCost::Mana(mana) => alloc::format!("{} MP", mana),
                TalentCost::Cooldown(turns) => alloc::format!("cooldown {}t", turns),
            },
        }
    }

    fn talent_ready(&mut self, id: u8, def: &TalentDef) -> bool {
        if let TalentKind::Active(kind) = def.kind {
            match kind.cost() {
                TalentCost::Mana(mana) => {
                    if self.mana < mana as i32 {
                        self.set_message("Not enough mana.");
                        return false;
                    }
                }
                TalentCost::Cooldown(_) => {
                    let remaining = self.talent_cooldowns[id as usize];
                    if remaining > 0 {
                        self.set_message(&alloc::format!(
                            "That talent is not ready yet ({} turns).",
                            remaining
                        ));
                        return false;
                    }
                }
            }
        }
        true
    }

    fn pay_talent(&mut self, def: &TalentDef) {
        if let TalentKind::Active(kind) = def.kind {
            match kind.cost() {
                TalentCost::Mana(mana) => {
                    self.mana -= mana as i32;
                }
                TalentCost::Cooldown(turns) => {
                    let reduction = self.talent_bonus(PassiveKind::Swift).max(0) as u8;
                    let cooldown = turns.saturating_sub(reduction).max(1);
                    self.talent_cooldowns[def.id as usize] = cooldown;
                }
            }
        }
        self.record_recap(alloc::format!("Used {}.", def.name));
    }

    pub(crate) fn choose_talent_active(&mut self, def: &'static TalentDef) -> bool {
        let id = def.id;
        if !self.talent_ready(id, def) || self.talent_rank(id) == 0 {
            return false;
        }
        match def.kind {
            TalentKind::Active(kind) if kind.aims() => {
                let key = self
                    .prepared_actives
                    .iter()
                    .position(|&prepared| prepared == id)
                    .map(|index| Self::prepared_talent_key(index))
                    .unwrap_or(0);
                self.item_prompt = Some(ItemPrompt::SpellTarget(key));
                self.replace_message(&alloc::format!(
                    "{} which direction? [move key, Esc cancels]",
                    def.name
                ));
                false
            }
            TalentKind::Active(_) => self.cast_talent_active(def, 0, 0),
            TalentKind::Passive(_) => false,
        }
    }

    pub(crate) fn cast_talent_active(
        &mut self,
        def: &'static TalentDef,
        dx: i32,
        dy: i32,
    ) -> bool {
        let id = def.id;
        if self.talent_rank(id) == 0 || !self.talent_ready(id, def) {
            return false;
        }
        let rank = self.talent_rank(id) as i32;
        let kind = match def.kind {
            TalentKind::Active(kind) => kind,
            TalentKind::Passive(_) => return false,
        };
        match kind {
            ActiveKind::PowerStrike => {
                if dx == 0 && dy == 0 {
                    self.set_message("Choose a direction.");
                    return false;
                }
                let Some(index) = self.adjacent_enemy(dx, dy) else {
                    return false;
                };
                let weapon = self.wielded_weapon();
                let parts = self.weapon_damage_parts(weapon, false);
                let roll = parts.dice.roll(&mut self.rng);
                let raw = parts.total_for(roll) + rank * 3 + self.strength.max(0) / 4;
                let damage_type = weapon
                    .map(|gear| gear.damage_type())
                    .unwrap_or(DamageType::Bludgeoning);
                let name = self.monsters[index].name();
                let (mx, my) = (self.monsters[index].x, self.monsters[index].y);
                self.wake_monster(index);
                self.pay_talent(def);
                let (damage, multiplier, dead) =
                    self.apply_typed_spell_damage(index, damage_type, raw);
                let msg = if multiplier == 0 {
                    alloc::format!("Your {} cannot harm {}.", def.name, name)
                } else if dead {
                    alloc::format!(
                        "Your {} slays {} for {} {} damage.",
                        def.name,
                        name,
                        damage,
                        damage_type.label()
                    )
                } else {
                    alloc::format!(
                        "Your {} hits {} for {} {} damage.",
                        def.name,
                        name,
                        damage,
                        damage_type.label()
                    )
                };
                self.set_message(&msg);
                self.record_debug(msg);
                if dead {
                    let kind = self.monsters[index].kind;
                    self.handle_monster_death(mx, my, kind, name);
                }
                true
            }
            ActiveKind::Shield => {
                let turns = 4 + self.talent_rank(id);
                self.pay_talent(def);
                self.shield_turns = self.shield_turns.max(turns);
                let msg = alloc::format!(
                    "Your {} hardens your defenses (+4 AC for {} turns).",
                    def.name,
                    turns
                );
                self.set_message(&msg);
                self.record_debug(msg);
                true
            }
            ActiveKind::Heal => {
                if self.hit_points >= self.max_hp() {
                    self.set_message("You are already at full health.");
                    return false;
                }
                let primary = match self.class {
                    CharacterClass::Wizard => self.intelligence,
                    CharacterClass::Bard => self.charisma,
                    CharacterClass::Cleric | CharacterClass::Druid | CharacterClass::Paladin => {
                        self.wisdom
                    }
                    _ => self.constitution,
                };
                let amount = 8 + rank * 4 + primary.max(0) / 4;
                self.pay_talent(def);
                let restored = self.heal_player(amount);
                let msg = alloc::format!(
                    "Your {} restores {} hit points ({}/{}).",
                    def.name,
                    restored,
                    self.hit_points,
                    self.max_hp()
                );
                self.set_message(&msg);
                self.record_debug(msg);
                true
            }
            ActiveKind::Bolt => {
                if dx == 0 && dy == 0 {
                    self.set_message("Choose a direction.");
                    return false;
                }
                let Some(index) = self.find_target(dx, dy) else {
                    self.set_message("The talent finds no visible target in that direction.");
                    return false;
                };
                let primary = match self.class {
                    CharacterClass::Wizard => self.intelligence,
                    CharacterClass::Bard => self.charisma,
                    CharacterClass::Cleric | CharacterClass::Druid | CharacterClass::Paladin => {
                        self.wisdom
                    }
                    _ => self.dexterity,
                };
                let roll = Dice::new(1, 6).roll(&mut self.rng);
                let raw = roll + primary.max(0) / 3 + rank * 2;
                let name = self.monsters[index].name();
                let (mx, my) = (self.monsters[index].x, self.monsters[index].y);
                self.wake_monster(index);
                self.pay_talent(def);
                let (damage, multiplier, dead) =
                    self.apply_typed_spell_damage(index, DamageType::Fire, raw);
                let msg = if multiplier == 0 {
                    alloc::format!("Your {} cannot burn {}.", def.name, name)
                } else if dead {
                    alloc::format!("Your {} slays {} for {} damage.", def.name, name, damage)
                } else {
                    alloc::format!("Your {} hits {} for {} damage.", def.name, name, damage)
                };
                self.set_message(&msg);
                self.record_debug(msg);
                if dead {
                    let kind = self.monsters[index].kind;
                    self.handle_monster_death(mx, my, kind, name);
                }
                true
            }
        }
    }

    pub(crate) fn tick_talent_cooldowns(&mut self) {
        for cooldown in self.talent_cooldowns.iter_mut() {
            if *cooldown > 0 {
                *cooldown -= 1;
            }
        }
    }

    pub(super) fn open_talent_screen(&mut self) {
        self.talent_screen = true;
        self.talent_cursor = 0;
    }

    pub(super) fn handle_talent_key(&mut self, key: GameKey) {
        let defs: Vec<&'static TalentDef> = self.class_talents().collect();
        if defs.is_empty() {
            self.talent_screen = false;
            return;
        }
        match key {
            GameKey::Char(0x1b) | GameKey::Char(b'v') | GameKey::Char(b'V') => {
                self.talent_screen = false;
            }
            GameKey::Move { dx: 0, dy: -1 } | GameKey::Char(b'k') => {
                self.talent_cursor = self.talent_cursor.saturating_sub(1);
            }
            GameKey::Move { dx: 0, dy: 1 } | GameKey::Char(b'j') => {
                self.talent_cursor = (self.talent_cursor + 1).min(defs.len() - 1);
            }
            GameKey::Char(b'\n') | GameKey::Char(b'\r') | GameKey::Char(b'+') => {
                if let Some(def) = defs.get(self.talent_cursor) {
                    let _ = self.spend_talent(def.id);
                }
            }
            GameKey::Char(b'p') | GameKey::Char(b'P') => {
                if let Some(def) = defs.get(self.talent_cursor) {
                    let _ = self.toggle_prepared_talent(def.id);
                }
            }
            GameKey::Char(ch) if ch.is_ascii_lowercase() => {
                let index = (ch.to_ascii_lowercase() - b'a') as usize;
                if index < defs.len() {
                    self.talent_cursor = index;
                }
            }
            _ => {}
        }
    }

    pub(super) fn render_talents<C: Console + ?Sized>(&self, ctx: &mut BTerm<'_, C>) {
        ctx.cls();
        ctx.put_char(b'\n');
        ctx.set_sgr(96);
        write!(
            ctx,
            " TALENTS  Points: {}  Active slots: {}/{}\n\n",
            self.talent_points,
            self.prepared_actives.len(),
            self.talent_slots()
        );
        ctx.reset_style();
        let defs: Vec<&'static TalentDef> = self.class_talents().collect();
        for (index, def) in defs.iter().enumerate() {
            let selected = index == self.talent_cursor;
            let rank = self.talent_rank(def.id);
            let prepared = self.prepared_actives.contains(&def.id);
            let locked_path = def
                .required_path
                .map(|path| self.class_path != Some(path))
                .unwrap_or(false);
            let prereq_ok = def
                .prereq
                .map(|(id, need)| self.talent_rank(id) >= need)
                .unwrap_or(true);
            let status = if locked_path {
                "path locked"
            } else if !prereq_ok {
                "prereq locked"
            } else if prepared {
                "prepared"
            } else if def.is_active() && rank > 0 {
                "ready"
            } else {
                ""
            };
            ctx.set_sgr(if selected { 93 } else { 97 });
            write!(
                ctx,
                " {} {} [{}] {}/{} {}\n",
                if selected { '>' } else { ' ' },
                (b'a' + index as u8) as char,
                def.name,
                rank,
                def.max_rank,
                if status.is_empty() {
                    alloc::string::String::new()
                } else {
                    alloc::format!("({})", status)
                }
            );
            ctx.reset_style();
            ctx.set_sgr(90);
            write!(
                ctx,
                "    {} - {} - {}\n",
                def.branch,
                Self::talent_cost_label(def),
                def.description()
            );
            ctx.reset_style();
        }
        if let Some(def) = defs.get(self.talent_cursor) {
            ctx.put_char(b'\n');
            ctx.set_sgr(96);
            write!(ctx, " Selected: {} (rank {}/{})\n", def.name, self.talent_rank(def.id), def.max_rank);
            ctx.reset_style();
            for line in wrap_message_text(def.description(), 70) {
                write!(ctx, "  {}\n", line);
            }
            if let Some((prereq, need)) = def.prereq {
                if let Some(pre) = talent_def(prereq) {
                    write!(ctx, "  Requires {} rank {}.\n", pre.name, need);
                }
            }
            if let Some(path) = def.required_path {
                write!(ctx, "  Requires path: {}.\n", path.label());
            }
        }
        ctx.put_char(b'\n');
        ctx.set_sgr(90);
        ctx.print(" a-h select  j/k move  Enter/+ spend  p prepare  Esc/v close\n");
        ctx.reset_style();
    }
}
