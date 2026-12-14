---
opcode: 0x00B6
name: BankQuickMoveRequest
direction: C2S
client_functions:
  write: FUN_140082c10
  size: FUN_140082c00
  sender: FUN_1406d34c0 (BagWindow right-click handler at 0x1406d39f7)
status: derived
date: 2026-11-18
---

# 0x00B6 BankQuickMoveRequest (C2S)

Asks the server to quick-transfer an item between the player's personal inventory (container `1`) and the currently open Character Bank (container `2`, interaction `0x42`) or Shared Realm Bank (container `10`, interaction `0x43`) without specifying a destination slot. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`.

**Where in the flow:** in world while a Character Bank (`0x42`) or Shared Realm Bank (`0x43`) window is open: the player right-clicks an item in their Inventory `BagWindow` to deposit it, or right-clicks an item in the Bank / Shared Realm Bank `BagWindow` to withdraw it. See [_BANK.md](_BANK.md).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | unique 64-bit instance GUID of the clicked item (`+0x00`, `item->GetGuid()` at `vtable+0x30`) |
| 1 | 1 | bool | `to_bank` | transfer direction (`(int)*(+0x08) != 0`): `1` = deposit from Inventory (`location = 1`) into the active bank (`0x42` Character Bank or `0x43` Shared Realm Bank); `0` = withdraw from Character Bank (`location = 2`) or Shared Realm Bank (`location = 10`) into Inventory (`location = 1`) |

Types: `u64` = 64-bit unsigned integer, LSB first in the stream; `bool` = 1 bit (`0` or `1`). Total payload size is **65 bits** (`FUN_140082c00` adds `0x41`).

## Behaviour

- **Deposit trigger (`to_bank = 1`, `FUN_1406d34c0` at `0x1406d399c..0x1406d3a01`):**
  - When the player right-clicks an occupied cell in an Inventory `BagWindow` (`vtable+0x238 != 0`, i.e., `IsBank="0"` and `IsSharedRealmBank="0"`) with no special cursor modifier (`window_mgr+0xb3c` not `1` ItemLink, `2` DressingRoom, or `4` ContextMenu), `FUN_1406d34c0` checks `*(int *)(world + 0x6644) - 0x42U < 2` (`0x42` Bank or `0x43` SharedRealmBank) **before** item use, vendor sell (`0x31`), salvage, or right-click equip (`FUN_140399de0`).
  - Consequently, while `0x42` or `0x43` is open, right-clicking **any** inventory item—including equippable gear, consumables, or unequipped bag items—sends `0x00B6 {item_guid, to_bank = 1}` to deposit the item into bank storage rather than equipping or activating it. (Equipping a bag into `BankBag0..BankBag9` requires dragging it onto `BagBtn21..BagBtn30`, which sends [0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md) with `destination = {0, 21..30}`.)
- **Withdraw trigger (`to_bank = 0`, `FUN_1406d34c0` at `0x1406d3bed..0x1406d3c3a`):**
  - When the player right-clicks an occupied cell in a Character Bank `BagWindow` (`IsBank="1"`, `vtable+0x240 != 0`, container `2`) or Shared Realm Bank `BagWindow` (`IsSharedRealmBank="1"`, `vtable+0x248 != 0`, container `10`), `FUN_1406d34c0` resolves the item at `world + 0xa0` (`FUN_1403ac780`) and sends `0x00B6 {item_guid, to_bank = 0}`.
- **No client-side pre-validation or `0x309` pending lock:**
  - Unlike [0x0182 ItemMoveRequest](0x0182-ItemMoveRequest.md) (`FUN_1403c17d0`) and [0x017D ItemSplitRequest](0x017D-ItemSplitRequest.md) (`FUN_1403c0b20`), `0x00B6` does **not** run `FUN_1403ad100` locally and does **not** start the local 10 s pending-item cooldown (`type 3, id 0x309`).
  - The server must therefore enforce all preconditions itself:
    1. Player has an active `0x42` (`Bank`) or `0x43` (`SharedRealmBank`) interaction (`0x07EA`) with a valid, alive, non-hostile banker/depositron unit within `6.0` m, and the player is alive and not trading.
    2. `item_guid` belongs to the player and currently resides in `location = 1` (when `to_bank == 1`) or in the open bank container (`location = 2` for `0x42`, `location = 10` for `0x43`, when `to_bank == 0`).
    3. For Shared Realm Bank (`0x43` / `location = 10`), the account holds `Entitlement` `74` (`SharedRealmBankUnlock > 0`), destination slot `< 20 + 10 * count(Entitlement 75)`, and the item passes shared-realm-bank transferability rules (`!soulbound`, etc.; cf. `FUN_1403ad100` error `0x2b`).
    4. Destination container has capacity (`slot < active_slots`: `16 + sum(Bag0..Bag3)` for `location = 1`; `32 + sum(BankBag0..BankBag9)` for `location = 2`; `20 + 10 * count(75)` for `location = 10`) or a compatible partial stack.
- **Expected S2C responses:**
  - Whole-stack move to an empty destination slot: [0x0569 ItemMove](0x0569-ItemMove.md) `{item_guid, inventory_id}` where `inventory_id = ((dest_location & 0xFF) << 8) | (dest_slot & 0xFF)`.
  - Stack merge into an existing partial stack of the same `Item2` ID: [0x017F ItemStackCount](0x017F-ItemStackCount.md) updating the destination stack (plus [0x0148 ItemRemove](0x0148-ItemRemove.md) on `item_guid` if fully consumed, or a second `0x017F` + `0x0569` if remainder overflows into a free slot).
  - Rejection (destination full, item restricted from Shared Realm Bank, interaction closed): [0x056A ItemOperationError](0x056A-ItemOperationError.md) `{item_guid, error}` (or [0x0106](0x0106-GenericError.md)).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** opcode `0x00B6` registration (`0x140070098..0x1400700ca`), 65-bit wire layout (`FUN_140082c00` / `FUN_140082c10`), selector-3 world-frame wrapping (`FUN_1403f4900`), and both `BagWindow` right-click send sites (`to_bank = 1` on Inventory while `0x42`/`0x43` is open; `to_bank = 0` on Bank / Shared Realm Bank) without starting cooldown `0x309`.
- **Unproven from client binary alone:**
  1. Whether the retail server tried merging into existing partial stacks in the destination container before choosing the lowest-index empty slot, or always chose the first empty slot. Both produce valid S2C sequences (`0x017F`/`0x0148` vs `0x0569`) that the client handles cleanly.
  2. Exact `0x056A` error enum values returned by retail on bank-full vs inventory-full quick-moves (pending a capture or server error-table derivation).

## Evidence

- Registry entry: opcode 182 (`0x140070098..0x1400700ca`).
- Sender entry: `0x00b6` (`FUN_1406d34c0` at `0x1406d39f7`).
- Capture verification is pending.
