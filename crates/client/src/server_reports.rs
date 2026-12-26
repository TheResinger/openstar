//! What the client tells the server about itself on its own accord, for the window client and the headless one: the
//! options it plays with, after each 0x00F1 (0x00D5, `spec/protocol/0x00D5-ClientOptionFlags.md`), and the zone the
//! player is in (0x063A, `spec/protocol/0x063A-ZoneChanged.md`).

use openstar_lua::{CVar, ConsoleVariables};
use openstar_protocol::wire::{ClientOptionFlags, ZoneChanged};

/// The kinds of combat log entry `cmbtlog.disable<kind>` drops, in the order of their bits (`FUN_1403c2ca0`).
const COMBAT_LOG_KINDS: [&str; 14] = [
    "Absorption",
    "CCState",
    "Damage",
    "Deflect",
    "DelayDeath",
    "Dispel",
    "FallingDamage",
    "Heal",
    "Immunity",
    "Interrupted",
    "ModifyInterruptArmor",
    "Transference",
    "VitalModifier",
    "Death",
];

/// 0x00D5, sent for every 0x00F1 before 0x063B (`FUN_1403b67e0`): the casting options (`FUN_1403c2c10`, `world +
/// 0x7ba0`, bit 1 always) and the combat log's (`FUN_1403c2ca0`, `+ 0x7ba4` and `+ 0x7ba8`).
pub fn option_flags(cvars: &ConsoleVariables) -> ClientOptionFlags {
    let cvars = cvars.borrow();
    let on = |name: &str| matches!(cvars.value(name), Some(CVar::Bool(true)));
    let mut casting = 1;
    for (name, bit) in
        [("spell.useButtonDownForAbilities", 2), ("spell.disableAutoTargeting", 4), ("spell.holdToContinueCasting", 8)]
    {
        casting |= if on(name) { bit } else { 0 };
    }
    let kinds = COMBAT_LOG_KINDS.iter().enumerate().filter(|(_, k)| on(&format!("cmbtlog.disable{k}")));
    ClientOptionFlags {
        unknown_0: casting,
        unknown_4: on("cmbtlog.disableOtherPlayers"),
        unknown_8: kinds.fold(0, |mask, (i, _)| mask | 1 << i),
    }
}

/// The zone the server was last told the player is in (`world + 0x7150`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneReport {
    told: u32,
    /// The server moves the player's unit (`unit + 0xd58`): from its creation, and from 0x0639, to the next 0x0636.
    server_moves: bool,
}

impl Default for ZoneReport {
    /// A new world. **PROVISIONAL**: 0x00F2 tells the zone first in the client; ours says 0, as it goes out before the
    /// place is loaded, so the first change told is from 0 to the zone, which the client does not send.
    fn default() -> ZoneReport {
        ZoneReport { told: 0, server_moves: true }
    }
}

impl ZoneReport {
    /// 0x0639: the server takes the player's unit.
    pub fn revoked(&mut self) {
        self.server_moves = true;
    }

    /// 0x0636 for the player's own unit (`FUN_14057a630`): one the server had moved is told of with the same zone
    /// twice.
    pub fn given(&mut self) -> Option<ZoneChanged> {
        std::mem::take(&mut self.server_moves).then(|| self.message(self.told))
    }

    /// With each step of the movement timer while the client moves a unit (`FUN_14057a2c0`): the zone, once it is
    /// another.
    pub fn step(&mut self, zone: u32) -> Option<ZoneChanged> {
        if zone == self.told {
            return None;
        }
        let m = self.message(zone);
        self.told = zone;
        Some(m)
    }

    fn message(&self, zone: u32) -> ZoneChanged {
        ZoneChanged { old_zone_id: self.told as u16, new_zone_id: zone as u16 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zones(m: Option<ZoneChanged>) -> Option<(u16, u16)> {
        m.map(|m| (m.old_zone_id, m.new_zone_id))
    }

    #[test]
    fn a_change_of_zone_is_told_once_and_getting_control_back_tells_it_again() {
        let mut r = ZoneReport::default();
        assert_eq!(zones(r.given()), Some((0, 0)));
        assert_eq!(zones(r.step(1417)), Some((0, 1417)));
        assert_eq!(zones(r.step(1417)), None);
        // Control of a unit it had already: nothing.
        assert_eq!(zones(r.given()), None);
        // A teleport: revoked, given, then the new place (real-client capture of 2026-12-25).
        r.revoked();
        assert_eq!(zones(r.given()), Some((1417, 1417)));
        assert_eq!(zones(r.step(1415)), Some((1417, 1415)));
    }

    #[test]
    fn the_option_flags_are_the_console_variables() {
        let cvars = openstar_lua::new_console_variables();
        let flags = |c: &ConsoleVariables| option_flags(c);
        // 0x0b with the defaults, as the real client sends.
        assert_eq!((flags(&cvars).unknown_0, flags(&cvars).unknown_8), (0x0b, 0));
        cvars.borrow_mut().set("spell.disableAutoTargeting", CVar::Bool(true));
        cvars.borrow_mut().set("spell.holdToContinueCasting", CVar::Bool(false));
        cvars.borrow_mut().set("cmbtlog.disableOtherPlayers", CVar::Bool(true));
        cvars.borrow_mut().set("cmbtlog.disableDamage", CVar::Bool(true));
        cvars.borrow_mut().set("cmbtlog.disableDeath", CVar::Bool(true));
        assert_eq!(flags(&cvars), ClientOptionFlags { unknown_0: 0x07, unknown_4: true, unknown_8: 0x2004 });
    }
}
