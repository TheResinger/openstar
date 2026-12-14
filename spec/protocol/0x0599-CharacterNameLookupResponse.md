---
opcode: 0x0599
name: CharacterNameLookupResponse
direction: S2C
client_functions:
  read: FUN_1400a2f90
  handler: FUN_1403f3d30 (world dispatcher case 0x1403ec7a5)
  uses: FUN_1403f3b50, FUN_1403f8590, FUN_140400e10
status: derived
date: 2026-11-18
---

# 0x0599 CharacterNameLookupResponse (S2C)

Delivers the resolved character name and metadata for a prior [0x0597 CharacterNameLookupRequest](0x0597-CharacterNameLookupRequest.md), inserting into the client name cache (`FUN_1403f8590`) when `record.status == 0` and invoking registered callbacks in `world+0x6808` and `world+0x6810`.

**Where in the flow:** world entry and in world: server reply to `0x0597`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | NameLookupRecord | `record` | status, `realm_id`, `character_id`, inline `name` (capacity 0x20), and `origin_realm_id` (`+0x00..+0x5f`, `FUN_1400a2eb0`) |
| 1 | 1 | bool | `unknown_60` | 1-bit flag (`+0x60`; copied into callback struct `local_58` when `status == 0`) |
| 2 | 3 | bits | `unknown_64` | 3-bit value (`+0x64`; candidate `idPath`) |
| 3 | 14 | bits | `unknown_68` | 14-bit value (`+0x68`; candidate `idFaction` or `worldZoneId`) |
| 4 | 32 | u32 | `unknown_6c` | 32-bit value (`+0x6c`; candidate `nLevel` or `idClass`) |
| 5 | 1 | bool | `unknown_70` | 1-bit flag (`+0x70`; candidate `bIsOnline`) |
| 6 | 32 | u32/f32 | `unknown_74` | 32-bit value (`+0x74`, read via `FUN_14006c1c0`) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32-bit IEEE 754 float; `s32` = 32-bit signed integer; `wstring` = length-prefixed UTF-16LE string (`FUN_140336040` / `FUN_140336a40`); nested `struct`s are defined in [_STRUCTS.md](_STRUCTS.md).

## Confidence and open questions

- Wire layout (`NameLookupRecord` + `1, 3, 14, 32, 1, 32` bits) and name-cache insertion in `FUN_1403f3b50` are `[code]`-proven.
- Unproven: exact semantics of the trailing metadata fields `unknown_60..unknown_74` (only passed to `world+0x6810` callbacks for `lookup_type` in `{0, 1, 5, 8}`); marked `[inferred]`.
