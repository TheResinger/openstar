---
opcode: 0x0763
name: RealmMessages
direction: S2C
client_functions:
  read: FUN_1400a2050 (nested FUN_1400ac590)
  handler: FUN_140014f10 (at 0x1400156f4, before the screen's own handler)
  uses: FUN_140041290 (`PreGameLib.GetLastRealmMessages`)
status: derived
date: 2026-12-24
---

# 0x0763 RealmMessages (S2C)

The realm messages the login, realm-select and character screens show in their `RealmMessagesContainer`
(`PreGameLib.GetLastRealmMessages`) `[code]`.

**Where in the flow:** every state. The receive function `FUN_140014f10` takes it itself, on any connection, and the
screen's handler never sees it `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `count` | number of `RealmMessageGroup` records (`+0x00`) `[code]` |
| 1 | count x struct | RealmMessageGroup[count] | `messages` | the messages, each in every language (`*(+0x08)`, stride `0x10`, `FUN_1400ac590`; see [RealmMessageGroup](_STRUCTS.md#realmmessagegroup)) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; nested `struct`s are in `_STRUCTS.md`.

## Behaviour

- The list at `DAT_140c635f0 + 0x1738` (count `+0x1740`) is emptied and filled with the message's groups. Nothing
  else fills it, and no event says it changed: the login and character screens read it as they load, the realm-select
  screen at each `RealmListChanged` `[code]`.
- `GetLastRealmMessages` returns the text of the client's language (`DAT_140c7aac0 + 8`, from 1) of each group, or its
  first text where that one is empty; it returns nothing at all while the list is empty `[code]`.

## Evidence

- Registry entry: opcode 1891 (`struct_size = 16`, `read = FUN_1400a2050`), from `FUN_14006c290` at `0x1400785b7` `[code]`.
