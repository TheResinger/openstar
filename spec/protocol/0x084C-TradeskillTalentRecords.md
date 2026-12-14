---
opcode: 0x084C
name: TradeskillTalentRecords
direction: S2C
client_functions:
  read: FUN_1400a3ba0
  sub_read: FUN_1400a3af0
  dispatcher: 0x1403ec983
  handler: FUN_1405e57f0
  uses: FUN_14079e250
status: derived
date: 2026-11-18
---

# 0x084C TradeskillTalentRecords (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | Number of talent modifier records (`+0x00`) `[code]` |
| 1 | count x struct | TradeskillTalentBonusEntry[count] | `bonuses` | 192-bit modifier records (`+0x08`, `FUN_1400a3af0`: `slot_index` `0..65`, `filter_1..3`, `float_modifier`, `int_modifier`; see [TradeskillTalentBonusEntry](_STRUCTS.md#tradeskilltalentbonusentry)) `[code]` |

The handler resets all 66 slots before walking entries, even for a
zero-count update `[code]`. When the three filter words are zero, the local
slot type controls accumulation: type 0 sets the integer to 1;
type 1 assigns the integer from wire; type 2 adds the float; type 3
multiplies the float (initialized to 1; all others start at 0) `[code]`.
Otherwise it passes the three filter words and both values to
`FUN_14079e250` (`0x1405e58c9–0x1405e58da`) `[code]`. The meanings of all
individual filters and per-slot modifier names remain partially mapped `[code]`.
This packet updates bonuses; the picked talent IDs are part of
[0x0860](0x0860-TradeskillRecord.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140078eeb`, `FUN_1400a3ba0`, `FUN_1400a3af0`, `FUN_1405e57f0`, `FUN_14079e250`) matched the `32 + count * 192` bit layout and accumulation rules field-for-field. Promoted `status` from `partial` to `derived`; not all 66 `slot_index` / `filter_1..3` combinations are referenced in the client.
