---
opcode: 0x022D
name: CinematicMessage022D
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403eec9a
  handler: FUN_1405ce1b0
  uses: FUN_140200220, FUN_14053b3c0, FUN_1405ce4a0, FUN_1403b9710
status: derived
date: 2026-11-18
---

# 0x022D CinematicMessage022D (S2C)

Empty S2C relocation-begin request instructing the client's cinematic director (`*(world + 0x7198)`) to ensure the screen is covered—reusing an active camera exit cover immediately (`D + 0x48 = 1`) or fading to black over `GameFormula` `561` (`1000` ms)—and reply with empty C2S [0x0721](0x0721-CinematicTransitionReady.md) (`CinematicTransitionReady`) once full cover is reached.

**Where in the flow:** in world, sent when the server wants to relocate/teleport the player or swap scene state behind a guaranteed screen cover, followed by client C2S [0x0721](0x0721-CinematicTransitionReady.md) and server S2C [0x022C](0x022C-CinematicMessage022C.md) once the relocation completes. Strictly **S2C** (`FUN_14006c290` at `0x14006eb5c..0x14006eb88` registers struct size `0x01`, `size = 0`, `write = 0`, `read = FUN_14007d8e0`; world S2C jump-table slot `0x1403f1a74` dispatches to `0x1403eec9a..0x1403eeca8` -> `FUN_1405ce1b0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| — | 0 | — | — | Empty payload (`FUN_14007d8e0` returns `1` immediately without reading the bitstream) |

Total payload size is **0 bits** (`registry.tsv` allocates a 1-byte dummy C++ struct `0x01`).

## Behaviour

### 1. Reusing Camera Midpoint Cover vs Fading to Black (`FUN_1405ce1b0`)

`FUN_1405ce1b0(D)` (`0x1405ce1b0..0x1405ce352`) executes immediately on arrival and chooses between two paths (high confidence):

1. **Active scripted camera already holding cover (`camera != NULL && *(int *)(camera + 0x2b4) != 0 && *(uint32_t *)(camera + 0x2d4) in {2, 3}`):**
   - An `exit_type` `2` (black) or `3` (white) scripted camera has already faded to full cover and paused at its midpoint (`camera + 0x2b4 != 0`).
   - Sets `*(uint32_t *)(D + 0x48) = 1` (causing any arriving [0x021F](0x021F-CinematicMessage021F.md) to defer via `D + 0x4c = 1` until [0x022C](0x022C-CinematicMessage022C.md)) and arms timer `D + 0x198` for **`0` ms** (`callback = FUN_1405ce4a0`).
2. **Standalone fade to black (all other cases):**
   - Queries `GameFormula.tbl` row `561` (`0x231`, `FUN_140200220(0x231)`), reading `dataint0` (`row + 0x04` = **`1000` ms** in client `GameFormula.tbl`, fallback `1000` ms), and stores it at `*(int *)(D + 0x228)`.
   - Sets `*(uint32_t *)(world + 0x7400) = 1` and calls `FUN_14053b3c0(*(world + 0x73c8), &DAT_140c777d0, duration_ms, 0x7fffffff, 1.0f)` to fade to solid black over `1000` ms and hold indefinitely.
   - Arms timer `D + 0x198` for **`1000` ms** (`callback = FUN_1405ce4a0`).

### 2. Sending C2S `0x0721` (`FUN_1405ce4a0`)

When timer `D + 0x198` expires (`0` ms on reused camera cover, `1000` ms after standalone fade-to-black completes), `FUN_1405ce4a0` (`0x1405ce4a0..0x1405ce4cc`) constructs an empty packet with opcode `0x0721` (`[RSP + 0x30] = 0x721`) and sends it to the world server via `FUN_1403b9710(*(uint64_t *)D, &pkt)` (see [0x0721](0x0721-CinematicTransitionReady.md)).

## Second-reading verification

- **Confirmed:** S2C-only registration; 0-bit empty reader `FUN_14007d8e0`; immediate `FUN_1405ce1b0` handler; camera-cover reuse (`camera + 0x2b4 != 0`, `exit_type` `2`/`3`, `D + 0x48 = 1`, `0` ms timer) vs standalone `GameFormula` `0x231` black fade (`D + 0x198` timer -> `FUN_1405ce4a0` -> C2S [0x0721](0x0721-CinematicTransitionReady.md)).
- **Corrected / completed:**
  1. Verified `GameFormula.tbl` row `561` (`0x231`) in client data (`dataint0 = 1000` ms) and disassembled `FUN_1405ce4a0` (`0x1405ce4a0..0x1405ce4cc`) confirming the exact C2S `0x0721` send.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe` and `GameFormula.tbl`):** Empty 0-bit wire payload, both cover branches in `FUN_1405ce1b0`, `1000` ms `GameFormula` `561` fade duration, and `FUN_1405ce4a0` C2S `0x0721` reply.
- **Unproven from client binary alone:** None for wire format or client execution (live capture verification pending).

## Evidence

- Registry entry: opcode 557 (`0x022d`, `0x14006eb5c..0x14006eb88`).
- Capture verification is pending.
