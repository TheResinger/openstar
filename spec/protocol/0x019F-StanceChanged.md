---
opcode: 0x019F
name: StanceChanged
direction: S2C
client_functions:
  read: FUN_14008e170
  dispatcher: 0x1403ef726
  handler: FUN_1403b9530
  uses: FUN_1405e73e0, FUN_1405c7960, FUN_1405c7620
status: derived
date: 2026-11-20
---

# 0x019F StanceChanged (S2C)

Selects the active entry in the class innate stance manager (`world + 0x6D90`, current index at `+0x30`), binds the corresponding active innate `Spell4.tbl` ID onto `GCBar 2` (`DAT_140c89d90`, `ActionBarInnate` / `R` button) via `FUN_1405c7960`, and fires Apollo event `StanceChanged` `[code][table]`.

**Where in the flow:** world entry and every in-world [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md) transfer (**strictly after [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md)**), and when confirming/overriding a stance switch ([0x016F](0x016F-SetClassInnateAbilityIndex.md)) `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 2 | bits | `stance_index` | 0-based index into `world + 0x6D90` (`+0x00`; must satisfy `stance_index < FUN_1405e73e0(mgr)` and `*(u32 *)(mgr + 8 + stance_index * 4) != 0`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- **Ordering relative to `0x019B` (`world + 0x6D90` initialization):** `world + 0x6D90` is allocated **only** by `FUN_1403c9f30` inside `0x019B` (`FUN_1403b5ad0`), which initializes `*(u64 *)(mgr + 0x30) = 4` (unselected sentinel, **not** `0`). Sending `0x019F {0}` *after* `0x019B` satisfies `stance_index (0) != *(mgr + 0x30) (4)`, sets `*(mgr + 0x30) = 0`, and calls `FUN_1405c7960(DAT_140c89d90, active_spell4_id)` (writing `Spell4.ID` to `+0x114` and `Spell4Base.ID` to `+0x118`) `[code][table]`. Sending `0x019F` *before* `0x019B` either no-ops (`world + 0x6D90 == NULL`) or is wiped when `0x019B` rebuilds `world + 0x6D90` `[code]`.
- **Mandatory `world + 0xA90` (`location == 4`) companion rule for the `R` button icon (`FUN_1405c8ec0`):** `0x019F` alone is **not sufficient** to display or cast the `R` button! Every frame, `GCBar 2` (`DAT_140c89d90`, vtable `0x140b77af0`, `vt[+0x30]` = `FUN_14077e040`) runs `FUN_1405c8ec0`, which looks up `*(u32 *)(DAT_140c89d90 + 0x118)` (`Spell4Base.ID`) in `world + 0xA90` via `FUN_1403c1780`; if missing, **`FUN_1405cacc0` wipes the `R` button's icon sprite to `L""` every frame** (and `FUN_1405c9900` refuses to cast `R`). The server **must** include the class's unlocked active innate `Spell4Base.tbl` ID(s) (`Warrior: 30828, 30978`; `Engineer: 31779, 31794`; `ESPer: 38012`; `Medic: 46615`; `Stalker: 30075, 30076, 23164`; `Spellslinger: 31213`) as `ItemLocation.location == 4` records in [0x025E](0x025E-CharacterInitialize.md) `items[]` at login **and** via [0x0111 ItemAdd](0x0111-ItemAdd.md) (`location = 4, reason = 49`) after every in-world `0x00AD` transfer (which wipes `world + 0xA90` in `FUN_1403b7f50`); see [ui-lifecycle.md](../rules/ui-lifecycle.md#6-part-b-diagnosis-why-the-innate-r-button-is-empty-at-login--after-0x00ad-codetable) `[code][table]`.

## Evidence

- Registry entry: opcode 415 (`struct_size = 1`, `read = FUN_14008e170`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14008e170`, `FUN_1403ec6a0` at `0x1403ef726`, `FUN_1403b9530`, `FUN_1405e73e0`, `FUN_1403c9f30`, `FUN_1405e7330`, `FUN_14077e040`, `FUN_1405c8ec0`, `FUN_1405cacc0`) matched the 2-bit `stance_index` wire layout and added the `0x019B` (`+0x30 = 4`) ordering rule and `world + 0xA90` (`location == 4` innate `Spell4Base`) icon-retention rule. Set `status: derived` per standing rule because `Behaviour` was expanded in place.
