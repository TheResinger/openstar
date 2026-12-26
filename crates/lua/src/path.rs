//! The local player's paths (`CPlayerPathManager`, `DAT_140c65970`, `spec/rules/paths.md` §1.1) and the
//! `PlayerPathLib` natives that read them.
//!
//! 0x06BC PathInitialization builds the manager (`FUN_1404927d0` → `FUN_14056e070`), 0x01AA PathXp changes the
//! active path's XP (`FUN_14056e610`), 0x06BE PathUnlockResult the unlocked mask (`0x1403f11df`), 0x06B3
//! PathChangeResult clears the pending change (`FUN_14056f800`) and 0x06B4 PathRefresh fires `PlayerPathRefresh`
//! (`FUN_14056e380`). 0x0669 ScanBotState keeps the Scientist's scanbot (`FUN_1406120b0`). A unit's own path is 0x08B8 UnitPath's (`unit + 0x3700`), which `Unit:GetPlayerPathType`
//! reads.
//!
//! The episodes (0x06B5, 0x06BF, `GetCurrentEpisode`, `GetEpisodes`) are in [`crate::path_episode`].
//!
//! `GetPathChangeCooldown` (`FUN_1406f1190`) is the swap cooldown `GetPathStatuses` also gives, timed by the store's
//! wall clock; `GetScannerName` (`FUN_1406f08c0`) reads pet customization record (0, 0) ([`crate::collectibles`]).
//!
//! The Scientist's scanbot (`spec/rules/paths.md` §4.1): the profile it deploys is the console variable
//! `path.scientistScanbotProfile` ([`crate::cvars`]), a `PathScientistScanBotProfile.tbl` row.
//! `ScientistToggleScanBot` (`FUN_1406ef1f0` -> `FUN_1405712a0`) sends 0x00F0 to dismiss it or 0x0180 to deploy it,
//! and `PathAction` (`FUN_1406f0780`) deploys it, then for a Scientist on foot sends 0x015F (scan) or 0x0180
//! (`FUN_140571200`). The other paths' actions (`FUN_14056f9f0`) are not traced and send nothing.
//!
//! The level natives (`GetPathLevelCap`, `GetUnlockedPathLevelCap`, `GetPathXPForLevel`, `GetPathXPForNextLevel`,
//! `GetPathLevelData`) read `PathLevel.tbl` per path and the level rewards of `PathReward.tbl`; the Scientist's
//! profiles (`ScientistAllGetScanBotProfiles`, `ScientistSetScanBotProfile`) are those the player has unlocked
//! through those rewards (`FUN_1406f1910`); `SetScannerName` sends 0x068C.
//!
//! The Settler hub natives (`GetSettlerHubValues`, `GetCurrentSettlerHubMission`, `GetCurrentSettlerInfrastructure`,
//! `GetInfrastructureStatusForMission`) and the hub and infrastructure state are in [`crate::settler_hub`].
//!
//! Not yet: `ExplorerApplyRelicSpell` (the explorer manager's relic spells, `DAT_140c65978 + 0xd0`).

use mlua::{Lua, MetaMethod, MultiValue, Table, UserData, UserDataMethods, Value};
use openstar_wire::{
    PathChangeResult, PathInitialization, PathUnlockResult, PathXp, ScanBotAction, ScanBotDismiss, ScanBotName,
    ScanBotState, ScanBotSummon, UnitPath,
};

use crate::host::CVar;
use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, ClientRequest, Units};

/// A unit's path before 0x08B8 sets it (`unit + 0x3700`).
pub const NO_PATH: u32 = 0x7fff_ffff;

/// `pendingSetPath` (`mgr + 0x120`) with no change pending.
pub(crate) const NO_PENDING_PATH: u32 = 4;

/// Text 0x26a7a, the `xp` line `UpdatePathXp` passes, and 0x26a7c, the `level` line of `PathLevelUp`.
pub const PATH_XP_TEXT: u32 = 0x26a7a;
pub const PATH_LEVEL_TEXT: u32 = 0x26a7c;

/// The path manager (`DAT_140c65970`).
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerPaths {
    /// `+0x08`: 0 Soldier, 1 Settler, 2 Scientist, 3 Explorer.
    pub active: u32,
    /// `+0x0c`: bit n = path n unlocked.
    pub unlocked: u32,
    /// `+0x10..+0x1c`: each path's total XP.
    pub xp: [u32; 4],
    /// `+0x20..+0x2c`: each path's level, from `PathLevel.tbl`.
    pub level: [u32; 4],
    /// `+0x30`, as 0x06BC sends it: the last change, in days from the client's clock when it arrived.
    pub last_change_days: f32,
    /// `+0xc0`: the Scientist's scanbot, 0 when dismissed (0x0669 `deployed`).
    pub scanbot: u32,
    /// `+0xc4`: the client clock (ms) the scanbot's summon cooldown ends at, 0 for none.
    pub scanbot_cooldown_end: u32,
    /// `+0x120`: the path a `SetPath` asked for, [`NO_PENDING_PATH`] for none.
    pub pending: u32,
    /// The client clock (ms) when 0x06BC arrived, which with `last_change_days` stands in for `+0x30` when the
    /// store has no wall clock.
    pub arrived_ms: u32,
    /// `+0x30`: the last change as a Windows `FILETIME`, the wall clock when 0x06BC arrived plus its offset
    /// (`FUN_1401e82f0`, 864,000,000,000 ticks a day); `None` when the store had no wall clock then.
    pub last_change: Option<u64>,
}

/// `FUN_1401e82f0`: `now` moved by `days`, at 864,000,000,000 100 ns ticks a day. PROVISIONAL: the rounding of the
/// fractional day is taken to truncate toward zero.
fn filetime_plus_days(now: u64, days: f32) -> u64 {
    now.wrapping_add((f64::from(days) * 864_000_000_000.0) as i64 as u64)
}

/// `GameFormula.tbl` 2366: the path swap cooldown in seconds (`dataint0`) and its Service Token bypass cost
/// (`dataint01`).
const PATH_SWAP_FORMULA: u32 = 0x93e;
/// `AccountCurrencyType` 9, the Service Tokens the bypass costs.
const SERVICE_TOKENS: i32 = 9;

/// The Scientist path (`mgr + 0x08`).
const SCIENTIST: u32 = 2;

/// `GameFormula.tbl` 1158: `dataint0` is the prerequisite deploying the scanbot needs (35491 in the shipped table).
const SCANBOT_DEPLOY_FORMULA: u32 = 1158;

/// What is kept of a `PathScientistScanBotProfile.tbl` row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScanBotProfileRow {
    /// `scanTimeMS` (`+0x0c`).
    pub scan_time_ms: u32,
    /// `processingTimeMS` (`+0x10`).
    pub processing_time_ms: u32,
    /// `socketCount` (`+0x40`): the flair slots `PetCustomization:GetNumSlots` gives a scanbot (`0x1406b6de0`).
    pub socket_count: u32,
}

/// `PathScientistScanBotProfile.tbl` by `ID`.
pub type ScanBotProfiles = std::collections::HashMap<u32, ScanBotProfileRow>;

/// `PathLevel.tbl` per path (`pathTypeEnum`): `(pathXP, pathLevel)` in table order, which `FUN_140491d60` searches.
pub type PathLevels = std::collections::HashMap<u32, Vec<(u32, u32)>>;

/// A `PathReward.tbl` row, as the static path data (`DAT_140c65968`, built by `FUN_140490ae0`) keeps it: a path
/// level's (type 0, under its `PathLevel.tbl` row's level), a mission's (1) or an episode's (2) rewards, and, for a
/// nonzero `pathScientistScanBotProfileId`, the rewards that unlock that scanbot profile (`DAT_140c65968 + 0x130`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PathRewardRow {
    /// `ID`.
    pub id: u32,
    /// `pathRewardTypeEnum` (`+0x04`): 0 a path level's, 1 a mission's, 2 an episode's.
    pub reward_type: u32,
    /// `objectId` (`+0x08`): the `PathLevel.tbl`, `PathMission.tbl` or `PathEpisode.tbl` row.
    pub object_id: u32,
    /// `spell4Id` (`+0x0c`).
    pub spell: u32,
    /// `item2Id` (`+0x10`).
    pub item: u32,
    /// `quest2Id` (`+0x14`).
    pub quest: u32,
    /// `characterTitleId` (`+0x18`).
    pub title: u32,
    /// `prerequisiteId` (`+0x1c`).
    pub prerequisite: u32,
    /// `count` (`+0x20`).
    pub count: u32,
    /// `pathScientistScanBotProfileId` (`+0x28`).
    pub scanbot_profile: u32,
    /// For a level reward, the `(pathTypeEnum, pathLevel)` of the `PathLevel.tbl` row `objectId` names; `None`
    /// without the row.
    pub level: Option<(u32, u32)>,
}

/// `PathReward.tbl` in table order.
pub type PathRewards = Vec<PathRewardRow>;

/// `GameFormula.tbl` 1114 (`0x45a`): `dataint0` is the path level cap without entitlement 10.
const LOCKED_PATH_LEVEL_CAP_FORMULA: u32 = 0x45a;
/// `GameFormula.tbl` 2365 (`0x93d`): `dataint0` is the Service Token cost of unlocking a path.
const PATH_UNLOCK_COST_FORMULA: u32 = 0x93d;
/// The `PathScientistScanBotProfile.tbl` row every Scientist has (`FUN_1406f1910`).
const DEFAULT_SCANBOT_PROFILE: u32 = 1;

/// `FUN_140491d60(path, xp)`: the row a binary search over the path's rows ends on, the last whose `pathXP` is at
/// most `xp`; the first row when `xp` is below them all, none for a path with no rows. Its `pathLevel`.
fn level_row(rows: &[(u32, u32)], xp: u32) -> Option<u32> {
    level_entry(rows, xp).map(|r| r.1)
}

/// [`level_row`]'s row, `(pathXP, pathLevel)`.
fn level_entry(rows: &[(u32, u32)], xp: u32) -> Option<(u32, u32)> {
    let n = rows.len();
    if n == 0 {
        return None;
    }
    let (mut lo, mut hi, mut span) = (0usize, n, n);
    while span > 1 {
        let mid = (hi + lo) >> 1;
        let mut next_hi = mid;
        if rows[mid].0 <= xp {
            lo = mid;
            if xp <= rows[mid].0 {
                break;
            }
            next_hi = hi;
        }
        hi = next_hi;
        span = next_hi - lo;
    }
    Some(rows[lo.min(n - 1)])
}

impl Units {
    /// The same store with these `PathLevel.tbl` rows.
    pub fn with_path_levels(mut self, levels: PathLevels) -> Units {
        self.path_levels = levels;
        self
    }

    /// The same store with these `PathScientistScanBotProfile.tbl` rows.
    pub fn with_scanbot_profiles(mut self, profiles: ScanBotProfiles) -> Units {
        self.scanbot_profiles = profiles;
        self
    }

    /// The same store with these `PathReward.tbl` rows.
    pub fn with_path_rewards(mut self, rewards: PathRewards) -> Units {
        self.path_rewards = rewards;
        self
    }

    /// `FUN_140491e30(path)`: the number of `PathLevel.tbl` rows the path has (the static data's per-path list at
    /// `DAT_140c65968 + 0x50`), 0 for a path without rows.
    pub fn path_level_cap(&self, path: u32) -> u32 {
        self.path_levels.get(&path).map_or(0, |rows| rows.len() as u32)
    }

    /// `FUN_140491d60(path, xp)`: the path's `(pathXP, pathLevel)` row the XP lands on.
    fn path_level_entry(&self, path: u32, xp: u32) -> Option<(u32, u32)> {
        self.path_levels.get(&path).and_then(|rows| level_entry(rows, xp))
    }

    /// `FUN_140491cf0(levels, path, level)`: the path's row `level - 1` in table order, none for level 0.
    fn path_level_at(&self, path: u32, level: u32) -> Option<(u32, u32)> {
        let i = level.checked_sub(1)?;
        self.path_levels.get(&path)?.get(i as usize).copied()
    }

    /// `FUN_14047c450(unit)` for the local player: the level of the active path's XP (`FUN_140491d60`), 1 without a
    /// row; 1 for any other unit or without a manager.
    pub(crate) fn unit_path_level(&self, unit: u32) -> u32 {
        if self.player() != Some(unit) {
            return 1;
        }
        let Some(p) = self.paths() else { return 1 };
        let xp = p.xp.get(p.active as usize).copied().unwrap_or(0);
        self.path_level_entry(p.active, xp).map_or(1, |r| r.1)
    }

    /// `FUN_1406f1b00(reward, unit)`: whether `unit` has earned the reward. A level reward (type 0) needs its
    /// `PathLevel.tbl` row, the path's row at that level (`FUN_140491cf0`) of the unit's path (`unit + 0x3700`) and
    /// the unit's level ([`Units::unit_path_level`]) at least the row's; a mission (1) or episode (2) reward needs the
    /// local player and is [`Units::mission_reward_earned`] / [`Units::episode_reward_earned`].
    fn path_reward_earned(&self, reward: &PathRewardRow, unit: u32) -> bool {
        let unit_path = self.get(unit).map_or(NO_PATH, |u| u.path);
        match reward.reward_type {
            0 => {
                let Some((path, level)) = reward.level else { return false };
                let Some((_, at)) = self.path_level_at(path, level) else { return false };
                path == unit_path && at <= self.unit_path_level(unit)
            }
            1 | 2 if self.player() != Some(unit) || self.paths().is_none() => false,
            1 => self.mission_reward_earned(reward.object_id, unit_path),
            2 => self.episode_reward_earned(reward.object_id, unit_path),
            _ => false,
        }
    }

    /// `FUN_1406f1910(profile)`: whether the local player has the `PathScientistScanBotProfile.tbl` row: it exists,
    /// and is row 1 or has a `PathReward.tbl` row naming it (`DAT_140c65968 + 0x130`) that the player earned
    /// ([`Units::path_reward_earned`] with the path manager's unit, vtable `+8`, taken to be the local player).
    pub fn scanbot_profile_unlocked(&self, profile: u32) -> bool {
        if !self.scanbot_profiles.contains_key(&profile) {
            return false;
        }
        if profile == DEFAULT_SCANBOT_PROFILE {
            return true;
        }
        let Some(player) = self.player() else { return false };
        self.path_rewards.iter().filter(|r| r.scanbot_profile == profile).any(|r| self.path_reward_earned(r, player))
    }

    /// The path manager, `None` before 0x06BC.
    pub fn paths(&self) -> Option<PlayerPaths> {
        self.paths.borrow().clone()
    }

    /// Path `path`'s level for `xp`, or `old` when the table has no row for it (the client keeps the old value).
    fn path_level(&self, path: u32, xp: u32, old: u32) -> u32 {
        self.path_levels.get(&path).and_then(|rows| level_row(rows, xp)).unwrap_or(old)
    }

    /// 0x06BC (`FUN_14056e070`): a new manager, each path's level computed from its XP, then `PlayerPathRefresh`.
    /// The old manager's episodes move to the new one; there are none yet. Then `SetPlayerPath` (`0x1403eccc3`).
    /// **PROVISIONAL**: the dispatcher's case that fires it is taken to be this one's, which starts just before it.
    pub(crate) fn path_initialized(&self, m: &PathInitialization) {
        let active = u32::from(m.active_path);
        let mut level = [0; 4];
        for (i, l) in level.iter_mut().enumerate() {
            *l = self.path_level(i as u32, m.path_xp[i], 0);
        }
        *self.paths.borrow_mut() = Some(PlayerPaths {
            active,
            unlocked: u32::from(m.unlocked_paths),
            xp: m.path_xp,
            level,
            last_change_days: m.last_change_days,
            scanbot: 0,
            scanbot_cooldown_end: 0,
            pending: NO_PENDING_PATH,
            arrived_ms: self.clock(),
            last_change: self.utc_now().map(|now| filetime_plus_days(now, m.last_change_days)),
        });
        self.fire("PlayerPathRefresh", Vec::new());
        self.fire("SetPlayerPath", Vec::new());
    }

    /// The path swap cooldown left in seconds (`FUN_140527540`): GameFormula 2366 `dataint0` (`0x93e`) less the
    /// whole seconds since the last change, `(now FILETIME - mgr + 0x30) / 10,000,000`, 0 once it has passed (or
    /// for a change in the future, which the client's unsigned division also treats as passed). The times are the
    /// store's wall clock ([`Units::set_wall_clock`]). **PROVISIONAL**: without a wall clock, both when 0x06BC
    /// arrived and now, the time since is measured on the client clock instead.
    pub fn path_change_cooldown(&self, p: &PlayerPaths) -> u64 {
        let duration = u64::from(self.formulas().int(PATH_SWAP_FORMULA, 0, 0));
        if let (Some(last), Some(now)) = (p.last_change, self.utc_now()) {
            return duration.saturating_sub(now.wrapping_sub(last) / 10_000_000);
        }
        let since_arrival = f64::from(self.clock().wrapping_sub(p.arrived_ms)) / 1000.0;
        let since_change = since_arrival - f64::from(p.last_change_days) * 86_400.0;
        if since_change < 0.0 {
            return 0;
        }
        duration.saturating_sub(since_change as u64)
    }

    /// 0x0669 (`FUN_1406120b0`), only with a local player whose active path is Scientist: the scanbot, the
    /// cooldown's end when it has one, then `PlayerPathScientistScanBotDeployed`, or
    /// `PlayerPathScientistScanBotDespawned` and `PlayerPathScientistScanBotCooldown(fSeconds)`.
    pub(crate) fn scan_bot_state(&self, m: &ScanBotState) {
        if self.player().is_none() {
            return;
        }
        {
            let mut paths = self.paths.borrow_mut();
            let Some(p) = paths.as_mut().filter(|p| p.active == 2) else { return };
            p.scanbot = m.deployed;
            if m.cooldown_ms != 0 {
                p.scanbot_cooldown_end = self.clock().wrapping_add(m.cooldown_ms);
            }
        }
        if m.deployed != 0 {
            self.fire("PlayerPathScientistScanBotDeployed", Vec::new());
        } else {
            self.fire("PlayerPathScientistScanBotDespawned", Vec::new());
            self.fire("PlayerPathScientistScanBotCooldown", vec![EventArg::Float(f64::from(m.cooldown_ms) * 0.001)]);
        }
    }

    /// `CanScientistDeployScanBot` (`FUN_140571350`, `spec/rules/paths.md` §4.1): the active path is Scientist, the
    /// summon cooldown (`+0xc4`) is 0 or has passed (`clock - end >= 0`, signed), and the player meets the
    /// prerequisite in GameFormula 1158 `dataint0`. **PROVISIONAL**: a prerequisite this crate cannot check yet
    /// (35491 is type 240) counts as met, leaving the decision to the server; without a local player it is not.
    pub fn can_deploy_scanbot(&self) -> bool {
        let Some(p) = self.paths().filter(|p| p.active == SCIENTIST) else { return false };
        if p.scanbot_cooldown_end != 0 && (self.clock().wrapping_sub(p.scanbot_cooldown_end) as i32) < 0 {
            return false;
        }
        let Some(player) = self.player() else { return false };
        let id = self.formulas().int(SCANBOT_DEPLOY_FORMULA, 0, 0);
        self.check_prerequisite(player, id).unwrap_or(true)
    }

    /// `FUN_1405712a0`, for a Scientist: with the scanbot out (`+0xc0`) 0x00F0 dismisses it, else when it can be
    /// deployed ([`Units::can_deploy_scanbot`]) 0x0180 deploys `profile` with `from_action` 0.
    pub fn toggle_scanbot(&self, profile: u32) {
        let Some(p) = self.paths().filter(|p| p.active == SCIENTIST) else { return };
        if p.scanbot != 0 {
            self.push_request(ClientRequest::ScanBotDismiss(ScanBotDismiss {}));
        } else if self.can_deploy_scanbot() {
            self.push_request(ClientRequest::ScanBotSummon(ScanBotSummon { profile_id: profile, flag: false }));
        }
    }

    /// `PathAction` (`FUN_1406f0780`): with a manager, a Scientist with no scanbot out first toggles it
    /// (`FUN_1405712a0`); then, when the player can act (`FUN_140398470`), the active path's action
    /// (`FUN_14056f9f0`).
    ///
    /// `FUN_140398470` needs a local player that is not dead (`unit + 0x250`) and is grounded (`unit + 0x1070 &
    /// 0x100`), swimming (`unit + 0x1088 == 1`) or on a unit of kind 7 or 3 (the unit `player + 0xc0` names).
    /// **PROVISIONAL**: none of the movement states are kept, so a living player always counts as grounded.
    ///
    /// The Scientist's action (`FUN_140571200`) sends 0x015F with the scanbot out, else 0x0180 with
    /// `from_action` 1. As in the client, a Scientist with no scanbot out sends 0x0180 twice: once from the toggle
    /// (`from_action` 0) and once from the action (`from_action` 1), since the scanbot only arrives later with
    /// 0x0669. The Soldier (`FUN_14039b930(world, 1)`), Settler (`FUN_1405700f0`) and Explorer (`FUN_14056fbe0`)
    /// actions are not traced and do nothing here (**PROVISIONAL**). The UI sound 0x6e the client then plays
    /// (`FUN_1400518a0`) is not queued: there is no sound system to take it.
    pub fn path_action(&self, profile: u32) {
        let Some(p) = self.paths() else { return };
        if p.active == SCIENTIST && p.scanbot == 0 {
            self.toggle_scanbot(profile);
        }
        let can_act = self.player().and_then(|id| self.get(id)).is_some_and(|u| !u.dead);
        if !can_act {
            return;
        }
        if p.active == SCIENTIST {
            // Re-read: the toggle does not change `+0xc0`.
            let out = self.paths().is_some_and(|p| p.scanbot != 0);
            self.push_request(if out {
                ClientRequest::ScanBotAction(ScanBotAction {})
            } else {
                ClientRequest::ScanBotSummon(ScanBotSummon { profile_id: profile, flag: true })
            });
        }
    }

    /// `PathAction2` (`FUN_1406f07c0`): with a path manager, a Scientist with no scanbot out toggles it
    /// (`FUN_1405712a0`). The client then calls `FUN_1403984e0`, which only tests the player (living, not grounded,
    /// not swimming, not on a unit of kind 7, then whether it is on one of kind 3: `FUN_14039e060`) and discards the
    /// answer, so nothing else happens.
    pub fn path_action2(&self, profile: u32) {
        let Some(p) = self.paths() else { return };
        if p.active == SCIENTIST && p.scanbot == 0 {
            self.toggle_scanbot(profile);
        }
    }

    /// `FUN_140398540(name)`, with a path manager: 0x068C with kind 0, the scanbot profile
    /// (`path.scientistScanbotProfile`, `spec/protocol/0x068C-SetScannerName.md`) and the name's first 16 UTF-16
    /// units.
    pub fn set_scanner_name(&self, profile: u32, name: &str) {
        if self.paths().is_none() {
            return;
        }
        let units: Vec<u16> = name.encode_utf16().take(16).collect();
        let m = ScanBotName { unknown_0: 0, profile_id: profile, name: openstar_wire::WString(units) };
        self.push_request(ClientRequest::ScanBotName(m));
    }

    /// 0x01AA (`FUN_14056e610`): the active path's new total XP. Fires `UpdatePathXp(nGained, strText)` and, when
    /// the level rose, `PathLevelUp(nLevel, strText)`, with texts 0x26a7a / 0x26a7c and their `xp` / `level`
    /// variable. **PROVISIONAL**: `PathLevelUp` is not gated on `world + 0x6490` nor followed by the reward
    /// tutorial (0x181).
    pub(crate) fn path_xp(&self, m: &PathXp) {
        let (gained, before, after) = {
            let mut paths = self.paths.borrow_mut();
            let Some(p) = paths.as_mut() else { return };
            let i = (p.active as usize).min(3);
            let (old_xp, old_level) = (p.xp[i], p.level[i]);
            p.xp[i] = m.xp;
            p.level[i] = self.path_level(p.active, m.xp, old_level);
            (m.xp.wrapping_sub(old_xp) as i32, old_level, p.level[i])
        };
        let text = |id, var, value: String| {
            let format = self.ui_texts.get(&id).map_or("", String::as_str);
            EventArg::Str(crate::weasel::format_named(format, &[(var, value)]))
        };
        self.fire("UpdatePathXp", vec![EventArg::Int(gained.into()), text(PATH_XP_TEXT, "xp", gained.to_string())]);
        if before < after {
            self.fire("PathLevelUp", vec![EventArg::Int(after.into()), text(PATH_LEVEL_TEXT, "level", after.to_string())]);
        }
    }

    /// 0x06BE (`0x1403f11df`): on success the new unlocked mask; `PathUnlockResult(eResult)` either way.
    pub(crate) fn path_unlock_result(&self, m: &PathUnlockResult) {
        if m.result == 0 {
            if let Some(p) = self.paths.borrow_mut().as_mut() {
                p.unlocked = u32::from(m.unlocked_mask);
            }
        }
        self.fire("PathUnlockResult", vec![EventArg::Int(m.result.into())]);
    }

    /// 0x06B3 (`FUN_14056f800`): a failure clears the pending change; `PathChangeResult(eResult)` either way. The
    /// active path is not changed here.
    pub(crate) fn path_change_result(&self, m: &PathChangeResult) {
        if m.result != 0 {
            if let Some(p) = self.paths.borrow_mut().as_mut() {
                p.pending = NO_PENDING_PATH;
            }
        }
        self.fire("PathChangeResult", vec![EventArg::Int(m.result.into())]);
    }

    /// 0x06B4 (`0x1403ecc74` → `FUN_14056e380`): with a local player and a manager, clears the episodes and
    /// clues (no clues are kept yet) and fires `PlayerPathRefresh`.
    pub(crate) fn path_refresh(&self) {
        if self.player().is_some() && self.paths.borrow().is_some() {
            self.clear_path_episodes();
            self.fire("PlayerPathRefresh", Vec::new());
        }
    }

    /// 0x08B8 (`0x1403edc48`): the unit's path (`unit + 0x3700`).
    pub(crate) fn unit_path(&self, m: &UnitPath) {
        self.update(m.unit_id, |u| u.path = u32::from(m.path));
    }
}

/// `PlayerPathLib` (preloaded, `FUN_1406f1490`). Natives not listed here raise the catalogue's errors.
#[derive(Default)]
pub struct PlayerPathLib;

/// The `path.scientistScanbotProfile` console variable, 1 (its default) when it is not a number.
fn scanbot_profile(lua: &Lua) -> u32 {
    match crate::host::host(lua).cvars.borrow().get(crate::cvars::SCANBOT_PROFILE) {
        Some(CVar::Number(n)) => *n as i64 as u32,
        _ => 1,
    }
}

/// An integer argument as `lua_tointeger` reads it (`FUN_140056e70`): numbers truncate, numeric strings convert,
/// anything else (none included) is 0.
fn int_arg(v: Option<&Value>) -> i64 {
    match v {
        Some(Value::Integer(i)) => *i,
        Some(Value::Number(n)) => *n as i64,
        Some(Value::String(s)) => s.to_str().ok().and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |n| n as i64),
        _ => 0,
    }
}

/// The units store with a local player whose active path is Scientist: the preconditions of
/// `ScientistGetScanBotProfile` and `ScientistToggleScanBot` (path manager, world, `world + 0x78`, path type 2).
fn scientist(lua: &Lua) -> Option<std::rc::Rc<Units>> {
    units(lua).filter(|u| u.player().is_some() && u.paths().is_some_and(|p| p.active == SCIENTIST))
}

/// A `Game.ScientistScanBotProfile` (`FUN_1406f1a20`, userdata tag 0x3950) over a
/// `PathScientistScanBotProfile.tbl` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScientistScanBotProfile {
    pub id: u32,
    pub row: ScanBotProfileRow,
}

/// The `Game.ScientistScanBotProfile` methods not built here.
const PROFILE_NOT_BUILT: &[(&str, u64)] = &[
    ("GetName", 0x1406841e0),
    ("GetMinCooldown", 0x140684350),
    ("GetMaxCooldown", 0x1406843f0),
    ("GetSocketCount", 0x140684490),
    ("GetAOERange", 0x140684530),
    ("GetMaxSeekDistance", 0x1406845d0),
    ("GetSpeedMultiplier", 0x140684670),
    ("GetScanMultiplier", 0x140684710),
    ("GetHealthMultiplier", 0x1406847b0),
    ("GetCustomization", 0x140684850),
];

impl UserData for ScientistScanBotProfile {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        // FUN_1406842b0: `scanTimeMS + processingTimeMS`.
        m.add_method("GetScanTime", |_, this, ()| Ok(this.row.scan_time_ms.wrapping_add(this.row.processing_time_ms)));
        for &(name, addr) in PROFILE_NOT_BUILT {
            m.add_function(name, move |_, _: MultiValue| -> mlua::Result<()> {
                Err(mlua::Error::runtime(format!(
                    "ScientistScanBotProfile:{name} is not implemented (client FUN_{addr:x})"
                )))
            });
        }
        // FUN_140678f90 is not traced.
        m.add_meta_function(MetaMethod::Eq, |_, _: MultiValue| -> mlua::Result<()> {
            Err(mlua::Error::runtime("ScientistScanBotProfile.__eq is not implemented (client FUN_140678f90)"))
        });
    }
}

/// A path index argument the client reads with `FUN_140056d60` when argument 1 is given, else the active path.
fn path_arg(args: &MultiValue, active: u32) -> i64 {
    match args.front() {
        Some(Value::Integer(i)) => *i,
        Some(Value::Number(n)) => *n as i64,
        _ => i64::from(active),
    }
}

/// A path argument read as the client reads an optional one: `lua_tointeger` of argument 1 when it is given and not
/// nil (numbers truncate, numeric strings convert, anything else is 0), else `active`.
fn opt_path_arg(args: &MultiValue, active: u32) -> i64 {
    match args.front() {
        None | Some(Value::Nil) => i64::from(active),
        v => i64::from(int_arg(v) as i32),
    }
}

/// `PlayerPathLib.GetPathLevelData(nLevel[, ePath])` (`FUN_1406ee2c0`): the path's level row (`FUN_140491cf0`, the
/// path's `PathLevel.tbl` row `nLevel - 1`; the path is argument 2, else the active one) as `{ nPathType, nLevel =
/// pathLevel, nXp = pathXP, tRewards }`, with the rewards [`level_rewards`] lists; nil without a world, a local
/// player, a manager or the row.
fn path_level_data(lua: &Lua, args: MultiValue) -> mlua::Result<Value> {
    let Some(u) = units(lua) else { return Ok(Value::Nil) };
    let Some(p) = u.paths().filter(|_| u.player().is_some()) else { return Ok(Value::Nil) };
    let level = int_arg(args.front()) as i32 as u32;
    let path = match args.get(1) {
        None | Some(Value::Nil) => p.active,
        v => int_arg(v) as i32 as u32,
    };
    let Some((xp, row_level)) = u.path_level_at(path, level) else { return Ok(Value::Nil) };
    let t = lua.create_table()?;
    t.set("nPathType", path as i32)?;
    t.set("nLevel", row_level)?;
    t.set("nXp", xp)?;
    t.set("tRewards", level_rewards(lua, &u, path, level)?)?;
    Ok(Value::Table(t))
}

/// `FUN_1406ee640(L, element + 8)`: the level's `PathReward.tbl` rows (type 0 whose `PathLevel.tbl` row is this
/// path's at this level, in table order) as an array, empty without a world or a local player. A row whose
/// prerequisite the player does not meet (`DAT_140c659a0` vtable `+0x18`) is left out; each other row adds, in
/// this order:
/// - for an item: `{ eType = 0, itemReward = Item, nCount = count or 1 }`;
/// - for a spell: `{ eType = 1, splReward = Spell }` (`FUN_1403d3470`);
/// - for a quest the client knows (`FUN_1405a8a40`): `{ eType = 3, queReward = Quest }` (`FUN_140663030`);
/// - for a `CharacterTitle.tbl` row (`FUN_1401f1860`): `{ eType = 2, strTitleName }`, its text with the player as
///   `self` (`FUN_1403ca5f0`);
/// - for a `PathScientistScanBotProfile.tbl` row (`FUN_1402215c0`): `{ eType = 4, sbpReward }`, a
///   `Game.ScientistScanBotProfile`.
///
/// **PROVISIONAL**: a prerequisite this crate cannot check counts as met; `itemReward` is left out for an item
/// without an `Item2.tbl` row (what `FUN_140415c70` pushes for none is not traced).
fn level_rewards(lua: &Lua, u: &Units, path: u32, level: u32) -> mlua::Result<Table> {
    rewards(lua, u, |r| r.reward_type == 0 && r.level == Some((path, level)))
}

/// The same for an episode's rewards (type 2).
pub(crate) fn episode_rewards(lua: &Lua, u: &Units, episode: u32) -> mlua::Result<Table> {
    rewards(lua, u, |r| r.reward_type == 2 && r.object_id == episode)
}

fn rewards(lua: &Lua, u: &Units, listed: impl Fn(&PathRewardRow) -> bool) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    let Some(player) = u.player() else { return Ok(out) };
    for r in u.path_rewards.iter().filter(|r| listed(r)) {
        if r.prerequisite != 0 && !u.check_prerequisite(player, r.prerequisite).unwrap_or(true) {
            continue;
        }
        if r.item != 0 {
            let e = lua.create_table()?;
            e.set("eType", 0)?;
            if crate::item::data(lua).items.contains_key(&r.item) {
                e.set("itemReward", crate::item::LuaItem::Data(r.item))?;
            }
            e.set("nCount", if r.count != 0 { r.count } else { 1 })?;
            out.raw_push(e)?;
        }
        if r.spell != 0 {
            let e = lua.create_table()?;
            e.set("eType", 1)?;
            e.set("splReward", crate::buff::LuaSpell(r.spell))?;
            out.raw_push(e)?;
        }
        if u.quest_known(r.quest) {
            let e = lua.create_table()?;
            e.set("eType", 3)?;
            e.set("queReward", crate::quest::LuaQuest(r.quest))?;
            out.raw_push(e)?;
        }
        if u.titles.borrow().rows.contains_key(&r.title) {
            let e = lua.create_table()?;
            e.set("eType", 2)?;
            e.set("strTitleName", crate::character_title::title_text(lua, r.title))?;
            out.raw_push(e)?;
        }
        if let Some(&row) = u.scanbot_profiles.get(&r.scanbot_profile) {
            let e = lua.create_table()?;
            e.set("eType", 4)?;
            e.set("sbpReward", ScientistScanBotProfile { id: r.scanbot_profile, row })?;
            out.raw_push(e)?;
        }
    }
    Ok(out)
}

impl ApiModule for PlayerPathLib {
    fn name(&self) -> &'static str {
        "PlayerPathLib"
    }

    fn preload(&self) -> bool {
        true
    }

    fn build(&self, lua: &Lua) -> mlua::Result<Table> {
        let t = lua.create_table()?;
        // 0x1406f0740: `mgr + 0x08` as a number, nil without a manager.
        t.set(
            "GetPlayerPathType",
            lua.create_function(|lua, ()| Ok(units(lua).and_then(|u| u.paths()).map(|p| p.active)))?,
        )?;
        // FUN_1406edea0 / FUN_1406eddd0: `GetPathXP([ePath])` / `GetPathLevel([ePath])`, the path's XP / level (0
        // outside 0..3); 1 without a world, a local player or a manager.
        for (name, level) in [("GetPathXP", false), ("GetPathLevel", true)] {
            t.set(
                name,
                lua.create_function(move |lua, args: MultiValue| {
                    let Some(u) = units(lua) else { return Ok(1) };
                    let Some(p) = u.paths().filter(|_| u.player().is_some()) else { return Ok(1) };
                    let i = path_arg(&args, p.active);
                    Ok(match usize::try_from(i).ok().filter(|&i| i < 4) {
                        Some(i) if level => p.level[i],
                        Some(i) => p.xp[i],
                        None => 0,
                    })
                })?,
            )?;
        }
        // FUN_1406edf70: `GetPathXPAtLevel(nLevel[, ePath])`, `PathLevel.tbl` `pathXP` of the path's row for that
        // level (FUN_140491cf0: the path's rows in table order, `rows[nLevel - 1]`), 0 when there is no such row;
        // 1 without a world, a local player or a manager.
        t.set(
            "GetPathXPAtLevel",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua) else { return Ok(1) };
                let Some(p) = u.paths().filter(|_| u.player().is_some()) else { return Ok(1) };
                let num = |v: Option<&Value>| match v {
                    Some(Value::Integer(i)) => Some(*i),
                    Some(Value::Number(n)) => Some(*n as i64),
                    _ => None,
                };
                let level = num(args.front()).unwrap_or(0) as u32;
                let path = num(args.get(1)).map_or(p.active, |i| i as u32);
                let xp = u
                    .path_levels
                    .get(&path)
                    .and_then(|rows| level.checked_sub(1).and_then(|i| rows.get(i as usize)))
                    .map_or(0, |r| r.0);
                Ok(xp)
            })?,
        )?;
        // FUN_1406f1430: `IsPathUnlocked(ePath)`, bit `ePath` of `mgr + 0x0c`; nothing without a manager or for a
        // path index of 4 or more.
        t.set(
            "IsPathUnlocked",
            lua.create_function(|lua, args: MultiValue| {
                let Some(p) = units(lua).and_then(|u| u.paths()) else { return Ok(MultiValue::new()) };
                let i = path_arg(&args, 0);
                if i >= 4 {
                    return Ok(MultiValue::new());
                }
                let bit = (p.unlocked >> (i as u32 & 0x1f)) & 1 != 0;
                Ok(MultiValue::from_vec(vec![Value::Boolean(bit)]))
            })?,
        )?;
        // FUN_1406ef240: whether the scanbot is out (`mgr + 0xc0`), with a local player whose active path is
        // Scientist; nothing otherwise.
        t.set(
            "ScientistHasScanBot",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.player().is_some()) else { return Ok(MultiValue::new()) };
                let Some(p) = u.paths().filter(|p| p.active == 2) else { return Ok(MultiValue::new()) };
                Ok(MultiValue::from_vec(vec![Value::Boolean(p.scanbot != 0)]))
            })?,
        )?;
        // FUN_1406ef450: the `PathScientistScanBotProfile.tbl` row of `path.scientistScanbotProfile` (FUN_1402215c0)
        // for a Scientist; nothing otherwise or without the row.
        t.set(
            "ScientistGetScanBotProfile",
            lua.create_function(|lua, ()| {
                let Some(u) = scientist(lua) else { return Ok(MultiValue::new()) };
                let id = scanbot_profile(lua);
                let Some(row) = u.scanbot_profiles.get(&id).copied() else { return Ok(MultiValue::new()) };
                let profile = lua.create_userdata(ScientistScanBotProfile { id, row })?;
                Ok(MultiValue::from_vec(vec![Value::UserData(profile)]))
            })?,
        )?;
        // FUN_1406ef1f0: `ScientistToggleScanBot([nProfileId])`, for a Scientist: a nonzero id becomes
        // `path.scientistScanbotProfile` (FUN_1405711b0), then FUN_1405712a0 dismisses or deploys the scanbot.
        // **PROVISIONAL**: the variable's range (1..0x7fffffff) is not enforced on the id.
        t.set(
            "ScientistToggleScanBot",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = scientist(lua) else { return Ok(()) };
                let id = int_arg(args.front()) as i32;
                if id != 0 {
                    let host = crate::host::host(lua);
                    let value = CVar::Number(f64::from(id));
                    host.cvars.borrow_mut().set(crate::cvars::SCANBOT_PROFILE, value);
                }
                u.toggle_scanbot(scanbot_profile(lua));
                Ok(())
            })?,
        )?;
        // FUN_1406f0780: with a path manager, the path action (`Units::path_action`).
        t.set(
            "PathAction",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.path_action(scanbot_profile(lua));
                }
                Ok(())
            })?,
        )?;
        // FUN_1406f0b30: `{ tPaths = { [0..3] = { bUnlocked, nLevel, nXp, bActive } }, fCooldownRemaining,
        // monCooldownBypassCost }` (unlocked bit, level `mgr + 0x20 + 4i`, XP `mgr + 0x10 + 4i` and `mgr + 0x08`; FUN_140527540; GameFormula 2366 `dataint01`
        // Service Tokens); nil without a manager. **PROVISIONAL**: the client also needs `DAT_140c65968`, taken to
        // exist with the manager.
        t.set(
            "GetPathStatuses",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let Some(p) = u.paths() else { return Ok(Value::Nil) };
                let paths = lua.create_table()?;
                for i in 0..4u32 {
                    let e = lua.create_table()?;
                    e.set("bUnlocked", p.unlocked & (1 << i) != 0)?;
                    e.set("nLevel", p.level[i as usize])?;
                    e.set("nXp", p.xp[i as usize])?;
                    e.set("bActive", p.active == i)?;
                    paths.set(i, e)?;
                }
                let t = lua.create_table()?;
                t.set("tPaths", paths)?;
                t.set("fCooldownRemaining", u.path_change_cooldown(&p) as f64)?;
                let cost = u.formulas().int(PATH_SWAP_FORMULA, 1, 0);
                t.set("monCooldownBypassCost", crate::money::Money::account(SERVICE_TOKENS, i64::from(cost)))?;
                Ok(Value::Table(t))
            })?,
        )?;
        // FUN_1406f1190 -> FUN_140527540: the swap cooldown left in seconds (`Units::path_change_cooldown`), nil
        // with no connection. PROVISIONAL: the connection is taken to be the store, and nil is also given without a
        // path manager (the client reads `DAT_140c65970 + 0x30` unchecked).
        t.set(
            "GetPathChangeCooldown",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(None) };
                Ok(u.paths().map(|p| u.path_change_cooldown(&p) as f64))
            })?,
        )?;
        // FUN_1406f11f0: the swap cooldown's bypass cost, GameFormula 2366 `dataint01` (0 without the row) in
        // Service Tokens (money type 15, account currency 9); without a path manager the client returns no value,
        // given here as nil.
        t.set(
            "GetPathChangeCooldownBypassCost",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.paths().is_some()) else { return Ok(None) };
                let cost = u.formulas().int(PATH_SWAP_FORMULA, 1, 0);
                Ok(Some(crate::money::Money::account(SERVICE_TOKENS, i64::from(cost))))
            })?,
        )?;
        // 0x1406ef540: the scanbot (`mgr + 0xc0`) as a unit, when there is a world player, the active path
        // (`mgr + 0x08`) is Scientist (2) and the client knows the unit (`FUN_1403d90d0`); nil otherwise.
        t.set(
            "ScientistGetScanBotUnit",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua) else { return Ok(Value::Nil) };
                let Some(p) = u.paths().filter(|p| p.active == 2 && p.scanbot != 0) else { return Ok(Value::Nil) };
                if u.player().is_none() {
                    return Ok(Value::Nil);
                }
                crate::unit::push_unit(lua, &u, p.scanbot)
            })?,
        )?;
        // FUN_1406f08c0: the custom name of pet customization record (0, 0) (`FUN_1403a8810(world, 0, 0)`, which
        // creates an empty record when there is none), "" when it has none; nil unless the player's active path
        // (`DAT_140c65970 + 0x08`) is Scientist (2).
        t.set(
            "GetScannerName",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.paths().is_some_and(|p| p.active == 2)) else { return Ok(None) };
                Ok(Some(u.pet_customization(0, 0).name))
            })?,
        )?;
        // FUN_1406f09a0: `GetPathLevelCap([ePath])`, the path's number of `PathLevel.tbl` rows (FUN_140491e30; the
        // path is argument 1 through `lua_tointeger`, else the active one); nil without a manager.
        t.set(
            "GetPathLevelCap",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua) else { return Ok(None) };
                let Some(p) = u.paths() else { return Ok(None) };
                Ok(Some(u.path_level_cap(opt_path_arg(&args, p.active) as u32) as i32))
            })?,
        )?;
        // FUN_1406f0a40: `GetUnlockedPathLevelCap([ePath])`: without entitlement 10 (FUN_1403d2140(world, 10)),
        // GameFormula 1114 `dataint0` (1 without the row); with it, the path's cap (FUN_140491e30). nil without a
        // manager or a world.
        t.set(
            "GetUnlockedPathLevelCap",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua) else { return Ok(None) };
                let Some(p) = u.paths() else { return Ok(None) };
                let path = opt_path_arg(&args, p.active) as u32;
                if u.entitlement_count(crate::player_info::LEVEL_CAP_ENTITLEMENT) == 0 {
                    return Ok(Some(u.formulas().row(LOCKED_PATH_LEVEL_CAP_FORMULA).map_or(1, |r| r.ints[0] as i32)));
                }
                Ok(Some(u.path_level_cap(path) as i32))
            })?,
        )?;
        // FUN_1406ee080 / FUN_1406ee180: `GetPathXPForLevel([ePath])`, the XP into the current level (the XP less
        // the `pathXP` of the row it lands on, FUN_140491d60), and `GetPathXPForNextLevel([ePath])`, that level's span
        // (the next row's `pathXP`, FUN_140491cf0 at `pathLevel + 1`, less the row's; 0 without a next row). The XP
        // is 0 for a path outside 0..3; 1 without a world, a local player, a manager or a row.
        for (name, next) in [("GetPathXPForLevel", false), ("GetPathXPForNextLevel", true)] {
            t.set(
                name,
                lua.create_function(move |lua, args: MultiValue| {
                    let Some(u) = units(lua) else { return Ok(1) };
                    let Some(p) = u.paths().filter(|_| u.player().is_some()) else { return Ok(1) };
                    let path = opt_path_arg(&args, p.active) as i32;
                    let xp = usize::try_from(path).ok().and_then(|i| p.xp.get(i).copied()).unwrap_or(0);
                    let Some((row_xp, level)) = u.path_level_entry(path as u32, xp) else { return Ok(1) };
                    if !next {
                        return Ok(i64::from(xp as i32 - row_xp as i32));
                    }
                    Ok(u.path_level_at(path as u32, level.wrapping_add(1))
                        .map_or(0, |(next_xp, _)| i64::from(next_xp as i32 - row_xp as i32)))
                })?,
            )?;
        }
        // FUN_1406ee2c0: `GetPathLevelData(nLevel[, ePath])`.
        t.set("GetPathLevelData", lua.create_function(path_level_data)?)?;
        // FUN_1406f1310: a `Game.Money` of GameFormula 2365 `dataint0` (0 without the row) Service Tokens (money
        // type 15, account currency 9); no value without a manager. The client reads the row once and keeps it.
        t.set(
            "GetPathUnlockCost",
            lua.create_function(|lua, ()| {
                let Some(u) = units(lua).filter(|u| u.paths().is_some()) else { return Ok(MultiValue::new()) };
                let cost = u.formulas().row(PATH_UNLOCK_COST_FORMULA).map_or(0, |r| r.ints[0] as i32);
                let money = crate::money::Money::account(SERVICE_TOKENS, i64::from(cost));
                Ok(MultiValue::from_vec(vec![Value::UserData(lua.create_userdata(money)?)]))
            })?,
        )?;
        // FUN_1406ef2b0: for a Scientist with a world player, a `Game.ScientistScanBotProfile` of each
        // `PathScientistScanBotProfile.tbl` row the player has (FUN_1406f1910), in table order; an empty table
        // otherwise. PROVISIONAL: table order is taken to be `ID` order.
        t.set(
            "ScientistAllGetScanBotProfiles",
            lua.create_function(|lua, ()| {
                let t = lua.create_table()?;
                let Some(u) = scientist(lua) else { return Ok(t) };
                let mut ids: Vec<u32> = u.scanbot_profiles.keys().copied().collect();
                ids.sort_unstable();
                for id in ids {
                    if u.scanbot_profile_unlocked(id) {
                        let row = u.scanbot_profiles[&id];
                        t.raw_push(lua.create_userdata(ScientistScanBotProfile { id, row })?)?;
                    }
                }
                Ok(t)
            })?,
        )?;
        // FUN_1406ef4d0: `ScientistSetScanBotProfile(sbpProfile)`, for a Scientist with a world player: a profile the
        // player has (FUN_1406f1910) becomes `path.scientistScanbotProfile` (FUN_1405711b0).
        t.set(
            "ScientistSetScanBotProfile",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = scientist(lua) else { return Ok(()) };
                let Some(Value::UserData(ud)) = args.front() else { return Ok(()) };
                let Ok(profile) = ud.borrow::<ScientistScanBotProfile>().map(|p| p.id) else { return Ok(()) };
                if u.scanbot_profile_unlocked(profile) {
                    let value = CVar::Number(f64::from(profile));
                    crate::host::host(lua).cvars.borrow_mut().set(crate::cvars::SCANBOT_PROFILE, value);
                }
                Ok(())
            })?,
        )?;
        // FUN_1406f0800: `SetScannerName(strName)`, with a manager, a world and the Scientist path: argument 1 as
        // `lua_tostring` reads it, sent with 0x068C (FUN_140398540). PROVISIONAL: an argument that is neither a string
        // nor a number (no name) sends nothing.
        t.set(
            "SetScannerName",
            lua.create_function(|lua, args: MultiValue| {
                let Some(u) = units(lua).filter(|u| u.paths().is_some_and(|p| p.active == SCIENTIST)) else {
                    return Ok(());
                };
                let name = match args.front() {
                    Some(Value::String(s)) => s.to_string_lossy().to_string(),
                    Some(v @ (Value::Integer(_) | Value::Number(_))) => {
                        lua.coerce_string(v.clone())?.map_or_else(String::new, |s| s.to_string_lossy().to_string())
                    }
                    _ => return Ok(()),
                };
                u.set_scanner_name(scanbot_profile(lua), &name);
                Ok(())
            })?,
        )?;
        // FUN_1406f07c0: with a path manager and a world, `Units::path_action2`.
        t.set(
            "PathAction2",
            lua.create_function(|lua, ()| {
                if let Some(u) = units(lua) {
                    u.path_action2(scanbot_profile(lua));
                }
                Ok(())
            })?,
        )?;
        // FUN_1406ee560: `GetPathEpisodeForZone([ePath])`.
        t.set("GetPathEpisodeForZone", lua.create_function(crate::path_episode::path_episode_for_zone)?)?;
        // FUN_1406ef590 / FUN_1406ef710: the explorer's node hint.
        t.set("CanExplorerShowHint", lua.create_function(crate::path_episode::can_explorer_show_hint)?)?;
        t.set("ExplorerShowHint", lua.create_function(crate::path_episode::explorer_show_hint)?)?;
        // FUN_1406eda40: the current episode (`mgr + 0x58`), nil without a world player, manager or episode.
        t.set("GetCurrentEpisode", lua.create_function(|lua, ()| Ok(crate::path_episode::current_episode(lua)))?)?;
        // FUN_1406edaa0: `GetEpisodes([ePath])`, the path's episodes the player has under way.
        t.set("GetEpisodes", lua.create_function(crate::path_episode::episodes)?)?;
        // FUN_1406ef8d0 / FUN_1406eff70 / FUN_1406effe0 / FUN_1406f0270: the Settler hubs (`crate::settler_hub`).
        t.set("GetSettlerHubValues", lua.create_function(crate::settler_hub::settler_hub_values)?)?;
        t.set("GetCurrentSettlerHubMission", lua.create_function(crate::settler_hub::current_settler_hub_mission)?)?;
        t.set(
            "GetCurrentSettlerInfrastructure",
            lua.create_function(crate::settler_hub::current_settler_infrastructure)?,
        )?;
        t.set(
            "GetInfrastructureStatusForMission",
            lua.create_function(crate::settler_hub::infrastructure_status_for_mission)?,
        )?;
        crate::catalog::set_library_constants(lua, &t, "PlayerPathLib")?;
        Ok(t)
    }
}

#[cfg(test)]
mod tests {
    use super::level_row;

    #[test]
    fn the_level_is_the_last_row_at_or_below_the_xp() {
        let rows = [(0, 1), (30, 2), (120, 3), (270, 4), (480, 5)];
        assert_eq!(level_row(&rows, 0), Some(1));
        assert_eq!(level_row(&rows, 29), Some(1));
        assert_eq!(level_row(&rows, 30), Some(2));
        assert_eq!(level_row(&rows, 200), Some(3));
        assert_eq!(level_row(&rows, 480), Some(5));
        assert_eq!(level_row(&rows, 100_000), Some(5));
        assert_eq!(level_row(&[], 10), None);
    }
}
