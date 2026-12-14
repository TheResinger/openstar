---
opcode: 0x0219
name: CinematicMessage0219
direction: S2C
client_functions:
  read: FUN_14007c340
  dispatcher: 0x1403eec59
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405ccde0, FUN_1404d7a10, FUN_1403a25c0, FUN_14039eff0, FUN_1404daac0, FUN_1404dab80, FUN_1404dac20, FUN_1404dacf0, FUN_1404dad90, FUN_1404792b0, FUN_14053a990, FUN_1406139c0
status: derived
date: 2026-11-18
---

# 0x0219 CinematicMessage0219 (S2C)

Schedules cinematic timeline command kind `0x1f` (`31`) to set `*(uint32_t *)(director + 0x50) = allow_world_input` (`0` or `1`), toggling whether player movement, dash, hotkeys, unit interaction indicators, `"SubZoneChanged"` UI events, and normal world audio remain enabled during an active cinematic / scripted camera.

**Where in the flow:** in world during cinematic setup or playback (`director + 0x50` defaults to `0` on [0x0232](0x0232-CinematicNotify.md) `FUN_1405cd990` and teardown `FUN_1405ccb20`). Strictly **S2C** (`FUN_14006c290` at `0x14006ea98..0x14006eac4` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007c340`; world S2C jump-table slot `0x1403f1a24` dispatches to `0x1403eec59..0x1403eec6d`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 1 | bits | `allow_world_input` | Interactive cinematic mode flag (`+0x04`, stored at `director + 0x50`): `1` = allow player movement, dash, hotkeys, interaction prompts, subzone UI events, and normal audio while the cinematic/scripted camera runs; `0` = standard non-interactive cinematic lock |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`); `bits` = unsigned 1-bit flag (`FUN_14006c090(..., 1)`). Total payload size is **33 bits** (reader `FUN_14007c340` is shared with [0x022B](0x022B-CinematicMessage022B.md)).

## Behaviour

### 1. Timeline Queueing and Execution (`0x1403eec59..0x1403eec6d`, `FUN_1405cd200` Case `0x1f`)

1. `0x1403eec59..0x1403eec6d` builds `cmd` with `cmd.kind = 0x1f` (`31`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = allow_world_input` and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)` (high confidence).
2. In `FUN_1405cd200` case `0x1f` (`0x1405cd7e3..0x1405cd7f9`), `D = *(world + 0x7198)` writes `*(uint32_t *)(D + 0x50) = cmd.u32_08` (`0` or `1`) (high confidence).

### 2. Exhaustive Client Effects of `director + 0x50` (`allow_world_input == 1` vs `0`)

Instruction-level search across `WildStar64.exe` (`[reg + 0x50]` on `*(world + 0x7198)`) proves every subsystem gated by `D + 0x50` (high confidence):

1. **Unblocks hotkeys and UI input actions (`FUN_1405ccde0` -> `FUN_1404d7a10`):**
   - `FUN_1405ccde0(D)` (`0x1405ccde0..0x1405cce40`, "is cinematic input-locked?") normally returns `1` whenever pre-start hold (`+0x1c`), actor wait (`+0x24`), world wait (`+0x28`), timeline start (`+0x18`), or a scripted camera (`world + 0x71a8`) is active, **except** at `0x1405cce2f`: if `*(int *)(D + 0x50) != 0`, `FUN_1405ccde0` unconditionally returns `0`.
   - `FUN_1404d7a10` (`0x1404d7a38`) suppresses all input bindings except action `7` (`Escape` -> [0x0721](0x0721-CinematicTransitionReady.md) cancel attempt) when `FUN_1405ccde0(D) != 0`. Setting `allow_world_input = 1` restores normal hotkey/action processing.
2. **Allows fixed-camera player movement and directional dash (`FUN_1403a25c0`, `FUN_14039eff0`, `FUN_1404daac0..FUN_1404dad90`):**
   - Normally an active scripted camera (`*(world + 0x71a8) != 0`) blocks player movement and dash. When `*(int *)(D + 0x50) != 0`, `FUN_1403a25c0`, `FUN_14039eff0`, and the dash handlers (`FUN_1404daac0`, `FUN_1404dab80`, `FUN_1404dac20`, `FUN_1404dacf0`, `FUN_1404dad90`) permit player movement and dash while decoupling movement axes from mouse-look camera rotation (using the same fixed/side-scroller camera-relative basis as `world + 0x7918 != 0`).
3. **Preserves unit overhead interaction/activation prompts (`FUN_1404792b0`):**
   - `FUN_1404792b0` suppresses unit overhead interaction prompts when `*(world + 0x71a8) != 0` **only** if `D == NULL || *(int *)(D + 0x50) == 0`; with `allow_world_input == 1`, prompts stay visible.
4. **Preserves `"SubZoneChanged"` Lua UI events (`FUN_14053a990`):**
   - `FUN_14053a990` suppresses `"SubZoneChanged"` while `*(world + 0x71a8) != 0` unless `*(int *)(D + 0x50) != 0`.
5. **Suppresses cinematic audio ducking (`FUN_1406139c0`):**
   - `FUN_1406139c0` fires cinematic audio ducking state transitions (`0x87`/`0x88` for scripted camera active/inactive and `0x85`/`0x86` for cinematic active/inactive) only while `*(int *)(D + 0x50) == 0`; setting `allow_world_input = 1` keeps normal gameplay audio mix active (and exits ducking if already active).

## Second-reading verification

- **Confirmed:** S2C-only registration; 33-bit `{u32, 1-bit}` wire layout (`FUN_14007c340`); command kind `0x1f` (`FUN_1405ccf20`); `director + 0x50` write in `FUN_1405cd200`; `FUN_1405ccde0` returning `0` when `+0x50 != 0`; reset to `0` on `0x0232` (`FUN_1405cd990`) and teardown (`FUN_1405ccb20`).
- **Corrected / completed:**
  1. Traced all five downstream client subsystems reading `director + 0x50` (`FUN_1404d7a10` hotkeys, `FUN_1403a25c0`/`FUN_14039eff0`/`FUN_1404daac0..1404dad90` fixed-camera movement & dash, `FUN_1404792b0` unit interaction indicators, `FUN_14053a990` `"SubZoneChanged"` UI events, and `FUN_1406139c0` audio ducking), establishing that `0x0219` controls interactive scripted-camera sequences (such as fixed-camera playable segments).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 33-bit wire layout, `director + 0x50` storage, and all five gameplay/UI/audio gating effects.
- **Unproven from client binary alone:**
  1. Which specific retail encounters or fixed-camera quest rooms set `allow_world_input = 1` via `0x0219` (capture verification pending).

## Evidence

- Registry entry: opcode 537 (`0x0219`, `0x14006ea98..0x14006eac4`).
- Capture verification is pending.
