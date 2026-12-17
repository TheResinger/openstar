---
opcode: 0x0164
name: InstanceSettingsDialog
direction: S2C
client_functions:
  read: FUN_14008efd0
  dispatcher: 0x1403ef7f0
  handler: FUN_1403b9720
  uses: FUN_1404259d0 (builds Lua table and fires ShowInstanceGameModeDialog)
status: verified
date: 2026-11-19
---

# 0x0164 InstanceSettingsDialog (S2C)

Opens the `InstanceSettings` dialog (difficulty, level scaling, Prime level) for an activated instance portal unit `[code][lua]`.

**Where in the flow:** in world — after activating an instance portal that offers configurable difficulty / Prime settings `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | portal world unit ID (`+0x00`, stored at `world + 0x7D84`; when the unit's creature type-table entry has `+0x14 == 1`, `FUN_1403b9720` also opens interaction type `0x24` `InstancePortal`) `[code]` |
| 1 | 2 | bits | `difficulty_flags` | available difficulties (`+0x04`): bit `0` Lua `bDifficultyNormal`, bit `1` Lua `bDifficultyVeteran` `[code][lua]` |
| 2 | 11 | bits | `instance_flags` | instance capability mask (`+0x08`): bit `0` (`0x001`) Lua `bFlagsScaling`, bit `9` (`0x200`) Lua `bHasPrimeLevels`; other bits unread by `FUN_1404259d0` `[code][lua]` |
| 3 | 2 | bits | `existing_difficulty` | Lua `nExistingDifficulty` (`+0x0C`, `0x140425e60`): `0` Normal, `1` Veteran, `2` no existing instance (`GroupLib.Difficulty.Count`) `[code][lua]` |
| 4 | 8 | u8 | `max_prime_level_world` | Lua `nMaxPrimeLevelWorld` (`+0x10`, `0x140425d57`): highest Prime level configured for the world `[code][lua]` |
| 5 | 8 | u8 | `max_prime_level_group` | Lua `nMaxPrimeLevelGroup` (`+0x11`, `0x140425d9b`): highest Prime level unlocked by the group `[code][lua]` |
| 6 | 8 | u8 | `scaling_level` | Lua `nScalingLevel` (`+0x12`, `0x140425e23`) `[code][lua]` |
| 7 | 1 | bool | `existing_scaling` | Lua `bExistingScaling` (`+0x14`, `0x140425eaa`) `[code][lua]` |
| 8 | 8 | u8 | `existing_prime_level` | Lua `nExistingPrimeLevel` (`+0x18`, `0x140425ddf`): Prime level of an existing saved/open instance `[code][lua]` |
| 9 | 1 | bool | `is_raid` | Lua `bIsRaid` (`+0x1C`, `0x140425f66`) `[code][lua]` |
| 10 | 1 | bool | `prime_allowed` | Lua `bPrimeAllowed` (`+0x20`, `0x140426024`) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403b9720` -> `FUN_1404259d0` builds `tData` and fires Apollo event `ShowInstanceGameModeDialog(tData)` (`InstanceSettings` addon) `[code][lua]`. Send `existing_difficulty = 2` when no active instance exists; confirming sends [0x0163 SelectInstanceSettings](0x0163-SelectInstanceSettings.md) and closing sends [0x00D2 CloseInstanceSettings](0x00D2-CloseInstanceSettings.md) `[code][lua]`.

## Evidence

- Registry entry: opcode 356 (`struct_size = 36`, `read = FUN_14008efd0`), from `FUN_14006c290` at `0x1400722dd` `[code]`.
- Field-to-Lua-key loads verified in `FUN_1404259d0` disassembly (`0x140425b78..0x140425eaa`) and `InstanceSettings.lua` `[code][lua]`.

## Offsets corrected (2026-12-17)

The reader `FUN_14008efd0` stores the fields at `+0x00, +0x04, +0x08, +0x0C, +0x10, +0x11, +0x12, +0x14, +0x18,
+0x1C, +0x20` (the three `u8`s packed, then `existing_scaling` in its own dword). `FUN_1404259d0` reads them from
those offsets: `byte [+0x10]` with key `nMaxPrimeLevelWorld` (`0x140b006d0`), `byte [+0x11]` with
`nMaxPrimeLevelGroup` (`0x140b007d0`), `byte [+0x18]` with `nExistingPrimeLevel` (`0x140b007a8`), `byte [+0x12]` with
`nScalingLevel` (`0x140b00788`), `dword [+0x0C]` with `nExistingDifficulty` (`0x140b00760`), then the dwords at
`+0x14`, `+0x1C` and `+0x20` as `bExistingScaling`, `bIsRaid` and `bPrimeAllowed`. The wire order and the names were
already right; only the in-memory offsets of fields 5..10 were not.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400722dd`, `FUN_14008efd0`, `FUN_1403ec6a0` at `0x1403ef7f0`, `FUN_1403b9720`, `FUN_1404259d0`) matched all 11 fields (`32 + 2 + 11 + 2 + 8 + 8 + 8 + 1 + 8 + 1 + 1` = 82 bits) and every Lua table key field-for-field. Promoted `status` from `derived` to `verified`.
