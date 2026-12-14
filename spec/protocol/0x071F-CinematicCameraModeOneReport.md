---
opcode: 0x071F
name: CinematicCameraModeOneReport
direction: C2S
client_functions:
  size: 0x14007d000
  write: FUN_14007d010
  send: FUN_1405d3700
  uses: FUN_140336470, FUN_1403f4900, FUN_1405d49d0, FUN_1403d90d0
status: derived
date: 2026-11-18
---

# 0x071F CinematicCameraModeOneReport (C2S)

Reports the target `unit_id` of a staged unit-follow camera subject track (mode `1`, staged by S2C [0x0217](0x0217-CinematicMessage0217.md) with `is_subject == 1`) from the client's scripted camera (`*(world + 0x71a8)`) to the server immediately before S2C [0x0216](0x0216-CinematicMessage0216.md) commits a camera transition.

**Where in the flow:** in world during a cinematic, sent on world channel selector `3` (`FUN_1403f4900`) when [0x0216](0x0216-CinematicMessage0216.md) executes with staged subject mode `1` and no [0x0212](0x0212-CinematicMessage0212.md) override anchor is active. Strictly **C2S** (`FUN_14006c290` at `0x14006d248..0x14006d27a` registers struct size `0x04`, `size = 0x14007d000`, `write = FUN_14007d010`, `read = 0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | Target world or client-local cinematic actor (`0x40000000`-prefixed) unit ID staged at `camera + 0x390` by [0x0217](0x0217-CinematicMessage0217.md) (`+0x00`) |

Types: `u32` = 32-bit unsigned integer (inline bit-packer / `FUN_140336470(..., 0x20)`). Total payload size is **32 bits** (`0x20` bits at `0x14007d000`; 4 bytes).

## Behaviour

Exhaustive instruction scan (`InsGrep` for `0x71f`) confirms `FUN_1405d3700` (`0x1405d37bf..0x1405d37d1` -> `0x1405d383f`) is the **sole** client sender across `WildStar64.exe` (high confidence):

1. Sent during [0x0216](0x0216-CinematicMessage0216.md) (`FUN_1405cd200` case `0x0b`) when `*(int *)(camera + 0x4a0) == 0` ([0x0212](0x0212-CinematicMessage0212.md) pin inactive), the staged eye track is **not** an orientation-locked spline (`+0x350 == 2 && +0x368 != 0`), and the staged subject track is mode `1` (`*(int *)(camera + 0x380) == 1`).
2. That `camera + 0x390` is a `unit_id` is proven directly by per-frame camera evaluator `FUN_1405d49d0` and transition setup `FUN_1405d3870`, both of which resolve mode-`1` track parameter `+0x360` / `+0x390` via `FUN_1403d90d0(world, unit_id)` (`unit + 0x1230` world center).
3. Staging mode `1` on the **eye** track (`0x0217` with `is_subject == 0`, `camera + 0x350 = 1`) does **not** emit `0x071F`; `FUN_1405d3700` still dispatches on the staged subject track `camera + 0x380`.

## Second-reading verification

- **Confirmed:** C2S-only registration; 32-bit `u32` writer (`FUN_14007d010`); and sole send site in `FUN_1405d3700` (`camera + 0x390` -> `FUN_1403f4900`).
- **Corrected / completed:**
  1. Added `size = 0x14007d000` (`0x20` bits) and resolved the earlier draft's open parameter namespace to `unit_id` via `FUN_1405d49d0` / `FUN_1405d3870` (`FUN_1403d90d0`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** 32-bit `u32` wire layout, `unit_id` namespace (`FUN_1403d90d0`), and sole-sender conditions in `FUN_1405d3700`.
- **Unproven from client binary alone:**
  1. Server-side observer handling on receipt of `0x071F`, including whether `0x40000000` client-local actor IDs are ignored server-side (live capture verification pending).

## Evidence

- Registry entry: opcode 1823 (`0x071f`, `0x14006d248..0x14006d27a`).
- Capture verification is pending.
