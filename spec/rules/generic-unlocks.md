---
title: Generic Unlocks
status: derived
date: 2026-12-15
client_functions:
  - FUN_140451e20
  - FUN_140452300
  - FUN_140452670
  - FUN_140452850
  - FUN_140451eb0
  - FUN_140452d90
  - FUN_140452e40
  - FUN_140453040
  - FUN_1404532a0
  - FUN_1404528b0
  - FUN_1403ac780
  - FUN_1404445d0
  - FUN_140452a30
  - FUN_140708fd0
  - FUN_140708960
opcodes:
  - 0x0400
  - 0x0981
  - 0x0982
  - 0x0983
  - 0x0984
  - 0x0985
tables:
  - GenericUnlockEntry.tbl
  - GenericUnlockSet.tbl
  - Item2.tbl
---

# Generic Unlocks

The generic unlock manager (`DAT_140c65910`) records which `GenericUnlockEntry` rows the character and the account
hold. Lua reads it through `GameLib.GetUnlocksForType`, and items that grant a set of unlocks ask the server to
apply them through `GameLib.ConfirmPartialUnlock`. Openstar implements it in `crates/lua/src/generic_unlock.rs`.

## 1. The manager

`FUN_140451e20` -> `FUN_140452300` fills the manager from `GenericUnlockEntry.tbl` (`ID`,
`localizedTextIdDescription` `+0x04`, `spriteIcon` `+0x08`, `spritePreview` `+0x10`, `genericUnlockTypeEnum`
`+0x18`, `unlockObject` `+0x1c`) in table order: an outer map keyed by the type (signed), an inner map keyed by the
object (unsigned), each value `{ ID (+0x00), 0 (+0x04), 0 (+0x08) }`. A second row with the same type and object is
reported by an assert log (`FUN_1401971e0`) and dropped; the first stays `[code]`.

## 2. The messages

`FUN_140014f10` dispatches 0x0981..0x0985 to `FUN_140452670`, both before the world (realm and character select)
and in it. Each id is looked up through its `GenericUnlockEntry` row's type and object (`FUN_140453190`, which
creates a `{0, 0, 0}` value for a pair that has none, `FUN_1404532a0`); an id with no row is skipped `[code]`.

| Opcode | Name | Effect |
|---|---|---|
| 0x0981 | CharacterGenericUnlockList (`FUN_140452d90`) | sets `+0x08` for each id |
| 0x0982 | CharacterGenericUnlockAdded | sets `+0x08` for the id |
| 0x0983 | AccountGenericUnlockAdded (`FUN_140453040`) | sets `+0x04` for each id |
| 0x0984 | AccountGenericUnlockSnapshot (`FUN_140452e40`) | clears `+0x04` everywhere, then sets it for each id |
| 0x0985 | GenericUnlockResult | `FUN_140452a30(result, no item)` (section 5) |

## 3. GetUnlocksForType

`GameLib.GetUnlocksForType(eType)` (`FUN_140708fd0`) checks a number argument. With no inner map for the type
(`FUN_140452850`) it returns nil; otherwise a sequence, in `unlockObject` order, of `FUN_140451eb0`'s tables. With
the entry's `GenericUnlockEntry` row missing the table is empty; otherwise:

| Key | Value |
|---|---|
| `eGenericUnlockType` | `genericUnlockTypeEnum` |
| `bUnlocked` | `+0x04` or `+0x08` |
| `bAccountUnlocked` | `+0x08` |
| `bCharacterUnlocked` | `+0x04` |
| `strIconSprite` | `spriteIcon` |
| `strPreviewSprite` | `spritePreview` |
| `strUnlockName` | the text of `localizedTextIdDescription` (`0x14045229d`) |

**Finding:** the labels are crossed against the message names of section 2: the flag the `Character*` messages set
(`+0x08`) is the one the native calls `bAccountUnlocked`, and the `Account*` messages' flag (`+0x04`) is
`bCharacterUnlocked` (`FUN_140451eb0` at `0x140452029` / `0x1404520f9`) `[code]`. Either the message specs' names
or the client's labels are the wrong way round; no stock addon reads these keys, so there is no UI evidence yet.

## 4. ConfirmPartialUnlock

`GameLib.ConfirmPartialUnlock(itemData)` (`FUN_140708960`) takes a `Game.ItemData` instance (`FUN_140417660`), reads
its location (vtable `+0x20`) and calls `FUN_1404528b0(mgr, location, 1)`:

1. The item at the location (`FUN_1403ac780`, over the world's containers 0, 1, 2, 10, 5, 8, 9), its record's
   `+0x1d8` (`Item2.tbl` `genericUnlockSetId` at row `+0x78`, copied by `FUN_1404445d0`), and that
   `GenericUnlockSet.tbl` row (`ID`, `genericUnlockScopeEnum` `+0x04`, `genericUnlockEntryId00..05`
   `+0x08..+0x1c`). Missing any: result 2.
2. Over the nonzero entry ids whose row and manager value exist: `total` + 1; `held` + 1 when `+0x04` or `+0x08`
   is set; `matched` + 1 when the scope is 0 and `+0x08` is set, or the scope is 1 and `+0x04` is set.
3. `total == 0`: 2. `held == total` and (`matched == held` or scope 1): 0. `held != 0` with the third argument 0:
   3 (not reached from Lua, which passes 1). Otherwise it sends C2S 0x0400 ConfirmPartialUnlockRequest with the
   item's location: 4.

## 5. The result

`FUN_140452a30(result, item)`, in the world only: 0 fires `GenericFloater(unitPlayer, "This unlock has already
been acquired.")` (`0xBA77B`), 1 `"Unlock Granted!"` (`0xBA787`), 2 `"This unlock is invalid."` (`0xBA77C`), 3 the
event `ConfirmPartialUnlock(itemData)`, anything else nothing `[code]`.

## 6. Openstar

- `GenericUnlocks` holds the tables and the manager; the client loads them in `crates/client/src/units.rs`
  (`generic_unlock_tables`). `Units::apply_generic_unlock` takes the messages before the world (through
  `apply_pregame`) and in it.
- **PROVISIONAL:** the set is read from the item's own `Item2` row; `FUN_1404445d0` reads a template item's
  (`flags & 0x4000`) from another row, which is not modelled. A Lua value that is not an item instance does
  nothing.
