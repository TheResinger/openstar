---
opcode: 0x039B
name: FriendshipSetPublicDisplayName
direction: C2S
client_functions:
  write: FUN_14007ae80
  size: FUN_14007ae30
  sender: FUN_1405df280 <- FUN_14070ef30 (FriendshipLib.SetPublicDisplayName)
status: derived
date: 2026-11-18
---

# 0x039B FriendshipSetPublicDisplayName (C2S)

Sets the local player's public account display name visible to account friends. Sent through `FUN_1400161d0`: `0x0244{0x038C{frame}}` with `0x038C` selector `19` (`0x13`).

**Where in the flow:** in world (Level 1+ Social panel): sent by `FriendshipLib.SetPublicDisplayName(strDisplayName)` (`FUN_14070ef30` -> `FUN_1405df280`). Confirmed via [0x039C FriendshipAccountDisplayNameUpdate](0x039C-FriendshipAccountDisplayNameUpdate.md) or rejected via [0x03C4 FriendshipResult](0x03C4-FriendshipResult.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | str | wstring | `display_name` | new public account display name (`+0x00`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`wstring` via `FUN_14007ae30` / `FUN_14007ae80`) and sender `FUN_1405df280` (`FUN_1400161d0` selector `19`) are `[code][lua]`-proven.
- Sender checks (`FUN_1405df280`, in order): the account throttle `FUN_1405df7c0`; the name as text type 18 (else `FriendshipResult(nil, 33)`); the word filter (mode 0, a hit fires `FriendshipResult(nil, 39)`); nothing is sent while the presence 0x03A6 gave (`mgr + 0x290`) is 4.
