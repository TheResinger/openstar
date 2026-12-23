//! The player asks to dash (`spec/rules/forced-movement.md` §3.4, `spec/protocol/0x00DE-Dash.md`): the client's tests
//! before an evade dash (`FUN_14039eff0`) or the dash that breaks a knockdown (`FUN_14039f600`), the request it sends
//! and the events it fires. How the dash then moves is `openstar_rules::dash`'s and the host's.
//!
//! - Under crowd control that stops moving only a knockdown can be dashed out of, and only once its wait is over
//!   ([`Units::knockdown_lockout_left_ms`]). A break that fails its cast check says nothing.
//! - An evade dash needs the ground. Its spell's cast check does not allow the ability queue, so any timer that holds
//!   the spell refuses it, with `SpellCastFailed` and `DashCastFail`; else `DashCastSuccess` is fired and 0x00DE sent.
//! - Both start the global cooldown of their spell (row 114, 250 ms), but for a break the queue covers.
//!
//! **PROVISIONAL**: the cast check is [`Units::cast_check`], with what that leaves out. A mount's and a spaceship's
//! dashes are not modelled. `Spell4VisualGroup` 4912 (`GameFormula` 508), which moves the camera (sequence 5437
//! `Cam_Dash_FWD`), does not play.

use openstar_rules::ability_queue::ALREADY_CASTING;
use openstar_rules::cc_state::CC_NO_MOVE;
use openstar_rules::dash::{Asked, Kind, CC_KNOCKDOWN};
use openstar_wire::{Dash, KnockdownBreak};

use crate::unit::{CcEntry, ClientRequest, Units};

impl Units {
    /// The player presses a dash key: which dash starts, if one does. `grounded`: they stand on ground that holds
    /// (`SetState` 0x100); `queue_max_ms` is `player.abilityQueueMax`. The caller sees that no dash or jump is under
    /// way and that the player's unit is theirs to move.
    pub fn ask_dash(&self, asked: Asked, grounded: bool, queue_max_ms: u32) -> Option<Kind> {
        let direction = asked.direction as u8;
        let player = self.player();
        if player.is_some_and(|p| self.has_cc_flag(p, CC_NO_MOVE)) {
            let down = player.is_some_and(|p| self.in_cc_state(p, CC_KNOCKDOWN));
            if !down || self.knockdown_lockout_left_ms() != 0 {
                return None;
            }
            let spell4_id = self.dash_spell(Kind::KnockdownBreak, asked)?;
            let check = self.cast_check(spell4_id, queue_max_ms);
            if let Some(reason) = check.failures.first() {
                log::debug!(target: "action_bar", "knockdown break {spell4_id}: refused here, reason {reason}");
                return None;
            }
            if !check.queued {
                self.start_global_cooldown(self.spell(spell4_id).starts_global_cooldown());
            }
            self.push_request(ClientRequest::KnockdownBreak(KnockdownBreak { direction }));
            return Some(Kind::KnockdownBreak);
        }
        if !grounded {
            return None;
        }
        let spell4_id = self.dash_spell(Kind::Evade, asked)?;
        let check = self.cast_check(spell4_id, 0);
        // A cast whose time is up but which has not ended counts too.
        let refused = check.failures.first().copied().or(check.queued.then_some(ALREADY_CASTING));
        if let Some(reason) = refused {
            log::debug!(target: "action_bar", "dash {spell4_id}: refused here, reason {reason}");
            self.cast_refused(spell4_id, reason);
            self.fire("DashCastFail", Vec::new());
            return None;
        }
        self.fire("DashCastSuccess", Vec::new());
        self.start_global_cooldown(self.spell(spell4_id).starts_global_cooldown());
        self.push_request(ClientRequest::Dash(Dash { direction }));
        Some(Kind::Evade)
    }

    /// The spell of a dash, `None` without one.
    fn dash_spell(&self, kind: Kind, asked: Asked) -> Option<u32> {
        let spell4_id = kind.spell(asked.direction, self.formulas());
        self.spells.get(spell4_id).map(|_| spell4_id)
    }

    /// A crowd-control state began on `unit` (`FUN_14045de60`, case 8): a knockdown of the player starts its wait
    /// again.
    pub(crate) fn note_knockdown(&self, unit: u32, entry: &CcEntry) {
        if entry.state != CC_KNOCKDOWN || Some(unit) != self.player() {
            return;
        }
        let casts = self.casts.borrow();
        let effect = casts.get(&entry.casting_id).and_then(|c| {
            let mut effects = c.targets.iter().filter(|t| t.unit == unit).flat_map(|t| &t.effects);
            effects.find(|e| e.instance_id == entry.instance_id).map(|e| e.effect_id)
        });
        let ms = self.knockdown_lockouts.ms(effect.unwrap_or(0), self.formulas());
        self.knockdown_lockout.set(Some((self.clock(), ms)));
    }

    /// The ms before the player may dash out of the last knockdown (the timer at unit `+0x4b8`), 0 when they may.
    pub fn knockdown_lockout_left_ms(&self) -> u32 {
        let left = |(since, ms): (u32, u32)| ms.saturating_sub(self.clock().wrapping_sub(since));
        self.knockdown_lockout.get().map_or(0, left)
    }
}
