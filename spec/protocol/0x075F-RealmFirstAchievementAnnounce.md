---
opcode: 0x075F
name: RealmFirstAchievementAnnounce
direction: S2C
client_functions:
  read: FUN_14008c670
  handler: FUN_1403f38b0 (world dispatcher case 0x1403ec781)
status: derived
date: 2026-11-18
---

# 0x075F RealmFirstAchievementAnnounce (S2C)

Broadcasts a server-wide realm-first achievement announcement, posting a formatted message (`LocalizedText` `0x8361e` or `0x8361f`) to system chat channel `0x19` (`FUN_140003890`) and firing Apollo event `RealmFirstAchievementAnnounce`.

**Where in the flow:** in world: realm-wide broadcast when a player or guild earns a realm-first `Achievement.tbl` row.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `achievement_id` | `Achievement.tbl` row ID (`+0x00`, resolved via `FUN_140643e20`) |
| 1 | 1 | bool | `is_guild` | selects localized template `0x8361e` (`0`, player) vs `0x8361f` (`1`, guild) and passed as arg 2 (`"ibSS"`) (`+0x04`) |
| 2 | str | wstring | `achiever_name` | player or guild name (`+0x08`, `FUN_140336a40`; falls back to `LocalizedText` `0x6c` if empty) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`15` bits + `bool` + `wstring`), system chat channel `0x19`, and `RealmFirstAchievementAnnounce` (`"ibSS"`) are `[code]`-proven.
