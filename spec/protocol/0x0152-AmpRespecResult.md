---
opcode: 0x0152
name: AmpRespecResult
direction: S2C
client_functions:
  read: FUN_14008e340
  dispatcher: 0x1403f0f8d
  handler: FUN_1403d1ce0
  uses: FUN_1403ce010
status: derived
date: 2026-11-18
---

# 0x0152 AmpRespecResult (S2C)

Reports per-spec AMP reset results, clears the committed AMP lists of listed specs (`0..3`), clears pending AMP additions (`world + 0x6eb8 = 0`), rebuilds the reset-result map at `world + 0x6ec0`, and fires Apollo `CharacterEldanAugmentationsReset`.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 7 | u8 | `count` | Number of spec entries in both byte arrays (`+0x00`) |
| 1 | 8 × count | u8[] | `spec_indexes` | Zero-based spec indexes (`*(+0x08)`, raw `FUN_140337160`; each `< 4` empties that spec's committed AMP list) |
| 2 | 8 × count | u8[] | `results` | Paired `ActionSetLib.CodeEnumLimitedActionSetResult` bytes (`*(+0x10)`, raw `FUN_140337160`) stored in `world + 0x6ec0` |

`AbilityBook.GetEldanAugmentationResetData` (`FUN_1403ce010`) reads `world + 0x6ec0` and exposes `{nCount, {nSpecIndex, eLimitedActionSetResult}...}` to Lua. Because `FUN_1403d1ce0` empties the entire committed AMP list of every listed spec `< 4`, a partial (`Section` or `Single`) paid respec requires a follow-up [0x01A3](0x01A3-AmpList.md) carrying the remaining committed AMPs (`[inferred]` from client state).

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072439`, `FUN_14008e340`, `FUN_1403d1ce0`, `FUN_1403ce010`) confirmed the `7 + count*8 + count*8` bit layout and resolved `spec_values` in place as `CodeEnumLimitedActionSetResult` bytes exposed by `GetEldanAugmentationResetData`. Set `status: derived`.
