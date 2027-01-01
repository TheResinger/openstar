//! The challenge manager (`CChallengeManager`, `DAT_140c65948`): the challenges' live state from 0x00C7
//! ChallengeStateList, the active challenge per type, `ChallengesLib.GetActiveChallengeList` and the
//! `Game.Challenges` object (`spec/rules/challenges.md`, `spec/protocol/0x00C7-ChallengeStateList.md`).
//!
//! 0x00C7 (`FUN_14048ded0`) adds or overwrites each entry by `challenge_id` (`mgr + 0x30`), whether or not
//! `Challenge.tbl` has the row, and fires `ChallengeTimeUpdated(id)`. Then, by the entry's `challenge_type` slot
//! (`mgr + 0x68 + 8 * type`): when the slot already holds this challenge, a stopped one (`is_activated == 0`)
//! empties it and a running one fires `ChallengeUpdated(id)`; when it holds another, a running challenge takes the
//! slot and fires `ChallengeUpdated(id)`.
//!
//! `GetActiveChallengeList` (`FUN_1407109c0`) is `{ [id] = Game.Challenges }` for each entry with a `Challenge.tbl`
//! row that is running or whose start area the player is in (`+0x30` or `+0x2c`).
//!
//! The remaining times (`+0x3c` / `+0x44` / `+0x4c`) become deadlines on the client clock on receipt; `GetTimer`
//! counts down to them. An id's first entry also copies its tier goals (`+0x54..`) over its definition's
//! (`CChallengeDef + 0x2c..`, as many as the definition has tiers) and records its `current_tier` as the display
//! tier (`FUN_14048dde0(mgr, id, +0x20)`, `mgr + 0xd0`, for a challenge with a definition and a tier below 4).
//!
//! A first entry with a `completion_count` above 0, and the running entry stopping with a `completion_count` of 1,
//! count a challenge in its zone (`FUN_1404cf010(2, def worldZoneId, fire)`, `zone_completion`; the event only for
//! the second).
//!
//! The requests: `ActivateChallenge(nId)` (`FUN_140710c10`) and `AbandonChallenge(nId)` (`FUN_140710d60`) read the
//! id as an integer from the top of the stack (`FUN_1400f26a0(L, -1, 0)`, 0 when absent) and send 0x00C5
//! ChallengeActionRequest `{ challenge_id, action, aux_param: 0 }` (`FUN_1403f4900`, 0x038C selector 3,
//! `spec/protocol/0x00C5-ChallengeActionRequest.md`) with action 1 / 2. Activating first needs a player unit that is
//! not dead (`unit + 0x250` / `+0x254`, both set together by `FUN_14045ec90`, kept as `UnitState::dead`); otherwise
//! it raises generic error 0x39 (`FUN_1403cc530(world, 0x39)`): `GenericError(57, text 0x7F1F8)`, sending nothing.
//! Abandoning checks nothing. Neither returns anything.
//!
//! `GetRewardTrackPoints(eType)` (`FUN_140711110`): `FUN_14079d2f0(type)`, `GameFormula` row 1268's `dataint0` ..
//! `dataint04` for types 0..4 (0 for any other type or a missing row), times the `(4, 3)` reward property
//! (`FUN_1403ac060`, 1.0 when absent), in f32 and truncated (`cvttss2si`) to an unsigned integer.
//!
//! `ShowHintArrow(nId)` (`FUN_140710ec0` -> `FUN_14048d680`): with a controlled unit (world `+0x6490`) it clears the
//! current arrow (`FUN_14048d7a0`), looks up the challenge's target (`FUN_14048d940`) and spawns
//! [`crate::world_state::EXPLORER_ARROW_MODEL`] or [`crate::world_state::DESTINATION_ARROW_MODEL`] there. Kept as
//! [`Challenges::hint_arrow`], the challenge id, for the host to draw. **PROVISIONAL:** which of the two arrows is
//! chosen, what happens when the target lookup finds nothing, and the arrow's later updates are not modelled;
//! nothing draws it yet.
//!
//! `GetTimeRemaining`, `AcceptSharedChallenge` / `RejectSharedChallenge` (0x00C5 actions 14 / 15) and
//! `GetRewardTrackInfo` are documented on their functions below.
//!
//! 0x00C6 ChallengeEventNotify (`FUN_14048e2b0`) tells what happened to a challenge: [`Units::challenge_event`].
//!
//! 0x00A9 ChallengeSharedPrompt (`FUN_14048f960`) fires `ChallengeShared(idChallenge, unitSharer, nSeconds)` (`"iUi"`),
//! the last `GameFormula` 0x416's `dataint0` in seconds; 0x00AA ChallengeShareTimedOut
//! `ChallengeShareTimedOut(idChallenge)`.
//!
//! **PROVISIONAL / not built:** the display tier's changes by the shared-challenge offers, and what
//! `ShowAbandonChallenge`'s function (`FUN_14048db10`) does beyond the event ([`Units::show_abandon_challenge`]).

use std::collections::{BTreeMap, BTreeSet};

use mlua::{Lua, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{AnyMessage, ChallengeActionRequest, ChallengeEntry, ChallengeEventNotify};

use crate::module::ApiModule;
use crate::reward_track::LuaRewardTrack;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};
use crate::weasel::Arg;

/// The tiers' names, which the manager keeps (`mgr + 0xe8`, `FUN_14048cb50`).
const TIER_TEXTS: [u32; 3] = [0x238ae, 0x238af, 0x238b0];
/// The texts of 0x00C6's events (`FUN_14048e2b0`), some with the challenge or the tier as `$1n`.
const FAILED_TEXT: u32 = 0x238de;
const COMPLETED_TEXT: u32 = 0x238e0;
const TIME_OUT_TEXT: u32 = 0x238b1;
const TIME_OUT_TIER_TEXT: u32 = 0x2fd92;
const LEFT_FAILED_TEXT: u32 = 0x24cba;
const COOLDOWN_TEXT: u32 = 0x24361;
const RESTRICTION_TEXT: u32 = 0x2437a;
const LEFT_AREA_TEXT: u32 = 0x2437b;
const RAID_TEXT: u32 = 0xa2dde;
const RAID_TIER_TEXT: u32 = 0xa2de1;
/// "Do you want to abandon $n?", without and with a tier's rewards earned.
const ABANDON_TEXT: u32 = 0x238d8;

/// Every text above, for the host to load.
pub const CHALLENGE_TEXTS: [u32; 14] = [
    TIER_TEXTS[0], TIER_TEXTS[1], TIER_TEXTS[2], FAILED_TEXT, COMPLETED_TEXT, TIME_OUT_TEXT, TIME_OUT_TIER_TEXT,
    LEFT_FAILED_TEXT, COOLDOWN_TEXT, RESTRICTION_TEXT, LEFT_AREA_TEXT, RAID_TEXT, RAID_TIER_TEXT,
    ABANDON_TEXT,
];

/// The tutorials 0x00C6 raises: a challenge unlocked, and one completed or ended with a tier.
const TUTORIAL_UNLOCKED: u32 = 0x44;
const TUTORIAL_COMPLETED: u32 = 0x46;

/// 0x00C5's `action` for `ActivateChallenge`.
pub const ACTION_ACTIVATE: u8 = 1;
/// 0x00C5's `action` for `AbandonChallenge`.
pub const ACTION_ABANDON: u8 = 2;
/// 0x00C5's `action` for `AcceptSharedChallenge` (`FUN_140711ea0`).
pub const ACTION_ACCEPT_SHARED: u8 = 14;
/// 0x00C5's `action` for `RejectSharedChallenge` (`FUN_140711f10`).
pub const ACTION_REJECT_SHARED: u8 = 15;

/// `GameLib.CodeEnumGenericError` 0x39, raised by `ActivateChallenge` with no living player (`FUN_140710c10`).
const ACTIVATE_DEAD_ERROR: u32 = 0x39;

/// The `GameFormula.tbl` row whose `dataint0` .. `dataint04` are the reward track points per type (`FUN_14079d2f0`).
pub const REWARD_TRACK_POINTS_FORMULA: u32 = 1268;
/// The `GameFormula.tbl` row whose `dataint0` is how long a shared challenge may be taken, in ms (`FUN_14048f960`).
const SHARE_TIMEOUT_FORMULA: u32 = 0x416;
/// The reward property `(property_id, object_id)` that scales them (`FUN_140711110`).
pub const REWARD_TRACK_POINTS_PROPERTY: (u32, u32) = (4, 3);

/// A challenge definition (`CChallengeDef`, built from a `Challenge.tbl` row by `FUN_14048cb50`), the fields the
/// built natives read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeDef {
    /// `+0x04`: `challengeTypeEnum`.
    pub kind: u32,
    /// `+0x08`: `target`, a `TargetGroup.tbl` id for the types 0 and 7.
    pub target: u32,
    /// `+0x54`: `targetGroupIdRewardPane`, 0 for none.
    pub reward_group: u32,
    /// `+0x0c`: `challengeFlags`.
    pub flags: u32,
    /// `+0x14`: `rewardTrackId`, 0 for none.
    pub reward_track: u32,
    /// `+0x18`: `completionCount`, -1 for unlimited.
    pub completion_total: i32,
    /// `+0x1c`: `worldZoneIdRestriction`.
    pub restriction_zone: u32,
    /// `+0x20`: `triggerVolume2IdRestriction`.
    pub trigger_volume: u32,
    /// `+0x24`: `worldLocation2IdStartLocation`.
    pub start_location: u32,
    /// `+0x3c`: `worldLocation2IdIndicator`.
    pub indicator: u32,
    /// `+0x58` / `+0x5c`: `questDirectionIdActive` / `questDirectionIdInactive`.
    pub quest_directions: [u32; 2],
    /// `+0x38`: `worldZoneId`.
    pub zone: u32,
    /// `+0x2c..`: the `count` of each `challengeTierId00..02` row, up to the first that `ChallengeTier.tbl` lacks.
    pub tier_counts: Vec<u32>,
    /// `+0x44`: `localizedTextIdName`'s text.
    pub name: String,
    /// `+0x48`: `localizedTextIdProgress`'s text, empty for none.
    pub description: String,
    /// `+0x4c`: `localizedTextIdAreaRestriction`'s text, empty for none.
    pub area_restriction: String,
    /// `+0x50`: `localizedTextIdLocation`'s text, empty for none.
    pub location_name: String,
}

/// `Challenge.tbl` / `ChallengeTier.tbl`, as far as the built natives read them.
#[derive(Debug, Clone, Default)]
pub struct ChallengeTables {
    /// By `ID`: the rows whose `challengeTierId00` is a `ChallengeTier.tbl` row (`FUN_14048cb50` drops the others).
    pub defs: BTreeMap<u32, ChallengeDef>,
}

/// The challenges' live state and the running one per type.
#[derive(Debug, Clone, Default)]
pub struct Challenges {
    entries: BTreeMap<u32, ChallengeEntry>,
    /// The display tier by id (`mgr + 0xd0`).
    display_tiers: BTreeMap<u32, u32>,
    /// The tier goals the first entry of an id copied over its definition's (`CChallengeDef + 0x2c..`).
    tier_goals: BTreeMap<u32, Vec<u32>>,
    /// The reward track by `WorldZone.tbl` id (`mgr + 0x48`), see [`Challenges::zone_track`].
    zone_tracks: BTreeMap<u32, u32>,
    /// By wire `challenge_type` (4 bits).
    active: [Option<u32>; 16],
    /// The challenge whose hint arrow `ShowHintArrow` last showed.
    hint_arrow: Option<u32>,
}

impl Challenges {
    /// The `RewardTrack.tbl` id the manager's zone map (`mgr + 0x48`, a `map<u32, u32>`) names for a zone.
    ///
    /// `FUN_14048d200` fills the map from the entries: each one's definition's `worldZoneId` and `rewardTrackId`. It
    /// is cleared with the entries when the world changes (`FUN_14048d060`). **PROVISIONAL**: that a new entry of
    /// 0x00C7 has it filled again; one adds its zone here. In build 16042 a zone's challenges all name the same track,
    /// so which of them writes last does not matter.
    pub fn zone_track(&self, zone: u32) -> Option<u32> {
        self.zone_tracks.get(&zone).copied()
    }

    /// The live entry of challenge `id`.
    pub fn get(&self, id: u32) -> Option<&ChallengeEntry> {
        self.entries.get(&id)
    }

    /// The running challenge in slot `kind`.
    pub fn active(&self, kind: usize) -> Option<u32> {
        self.active.get(kind).copied().flatten()
    }

    /// The challenge `ShowHintArrow` last showed the hint arrow of (`FUN_14048d680`), for the host to draw.
    pub fn hint_arrow(&self) -> Option<u32> {
        self.hint_arrow
    }

    /// The display tier of challenge `id` (`mgr + 0xd0`), 0 when none is recorded.
    pub fn display_tier(&self, id: u32) -> u32 {
        self.display_tiers.get(&id).copied().unwrap_or(0)
    }

    /// The tier goals of challenge `id` (`CChallengeDef + 0x2c..`): its first entry's, else its definition's.
    pub fn tier_goals(&self, id: u32, def: &ChallengeDef) -> Vec<u32> {
        self.tier_goals.get(&id).cloned().unwrap_or_else(|| def.tier_counts.clone())
    }
}

/// `FUN_14048f880`: whether the challenge counts in percent, a Combat challenge (`challengeTypeEnum` 0) without
/// flags 0x40 / 0x100 whose entry's `total_count` is above 1.
fn shows_percent(def: &ChallengeDef, e: &ChallengeEntry) -> bool {
    def.kind == 0 && def.flags & 0x140 == 0 && e.total_count > 1
}

/// `FUN_14048f9f0`: the percent through the current tier, from the entry's overall percent (`+0x1c`), its total
/// (`+0x18`) and its tier goals (`+0x54..`): the goals of the current tier and of the last of the definition's
/// tiers. Clamped to 0..=1 (NaN to 0), then truncated to a whole percent, as the client's float arithmetic does.
fn tier_percent(tiers: usize, e: &ChallengeEntry) -> i32 {
    let goal = |tier: usize| if tier == 0 { 0 } else { e.tier_goal_counts.get(tier - 1).copied().unwrap_or(0) };
    let scale = 1.0 / goal(tiers) as f32;
    let base = goal(e.current_tier as usize) as f32 * scale;
    let f = (e.progress_or_checklist_bits as f32 * 0.01 - base) / (e.total_count as f32 * scale - base);
    let f = if 1.0 <= f { 1.0 } else if 0.0 <= f { f } else { 0.0 };
    (f * 100.0) as i32
}

/// How far a challenge's entry is and how many it takes: in percent, but the time-tiered count, of 100, or in number.
fn counts(def: &ChallengeDef, e: &ChallengeEntry) -> (i32, i32) {
    match shows_percent(def, e) {
        false => (e.current_count as i32, e.total_count as i32),
        true if def.flags & 0x8 != 0 => (e.progress_or_checklist_bits as i32, 100),
        true => (tier_percent(def.tier_counts.len(), e), 100),
    }
}

/// A challenge a unit counts for, as `Unit:GetRewardInfo` lists it.
pub(crate) struct ChallengeReward {
    pub id: u32,
    pub name: String,
    pub completed: i32,
    pub needed: i32,
    pub activated: bool,
}

impl Units {
    /// The challenges `unit` counts for, by id, as `Unit:GetRewardInfo` (`FUN_140655100`) works them out: every one there is an
    /// entry for, running or not, but none in a raid group. A Combat one (type 0) counts units of its target group, or any
    /// without one; a ChecklistActivate one (7) those too, unless the entry has the unit's bit already (`FUN_14048d610`);
    /// every other type those of its reward pane's group, and nothing without one. A time-tiered one that counts in
    /// percent has neither count (**PROVISIONAL**: 0 of 0, as the function leaves them).
    pub(crate) fn challenges_after(&self, unit: u32) -> Vec<ChallengeReward> {
        let raid = self.groups().primary.as_ref().is_some_and(|g| g.flags & crate::group::FLAG_RAID != 0);
        let Some(index) = self.get(unit).map(|u| u.checklist_index).filter(|_| !raid) else { return Vec::new() };
        let after = |e: &ChallengeEntry, def: &ChallengeDef| match u32::from(e.challenge_type) {
            0 => def.target == 0 || self.in_target_group(unit, def.target),
            7 => {
                (def.target == 0 || self.in_target_group(unit, def.target))
                    && e.progress_or_checklist_bits >> (index & 0x1f) & 1 == 0
            }
            _ => def.reward_group != 0 && self.in_target_group(unit, def.reward_group),
        };
        let held = self.challenges();
        let listed = held.entries.iter().filter_map(|(&id, e)| {
            let def = self.challenge_tables.defs.get(&id).filter(|def| after(e, def))?;
            let timed = shows_percent(def, e) && def.flags & 0x8 != 0;
            let (completed, needed) = if timed { (0, 0) } else { counts(def, e) };
            Some(ChallengeReward { id, name: def.name.clone(), completed, needed, activated: e.is_activated })
        });
        listed.collect()
    }

    /// Sets the `Challenge.tbl` rows the challenge objects read.
    pub fn with_challenge_tables(mut self, tables: ChallengeTables) -> Units {
        self.challenge_tables = tables;
        self
    }

    /// The challenges' live state.
    pub fn challenges(&self) -> std::cell::Ref<'_, Challenges> {
        self.challenges.borrow()
    }

    /// Applies 0x00C7; returns whether `msg` was it.
    pub(crate) fn apply_challenge(&self, msg: &AnyMessage) -> bool {
        let m = match msg {
            AnyMessage::ChallengeStateList(m) => m,
            AnyMessage::ChallengeEventNotify(m) => {
                self.challenge_event(m);
                return true;
            }
            AnyMessage::ChallengeSharedPrompt(m) => {
                let seconds = self.formulas().int(SHARE_TIMEOUT_FORMULA, 0, 30_000) / 1000;
                let args = vec![
                    EventArg::Int(m.challenge_id.into()),
                    self.unit_arg(m.sharer_unit_id),
                    EventArg::Int(seconds.into()),
                ];
                self.fire("ChallengeShared", args);
                return true;
            }
            AnyMessage::ChallengeShareTimedOut(m) => {
                self.fire("ChallengeShareTimedOut", vec![EventArg::Int(m.challenge_id.into())]);
                return true;
            }
            _ => return self.apply_primal_matrix(msg),
        };
        let now = self.clock();
        for e in &m.entries {
            let id = u32::from(e.challenge_id);
            let slot = usize::from(e.challenge_type);
            // The three remaining times become deadlines on the client clock (`DAT_140c636a8`).
            let mut e = e.clone();
            e.active_time_remaining_ms = e.active_time_remaining_ms.wrapping_add(now);
            e.cooldown_remaining_ms = e.cooldown_remaining_ms.wrapping_add(now);
            e.left_area_remaining_ms = e.left_area_remaining_ms.wrapping_add(now);
            let e = &e;
            let zone = self.challenge_tables.defs.get(&id).map(|d| d.zone);
            let mut counts = Vec::new();
            let updated = {
                let mut c = self.challenges.borrow_mut();
                let first = c.entries.insert(id, e.clone()).is_none();
                // A first entry that has been completed counts once, without the event (`FUN_1404cf010(2, zone, 0)`).
                if let (true, Some(zone)) = (first && e.completion_count > 0, zone) {
                    counts.push((zone, false));
                }
                if let (true, Some(def)) = (first, self.challenge_tables.defs.get(&id)) {
                    if def.zone != 0 && def.reward_track != 0 {
                        c.zone_tracks.insert(def.zone, def.reward_track);
                    }
                    if e.current_tier < 4 {
                        c.display_tiers.insert(id, e.current_tier);
                    }
                    let goals = e.tier_goal_counts.iter().copied().take(def.tier_counts.len()).collect();
                    c.tier_goals.insert(id, goals);
                }
                if c.active[slot] == Some(id) {
                    if !e.is_activated {
                        c.active[slot] = None;
                        // Finishing its first run counts it, with the event.
                        if let (1, Some(zone)) = (e.completion_count, zone) {
                            counts.push((zone, true));
                        }
                    }
                    e.is_activated
                } else if e.is_activated {
                    c.active[slot] = Some(id);
                    true
                } else {
                    false
                }
            };
            self.fire("ChallengeTimeUpdated", vec![EventArg::Int(i64::from(id))]);
            for (zone, fire) in counts {
                self.count_zone_completion(crate::zone_completion::CATEGORY_CHALLENGE, zone, fire);
            }
            if updated {
                self.fire("ChallengeUpdated", vec![EventArg::Int(i64::from(id))]);
            }
        }
        true
    }

    /// 0x00C6 (`FUN_14048e2b0`): what happened to a challenge that has a definition and an entry of 0x00C7. Each kind
    /// fires its event, most a sound's event and a tutorial too, and all but the resets end with `ChallengeUpdated`.
    /// A run that ends with a tier reads as completed, whatever ended it. Kind 13 without a definition (the server
    /// sends id 0) drops every entry (`FUN_14048d060`); kind 16 drops one (`FUN_14048d120`).
    /// **PROVISIONAL**: a dropped entry's slot of [`Challenges::active`] is emptied too, where the client leaves the
    /// pointer to it.
    pub(crate) fn challenge_event(&self, m: &ChallengeEventNotify) {
        let id = u32::from(m.challenge_id);
        let Some(def) = self.challenge_tables.defs.get(&id) else {
            if m.event_type == 13 {
                let mut c = self.challenges.borrow_mut();
                c.entries.clear();
                c.zone_tracks.clear();
                c.active = Default::default();
                c.hint_arrow = None;
            }
            return;
        };
        let Some(e) = self.challenges.borrow().entries.get(&id).cloned() else { return };
        let int = |v: u32| EventArg::Int(i64::from(v));
        let str = |s: &str| EventArg::Str(s.to_string());
        let ms = |row, fallback| self.formulas().int(row, 0, fallback);
        let text = |id: u32| self.ui_texts.get(&id).cloned().unwrap_or_default();
        let named = |id: u32, name: &str| self.format_args(&text(id), &[Arg::text(name)]);
        let plain = |id: u32| self.format_args(&text(id), &[]);
        // `entry + 0x24`, the best tier so far.
        let tier_name = TIER_TEXTS.get(e.display_tier as usize).map(|&t| text(t)).unwrap_or_default();
        let failed = e.current_tier == 0;
        let end_run = |event: &'static str, title: String, reason: String| {
            if failed {
                self.fire("ChallengeFailSound", vec![int(id)]);
            } else {
                self.fire("ChallengeCompletedSound", vec![int(id)]);
                self.show_tutorial(TUTORIAL_COMPLETED);
            }
            let args = vec![EventArg::Challenge(id), EventArg::Str(title), EventArg::Str(reason), int(ms(0x14e, 5000))];
            self.fire(event, args);
            self.clear_challenge_arrow(id);
        };
        let tier = m.value.wrapping_add(1);
        match m.event_type {
            0 => {
                self.fire("ChallengeUnlocked", vec![EventArg::Challenge(id)]);
                self.show_tutorial(TUTORIAL_UNLOCKED);
            }
            1 => {
                self.set_display_tier(id, 0);
                self.fire("ChallengeActivate", vec![EventArg::Challenge(id)]);
            }
            3 => {
                self.fire("ChallengeAbandon", vec![int(id), str("")]);
                self.clear_challenge_arrow(id);
            }
            4 if failed => end_run("ChallengeFailTime", named(FAILED_TEXT, &def.name), plain(TIME_OUT_TEXT)),
            4 => end_run("ChallengeFailTime", def.name.clone(), named(TIME_OUT_TIER_TEXT, &tier_name)),
            5 if failed => end_run("ChallengeFailArea", named(FAILED_TEXT, &def.name), plain(LEFT_FAILED_TEXT)),
            5 => end_run("ChallengeFailArea", named(COMPLETED_TEXT, &def.name), String::new()),
            6 => {
                let title = if failed && m.value != 0 { named(FAILED_TEXT, &def.name) } else { def.name.clone() };
                let reason = match m.value {
                    0 if failed => plain(FAILED_TEXT),
                    0 => named(COMPLETED_TEXT, &def.name),
                    id => {
                        let own = self.communicator_data().text.as_ref().and_then(|t| t(id)).unwrap_or_default();
                        self.format_args(&own, &[])
                    }
                };
                end_run("ChallengeFailGeneric", title, reason);
            }
            7 => {
                let line = named(RESTRICTION_TEXT, &def.area_restriction);
                let seconds = f64::from(ms(0x14d, 5000) as f32 * 0.001);
                self.fire("ChallengeAreaRestriction", vec![int(id), str(&def.name), str(&line), EventArg::Float(seconds)]);
                if let Some(l) = self.path_data().world_locations.get(&def.start_location) {
                    let at = ["x", "y", "z"].into_iter().zip(l.position.map(|v| EventArg::Float(v.into()))).collect();
                    let seconds = f64::from(ms(0x1b3, 30000) as f32 * 0.001);
                    let args = vec![int(id), str(&def.name), EventArg::Float(seconds), EventArg::Table(at)];
                    self.fire("ChallengeFlashStartLocation", args);
                }
            }
            8 => {
                self.set_display_tier(id, tier);
                let tiers = def.tier_counts.len() as u32;
                if (def.flags & 8 != 0 || tiers <= tier) && tiers > 1 {
                    self.fire("ChallengeTierAchieved", vec![int(id), int(tier)]);
                }
                self.fire("ChallengeCompletedSound", vec![int(id)]);
                let line = named(COMPLETED_TEXT, &def.name);
                self.fire("ChallengeCompleted", vec![int(id), str(&line), str(""), int(ms(0x14f, 10000))]);
                self.show_tutorial(TUTORIAL_COMPLETED);
                self.clear_challenge_arrow(id);
            }
            9 => {
                self.set_display_tier(id, tier);
                self.fire("ChallengeTierAchieved", vec![int(id), int(tier)]);
            }
            10 => {
                let running = self.challenges.borrow().active(usize::from(e.challenge_type));
                if let Some(other) = running {
                    self.fire("ChallengeTypeAlreadyActive", vec![int(id), int(other)]);
                }
            }
            11 => {
                let line = named(COOLDOWN_TEXT, &def.name);
                self.fire("ChallengeCooldownActive", vec![int(id), str(&def.name), str(&line), int(ms(0x152, 5000))]);
            }
            12 => {
                let args = vec![int(id), str(&def.name), str(&text(LEFT_AREA_TEXT)), EventArg::Bool(e.left_area_flag)];
                self.fire("ChallengeLeftArea", args);
            }
            16 => {
                self.fire("ChallengeAbandon", vec![int(id), str("")]);
                self.clear_challenge_arrow(id);
                let mut c = self.challenges.borrow_mut();
                c.entries.remove(&id);
                for slot in c.active.iter_mut().filter(|s| **s == Some(id)) {
                    *slot = None;
                }
                // FUN_14048d200: the zones' tracks again, from the entries left.
                c.zone_tracks = c
                    .entries
                    .keys()
                    .filter_map(|id| self.challenge_tables.defs.get(id))
                    .map(|d| (d.zone, d.reward_track))
                    .collect();
            }
            17 if failed => end_run("ChallengeFailTime", named(FAILED_TEXT, &def.name), plain(RAID_TEXT)),
            17 => end_run("ChallengeFailTime", def.name.clone(), named(RAID_TIER_TEXT, &tier_name)),
            _ => {}
        }
        self.fire("ChallengeUpdated", vec![int(id)]);
    }

    /// `FUN_14048dde0`: the tier a challenge shows, of 0 to 3.
    fn set_display_tier(&self, id: u32, tier: u32) {
        if tier < 4 {
            self.challenges.borrow_mut().display_tiers.insert(id, tier);
        }
    }

    /// `FUN_14048d7a0`: the hint arrow of that challenge goes.
    fn clear_challenge_arrow(&self, id: u32) {
        let mut c = self.challenges.borrow_mut();
        if c.hint_arrow == Some(id) {
            c.hint_arrow = None;
        }
    }
}

/// A `Game.Challenges` object: a `Challenge.tbl` id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuaChallenge(pub u32);

pub(crate) fn challenge_of(v: &Value) -> Option<LuaChallenge> {
    let Value::UserData(ud) = v else { return None };
    ud.borrow::<LuaChallenge>().ok().map(|c| *c)
}

/// The challenge `this` names and its definition, when there is a player (`DAT_140c65898 + 0x78`).
fn definition(lua: &Lua, this: &Value) -> Option<(u32, ChallengeDef)> {
    let id = challenge_of(this)?.0;
    let u = units(lua)?;
    u.player()?;
    Some((id, u.challenge_tables.defs.get(&id)?.clone()))
}

/// `f` of the live entry of the challenge `this` names, with a player and a definition.
fn with_entry<R>(lua: &Lua, this: &Value, f: impl FnOnce(&ChallengeDef, &ChallengeEntry, u32) -> R) -> Option<R> {
    let (id, def) = definition(lua, this)?;
    let u = units(lua)?;
    let c = u.challenges();
    Some(f(&def, c.get(id)?, u.clock()))
}

/// `FUN_14048d940(mgr, id)`: the `WorldLocation2` id the challenge points at. A running challenge, or a stopped one
/// with a restriction zone, first tries its active / inactive quest direction: `FUN_140487750(id, 1)`, which gives
/// the manager's empty id-0 object for an id it lacks, then `FUN_140487e40` with no progress, no candidates and as
/// active, fallback allowed (`crate::quest_direction`). Then a challenge with a restriction zone or trigger volume
/// points at its start location unless it is running (and the start location is set); else at its indicator.
fn challenge_location(u: &Units, world: u32, d: &ChallengeDef, e: Option<&ChallengeEntry>) -> u32 {
    let running = e.is_some_and(|e| e.is_activated);
    let quest_direction = match e {
        Some(_) if running => d.quest_directions[0],
        Some(_) if d.restriction_zone != 0 => d.quest_directions[1],
        _ => 0,
    };
    if quest_direction != 0 {
        let id = if u.quest_directions.directions.contains_key(&quest_direction) { quest_direction } else { 0 };
        let directed = u.resolve_quest_direction(id, world, 0, false, &[], true).location;
        if directed != 0 {
            return directed;
        }
    }
    if (d.restriction_zone != 0 || d.trigger_volume != 0) && d.start_location != 0 && !running {
        return d.start_location;
    }
    d.indicator
}

/// A `WorldZone.tbl` row's name (`FUN_14024db80`, text at `+0x04`), "" for a zone it lacks.
fn zone_name(lua: &Lua, zone: u32) -> String {
    units(lua).and_then(|u| u.world_zones.get(&zone).map(|z| z.name.clone())).unwrap_or_default()
}

/// `FUN_14048dd20`: the seconds left to a deadline on the client clock, as the client's float.
fn seconds_left(deadline: u32, now: u32) -> f32 {
    deadline.wrapping_sub(now) as f32 * 0.001
}

impl UserData for LuaChallenge {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_140684cd0.
        m.add_meta_function("__eq", |_, (a, b): (Value, Value)| {
            Ok(matches!((challenge_of(&a), challenge_of(&b)), (Some(a), Some(b)) if a == b))
        });
        // FUN_1406850e0: the id, 0 with no player.
        m.add_function("GetId", |lua, this: Value| Ok(definition(lua, &this).map_or(0, |(id, _)| id)));
        // FUN_140685170: `challengeTypeEnum`, 5 (`ChallengeType_Item` with an item of its own) answered as 4.
        m.add_function("GetType", |lua, this: Value| {
            Ok(definition(lua, &this).map_or(0, |(_, d)| if d.kind == 5 { 4 } else { d.kind }))
        });
        // FUN_1406859e0: the entry's `is_activated`, false without one.
        m.add_function("IsActivated", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.is_activated).unwrap_or(false))
        });
        // FUN_1406862d0: nil without an entry; else the seconds left of the run (`+0x3c`) while running, of the
        // cooldown (`+0x44`) while cooling down, else 0.
        m.add_function("GetTimer", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, now| {
                if e.is_activated {
                    seconds_left(e.active_time_remaining_ms, now)
                } else if e.is_in_cooldown {
                    seconds_left(e.cooldown_remaining_ms, now)
                } else {
                    0.0
                }
            }))
        });
        // FUN_1406863e0: nil without an entry, else `duration_ms` in seconds.
        m.add_function("GetDuration", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.duration_ms as f32 * 0.001))
        });
        // FUN_140685ad0: true for a charged challenge (`challengeFlags & 0x10`) with no charges left, else the
        // entry's `is_in_cooldown`; false without one.
        m.add_function("IsInCooldown", |lua, this: Value| {
            Ok(with_entry(lua, &this, |d, e, _| (d.flags & 0x10 != 0 && e.remaining_charges == 0) || e.is_in_cooldown)
                .unwrap_or(false))
        });
        // FUN_140685440 / FUN_140685640: the entry's `current_tier` / `completion_count`, 0 without one.
        m.add_function("GetCurrentTier", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.current_tier as i32).unwrap_or(0))
        });
        m.add_function("GetCompletionCount", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.completion_count as i32).unwrap_or(0))
        });
        // FUN_140685210: the entry's `current_count`; counting in percent (`FUN_14048f880`), the time-tiered count
        // (`+0x1c`) or the percent through the tier (`FUN_14048f9f0`). 0 without an entry.
        m.add_function("GetCurrentCount", |lua, this: Value| {
            Ok(with_entry(lua, &this, |d, e, _| counts(d, e).0).unwrap_or(0))
        });
        // FUN_140685330: the entry's `total_count`, 100 counting in percent; 0 without an entry.
        m.add_function("GetTotalCount", |lua, this: Value| {
            Ok(with_entry(lua, &this, |d, e, _| counts(d, e).1).unwrap_or(0))
        });
        // FUN_140685540: the display tier (`mgr + 0xd0`), 0 with none or no player.
        m.add_function("GetDisplayTier", |lua, this: Value| {
            let Some(id) = challenge_of(&this).map(|c| c.0) else { return Ok(0) };
            Ok(units(lua).filter(|u| u.player().is_some()).map_or(0, |u| u.challenges().display_tier(id)))
        });
        // FUN_1406864e0: `{ [tier] = { nGoalCount } }` for each tier goal up to the first 0xffffffff: in seconds for a time-tiered challenge
        // (flags & 0x8, goals in ms), 100 counting in percent; nil with no player.
        m.add_function("GetAllTierCounts", |lua, this: Value| {
            let Some((id, d)) = definition(lua, &this) else { return Ok(Value::Nil) };
            let Some(u) = units(lua) else { return Ok(Value::Nil) };
            let c = u.challenges();
            let percent = c.get(id).is_some_and(|e| shows_percent(&d, e));
            let out = lua.create_table()?;
            for (i, goal) in c.tier_goals(id, &d).into_iter().take(3).take_while(|&g| g != u32::MAX).enumerate() {
                let t = lua.create_table()?;
                let n = if d.flags & 0x8 != 0 {
                    i64::from(goal / 1000)
                } else if percent {
                    100
                } else {
                    i64::from(goal as i32)
                };
                t.set("nGoalCount", n)?;
                out.set(i + 1, t)?;
            }
            Ok(Value::Table(out))
        });
        // FUN_140685740: the definition's `completionCount` (-1 unlimited), 0 with no player.
        m.add_function("GetCompletionTotal", |lua, this: Value| {
            Ok(definition(lua, &this).map_or(0, |(_, d)| d.completion_total))
        });
        // FUN_140685950: `challengeFlags & 0x8`.
        m.add_function("IsTimeTiered", |lua, this: Value| {
            Ok(definition(lua, &this).is_some_and(|(_, d)| d.flags & 0x8 != 0))
        });
        // FUN_140685f70: `{ idZone, strZoneName }` for `worldZoneId`, the name empty for a zone `WorldZone.tbl`
        // lacks; nil with no player.
        m.add_function("GetZoneInfo", |lua, this: Value| {
            let Some((_, d)) = definition(lua, &this) else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("idZone", d.zone)?;
            t.set("strZoneName", zone_name(lua, d.zone))?;
            Ok(Some(t))
        });
        // FUN_1406860c0: `{ idSubZone, strLocationName, strSubZoneName }` for `worldZoneIdRestriction` and
        // `localizedTextIdLocation`; nil with no player.
        m.add_function("GetZoneRestrictionInfo", |lua, this: Value| {
            let Some((_, d)) = definition(lua, &this) else { return Ok(None) };
            let t = lua.create_table()?;
            t.set("idSubZone", d.restriction_zone)?;
            t.set("strLocationName", d.location_name)?;
            t.set("strSubZoneName", zone_name(lua, d.restriction_zone))?;
            Ok(Some(t))
        });
        // FUN_140685db0: `localizedTextIdProgress`'s text through the client's text formatter, "" with no player.
        // PROVISIONAL: the formatter (`FUN_1400b6f30`, vtable `PTR_FUN_140b69230`) is given no arguments and the
        // texts sampled have no tokens, so the text is returned as it is.
        m.add_function("GetDescription", |lua, this: Value| {
            Ok(definition(lua, &this).map_or(String::new(), |(_, d)| d.description))
        });
        // FUN_1406876b0: with the player in the start area (`FUN_14048d5a0`, the entry's `+0x2c`), the straight
        // distance from the player to the location `FUN_14048d940` picks, when that `WorldLocation2` row is in the
        // world (`FUN_1403f8270`); else `FLT_MAX`.
        m.add_function("GetDistance", |lua, this: Value| {
            let far = f64::from(f32::MAX);
            let Some((id, d)) = definition(lua, &this) else { return Ok(far) };
            let Some(u) = units(lua) else { return Ok(far) };
            let entry = u.challenges().get(id).cloned();
            if !entry.as_ref().is_some_and(|e| e.in_start_area) {
                return Ok(far);
            }
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let loc = challenge_location(&u, world, &d, entry.as_ref());
            let Some(row) = u.path_data.world_locations.get(&loc).filter(|_| u.location_in_world(world, loc)) else {
                return Ok(far);
            };
            let p = u.player_position.get();
            let v = [p[0] - row.position[0], p[1] - row.position[1], p[2] - row.position[2]];
            Ok(f64::from((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()))
        });
        // FUN_140685cf0: the name's text, "" with no player.
        m.add_function("GetName", |lua, this: Value| Ok(definition(lua, &this).map_or(String::new(), |(_, d)| d.name)));
        // 0x1406858d0. **PROVISIONAL**: the definition's `rewardTrackId` (`+0x14`) as a `Game.RewardTrack`, nil without
        // a player, a definition or a track. The native itself is not read; `ChallengeLog.lua` compares the result
        // with `GetRewardTrackByZone`'s and shows the track it returns.
        m.add_function("GetRewardTrack", |lua, this: Value| {
            let track = definition(lua, &this).map_or(0, |(_, d)| d.reward_track);
            Ok((track != 0).then_some(LuaRewardTrack(track)))
        });
        // FUN_1406871a0: for a running challenge (`FUN_14048d530`) whose area the player is in (`FUN_14048d5a0`), the
        // region of its indicator if that is in this world, `{ { tHexes, tIndicator } }`; else an empty table.
        m.add_function("GetMapRegions", |lua, this: Value| {
            let t = lua.create_table()?;
            let Some((id, d)) = definition(lua, &this) else { return Ok(t) };
            let Some(u) = units(lua) else { return Ok(t) };
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let shown = u.challenges().get(id).is_some_and(|e| e.is_activated && e.in_start_area);
            if shown && u.location_in_world(world, d.indicator) {
                crate::path_episode::push_map_regions(lua, &u, &t, vec![d.indicator])?;
            }
            Ok(t)
        });
        // FUN_1406857d0: the entry's `display_tier` (`+0x24`), 0 without one.
        m.add_function("GetLastRewardTier", |lua, this: Value| {
            Ok(with_entry(lua, &this, |_, e, _| e.display_tier as i32).unwrap_or(0))
        });
        // FUN_140685be0: whether the entry's `completion_count` reached the definition's, which -1 never lets it.
        m.add_function("IsFullyComplete", |lua, this: Value| {
            Ok(with_entry(lua, &this, |d, e, _| d.completion_total != -1 && e.completion_count >= d.completion_total as u32)
                .unwrap_or(false))
        });
        // FUN_140686240: `worldLocation2IdStartLocation`, nil with no player.
        m.add_function("GetStartLocationRestrictionId", |lua, this: Value| {
            Ok(definition(lua, &this).map(|(_, d)| d.start_location))
        });
        // FUN_140686730: whether `FUN_14048d940` has a place to point at; nil with no player.
        m.add_function("NeedsHintArrow", |lua, this: Value| {
            let Some((id, _)) = definition(lua, &this) else { return Ok(None) };
            Ok(units(lua).map(|u| challenge_target(lua, &u, id) != 0))
        });
        // FUN_1406867d0 / FUN_140686e20: the start location and the indicator, as `{ x, y, z }`, while the player is in
        // the start area; else nil.
        m.add_function("GetMapStartLocation", |lua, this: Value| map_place(lua, &this, |d| d.start_location));
        m.add_function("GetMapLocation", |lua, this: Value| map_place(lua, &this, |d| d.indicator));
        // FUN_140686b50: the hexes of the start location, when that is in this world and the player in the start area;
        // else an empty table.
        m.add_function("GetMapStartRegions", |lua, this: Value| {
            let empty = lua.create_table()?;
            let (Some((id, d)), Some(u)) = (definition(lua, &this), units(lua)) else { return Ok(empty) };
            let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
            let near = u.challenges().get(id).is_some_and(|e| e.in_start_area);
            if !near || !u.location_in_world(world, d.start_location) {
                return Ok(empty);
            }
            let Some(loc) = u.path_data.world_locations.get(&d.start_location) else { return Ok(empty) };
            let region = crate::path_episode::map_region(lua, loc, "tHexes")?;
            Ok(region.map(|r| r.get("tHexes")).transpose()?.unwrap_or(empty))
        });
        // FUN_140687610: whether it counts in percent (`FUN_14048f880`), while the player is in the start area.
        m.add_function("ShouldDisplayPercentProgress", |lua, this: Value| {
            Ok(with_entry(lua, &this, |d, e, _| e.in_start_area && shows_percent(d, e)).unwrap_or(false))
        });
    }
}

/// [`challenge_location`] of the challenge in this world, 0 for one without a definition.
fn challenge_target(lua: &Lua, u: &Units, id: u32) -> u32 {
    let Some(d) = u.challenge_tables.defs.get(&id) else { return 0 };
    let entry = u.challenges().get(id).cloned();
    let world = crate::gamelib::game_info(lua).map_or(0, |i| i.world_id.get());
    challenge_location(u, world, d, entry.as_ref())
}

/// The position of the `WorldLocation2` row `pick` names, `{ x, y, z }`; nil outside the challenge's start area
/// (`FUN_14048d5a0`) and without the row.
fn map_place(lua: &Lua, this: &Value, pick: impl Fn(&ChallengeDef) -> u32) -> mlua::Result<Option<Table>> {
    let (Some((id, d)), Some(u)) = (definition(lua, this), units(lua)) else { return Ok(None) };
    if !u.challenges().get(id).is_some_and(|e| e.in_start_area) {
        return Ok(None);
    }
    let Some(loc) = u.path_data.world_locations.get(&pick(&d)) else { return Ok(None) };
    let t = lua.create_table()?;
    for (axis, v) in ["x", "y", "z"].into_iter().zip(loc.position) {
        t.set(axis, v)?;
    }
    Ok(Some(t))
}

/// `ChallengesLib.GetActiveChallengeList` (`FUN_1407109c0`).
fn active_challenge_list(lua: &Lua) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(u) = units(lua) else { return Ok(out) };
    let ids: BTreeSet<u32> = u
        .challenges()
        .entries
        .iter()
        .filter(|(id, e)| u.challenge_tables.defs.contains_key(id) && (e.in_start_area || e.is_activated))
        .map(|(id, _)| *id)
        .collect();
    for id in ids {
        out.set(id, LuaChallenge(id))?;
    }
    Ok(out)
}

/// `ChallengesLib` (preloaded, `FUN_140711f80`).
pub struct ChallengesLib;

impl ApiModule for ChallengesLib {
    fn name(&self) -> &'static str {
        "ChallengesLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "ChallengesLib")?;
        t.set("GetActiveChallengeList", lua.create_function(|lua, ()| active_challenge_list(lua))?)?;
        t.set("GetRewardTrackByZone", lua.create_function(|lua, zone: Value| Ok(reward_track_by_zone(lua, &zone)))?)?;
        t.set(
            "ActivateChallenge",
            lua.create_function(|lua, args: MultiValue| challenge_action(lua, args, ACTION_ACTIVATE, "ActivateChallenge"))?,
        )?;
        t.set(
            "AbandonChallenge",
            lua.create_function(|lua, args: MultiValue| challenge_action(lua, args, ACTION_ABANDON, "AbandonChallenge"))?,
        )?;
        t.set(
            "GetRewardTrackPoints",
            lua.create_function(|lua, kind: Value| {
                let kind = crate::costume::int_arg(lua, kind, 0, "GetRewardTrackPoints")?;
                Ok(units(lua).map_or(0, |u| reward_track_points(&u, kind)))
            })?,
        )?;
        t.set(
            "GetTimeRemaining",
            lua.create_function(|lua, (id, flags): (Value, Value)| {
                let (id, flags) = (crate::quest_log::number_arg(&id), crate::quest_log::number_arg(&flags) as u8);
                Ok(units(lua).map_or(0.0, |u| time_remaining(&u, id, flags)))
            })?,
        )?;
        t.set("AcceptSharedChallenge", lua.create_function(|lua, args: MultiValue| shared_answer(lua, args, ACTION_ACCEPT_SHARED))?)?;
        t.set("RejectSharedChallenge", lua.create_function(|lua, args: MultiValue| shared_answer(lua, args, ACTION_REJECT_SHARED))?)?;
        t.set("GetRewardTrackInfo", lua.create_function(|lua, ()| reward_track_info(lua))?)?;
        t.set(
            "ShowHintArrow",
            lua.create_function(|lua, id: Value| {
                let id = crate::costume::int_arg(lua, id, 0, "ShowHintArrow")? as u32;
                if let Some(u) = units(lua) {
                    u.show_challenge_hint_arrow(id);
                }
                Ok(())
            })?,
        )?;
        // FUN_140710ce0: the id is the argument on the top of the stack, -1 when it is no number.
        t.set(
            "ShowAbandonChallenge",
            lua.create_function(|lua, args: MultiValue| {
                let id = args.into_iter().last().unwrap_or(Value::Nil);
                let id = crate::costume::int_arg(lua, id, -1, "ShowAbandonChallenge")? as u32;
                if let Some(u) = units(lua) {
                    u.show_abandon_challenge(id);
                }
                Ok(())
            })?,
        )?;
        // FUN_140710f40: whether the player is at the place `FUN_14048d940` points at (`FUN_140485fa0`).
        t.set(
            "AtChallengeStartLocation",
            lua.create_function(|lua, id: Value| {
                let id = crate::quest_log::number_arg(&id);
                Ok(units(lua).is_some_and(|u| u.player_at_location(challenge_target(lua, &u, id))))
            })?,
        )?;
        // FUN_140711dc0: the manager's three tier names from 0 (Bronze), "" past them.
        t.set(
            "GetTierName",
            lua.create_function(|lua, tier: Value| {
                let text = TIER_TEXTS.get(crate::quest_log::number_arg(&tier) as usize);
                Ok(units(lua).and_then(|u| u.ui_texts.get(text?).cloned()).unwrap_or_default())
            })?,
        )?;
        Ok(t)
    }
}

impl Units {
    /// `FUN_14048d680(hint_mgr, id)`: with a controlled unit, the current arrow is cleared and challenge `id`'s
    /// shown. PROVISIONAL: the arrow is kept even when the challenge has no definition or target, as what
    /// `FUN_14048d940` finding nothing does to it is not traced.
    pub fn show_challenge_hint_arrow(&self, id: u32) {
        if self.controlled_unit().is_none() {
            return;
        }
        // FUN_14048d7a0 clears the old arrow; the new one replaces it.
        self.challenges.borrow_mut().hint_arrow = Some(id);
    }

    /// `FUN_14048db10`: `ChallengeAbandon(idChallenge, strDescription)` with the question whether to abandon it, which
    /// abandons nothing. Nothing for a challenge the server has not sent.
    pub fn show_abandon_challenge(&self, id: u32) {
        let Some(def) = self.challenge_tables.defs.get(&id) else { return };
        if self.challenges.borrow().get(id).is_none() {
            return;
        }
        let text = self.ui_texts.get(&ABANDON_TEXT).cloned().unwrap_or_default();
        let question = self.format_args(&text, &[Arg::text(&def.name)]);
        self.fire("ChallengeAbandon", vec![EventArg::Int(id.into()), EventArg::Str(question)]);
    }
}

/// `FUN_140711110`: the type's points from `GameFormula` row 1268 (`FUN_14079d2f0`), times the `(4, 3)` reward
/// property, in f32 and truncated to an unsigned integer.
fn reward_track_points(u: &Units, kind: i32) -> u32 {
    let points = match kind {
        0..=4 => u.formulas().int(REWARD_TRACK_POINTS_FORMULA, kind as usize, 0),
        _ => 0,
    };
    let (property, object) = REWARD_TRACK_POINTS_PROPERTY;
    (u.reward_property_float(property, object) * points as f32) as i64 as u32
}

/// `GetTimeRemaining(nId, eTimerFlags)` (`FUN_140710e00` -> `FUN_14048dd20`): the seconds left of the first of the
/// entry's timers that is both running and asked for: the run (`is_activated`, flag 2, `+0x3c`), the cooldown
/// (`is_in_cooldown`, flag 4, `+0x44`), the out-of-area grace (`left_area_flag`, flag 8, `+0x4c`); 0 for none and for
/// an id without an entry. The flags are read as a byte.
fn time_remaining(u: &Units, id: u32, flags: u8) -> f32 {
    let c = u.challenges();
    let Some(e) = c.get(id) else { return 0.0 };
    let deadline = if e.is_activated && flags & 2 != 0 {
        e.active_time_remaining_ms
    } else if e.is_in_cooldown && flags & 4 != 0 {
        e.cooldown_remaining_ms
    } else if e.left_area_flag && flags & 8 != 0 {
        e.left_area_remaining_ms
    } else {
        return 0.0;
    };
    seconds_left(deadline, u.clock())
}

/// `AcceptSharedChallenge(nId)` / `RejectSharedChallenge(nId)` (`FUN_140711ea0` / `FUN_140711f10`): with a first
/// argument that is not nil and a non-zero integer value (`lua_tointeger`, `FUN_140056d60`), 0x00C5 `{ id, action,
/// aux_param: 0 }` with action 14 / 15. Nothing is checked and nothing returned.
fn shared_answer(lua: &Lua, args: MultiValue, action: u8) -> mlua::Result<()> {
    let id = match args.into_iter().next() {
        Some(Value::Nil) | None => return Ok(()),
        Some(v) => crate::quest_log::number_arg(&v),
    };
    if id == 0 {
        return Ok(());
    }
    if let Some(u) = units(lua) {
        // The id goes out in 14 bits, as `challenge_action`'s does.
        u.push_request(ClientRequest::ChallengeAction(ChallengeActionRequest {
            challenge_id: (id & 0x3fff) as u16,
            action,
            aux_param: 0,
        }));
    }
    Ok(())
}

/// `GetRewardTrackInfo()` (`FUN_140711220`): `{ tBase, tFinal, tBonuses }` for the Bronze, Silver and Gold tiers.
/// `tBase.nBronze/nSilver/nGold` are the running sums of the points of types 0, 1 and 2 (`FUN_14079d2f0`, as
/// `GetRewardTrackPoints`); `tFinal`'s are the running sums of each type's points times the `(4, 3)` reward property,
/// each truncated on its own. `tBonuses` (`fSignature`, the property's modifiers of owner type 6; `fLoyalty`, those of
/// owner type 5 and id 0x2c) is set only when one of the two is not about 0 (`FUN_1403abb90`'s modifier list).
/// **PROVISIONAL:** the modifier breakdowns are not modelled (`reward_property`), so `tBonuses` is never set.
fn reward_track_info(lua: &Lua) -> mlua::Result<Table> {
    let (base, scaled) = match units(lua) {
        Some(u) => {
            let (property, object) = REWARD_TRACK_POINTS_PROPERTY;
            let m = u.reward_property_float(property, object);
            let mut base = [0u32; 3];
            let mut scaled = [0u32; 3];
            let (mut b, mut f) = (0u32, 0u32);
            for kind in 0..3 {
                let points = u.formulas().int(REWARD_TRACK_POINTS_FORMULA, kind, 0);
                b = b.wrapping_add(points);
                f = f.wrapping_add((points as f32 * m) as i64 as u32);
                base[kind] = b;
                scaled[kind] = f;
            }
            (base, scaled)
        }
        None => ([0; 3], [0; 3]),
    };
    let tiers = |v: [u32; 3]| -> mlua::Result<Table> {
        let t = lua.create_table()?;
        t.set("nBronze", v[0])?;
        t.set("nSilver", v[1])?;
        t.set("nGold", v[2])?;
        Ok(t)
    };
    let t = lua.create_table()?;
    t.set("tFinal", tiers(scaled)?)?;
    t.set("tBase", tiers(base)?)?;
    Ok(t)
}

/// `ActivateChallenge` / `AbandonChallenge` (`FUN_140710c10` / `FUN_140710d60`): 0x00C5 with `action` for the id on
/// the top of the stack. Activating needs a living player, else generic error 0x39 is raised and nothing is sent.
fn challenge_action(lua: &Lua, args: MultiValue, action: u8, native: &str) -> mlua::Result<()> {
    let id = crate::costume::int_arg(lua, args.into_iter().last().unwrap_or(Value::Nil), 0, native)? as u32;
    let Some(u) = units(lua) else { return Ok(()) };
    if action == ACTION_ACTIVATE {
        let alive = u.player().and_then(|p| u.get(p).map(|s| !s.dead)).unwrap_or(false);
        if !alive {
            u.generic_error(ACTIVATE_DEAD_ERROR);
            return Ok(());
        }
    }
    // The id goes out in 14 bits (`FUN_14008a210`); the bits above are dropped as the bit writer drops them.
    // PROVISIONAL: the writer's handling of a wider id is taken from the field width, not traced.
    u.push_request(ClientRequest::ChallengeAction(ChallengeActionRequest {
        challenge_id: (id & 0x3fff) as u16,
        action,
        aux_param: 0,
    }));
    Ok(())
}

/// `ChallengesLib.GetRewardTrackByZone(idZone)` (`FUN_140711010`): nil for zone 0, else the
/// `Game.RewardTrack` the challenge manager's zone map names for the zone ([`Challenges::zone_track`]), nil when it
/// names none.
fn reward_track_by_zone(lua: &Lua, zone: &Value) -> Option<LuaRewardTrack> {
    let zone = crate::quest_log::number_arg(zone);
    if zone == 0 {
        return None;
    }
    let u = units(lua)?;
    let track = u.challenges().zone_track(zone);
    track.map(LuaRewardTrack)
}

/// `Challenges` (`FUN_1406850b6`): `is(value)`, whether `value` is a `Game.Challenges` (`FUN_140684d90`).
pub struct ChallengesTypeLib;

impl ApiModule for ChallengesTypeLib {
    fn name(&self) -> &'static str {
        "Challenges"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        crate::catalog::set_library_constants(lua, &t, "Challenges")?;
        t.set("is", lua.create_function(|_, v: Value| Ok(challenge_of(&v).is_some()))?)?;
        Ok(t)
    }
}
