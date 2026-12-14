---
opcode: 0x071C
name: RandomRollResult
direction: S2C
client_functions:
  read: FUN_1400a35a0
  write: FUN_1400a2a60
  size: FUN_140083180
  handler: FUN_14040aa40 (world dispatcher case 0x1403eee6a)
status: derived
date: 2026-11-18
---

# 0x071C RandomRollResult (S2C)

Broadcasts the outcome of a player's `/roll` ([0x071B RandomRollRequest](0x071B-RandomRollRequest.md)) to the roller and their party/raid members, printing `LocalizedText` `0x97079` (`"%s rolls %d (%d-%d) "`) to the `System` chat channel (`ChatChannel` `2`).

**Where in the flow:** in world (Level 1+): server response/broadcast for `/roll`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | ItemCharacterIdentity | `roller` | 14-bit `realm_id` (`+0x00`) + 64-bit `character_id` (`+0x08`); matched against local player `*(world+0x78)+0x1a0/+0x1a8` or group roster `world+0x6c50` (`FUN_14079ee60`) to resolve roller name |
| 1 | 32 | u32 | `min_roll` | minimum roll bound (`+0x10`, fourth format arg `%d`) |
| 2 | 32 | u32 | `max_roll` | maximum roll bound (`+0x14`, fifth format arg `%d`) |
| 3 | 32 | u32 | `roll_result` | rolled number (`+0x18`, third format arg `%d` in `"%s rolls %d (%d-%d) "`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`14 + 64 + 32 + 32 + 32 = 174` bits), local/party name lookup, and `0x97079` (`"%s rolls %d (%d-%d) "`) chat line on channel `2` in `FUN_14040aa40` are `[code][table]`-proven.
