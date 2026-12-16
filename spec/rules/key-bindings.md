---
title: Key Bindings and GetKeyBinding
status: derived
date: 2026-12-14
client_functions:
  - FUN_1404d6e30
  - FUN_1407a7780
  - FUN_1407a84c0
  - FUN_1407aaed0
  - FUN_1407a9760
  - FUN_1407aa2b0
  - FUN_1406f4cd0
  - FUN_14018e2c0
  - FUN_1407a8420
  - FUN_1406f4bd0
  - FUN_1406f46d0
  - FUN_1406f5050
  - FUN_1406f53a0
  - FUN_1406f60c0
  - FUN_1406f5fe0
  - FUN_1406f6060
  - FUN_1404db630
  - FUN_1404d7330
  - FUN_1404d7090
  - FUN_1404d7130
  - FUN_1406f5d00
  - FUN_1406f5d90
  - FUN_1406f4b60
tables:
  - InputAction.tbl
  - InputActionCategory.tbl
files:
  - UI/InputMap_Base.xml
---

# Key Bindings and GetKeyBinding

## 1. The input manager

`FUN_1404d6e30` builds the world's input manager at `world + 0x7588` (`FUN_1407a7780`, 0x6AC10 bytes, vtable
`0x140b78580`) `[code]`. It then:

1. loads `UI\InputMap_Base.xml` through `vtable + 0x1b0`; a file of that name under the user's
   `<profile>\NCSOFT\WildStar` folder is used instead of the archive's when present (`FUN_1401b58d0`) `[code]`;
2. loads the current keyset (`FUN_1404db630(world, *(world + 0x7590))`) `[code]`. The keyset file table at
   `0x140b0a648` is indexed `0..5`: `InputMap_Default1.xml`, `InputMap_Default2.xml`, `InputMap_Default3.xml`,
   `InputMap_Acc_%s.xml`, `InputMap_Char_%s.xml`, `InputMap_Base.xml` `[code]`. Keysets 3 (account) and 4
   (character) are the ones [0x056F](../protocol/0x056F-KeyBindingSetData.md) synchronises. `FUN_1404db630` itself
   reads only entry 5 of that table (`[0x140b0a670]`, `UI\InputMap_Base.xml`), for every keyset (§5) `[code]`.

`InputMap_Base.xml` holds one `<Input Name="...">` per `InputAction.tbl` `enumName`, each with
`<Key Order Device Code EventType MetaKeys .../>` children `[data]`. `Device` is `Keyboard` (1) or `Mouse` (2);
`Code` is a keyboard scan code (`0x100` set for extended keys, e.g. 285 = right Ctrl) or a mouse button `0..6`;
`MetaKeys` is empty, `CTRL` or `ALT` in the shipped file `[data]`. `InputMap_Default1/2/3.xml` are identical and
use older display names (`Character Window`, `Bag Window`) `[data]`.

An action keeps its binding slots from `+0x9c`, 0x1C bytes each: device `+0x00`, modifiers `+0x04`, code `+0x08`
(`FUN_1407aaed0`, `FUN_1407a9760`; the 0x056F `KeyBindingEntry` maps slots 0..2 to `+0x9c`, `+0xb8`, `+0xd4`)
`[code]`. **PROVISIONAL:** the XML `Order` attribute is the slot index (not traced through the `+0x1b0` loader;
`MouseInteract` uses orders 3 and 4).

## 2. Naming a key (`FUN_1407a9760`)

`vtable + 0xf0` (`FUN_1407aaed0`) takes an action id and slot, copies the slot and calls `vtable + 0xf8`
(`FUN_1407a9760(mgr, key, out, max, short)`) `[code]`:

| Device | Name |
|---|---|
| 1 keyboard | The 43-entry table at `0x140b52e30` (0x20 bytes: code, long text id, short text id, pad, long fallback, short fallback): Esc, Tab, CpLk, Shf, Ctrl, Alt, LWin, RWin, BkSp, Ent, App, Home, Ins, Del, End, PgUp, PgDn, arrows, ScLk, Pau, NLk, the numpad keys and Spc. Any other code: `GetKeyNameTextW((code \| 0x200) << 16)`; if that fails, "Unknown" (text `0x96a6c`). |
| 2 mouse | Buttons 0..6: short texts `0x95956` LMB, `0x9596d` RMB, `0x9596e` MMB, `0x95970` MB4, `0x96a6a` MB5, `0x95971` MWUp, `0x95975` MWDn; long texts "Left Mouse Button" etc. Code > 6: "Unknown". |
| other | "Unbound" (text `0x7657a`), returned without modifiers. |

Then `vtable + 0x100` (`FUN_1407aa2b0`) builds the modifier prefix, which is prepended `[code]`. Short form: bit 2
(Ctrl) text `0xb3d95` "C", bit 4 (Alt) `0xb3d97` "A", bit 1 (Shift) `0xb3d96` "S", in that order, each followed by
`-`. The long form (`short == 0`) uses text `0x6f362` (Ctrl), `0x6f363` (Alt) and `0x6f360` (Shift), each copied
into a 10-character buffer (so cut to 9 characters), upper-cased with `_wcsupr` and followed by `-` `[code]`. The
long names of the keys are the table's long text ids (e.g. Esc `626575`); the mouse buttons' are `0x95957`,
`0x9596c`, `0x9596f`, `0x95a2c`, `0x96a6b`, `0x95974`, `0x9597b` `[code]`.

## 3. `GameLib.GetKeyBinding(strAction)` (`FUN_1406f4cd0`)

Looks the action up by name (`vtable + 0x158`, `FUN_1407a84c0`: compares the action's name at `+0x44` with
`FUN_14018e2c0`, which folds case) and names slot 0 in the short form (`vtable + 0xf0(mgr, *action, 0, buf, 64,
1)`) `[code]`. With no manager or no such action it returns text 63, "Error !" `[code][data]`.

## 4. The other key-binding natives

- `GetInputKeyNameText(tInputKey)` (`FUN_1406f4bd0`) reads the table with `FUN_1406f46d0`: `eDevice`, and only for
  a device other than 0 `nCode` and `eModifier` (`lua_tointeger`, so a missing field is 0). It names that key in
  the long form (`vtable + 0xf8(mgr, key, buf, 64)` with `short = 0`); with no manager the result is `""` `[code]`.
- `GetKeyBindingByEnum(idAction)` (`FUN_1406f5050`) looks the action up by id (`vtable + 0x150`, `FUN_1407a8420`:
  the action record's `+0x00`) and names slot 0 short like `GetKeyBinding`; text 63 without it `[code]`.
- `GetInputActionNameByEnum(idAction)` (`FUN_1406f53a0`) returns the found action's wide string at `+0x04` (the
  localized name `GetKeyBindings` gives as `strActionLocalized`), text 63 without it `[code]`.
- `CanEditKeySet(nKeySet)` (`FUN_1406f60c0`) is `nKeySet > 2`: the three default keysets cannot be edited `[code]`.

The 64-character buffers keep at most 63 characters of a key name.

## 5. Keysets and the other input natives

**Loading a keyset** (`FUN_1404db630(world, set, _, list)`): the manager reloads `UI\InputMap_Base.xml` into binding
list `list` (`vtable + 0x1b0(mgr, path, 0, list)`; `r9` is passed through) `[code]`. Then:

- set 4 (Character): `FUN_1404d7330(world, *(DAT_140c635f0 + 0x16a0), 1, list)`, the character's id as the owner;
- set 3 (Account): `FUN_1404d7330(world, 0, 1, list)`;
- any other set: returns 1. The stock keysets 0..2 are the base map itself `[code]`.

`FUN_1404d7330(world, owner, send, list)` looks the owner up in the hash map at `world + 0x7920`. Found: each cached
entry is applied over the action whose id it names (`vtable + 0x150(mgr, id, list)`, slots re-checked through
`vtable + 0x98`, then `vtable + 0x50`), and the result is 1. Not found: with `send` it sends
[0x0570](../protocol/0x0570-KeyBindingSetRequest.md) with the owner and returns 0, else returns 1 `[code]`. There is
no pending-request guard: every miss sends again.

**0x056F** (`FUN_1404d7090`): `FUN_1404d7130` replaces the cached entries of the message's owner (creating the map
entry; 0x34-byte entries) `[code]`. If the current keyset is 3 and the owner 0, or 4 and the owner the character's id,
the base map is reloaded into list 0, the entries applied without sending (`FUN_1404d7330(world, owner, 0, 0)`), and
`KeyBindingUpdated` fires with no arguments `[code]`.

**The current keyset** (`world + 0x7590`): 0x025E CharacterInitialize stores its `+0xd0` there if it is 3 or 4, 3
otherwise, and loads it into list 0 (`FUN_1404db630(world, set, _, 0)`, `0x1403b6365..0x1403b638e`) `[code]`.

- `GetCurrInputKeySet()` (`0x1406f5fb0`, no Ghidra function): `world + 0x7590` as a number `[code]`.
- `SetCurrInputKeySet(n)` (`FUN_1406f5fe0`): `luaL_checkinteger`, stored at `world + 0x7590` unchecked, loaded into
  list 0, then [0x0571](../protocol/0x0571-SetCurrentInputKeySet.md) is sent with the stored value whatever the load
  gave; returns the load's result as a boolean (false while the server's copy is still to come: the Keybind addon
  waits for `KeyBindingUpdated`) `[code][lua]`.
- `GetInputKeySet(n)` (`FUN_1406f6060`): loads keyset `n` into list 2 (`FUN_1404db630(world, n, _, 2)`, so a miss
  sends 0x0570 too); on 0 it pushes nil but returns 0 values; otherwise `FUN_1406f5730(L, 2)`, the list
  `GetKeyBindings` builds from list 0 `[code]`. It does not change the current keyset.
- `IsKeyBindable(nCode, eModifier)` (`FUN_1406f5d00`): false for codes below 0x39 in the mask `0x160040030000000`
  (28 Enter, 29 left Ctrl, 42 left Shift, 53 `/`, 54 right Shift, 56 left Alt; compared unsigned), 0x11d (285, right
  Ctrl), 0x138 (312, right Alt), and code 0x3e (62, F4) with modifier 4 (Alt); true otherwise `[code]`.
- `GetInputActionCategories()` (`FUN_1406f5d90`): for each `InputActionCategory.tbl` row in table order (record
  `+0x00` `ID`, `+0x04` `localizedTextId`) whose `ID` is neither 1 nor 9 (`(id - 1) & ~8 != 0`), a table
  `{nCategoryId = ID, strName = text}` at consecutive indices from 1 `[code]`. In the shipped data that leaves 2 UI,
  3 Movement, 4 Action, 5 Targeting, 6 Camera, 8 Misc and 11 Chat; 1 has no name and 9 is Debug `[data]`.
- `PauseGameActionInput(b)` (`FUN_1406f4b60`): the first argument's truth (missing, nil and false are false) through
  the manager's `vtable + 0x90` (`0x1407a7760`), which stores it at manager `+0x5c`; nothing without the manager;
  returns no values `[code]`. The Keybind addon holds it while its window is open.

## Open questions

- Which keyset `world + 0x7590` holds before 0x025E CharacterInitialize sets it, and whether keysets 0..2 match
  actions by name or by position.
- Which input the manager's `+0x5c` (`PauseGameActionInput`) holds back: its readers are not traced.
- The `KeyBindingEntry` records of 0x056F: the generated codec (`InputKeySet`) does not decode them yet.
