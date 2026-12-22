//! The local player's death and resurrection state (`spec/rules/death-and-resurrection.md`): what the client keeps
//! in `CWorld + 0x1b48..0x1b88` from 0x01B3 PlayerControlState, 0x01AB ResurrectOptions, 0x015B
//! CasterResurrectedPlayer and 0x0555 InstanceSetBusy, what `GameLib.GetPlayerDeathState` (`FUN_14050e830`) reads
//! of it, the `ShowResurrectDialog` / `UpdateResurrectDialog` events that open the Death addon's window
//! (`FUN_140425850` / `FUN_140425910`), and the 0x015A ResurrectRequest `Unit:Resurrect` (`FUN_140659070`) sends.
//!
//! The client keeps its timers as wall-clock deadlines (`ms * 10000 + FILETIME`); here they run on the store's
//! millisecond clock. None of them expire with a message: the client only stops counting (`FUN_1403c9740`,
//! `FUN_1403c9800`, `FUN_1403c98c0`), and the server revives the player on its own.

use openstar_wire::{AnyMessage, PlayerControlState, ResurrectRequest};

use mlua::UserDataMethods;

use crate::cast::CombatEvent;
use crate::ui_event::EventArg;
use crate::unit::ClientRequest;
use crate::unit::{units, LuaUnit, Units};

/// `GameLib.RezType`: the bits of `rez_options_mask` / `option_flags` and the type a 0x015A asks for.
pub mod rez_type {
    pub const WAKE_HERE: u8 = 0x01;
    pub const HOLOCRYPT: u8 = 0x02;
    pub const SPELL_CASTER_LOCATION: u8 = 0x04;
    pub const EXIT_INSTANCE: u8 = 0x20;
    pub const WAKE_HERE_SERVICE_TOKEN: u8 = 0x40;
}

/// The `GameFormula.tbl` row whose `dataint0` is the Service Token price of waking here (`FUN_14050e830`, 0x523).
pub const SERVICE_TOKEN_REZ_COST_FORMULA: u32 = 1315;

/// `AccountItemLib.CodeEnumAccountCurrency.ServiceToken`: what waking here with Service Tokens is paid in.
pub const SERVICE_TOKENS: i32 = 9;

/// A countdown on the client clock.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Countdown {
    started_ms: u32,
    duration_ms: u32,
}

impl Countdown {
    fn remaining_ms(&self, clock: u32) -> u32 {
        self.duration_ms.saturating_sub(clock.wrapping_sub(self.started_ms))
    }
}

/// `CWorld + 0x1b48..0x1b88`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct DeathTracker {
    /// `+0x1b68`.
    is_dead: bool,
    /// `+0x1b6c`: the [`rez_type`] bits on offer.
    options: u8,
    /// `+0x1b70`: the credits (copper) waking here costs.
    rez_cost: u32,
    /// `+0x1b88`.
    has_caster_rez_request: bool,
    /// `+0x1b84` (0x0555).
    instance_busy: bool,
    /// `+0x1b48/50`, `+0x1b58/60`, `+0x1b78`.
    penalty: Countdown,
    wake_here: Countdown,
    force_rez: Countdown,
    /// `world + 0x6490` while dead: the unit the camera follows (the corpse or a ghost), when it is known.
    pub(crate) camera_unit: Option<u32>,
    /// The caster of the last 0x015B.
    caster: Option<u32>,
}

/// `tDeathState` (`FUN_14050e830`): the local player's death state, times in ms left.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeathState {
    /// `bIsDead`.
    pub is_dead: bool,
    /// `fDeathPenalty`: no choice is offered until it runs out.
    pub death_penalty_ms: u32,
    /// `fWakeHereCooldown`.
    pub wake_here_cooldown_ms: u32,
    /// `fForceRezTimer`: when the server will revive the player on its own.
    pub force_rez_ms: u32,
    /// The [`rez_type`] bits on offer (`bWakeHere`, `bHolocrypt`, `bAcceptCasterRez`, `bExitInstance`,
    /// `bWakeHereServiceToken`).
    pub options: u8,
    /// `monRezCost`, in copper.
    pub rez_cost: u32,
    /// `monRezServiceTokenCost`, in Service Tokens.
    pub service_token_cost: u32,
    /// `bHasCasterRezRequest`.
    pub has_caster_rez_request: bool,
    /// The caster of the pending offer, if the client has seen its 0x015B.
    pub caster: Option<u32>,
    /// 0x0555: a boss encounter is under way (not part of `tDeathState`).
    pub instance_busy: bool,
    /// The unit the camera follows while dead.
    pub camera_unit: Option<u32>,
}

impl DeathState {
    /// Whether `rez` (one [`rez_type`] bit) is on offer.
    pub fn offers(&self, rez: u8) -> bool {
        self.options & rez != 0
    }
}

impl Units {
    /// Applies `msg` if it is a death message; returns whether it was one.
    pub(crate) fn apply_death(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::PlayerControlState(m) => self.player_control_state(m),
            // World dispatcher (0x1403ee11c): nothing without the player's unit. The offer and the pending request
            // only; the timers are kept. Then, if that unit is dead (`player + 0x250`), `FUN_140425910`.
            AnyMessage::ResurrectOptions(m) => {
                if let Some(dead) = self.player().and_then(|id| self.get(id)).map(|u| u.dead) {
                    {
                        let mut d = self.death.borrow_mut();
                        d.options = m.option_flags;
                        d.has_caster_rez_request = m.unknown_4;
                    }
                    if dead {
                        self.fire_resurrect_dialog("UpdateResurrectDialog");
                    }
                }
            }
            // Inline at 0x1403ef871: a pending request; the rest of the message is not read.
            AnyMessage::CasterResurrectedPlayer(m) => {
                {
                    let mut d = self.death.borrow_mut();
                    d.has_caster_rez_request = true;
                    d.caster = Some(m.caster_unit_id);
                }
                self.events.borrow_mut().push(CombatEvent::ResurrectOffered { caster: m.caster_unit_id });
            }
            // 0x1403f1065.
            AnyMessage::InstanceSetBusy(m) => self.death.borrow_mut().instance_busy = m.is_busy,
            other => return self.apply_wallet(other),
        }
        true
    }

    /// 0x01B3 (`FUN_1403c1080`). The flags, options, cost and pending request are always taken; dying also binds
    /// the camera unit and starts the timers, which needs the player's unit, while coming back gives the camera
    /// back to the player and leaves the timers to run out. Both ways end in `FUN_140425850` (0x1403c1310), so
    /// `ShowResurrectDialog` also reports the revive: the Death addon closes its window on `bIsDead` false.
    fn player_control_state(&self, m: &PlayerControlState) {
        // The client stops short of the event (an assert) when it dies with no player unit.
        if self.take_control_state(m) {
            self.fire_resurrect_dialog("ShowResurrectDialog");
        }
    }

    /// What 0x01B3 stores; whether the handler reaches the event.
    fn take_control_state(&self, m: &PlayerControlState) -> bool {
        let clock = self.clock();
        let is_dead = m.control_flag != 0;
        let mut d = self.death.borrow_mut();
        d.is_dead = is_dead;
        d.options = m.unknown_10;
        d.rez_cost = m.unknown_4;
        d.has_caster_rez_request = m.unknown_14 != 0;
        if !is_dead {
            d.camera_unit = None;
            d.caster = None;
            return true;
        }
        // The client stops here (an assert) when it has no player unit.
        if self.player().is_none() {
            return false;
        }
        if self.get(m.unit_id).is_some() {
            d.camera_unit = Some(m.unit_id);
        }
        d.penalty = Countdown { started_ms: clock, duration_ms: m.delay_8_ms };
        d.wake_here = Countdown { started_ms: clock, duration_ms: m.delay_18_ms };
        d.force_rez = Countdown { started_ms: clock, duration_ms: m.delay_1c_ms };
        true
    }

    /// `FUN_140425850` (`ShowResurrectDialog`) and `FUN_140425910` (`UpdateResurrectDialog`): the event with
    /// `GameLib.GetPlayerDeathState`'s table ("T", `FUN_14050e830`), taken now.
    fn fire_resurrect_dialog(&self, event: &'static str) {
        let state = self.death_state();
        self.fire(event, vec![EventArg::DeathState(state)]);
    }

    /// 0x0919 type 29 (`world + 0x1b58/0x1b60`): the Wake Here cooldown restarts at `ms`.
    pub(crate) fn set_wake_here_cooldown(&self, ms: u32) {
        let clock = self.clock();
        self.death.borrow_mut().wake_here = Countdown { started_ms: clock, duration_ms: ms };
    }

    /// `world + 0x6490`: the unit the player controls, the corpse or ghost while dead, else the player.
    pub fn controlled_unit(&self) -> Option<u32> {
        self.death.borrow().camera_unit.or(self.player())
    }

    /// The death penalty's time left and full length in ms (`world + 0x1b50` / `+0x1b48`, `FUN_1403c9740`).
    pub(crate) fn death_penalty(&self) -> (u32, u32) {
        let p = self.death.borrow().penalty;
        (p.remaining_ms(self.clock()), p.duration_ms)
    }

    /// `GameLib.GetPlayerDeathState` (`FUN_14050e830`).
    pub fn death_state(&self) -> DeathState {
        let clock = self.clock();
        let d = self.death.borrow();
        DeathState {
            is_dead: d.is_dead,
            death_penalty_ms: d.penalty.remaining_ms(clock),
            wake_here_cooldown_ms: d.wake_here.remaining_ms(clock),
            force_rez_ms: d.force_rez.remaining_ms(clock),
            options: d.options,
            rez_cost: d.rez_cost,
            // A missing row reads as 0 (`FUN_140200220`).
            service_token_cost: self.formulas().int(SERVICE_TOKEN_REZ_COST_FORMULA, 0, 0),
            has_caster_rez_request: d.has_caster_rez_request,
            caster: d.caster,
            instance_busy: d.instance_busy,
            camera_unit: d.camera_unit,
        }
    }

    /// `Unit:Resurrect(eType, nValue)` (`FUN_140659070`) on the local player: a 0x015A for a known player unit.
    /// `WakeHereServiceToken` is refused here, as the client sends it only from its confirm button
    /// (`FUN_140520f80`); see [`Units::resurrect_with_service_tokens`]. Neither checks the offer: the server does.
    pub fn resurrect(&self, rez: u8, value: u32) -> Option<ResurrectRequest> {
        if rez == rez_type::WAKE_HERE_SERVICE_TOKEN {
            return None;
        }
        self.resurrect_request(rez, value)
    }

    /// The Service Token wake-up the confirm button sends (`FUN_140520f80`, [`crate::confirm`]): 0x015A with type
    /// 0x40 and value 0, only when the account holds the price ([`DeathState::service_token_cost`]).
    pub fn resurrect_with_service_tokens(&self) -> Option<ResurrectRequest> {
        let cost = self.death_state().service_token_cost;
        if self.wallet().account_currency(SERVICE_TOKENS) < u64::from(cost) {
            return None;
        }
        self.resurrect_request(rez_type::WAKE_HERE_SERVICE_TOKEN, 0)
    }

    fn resurrect_request(&self, rez: u8, value: u32) -> Option<ResurrectRequest> {
        let unit_id = self.player()?;
        self.get(unit_id)?;
        Some(request(unit_id, rez, value))
    }
}

/// A 0x015A: the type travels in 7 bits.
fn request(unit_id: u32, rez: u8, value: u32) -> ResurrectRequest {
    ResurrectRequest { unit_id, rez_type: rez & 0x7f, value }
}

/// `Unit:Resurrect(eType, nValue)` (`FUN_140659070`): for any unit the client knows, sends 0x015A with that unit's
/// id, unless the type is `WakeHereServiceToken`. The arguments are read as integers (`FUN_1400f26a0`); the
/// request is queued for the host ([`Units::drain_requests`]).
pub(crate) fn add_death_methods<M: UserDataMethods<LuaUnit>>(m: &mut M) {
    m.add_method("Resurrect", |lua, this, (rez, value): (Option<f64>, Option<f64>)| {
        let Some(units) = units(lua) else { return Err(mlua::Error::runtime("invalid unit")) };
        if units.get(this.0).is_none() {
            return Err(mlua::Error::runtime("invalid unit"));
        }
        let rez = rez.unwrap_or(0.0) as i64;
        if rez != i64::from(rez_type::WAKE_HERE_SERVICE_TOKEN) {
            let value = value.unwrap_or(0.0) as i64 as u32;
            units.push_request(ClientRequest::Resurrect(request(this.0, rez as u8, value)));
        }
        Ok(())
    });
}
