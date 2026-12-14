---
opcode: 0x021A
name: CinematicMessage021A
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403ee93c
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_140003460, FUN_1403eb430, FUN_1401ffde0, FUN_1403e5210, FUN_1405ce500
status: derived
date: 2026-11-18
---

# 0x021A CinematicMessage021A (S2C)

Schedules cinematic timeline command kind `0x0d` to start a `FullScreenEffect.tbl` screen overlay (`FUN_1403eb430`) and record its ID on the cinematic director (`D + 0x60`) for automatic cleanup if the cinematic ends before an explicit stop.

**Where in the flow:** in world during cinematic setup or active playback, paired with [0x0223](0x0223-CinematicMessage0223.md) (which stops the effect via command kind `0x0e`). Strictly **S2C** (`FUN_14006c290` at `0x14006e726..0x14006e752` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007a040`; world S2C jump-table slot `0x1403f1a28` dispatches to `0x1403ee93c..0x1403ee94e`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `full_screen_effect_id` | `FullScreenEffect.tbl` row ID (`+0x00`), resolved via `FUN_1401ffde0`; **precedes `timeline_offset_ms` on the wire** |
| 1 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x04`), swapped into `cmd.offset_ms` (`+0x04`) before `FUN_1405ccf20` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **64 bits** (8 bytes).

## Behaviour

### 1. Word Swap and Timeline Queueing (`0x1403ee93c..0x1403ee94e` -> `FUN_1405ccf20`)

Unlike most cinematic timeline S2C messages (which transmit `timeline_offset_ms` first), `0x021A` and its stop counterpart [0x0223](0x0223-CinematicMessage0223.md) encode `full_screen_effect_id` in wire word 0 (`msg + 0x00`) and `timeline_offset_ms` in wire word 1 (`msg + 0x04`). The world handler swaps them when building the command record (high confidence):
- `cmd.kind` (`+0x00`) = `0x0d` (`13`)
- `cmd.offset_ms` (`+0x04`) = `msg.timeline_offset_ms` (`msg + 0x04`)
- `cmd.u32_08` (`+0x08`) = `msg.full_screen_effect_id` (`msg + 0x00`)

`FUN_1405ccf20(*(world + 0x7198), &cmd)` adds the director's relative timeline offset `*(int *)(D + 0x54)` (see [0x0226](0x0226-CinematicMessage0226.md)) to `cmd.offset_ms`, inserts a `0x48`-byte node into the time-sorted circular doubly-linked command list at `D + 0x80` (sentinel `*(D + 0x88)`), and—if the timeline clock `*(D + 0x18)` is already active—immediately runs `FUN_1405cd070(D)` to execute due commands and re-arm wakeup timer `D + 0xc0`.

### 2. Command Execution (`FUN_1405cd200` Case `0x0d`, `0x1405cd52f..0x1405cd567`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` executes two steps (high confidence):
1. **Director tracking (`D + 0x60`):** Appends `full_screen_effect_id` (`cmd + 0x08`) to the dynamic `u32` array at `D + 0x60` (`FUN_140003460(D + 0x60, &cmd.u32_08)`). When the cinematic ends (`FUN_1405ce500`), every ID still present in `D + 0x60` is stopped via `FUN_1403eb690(world, id, 0, 0)` and the array is cleared.
2. **Full-screen effect start (`FUN_1403eb430`):** Calls `FUN_1403eb430(*D, full_screen_effect_id, cmd.offset_ms, 0, 0)`:
   - Resolves `row = FUN_1401ffde0(full_screen_effect_id)` (`FullScreenEffect.tbl`, backed by `PTR_u_FullScreenEffect_140a6a3d0`: columns `ID` `+0x00`, `description` `+0x08`, `texturePath` `+0x10`, `modelPath` `+0x18`, `priority` `+0x20`, `fullScreenEffectTypeEnum` `+0x24`, `alphaMinStart..saturationEnd` `+0x28..+0x44`). If `row == NULL`, returns `0x80070057` (`E_INVALIDARG`).
   - Scans active overlay nodes in `world + 0x73c0`: if an entry with `node->id == full_screen_effect_id` (`+0xb8`) and `node->unit_id == 0` (`+0xbc`) already exists and is not in stopping state (`*(int *)(node + 0x20) != 3`), returns `0` without spawning a duplicate (note that `D + 0x60` still recorded the duplicate ID in step 1).
   - Otherwise allocates a `0xc0`-byte overlay instance (`FUN_14018b280` + `FUN_1403e5210`, loading `texturePath` and/or `.m3` `modelPath`), stores `cmd.offset_ms` at `node + 0xb0` (`unit_id = 0` at `node + 0xbc`, `extra = 0` at `node + 0xb4`), and inserts the node into `world + 0x73c0` ordered by `FullScreenEffect.priority` (`*(uint32_t *)(*(node + 0x18) + 0x20)`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 64-bit `{u32, u32}` reader `FUN_14007a040`; reversed wire field order (`effect_id` at `+0x00`, `timeline_offset_ms` at `+0x04`) swapped into command kind `0x0d`; `D + 0x60` tracking array (`FUN_140003460`) and `FUN_1403eb430` start call; pairing with [0x0223](0x0223-CinematicMessage0223.md).
- **Corrected / completed:**
  1. Corrected the data-table lookup citation in `FUN_1403eb430`: `0x1403eb44c` calls **`FUN_1401ffde0`** (`PTR_u_FullScreenEffect_140a6a3d0`, `FullScreenEffect.tbl` record size `0x48`), **not** `FUN_1401fb340` (the earlier draft had cited the wrong table accessor).
  2. Documented the duplicate-suppression check on `world + 0x73c0` (`state != 3`), priority-sorted insertion (`FullScreenEffect.priority` at `+0x20`), and how `cmd.offset_ms` is forwarded into `node + 0xb0`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `FullScreenEffect.tbl`):** 64-bit wire layout, reversed `(full_screen_effect_id, timeline_offset_ms)` order, `FullScreenEffect.tbl` lookup via `FUN_1401ffde0`, `D + 0x60` lifecycle tracking, and `world + 0x73c0` overlay management.
- **Unproven from client binary alone:**
  1. Which `FullScreenEffect.tbl` rows retail cinematic scripts trigger most frequently (capture verification pending).

## Evidence

- Registry entry: opcode 538 (`0x021a`, `0x14006e726..0x14006e752`).
- Capture verification is pending.
