---
opcode: 0x0229
name: CinematicMessage0229
direction: S2C
client_functions:
  read: FUN_14007ab50
  dispatcher: 0x1403ee8a1
  uses: FUN_1405ccf20, FUN_1405cd200, FUN_1400ea3e0
status: derived
date: 2026-11-18
---

# 0x0229 CinematicMessage0229 (S2C)

Schedules cinematic timeline command kind `2` to fire the zero-argument Apollo Lua UI event `"StoryPanelDialog_Hide"` at `timeline_offset_ms`, dismissing any open `StoryPanel` narrative banner.

**Where in the flow:** in world during cinematic setup or active playback (paired conceptually with story/comm dialog packets or cutscene transitions that dismiss an active `StoryPanel`). Strictly **S2C** (`FUN_14006c290` at `0x14006e5cc..0x14006e5fb` registers struct size `0x04`, `size = 0`, `write = 0`, `read = FUN_14007ab50`; world S2C jump-table slot `0x1403f1a64` dispatches to `0x1403ee8a1..0x1403ee8ae`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `timeline_offset_ms` | Cinematic timeline timestamp in milliseconds (`+0x00`), passed to `FUN_1405ccf20` |

Types: `u32` = 32-bit unsigned integer (`FUN_14006c090(..., 0x20)`). Total payload size is **32 bits** (4 bytes).

## Behaviour

### 1. Timeline Queueing (`0x1403ee8a1..0x1403ee8ae` -> `FUN_1405ccf20`)

The world handler packs `cmd.kind = 2`, `cmd.offset_ms = timeline_offset_ms`, and jumps to `0x1403ee88a` (`FUN_1405ccf20(*(world + 0x7198), &cmd)`).

### 2. Lua Event Dispatch (`FUN_1405cd200` Case `2`, `0x1405cd266..0x1405cd291`)

When `cmd.offset_ms` is reached, `FUN_1405cd200` checks `*(world + 0x7340) != NULL` (Apollo UI event dispatcher) and calls:
```c
FUN_1400ea3e0(*(world + 0x7340), "StoryPanelDialog_Hide", &DAT_1409ede58);
```
where `"StoryPanelDialog_Hide"` (`0x140afc828`) is the event name and `&DAT_1409ede58` (`""`) is the empty Lua format string (0 arguments; high confidence). The client's `StoryPanel` UI addon listens for `"StoryPanelDialog_Hide"` and hides its dialog window.

## Second-reading verification

- **Confirmed:** S2C-only registration; 32-bit `u32` reader `FUN_14007ab50`; command kind `2` queueing; exact `"StoryPanelDialog_Hide"` zero-argument Lua event dispatch in `FUN_1405cd200`.
- **Corrected / completed:**
  1. Verified exact disassembly at `0x1405cd266..0x1405cd291` (`0x140afc828` `"StoryPanelDialog_Hide"`, format `&DAT_1409ede58` `""`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 32-bit wire layout, timeline command kind `2`, and `"StoryPanelDialog_Hide"` Apollo UI event dispatch.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 553 (`0x0229`, `0x14006e5cc..0x14006e5fb`).
- Capture verification is pending.
