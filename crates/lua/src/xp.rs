//! The local player's experience and Elder Points (`world + 0x1678..+0x1690`, `spec/rules/experience.md` §1) and
//! the globals that read them: `GetXp`, `GetXpToCurrentLevel`, `GetXpToNextLevel`, `GetXpPercentToNextLevel`,
//! `GetRestXp`, `GetRestXpKillCreaturePool`, `GetElderPoints` and `GetPeriodicElderPoints`.
//!
//! - 0x025E CharacterInitialize sets the totals (`+0x90` XP, `+0x94` rest XP, `+0x9c` / `+0xa0` Elder Points) and
//!   recomputes the level progress.
//! - 0x01AC ExperienceGained (`FUN_1403c8760`) adds its total, takes its rested part from the pool, recomputes and
//!   announces it. What is left of the total without the rested and the bonus part fires `ChannelUpdate_Progress(2, {
//!   nGain })` (`FUN_1404283d0`, the chat's line) and `ExperienceGained(eReason, unit, strText, 0, nAmount)` (`"iUSii"`,
//!   the floater), the text being the reason's ([`reason_text`]) with the amount as `$1n`; the bonus part
//!   `ChannelUpdate_Progress(6, ..)`; the rested part `ChannelUpdate_Progress(3, ..)` and `ExperienceGained` with reason 16.
//!   The voice lines of the texts (`LocalizedText.soundEventId`) are not played.
//! - 0x01A4 ElderPointsGained sets both Elder Point totals and fires `ElderPointsGained(base, rested)`.
//!
//! The level progress (`FUN_1403c6d80`) finds the level the XP reaches in `XpPerLevel.tbl` (`FUN_140029820`) and
//! fires `UI_XPChanged(xp, levelStart, toNext, restXp)`.

use openstar_wire::{AnyMessage, PlayerLevelUpBroadcastRequest};

use crate::ui_event::EventArg;
use crate::unit::{ClientRequest, Units};

/// `GameLib.ChannelUpdateProgressType` values `FUN_1403c8760` uses.
const PROGRESS_XP: u32 = 2;
const PROGRESS_RESTED_XP: u32 = 3;
const PROGRESS_BONUS_XP: u32 = 6;
/// The reason of rested XP.
const REASON_RESTED: u32 = 16;

/// The `LocalizedText` of an XP reason (the switch at `0x1403c881b`).
pub fn reason_text(reason: u32) -> u32 {
    match reason {
        2 => 0x9345,
        3 => 0x9346,
        4 => 0x9347,
        6 => 0xa17a,
        7 => 0xce94,
        REASON_RESTED => 0x3ffcb,
        _ => 0x9348,
    }
}

/// How long after a level-up `PlayerLevelChange` fires (`FUN_14045edd0`).
const LEVEL_UP_DELAY_MS: u32 = 2000;

/// `GameFormula` row whose `dataint0` is the level cap (`0x91`, 1 without the row).
const LEVEL_CAP_FORMULA: u32 = 145;
/// `GameFormula` row whose `datafloat0` is the rested kill bonus (`0x155`, `FUN_14050cbf0`).
const REST_BONUS_FORMULA: u32 = 341;

/// `world + 0x1678..+0x1690`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Experience {
    /// `+0x1678`: the cumulative XP.
    pub xp: u32,
    /// `+0x167c`: the current level's `minXpForLevel`.
    pub level_start: u32,
    /// `+0x1680`: XP from the current level to the next, `0xffffffff` at the cap.
    pub to_next: u32,
    /// `+0x1684`: the fraction of the way to the next level.
    pub percent: f32,
    /// `+0x1688`: the rested XP pool.
    pub rest_xp: i32,
    /// `+0x168c` / `+0x1690`.
    pub elder_points: i32,
    pub periodic_elder_points: i32,
}

/// The XP state and the `XpPerLevel.tbl` rows it is measured against.
#[derive(Debug, Clone, Default)]
pub(crate) struct XpTracker {
    pub(crate) state: Experience,
    /// `XpPerLevel.tbl` in row order: (`ID`, `minXpForLevel`).
    pub(crate) levels: Vec<(u32, u32)>,
    /// `XpPerLevel.abilityPointsPerLevel` by `ID`, which prerequisite type 224 asks (`prerequisite.rs`).
    pub(crate) ability_points: std::collections::HashMap<u32, u32>,
    /// `world + 0x1b40`: the character's item proficiencies, 0x025E's `+0x98` (`ItemProficiency.bitMask` bits).
    pub(crate) proficiencies: u32,
}

impl XpTracker {
    fn by_id(&self, id: u32) -> Option<u32> {
        self.levels.iter().find(|&&(i, _)| i == id).map(|&(_, min)| min)
    }

    /// `FUN_140029820`: the `ID` of the row a binary search over rows `0..=cap` ends on, the last whose
    /// `minXpForLevel` is at most `xp`; `Err` when the rows are missing or `xp` is outside them.
    fn level_of(&self, cap: u32, xp: u32) -> Result<u32, ()> {
        let row = |i: u32| self.levels.get(i as usize).copied();
        let (Some(first), Some(last)) = (row(0), row(cap)) else { return Err(()) };
        let xp = xp as i32;
        if xp < first.1 as i32 || (last.1 as i32) < xp {
            return Err(());
        }
        let (mut lo, mut hi) = (0u32, cap);
        let mut span = cap;
        while span > 1 {
            let mid = (hi + lo) >> 1;
            let Some(r) = row(mid) else { return Err(()) };
            let next = if r.1 as i32 <= xp {
                lo = mid;
                hi
            } else {
                mid
            };
            hi = next;
            span = next - lo;
        }
        row(lo).map(|r| r.0).ok_or(())
    }
}

impl Units {
    /// Sets the `XpPerLevel.tbl` rows, in row order: (`ID`, `minXpForLevel`).
    pub fn with_xp_levels(self, rows: Vec<(u32, u32)>) -> Units {
        self.xp.borrow_mut().levels = rows;
        self
    }

    /// Sets `XpPerLevel.abilityPointsPerLevel` by `ID`.
    pub fn with_level_ability_points(self, rows: std::collections::HashMap<u32, u32>) -> Units {
        self.xp.borrow_mut().ability_points = rows;
        self
    }

    /// The XP state (`world + 0x1678..`).
    pub fn experience(&self) -> Experience {
        self.xp.borrow().state
    }

    /// `FUN_1403c6d80`: recomputes the level progress from the XP and fires `UI_XPChanged`. A failed lookup
    /// (no rows, XP outside the table) changes nothing, as the client only logs it.
    fn recompute_xp(&self) {
        let cap = self.formulas().int(LEVEL_CAP_FORMULA, 0, 1);
        let fired = {
            let mut x = self.xp.borrow_mut();
            let Ok(level) = x.level_of(cap, x.state.xp) else { return };
            let Some(start) = x.by_id(level) else { return };
            x.state.level_start = start;
            if level == cap {
                x.state.percent = 0.0;
                x.state.to_next = u32::MAX;
            } else {
                let Some(next) = x.by_id(level + 1) else { return };
                x.state.to_next = next.wrapping_sub(start);
                if start < next {
                    x.state.percent = x.state.xp.wrapping_sub(start) as i32 as f32 / next.wrapping_sub(start) as f32;
                }
            }
            x.state
        };
        self.fire(
            "UI_XPChanged",
            vec![
                EventArg::Int(fired.xp as i32 as i64),
                EventArg::Int(fired.level_start as i32 as i64),
                EventArg::Int(fired.to_next as i32 as i64),
                EventArg::Int(fired.rest_xp.into()),
            ],
        );
    }

    /// 0x025E's XP fields (`unknown_90_to_a0`: XP, rest XP, the item proficiency mask, Elder Points, periodic
    /// Elder Points).
    pub(crate) fn set_initial_xp(&self, fields: &[u32; 5]) {
        {
            let mut x = self.xp.borrow_mut();
            x.state.xp = fields[0];
            x.state.rest_xp = fields[1] as i32;
            x.proficiencies = fields[2];
            x.state.elder_points = fields[3] as i32;
            x.state.periodic_elder_points = fields[4] as i32;
        }
        self.recompute_xp();
    }

    /// The character's item proficiency mask (`world + 0x1b40`), which `FUN_1403ca2b0` tests an
    /// `ItemProficiency` row's `bitMask` against.
    pub fn item_proficiencies(&self) -> u32 {
        self.xp.borrow().proficiencies
    }

    /// `FUN_1404283d0`: `ChannelUpdate_Progress(eType, { nGain })`.
    fn progress_gained(&self, kind: u32, gain: u32) {
        let fields = EventArg::Table(vec![("nGain", EventArg::Int((gain as i32).into()))]);
        self.fire("ChannelUpdate_Progress", vec![EventArg::Int(kind.into()), fields]);
    }

    /// `ExperienceGained` for `amount` of XP `reason` gave over `unit`.
    fn experience_gained(&self, reason: u32, unit: u32, amount: u32) {
        let amount = amount as i32;
        let text = self.dialog_text(reason_text(reason));
        let text = self.format_text(&text, &[("xp", amount.to_string())]);
        self.fire(
            "ExperienceGained",
            vec![
                EventArg::Int(reason.into()),
                self.unit_arg(unit),
                EventArg::Str(text),
                EventArg::Int(0),
                EventArg::Int(amount.into()),
            ],
        );
    }

    /// 0x01AC and 0x01A4.
    pub(crate) fn apply_xp(&self, msg: &AnyMessage) -> bool {
        match msg {
            AnyMessage::ExperienceGained(m) => {
                if m.total_xp == 0 && m.rested_xp == 0 {
                    return true;
                }
                {
                    let mut x = self.xp.borrow_mut();
                    x.state.xp = x.state.xp.wrapping_add(m.total_xp);
                    x.state.rest_xp = x.state.rest_xp.wrapping_sub(m.rested_xp as i32);
                }
                self.recompute_xp();
                if m.total_xp == 0 {
                    return true;
                }
                let base = m.total_xp.wrapping_sub(m.bonus_xp).wrapping_sub(m.rested_xp);
                if base != 0 {
                    self.progress_gained(PROGRESS_XP, base);
                    self.experience_gained(m.reason, m.unit_id, base);
                }
                if m.bonus_xp != 0 {
                    self.progress_gained(PROGRESS_BONUS_XP, m.bonus_xp);
                }
                if m.rested_xp != 0 {
                    self.progress_gained(PROGRESS_RESTED_XP, m.rested_xp);
                    self.experience_gained(REASON_RESTED, m.unit_id, m.rested_xp);
                }
            }
            AnyMessage::ElderPointsGained(m) => {
                {
                    let mut x = self.xp.borrow_mut();
                    x.state.elder_points = m.current_elder_points as i32;
                    x.state.periodic_elder_points = m.periodic_elder_points as i32;
                }
                let base = m.total_ep_gained.wrapping_sub(m.rested_ep_gained).wrapping_sub(m.bonus_ep_gained);
                self.fire(
                    "ElderPointsGained",
                    vec![EventArg::Int(base as i32 as i64), EventArg::Int(m.rested_ep_gained as i32 as i64)],
                );
            }
            other => return self.apply_reward_properties(other),
        }
        true
    }

    /// The local player's level changed (0x0938 stat 10, `FUN_14045edd0`): a decrease announces it at once, an
    /// increase [`LEVEL_UP_DELAY_MS`] later. **PROVISIONAL**: a further change while that runs replaces it.
    pub(crate) fn level_changed(&self, old: u32, level: u32) {
        if level > old {
            self.level_change.set(Some((level, self.clock())));
        } else if level < old {
            self.level_change.set(None);
            self.announce_level(level);
        }
    }

    /// Announces the level-up whose delay has passed.
    pub(crate) fn expire_level_change(&self) {
        if let Some((level, since)) = self.level_change.get() {
            if self.clock().wrapping_sub(since) >= LEVEL_UP_DELAY_MS {
                self.level_change.set(None);
                self.announce_level(level);
            }
        }
    }

    /// `PlayerLevelChange(nLevel, nAttributePoints, nAbilityPoints)` with the level's `XpPerLevel.tbl` row, and the
    /// 0x07A5 PlayerLevelUpBroadcastRequest the client queues after it. **PROVISIONAL**: `attributePointsPerLevel`,
    /// 0 in every row, is not loaded.
    fn announce_level(&self, level: u32) {
        let points = self.xp.borrow().ability_points.get(&level).copied().unwrap_or(0);
        self.fire("PlayerLevelChange", vec![EventArg::Int(level.into()), EventArg::Int(0), EventArg::Int(points.into())]);
        self.push_request(ClientRequest::PlayerLevelUpBroadcast(PlayerLevelUpBroadcastRequest { level }));
    }

    /// `GetRestXpKillCreaturePool` (`FUN_14050cbf0`): the rest pool times `1 / b + 1`, `b` being
    /// `GameFormula[341].datafloat0` (the `1 / b` part is 0 when `b` is not above 0).
    pub fn rest_xp_kill_pool(&self) -> i32 {
        let b = self.formulas().float(REST_BONUS_FORMULA, 0, 0.0);
        let inv = if b > 0.0 { 1.0 / b } else { 0.0 };
        (self.experience().rest_xp as u32 as f32 * (inv + 1.0)) as i32
    }
}

/// The XP global named `name`, if it is one.
pub(crate) fn global(lua: &mlua::Lua, name: &str) -> mlua::Result<Option<mlua::Function>> {
    use crate::unit::units;
    let read = |f: fn(&Units) -> f64| lua.create_function(move |lua, ()| Ok(units(lua).map_or(0.0, |u| f(&u))));
    let f = match name {
        // 0x14050cac0 / 0x14050cb40 / 0x14050cb00: `+0x1678`, `+0x167c`, `+0x1680` as unsigned numbers.
        "GetXp" => read(|u| u.experience().xp.into())?,
        "GetXpToCurrentLevel" => read(|u| u.experience().level_start.into())?,
        "GetXpToNextLevel" => read(|u| u.experience().to_next.into())?,
        // 0x14050cb80: `+0x1684` times 100.
        "GetXpPercentToNextLevel" => read(|u| f64::from(u.experience().percent * 100.0))?,
        // 0x14050cbc0 / 0x14050cbf0.
        "GetRestXp" => read(|u| u.experience().rest_xp.into())?,
        "GetRestXpKillCreaturePool" => read(|u| u.rest_xp_kill_pool().into())?,
        // 0x14050ccb0 / 0x14050cce0.
        "GetElderPoints" => read(|u| u.experience().elder_points.into())?,
        "GetPeriodicElderPoints" => read(|u| u.experience().periodic_elder_points.into())?,
        _ => return Ok(None),
    };
    Ok(Some(f))
}
