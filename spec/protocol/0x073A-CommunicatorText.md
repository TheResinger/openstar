---
opcode: 0x073A
name: CommunicatorText
direction: S2C
client_functions:
  read: FUN_1400811a0 (nested FUN_140080f80)
  handler: FUN_140641fa0 (world dispatcher case 0x1403ee6eb)
  uses: FUN_1406416d0 (builds the text), FUN_14043b880 (builds the communicator record), FUN_14043bf30 (shows it)
status: verified
date: 2026-11-21
---

# 0x073A CommunicatorText (S2C)

Shows a one-way communicator message whose text is supplied inline as a `LocalizedMessage` together with the caller `Creature2.tbl` ID and portrait presentation enums (`CommunicatorMessages.tbl` schema; table-driven counterpart is [0x0757](0x0757-CommunicatorMessage.md)) `[code][table]`.

**Where in the flow:** in world: scripted communicator speech not backed by a `CommunicatorMessages.tbl` row `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | struct | LocalizedMessage | `text` | message line and arguments (`+0x00..+0x17`, `FUN_140080f80`; see [LocalizedMessage](_STRUCTS.md#localizedmessage)) `[code]` |
| 1 | 18 | bits | `creature_id` | `Creature2.tbl` row ID of the caller portrait (`+0x18`, event argument `idCreature`; also used with `FUN_140612e30` when `text.text_line_id != 0`) `[code][table]` |
| 2 | 32 | u32 | `display_duration` | display duration (`+0x1C`, same record slot (`+0x40`) as `CommunicatorMessages.displayDuration`, in milliseconds; Lua reads it as `CommunicatorLib.GetMessageLayoutForSpam(idMsg).fDuration` = value * 0.001, `FUN_140757670`) `[code][table]` |
| 3 | 2 | bits | `portrait_placement` | portrait placement (`+0x20`, same slot as `communicatorPortraitPlacementEnum`) `[code][table]` |
| 4 | 2 | bits | `overlay` | portrait overlay (`+0x24`, same slot as `communicatorOverlayEnum`) `[code][table]` |
| 5 | 3 | bits | `background` | portrait background (`+0x28`, same slot as `communicatorBackgroundEnum`) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Nothing is shown if `FUN_1406416d0` fails; otherwise `FUN_14043b880` / `FUN_14043bf30` fires `Communicator_ShowSpamMsg(idMsg, idCreature, strText, bPriority)` (handled by `Datachron`) `[code][lua]`. `idMsg` is the client's own spam sequence number (`++DAT_140c658e0` in `FUN_14043c1a0`), not a table ID; `bPriority` is the record's `+0x3c`, which `FUN_14043b880` sets to `0`. A message whose text is empty is not shown (`FUN_14043bf30`) `[code]`.

## Evidence

- Registry entry: opcode 1850 (`struct_size = 48`, `read = FUN_1400811a0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400811a0`, `FUN_140080f80`, `FUN_1403ec6a0` at `0x1403ee6eb`, `FUN_140641fa0`, `FUN_14043b880`, `FUN_14043bf30`, `FUN_1400b69f0`, `FUN_1400bd6c0`, `CommunicatorMessages.tbl`) matched all 6 wire fields (`LocalizedMessage + 18 + 32 + 2 + 2 + 3` bits, including `LocalizedArg.count`) and `Communicator_ShowSpamMsg` field-for-field. Promoted to `status: verified`.
