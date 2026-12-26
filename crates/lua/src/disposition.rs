//! How one unit regards another: `Unit:GetDispositionTo` (`FUN_140654830` -> `FUN_14045a950`), returning
//! `Unit.CodeEnumDisposition` (0 Hostile, 1 Neutral, 2 Friendly, 3 Unknown).
//!
//! `FUN_14045a950(unit, other)` first takes each unit's controlling player (`FUN_14047dca0`'s rule: the unit itself
//! when it is a player or ghost, kinds 20 / 23, else its owner at `unit + 0x2b0` when that is one), then, in order:
//! 1. Hostile when the local player is either side's controller, the duel state (`world + 0x6ee4`) is 3 and the
//!    opponent (`world + 0x6ee0`) is either controller. **PROVISIONAL**: no duel state is kept, so this never
//!    applies.
//! 2. Hostile when `other`'s threat map (`unit + 0x148`, 0x0908 / 0x090A) holds `unit` with a non-zero value.
//! 3. When there is a local player, it is PvP-flagged (`unit + 0x15a8` bit 0, `FUN_1403b48b0`), it is `unit`'s
//!    controller and that controller has a faction object: the controller's faction toward `other`'s controller's.
//! 4. Otherwise Neutral when `unit` has no faction object; Friendly when `unit` is the local player and the spell
//!    manager's vtable `+0x48` (`FUN_140561e60`) finds the two controllers the same or in the same group (`+0x18a0`);
//!    else `unit`'s faction toward `other`'s controller's ([`openstar_rules::faction`]).
//!
//! The local player's faction object carries the reputation callback (`crate::reputation`). **PROVISIONAL**: its
//! effective faction (`unit + 0x118`) is taken to be the same object as the base one (`+0x110`) when their ids
//! match, so the reputations apply then.
//!
//! A unit's faction is set at 0x0262 only (`unit_sync`). **PROVISIONAL**: the `Creature2` prerequisite faction
//! overrides (`FUN_14046c580`, spec/rules/creature-presentation.md §3.4) are not applied.

use mlua::{UserDataMethods, Value};
use openstar_rules::faction::{FRIENDLY, HOSTILE, NEUTRAL};

use crate::unit::{units, LuaUnit, UnitState, Units};

/// `Unit.CodeEnumDisposition.Unknown`.
pub const UNKNOWN: u32 = 3;

const PLAYER: u32 = 20;
const GHOST: u32 = 23;

impl Units {
    /// FUN_14047dca0 without the null: `id` when it is a player or ghost, else its owner when that is one.
    pub(crate) fn controller(&self, id: u32, u: &UnitState) -> Option<u32> {
        if matches!(u.kind, PLAYER | GHOST) {
            return Some(id);
        }
        self.get(u.owner).filter(|o| matches!(o.kind, PLAYER | GHOST)).map(|_| u.owner)
    }

    /// `FUN_1403b48b0`: whether `unit` is PvP flagged: bit 0 of its flags (`unit + 0x15a8`), or, for a vehicle (3)
    /// or mount (7), whether its driver ([`Units::driver`]) is. The client recurses without a bound; here a chain
    /// of drivers stops after 8.
    pub fn is_pvp_flagged(&self, unit: u32) -> bool {
        let mut id = unit;
        for _ in 0..8 {
            let Some(u) = self.get(id) else { return false };
            if u.pvp_flags & crate::zone::PVP_FLAGGED != 0 {
                return true;
            }
            match self.driver(id) {
                Some(d) if matches!(u.kind, 3 | 7) => id = d,
                _ => return false,
            }
        }
        false
    }

    /// `FUN_14045a950(unit, other)`; Neutral when `other` is not known.
    pub fn disposition(&self, unit: u32, other: u32) -> u32 {
        let (Some(me), Some(them)) = (self.get(unit), self.get(other)) else { return NEUTRAL };
        let me_ctl = self.controller(unit, &me).unwrap_or(unit);
        let them_ctl = self.controller(other, &them).unwrap_or(other);
        // The other side's faction id (vtable +0x18), 0 without a faction object.
        let them_faction = self.get(them_ctl).map_or(0, |u| u.faction);
        if them.aggro.get(&unit).is_some_and(|&v| v > 0) {
            return HOSTILE;
        }
        let player = self.player();
        // The player's faction object asks the reputations first (`crate::reputation`); see the module docs.
        let toward = |holder: u32, own: u32| {
            let Some(f) = self.factions.as_ref() else { return NEUTRAL };
            if self.player() == Some(holder) && self.player_faction_object() == Some(own) {
                return f.disposition_with(own, them_faction, &|id| self.reputation(id));
            }
            f.disposition(own, them_faction)
        };
        if let Some(p) = player.and_then(|p| self.get(p).map(|s| (p, s))) {
            let ctl_faction = self.get(me_ctl).map_or(0, |u| u.faction);
            if p.1.pvp_flags & 1 != 0 && p.0 == me_ctl && ctl_faction != 0 {
                return toward(me_ctl, ctl_faction);
            }
        }
        if me.faction == 0 {
            return NEUTRAL;
        }
        if player == Some(unit) && self.same_party(unit, them_ctl) {
            return FRIENDLY;
        }
        toward(unit, me.faction)
    }

    /// `FUN_140561e60(player, other)`: both units have controllers that are the same unit or share a group id.
    pub(crate) fn same_party(&self, unit: u32, other: u32) -> bool {
        let ctl = |id: u32| self.get(id).and_then(|u| self.controller(id, &u));
        let (Some(a), Some(b)) = (ctl(unit), ctl(other)) else { return false };
        if a == b {
            return true;
        }
        let group = |id: u32| self.get(id).map_or(0, |u| u.group_id);
        group(b) != 0 && group(a) == group(b)
    }
}

pub(crate) fn add_disposition_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    // FUN_140660d00: the local player's primary group (`world + 0x6c50`) has the unit's group id (`group + 0x48`
    // against `unit + 0x18a0`); false without one or for a missing unit.
    m.add_method("IsInYourGroup", |lua, this, ()| {
        let Some(u) = units(lua) else { return Ok(false) };
        let Some(group) = u.get(this.0).map(|s| s.group_id) else { return Ok(false) };
        let ours = u.groups().primary.as_ref().is_some_and(|g| g.id == group);
        Ok(ours)
    });
    // FUN_140661240: [`Units::is_pvp_flagged`]; false for a missing unit.
    m.add_method("IsPvpFlagged", |lua, this, ()| Ok(units(lua).is_some_and(|u| u.is_pvp_flagged(this.0))));
    // FUN_140654830: Unknown unless both are known units; asked from the local player's side when `other` is it.
    m.add_function("GetDispositionTo", |lua, (this, other): (Value, Value)| {
        let Some(u) = units(lua) else { return Ok(UNKNOWN) };
        let id = |v: &Value| match v {
            Value::UserData(ud) => ud.borrow::<LuaUnit>().ok().map(|x| x.0).filter(|id| u.get(*id).is_some()),
            _ => None,
        };
        let (Some(a), Some(b)) = (id(&this), id(&other)) else { return Ok(UNKNOWN) };
        Ok(if Some(b) == u.player() { u.disposition(b, a) } else { u.disposition(a, b) })
    });
}
