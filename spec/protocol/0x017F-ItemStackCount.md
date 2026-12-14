---
opcode: 0x017F
name: ItemStackCount
direction: S2C
client_functions:
  read: FUN_14007fd50
  dispatcher: 0x1403ef075
  handler: FUN_1403c0b20
  uses: FUN_1403b8060 (increase events), FUN_1403b8250 (decrease events)
status: verified
date: 2026-11-19
---

# 0x017F ItemStackCount (S2C)

Updates the stack count (`item + 0x78`) of an item instance already in one of the player's containers `[code]`.

**Where in the flow:** in world — when an existing stack grows or shrinks `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | target item instance GUID (`+0x00`, looked up via `FUN_1403acbb0`) `[code]` |
| 1 | 32 | u32 | `stack_count` | new stack count stored at `item + 0x78` (`+0x08`) `[code]` |
| 2 | 6 | bits | `reason` | `Item.CodeEnumItemUpdateReason` (`+0x0C`, table `0x140c33530`: `0` StackSplit, `1` ConsumeCharge, `2` SpellReagent, `3` Transform, `4` Cheat, `5` Salvage, `6` Extract, `7` Vendor, `8` Quest, `9` SpellEffect, `10` Script, `11` PathReward, `12` ResourceConversion, `13` Auction, `14` MaterialBagConversion, `15` Loot, `16` Buyback, `17` Crafting, `18` NewCharacter, `19` PublicEvent, `20` Mail, `21` PlayerRequested, `22` GuildBank, `23` Trade, `24` HousingCrate, `26` Expired, `27` Gadget, `28` AltSpell, `29` Challenge, `36` PathExplorerReward, `38` LootForge, `39` RewardTrack, `40` MatchingReward, `42` ItemDeprecation, `43` PublicEventObjective, `44` MTXChest, `47` GenericUnlock, `48` RewardRotation; `49` = silent/no-reason) `[code][lua]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- If `stack_count` increased (`new > old`), calls `FUN_1403b8060` with `nCount = new - old`, firing `ItemAdded` (unless `reason == 49`) plus `ChannelUpdate_Loot` / `ChannelUpdate_Crafting` for loot/crafting reasons `[code]`.
- If `stack_count` decreased or stayed equal (`new <= old`), calls `FUN_1403b8250` with `nCount = old - new`, firing `ItemRemoved(itemData, nCount, eReason)` (and `ItemSentToCrate` when `reason == 24`) `[code]`.
- Unknown `item_guid` is logged and ignored; signals inventory update (`events + 0xE88`) when found `[code]`.

## Evidence

- Registry entry: opcode 383 (`struct_size = 16`, `read = FUN_14007fd50`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007fd50`, `FUN_1403ec6a0` at `0x1403ef075`, `FUN_1403c0b20`, `FUN_1403b8060`, `FUN_1403b8250`) matched the 102-bit (`64 + 32 + 6`) layout and all stack-increase / stack-decrease event paths field-for-field. Promoted `status` from `derived` to `verified`.
