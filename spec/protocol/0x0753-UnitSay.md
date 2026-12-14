---
opcode: 0x0753
name: UnitSay
direction: S2C
client_functions:
  read: FUN_140081090 (nested FUN_140080f80)
  handler: FUN_140641bd0 (world dispatcher case 0x1403ee6cd)
  uses: FUN_1406416d0 (formats a LocalizedMessage), FUN_1403e0020 (NPCSay line + bubble), FUN_140475ef0 (bubble, fires `UnitTextBubbleCreate`), FUN_140472ed0 (plays voice-over)
status: verified
date: 2026-11-21
---

# 0x0753 UnitSay (S2C)

Makes a spawned world unit speak a `LocalizedMessage`: speech bubble + `NPCSay` (channel `20`), speech bubble alone, or `Emote` chat (channel `8`) `[code]`.

**Where in the flow:** in world: creature or object speech `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | LocalizedMessage | `message` | speech line and arguments (`+0x00..+0x17`, `FUN_140080f80`; see [LocalizedMessage](_STRUCTS.md#localizedmessage)) `[code]` |
| 1 | 32 | u32 | `unit_id` | speaking world unit ID (`+0x18`; message is ignored if `unit_id` is not locally spawned) `[code]` |
| 2 | 1 | bool | `as_emote` | when `1` (`+0x1C`), suppresses the speech bubble and posts on chat channel `8` (`Emote`) with the unit's name `[code]` |
| 3 | 1 | bool | `bubble_only` | when `as_emote == 0` (`+0x20`): `0` = posts on channel `20` (`NPCSay`) + bubble (`FUN_1403e0020`); `1` = bubble only (`FUN_140475ef0`) `[code]` |
| 4 | 32 | f32 | `bubble_seconds` | bubble duration in seconds (`+0x24`, `FUN_14006c1c0`; `<= 0` uses client text-speed default) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Bubble path fires `UnitTextBubbleCreate(unit, strText, true, fDuration)` (`"USbf"`); voice-over of `message.text_id` (or `message.text_line_id` fallback) is played from `unit` via `FUN_140472ed0` `[code]`.

## Evidence

- Registry entry: opcode 1875 (`struct_size = 40`, `read = FUN_140081090`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140081090`, `FUN_140080f80`, `FUN_1403ec6a0` at `0x1403ee6cd`, `FUN_140641bd0`, `FUN_1403e0020`, `FUN_140475ef0`, `FUN_1400b69f0`, `FUN_1400bd6c0`) matched all 5 wire fields (including `LocalizedArg.count`) and `as_emote` / `bubble_only` dispatch field-for-field. Promoted to `status: verified`.
