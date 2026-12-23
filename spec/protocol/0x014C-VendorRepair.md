---
opcode: 0x014C
name: VendorRepair
direction: C2S
client_functions:
  write: FUN_140088e60
  size: FUN_14007cf70
  senders: FUN_14050cf00 (Lua RepairItemVendor), FUN_1403c2a20 (Lua RepairAllItemsVendor FUN_14050d070 and Guild.RepairAllItemsVendor FUN_14069c760), FUN_1403c28f0 (Guild.RepairItemVendor FUN_14069c6d0)
  send: FUN_1403f4900
status: derived
date: 2026-11-19
---

# 0x014C VendorRepair (C2S)

Repairs one item or all damaged items at the open repair-capable vendor, paid either from player credits or a guild repair allowance `[code]`. Sent through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3` `[code]`.

**Where in the flow:** in world — the `Vendor` addon's Repair tab (`RepairItemVendor`, `RepairAllItemsVendor`, `Guild:RepairItemVendor`, `Guild:RepairAllItemsVendor`) `[code][lua]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `item_guid` | item instance GUID (`+0x00`, `item vtable + 0x30`); `0` = repair all `[code]` |
| 1 | 64 | u64 | `guild_id` | paying guild ID (`+0x08`, `*(uint64_t *)guild`); `0` = pay with the player's own credits `[code]` |
| 2 | 64 | u64 | `available_funds` | repair-all budget (`+0x10`): player cash (`world + 0x15F8`) or guild remaining repair allowance (`rank_limit - used` in `FUN_14069c760`) when `item_guid == 0`, and `0` on single-item repairs `[code]`; how the server uses `available_funds` `[unproven]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- Sent only while the active interaction type is `0x31` (`Vendor`) and the vendor's `unit + 0x36D8` repair flag is set, which it is for every registered unit (`FUN_140456960`) `[code]`. Single-item repair checks that the item is damaged (`FUN_140569f10`) and its repair cost (`FUN_1403b54a0`) fits available funds; repair-all sums repair cost across equipped, bag, and bank containers `[code]`.
- Expected server replies: per-item `ItemDurabilityUpdate` and currency / guild-bank update `[code][lua]`.

## Evidence

- Registry entry: opcode 332 (`struct_size = 24`, `size = FUN_14007cf70`, `write = FUN_140088e60`), from `FUN_14006c290` at `0x1400705fd` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x1400705fd`, `FUN_14007cf70`, `FUN_140088e60`, `FUN_14050cf00`, `FUN_14050d070`, `FUN_1403c28f0`, `FUN_1403c2a20`, `FUN_14069c6d0`, `FUN_14069c760`) matched the 192-bit (`64 + 64 + 64`) layout and all four player/guild repair callers field-for-field. Kept `status: derived` because the server-side role of `available_funds` remains `[unproven]`.
