---
opcode: 0x0943
name: ItemUseRequest
direction: C2S
client_functions:
  write: FUN_1400937b0 (nested FUN_1400a8c80, FUN_1400a89e0)
  size: FUN_1400937a0
  sender: FUN_140398cc0
  callers: FUN_1403998e0 (bag right-click, DDUseItemWithInventory, DDUseItemWithTarget, action-bar item shortcuts, resource-node handler FUN_14039d8c0, target-action handler FUN_140397850)
status: verified
date: 2026-11-19
---

# 0x0943 ItemUseRequest (C2S)

Asks to use an item via its activation spell (`ItemSpecial.spell4IdOnActivate` through `Item2.itemSpecialId00`). Names the item's `ItemLocation` instead of a spell ID; the server answers as for any cast ([0x07FD](0x07FD-SpellStartOwn.md) / [0x07FC](0x07FC-SpellCastResult.md) / [0x07F4](0x07F4-SpellGo.md) / [0x07FE](0x07FE-SpellFinish.md), see [_COMBAT.md](_COMBAT.md)). Charge or stack consumption uses [0x00CA](0x00CA-ItemCharges.md), [0x017F](0x017F-ItemStackCount.md), or [0x0148](0x0148-ItemRemove.md). Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code][table]`.

**Where in the flow:** in world: the player right-clicks a usable bag/quest-tool item, confirms an item cursor/reticle target, harvests a tradeskill node with an equipped `WeaponTool`, or activates an action-bar item shortcut, Gadget (`GCBar 0`), or Potion (`GCBar 27`). See [_ITEM-USE-ACTION-BARS.md](_ITEM-USE-ACTION-BARS.md#2-real-inventory-item-use--quest-tool-items-0x0943) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `client_cast_id` | client cast counter (`+0x00`, `cast+0x60`), as in [0x009A](0x009A-CastAbilitySlot.md) `[code]` |
| 1 | struct | ItemLocation | `item_location` | container and slot of the item being used (`+0x04..+0x0b`, `FUN_1400a8c80`) `[code]` |
| 2 | 32 | u32 | `target_unit_id` | cast target unit ID (`+0x0c`, `cast+0x158`; `0` for none) `[code]` |
| 3 | struct | ItemLocation | `target_item_location` | second item targeted by an item-on-item cast (`+0x10..+0x17`, `FUN_1400a8c80`); `location = 300`, `slot = 0xFFFFFFFF` when unused `[code]` |
| 4 | struct | Vector3 | `position` | stored ground-target position (`+0x18..+0x23`, `FUN_1400a89e0`, from `world+0x6d10`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Central item-use router (`FUN_1403998e0`, `[code]`):** decides what 'use' does from `Item2` / `ItemSpecial`, and only the activation-spell branch sends `0x0943`:
  - Unusable salvageable item (`(Item2.flags & 0x100) != 0`, `FUN_1403ad020 == 0`): sends [0x015E ItemSalvageRequest](0x015E-ItemSalvageRequest.md).
  - Equippable gear in a non-equipped container (`(Item2.flags & 0x400) != 0 && equippedSlotFlags != 0 && item_location.location != 0`, unless `(Item2.flags & 0x200) != 0` "use without equipping"): sends [0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md). Once equipped (`location == 0`, e.g. Gadget `(0, 11)` or WeaponTool `(0, 6)`), activation proceeds to the spell branch.
  - Active mount spell (`spell4IdOnActivate == *(u32 *)(world + 0x67b0)` while mounted): dismounts via `FUN_14039e400` ([0x01AF VehicleDisembarkRequest](0x01AF-VehicleDisembarkRequest.md)).
  - `Item2.prerequisiteId` (`+0x198`): checked against `DAT_140c659a0`; failure fires `PrereqFailureMessage` and `SpellCastFailed` (`0x11 SpellPreRequisites`).
  - `spell4IdOnActivate == 0` fallbacks: **quest-starting item (`Item2.quest2IdActivation`, `+0x1b0`)** runs `FUN_14039c8a0` (auto-sends [0x0365](0x0365-QuestRetry.md) / [0x035B](0x035B-QuestAccept.md) if `(Quest2.flags & 0x800) != 0 && type < 4`, else opens the local quest offer dialog); **decor item (`+0x1d0`)** sends [0x04E7 DepositDecorItem](0x04E7-DepositDecorItem.md); **unlock item (`+0x1d8`)** runs `FUN_1404528b0` (`0x0400`); else fails with `0x17 ItemNoSpellId`.
- **Targeting modes (`[code]`):**
  - `Spell4TargetMechanics.targetType == 6` (item-on-item): `MainBagWindow` (`FUN_1406d34c0`) starts `"DDUseItemWithInventory"` drag; dropping on a target bag item (`FUN_1406d50f0`) populates `target_item_location` (`0x5a TargetUnknown` if empty; `0x05`/`0x5b` if not `targetType 6`).
  - `Spell4TargetMechanics.targetType == 1` (unit-targeted quest tool, e.g. Q3619 Surveying Device): `FUN_1406d34c0` tests the current target via `FUN_1403986f0`; if valid it casts immediately, else enters `"DDUseItemWithTarget"` cursor mode (`FUN_1406d5750` world click populates `target_unit_id`).
  - `Spell4TargetMechanics.targetType == 4` (ground-reticle AoE): `FUN_1403998e0` arms reticle mode `1` (`world + 0x6cf4 = 1`, `world + 0x6cf8 = item_location`); a world click (`FUN_1404d8db0`) sends `0x0943` with the `position` (`world + 0x6d10`) that `FUN_14053a210` keeps each frame.
  - Self / instant (`targetType == 0`): sends immediately (`target_item_location = (300, 0xFFFFFFFF)`).
- **Quest tool & charge checks in `FUN_140398cc0` (`[code][table]`):**
  - `Item2.maxCharges != 0` (`+0x1a4`) and `item->charges == 0` (`+0x7c`) -> `0x19` (`ItemCharges`).
  - `player_level < item_required_level` -> `0x1a` (`ItemTooHighLevel`).
  - **`Item2.quest2IdActivationRequired` (`+0x1b4`, `350` rows) & `questObjectiveActivationRequired` (`+0x1b8`):**
    - `obj_idx == -1`: quest must be `1 Accepted` (`2 Achieved` / `3 Completed` -> `0x1d ItemObjectiveComplete`, else `0x1c ItemQuestRequirementsNotMet`).
    - `obj_idx >= 0`: completed objective (`FUN_1405510d0`) -> `0x1d`; inactive/unrevealed objective (`FUN_140550c00`) -> `0x1c`; for checklist objectives (`type` in `{10, 13, 14, 18}` or `{27, 28}` subtype `1`/`2`, `FUN_1405517a0`) when `target != controlled_unit`, requires `target + 0x35f8 != -1` and checklist bit unset (`FUN_140551730 == 0`), else `0x1c`.
  - Standard cast validation (`FUN_1403988d0`) runs next; a failure fires `SpellCastFailed` locally.
- **Deferral, approach & bar shortcuts (`[code]`):**
  - Using while mounted or sitting/emoting (`controlled + 0x1cc != 0`) dismounts (`FUN_14039e400`) or stands up (`FUN_1403a2550`) and queues executor case `1` (`world + 0x6648 = 1`), re-verifying `item->guid` (`world + 0x66b0`) in `FUN_14039eaf0` before retrying. Out-of-range (`0x69`) starts the walk of kind `3` ([interaction.md](../rules/interaction.md) §3.4).
  - Action-bar item shortcuts (`shortcut_type = 1` on `ABar` slots `12..47` via [0x016A](0x016A-ActionBarShortcutSet.md), `GCBar 0` Gadget `(0, 11)`, and `GCBar 27` Potion `world + 0x7f70`) resolve the first matching stack across containers `+0xa0, +0xb8, +0x118, +0x130` (`FUN_1405c8ec0`) and call `FUN_1403998e0` -> `0x0943` (forwarding to CSI `world + 0x7188` if active for that item's spell).

## Gathering tool

Clicking a target with activation type `0x53` (`TradeskillNode`, entry at `0x140c498a8`) reaches `FUN_14039d8c0`, resolves the node's `Creature2` harvesting-info reference at `+0xA8` (`FUN_140244b00`) and tier (`FUN_140246480`), checks any harvesting prerequisite, looks up `ItemLocation (0, 6)` (`WeaponTool`), and calls `FUN_1403998e0` at `0x14039d98c` -> `FUN_140398cc0` -> **0x0943** at `0x140399159`. Farmer (`profession 20`, tier row `+0x04`) skips `0x0943` and branches to `FUN_14077df60` -> `FUN_140397850` -> `FUN_140397740` `[code][table]`.

### Harvest results

Harvest loot delivery uses standard S2C capabilities ([0x07F2](0x07F2-LootList.md), [0x0199](0x0199-SupplySatchelCount.md), [0x0111](0x0111-ItemAdd.md)); which route a specific retail node used is server-side `[unproven]`.

## Evidence

- Registry entry: opcode 2371 (`struct_size = 36`, `size = FUN_1400937a0`, `write = FUN_1400937b0`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_1400937a0`, `FUN_1400937b0`, `FUN_1400a8c80`, `FUN_1400a89e0`, `FUN_140398cc0`, `FUN_1403998e0`, `FUN_14039d8c0`) matched all five wire fields (`242` bits: `client_cast_id`, `ItemLocation item_location`, `target_unit_id`, `ItemLocation target_item_location`, `Vector3 position`), selector `3`, and item-use / gathering validation field-for-field, and fixed stale link filenames in the intro (`0x07FD-SpellStartOwn.md`, etc.). Promoted to `status: verified`.
