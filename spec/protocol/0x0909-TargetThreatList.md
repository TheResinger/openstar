---
opcode: 0x0909
name: TargetThreatList
direction: S2C
client_functions:
  read: FUN_140098080
  handler: FUN_14055c0f0
  dispatch_case: 0x1403ed6c1
  uses: FUN_1403d90d0, FUN_14042e1f0
status: derived
date: 2026-11-18
---

# 0x0909 TargetThreatList (S2C)

Delivers up to five threat-table entries for the controlled unit's current target, rebuilds the client's staged threat vector (`world+0x66e8` / `+0x66f0`) with the target's own current target (`unit+0x108`, set by [0x0908](0x0908-UnitTargetThreat.md)) pinned to slot 0, and fires `TargetThreatListUpdated(unit1, threat1, ..., unit5, threat5)`.

**Where in the flow:** in world: sent to a player for the unit they currently have targeted ([0x0185](0x0185-TargetUnitChanged.md)) when that unit is engaged in combat and its threat table changes, or to clear the threat list when combat ends. See [_COMBAT.md](_COMBAT.md#creature-engagement-and-leaving-combat).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | unit (`+0x00`) whose threat table is reported; dropped unless the unit exists and equals the controlled unit's current target (`ctrl+0x108`) |
| 1 | 5 x 32 | u32[5] | `threat_unit_ids` | 20 raw bytes (`+0x04..+0x17`): up to 5 unit ids on `unit`'s threat table; in the secondary append pass, the first `0` stops iteration |
| 2 | 5 x 32 | u32[5] | `threat_values` | 20 raw bytes (`+0x18..+0x2b`): parallel 32-bit threat amounts for `threat_unit_ids[0..4]`, passed to Lua as signed 32-bit integers (`i`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Dispatcher target gate (`0x1403ed6c1..0x1403ed6fa`):** resolves `unit = FUN_1403d90d0(world, unit_id)` and checks `ctrl = *(world+0x6490)`. If `unit` is null, `ctrl` is null (unless `unit_id == 0`), or `*(u32*)(ctrl+0x108) != unit_id`, the message is ignored without touching `world+0x66e8` or firing an event.
- **Rebuilding `world+0x66e8` (`FUN_14055c0f0`):**
  1. Resets `*(u64*)(world+0x66f0) = 0` (element count of 8-byte `{u32 unit_id, u32 threat}` pairs in `world+0x66e8`).
  2. **Primary target pinned to slot 0 (`0x14055c137..0x14055c1df`):** reads `primary_id = *(u32*)(unit+0x108)` (set by [0x0908](0x0908-UnitTargetThreat.md)). If `primary_id != 0`, scans all five `threat_unit_ids[0..4]` (without stopping on `0`) for `primary_id`, pairs it with the matching `threat_values[k]` (or `0` if `primary_id` is absent from all five wire slots), and writes `{primary_id, threat}` into slot 0 of `world+0x66e8`.
  3. **Remaining wire slots (`0x14055c1df..0x14055c279`):** iterates `k = 0..4` over `threat_unit_ids[k]`:
     - Breaks out of the loop immediately at the first `threat_unit_ids[k] == 0` (unused trailing entries must be `0`, and valid non-zero entries must be packed contiguously from index 0).
     - Skips `threat_unit_ids[k]` when it equals `primary_id` so the primary target is not duplicated.
     - Appends `{threat_unit_ids[k], threat_values[k]}` to `world+0x66e8`.
  4. **Event emission (`FUN_14042e1f0`):** clamps the staged count to `5` (dropping a 6th entry if `primary_id != 0` was absent from five non-zero wire slots), zero-fills unused slots up to 5, and calls `FUN_1400ea3e0(*(world+0x7340), "TargetThreatListUpdated", "UiUiUiUiUi", id1, val1, id2, val2, id3, val3, id4, val4, id5, val5)`. Format `"U"` pushes a `Unit` userdata or `nil` when the id is `0` or unknown; format `"i"` pushes a signed 32-bit integer (values above `0x7fffffff` appear negative in Lua, matching retail addon workarounds in `ZThreat.lua:157`).
- **No polling getter; local target-change reset:** instruction search across `WildStar64.exe` confirms nothing reads `world+0x66e8` outside `FUN_14055c0f0`, `FUN_14042e1f0`, and world ctor/dtor (`FUN_1403e1400` / `FUN_1403e3350`). When the player changes or clears their target locally (`FUN_14055b0e0`), the client sets `world+0x66f0 = 0`, calls `FUN_14042e1f0` (firing `TargetThreatListUpdated(nil, 0, ...)`), and sends C2S [0x0185](0x0185-TargetUnitChanged.md) — which tells the server which `unit_id` to stream `0x0909` for.
- **Ordering with `0x0908`:** send [0x0908](0x0908-UnitTargetThreat.md) *before* `0x0909` both when a creature acquires/switches target (so `unit+0x108` is pinned to slot 0) and when a creature clears target on combat exit (otherwise an all-zero `0x0909` still emits `(old_target, 0, nil, 0, ...)`).

## Confidence and open questions

- **High confidence (derived directly from client binary & retail Lua addons):** S2C-only registration (`0x1400751e7`), exclusive 44-byte reader `FUN_140098080` (`u32`, `u32[5]`, `u32[5]` via `FUN_140337160`), dispatcher target check (`0x1403ed6c1..0x1403ed6ee`), `unit+0x108` slot-0 pinning in `FUN_14055c0f0`, and 10-argument `"UiUiUiUiUi"` `TargetThreatListUpdated` signature (`FUN_14042e1f0`, confirmed by `Threat/Modules/Main.lua`, `ZThreat.lua`, `ThreatMeter/core.lua`).
- **Unproven from client binary alone:**
  1. Server threat-point formula/scaling (damage/healing-to-threat multiplier) and server-side send throttle cadence during active combat.
  2. Server ordering of wire slots `0..4` beyond contiguous non-zero packing (retail addons such as `ZThreat.lua:206-210` assume slot 0 is the aggro holder — guaranteed by `FUN_14055c0f0` when `unit+0x108` is set — and slot 1 is second-highest threat, so sorting wire entries in descending threat order satisfies all consumers).

## Evidence

- Registry entry: opcode 2313 (`0x1400751e7..0x140075213`).
- Capture verification is pending.
