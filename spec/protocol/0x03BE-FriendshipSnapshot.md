---
opcode: 0x03BE
name: FriendshipSnapshot
direction: S2C
client_functions:
  read: FUN_14009be30
  handler: FUN_1405dfab0 (world dispatcher case 0x1403f08c9)
status: derived
date: 2026-11-18
---

# 0x03BE FriendshipSnapshot (S2C)

Delivers the login snapshot of character friends, ignores, and rivals (`CharacterFriendEntry[]`), adding each entry whose `friendship_uuid` is new to the friendship manager (`world + 0x6838`), setting its loaded flag (`+0x28c` = `world + 0x6ac4`, `FriendshipLib.IsLoaded`) and firing `FriendshipLoaded`.

**Where in the flow:** world entry: sent once during login so `FriendshipLib.IsLoaded()` becomes `true` and addons receive `FriendshipLoaded`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 16 | u16 | `count` | number of `CharacterFriendEntry` records (`+0x00`, `FUN_14006bf60`) |
| 1 | count x struct | CharacterFriendEntry[count] | `entries` | character social list entries (`*(+0x08)`, `FUN_14009bd70`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`u16 count`, `CharacterFriendEntry[count]` via `FUN_14009be30`) and handler `FUN_1405dfab0` (`FriendshipLoaded`) are `[code][lua]`-proven.
- Corrected 2026-12-14 from `FUN_1405dfab0` / `FUN_1405da9f0` / `FUN_14070ddc0`: each new entry (`0x118` bytes) gets `nId` = `++mgr[+0x288]` (a client counter shared with the invites, not the uuid) and is pushed at the head of the list at `mgr + 0x258` (`world + 0x6a90`, next at `+0x110`), which `FriendshipLib.GetList` walks, so the list reads newest first. It is also hashed by `nId` (`+0x50`), uuid (`+0x78`) and character identity (`+0xa0`), marked resolved (`+0x100 = 1`), and the character-info (`FUN_1403f8660`, 0x0597) and realm-name (`FUN_1403f87b0`) lookups are started for it. The earlier `world + 0x6aa0` was wrong.
