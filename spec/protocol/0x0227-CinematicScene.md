---
opcode: 0x0227
name: CinematicScene
direction: S2C
client_functions:
  read: FUN_14007a040
  dispatcher: 0x1403eec83
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1405cee40, FUN_14043ddb0, FUN_1403e85d0
status: derived
date: 2026-11-18
---

# 0x0227 CinematicScene (S2C)

Schedules cinematic timeline command kind `0x21` to update the world render-pass enable bitmask (`D + 0x58` via `FUN_1405cee40`), allowing a cutscene to selectively disable up to 18 world rendering passes while a scripted camera is active.

**Where in the flow:** in world during cinematic setup or active playback. Strictly **S2C** (`FUN_14006c290` at `0x14006eb2b..0x14006eb57` registers struct size `0x08`, `size = 0`, `write = 0`, `read = FUN_14007a040`; world S2C jump-table slot `0x1403f1a5c` dispatches to `0x1403eec83..0x1403eec95`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |
| 1 | 32 | u32 | `render_enable_mask` | Low 18 bits (`0..17`) enable (`1`) or disable (`0`) engine render passes during scripted-camera views (`+0x04`); bits `18..31` are ignored |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **64 bits** (8 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403eec83..0x1403eec95` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 0x21` (`33`), `cmd.offset_ms = timeline_offset_ms`, `cmd.u32_08 = render_enable_mask`, and calls `FUN_1405ccf20(*(world + 0x7198), &cmd)`.

### 2. Wire Bit-to-Renderer Pass Translation (`FUN_1405cee40`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` (`0x1405cd816..0x1405cd825`) calls `FUN_1405cee40(D, render_enable_mask)` (`0x1405cee40..0x1405cefa5`). For each **clear (`0`)** bit in `render_enable_mask` bits `0..17`, `FUN_1405cee40` ORs the corresponding disable flag into `*(uint32_t *)(D + 0x58)` (high confidence):

| Wire bit (`0` = disable) | `D + 0x58` disable flag | Wire bit (`0` = disable) | `D + 0x58` disable flag |
|---|---|---|---|
| `0` (`0x00001`) | `0x00000004` | `9` (`0x00200`) | `0x00001000` |
| `1` (`0x00002`) | `0x00000008` | `10` (`0x00400`) | `0x00002000` |
| `2` (`0x00004`) | `0x00000010` | `11` (`0x00800`) | `0x00004000` |
| `3` (`0x00008`) | `0x00000020` | `12` (`0x01000`) | `0x00008000` |
| `4` (`0x00010`) | `0x00000040` | `13` (`0x02000`) | `0x00010000` |
| `5` (`0x00020`) | `0x00000080` | `14` (`0x04000`) | `0x00080000` |
| `6` (`0x00040`) | `0x00000100` | `15` (`0x08000`) | `0x00100000` |
| `7` (`0x00080`) | `0x00000200` | `16` (`0x10000`) | `0x00200000` |
| `8` (`0x00100`) | `0x00000400` | `17` (`0x20000`) | `0x00020000` |

- Sending `render_enable_mask = 0x0003FFFF` (or `0xFFFFFFFF`) writes `D + 0x58 = 0` (all 18 render passes enabled — matching the default state after `0x0232` / `FUN_1405ce500`).
- Sending `render_enable_mask = 0x00000000` writes `D + 0x58 = 0x003bfffe` (all 18 controllable passes disabled).

### 3. Renderer Pass Mask Application (`FUN_14043ddb0`, `FUN_1403e85d0`)

`FUN_14043ddb0` (`0x14043e530..0x14043e560`, called each frame from `FUN_1403e85d0` to compute the render-feature mask passed to `renderer->vtable[0x50]`) is the sole reader of `D + 0x58` (high confidence):
- Starts from default world render mask `0x0b79fffd` (or `0x0b7bfffd` when `0x20000` is enabled).
- When a scripted camera is active and controlling the view (`*(world + 0x71a8) != NULL && *(int *)(camera + 0x2b8) != 0`), computes `mask &= ~*(uint32_t *)(D + 0x58)`.
- `D + 0x58` is cleared back to `0` on [0x0232](0x0232-CinematicNotify.md) start (`FUN_1405cd990`) and cinematic teardown (`FUN_1405ce500`).

## Second-reading verification

- **Confirmed:** S2C-only registration; 64-bit `{u32, u32}` reader `FUN_14007a040`; command kind `0x21` queueing; exact 18-bit inverted translation table in `FUN_1405cee40` (`0` on wire sets `D + 0x58` disable bit; bits `18..31` ignored); `FUN_14043ddb0` mask subtraction under active scripted camera.
- **Corrected / completed:**
  1. Verified `FUN_1403e85d0` passes `FUN_14043ddb0`'s return value directly to `renderer->vtable[0x50]` (`0x0b79fffd` / `0x0b7bfffd` world render-pass bitmask) and confirmed `camera + 0x2b8 != 0` gates the mask override.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 64-bit wire layout, exact 18-bit `render_enable_mask -> D + 0x58` mapping, `1` = enable / `0` = disable polarity, and scripted-camera gating in `FUN_14043ddb0`.
- **Unproven from client binary alone:**
  1. Human-readable engine subsystem labels (terrain, water, foliage, skybox, shadows, etc.) for each of the 18 individual `renderer->vtable[0x50]` pass bits (medium/low confidence without shader/render-stage cross-mapping; capture verification pending).

## Evidence

- Registry entry: opcode 551 (`0x0227`, `0x14006eb2b..0x14006eb57`).
- Decoded live (2026-12-25) from what the test server sends as a new character of the novice start first enters the world. Openstar reads the mask and does nothing with it, so what the bits do is not checked. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
