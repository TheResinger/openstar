---
opcode: 0x01A1
name: AmpPowerUpdate
direction: S2C
client_functions:
  read: FUN_14008e270
  dispatcher: 0x1403f0f5a
  uses: FUN_14006bff0, FUN_1403cdbf0, FUN_1403cdd00
status: derived
date: 2026-11-18
---

# 0x01A1 AmpPowerUpdate (S2C)

Updates the character's additive AMP power bonus term (`world + 0x6e64`), recomputes total AMP power (`FUN_1403cdbf0` -> `world + 0x6e60`), and fires Apollo `CharacterEldanAugmentationsUpdated`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `amp_power_bonus` | Two's-complement signed 16-bit (`i16`) additive AMP power bonus (`FUN_14008e270` -> `FUN_14006bff0`, sign-extended via `MOVSX` at `0x1403f0f5a` into `world + 0x6e64`) |

Total AMP power (`FUN_1403cdbf0`, `GameFormula.tbl` row `942`) is `0` below level `10` (`dataint0`), and otherwise `(level - 10) + 7 + [world + 0x6e68] + [world + 0x6e64]`, where `world + 0x6e68` is the Primal Matrix bonus from [0x06DF](0x06DF-PrimalMatrixStateUpdate.md) and `world + 0x6e64` is this signed `i16` bonus (seeded at world entry from `+0xa6` of [0x025E](0x025E-CharacterInitialize.md)).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400723d7`, `FUN_14008e270`, `0x1403f0f5a`, `FUN_1403cdbf0`) corrected field 0 in place: it is a **signed `i16` additive bonus** (`MOVSX` into `world + 0x6e64`), not an unsigned total AMP power value. Set `status: derived`.
