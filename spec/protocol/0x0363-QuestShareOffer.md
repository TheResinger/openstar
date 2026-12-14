---
opcode: 0x0363
name: QuestShareOffer
direction: S2C
client_functions:
  read: FUN_14008f4c0
  dispatcher: 0x1403eeddc (inline handler)
  uses: FUN_1405a8a40 (`Quest2.tbl` lookup), FUN_1400ea3e0
status: verified
date: 2026-11-19
---

# 0x0363 QuestShareOffer (S2C)

Notifies the player that group member `unit_id` has offered to share `quest_id` `[code]`.

**Where in the flow:** in world — delivered to group members after another player sends C2S [0x045F](0x045F-QuestShare.md); answered with C2S [0x045E](0x045E-QuestShareResponse.md) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | sharing player's world unit ID (`+0x00`, second argument of `Dialog_QuestShare`) `[code]` |
| 1 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x04`, resolved via `FUN_1405a8a40`; unknown IDs are ignored) `[code][table]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Fires Apollo event `Dialog_QuestShare(queToShare, unitSharer)` (`"QU"`, timeout `Quest.kQuestShareAcceptTimeoutMs = 10000`) `[code][lua]`.

## Evidence

- Registry entry: opcode 867 (`struct_size = 8`, `read = FUN_14008f4c0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008f4c0`, `FUN_1403ec6a0` at `0x1403eeddc`, `FUN_1405a8a40`) matched the 47-bit (`32 + 15`) layout and `Dialog_QuestShare` (`"QU"`) event field-for-field. Promoted `status` from `derived` to `verified`.
