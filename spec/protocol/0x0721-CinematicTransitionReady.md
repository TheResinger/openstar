---
opcode: 0x0721
name: CinematicTransitionReady
direction: C2S
client_functions:
  size: FUN_140001b70
  write: FUN_140001ba0
  send: FUN_1405ce4a0
  uses: FUN_1403f4900, FUN_1405ce1b0, FUN_140200220
status: derived
date: 2026-11-18
---

# 0x0721 CinematicTransitionReady (C2S)

Empty C2S acknowledgment notifying the server that the client's screen cover requested by S2C [0x022D](0x022D-CinematicMessage022D.md) is fully opaque, allowing the server to relocate the player and conclude the transition via S2C [0x022C](0x022C-CinematicMessage022C.md) (and [0x021F](0x021F-CinematicMessage021F.md) when piggybacking on a camera exit cover).

**Where in the flow:** in world, sent on world channel selector `3` (`FUN_1403f4900`) in response to S2C [0x022D](0x022D-CinematicMessage022D.md). Strictly **C2S** (`FUN_14006c290` at `0x14006d2b6..0x14006d2e8` registers struct size `0x01`, `size = FUN_140001b70`, `write = FUN_140001ba0`, `read = 0`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| — | 0 | — | — | Empty payload (`FUN_140001b70` adds `0` bits; `FUN_140001ba0` returns `0` without writing to the stream) |

Total payload size is **0 bits** (`registry.tsv` allocates a 1-byte dummy C++ struct `0x01`).

## Behaviour

Exhaustive instruction and sender scans (`InsGrep` for `0x721`, `senders-world.tsv`) confirm timer callback `FUN_1405ce4a0` (`0x1405ce4a0..0x1405ce4c4`, calling `FUN_1403f4900(DAT_140c65898, 0x0721, &pkt)` at `0x1405ce4bb`) is the **sole** client sender across `WildStar64.exe` (high confidence).

`FUN_1405ce4a0` is armed exclusively on director timer `D + 0x198` by S2C [0x022D](0x022D-CinematicMessage022D.md) (`FUN_1405ce1b0`):
1. **Immediate (`0` ms) send — reusing active camera exit cover:** When an active scripted camera is already holding an opaque exit fade (`camera != NULL && *(int *)(camera + 0x2b4) != 0 && *(uint32_t *)(camera + 0x2d4) in {2, 3}`), `FUN_1405ce1b0` sets `*(uint32_t *)(D + 0x48) = 1` and arms `D + 0x198` for **`0` ms**.
2. **Delayed (`1000` ms) send — standalone black fade:** Otherwise `FUN_1405ce1b0` fades the world screen to black (`_DAT_140c777d0`, `world + 0x7400 = 1`) over `GameFormula.tbl` row `561` (`0x231`, `FUN_140200220(0x231)` -> `dataint0 = 1000` ms) and arms `D + 0x198` for **`1000` ms**.

## Second-reading verification

- **Confirmed:** C2S-only registration; 0-bit empty writer (`FUN_140001ba0`); sole sender `FUN_1405ce4a0` (`0x1405ce4bb` -> `FUN_1403f4900`); and scheduling from S2C [0x022D](0x022D-CinematicMessage022D.md) (`FUN_1405ce1b0`).
- **Corrected / completed:**
  1. Added `size = FUN_140001b70`, documented the exact `camera + 0x2b4 != 0 && exit_type in {2, 3}` (`0` ms, `D + 0x48 = 1`) vs `GameFormula.tbl` row `561` (`1000` ms) timing, and linked the downstream S2C [0x022C](0x022C-CinematicMessage022C.md) / [0x021F](0x021F-CinematicMessage021F.md) release sequence.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `GameFormula.tbl`):** Empty 0-bit wire layout, sole `FUN_1405ce4a0` sender, and `0` ms vs `1000` ms scheduling in `FUN_1405ce1b0`.
- **Unproven from client binary alone:**
  1. Exact server-side actions executed between `0x0721` and `0x022C` / `0x021F` (live capture verification pending).

## Evidence

- Registry entry: opcode 1825 (`0x0721`, `0x14006d2b6..0x14006d2e8`).
- Capture verification is pending.
