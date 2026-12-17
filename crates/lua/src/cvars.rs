//! The client's own console variables, with the defaults their static initializers set.
//!
//! Each console variable is a static object (vtable, name, a slot per settings layer at `+0x20`) that a dynamic
//! initializer registers under its name (`FUN_14019d520(DAT_140c63750 + 8, ..)`) and fills. `Apollo.GetConsoleVariable`
//! (`FUN_14011eb60`) reads slot `min(layer, *DAT_140c63750)`; every initializer below fills all slots alike.
//! Integer variables use vtable `PTR_FUN_140b55dd8`, booleans `PTR_FUN_140b55238`.
//!
//! Only the `hud.*` group (`FUN_140942280` .. `FUN_140942ba0`, the HUD display options `OptionsInterface` reads) and
//! `player.moveSpeed` (`FUN_14093ddc0`, vtable `PTR_FUN_140b55200`: the `GameLib.CodeEnumMoveSpeed` the player moves
//! at, 2 `Sprint` in every slot, which `Unit:GetPlayerMovementSpeed` answers), `tutorial.visibilityFlags` and the input
//! manager's `input.cascadeModifiers` / `input.doubleClickTime`, `path.scientistScanbotProfile` and the addon manager's
//! `ui.ignoreAPIVersionMismatchThreshold` are listed so far; any other name stays unknown (nil) until it is traced.
//! Values the player saved in the client's settings file are not loaded. Every variable here has one value: the
//! client's layers are not kept apart.

use std::collections::HashMap;

use crate::host::CVar;

/// `(name, default, initializer)`.
const BUILTIN: &[(&str, CVar, u64)] = &[
    ("hud.myUnitFrameDisplay", CVar::Number(1.0), 0x1409_42280),
    ("hud.focusTargetFrameDisplay", CVar::Number(0.0), 0x1409_42320),
    ("hud.targetOfTargetFrameDisplay", CVar::Number(0.0), 0x1409_423a0),
    ("hud.skillsBarDisplay", CVar::Number(0.0), 0x1409_42420),
    ("hud.resourceBarDisplay", CVar::Number(0.0), 0x1409_424a0),
    ("hud.secondaryLeftBarDisplay", CVar::Number(0.0), 0x1409_42520),
    ("hud.secondaryRightBarDisplay", CVar::Number(0.0), 0x1409_425a0),
    ("hud.mountButtonDisplay", CVar::Number(0.0), 0x1409_42620),
    ("hud.dataChronButtonDisplay", CVar::Number(0.0), 0x1409_426a0),
    ("hud.xpBarDisplay", CVar::Number(0.0), 0x1409_42720),
    ("hud.timeDisplay", CVar::Number(0.0), 0x1409_427a0),
    ("hud.healthTextDisplay", CVar::Number(0.0), 0x1409_42820),
    ("hud.chatWindowDisplay", CVar::Number(0.0), 0x1409_428a0),
    ("hud.questTrackerDisplay", CVar::Number(0.0), 0x1409_42920),
    ("hud.datachronDisplay", CVar::Number(0.0), 0x1409_429a0),
    ("hud.challengeDisplay", CVar::Number(0.0), 0x1409_42a20),
    ("hud.minimapDisplay", CVar::Number(0.0), 0x1409_42aa0),
    ("hud.healthTextOnMouseOver", CVar::Bool(true), 0x1409_42b20),
    ("hud.unitTooltipDisplay", CVar::Number(0.0), 0x1409_42ba0),
    ("player.moveSpeed", CVar::Number(2.0), 0x1409_3ddc0),
    ("tutorial.visibilityFlags", CVar::Number(-1.0), 0x1409_373c0),
    // The input manager's lookup (`spec/rules/key-bindings.md` §6.3, §6.4).
    ("input.cascadeModifiers", CVar::Bool(true), 0x1409_4b190),
    ("input.doubleClickTime", CVar::Number(250.0), 0x1409_4b0e0),
    // The Scientist's scanbot profile (`DAT_140c4d450`, slots `DAT_140c4d470`; integer, min 1, max 0x7fffffff), the
    // `PathScientistScanBotProfile.tbl` row `PlayerPathLib` deploys (`path`).
    ("path.scientistScanbotProfile", CVar::Number(1.0), 0x1409_47b40),
    // The addon API version up to which out-of-date addons load anyway (`DAT_140c3da60`; integer, max 10000), which
    // the Options screen's `SetGlobalAddonIgnoreVersion` sets (`addon::IGNORE_API_VERSION_CVAR`).
    ("ui.ignoreAPIVersionMismatchThreshold", CVar::Number(0.0), 0x1409_388c0),
];

/// `player.moveSpeed`.
pub(crate) const PLAYER_MOVE_SPEED: &str = "player.moveSpeed";

/// `path.scientistScanbotProfile`.
pub(crate) const SCANBOT_PROFILE: &str = "path.scientistScanbotProfile";

/// The built-in variables with their defaults.
pub(crate) fn builtin() -> HashMap<String, CVar> {
    BUILTIN.iter().map(|(name, value, _)| (name.to_string(), value.clone())).collect()
}
