---
opcode: 0x04CA
name: GuildBankResult
direction: S2C
client_functions:
  read: FUN_140091e50
  handler: FUN_140582560 (world dispatcher case 0x1403efff9)
status: derived
date: 2026-11-18
---

# 0x04CA GuildBankResult (S2C)

Secondary Guild/Bank result packet sharing the exact codec (`FUN_140091e50`) and handler (`FUN_140582560`) of [0x04C9 GuildResult](0x04C9-GuildResult.md), firing `GuildResult(guild, strName, nRank, eResult)`.

**Where in the flow:** in world (Level 12+ Circles / Guilds / Guild Bank): server outcome/error reply routed through the second `GuildResult` opcode.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`; `0` passes `nil` `guild` userdata) |
| 1 | 32 | u32 | `rank_or_arg` | rank or tab integer passed as 3rd arg to `GuildResult` (`+0x10`) |
| 2 | str | wstring | `target_name` | subject name passed as 2nd arg to `GuildResult` (`+0x18`, `FUN_140336a40`) |
| 3 | 8 | u8 | `result_code` | `GuildLib.GuildResult_*` outcome enum passed as 4th arg `eResult` to `GuildResult` (`+0x20`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`FUN_140091e50`) and handler (`FUN_140582560` at `0x1403efff9`) are `[code][lua]`-proven; which server subsystem emits `0x04CA` vs `0x04C9` is `[inferred]` (e.g. bank/registrar service vs guild service) because the client handles both identically.
