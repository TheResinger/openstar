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
//! has the owner's unit; 0x08A5 takes it away, after `LootTakenBy({ nLootId, itemLoot, unitLooter })`
//! (`FUN_140427d40`). The Interact key asks for one with 0x014F ([`crate::interaction`]), as the bind-on-pickup prompt
//! does once confirmed: 0x011C fires `LootBindcheck({ nLootId, itemDrop })` (`FUN_140430e00`) and the LootConfirm
//! addon's button (`crate::confirm`, type 6) sends it with `confirmed`.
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
//! - A drop's unit is made at once, not when the corpse bursts, lies where its owner was, has no creature, and is not
//!   made for `local_ids` lists (whose ids the client makes up). The window client does not draw it.
//! - A drop is vacuumable with `can_loot`, without `explicit_only`, and within `GameFormula` 0x146 `datafloat0` (30 m) of
//!   the player, money at any distance (`FUN_1403a64f0` -> `FUN_14039d230`). The raid rule of `FUN_1405fdfd0`
//!   (`GameFormula` 0x453, gated by `world + 0x7258`) and the walk-over pick-up (`FUN_1403a6440`, `GameFormula` 0x1ac)
//!   are not made, nor the vacuum's sound (0x6e).
//! - Names come from the player units in sight and from 0x0598 / 0x0599; `GetMasterLoot` lists no
//!   `tLootersOutOfRange`.
//! - 0x08A6 is not told for a looter the client has no unit of; `monEssenceBonus` is always 0, as 0x00DD carries none.
//! - The drops' item instance data is not kept: `itemDrop` and `itemLoot` are the `Item2` row (with the
//!   drop's count in the events).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use mlua::{Lua, Table};
use openstar_wire::{AnyMessage, CharacterIdentity, LootList, LootRollResult, LootVacuumRequest};

use crate::activation::KIND_PINATA_LOOT;
use crate::item::LuaItem;
use crate::money::Money;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, LuaUnit, UnitState, Units};

/// Input action 34, `VacuumLoot`.
pub const ACTION_VACUUM_LOOT: u32 = 34;
/// `GameLib.CodeEnumGameCommandType.Vacuum`.
pub(crate) const GAME_COMMAND_VACUUM: u32 = 9;
/// The vacuum's range (`GameFormula.tbl` row and `datafloat0`'s value).
const VACUUM_RANGE: (u32, f32) = (0x146, 30.0);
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
    /// Where its unit lies, if the owner's place was known.
    pub at: Option<[f32; 3]>,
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
}

impl LootManager {
    /// Forgets the drops (a world change), not the names.
    pub(crate) fn clear(&mut self) {
        self.drops.clear();
        self.rolls.clear();
        self.master.clear();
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
    /// 0x07F2 (`FUN_1405fe2f0`).
    fn loot_list(&self, m: &LootList) {
        let now = self.clock();
        let (mut rolls_changed, mut master_changed) = (false, false);
        let at = self.unit_position(m.owner_unit_id);
        {
            let mut loot = self.loot.borrow_mut();
            for item in m.items.iter().filter(|i| i.loot_id != 0) {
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
        if m.local_ids || self.get(m.owner_unit_id).is_none() {
            return;
        }
        for id in m.items.iter().map(|i| i.loot_id).filter(|&id| id != 0) {
            if self.get(id).is_none() {
                self.insert(id, UnitState { kind: KIND_PINATA_LOOT, ..UnitState::default() });
                self.unit_created(id);
            }
        }
        self.activations_changed();
    }

    /// The known drops by id, with whether each is being rolled for.
    pub fn loot_drops(&self) -> Vec<(u32, LootDrop, bool)> {
        let loot = self.loot.borrow();
        loot.drops.iter().map(|(&id, &d)| (id, d, loot.rolls.contains(&id))).collect()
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

    fn is_loot_unit(&self, id: u32) -> bool {
        self.get(id).is_some_and(|u| u.kind == KIND_PINATA_LOOT)
    }

    /// Whether there is loot to vacuum (`world + 0x66e0`).
    pub fn can_vacuum(&self) -> bool {
        self.can_vacuum.get()
    }

    /// The frame's look for loot to vacuum (`FUN_1403e85d0`).
    pub(crate) fn update_vacuum(&self) {
        let range = self.formulas().float(VACUUM_RANGE.0, 0, VACUUM_RANGE.1);
        let near = |id| self.distance_to(id).is_some_and(|d| d <= range);
        let now = self.loot.borrow().drops.iter().any(|(&id, d)| {
            d.can_loot && !d.explicit_only && self.is_loot_unit(id) && (d.kind == CASH || near(id))
        });
        if self.can_vacuum.replace(now) != now {
            self.fire("CanVacuumChange", vec![EventArg::Bool(now)]);
        }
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

    /// Whether the loot unit `unit` is a drop the player may take: `can_loot`, no money (which the vacuum takes) and
    /// not being rolled for (row 64 of [`crate::activation`]).
    pub(crate) fn loot_takeable(&self, unit: u32) -> bool {
        let loot = self.loot.borrow();
        loot.drops.get(&unit).is_some_and(|d| d.can_loot && d.kind != CASH) && !loot.rolls.contains(&unit)
    }

    /// The unit that dropped `unit` (`FUN_14039cff0`), if it is a known drop.
    pub(crate) fn loot_owner(&self, unit: u32) -> Option<u32> {
        self.loot.borrow().drops.get(&unit).map(|d| d.owner)
    }

    /// Whether a drop of `unit` is being rolled for (`FUN_140396750`, PROVISIONAL: read only as "the loot manager
    /// holds the unit back").
    pub(crate) fn loot_is_rolled(&self, unit: u32) -> bool {
        let loot = self.loot.borrow();
        loot.rolls.iter().any(|id| *id == unit || loot.drops.get(id).is_some_and(|d| d.owner == unit))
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
                self.loot.borrow_mut().drops.remove(&unit);
                // The handler (`FUN_1403db050`) fires `UnitDestroyed` and then removes the unit, which fires it again.
                self.unit_destroyed(unit);
                self.remove(unit);
            }
            other => return self.apply_game_exit(other),
        }
        true
    }

    /// The drops `GetMasterLoot` lists, in `loot_id` order: `(loot_id, Item2 id, bIsMaster, the looters' units)`
    /// for each drop in the master-loot map that is still known and is an `Item2` row the client has
    /// (`FUN_1406fed70` skips the rest). A looter whose unit the client does not know is left out.
    pub fn master_loot(&self, has_item: impl Fn(u32) -> bool) -> Vec<(u32, u32, bool, Vec<u32>)> {
        let loot = self.loot.borrow();
        loot.master
            .iter()
            .filter_map(|(&id, looters)| {
                let d = loot.drops.get(&id)?;
                (d.kind == STATIC_ITEM && has_item(d.static_id)).then(|| {
                    let units = looters.iter().filter_map(|&l| self.unit_of_character(l)).collect();
                    (id, d.static_id, d.is_master, units)
                })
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
    // FUN_1406ff970: always a table, `{ { nLootId, itemDrop, bIsMaster, tLooters } }` in `loot_id` order
    // (FUN_1406fed70 without the time); `tLooters` lists the looters' units in the order the server sent them. A
    // looter with no unit goes, by name, to `tLootersOutOfRange` when the client's name cache has it (kind 0x21,
    // FUN_1403f82f0), which is not kept here.
    t.set(
        "GetMasterLoot",
        lua.create_function(|lua, ()| {
            let out = lua.create_table()?;
            let Some(u) = units(lua) else { return Ok(out) };
            let items = crate::item::data(lua);
            for (id, item, is_master, looters) in u.master_loot(|i| items.items.contains_key(&i)) {
                let row = lua.create_table()?;
                row.set("nLootId", id)?;
                row.set("itemDrop", lua.create_userdata(LuaItem::Data(item))?)?;
                row.set("bIsMaster", is_master)?;
                let units = lua.create_table()?;
                for unit in looters {
                    units.push(LuaUnit(unit))?;
                }
                row.set("tLooters", units)?;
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
