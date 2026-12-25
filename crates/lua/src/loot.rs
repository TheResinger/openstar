//! The loot manager (`world + 0x7d90`, `spec/protocol/_LOOT-ROLLS.md`) as far as `GameLib.GetLootRolls`
//! (`FUN_1406ff290`) and `GameLib.GetMasterLoot` (`FUN_1406ff970`) need it: the drops map (`+0x20`), the roll set
//! (`+0x40`) and the master-loot map (`+0x60`).
//!
//! 0x07F2 LootList (`FUN_1405fe2f0`) upserts each drop with a non-zero `loot_id`: the entry keeps the owner, the
//! drop's type and static id, whether the receiver is its master looter (`entry + 0x50`, the wire's
//! `unknown_18`) and its roll deadline (`entry + 0x54` = receive time + `time_left_ms`); a type-0 drop resolves
//! its `Item2` row (`entry + 0x10`). The drop's `needs_roll` bit (`LootItem + 0x14`, the wire's `unknown_14`) adds
//! it to the roll set, or removes it; a non-empty `eligible` list puts it in the master-loot map with that list of
//! looters (replacing any earlier one), an empty one removes it. When the message changed the roll set it fires
//! `LootRollUpdate`, when it changed the master-loot map `MasterLootUpdate` (both with no arguments).
//!
//! The roll set and the master-loot map lose a drop on 0x08A3 LootRollResult, and on 0x08A2 LootRollChoiceNotice
//! when the roller is the local player (`FUN_1403db510`: the player unit's `+0x1a0` / `+0x1a8`, then
//! `FUN_1405ff370`, which fires the same events for the map it changed). 0x08A1 LootOwnerCleared removes an
//! owner's drops from all three; 0x08A5 UnitDestroyedByEvent removes the drop from the drops map.
//!
//! **PROVISIONAL**: the client throttles both events (a timer in `world + 0x7340`, `FUN_140195960`), so a burst of
//! changes raises one; here each message that changes a map raises them at once.
//!
//! `RollOnLoot(nLootId, bNeed)` (`FUN_1406ff680`) and `PassOnLoot(nLootId)` (`FUN_1406ff820`) send 0x015D
//! LootRollChoice for a drop in the roll set that the drops map still has: the drop's owner, the id and the choice
//! (0 need for a truthy `bNeed`, 1 greed otherwise, 2 pass). The set is left as it is; the server's 0x08A2 /
//! 0x08A3 take the drop out.
//!
//! `AssignMasterLoot(nLootId, unitLooter)` (`FUN_140700b30`) sends 0x00B5 LootMasterAssign for a drop the drops
//! map has, to a unit the client knows: the drop's owner, the id and the unit's character (`unit + 0x1a0` /
//! `+0x1a8`). `IsNeedRollAllowed(nLootId)` (`FUN_1406ff510`) checks a drop in the roll set whose `Item2` row the
//! client has with `FUN_14070cce0` ([`crate::item::can_need`]).
//!
//! **Loot units.** 0x07F2 makes a unit of kind 18 for each drop, with the drop's id (`FUN_14047f770`), when the client
//! has the owner's unit; a list with `local_ids` gives its drops ids of the client's own (`FUN_14047f0c0`). They leave
//! the owner in a fountain ([`openstar_rules::loot::fountain`]) once it bursts: a dead creature at its death's event
//! ([`Units::burst_loot`]), a harvested node and a `local_ids` list at once. 0x08A5 takes a drop away, after
//! `LootTakenBy({ nLootId, itemLoot, unitLooter })` (`FUN_140427d40`); one with `explicit_only` goes by
//! itself once it has landed (`FUN_14045ef50`), and the owner's end takes all of its drops (`FUN_1404550d0`).
//!
//! The server may make the unit of a drop itself, with 0x0262: then the client makes none, and the unit flies from where
//! it is put (`FUN_14045f080`).
//!
//! The Interact key asks for one with 0x014F ([`crate::interaction`]), as the bind-on-pickup prompt
//! does once confirmed: 0x011C fires `LootBindcheck({ nLootId, itemDrop })` (`FUN_140430e00`) and the LootConfirm
//! addon's button (`crate::confirm`, type 6) sends it with `confirmed`. Walking over money, or over a `LootSpell` drop
//! that allows it, asks for it too ([`Units::update_walk_over`]).
//!
//! **Vacuum.** `GameLib.CanVacuum` is whether a loot unit may be vacuumed (`world + 0x66e0`, [`Units::can_vacuum`]); a
//! change fires `CanVacuumChange(bCanVacuum)`. Input action 34 (`FUN_140398400`) then fires `Vacuum` and sends 0x01AD.
//!
//! **The rolls' events**, for a roller whose name the client has: 0x08A2 fires `LootRollPassed({ nLootId, strPlayer,
//! itemLoot })` or `LootRollSelected` (with `bNeed`), 0x08A3 `LootRoll` (with `bNeed` and `nRoll`) for each roll and
//! then `LootRollAllPassed({ nLootId, itemLoot })`, `LootAssigned` or `LootRollWon` (with `bNeed`).
//!
//! **The loot channel**, `ChannelUpdate_Loot(eType, tData)` (`FUN_140427fa0`): `{ monNew, monSignatureBonus,
//! monEssenceBonus }` for 0x00DD, `{ itemNew, nCount }` for what the player gained from loot ([`LOOT_REASONS`]) or in the
//! satchel (0x0199), with `unitLooter` for another's (0x08A6), and `{ itemDestroyed }` from the combat log's kind 30.
//!
//! **PROVISIONAL:**
//! - A host that draws nothing has every drop leave its owner at once, and a drop lies where its owner was unless the
//!   host says otherwise ([`Units::set_unit_positions`]).
//! - A drop is vacuumable with `can_loot`, without `explicit_only` or a `LootSpell` that forbids it, and within
//!   `GameFormula` 0x146 `datafloat0` (30 m) of the player, money at any distance (`FUN_1403a64f0` -> `FUN_14039d230`).
//!   The raid rule of `FUN_1405fdfd0` (`GameFormula` 0x453, gated by `world + 0x7258`) is not made, nor the vacuum's
//!   sound (0x6e).
//! - The player's hit radius is taken to be its race's ([`PLAYER_RADIUS`]), a drop's 1 m, as nearly all are.
//! - Names come from the player units in sight and from 0x0598 / 0x0599. The rolls ask for none: their lookup passes no
//!   callback (`0x1403db551`, `0x1403db66f`), and `FUN_1403f82f0` sends 0x0597 only with one.
//! - 0x08A6 is not told for a looter the client has no unit of; `monEssenceBonus` is always 0, as 0x00DD carries none.
//! - The drops' item instance data is not kept: `itemDrop` and `itemLoot` are the `Item2` row (with the
//!   drop's count in the events).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use mlua::{Lua, Table};
use openstar_rules::loot::{flight_ms, fountain, LootItemKind, LootTables, SPELL_NO_INTERACT, SPELL_NO_VACUUM, SPELL_NO_WALK_OVER};
use openstar_wire::{AnyMessage, CharacterIdentity, LootList, LootRollResult, LootVacuumRequest};

use crate::activation::KIND_PINATA_LOOT;
use crate::item::{ItemData, LuaItem};
use crate::money::Money;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, LuaUnit, UnitState, Units};

/// Input action 34, `VacuumLoot`.
pub const ACTION_VACUUM_LOOT: u32 = 34;
/// `GameLib.CodeEnumGameCommandType.Vacuum`.
pub(crate) const GAME_COMMAND_VACUUM: u32 = 9;
/// The vacuum's range (`GameFormula.tbl` row and `datafloat0`'s value).
const VACUUM_RANGE: (u32, f32) = (0x146, 30.0);
/// How many of the player's hit radii away it picks a drop up (`GameFormula.tbl` row and `datafloat0`'s value).
const WALK_OVER_REACH: (u32, f32) = (0x1ac, 2.0);
/// `Race.hitRadius`, the same for every race, and a loot unit's.
const PLAYER_RADIUS: f32 = 1.2;
const DROP_RADIUS: f32 = 1.0;
/// How long the player waits before asking again for a drop it still stands on, ms. **PROVISIONAL**: the client asks
/// again every frame.
const WALK_OVER_AGAIN_MS: u32 = 250;
/// What the ids the client gives the drops of a `local_ids` list start with (`FUN_14047f0c0`).
const LOCAL_ID: u32 = 0xc000_0000;
/// A harvested node (`unit_kind`).
const KIND_HARVEST: u32 = 5;
/// The unit kind of a taxi.
const KIND_TAXI: u32 = 9;
/// Text 0x20d3f "Cash", the name of a drop of money.
pub const CASH_TEXT: u32 = 0x20d3f;
/// `GameLib.ChannelUpdateLootType` and `GameLib.ChannelUpdateCraftingType.Item`.
const CHANNEL_ITEM: i64 = 1;
const CHANNEL_CURRENCY: i64 = 2;
const CHANNEL_ITEM_DESTROY: i64 = 3;
/// `Item.CodeEnumItemUpdateReason`s whose items the loot channel tells of, and `Crafting`'s, which the crafting one does
/// (`FUN_1403b8060`, `spec/protocol/0x0111-ItemAdd.md`).
const LOOT_REASONS: [u8; 13] = [4, 5, 10, 11, 15, 19, 25, 36, 38, 39, 40, 43, 44];
const CRAFTING_REASON: u8 = 17;
/// `winner_roll` of a master looter's assignment, and what a need roll is above.
const ASSIGNED: u32 = u32::MAX;
const NEED_ROLL: u32 = 100;

/// `Item.CodeEnumLootItemType.StaticItem`: the drop is an `Item2` row.
const STATIC_ITEM: u32 = 0;
/// `Item.CodeEnumLootItemType.Cash`: an amount of money.
const CASH: u32 = 2;
/// `Item.CodeEnumLootItemType.VirtualItem`: a `VirtualItem` row.
const VIRTUAL_ITEM: u32 = 6;

/// One drop (the manager entry `FUN_1405fe2f0` builds).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LootDrop {
    /// `entry + 0x04`.
    pub owner: u32,
    /// `entry + 0x08`, `Item.CodeEnumLootItemType`.
    pub kind: u32,
    /// `entry + 0x0c`.
    pub static_id: u32,
    /// `entry + 0x54`: the client clock (ms) the roll window ends at.
    pub deadline: u32,
    /// `entry + 0x50`: `GetMasterLoot`'s `bIsMaster`.
    pub is_master: bool,
    /// `entry + 0x44`: the stack size, or an amount of money.
    pub count: u32,
    /// `entry + 0x4c`: `bCanLoot`.
    pub can_loot: bool,
    /// `entry + 0x48`: the vacuum leaves it.
    pub explicit_only: bool,
    /// Where its owner was, if that was known.
    pub at: Option<[f32; 3]>,
    /// `entry + 0x24`: packed item data, whose third byte is the quality to show.
    pub data: u32,
    /// `owner + 0x36a8` (0x07F2 `unknown_4`): the unit whose size the drops clear in place of the owner's, 0 for none.
    pub clears: u32,
    /// Its flight, once it has a unit.
    pub fall: Option<LootFall>,
}

/// How a drop flies from its owner; where it lands is the host's to say, which has the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LootFall {
    /// The way it goes, radians; `None` for a unit the server made (0x0262), which goes the way it faces from where it
    /// is, with no owner to clear.
    pub angle: Option<f32>,
    pub duration_ms: u32,
    /// How far it goes between the nearest and the farthest it may (0 to 1).
    pub reach: f32,
}

/// A drop `GetMasterLoot` lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MasterLootRow {
    pub loot_id: u32,
    /// `Item2` id.
    pub item: u32,
    pub is_master: bool,
    /// The looters' units.
    pub looters: Vec<u32>,
    /// The names of the looters with no unit, those the client knows.
    pub out_of_range: Vec<String>,
}

/// A character identity (`realm`, `character id`).
pub type Looter = (u16, u64);

/// The drops, the roll set and the master-loot map.
#[derive(Debug, Default)]
pub struct LootManager {
    pub drops: BTreeMap<u32, LootDrop>,
    pub rolls: BTreeSet<u32>,
    /// `+0x60`: the looters each drop may be assigned to.
    pub master: BTreeMap<u32, Vec<Looter>>,
    /// `world + 0x67e8`: the characters' names the server looked up.
    names: HashMap<Looter, String>,
    /// `owner + 0x3628`: the drops waiting for their owner to burst.
    waiting: BTreeMap<u32, Vec<u32>>,
    /// The owners that have (`+0x364c`).
    burst: BTreeSet<u32>,
    /// `owner + 0x3638`: the drops on their way out: when, the drop and its angle.
    leaving: Vec<(u32, u32, f32)>,
    /// The drops that go by themselves, and when.
    given: BTreeMap<u32, u32>,
    /// The ids given to `local_ids` drops (`DAT_140c6588c`).
    local_ids: u32,
    random: u32,
    /// The drop last asked for by walking over it, and when.
    walked: Option<(u32, u32)>,
    /// The drops taken since [`Units::take_taken_loot`] last asked, and the units that took them.
    taken: Vec<(u32, u32)>,
}

impl LootManager {
    /// Forgets the drops (a world change), not the names.
    pub(crate) fn clear(&mut self) {
        self.drops.clear();
        self.rolls.clear();
        self.master.clear();
        self.waiting.clear();
        self.burst.clear();
        self.leaving.clear();
        self.given.clear();
        self.walked = None;
    }

    /// A number from 0 up to 1. **PROVISIONAL**: not the client's generator.
    fn random(&mut self) -> f32 {
        self.random = self.random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.random >> 8) as f32 / (1 << 24) as f32
    }

    /// Sends the drop `id` flying at `now`; false for one not known.
    fn fly(&mut self, id: u32, angle: Option<f32>, now: u32) -> bool {
        let (duration, reach) = (self.random(), self.random());
        let Some(d) = self.drops.get_mut(&id) else { return false };
        let fall = LootFall { angle, duration_ms: flight_ms(d.explicit_only, duration), reach };
        d.fall = Some(fall);
        if d.explicit_only {
            self.given.insert(id, now.wrapping_add(fall.duration_ms));
        }
        true
    }

    fn clear_owner(&mut self, owner: u32) {
        let gone: Vec<u32> = self.drops.iter().filter(|(_, d)| d.owner == owner).map(|(&id, _)| id).collect();
        for id in gone {
            self.drops.remove(&id);
            self.rolls.remove(&id);
            self.master.remove(&id);
        }
    }
}

impl Units {
    /// 0x07F2 (`FUN_1403daf90`).
    fn loot_list(&self, m: &LootList) {
        if !m.local_ids {
            self.keep_drops(m);
        }
        let Some((harvest, dead)) = self.get(m.owner_unit_id).map(|u| (u.kind == KIND_HARVEST, u.dead)) else { return };
        let ids: Vec<u32> = if m.local_ids {
            // `FUN_14047f0c0` lists each again under an id of the client's own.
            let mut own = m.clone();
            {
                let mut loot = self.loot.borrow_mut();
                for item in &mut own.items {
                    loot.local_ids += 1;
                    item.loot_id = LOCAL_ID | loot.local_ids;
                }
            }
            self.keep_drops(&own);
            own.items.iter().map(|i| i.loot_id).collect()
        } else {
            m.items.iter().map(|i| i.loot_id).filter(|&id| id != 0 && self.get(id).is_none()).collect()
        };
        let harvested = harvest && !dead;
        let burst = {
            let mut loot = self.loot.borrow_mut();
            let on_its_way: Vec<u32> = loot.leaving.iter().map(|l| l.1).collect();
            let waiting = loot.waiting.entry(m.owner_unit_id).or_default();
            for id in ids {
                if !waiting.contains(&id) && !on_its_way.contains(&id) {
                    waiting.push(id);
                }
            }
            loot.burst.contains(&m.owner_unit_id)
        };
        if m.local_ids || harvested || burst || !self.loot_waits.get() {
            self.launch(m.owner_unit_id, harvest);
        }
        self.activations_changed();
    }

    /// The drops of a list into the maps (`FUN_1405fe2f0`).
    fn keep_drops(&self, m: &LootList) {
        let now = self.clock();
        let (mut rolls_changed, mut master_changed) = (false, false);
        let at = self.unit_position(m.owner_unit_id);
        {
            let mut loot = self.loot.borrow_mut();
            for item in m.items.iter().filter(|i| i.loot_id != 0) {
                let fall = loot.drops.get(&item.loot_id).and_then(|d| d.fall);
                loot.drops.insert(
                    item.loot_id,
                    LootDrop {
                        owner: m.owner_unit_id,
                        kind: item.r#type,
                        static_id: item.static_id,
                        deadline: now.wrapping_add(item.time_left_ms),
                        is_master: item.unknown_18,
                        count: item.count,
                        can_loot: item.can_loot,
                        explicit_only: item.explicit_only,
                        at,
                        data: item.unknown_34,
                        clears: m.unknown_4,
                        fall,
                    },
                );
                if item.unknown_14 {
                    loot.rolls.insert(item.loot_id);
                    rolls_changed = true;
                } else {
                    rolls_changed |= loot.rolls.remove(&item.loot_id);
                }
                if item.eligible.is_empty() {
                    master_changed |= loot.master.remove(&item.loot_id).is_some();
                } else {
                    let looters = item.eligible.iter().map(|e| (e.realm_id, e.character_id)).collect();
                    loot.master.insert(item.loot_id, looters);
                    master_changed = true;
                }
            }
        }
        self.loot_updates(rolls_changed, master_changed);
        for item in &m.items {
            self.server_loot_unit(item.loot_id);
        }
    }

    /// Has the drops wait for their owners to burst ([`Units::burst_loot`]), for a host that plays the owners' deaths.
    pub fn wait_for_bursts(&self) {
        self.loot_waits.set(true);
    }

    /// The owners whose drops wait for them to burst.
    pub fn loot_waiting(&self) -> Vec<u32> {
        self.loot.borrow().waiting.iter().filter(|(_, ids)| !ids.is_empty()).map(|(&owner, _)| owner).collect()
    }

    /// `owner` bursts (its model's event 0x5b, `FUN_140472590`, or a death without one, `FUN_14046cdc0`): its drops
    /// leave it, now and from now on.
    pub fn burst_loot(&self, owner: u32) {
        self.loot.borrow_mut().burst.insert(owner);
        self.launch(owner, false);
    }

    /// `FUN_14047f210`.
    fn launch(&self, owner: u32, harvest: bool) {
        let now = self.clock();
        {
            let mut loot = self.loot.borrow_mut();
            let ids = loot.waiting.remove(&owner).unwrap_or_default();
            let launches = fountain(ids.len(), harvest, || loot.random());
            loot.leaving.extend(ids.iter().zip(launches).map(|(&id, l)| (now.wrapping_add(l.delay_ms), id, l.angle)));
        }
        self.update_loot_units();
    }

    /// The frame's look at the drops: the units of those whose time has come (`FUN_14047f770`), and the end of those that
    /// go by themselves (`FUN_14045ef50`).
    pub(crate) fn update_loot_units(&self) {
        let now = self.clock();
        let due = |at: u32| now.wrapping_sub(at) as i32 >= 0;
        let (out, gone) = {
            let mut loot = self.loot.borrow_mut();
            let (out, leaving): (Vec<_>, Vec<_>) = loot.leaving.drain(..).partition(|l| due(l.0));
            loot.leaving = leaving;
            let gone: Vec<u32> = loot.given.iter().filter(|(_, &at)| due(at)).map(|(&id, _)| id).collect();
            loot.given.retain(|_, at| !due(*at));
            (out, gone)
        };
        for (_, id, angle) in out {
            let made = self.get(id).is_none() && {
                let mut guard = self.loot.borrow_mut();
                let loot = &mut *guard;
                loot.fly(id, Some(angle), now)
            };
            if made {
                self.insert(id, UnitState { kind: KIND_PINATA_LOOT, ..UnitState::default() });
                self.unit_created(id);
            }
        }
        for id in gone {
            {
                let mut loot = self.loot.borrow_mut();
                loot.drops.remove(&id);
                loot.taken.extend(self.player().map(|p| (id, p)));
            }
            self.unit_destroyed(id);
            self.remove(id);
        }
    }

    /// The loot unit `id` made by the server flies once its drop is known (`FUN_14045f080`).
    pub(crate) fn server_loot_unit(&self, id: u32) {
        let mut loot = self.loot.borrow_mut();
        if self.is_loot_unit(id) && loot.drops.get(&id).is_some_and(|d| d.fall.is_none()) {
            loot.fly(id, None, self.clock());
        }
    }

    /// The end of `owner` (`FUN_1404550d0`): its drops' units go with it.
    pub(crate) fn loot_owner_gone(&self, owner: u32) {
        let units: Vec<u32> = {
            let mut loot = self.loot.borrow_mut();
            loot.burst.remove(&owner);
            loot.waiting.remove(&owner);
            let of_owner: Vec<u32> = loot.drops.iter().filter(|(_, d)| d.owner == owner).map(|(&id, _)| id).collect();
            loot.leaving.retain(|l| !of_owner.contains(&l.1));
            of_owner
        };
        for id in units.into_iter().filter(|&id| self.is_loot_unit(id)) {
            self.loot.borrow_mut().given.remove(&id);
            self.remove(id);
        }
    }

    /// The known drops by id, with whether each is being rolled for.
    pub fn loot_drops(&self) -> Vec<(u32, LootDrop, bool)> {
        let loot = self.loot.borrow();
        loot.drops.iter().map(|(&id, &d)| (id, d, loot.rolls.contains(&id))).collect()
    }

    /// The drops that have units.
    pub fn loot_units(&self) -> Vec<(u32, LootDrop)> {
        let loot = self.loot.borrow();
        loot.drops.iter().filter(|(&id, _)| self.is_loot_unit(id)).map(|(&id, &d)| (id, d)).collect()
    }

    /// The drops taken since the last call, each with the unit it flies to (`FUN_1403dab40`).
    pub fn take_taken_loot(&self) -> Vec<(u32, u32)> {
        std::mem::take(&mut self.loot.borrow_mut().taken)
    }

    /// The tables the drops' looks come from.
    pub fn loot_tables(&self) -> std::cell::Ref<'_, LootTables> {
        self.loot_tables.borrow()
    }

    /// The same store with these tables.
    pub fn with_loot_tables(self, tables: LootTables) -> Units {
        self.loot_tables.replace(tables);
        self
    }

    /// Takes what the drops' looks need of the `Item2` rows from `data`.
    pub fn set_loot_items(&self, data: &ItemData) {
        let kind = |d: &crate::item::ItemDef| LootItemKind {
            item_type: d.item_type,
            category: d.category,
            family: d.family,
            quality: d.quality,
        };
        self.loot_tables.borrow_mut().items = data.items.iter().map(|(&id, d)| (id, kind(d))).collect();
    }

    /// The name of the loot unit `unit` (`FUN_140456960`, kind 18): what it holds. **PROVISIONAL**: `None` for account
    /// items, account currencies and what has no name, which the client names after their creature or currency.
    pub(crate) fn loot_name(&self, lua: &Lua, unit: u32) -> Option<String> {
        let drop = self.loot.borrow().drops.get(&unit).copied().filter(|_| self.is_loot_unit(unit))?;
        let data = crate::item::data(lua);
        let name = match drop.kind {
            STATIC_ITEM => data.text(data.items.get(&drop.static_id)?.name_text).to_owned(),
            VIRTUAL_ITEM => data.text(data.virtual_items.get(&drop.static_id)?.name_text).to_owned(),
            CASH => self.ui_texts.get(&CASH_TEXT)?.clone(),
            _ => return None,
        };
        Some(name).filter(|n| !n.is_empty())
    }

    /// Where the loot units lie.
    pub(crate) fn loot_positions(&self) -> Vec<(u32, [f32; 3])> {
        let loot = self.loot.borrow();
        loot.drops.iter().filter_map(|(&id, d)| Some((id, d.at?))).filter(|&(id, _)| self.is_loot_unit(id)).collect()
    }

    /// Where the loot unit `unit` lies.
    pub(crate) fn loot_position(&self, unit: u32) -> Option<[f32; 3]> {
        self.loot.borrow().drops.get(&unit).filter(|_| self.is_loot_unit(unit))?.at
    }

    pub(crate) fn is_loot_unit(&self, id: u32) -> bool {
        self.get(id).is_some_and(|u| u.kind == KIND_PINATA_LOOT)
    }

    /// Whether there is loot to vacuum (`world + 0x66e0`).
    pub fn can_vacuum(&self) -> bool {
        self.can_vacuum.get()
    }

    /// Whether the `LootSpell` row of `d` has `flag`; not for a drop with no such row.
    fn spell_forbids(&self, d: &LootDrop, flag: u32) -> bool {
        self.loot_tables.borrow().spell_flags(d.kind, d.static_id).is_some_and(|flags| flags & flag != 0)
    }

    /// The frame's look for loot to vacuum (`FUN_1403e85d0`).
    pub(crate) fn update_vacuum(&self) {
        // `FUN_1403ad690` measures between the two units' edges.
        let range = self.formulas().float(VACUUM_RANGE.0, 0, VACUUM_RANGE.1) + PLAYER_RADIUS + DROP_RADIUS;
        let near = |id| self.distance_to(id).is_some_and(|d| d <= range);
        let alive = self.player().and_then(|p| self.get(p).map(|u| !u.dead)).unwrap_or(false);
        let now = alive
            && self.loot.borrow().drops.iter().any(|(&id, d)| {
                d.can_loot
                    && !d.explicit_only
                    && !self.spell_forbids(d, SPELL_NO_VACUUM)
                    && self.is_loot_unit(id)
                    && (d.kind == CASH || near(id))
            });
        if self.can_vacuum.replace(now) != now {
            self.fire("CanVacuumChange", vec![EventArg::Bool(now)]);
        }
    }

    /// The frame's look for a drop under the player's feet (`FUN_140459330`): 0x014F for each loot unit of money, or of a
    /// `LootSpell` that allows it, that has something in it, is not being rolled for (`FUN_1403a6440`) and is within
    /// `GameFormula` 0x1ac times the player's hit radius of it, middle to middle (`FUN_1403a2250`). Whether the drop is
    /// the player's to take is not asked. Items are not picked up so.
    ///
    /// `FUN_1403a6440` also wants the two within 5 m edge to edge, which they are when this near.
    pub(crate) fn update_walk_over(&self) {
        if !self.may_loot() {
            return;
        }
        let reach = self.formulas().float(WALK_OVER_REACH.0, 0, WALK_OVER_REACH.1) * PLAYER_RADIUS;
        let now = self.clock();
        for (id, d) in self.loot_units() {
            let spell = self.loot_tables.borrow().spell_flags(d.kind, d.static_id);
            let walked_over = d.kind == CASH || spell.is_some_and(|flags| flags & SPELL_NO_WALK_OVER == 0);
            let near = || self.distance_to(id).is_some_and(|d| d <= reach);
            if d.count == 0 || !walked_over || self.loot_is_rolled(id) || !near() {
                continue;
            }
            let walked = self.loot.borrow().walked;
            if walked.is_some_and(|(last, at)| last == id && now.wrapping_sub(at) < WALK_OVER_AGAIN_MS) {
                continue;
            }
            self.loot.borrow_mut().walked = Some((id, now));
            self.request_loot(id, false);
        }
    }

    /// Whether the player may ask for loot (`FUN_1403ad600`): alive, on no taxi and under no crowd control that keeps it
    /// from it.
    fn may_loot(&self) -> bool {
        let Some(player) = self.player() else { return false };
        let Some((dead, ride)) = self.get(player).map(|u| (u.dead, u.riding.0)) else { return false };
        !dead
            && !self.has_cc_flag(player, openstar_rules::cc_state::CC_NO_DEALING)
            && self.get(ride).is_none_or(|u| u.kind != KIND_TAXI)
    }

    /// `FUN_140398400`: `Vacuum` and 0x01AD, for a living player with loot to vacuum. Returns whether it was sent.
    pub fn vacuum_loot(&self) -> bool {
        let alive = self.player().and_then(|p| self.get(p).map(|u| !u.dead)).unwrap_or(false);
        if !alive || !self.can_vacuum() {
            return false;
        }
        self.fire("Vacuum", Vec::new());
        self.push_request(ClientRequest::LootVacuum(LootVacuumRequest {}));
        true
    }

    /// The name of a character, if the client has it (`FUN_1403f82f0` with no callback, so it asks for none).
    fn character_name(&self, who: &CharacterIdentity) -> Option<String> {
        let who = (who.realm_id, who.character_id);
        let seen = self.unit_of_character(who).and_then(|id| self.get(id).map(|u| u.name.clone()));
        seen.filter(|n| !n.is_empty()).or_else(|| self.loot.borrow().names.get(&who).cloned())
    }

    /// The name a lookup answered with (`FUN_1403f8590`): kept unless one is.
    fn learn_name(&self, result: u8, who: Looter, name: &[u16]) {
        if result == 0 && who.0 != 0 && who.1 != 0 {
            self.loot.borrow_mut().names.entry(who).or_insert_with(|| String::from_utf16_lossy(name));
        }
    }

    /// The item of a drop, nil for one that is not known or no item.
    fn drop_item(&self, loot_id: u32) -> EventArg {
        let loot = self.loot.borrow();
        let item = loot.drops.get(&loot_id).filter(|d| d.kind == STATIC_ITEM);
        item.map_or(EventArg::Nil, |d| EventArg::ItemStack(d.static_id, d.count))
    }

    /// One of the rolls' events, `{ nLootId, strPlayer, itemLoot }` and `more`; none for a character without a name.
    fn roll_event(
        &self,
        name: &'static str,
        loot_id: u32,
        who: &CharacterIdentity,
        more: Vec<(&'static str, EventArg)>,
    ) {
        let Some(player) = self.character_name(who) else {
            log::debug!(target: "loot", "{name} of drop {loot_id}: the character's name is not known");
            return;
        };
        let mut t = vec![
            ("nLootId", EventArg::Int(loot_id.into())),
            ("strPlayer", EventArg::Str(player)),
            ("itemLoot", self.drop_item(loot_id)),
        ];
        t.extend(more);
        self.fire(name, vec![EventArg::Table(t)]);
    }

    /// 0x08A3 (`FUN_1403db610`).
    fn roll_result(&self, m: &LootRollResult) {
        let need = |roll| ("bNeed", EventArg::Bool(roll > NEED_ROLL));
        for r in &m.rolls {
            let shown = if r.roll > NEED_ROLL { r.roll - NEED_ROLL } else { r.roll };
            let more = vec![need(r.roll), ("nRoll", EventArg::Int(shown.into()))];
            self.roll_event("LootRoll", m.loot_id, &r.roller, more);
        }
        if m.winner == CharacterIdentity::default() {
            let t = vec![("nLootId", EventArg::Int(m.loot_id.into())), ("itemLoot", self.drop_item(m.loot_id))];
            self.fire("LootRollAllPassed", vec![EventArg::Table(t)]);
        } else if m.winner_roll == ASSIGNED {
            self.roll_event("LootAssigned", m.loot_id, &m.winner, Vec::new());
        } else {
            self.roll_event("LootRollWon", m.loot_id, &m.winner, vec![need(m.winner_roll)]);
        }
        self.settle(m.loot_id);
    }

    fn loot_channel(&self, kind: i64, t: Vec<(&'static str, EventArg)>) {
        self.fire("ChannelUpdate_Loot", vec![EventArg::Int(kind), EventArg::Table(t)]);
    }

    /// What the channels tell of an item the player gained (`FUN_1403b8060`).
    pub(crate) fn tell_item_gained(&self, item: EventArg, count: u32, reason: u8) {
        if LOOT_REASONS.contains(&reason) {
            self.loot_channel(CHANNEL_ITEM, vec![("itemNew", item), ("nCount", EventArg::Int(count.into()))]);
        } else if reason == CRAFTING_REASON {
            let t = vec![("itemNew", item), ("nCount", EventArg::Int(count.into()))];
            self.fire("ChannelUpdate_Crafting", vec![EventArg::Int(CHANNEL_ITEM), EventArg::Table(t)]);
        }
    }

    /// `count` more of a crafting material in the satchel (`FUN_1403c0d70`).
    pub(crate) fn tell_material_gained(&self, item: u32, count: u32) {
        let t = vec![("itemNew", EventArg::Item(item)), ("nCount", EventArg::Int(count.into()))];
        self.loot_channel(CHANNEL_ITEM, t);
    }

    /// The combat log's kind 30 (`FUN_140610a50`).
    pub(crate) fn tell_item_destroyed(&self, item: u32) {
        self.loot_channel(CHANNEL_ITEM_DESTROY, vec![("itemDestroyed", EventArg::Item(item))]);
    }

    /// The events a change to the roll set or the master-loot map raises.
    fn loot_updates(&self, rolls: bool, master: bool) {
        if rolls {
            self.fire("LootRollUpdate", Vec::new());
        }
        if master {
            self.fire("MasterLootUpdate", Vec::new());
        }
    }

    /// `FUN_1405ff370`: takes `loot_id` out of the master-loot map and the roll set.
    fn settle(&self, loot_id: u32) {
        let (master, rolls) = {
            let mut loot = self.loot.borrow_mut();
            (loot.master.remove(&loot_id).is_some(), loot.rolls.remove(&loot_id))
        };
        self.loot_updates(rolls, master);
    }

    /// Whether the Interact key takes the loot unit `unit` (row 64 of [`crate::activation`], `FUN_140479560`): a drop with
    /// something in it, no money (which the vacuum and the player's feet take), not `explicit_only`, nor a `LootSpell`
    /// that forbids it. One that is not the player's to take, or is being rolled for, still has the row.
    pub(crate) fn loot_takeable(&self, unit: u32) -> bool {
        let drop = self.loot.borrow().drops.get(&unit).copied();
        drop.is_some_and(|d| {
            d.count != 0 && d.kind != CASH && !d.explicit_only && !self.spell_forbids(&d, SPELL_NO_INTERACT)
        })
    }

    /// The unit that dropped `unit` (`FUN_14039cff0`), if it is a known drop.
    pub(crate) fn loot_owner(&self, unit: u32) -> Option<u32> {
        self.loot.borrow().drops.get(&unit).map(|d| d.owner)
    }

    /// Whether the drop `unit` is being rolled for or waits for its master looter (`FUN_140396750`).
    pub(crate) fn loot_is_rolled(&self, unit: u32) -> bool {
        let loot = self.loot.borrow();
        loot.rolls.contains(&unit) || loot.master.contains_key(&unit)
    }

    /// The local player's character identity (`unit + 0x1a0`, `+0x1a8`).
    pub(crate) fn player_character(&self) -> Option<(u16, u64)> {
        self.get(self.player()?)?.character
    }

    /// Applies `msg` if it is one of the loot messages above; returns whether it was.
    pub(crate) fn apply_loot(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::LootList(m) => self.loot_list(m),
            AnyMessage::LootRollChoiceNotice(m) => {
                if m.loot_id != 0 && m.choice == u32::from(CHOICE_PASS) {
                    self.roll_event("LootRollPassed", m.loot_id, &m.roller, Vec::new());
                } else if m.loot_id != 0 {
                    let need = vec![("bNeed", EventArg::Bool(m.choice == 0))];
                    self.roll_event("LootRollSelected", m.loot_id, &m.roller, need);
                }
                if self.player_character() == Some((m.roller.realm_id, m.roller.character_id)) {
                    self.settle(m.loot_id);
                }
            }
            AnyMessage::LootRollResult(m) => self.roll_result(m),
            AnyMessage::CharacterNameReply(m) => {
                self.learn_name(m.result, (m.character.realm_id, m.character.character_id), &m.name);
            }
            AnyMessage::CharacterInfoReply(m) => {
                self.learn_name(m.result, (m.character.realm_id, m.character.character_id), &m.name);
            }
            // FUN_1403db4a0.
            AnyMessage::LootItemLootable(m) => {
                if let Some(d) = self.loot.borrow_mut().drops.get_mut(&m.loot_id) {
                    d.can_loot = true;
                }
                self.activations_changed();
            }
            // FUN_14039cee0.
            AnyMessage::LootBindCheck(m) => {
                let t = vec![("nLootId", EventArg::Int(m.loot_id.into())), ("itemDrop", self.drop_item(m.loot_id))];
                self.fire("LootBindcheck", vec![EventArg::Table(t)]);
            }
            // FUN_1403d2550.
            AnyMessage::LootCurrencyNotice(m) => {
                let money = |amount: u64| {
                    let amount = i64::try_from(amount).unwrap_or(0);
                    EventArg::Money(Money { amount, ..Money::new(m.currency_type.into()) })
                };
                if m.amount as i64 > 0 {
                    let t = vec![
                        ("monNew", money(m.amount)),
                        ("monSignatureBonus", money(m.signature_bonus)),
                        ("monEssenceBonus", money(0)),
                    ];
                    self.loot_channel(CHANNEL_CURRENCY, t);
                }
            }
            // FUN_1403db1f0.
            AnyMessage::LootItemNotice(m) => {
                let looter = m.looter_unit_id;
                if self.player() != Some(looter) && self.get(looter).is_some() && m.r#type == STATIC_ITEM {
                    let t = vec![
                        ("itemNew", EventArg::Item(m.static_id)),
                        ("nCount", EventArg::Int(m.count.into())),
                        ("unitLooter", EventArg::Unit(looter)),
                    ];
                    self.loot_channel(CHANNEL_ITEM, t);
                }
            }
            AnyMessage::LootOwnerCleared(m) => self.loot.borrow_mut().clear_owner(m.owner_unit_id),
            AnyMessage::UnitDestroyedByEvent(m) => {
                let unit = m.info.removed_unit_id;
                let t = vec![
                    ("nLootId", EventArg::Int(unit.into())),
                    ("itemLoot", self.drop_item(unit)),
                    ("unitLooter", self.unit_arg(m.source_unit_id)),
                ];
                self.fire("LootTakenBy", vec![EventArg::Table(t)]);
                {
                    let mut loot = self.loot.borrow_mut();
                    loot.drops.remove(&unit);
                    loot.taken.push((unit, m.source_unit_id));
                    loot.given.remove(&unit);
                    loot.leaving.retain(|l| l.1 != unit);
                    loot.waiting.values_mut().for_each(|ids| ids.retain(|&id| id != unit));
                }
                // The handler (`FUN_1403db050`) fires `UnitDestroyed` and then removes the unit, which fires it again.
                self.unit_destroyed(unit);
                self.remove(unit);
            }
            other => return self.apply_game_exit(other),
        }
        log::debug!(target: "loot", "{msg:?}");
        true
    }

    /// The drops `GetMasterLoot` lists, in `loot_id` order: each in the master-loot map that is still known and is an
    /// `Item2` row the client has (`FUN_1406fed70` skips the rest).
    pub fn master_loot(&self, has_item: impl Fn(u32) -> bool) -> Vec<MasterLootRow> {
        let loot = self.loot.borrow();
        loot.master
            .iter()
            .filter_map(|(&loot_id, looters)| {
                let d = loot.drops.get(&loot_id).filter(|d| d.kind == STATIC_ITEM && has_item(d.static_id))?;
                let mut row = MasterLootRow { loot_id, item: d.static_id, is_master: d.is_master, ..Default::default() };
                for &looter in looters {
                    match self.unit_of_character(looter) {
                        Some(unit) => row.looters.push(unit),
                        None => row.out_of_range.extend(loot.names.get(&looter).cloned()),
                    }
                }
                Some(row)
            })
            .collect()
    }

    /// The rolls `GetLootRolls` lists, in `loot_id` order: `(loot_id, time left in ms, Item2 id)` for each roll
    /// whose drop is still known and is an `Item2` row the client has (`FUN_1406fed70` skips the rest).
    pub fn loot_rolls(&self, has_item: impl Fn(u32) -> bool) -> Vec<(u32, i32, u32)> {
        let now = self.clock();
        let loot = self.loot.borrow();
        loot.rolls
            .iter()
            .filter_map(|id| {
                let d = loot.drops.get(id)?;
                (d.kind == STATIC_ITEM && has_item(d.static_id))
                    .then(|| (*id, d.deadline.wrapping_sub(now) as i32, d.static_id))
            })
            .collect()
    }
}

/// `LootRollChoice.choice` of a pass.
const CHOICE_PASS: u8 = 2;

/// 0x015D for `loot_id` with `choice`, if it is an open roll.
fn roll_choice(lua: &Lua, loot_id: u32, choice: u8) {
    let Some(u) = units(lua) else { return };
    let owner = {
        let loot = u.loot.borrow();
        if !loot.rolls.contains(&loot_id) {
            return;
        }
        let Some(drop) = loot.drops.get(&loot_id) else { return };
        drop.owner
    };
    let m = openstar_wire::LootRollChoice { owner_unit_id: owner, loot_id, choice };
    u.push_request(crate::unit::ClientRequest::LootRollChoice(m));
}

/// Adds the loot natives to `GameLib`.
pub(crate) fn add_loot_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    t.set(
        "RollOnLoot",
        lua.create_function(|lua, (id, need): (Option<f64>, mlua::Value)| {
            let need = !matches!(need, mlua::Value::Nil | mlua::Value::Boolean(false));
            roll_choice(lua, id.unwrap_or(0.0) as i64 as u32, u8::from(!need));
            Ok(())
        })?,
    )?;
    // FUN_1406ff510: false unless the drop is in the roll set and the drops map has it with an `Item2` row
    // (`entry + 0x10`, a type-0 drop the client has), then FUN_14070cce0 on that row.
    t.set(
        "IsNeedRollAllowed",
        lua.create_function(|lua, id: Option<f64>| {
            let loot_id = id.unwrap_or(0.0) as i64 as u32;
            let Some(u) = units(lua) else { return Ok(false) };
            let item = {
                let loot = u.loot.borrow();
                let drop = loot.drops.get(&loot_id).filter(|_| loot.rolls.contains(&loot_id));
                drop.filter(|d| d.kind == STATIC_ITEM).map(|d| d.static_id)
            };
            let data = crate::item::data(lua);
            Ok(item.and_then(|i| data.items.get(&i)).is_some_and(|def| crate::item::can_need(&u, &data, def)))
        })?,
    )?;
    // FUN_140700b30: for a drop the drops map has and a `Unit` the client knows, 0x00B5 with the drop's owner
    // (`entry + 0x04`), the id and the unit's character (`unit + 0x1a0` / `+0x1a8`; 0 for a unit with none).
    // Returns nothing.
    t.set(
        "AssignMasterLoot",
        lua.create_function(|lua, (id, looter): (Option<f64>, mlua::Value)| {
            let loot_id = id.unwrap_or(0.0) as i64 as u32;
            let Some(u) = units(lua) else { return Ok(()) };
            let Some(owner) = u.loot.borrow().drops.get(&loot_id).map(|d| d.owner) else { return Ok(()) };
            let mlua::Value::UserData(ud) = looter else { return Ok(()) };
            let Ok(unit) = ud.borrow::<LuaUnit>().map(|l| l.0) else { return Ok(()) };
            let Some((realm_id, character_id)) = u.get(unit).map(|s| s.character.unwrap_or((0, 0))) else {
                return Ok(());
            };
            let target = openstar_wire::ItemCharacterIdentity { realm_id, character_id };
            let m = openstar_wire::LootMasterAssign { owner_unit_id: owner, loot_id, target };
            u.push_request(crate::unit::ClientRequest::LootMasterAssign(m));
            Ok(())
        })?,
    )?;
    // FUN_1406ff970: always a table, `{ { nLootId, itemDrop, bIsMaster, tLooters, tLootersOutOfRange } }` in `loot_id`
    // order (FUN_1406fed70 without the time); `tLooters` lists the looters' units in the order the server sent them. A
    // looter with no unit goes, by name, to `tLootersOutOfRange` when the client's name cache has it (FUN_1403f82f0 with
    // no callback), a table there only is then.
    t.set(
        "GetMasterLoot",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let items = crate::item::data(lua);
            for d in u.master_loot(|i| items.items.contains_key(&i)) {
                let row = lua.create_table()?;
                row.set("nLootId", d.loot_id)?;
                row.set("itemDrop", lua.create_userdata(LuaItem::Data(d.item))?)?;
                row.set("bIsMaster", d.is_master)?;
                let units = lua.create_table()?;
                for unit in d.looters {
                    units.push(LuaUnit(unit))?;
                }
                row.set("tLooters", units)?;
                if !d.out_of_range.is_empty() {
                    row.set("tLootersOutOfRange", d.out_of_range)?;
                }
                out.push(row)?;
            }
            Ok(out)
        })?,
    )?;
    t.set(
        "PassOnLoot",
        lua.create_function(|lua, id: Option<f64>| {
            roll_choice(lua, id.unwrap_or(0.0) as i64 as u32, CHOICE_PASS);
            Ok(())
        })?,
    )?;
    // FUN_1406f8850: whether `world + 0x66e0` is not 0. The world update (FUN_1403e85d0) recomputes that flag every
    // frame: it starts as FUN_1405fdfd0 over the loot manager's drops (a drop whose owner unit passes the
    // `GameFormula` 0x453 check, gated by `world + 0x7258`, and whose `entry + 0x30` lacks flag bit 0), then each
    // unit's update (FUN_140459330) sets it when FUN_1403a64f0 finds a vacuumable loot unit (type 0x12) in range
    // (FUN_14039d230); a change fires `CanVacuumChange`. 0x01AD LootVacuumRequest (FUN_140398400) is only sent
    // while it is set.
    t.set("CanVacuum", lua.create_function(|lua, ()| Ok(units(lua).is_some_and(|u| u.can_vacuum())))?)?;
    // FUN_1406ff290: always a table, `{ { nLootId, nTimeLeft, itemDrop } }` (FUN_1406fed70 with its time flag set).
    t.set(
        "GetLootRolls",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let items = crate::item::data(lua);
            for (id, left, item) in u.loot_rolls(|i| items.items.contains_key(&i)) {
                let row = lua.create_table()?;
                row.set("nLootId", id)?;
                row.set("nTimeLeft", left)?;
                row.set("itemDrop", lua.create_userdata(LuaItem::Data(item))?)?;
                out.push(row)?;
            }
            Ok(out)
        })?,
    )?;
    Ok(())
}
