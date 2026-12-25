---
opcode: 0x0232
name: CinematicNotify
direction: S2C
client_functions:
  read: FUN_140081410
  dispatcher: 0x1403ee800
  handler: FUN_1405cd990
  uses: FUN_1405ccf20, FUN_1405ccb20, FUN_14062cc70, FUN_1400ea3e0, FUN_14050bd70, FUN_14050a350, FUN_1403b9710, FUN_1405cca00, FUN_1405ce500, FUN_1403ea100, FUN_1403b6de0, FUN_140466ec0, FUN_1401f2910, FUN_1401f29c0
status: rig-verified
date: 2026-11-18
---

# 0x0232 CinematicNotify (S2C)

Master lifecycle packet for the client's cinematic director (`*(world + 0x7198)`): when `(flags & 1) != 0`, resets and initializes a new cinematic session (`skip_mode`, `duration_ms`, `cinematic_id`) and either prompts the player (`"CinematicsNotify"`) or immediately replies with C2S [0x0720](0x0720-CinematicClientEvent.md) `{0, 0}`; when `(flags & 1) == 0`, schedules command kind `0` to end the cinematic at `duration_or_offset_ms`.

**Where in the flow:** in world, sent first to open a cinematic session (provoking C2S [0x0720](0x0720-CinematicClientEvent.md) `{0, 0}`, after which the server streams setup/timeline commands `0x0211..0x0231` and finishes setup with [0x0210](0x0210-CinematicTimelineReady.md)), or sent with `(flags & 1) == 0` to schedule a timed cinematic stop. Strictly **S2C** (`FUN_14006c290` at `0x14006e50b..0x14006e537` registers struct size `0x0c`, `size = 0`, `write = 0`, `read = FUN_140081410`; world S2C jump-table slot `0x1403f1a88` dispatches to `0x1403ee800..0x1403ee811` -> `FUN_1405cd990`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `flags` | Lifecycle bitmask (`+0x00`): bit `0` (`0x0001`) = `1` start cinematic, `0` schedule end command; bit `2` (`0x0004`, when bit `0 == 1`) = `1` auto-start (send `0x0720 {0, 0}` immediately), `0` show `"CinematicsNotify"` prompt; bits `1` and `3..15` unread on client |
| 1 | 16 | u16 | `skip_mode` | Escape / skip policy stored at `D + 0x0c` when `(flags & 1) != 0` (`+0x02`): `0` = unskippable, `1` = skip active camera only (`FUN_14062cf20` -> `0x0720 {3, 0}`), `2` = skip entire cinematic (`FUN_1405ce500` -> `0x0720 {1, 0}`) |
| 2 | 32 | u32 | `duration_or_offset_ms` | When `(flags & 1) != 0` (`+0x04`): total cinematic duration in ms (`D + 0x10`, armed onto timer `D + 0x108` by `FUN_1405cca00`); when `(flags & 1) == 0`: timeline offset in ms for command kind `0` (`end`) |
| 3 | 14 | u32 | `cinematic_id` | `Cinematic.tbl` row ID (`+0x08`, `FUN_14006c090(..., 0x0e)`), stored at `D + 0x14` when `(flags & 1) != 0` and matched against `CinematicRace.tbl` (`cinematicId`) |

Types: `u16` = 16-bit unsigned integer (`FUN_14006bff0(..., 0x10)`), `u32` = N-bit unsigned integer (`FUN_14006c090`). Total payload size is **78 bits** (9 bytes + 6 bits).

## Behaviour

### 1. Branch A — Schedule Cinematic End (`(flags & 1) == 0`)

In `FUN_1405cd990(D, msg)` (`0x1405cd990..0x1405cd9bb`), when `(flags & 1) == 0`, `skip_mode` and `cinematic_id` are ignored; the handler packs `cmd.kind = 0`, `cmd.offset_ms = duration_or_offset_ms`, and calls `FUN_1405ccf20(D, &cmd)`. When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd246..0x1405cd250`) calls `FUN_1405ce500(D, 1)`, tearing down all cinematic state and sending C2S [0x0720](0x0720-CinematicClientEvent.md) `{event_type = 1, param = 0}`.

### 2. Branch B — Initialize & Start Cinematic (`(flags & 1) != 0`)

When `(flags & 1) != 0`, `FUN_1405cd990` (`0x1405cd9bd..0x1405cdae5`) resets the director and initiates the session handshake (high confidence):
1. **Stores session header & resets director state:**
   - Writes `*(uint32_t *)(D + 0x08) = flags`, `*(uint32_t *)(D + 0x0c) = skip_mode`, `*(uint32_t *)(D + 0x10) = duration_or_offset_ms`, and `*(uint32_t *)(D + 0x14) = cinematic_id`.
   - Zeroes `D + 0x2c..0x33` (global visibility flags), `D + 0x48..0x5b` (`0x022D` cover, deferred `0x021F`, `D + 0x54` relative offset, `D + 0x58` render-pass mask), drains `D + 0x88` command list, runs `FUN_1405ccb20(D)` (destroying leftover actors, VFX, missiles, and prepared sounds), cancels timers `D + 0xc0` and `D + 0x108`, and resets the camera manager (`FUN_14062cc70(*D)`).
2. **Prompt vs immediate C2S `0x0720 {0, 0}` (`flags & 4`):**
   - **Auto-start (`(flags & 4) != 0`):** Clears `*(uint32_t *)(D + 0x78) = 0` and immediately sends C2S [0x0720](0x0720-CinematicClientEvent.md) `{event_type = 0, param = 0}` (`FUN_1403b9710`, e.g. `flags = 0x0005` on taxi flights and forced cutscenes).
   - **Opt-in prompt (`(flags & 4) == 0`):** Fires Apollo Lua event `"CinematicsNotify"` (`FUN_1400ea3e0` with `"There is a cinematic view beginning."`, `0`). Clicking Play invokes `GameLib` `FUN_14050bd70`, which clears `D + 0x78 = 0` and sends C2S [0x0720](0x0720-CinematicClientEvent.md) `{0, 0}`; clicking Cancel invokes `FUN_14050a350`, dismissing the prompt without sending a packet.

### 3. Downstream Uses of `skip_mode`, `duration_ms`, and `cinematic_id`

1. **`skip_mode` (`D + 0x0c`):**
   - **Escape key & skip prompt (`FUN_1403ea100`, `FUN_1403b6de0`):**
     - `0`: Non-skippable—Escape is ignored and the skip prompt (`world + 0x7490`) is hidden.
     - `1`: Camera-only skip—skip prompt renders only while a scripted camera `*(world + 0x71a8) != NULL` is active; Escape (or world teardown `FUN_1403b6de0` at `0x1403b6e3c..0x1403b6e55`) calls `FUN_14062cf20(*D)` (sending `0x0720 {3, 0}` or running the camera exit transition).
     - `2`: Full-cinematic skip—skip prompt renders throughout active playback (`*(D + 0x18) != 0`); Escape jumps to `FUN_1405ce500(D, 0)` (`0x1404d8b17..0x1404d8b30`, `EDX` counted down to 0; sending `0x0720 {1, 0}`), so that the actors stay until the camera's fade is dark, while world teardown `FUN_1403b6de0` calls `FUN_1405ce500(D, 0)`.
2. **`duration_ms` (`D + 0x10`):** When [0x0210](0x0210-CinematicTimelineReady.md) activates playback (`FUN_1405cca00`), `max(duration_ms, 1)` arms overall expiry timer `D + 0x108` (`FUN_1405cd150` -> `FUN_1405ce500(D, 1)`).
3. **`cinematic_id` (`D + 0x14`, `Cinematic.tbl` / `CinematicRace.tbl`):** In `FUN_140466ec0`, when a `0x40000000`-prefixed cinematic actor lacks `Creature2` model info, the client scans `CinematicRace.tbl` (`FUN_1401f2910` / `FUN_1401f29c0`) for `row->cinematicId == *(D + 0x14)` and `row->raceId == unit->race_id`, choosing `maleAssetPath` (`sex == 0`) or `femaleAssetPath` (`sex == 1`, e.g. race/gender-specific cryo-pod arrival `.m3` rigs).

## Second-reading verification

- **Confirmed:** S2C-only registration; 78-bit `{16, 16, 32, 14}` wire layout (`FUN_140081410`); `flags & 1` start vs scheduled-end split; `flags & 4` immediate `0x0720 {0, 0}` vs `"CinematicsNotify"` prompt (`FUN_14050bd70` / `FUN_14050a350`); `skip_mode` `0`/`1`/`2`, `duration_ms` timer `D + 0x108`, and `CinematicRace.tbl` lookup.
- **Corrected / completed:**
  1. Verified `Cinematic.tbl` (`ID` `+0x00`) and `CinematicRace.tbl` (`cinematicId` `+0x04`, `raceId` `+0x08`, `maleAssetPath` `+0x10`, `femaleAssetPath` `+0x18`) against client `.tbl` data, confirming concrete race/sex `.m3` rig resolution (e.g. `cinematicId = 69` Exile ArcShip cryo wake-up).
  2. Verified `FUN_1403b6de0` (`0x1403b6e24..0x1403b6e55`) disassembly, confirming world cleanup dispatches strictly on `D + 0x18 != 0` and `skip_mode` `1` vs `2` (`flags` bits `1` and `3..15` have zero client readers).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `Cinematic.tbl`, and `CinematicRace.tbl`):** 78-bit wire layout, `flags` bits `0` & `2`, `skip_mode` `0..2`, `duration_or_offset_ms`, `cinematic_id` `CinematicRace.tbl` resolution, and `0x0720` handshake.
- **Unproven from client binary alone:**
  1. Whether retail servers ever set unused `flags` bits (such as bit `1` `0x0002`) as server-internal flags echoed onto the wire (client ignores bits `1` and `3..15`; capture verification pending).

## Evidence

- Registry entry: opcode 562 (`0x0232`, `0x14006e50b..0x14006e537`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
