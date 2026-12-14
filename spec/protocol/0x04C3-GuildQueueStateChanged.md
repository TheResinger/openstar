---
opcode: 0x04C3
name: GuildQueueStateChanged
direction: S2C
client_functions:
  read: FUN_140092920
  handler: FUN_14057c970 (via FUN_1405845f0, world dispatcher case 0x1403f00a1)
status: derived
date: 2026-11-18
---

# 0x04C3 GuildQueueStateChanged (S2C)

Updates a Warparty or Arena Team's matchmaking `queue_state` (`guild + 0x230`, `Game.Guild:GetQueueState`), posts localized battle-queue system chat (`0x6a6f5..0x6a6fc`), and fires `GuildQueueStateChanged(guild)`.

**Where in the flow:** in world (Warparty / Arena Team): server broadcast as the team queues, locks its Warplot build map, enters battle, or leaves the queue.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | GuildIdentity | `guild` | target `(realm_id, guild_id)` (`+0x00..+0x0f`, matched by `FUN_1405845f0`) |
| 1 | 3 | bits | `queue_state` | `GuildLib.GuildQueueState_*` (`+0x10` -> `guild + 0x230`: `0` `Normal` `0x6a6fc`, `1` queuing `0x6a6f5`, `2` `Queuing` `0x6a6f7`, `4` `CanLock` `0x6a6f9`, `5` `Locked` `0x6a6fa`, `6` `InBattle` `0x6a6fb`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`GuildIdentity` + `3`-bit `queue_state` via `FUN_140092920`), `LocalizedText` `0x6a6f5..0x6a6fc`, and `FUN_14057c970` (`GuildQueueStateChanged` `"Z"`) are `[code][lua][table]`-proven.
