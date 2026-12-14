---
opcode: 0x049F
name: GuildRecruitmentAvailabilityUpdate
direction: S2C
client_functions:
  read: FUN_140092c10
  handler: world dispatcher inline case 0x1403f045b (via FUN_1405845f0)
status: derived
date: 2026-11-18
---

# 0x049F GuildRecruitmentAvailabilityUpdate (S2C)

Updates the local player's recruitment-contact availability flag (`guild + 0x37c = member_flags & 2`, read by `Game.Guild:GetMyRecruitmentAvailability`) when `member` matches `guild + 0x318/+0x320`.

**Where in the flow:** in world (Level 12+ Guilds): server response/update after `Game.Guild:SetMyRecruitmentAvailability` ([0x04B1](0x04B1-GuildOperation.md) selector `0x27`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | struct | ItemCharacterIdentity | `member` | target member `(realm_id, character_id)` (`+0x10..+0x1f`, checked against `guild + 0x318/+0x320`) |
| 2 | 32 | u32 | `member_flags` | member flags word (`+0x20`; client stores `member_flags & 2` at `guild + 0x37c`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity`, `ItemCharacterIdentity`, `u32` via `FUN_140092c10`), inline handler `0x1403f045b` (`guild + 0x37c = flags & 2`), and `Game.Guild:GetMyRecruitmentAvailability` (`FUN_14069d350`) reading `guild + 0x37c` are `[code][lua]`-proven.
