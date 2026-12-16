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
//! Not yet: the Explorer, Scientist, Settler and Soldier state, and the level caps and costs.

use mlua::{Lua, MultiValue, Table, Value};
use openstar_wire::{PathChangeResult, PathInitialization, PathUnlockResult, PathXp, ScanBotState, UnitPath};

use crate::module::ApiModule;
use crate::ui_event::EventArg;
use crate::unit::{units, Units};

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
    /// The client clock (ms) when 0x06BC arrived, which with `last_change_days` stands in for `+0x30`.
    pub arrived_ms: u32,
}

/// `GameFormula.tbl` 2366: the path swap cooldown in seconds (`dataint0`) and its Service Token bypass cost
/// (`dataint01`).
const PATH_SWAP_FORMULA: u32 = 0x93e;
/// `AccountCurrencyType` 9, the Service Tokens the bypass costs.
const SERVICE_TOKENS: i32 = 9;

/// `PathLevel.tbl` per path (`pathTypeEnum`): `(pathXP, pathLevel)` in table order, which `FUN_140491d60` searches.
pub type PathLevels = std::collections::HashMap<u32, Vec<(u32, u32)>>;

/// `FUN_140491d60(path, xp)`: the row a binary search over the path's rows ends on, the last whose `pathXP` is at
/// most `xp`; the first row when `xp` is below them all, none for a path with no rows.
fn level_row(rows: &[(u32, u32)], xp: u32) -> Option<u32> {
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
    Some(rows[lo.min(n - 1)].1)
}

impl Units {
    /// The same store with these `PathLevel.tbl` rows.
    pub fn with_path_levels(mut self, levels: PathLevels) -> Units {
        self.path_levels = levels;
        self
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
    /// The old manager's episodes move to the new one; there are none yet.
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
        });
        self.fire("PlayerPathRefresh", Vec::new());
    }

    /// The path swap cooldown left in seconds (`FUN_140527540`): GameFormula 2366 `dataint0` less the whole
    /// seconds since the last change (`mgr + 0x30`), 0 once it has passed (or for a change in the future, which
    /// the client's unsigned division also treats as passed). **PROVISIONAL**: `+0x30` is 0x06BC's offset from
    /// the wall clock on arrival (`FUN_1401e82f0`); here the time since is measured on the client clock.
    pub fn path_change_cooldown(&self, p: &PlayerPaths) -> u64 {
        let since_arrival = f64::from(self.clock().wrapping_sub(p.arrived_ms)) / 1000.0;
        let since_change = since_arrival - f64::from(p.last_change_days) * 86_400.0;
        let duration = u64::from(self.formulas().int(PATH_SWAP_FORMULA, 0, 0));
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
            EventArg::Str(crate::pregame::weasel_named(format, &[(var, value)]))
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

/// A path index argument the client reads with `FUN_140056d60` when argument 1 is given, else the active path.
fn path_arg(args: &MultiValue, active: u32) -> i64 {
    match args.front() {
        Some(Value::Integer(i)) => *i,
        Some(Value::Number(n)) => *n as i64,
        _ => i64::from(active),
    }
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
        // FUN_1406f0b30: `{ tPaths = { [0..3] = { bUnlocked, bActive } }, fCooldownRemaining,
        // monCooldownBypassCost }` (unlocked bit and `mgr + 0x08`; FUN_140527540; GameFormula 2366 `dataint01`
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
        // FUN_1406eda40: the current episode (`mgr + 0x58`), nil without a world player, manager or episode.
        t.set("GetCurrentEpisode", lua.create_function(|lua, ()| Ok(crate::path_episode::current_episode(lua)))?)?;
        // FUN_1406edaa0: `GetEpisodes([ePath])`, the path's episodes the player has under way.
        t.set("GetEpisodes", lua.create_function(crate::path_episode::episodes)?)?;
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
