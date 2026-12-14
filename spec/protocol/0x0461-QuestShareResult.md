---
opcode: 0x0461
name: QuestShareResult
direction: S2C
client_functions:
  read: FUN_140084fe0
  handler: FUN_140603610 (world dispatcher case 0x1403f077e)
  uses: FUN_14079fc20 (text id by kind and code), FUN_14079f070, FUN_14079f6f0, FUN_14079f9c0 (static RB-tree initializers), FUN_140003890 (chat line)
status: verified
date: 2026-11-19
---

# 0x0461 QuestShareResult (S2C)

The outcome of a quest share, printed on System chat (channel `2`) with a player token (`self`) and a quest link token (`quest`) `[code]`.

**Where in the flow:** in world: after the player shared a quest (C2S [0x045F](0x045F-QuestShare.md)) or answered a share (C2S [0x045E](0x045E-QuestShareResponse.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 15 | bits | `quest_id` | `Quest2.tbl` row ID (`+0x00`, quest lookup `FUN_1405a8a40`; bound as placeholder token `"quest"` via `FUN_1404dd130`) `[code][table]` |
| 1 | 3 | bits | `kind` | `1`, `2`, or `3` (`+0x04`): selects one of three RB-tree code-to-text maps (`DAT_140c7f758` = sharer view, `DAT_140c7f778` = recipient view, `DAT_140c7f798` = auto-share view) in `FUN_14079fc20`; other values return `0` and print nothing `[code]` |
| 2 | 32 | u32 | `code` | key looked up in the map selected by `kind` (`+0x08`), yielding a `LocalizedText.tbl` row ID `[code][table]` |
| 3 | 32 | u32 | `unit_id` | subject player's world unit ID (`+0x0C`, resolved via `FUN_1403d90d0` with fallback to controlled local player `*(world + 0x78)`, bound as token `"self"` via `FUN_1404db7e0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Formats the mapped `LocalizedText.tbl` entry with `"self"` (`$1n` / `$1p`) and `"quest"` (`$2n` quest link) arguments (`FUN_1406416d0` path) and prints it via `FUN_140003890(chat, 2, 0, text, 0, 0)` (System chat); fires no dedicated Apollo event `[code]`.
- Exact `(kind, code) -> LocalizedText.tbl` mappings populated at startup by `FUN_14079f070` (`kind = 1`), `FUN_14079f6f0` (`kind = 2`), and `FUN_14079f9c0` (`kind = 3`) `[code][table]`:

| `kind` | `code` | `LocalizedText` ID | `en-US` Format String |
|---:|---:|---:|---|
| `1` (to sharer) | `3` | `99852` (`0x1860c`) | `"$1n cannot accept the quest (character level is too low)."` |
| `1` (to sharer) | `7, 8, 11, 12` | `99853` (`0x1860d`) | `"$1n does not meet the prerequisites for that quest."` |
| `1` (to sharer) | `19` | `99904` (`0x18640`) | `"$1n is waiting on another shared quest"` |
| `1` (to sharer) | `20` | `100597` (`0x188f5`) | `"You are not in a group."` |
| `1` (to sharer) | `23` | `99851` (`0x1860b`) | `"$1n is already on that quest."` |
| `1` (to sharer) | `24` | `99854` (`0x1860e`) | `"$1n has completed that quest."` |
| `1` (to sharer) | `25` | `100621` (`0x1890d`) | `"That quest cannot be shared."` |
| `1` (to sharer) | `26` | `99905` (`0x18641`) | `"$1n was offered the quest $2n."` |
| `1` (to sharer) | `27` | `99890` (`0x18632`) | `"$1n rejects your quest."` |
| `1` (to sharer) | `28` | `99849` (`0x18609`) | `"$1n accepts your quest."` |
| `1` (to sharer) | `30` | `99850` (`0x1860a`) | `"$1p Quest Log is full."` |
| `1` (to sharer) | `31` | `308780` (`0x4b62c`) | `"$1n is too far away to receive the quest."` |
| `2` (to recipient) | `3` | `99857` (`0x18611`) | `"Your character level is too low to accept $1p quest."` |
| `2` (to recipient) | `12` | `99858` (`0x18612`) | `"You do not meet the prerequisites for $1p quest."` |
| `2` (to recipient) | `20` | `100597` (`0x188f5`) | `"You are not in a group."` |
| `2` (to recipient) | `27` | `99908` (`0x18644`) | `"You reject $1p quest."` |
| `2` (to recipient) | `28` | `99855` (`0x1860f`) | `"You accept $1p quest."` |
| `2` (to recipient) | `30` | `99856` (`0x18610`) | `"You cannot accept $1p quest (Quest Log is full)."` |
| `3` (auto-share) | `0` | `99855` (`0x1860f`) | `"You accept $1p quest."` |
| `3` (auto-share) | `3` | `99857` (`0x18611`) | `"Your character level is too low to accept $1p quest."` |
| `3` (auto-share) | `12` | `99858` (`0x18612`) | `"You do not meet the prerequisites for $1p quest."` |
| `3` (auto-share) | `20` | `100597` (`0x188f5`) | `"You are not in a group."` |
| `3` (auto-share) | `25` | `100621` (`0x1890d`) | `"That quest cannot be shared."` |

## Evidence

- Registry entry: opcode 1121 (`struct_size = 16`, `read = FUN_140084fe0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_140084fe0`, `FUN_1403ec6a0` at `0x1403f077e`, `FUN_140603610`, `FUN_14079fc20`, `FUN_14079f070`, `FUN_14079f6f0`, `FUN_14079f9c0`) matched all 4 wire fields (`15 + 3 + 32 + 32 = 82` bits), token/chat formatting, and all 23 RB-tree `(kind, code) -> LocalizedText.tbl` entries. Promoted `status` from `derived` to `verified`.
