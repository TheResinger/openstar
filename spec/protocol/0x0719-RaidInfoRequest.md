---
opcode: 0x0719
name: RaidInfoRequest
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14063d040 (/raidinfo)
status: derived
date: 2026-11-18
---

# 0x0719 RaidInfoRequest (C2S)

Requests the local player's active raid instance lockouts (`/raidinfo`). Sent through `FUN_1403f4740`: `0x0244{0x038C{frame}}` with `0x038C` selector `11`.

**Where in the flow:** in world (Level 50 Raids, `GroupDisplay.lua` L587): sent by slash command `/raidinfo` (`LocalizedText` `0x6b2b1` -> `FUN_14063d040`, registered in `FUN_14063ae00`). Answered by [0x071A RaidInfoResponse](0x071A-RaidInfoResponse.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | - | - | (empty) | 0-bit payload (`FUN_140001b70` / `FUN_140001ba0`, `struct_size = 1`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Empty 0-bit layout (`FUN_140001b70` / `FUN_140001ba0`), slash registration `LocalizedText` `0x6b2b1` (`"raidinfo"` in `en-US.bin`) -> `FUN_14063d040` at `0x14063b4be`, and selector `11` (`FUN_1403f4740`) are `[code][table][lua]`-proven.
