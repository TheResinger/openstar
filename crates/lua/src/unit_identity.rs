//! Who a unit is: its name, race, class, sex and kind name, as the unit setup fills them (`FUN_140456960`) and the
//! `Unit` methods read them.
//!
//! A player (kind 20, `0x140456be5`) takes its name, race (rejected above 17), class (`FUN_14045a8b0`), sex
//! (rejected above 3), premium tier and title from its 0x0262 body. A creature with a `Creature2` row
//! (`FUN_140458a40`) takes race and sex from its `Creature2DisplayInfo` row, 0 and 2 without one, and its name from
//! `Creature2.localizedTextIdName`. The name itself goes through `FUN_14045b030`: the given name, else the
//! creature's, else text 0x6c "Unknown", shown through text 0x9160f `$n(unit)`.
//!
//! **PROVISIONAL**: the display-info row is not resolved here (`unit + 0xd08`, chosen from the creature's display
//! group and outfit), so creatures get race 0 and sex 2; the client's own setup rejects a player body with a zero
//! identity or out-of-range race or sex, which is not modelled; a creature's class (`unit + 0xdc`) is taken to stay
//! 0; kinds 27 (Scanbot) and 31 name themselves after their owner (`$p(owner) Scanbot`, `$p(owner) Weapon`), not
//! done; the names other kinds carry in their bodies (22, 23, 24, 27) are not decoded.
//!
//! The guild tag: kinds 20 and 23 pass their body's guild name (kind 20 `string_48`, `+0x48`; kind 23 `+0x38`) to
//! `FUN_14045b940` (`unit + 0x90`; an empty name leaves it unset) and store the guild type (`+0x50` / `+0x40`) at
//! `unit + 0x98`; 0x04AE UnitGuildNameplateChanged sets both the same way and fires `UnitGuildNameplateChanged(unit)`.
//! `Unit:GetGuildName` (`FUN_140660bd0`) is the tag, nil when unset; `Unit:GetGuildType` (`FUN_140660c80`) the type,
//! nil while 0. Kind 23 is not decoded by `openstar-wire`, so only players get theirs from 0x0262.

use mlua::{Lua, MultiValue, UserDataMethods, Value};
use openstar_rules::creature::{effective_level, is_certain_death, player_power};
use openstar_wire::{AnyMessage, RegisterUnitKindBody};

use crate::ui_event::EventArg;
use crate::unit::{units, LuaUnit, UnitState, Units};

/// Text 0x6c, the name of a unit with none.
pub const UNKNOWN_NAME_TEXT: u32 = 0x6c;

/// `GetType`'s names by unit kind (`FUN_140649e20`); "Unknown" from kind 37 on.
const KIND_NAMES: [&str; 37] = [
    "NonPlayer",
    "Chest",
    "Destructible",
    "Vehicle",
    "Door",
    "Harvest",
    "Corpse",
    "Mount",
    "Collectible",
    "Taxi",
    "Simple",
    "Platform",
    "Mailbox",
    "Turret",
    "InstancePortal",
    "Plug",
    "Residence",
    "StructuredPlug",
    "PinataLoot",
    "BindPoint",
    "Player",
    "HiddenSpell",
    "Trigger",
    "Ghost",
    "Pet",
    "Esper Pet",
    "World object",
    "Scanner",
    "Camera",
    "Trap",
    "DestructibleDoor",
    "Pickup",
    "SimpleCollidable",
    "HousingMannequin",
    "HousingHarvestPlug",
    "HousingPlant",
    "Lockbox",
];

/// Kinds `FUN_140458a40` does not name from the creature (they name themselves).
const SELF_NAMED: [u32; 6] = [0x12, 0x14, 0x16, 0x17, 0x18, 0x1b];

impl Units {
    /// The same store with these creature names (`Creature2.localizedTextIdName`, as text).
    pub fn with_creature_names(mut self, names: std::collections::HashMap<u32, String>) -> Units {
        self.creature_names = names;
        self
    }

    /// The same store with these creature affiliation titles (`Creature2Affiliation.localizedTextIdTitle` of each
    /// creature's `creature2AffiliationId`, as text).
    pub fn with_creature_affiliations(mut self, titles: std::collections::HashMap<u32, String>) -> Units {
        self.creature_affiliations = titles;
        self
    }

    /// `FUN_14045b030`'s raw name: `given`, else the creature's, else "Unknown".
    fn unit_name(&self, given: &str, creature: Option<&str>) -> String {
        let name = if given.is_empty() { creature.unwrap_or("") } else { given };
        if name.is_empty() {
            self.ui_texts.get(&UNKNOWN_NAME_TEXT).cloned().unwrap_or_default()
        } else {
            name.to_string()
        }
    }

    /// The kind setup's identity fields (module docs).
    pub(crate) fn set_identity(&self, u: &mut UnitState, body: &RegisterUnitKindBody) {
        if let RegisterUnitKindBody::PlayerCandidate(b) = body {
            u.name = self.unit_name(&b.name_18.to_string_lossy(), None);
            u.race = b.race.into();
            u.class_id = b.class.into();
            u.sex = b.sex.into();
            // `0x140456be5`: 0xff is stored as 0.
            u.premium_tier = if b.unknown_74 == 0xff { 0 } else { b.unknown_74 };
            self.set_unit_title(u, b.unknown_78.into());
            // `0x140456f3a`: the PvP flags (`unit + 0x15a8`), as 0x08BD UnitPvpFlagsUpdate later sets them.
            u.pvp_flags = b.unknown_70.into();
            u.character = Some((b.unknown_10, b.character_key_08));
            set_guild(u, &b.string_48.to_string_lossy(), b.unknown_50.into());
            return;
        }
        let Some(creature) = self.creature_names.get(&u.creature_id).filter(|_| u.creature_id != 0) else { return };
        u.race = 0;
        u.sex = 2;
        if !SELF_NAMED.contains(&u.kind) {
            u.name = self.unit_name("", Some(creature));
        }
    }
}

impl Units {
    /// Applies 0x04AE UnitGuildNameplateChanged; passes anything else down the chain.
    pub(crate) fn apply_unit_guild(&self, msg: &AnyMessage) -> bool {
        let AnyMessage::UnitGuildNameplateChanged(m) = msg else { return self.apply_hazard(msg) };
        let name = m.guild_name.to_string_lossy();
        if self.update(m.unit_id, |u| set_guild(u, &name, m.guild_type.into())) {
            self.fire("UnitGuildNameplateChanged", vec![EventArg::Unit(m.unit_id)]);
        }
        true
    }
}

/// `Creature_GetName(idCreature)` (`FUN_14050dfb0`): the `Creature2.localizedTextIdName` of the row (the text
/// builder's `$1n` of it), whatever unit is in the world. Returns nothing without a row: an unknown id, 0, or an
/// argument `lua_tointeger` reads as 0. **PROVISIONAL**: a row with no name text gives "".
pub(crate) fn creature_name(lua: &Lua, id: Value) -> mlua::Result<MultiValue> {
    let id = crate::quest_log::number_arg(&id);
    let name = units(lua).filter(|_| id != 0).and_then(|u| u.creature_names.get(&id).cloned());
    match name {
        Some(name) => Ok(MultiValue::from_vec(vec![Value::String(lua.create_string(name)?)])),
        None => Ok(MultiValue::new()),
    }
}

/// `FUN_14045b940` and the type beside it: an empty name leaves the tag unset.
fn set_guild(u: &mut UnitState, name: &str, guild_type: u32) {
    u.guild_name = Some(name.to_string()).filter(|n| !n.is_empty());
    u.guild_type = guild_type;
}

/// `GetName`, `GetRaceId`, `GetClassId`, `GetGender`, `GetType`, `GetRank`, `IsRare`, `GetArchetype`,
/// `GetTargetMarker`.
pub(crate) fn add_identity_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    // FUN_140652a40: `unit + 0x178`, nil while unset, "" for a missing unit.
    m.add_method("GetTitle", |lua, this, ()| {
        Ok(units(lua).map_or(Some(String::new()), |u| u.get(this.0).map_or(Some(String::new()), |s| s.title_text.clone())))
    });
    // FUN_140652b00: the name while the title is 0, else the title text.
    m.add_method("GetTitleOrName", |lua, this, ()| {
        Ok(units(lua).map_or(Some(String::new()), |u| {
            u.get(this.0).map_or(Some(String::new()), |s| if s.title == 0 { Some(s.name.clone()) } else { s.title_text.clone() })
        }))
    });
    // FUN_140660bd0 / FUN_140660c80: `unit + 0x90` (nil when unset) and `unit + 0x98` (nil while 0); nil for a
    // missing unit.
    m.add_method("GetGuildName", |lua, this, ()| Ok(units(lua).and_then(|u| u.get(this.0).and_then(|s| s.guild_name.clone()))));
    // FUN_140649d30: the unit's id (`unit + 8`), nil for a missing unit.
    m.add_method("GetId", |lua, this, ()| Ok(units(lua).and_then(|u| u.get(this.0).map(|_| this.0))));
    // FUN_140652910: `unit + 0x90` (the guild tag), else `unit + 0xb0` (the creature's affiliation title,
    // spec/rules/creature-presentation.md §3.4); nil when neither is set. For a missing unit it converts the empty
    // string at `DAT_1409f446c` (**PROVISIONAL**: "" here; whether the conversion gives nil was not traced).
    m.add_method("GetAffiliationName", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Some(String::new())) };
        let Some(s) = u.get(this.0) else { return Ok(Some(String::new())) };
        Ok(s.guild_name.clone().or_else(|| u.creature_affiliations.get(&s.creature_id).cloned()))
    });
    m.add_method("GetGuildType", |lua, this, ()| {
        Ok(units(lua).and_then(|u| u.get(this.0).map(|s| s.guild_type)).filter(|&t| t != 0))
    });
    // FUN_140651bd0: `unit + 0x10`, and "" without a name or for a missing unit, never nil (`FUN_14018f0e0` gives a
    // string for either).
    m.add_method("GetName", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(String::new()) };
        let name = u.get(this.0).map(|s| s.name.clone()).filter(|n| !n.is_empty());
        Ok(name.or_else(|| u.loot_name(lua, this.0)).unwrap_or_default())
    });
    // FUN_14064a080: `unit + 0xd8`, nil for a missing unit.
    m.add_method("GetRaceId", |lua, this, ()| Ok(units(lua).and_then(|u| u.get(this.0).map(|s| s.race))));
    // FUN_14064a1a0 / FUN_14064a200: `unit + 0xdc` / `unit + 0x34`; nothing for a missing unit.
    m.add_method("GetClassId", |lua, this, ()| one(units(lua).and_then(|u| u.get(this.0).map(|s| s.class_id))));
    m.add_method("GetGender", |lua, this, ()| one(units(lua).and_then(|u| u.get(this.0).map(|s| s.sex))));
    // FUN_1406569f0 -> FUN_14045ba60: `Unit.CodeEnumRank`, `CreatureStats::rank` for a creature with a record; a unit
    // with none (`unit + 0x18`: players, creatures with no `Creature2` row) ranks 1. A missing unit raises
    // "invalid unit".
    m.add_method("GetRank", |lua, this, ()| {
        let Some(u) = units(lua) else { return Err(mlua::Error::runtime("invalid unit")) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id) else {
            return Err(mlua::Error::runtime("invalid unit"));
        };
        let rank = u.creatures.as_ref().filter(|_| creature != 0).and_then(|c| c.rank(creature));
        Ok(rank.unwrap_or(1))
    });
    // FUN_1406568b0: bit 0x10 of the creature record's `Creature2.uiFlags` (`+0x94`); false without a record. A
    // missing unit raises "invalid unit".
    m.add_method("IsRare", |lua, this, ()| {
        let Some(u) = units(lua) else { return Err(mlua::Error::runtime("invalid unit")) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id) else {
            return Err(mlua::Error::runtime("invalid unit"));
        };
        let flags = u.creatures.as_ref().filter(|_| creature != 0).and_then(|c| c.ui_flags(creature));
        Ok(flags.is_some_and(|f| f & 0x10 != 0))
    });
    // FUN_1406567d0: bit 0x40 of the creature record's `uiFlags` (`+0x94`), or its `Creature2ArcheType` row being 12
    // (Elite) or 31 (MiniBoss); false without a record. A missing unit raises "invalid unit".
    m.add_method("IsElite", |lua, this, ()| {
        let Some(u) = units(lua) else { return Err(mlua::Error::runtime("invalid unit")) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id) else {
            return Err(mlua::Error::runtime("invalid unit"));
        };
        let Some(c) = u.creatures.as_ref().filter(|c| creature != 0 && c.ui_flags(creature).is_some()) else {
            return Ok(false);
        };
        let flagged = c.ui_flags(creature).is_some_and(|f| f & 0x40 != 0);
        Ok(flagged || matches!(c.archetype(creature), Some((12 | 31, _))))
    });
    // FUN_140653480: the id of the unit's base faction object (`unit + 0x110`, vtable `+0x18`), made from 0x0262's
    // `initial_faction_id` when `Faction2` has it, else 0; nil for a missing unit. **PROVISIONAL**: the client also
    // answers nil while the unit has flag 0x8 at `unit + 0x28` (0x0889), which this state does not model.
    m.add_method("GetBaseFaction", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        let known = |f: u32| u.factions.as_ref().is_some_and(|t| t.has(f));
        Ok(u.get(this.0).map(|s| if known(s.initial_faction) { s.initial_faction } else { 0 }))
    });
    // FUN_14065c700: `unit + 0xd4c`, which `FUN_1403a7c50` recomputes first for the local player (its equipped items'
    // average, `crate::item::average_item_level`); nil for a missing unit. PROVISIONAL: nothing else sets it, so any
    // other unit reads 0.
    m.add_method("GetEffectiveItemLevel", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        let Some(unit) = u.get(this.0) else { return Ok(None) };
        if u.player() != Some(this.0) {
            return Ok(Some(0.0));
        }
        let level = effective_level(unit.level, unit.scaled_level);
        Ok(Some(f64::from(crate::item::average_item_level(lua, &u, level))))
    });
    // FUN_140654c00: whether the unit would surely kill the local player
    // (`openstar_rules::creature::is_certain_death`). Nil for a missing unit, with no local player, for a unit a
    // player controls (FUN_14047dca0), and in a world of type 3, 8 or 9 (`World.tbl`, FUN_14024acc0). The unit's
    // level is its effective level; PROVISIONAL: the client takes the player's instead while flag 0x8 of 0x0889's
    // `flags_24` is set, which is not tracked.
    m.add_method("IsCertainDeath", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        let (Some(unit), Some(player)) = (u.get(this.0), u.player().and_then(|p| u.get(p))) else { return Ok(None) };
        if u.controller(this.0, &unit).is_some() {
            return Ok(None);
        }
        let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
        if matches!(u.map_zones().world_type(world), Some(3 | 8 | 9)) {
            return Ok(None);
        }
        let level = effective_level(player.level, player.scaled_level);
        let item_level = crate::item::average_item_level(lua, &u, level);
        let members = u.groups().primary.as_ref().map_or(0, |g| g.members.len());
        let f = u.formulas();
        let power = player_power(item_level, level, members, f);
        let unit_level = effective_level(unit.level, unit.scaled_level);
        let (danger, group) = match u.creatures.as_ref() {
            Some(c) => (c.danger(unit.creature_id, unit_level, f), c.group_value(unit.creature_id)),
            None => (unit_level as f32, 0),
        };
        Ok(Some(is_certain_death(power, danger, group, f)))
    });
    // FUN_14064a260: `{ idArchetype, strIcon }` of the creature record's `Creature2ArcheType` row (`+0x10`); nil for
    // a missing unit, one without a record, or an archetype with no row.
    m.add_method("GetArchetype", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id).filter(|&c| c != 0) else { return Ok(Value::Nil) };
        let Some((id, icon)) = u.creatures.as_ref().and_then(|c| c.archetype(creature)) else { return Ok(Value::Nil) };
        let t = lua.create_table()?;
        t.set("idArchetype", id)?;
        t.set("strIcon", icon)?;
        Ok(Value::Table(t))
    });
    // FUN_1406616c0: the marker the local player's primary group has on the unit (`world + 0x6c50`, group `+0x70`),
    // nil for none or a missing unit.
    m.add_method("GetTargetMarker", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(None) };
        Ok(u.get(this.0).and_then(|_| u.target_marker(this.0)))
    });
    // FUN_140653700: the unit is the local player (`unit + 8` against the player's); false otherwise.
    m.add_method("IsThePlayer", |lua, this, ()| {
        Ok(units(lua).is_some_and(|u| u.get(this.0).is_some() && u.player() == Some(this.0)))
    });
    // FUN_140653820: the unit is of kind 20 (a player character); false for a missing unit.
    m.add_method("IsACharacter", |lua, this, ()| Ok(units(lua).is_some_and(|u| u.get(this.0).is_some_and(|s| s.kind == 20))));
    // FUN_140656a80: the creature's `groupValue` (`CreatureStats::group_value`), 0 without a record; "invalid unit"
    // for a missing unit.
    m.add_method("GetGroupValue", |lua, this, ()| {
        let Some(u) = units(lua) else { return Err(mlua::Error::runtime("invalid unit")) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id) else {
            return Err(mlua::Error::runtime("invalid unit"));
        };
        Ok(u.creatures.as_ref().map_or(0, |c| c.group_value(creature)))
    });
    // FUN_1406614b0 -> FUN_140460250: `CreatureStats::is_scaled` at the local player's effective level (0 without
    // one); false for a missing unit.
    m.add_method("IsScaled", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(false) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id) else { return Ok(false) };
        let level = u.player().and_then(|p| u.get(p)).map_or(0, |p| effective_level(p.level, p.scaled_level));
        Ok(u.creatures.as_ref().is_some_and(|c| c.is_scaled(creature, level)))
    });
    // FUN_140661420: not FUN_14045bd30 (`CreatureStats::is_hard_kill`), so true without a creature record; false for
    // a missing unit.
    m.add_method("IsSoftKill", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(false) };
        let Some(creature) = u.get(this.0).map(|s| s.creature_id) else { return Ok(false) };
        Ok(!u.creatures.as_ref().is_some_and(|c| c.is_hard_kill(creature, u.formulas())))
    });
    // FUN_140654a90: the other unit's effective level minus this one's (the level-differential table's vtable
    // `+0x18`, 0x1404cd220, at `DAT_140c65a10`); nil unless both are known units.
    m.add_function("GetLevelDifferential", |lua, (this, other): (Value, Value)| {
        let Some(u) = units(lua) else { return Ok(None) };
        let level = |v: &Value| match v {
            Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().and_then(|x| {
                u.get(x.0).map(|s| effective_level(s.level, s.scaled_level) as i64)
            }),
            _ => None,
        };
        let (Some(a), Some(b)) = (level(&this), level(&other)) else { return Ok(None) };
        Ok(Some(b as i32 as i64 - a as i32 as i64))
    });
    // FUN_140661d20: for a pet (kind 24) the unit its body names as owner (`unit + 0x2b0`), pushed by FUN_140649930;
    // nil for any other kind, a missing unit or an owner not known.
    m.add_method("GetUnitOwner", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(Value::Nil) };
        let owner = u.get(this.0).filter(|s| s.kind == 24).map(|s| s.owner);
        owner.map_or(Ok(Value::Nil), |o| crate::unit::push_unit(lua, &u, o))
    });
    // FUN_140649e20: the kind's name; "" for a missing unit.
    m.add_method("GetType", |lua, this, ()| {
        let kind = units(lua).and_then(|u| u.get(this.0).map(|s| s.kind));
        Ok(match kind {
            None => "",
            Some(k) => KIND_NAMES.get(k as usize).copied().unwrap_or("Unknown"),
        })
    });
}

/// One number, or no values.
fn one(v: Option<u32>) -> mlua::Result<MultiValue> {
    Ok(v.map_or_else(MultiValue::new, |n| MultiValue::from_vec(vec![Value::Integer(n.into())])))
}
