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
  - FUN_1407ac6f0
  - FUN_1407ab6b0
  - FUN_1407aba80
  - FUN_1407ab780
  - FUN_1407abb30
  - FUN_1407abd10
  - FUN_1407ac2c0
  - FUN_1407ac430
  - FUN_1407ac240
  - FUN_1407ad130
  - FUN_1407a8190
  - FUN_1407a9150
  - FUN_1404d79f0
  - FUN_1404d7a10
  - FUN_14094b0e0
  - FUN_14094b190
  - FUN_1404d6d00
  - FUN_1404d6d90
  - FUN_1404d7600
  - FUN_1407aaf60
  - FUN_1407ab070
  - FUN_1407ab3a0
  - FUN_1407ab450
  - FUN_1407abe40
  - FUN_14055b0e0
  - FUN_14055a5f0
  - FUN_1404d8db0
  - FUN_1404d9740
  - FUN_1404d9690
  - FUN_1404d9fd0
  - FUN_1404d8a00
  - FUN_14055b8b0
  - FUN_1404daeb0
  - FUN_1404daf50
  - FUN_1403a1b40
  - FUN_1403a2060
  - FUN_140559920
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
`[code]`. The XML `Order` attribute is the slot index (`FUN_1407ad130`, the `+0x1b0` loader; `MouseInteract` uses orders 3
and 4).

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

**The columns of a written action** (`FUN_1404d7330`, `FUN_1405212e0`) `[code]`. A slot of the manager's record is
`{device, modifiers, code, event type, context value, context mask, _}` (0x1C bytes from `+0x9c`; the loader
`FUN_1407a9150` stores the mask as given and the value as `value & mask`, and removes the old entry from its key's
list). Both the routine that lays a keyset's entries over the base map and the `SaveKeyBinding` button's click copy
the action's record, put the three keys in, and set bit 0x1000 (`AutomaticMouseMode`, §6.2) by slot before handing
the record back through `vtable + 0x50`:

| Slot | Options column `[lua]` | Mask | Value | Answers |
|---|---|---|---|---|
| 0 | Default | `& ~0x1000` | `& ~0x1000` | either way |
| 1 | Mouse Pointer | `\| 0x1000` | `& ~0x1000` | with the mouse free |
| 2 | Mouse Look | `\| 0x1000` | `\| 0x1000` | in automatic mouse mode |

The other context bits stay the record's. The keyset's routine takes each slot's event type anew from
`vtable + 0x98(mgr, record, device)` (not read); the click keeps the record's. The click writes every record the
button holds, changed or not. An action no entry and no save has written keeps the conditions of the base map. So a
key may sit in one action's Mouse Pointer column and another's Mouse Look column, and each is found in its mode.
Openstar: `SlotInfo::in_column` (`crates/lua/src/keybinding.rs`); the event type is left the base map's slot's
(**PROVISIONAL**).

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
  What Lua gets is not a boolean: for a key that can be bound the last argument, the modifier (0 counts as true in Lua),
  and nothing for one that cannot (checked against the real client on 2026-12-29).
- `GetInputActionCategories()` (`FUN_1406f5d90`): for each `InputActionCategory.tbl` row in table order (record
  `+0x00` `ID`, `+0x04` `localizedTextId`) whose `ID` is neither 1 nor 9 (`(id - 1) & ~8 != 0`), a table
  `{nCategoryId = ID, strName = text}` at consecutive indices from 1 `[code]`. In the shipped data that leaves 2 UI,
  3 Movement, 4 Action, 5 Targeting, 6 Camera, 8 Misc and 11 Chat; 1 has no name and 9 is Debug `[data]`.
- `PauseGameActionInput(b)` (`FUN_1406f4b60`): the first argument's truth (missing, nil and false are false) through
  the manager's `vtable + 0x90` (`0x1407a7760`), which stores it at manager `+0x5c`; nothing without the manager;
  returns no values `[code]`. The Keybind addon holds it while its window is open.

**Saving: the `SaveKeyBinding` confirm button.** The Keybind addon hands its edited `GetKeyBindings` list to its
`ActionConfirmButton`s with `SetActionData(GameLib.CodeEnumConfirmButtonType.SaveKeyBinding, arKeyBindings)` `[lua]`.

- `SetActionData` (`FUN_140526610`): frees the button's previous action object (`+0x5c0`), stores the type at
  `+0x5b8`, builds the type's object (type 35: 0x20 bytes, vtable `0x140b6ac40`) and calls its `vtable + 0x18` with the
  Lua state `[code]`.
- Type 35's reader (`FUN_140521a70`): for `i` in 1..`vtable + 0x140(mgr)` it reads `arKeyBindings[i]` with
  `FUN_1406f4860` into a 0x17c-byte record: `idAction` at `+0x00`, `+0x90` = 1, and `arInputs[1..3]` (each read by
  `FUN_1406f46d0`, as `GetInputKeyNameText`'s argument) into the slots at `+0x9c`, `+0xb8`, `+0xd4` `[code]`. Only
  three slots are read.
- The click (`vtable + 0x08`, `FUN_1405212e0`): nothing while the player is in combat (`+0x2ac`).
  For each record, the manager's entry by id (`vtable + 0x150(mgr, id, 0)`); unless the record's `+0x84` is 1 or
  the id is 33 (`SprintModifier`), any of the three slots whose code `IsKeyBindable` refuses (same mask, 0x11d, 0x138, Alt-F4) gets
  device 0 `[code]`. The slots are compared with the entry's (device, code, modifiers), the record applied
  (`vtable + 0x50`), and on a difference Apollo `KeyBindingKeyChanged` fires with the entry's `+0x44`, the action's
  `enumName` (XPBar compares it with `"Store"`) `[code][lua]`. If anything changed, `FUN_1404db030(world, 0)` for
  keyset 4 or `FUN_1404db030(world, 1)` for keyset 3 (no send for the others). Last, the window event
  `KeyBindingSaved` fires on the button (`FUN_1400d4040`) whether or not anything changed `[code]`; the addon closes
  its window from that handler `[lua]`.
- `FUN_1404db030(world, account)`: the owner is 0 when `account` is set, else the character's id. It collects every
  action whose slots 0..2 differ from the defaults (`vtable + 0x148(mgr, i, 0)` against the base map), adds the
  owner's cached entries (`world + 0x7920`) that are not among them, re-read from the manager
  (`vtable + 0x150(mgr, id, 1)`), sends [0x056F](../protocol/0x056F-KeyBindingSetData.md) with them through
  `FUN_1403f4900` selector 3 and replaces the owner's cache with them `[code]`. So a binding put back to its default
  is still sent once, at the default, and the server's copy follows.

## 6. Input dispatch: a key to an action

### 6.1 Window messages (`vtable + 0x1a8`, `FUN_1407ac6f0(mgr, msg, wParam, lParam)`)

- `WM_KEYDOWN` (0x100) / `WM_SYSKEYDOWN` (0x104): dropped when lParam bit 30 (auto-repeat) is set. The code is
  `(lParam >> 16) & 0x1ff`, the scan code with the extended bit as `0x100`; 0x11c (numpad Enter) is folded to 0x1c.
  The key is pressed (`FUN_1407ab6b0`). A `wParam` of `VK_SHIFT` / `VK_CONTROL` / `VK_MENU` sets bit 1 / 2 / 4 of
  `mgr + 0x60` (the held modifiers), which is then masked with `mgr + 0x64` and refreshed from `GetAsyncKeyState`
  (`FUN_1407a8190`) `[code]`.
- `WM_KEYUP` (0x101) / `WM_SYSKEYUP` (0x105): the same code; the modifier's bit is cleared; the key is released
  (`FUN_1407aba80`). Auto-repeat is not checked on release `[code]`.
- Mouse (device 2): left down / double-click (0x201 / 0x203) press button 0, 0x202 releases it; right (0x204 / 0x206,
  0x205) button 1; middle (0x207 / 0x209, 0x208) button 2; X buttons (0x20b / 0x20d, 0x20c) buttons 3 (XBUTTON1) and
  4 (XBUTTON2). The wheel (0x20a) presses button 5 (up) or 6 (down) once per 120 units of delta, at least once
  `[code]`. The buttons have their own press, release and lookup (§6.9).
- `WM_ACTIVATEAPP` (0x1c) going inactive clears the held modifiers and every action's down flag (`vtable + 0x78`
  with an empty list), without any release events `[code]`.
- `WM_MOUSEMOVE` keeps the cursor; `WM_INPUT` adds raw mouse motion to the look deltas (`mgr + 0x6a7e0..`) while
  mouse look is on (`vtable + 0xb8`) `[code]`.

The return value says whether a dispatched action used the message.

### 6.2 Bindings

The loader (`vtable + 0x50`, `FUN_1407a9150`) puts each binding slot into a per-key list: keyboard
`mgr + 0xa0 + ((code * 8 + modifiers) * 2 + group) * 8`, mouse at the `0x2000`-entry offset. New entries go to
the head of the list. Each entry holds the action, its event type and a context mask/value pair. `group` is
the action record's `+0x98`, 1 for actions 200..203 and 0 for all others, so those four actions have a list
of their own and can share keys with the rest `[code]`.

`EventType` in the map is the index into the wide-string table at `0x140b52e00`: 0 `Raw`, 1 `Click`, 2 `Hold`,
3 `DoubleClick`, 4 `DoubleHold`, 5 `Rapid` `[code]`. The shipped map uses Raw, Click and DoubleClick `[data]`.
The loader (`FUN_1407ad130`, at `0x1407ad8b0`) compares the attribute with the six names and keeps the index of the one that
matches `[code]`.

The context conditions are parsed by `FUN_1404d6d00` (written back by `FUN_1404d6d90`) from the 13 names of the
table at `0x140b0a750`. The name at index `i` is bit `1 << i`. An attribute that is present sets the bit in the
entry's mask; a value starting with `T` also sets it in the value `[code]`:

| Bit | Name | Bit | Name |
|---|---|---|---|
| 0x1 | `NoSoftTarget` | 0x80 | `Sitting` |
| 0x2 | `SoftTargetHostile` | 0x100 | `LyingDown` |
| 0x4 | `SoftTargetFriendly` | 0x200 | `Sprinting` |
| 0x8 | `SoftTargetNeutral` | 0x400 | `MouseOverInteractive` |
| 0x10 | `Running` | 0x800 | `MouseOverHostile` |
| 0x20 | `Jumping` | 0x1000 | `AutomaticMouseMode` |
| 0x40 | `Swimming` | | |

The shipped map uses only the last three `[data]`. The world computes the context each frame (§6.10.2).

If `SprintModifier` (action 33) is bound to a modifier key, that modifier is taken out of `mgr + 0x64`, the
modifiers the lookup sees: Shift for 0x2a / 0x36, Ctrl for 0x1d / 0x11d, Alt for 0x38 / 0x138. `mgr + 0x64`
starts at 7 `[code]`. In the base map Shift is the sprint key, so Shift does not change which binding a key
finds.

### 6.3 Lookup (`FUN_1407abd10(mgr, modifiers, code, type, context, group)`)

With the console variable `input.cascadeModifiers` set (`FUN_14094b190`, a boolean, true by default), the
lookup tries the held modifier combinations in the order of the table at `0x140b53390`:

| held | tried |
|---|---|
| 0 | 0 |
| Shift (1) | 1, 0 |
| Ctrl (2) | 2, 0 |
| Shift+Ctrl (3) | 3, 2, 1, 0 |
| Alt (4) | 4, 0 |
| Shift+Alt (5) | 5, 4, 1, 0 |
| Ctrl+Alt (6) | 6, 4, 2, 0 |
| all (7) | 7, 6, 5, 3, 4, 2, 1, 0 |

With the variable unset, only the held combination is tried `[code]`.

For each combination it walks that key's list (the mouse's lookup differs, §6.9.1). The first entry that matches
decides the lookup. An entry
matches when `(entry.mask & context) == entry.value` and, while `PauseGameActionInput` holds `mgr + 0x5c`,
its action is 7 (Escape). If that entry's event type is the one asked for, its action is returned. If not,
nothing is returned `[code]`.

### 6.4 Press (`FUN_1407ab6b0` → `FUN_1407ab780` per group 0, 1)

The key's record (`mgr + 0x10420 + (modifiers + code * 8) * 0x58`) remembers the held modifiers at the press
(`mgr + 0x69760 + code * 4`) and the context (`+0x69f7c`). It shifts its last three press times
(`+0x1c` ← now, `+0x20`, `+0x24`). `T` is `input.doubleClickTime` (`FUN_14094b0e0`, an integer, 250 ms in
every slot) `[code]`. For each group:

1. `Raw`: an action bound Raw is dispatched down.
2. The typed binding:
   - If `now − previous press > T`, the press is single: try `Click`, then `Hold`.
   - Otherwise it is a double. If `previous − the one before ≤ T` as well, try `Rapid` first. Then try
     `DoubleClick` and `DoubleHold`, then fall back to `Click` and `Hold`.
   - The type found is kept on the record (`+0xc`; a `Rapid` record is also linked at `mgr + 0x6a7a0`), and its
     action is dispatched down `[code]`.

A `Raw` action's listeners are told a type too: `info + 0xc` is 4 (`DoubleHold`) when the press is a double and 2 (`Hold`)
otherwise, whatever typed binding the key has (`0x1407ab880`, `0x1407ab935`; the mouse alike, `FUN_1407ab070`). So a move
key, which the shipped map binds `Raw`, tells of its double tap (§6.6) `[code][data]`.

Dispatching down (`FUN_1407ac2c0`) skips an action whose record `+0x90` is 0. The action is only marked down
(`+0x17c = 1`, time at `+0x180`) and handed to the listeners (`vtable + 0x88`) if it is enabled
(`vtable + 0x160`: `mgr + 0x6a888 + id * 4`) `[code]`.

### 6.5 Release (`FUN_1407aba80` → `FUN_1407abb30` per group)

The release looks the bindings up with the modifiers and context remembered at the press, not the ones held
now, so letting go of Shift before the key still ends the action. Then:

- The Raw binding is released with an up event.
- The typed binding is looked up by the type kept at the press, unless that type was `Rapid`, which has no
  release. It is released with an up event unless it is `Click` or `DoubleClick` (`((type − 1) & ~2) != 0`).
  Those two only clear the down flag `[code]`.

A release (`FUN_1407ac430`) does nothing to an action that is not down. Otherwise it clears `+0x17c`, adds the
time held to `+0x184`, and with an up event calls the listeners if the action is enabled `[code]`.

### 6.6 Listeners (`vtable + 0x88`, `FUN_1407ac240`)

The manager calls the two callbacks set by `vtable + 0x58` and `+0x60` with `(action, info, down)`, where
`info` is `{1, modifiers, code, type, context, −1, 1}` `[code]`. The world installs `FUN_1404d79f0` (→
`FUN_1404d7a10(world, action, info, down)`) through `vtable + 0x58` in `FUN_1404d6e30` `[code]`. If
`FUN_1405ccde0(world + 0x7198)` reports a modal state, every action but 7 is dropped. Otherwise it switches on
the action id `[code]`:

- **Apollo events, with no arguments, on every dispatch.** The switch does not test `down`, but these actions
  are bound `Click`, so they are dispatched only on the press.

  | Action id | Event |
  |---|---|
  | 2 | `InvokeOptionsDialog` |
  | 3 | `ToggleCharacterWindow` |
  | 4 | `ToggleInventory` |
  | 5 | `ToggleQuestLog` |
  | 110 | `ToggleFramerate` |
  | 114 | `ToggleZoneMap` |
  | 115 | `ToggleAbilitiesWindow` |
  | 131 | `ToggleCodex` |
  | 151 | `ToggleGroupFinder` |
  | 178 | `ToggleAchievementWindow` |
  | 179 | `ToggleAuctionList` |
  | 180 | `ToggleChallengesWindow` |
  | 182 | `InvokeFriendsList` |
  | 183 | `InterfaceMenu_ToggleLoreWindow` |
  | 184 | `ToggleMailWindow` |
  | 185 | `PlayerPathShow` |
  | 187 | `ToggleSocialWindow` |
  | 188 | `ToggleTradeskills` |
  | 196 | `ToggleGhostModeMap` |
  | 199 | `ToggleGuild` |
  | 207 | `ToggleAccountInventoryWindow` |
  | 208 | `ToggleCREDDExchangeWindow` (unless `DAT_140c635f0 + 0x1708`) |
  | 209 | `ToggleCollectiblesWindow` |
  | 210 | `ToggleContractsWindow` |
  | 211 | `ToggleHoloWardrobeWindow` |
  | 212 | `ToggleLevelUpUnlockWindow` |
  | 214 | `ToggleWhoWindow` |
  | 215 | `ToggleNonCombatAbilitiesWindow` |
  | 216 | `ToggleMacrosWindow` |
  | 217 | `ToggleReputationInterface` |
  | 219 | `ToggleWelcomeWindow` |
  | 221 | `ToggleLeaderboardsWindow` |
  | 222 | `TogglePrimalMatrix` |

  168 `ChatReply` and 169 `ChatReWhisper` fire only on the release (`info + 0x18 != 0 && !down`).
- **Movement 24..29** (`FUN_1404d97a0` etc.):
  - Down: MoveForward (`FUN_1404d97a0`) and MoveBackward (`FUN_1404d9870`) clear autorun (`DAT_140c89aa0`); the
    strafes and turns do not. The move keys and the strafes (24..27), told a double press (type 4, §6.4), start a dash
    (`FUN_14039eff0` with 1..4) while `player.doubleTapToDash` (`DAT_140c49e90`) is on; the turns do not. It then starts a timer of GameFormula 493's `dataint0` (250 ms) that sets the
    direction's held flag (world `+0x75dc` for MoveForward).
  - Up: clears the flag and stops the timer.

  The motion itself is made by the player's movement update `FUN_1403a25c0` (§6.7).
- 7 Escape (`FUN_1404d8a90`, §6.8); 9 Control (on the release while `world + 0x70a4` is set, flips `+0x70a8`);
  10..23, 176 and 177, the targeting actions (§6.10.4); 32 MouseTurn and 47 MouseLook (on the press, mouse look begins:
  `FUN_1404daf50` / `FUN_1404daeb0`; the release ends it, `FUN_1404d7830`); 34 VacuumLoot; 35 PathAction;
  36 Jump (`FUN_1404d9f20`, sets world `+0x75d8` to `down`, but for crowd control that stops moving,
  [`spell-effects.md`](spell-effects.md) §5.4); 37 Dismount; 38 ToggleSit (`FUN_1404db6d0`);
  39 ToggleWalk (game command 6, `DAT_140c89db0`, activated with 0: `FUN_14077ef10` steps `player.moveSpeed` to
  `(value + 1) % 3` unless the player drives the vehicle at `player + 0xc0`); 40 ToggleAutoRun (flips
  `DAT_140c89aa0` on each dispatch); 45 / 46 camera zoom; 48 CastObjectiveAbility.
- 49..96: the action bars and the limited action set (`FUN_1404da740(world, id − 49, down)`; slot `id − 49`,
  0..47); 57 CastGadgetAbility (`FUN_1404da3e0`); 103..105 SetStance1..3; 109 ToggleInterface (flips
  `DAT_140c89bb4` on each dispatch; while it is set the world's frame `FUN_1403e9aa0` skips the UI layer, render
  pass `0x10`, at `0x1403e9fc2`, and `GameLib.ShowUI` (`0x140701380`) sets it for nil or false and clears it
  otherwise); 154..161 `SetTargetMark1..8` (`FUN_1406020b0(world + 0x6c10, id − 153, target)`, [0x0432](../protocol/0x0432-GroupSetTargetMarker.md));
  162..165 `DashForward`, `DashBackward`, `DashLeft`, `DashRight` (`FUN_14039eff0(world, id − 161, 0)`) and 189
  `DirectionalDash` (`FUN_14039eff0(world, 1, 1)`, or 2 with `player.directionalDashBackward`). They do not look at
  `down`; `InputAction.tbl` has them without `canHaveUpDownState`, and the shipped map binds none `[code][table]`
  ([`forced-movement.md`](forced-movement.md) §3.4).

  The action bar key (`FUN_1404da740`) presses a shortcut, not a window `[code]`:
  - **The shortcut.**
    - With `world + 0x1498` set, it is `FUN_1403c1ea0(world, slot, spec)`: the current spec's (`world + 0x6dec`)
      action set entry, `world + 0xac0 + (spec * 0x30 + slot) * 8`.
    - Slots 0..7 keep it only for a `ClassAbility` (Spell4 type 5), and slots 8..11 only for other spells.
    - With `+0x1498` clear, it is `world + 0x10e8 + slot * 8`, for slots 0..11 only.
  - **The calls.** It calls the shortcut's activate (vtable `+0x40`) with `down != 0`. On the press it then calls
    `FUN_1404da870`, which activates the shortcut with 2:
    - at once with `spell.holdToContinueCasting` (`DAT_140c45e50`) on;
    - else from a timer (`DAT_140c65904`).
  - **What each state sends.** The ability shortcut's activate is `FUN_1405c9900`, and
    `spec/protocol/0x04DB-AbilityButton.md` gives what each state sends.
    - 2 presses: 0x04DB `pressed = 1`.
    - 0 releases: 0x04DB `pressed = 0` if the last state was 2, else 0x009A.
    - 1 and 3 are only remembered (`shortcut + 0x110`).

  **The innate and gadget keys** `[code]`:
  - 123 CastInnateAbility (`FUN_1404da2e0(world, down)`, dispatcher `FUN_1404d7a10` case `0x7b`) runs
    `FUN_1403bdac0(world)`, stops the timer at `world + 0x14f0`, then makes the same two calls as the action bar key
    on the innate built-in (`DAT_140c89d90`, `GCBar` slot 2, vtable `0x140b77af0`); the timer is `world + 0x14f0`.
  - The built-in's activate (vtable `+0x40`, `0x14077e0b0` -> `FUN_1405c9b90`) reaches the ability shortcut's
    `FUN_1405c9900` (vtable `+0x50`) for its type, which works by `shortcut + 0x118`: the `Spell4Base` id the
    refresh `FUN_14077e040` bound from the innate record's current entry. It does nothing while the ability list
    lacks that id.
  - 57 CastGadgetAbility (`FUN_1404da3e0`) does the same on slot 0 (`DAT_140c89d80`), with its timer at
    `world + 0x1538`. That built-in's activate is the item shortcut's (`action-bar-button.md` §5.2), of the gadget worn.
    198 UsePotion does the same on slot 27.
  - `FUN_1403bdac0` ends every object of the list at `world + 0x6358` (vtable `+0x20`), which `FUN_1405ca481` fills as a spell's
    telegraphs are placed, and clears `+0x6360`; when the controlled unit has `+0x1620` set with `+0x1624` 1, it clears that and
    stops the unit's timer at `+0x1628`.

After each handled action the world calls `FUN_1405df340(world + 0x6838)` `[code]`.

### 6.7 The player's movement update (`FUN_1403a25c0`)

Each frame, for the controlled unit (`world + 0x6490`, when it is the player's, `+0x6488`), it turns the held
flags into a move `[code]`:

- **Directions.** Forward is `autorun || FUN_1404daac0(world) || world + 0x70ac` (MoveForward held, or both mouse
  buttons); back is `FUN_1404dab80`, the strafes `FUN_1404dacf0` / `FUN_1404dad90`. Opposite directions whose weights
  (`+0x78fc` / `+0x7900`, `+0x7904` / `+0x7908`) are equal cancel. During a dash (`world + 0x78d8` or `+0x78ec`)
  these are replaced by the dash's direction, and no key is read
  ([`forced-movement.md`](forced-movement.md) §3.4.3).
- **The client's own walk.** While the character walks to a unit out of reach (`world + 0x70b4` not -1), a move key, autorun
  or a turn key ends it; else, with `+0x70b8`, forward counts as held, at the weight `+0x710c`, and the figure faces `+0x70e0`
  ([interaction.md](interaction.md) §3.4). The jump key ends it only while swimming or flying.
- **The gear and speed.** The move, at most unit length, is scaled by `FUN_1405b45e0(unit, mode, gear)`
  (`spec/rules/locomotion.md` §4.1). `local_450` ("backwards") is whether the move points more than 0.5 against
  the facing. Going forward or sideways, the gear is 3 (walk) when `player.moveSpeed` is 0, or when a bool tunable
  without a name (`0x140c44a70`, false; nothing in the client sets it) is on and action 9 is down; else 4 (run). Going backwards it is
  1 for `player.moveSpeed` 0, else 0. With `world + 0x70a8` (action 9's toggle while `+0x70a4`) the gears are 5 and 0.
- **The jump.** With `g = gravity * 0.03125 * prop[130] * (1 - modifiers)`, where gravity is `DAT_140c44ad0` (32,
  `spec/rules/forced-movement.md`) and `prop[130]` is GravityMultiplier at unit `+0x9d4` (the mount's too when it
  is not the player), the height is `h = prop[129] * sqrt(1 / g)` (JumpHeight at `+0x9cc`), the air time
  `T = sqrt(8 h / (32 g))` and the launch speed `4 h / T` (`0x1403a4600..0x1403a4690`). The physics controller
  (`(world + 0x6fc0)->vt + 0x18`) keeps the velocity at `+0x40`, the jump impulse at `+0x60`, "jumping" at `+0xa0`
  (state bit `0x40`) and "double jumped" at `+0xb0` (state bit `0x800`).
  - **Spent.** After the physics step, a set jump flag (`+0x75d8`) whose impulse is spent (length² below epsilon)
    is cleared and `world + 0x70a0` is set to now: `+0x70a0` is the time of the last jump, from the ground or in
    the air.
  - **On the ground** (no `0x40`) the flag is cleared while `now − T * 500 ms < +0x70a0`, or with state bit `0x20`.
    Near the ground (within twice the unit's `+0x570` scale) and not rising, a set flag sets the impulse to
    `(4 h / T) * up / scale`.
  - **In the air** (`0x40`) the flag is cleared when the unit has already double jumped (`0x800`), when
    `now − T * 1350 ms ≥ +0x70a0`, or when the player drives a vehicle (`FUN_14039e0e0`: the unit at `player + 0xc0`
    exists and its `vt + 0x20` is nonzero) that does not allow it (`FUN_14039e210`: `FUN_14047be40(player)`, or bit
    `0x40000` of the vehicle record `FUN_14039e000` `+0x60`).
  - **Double jump.** A flag still set while jumping (`+0xa0`) zeroes the impulse, sets `+0xb0` and raises the
    vertical velocity to `max(vy, max(vy / 4, 0) + [+0x74])`; with the controller's `+0xa4` set, to
    `max(vy, min(vy, vy / 4) + [+0x74])`. `+0x74` is the rise of what the last jump's impulse added to the velocity, which
    `FUN_1407ba940` keeps as it spends the impulse (controller `+0x90`). So on foot a second press within 1.35 air times of the
    jump jumps again, once.
  - In water (mode 1) a jump out of it adds the velocity directly and sets `+0xa0`, clearing `+0xb0`.
- **Facing.** While the unit moves (or turns with the mouse), its facing (`local_428`, from unit `+0x12c0`) is set
  to the camera's base yaw (camera `world + 0x71a0`, `+0x34`), on the ground and in the air. The move is then turned
  by that facing. How the camera's base and look offset come about, and what `camera.reorient` does, is in
  [`camera.md`](camera.md).
- **What is sent.** The batch the function ends with holds the position (command 2), the velocity (8), the move
  (11) and, unless unit `+0x1620` is set, a rotation whose yaw is that facing less the platform's (`local_428 −
  platform + 0x12c0`), then the state and mode (`FUN_14079a780`, `FUN_14079a810`, `FUN_14079a990`); it is applied
  to the unit (`FUN_1405b3b80`) and queued for 0x0637 (`FUN_14057a190`) `[code]`. The body's turn toward the move
  (unit `+0x12c8`, [`locomotion.md`](locomotion.md) §5.2) is not in it: `FUN_1405b5070` derives it from the move
  and the facing on every client that draws the unit, the player's own included, so a strafe or a diagonal changes
  only the move the server gets, never the facing.
- **Speed.** `FUN_1405b45e0` ends by multiplying the gear's speed by `prop[100]` (`MoveSpeedMultiplier`, unit
  `+0x8e4`, [`locomotion.md`](locomotion.md) §4.1), so a snare or haste the server applies with 0x093A changes
  the move at once. **PROVISIONAL**: whether a channelled cast slows the caster through that property or by some
  other rule has not been read.
- **The controller's inputs.** The physics controller is the object `FUN_1407b6140` makes (vtable `0x140b795f0`,
  stepped by `vt + 0x28`, `FUN_1407ba850`); `vt + 0x18` returns its state at `+0x20` (the offsets above are
  relative to it) and `vt + 0x20` its parameters at `+0xe0`. `FUN_1403a25c0` fills the parameters: a target
  velocity (water current, else 0) at `+0xe0`, gravity at `+0xf0`, and the control value at `+0x118`. That is
  the object at `0x140c44860` on land (static 0.25, clamped to 0..2), `0x140c44920` in a vehicle, blending toward
  `0x140c448d0` (3.0) in water. `+0x11c` is that value over unit `+0xb64` (`prop[180]`, SlowFallMultiplier).
- **In the air** (`FUN_1407ba940`, controller `+0xa8` set when no ground is found) the acceleration is
  `(target − v) * k + gravity`, with `k` the control value, blended toward `+0x11c` as the velocity points along
  gravity and clamped to 10 (`DAT_140c54a08`). For each horizontal axis with a move `m` (|m| > 1e-5) it adds
  `2 m clamp(1 − v / m, 0, 1)`. So the velocity is kept through the jump and the move steers it, ramping up. With
  `k` 0.25 a held move levels off at `m / 1.125` (7.1 m/s for a run). Within half a second of leaving the ground
  without a jump (`+0xac < 0.5`, `+0xc0` clear) the horizontal speed × 1.33 pulls down along gravity as well. On the
  ground it does too, and so adds to the grip below: 97 changes of speed in a recorded session, on foot and on a
  hoverboard, fit `38.1 + 1.98 v` m/s² `[measured]`.
- **Leaving the ground** `[code]`: nothing holds a unit down but its fall. Each step first gathers what the shape touches
  where it stands (`FUN_1407b64c0` with no way to go), and it has ground (`+0xa8` clear) when `v + a * 0.05` points into any
  of that (`FUN_1407b7fe0`). The velocity `v` (`+0x60`) is one vector, on the ground and off it: `FUN_1407b89b0` takes only
  what points into the contacts. So over a crest, off a lip or a ramp the unit keeps its rise, and is in the air as soon as
  the ground falls away faster than `0.05 a`, 5 m/s for a board at 57 m/s and 2 for a runner. `[capture]` In the 40 s of the
  opening's first ride the board leaves the ground 52 times without a jump, for 16 to 725 ms, going up at as much as
  27 m/s; on foot it happens for a frame or a few at many small edges.
- **The way of a step** (`FUN_1407bb5f0`) is `(v + a * 0.05) dt`, and `v` then gains `a dt`: a falling unit is lower than its
  velocities say. `[capture]` 118 pairs of `SetPosition` and `SetVelocity` in the air have 1.17 m/s more fall than the mean of
  the two velocities, for the 1.2 of the formula at the capture's frame rate. A jump is 0.05 times its launch speed lower too.
- **The jump's impulse** (`+0x80`) is added to the velocity only where it points away from something touched, and what the
  velocity had stays: a jump off a rise goes higher. Until then the flag stays, so a jump asked for just off an edge comes at
  the next touch, unless state `0x20` comes first `[code]`.
- **On the ground** (`FUN_1407ba940`, decompiled lines `403..545`) the move (`+0x70`) asks for a velocity along the ground
  ("The wanted velocity", below) and the acceleration is `D = (that − v) * DAT_140c54a08` (10). The ground's grip limits it. With `A` the acceleration the function
  had so far (the drag `(target − v) * k` toward the parameters' target velocity, 0 on land, with `k` 0.25, plus
  gravity), `T = P(A) − P(D)` along the ground and `N` the part of `A − P(D)` into it, the result is
  `D + N + T * max(|T| − μ |N|, 0) / |T|`: along the ground the acceleration is the drag's plus what `D` asks
  beyond it, cut to `μ |N|` `[code]`. `μ` is `+0x110` while holding and `+0x114` once sliding (`+0xb4`, set when
  the pull along the ground alone exceeds `+0x110 * |N|`). `FUN_1403a25c0` fills both (`0x1403a5395..0x1403a5403`):
  `+0x110 = tan(50°)` (`0x140c44760`) and `+0x114 = min(+0x110, tan(45°))` (`0x140c447c0`), each times
  `min(c, prop[110])` (`c` 1, or `0x140c44820`'s value when unit `+0x1778` has bit 7) and one over the
  normalised gravity (`[rsp + 0x40]`, 1 at gravity 32) `[code]`. On the level `|N|` is gravity, so the grip is
  `1.19 * 32` = 38 m/s²: a change of under 3.8 m/s closes 63% of its gap in 0.1 s, a larger one is a steady
  38 m/s² for most of its way. Reaching or losing a 12 m/s run takes a third of a second, and swapping strafes
  at that speed slides for over half a second. There is no other ramp and no separate braking.
  **The wanted velocity** `w` of the move `m`, with `A` as above and `P` a vector less what points into the ground
  (`FUN_1407b89b0`; one contact of normal `n`: `v` when `v·n >= 0`, else `v − n (v·n)`) `[code]`:
  - `|m|` under 1e-5: 0. `|P(A)|²` under `DAT_140c54b18` (value not read): `P(m)`.
  - `m` points into a contact (`FUN_1407b7fe0`), uphill: `w0 = FUN_1407b8e80(m, g)`, `ratio = |w0| / |m|`. A step is tried
    (`FUN_1407ba0d0(m, A, sliding, ratio, &out)`) and if it lands `w` is its `out`. Else `w` is `P(m)` when `ratio <=
    cos(atan(+0x110))` (`0x1407bb1f4`, `0x1407bb2c0`: the cosine of the static friction's angle, 0.6428 at gravity 1 and 0.5576
    at a player's 0.8), and `w0` when it is more.
  - `−m` points into one, downhill: with `r = −FUN_1407b8e80(−m, g)`, `w` is `m` itself when `|r|` is at most that cosine times
    `|m|`, else `r |m|² / |r|²`.
  - `FUN_1407b8e80(m, g)`, one contact: `a = normalize(g) × m`, `b = a × n`, both normalised, gives `b (m·b)`: the part of `m`
    along the line where the plane of `g` and `m` meets the ground.

  With `g = −A`, straight up but for the drag, that line is the move's own heading laid along the ground and `ratio` the cosine of
  the climb's angle, which is what the comparison with the friction's angle is for. So uphill a run keeps its heading at `|m| cos` along
  the ground (`|m| cos²` across the map), downhill it keeps `|m|` across the map, and a climb steeper than the friction's angle
  turns aside along the face.
  **The reading and the measurement disagree on two points**, and Openstar follows the measurement (**PROVISIONAL**, both to be read
  again): the decompiler was read as `g = −P(A)`, for which the line is the fall line, and as doing all this in the ellipsoid's
  space (vectors over the radii). `[measured]` 2026-12-27, world 22, gravity 0.8, a run due west: on ground of normal
  (0.667, 0.628, 0.401) the controller's velocity was steady at (−4.36, 3.43, −0.36). Less its part into the ground, in the
  world's space, that is (−3.761, 3.994, 0.000).

  | `m` = 8 m/s due west on that ground | `w0` in the world's space | in the ellipsoid's |
  |---|---|---|
  | `g = −A` | (−3.759, 3.993, 0.000) | (−5.61, 5.95, 0.00) |
  | `g = −P(A)` | (−2.40, 3.41, −1.35) | (−3.93, 5.52, −2.11) |

  A step's `out` could give the same uphill, but not downhill: with `−P(A)` a run started 20° or 40° aslant down a gentle slope
  would turn down the fall line. The hold test speaks for the world's space too: the measured flag came on where the pull was 1.51
  times the push against a friction of 1.49, and in the ellipsoid's space that would be 0.90.
  The step's `out` is told below ("A step's reach and way"). **PROVISIONAL**: Openstar takes the move's part along the step's way, for a
  step as far across as one frame's move. **Two contacts or more**: both functions take the best direction among the contacts' edges and normals `[code]`.
  Openstar has the one-contact rule only, on the face that holds the shape or on the slope of the crease between faces that hold
  it together only.
  **A climb slides sooner than a stand.** `A` in that test holds the drag `(0 - v) * k` as well as gravity and the push of
  the unit's speed, so on a climb the drag counts with the pull down the slope: at a player's gravity of 0.8 and 5.5 m/s
  the ground stops holding at about 54.5°, not 56.1° `[code]`. `[measured]` 2026-12-27, world 22, a run due west from
  (-2700, -688, -4098), the controller read from memory at 25 Hz: its frictions were 1.4897 and 1.25 and its gravity
  -25.6; at 5.2 m/s it held on ground of 54.3° (normal 0.684, 0.583, 0.437) and `+0xb4` came on at (-2710.8, -676.6,
  -4098.2), on 55.2° (0.678, 0.571, 0.464), which the test gives with the drag and not without. It was never off the
  ground (`+0xa8`). **Open:** with `+0xb4` on and the move still held up the face it lost its climb at 21.3 m/s² down the
  fall line, where the pull along the face was 24.3 and the kinetic friction could have held 21 of it back; and from a
  stand on 53° ground nearby it crept along the slope at 1.8 m/s and did not climb, where this rule leaves 2.3 m/s² up
  the face. Neither is explained: the wanted velocity `FUN_1407b8e80` gives on such ground, with one contact the move's
  part along the line where the plane of the move and its second vector meets the ground, was not followed through.
  **Ground to be slid off.** The `c` above is 1 but where the ground under the unit has bit 7 of its flags (unit `+0x1778`,
  the byte of the terrain's zone map at the unit's place, as for a road's bit 0 below): there it is the value at
  `0x140c44820` `[code]`, which is 0.25 `[measured]`. So on ground painted with that bit a player of gravity 0.8 has the
  frictions 0.3724 and 0.3125 for 1.4897 and 1.25, holds on nothing steeper than 20.4 degrees and slides off the rest. The
  maps have the bit on the steep faces of their hillsides: it is what keeps a unit from climbing them, not their slope
  alone. `[measured]` 2026-12-27, world 22, a run due west from (-2700, -688.16, -4097.9), the ground rule
  (`FUN_1407ba940`) recorded at every step: the frictions were 1.4897 and 1.25 for 70 steps over ground of 47 to 54
  degrees, then 0.3724 and 0.3125 for 10 steps from (-2710.6, -676.7, -4098.2) on, where the unit stood on a face of 51.2
  degrees (normal 0.6661, 0.6269, 0.4041) and its sliding flag came on at once, then 1.4897 and 1.25 again as it left; the
  zone map has 0x08 at (-2710.5, -4098.2) and 0x88 from (-2711.0, -4098.2) on up the hill. The unit got no higher than
  -675.65 in three runs. Openstar takes the cap in `Drive::over` (`openstar-rules`, `locomotion::ground_grip`) and gets to
  -676.03 on the same run.
  **A climb's place runs ahead of its velocity.** A move into a contact is tried as a step first (`FUN_1407ba0d0`: up by
  two thirds of the vertical radius, across by the heading, down again; taken when what it gains across, as a share of the
  whole way, is at least the slide's share and the place it comes down holds). Then the step is moved in its own way
  (`FUN_1407bb5f0` with its flag): up, across by `(v + a * 0.05) dt` **as it is**, not laid along the ground, and down by
  as much as it went up. `a` holds the part that presses into the slope, so the lifted shape is carried further across
  before it comes down `[code]`. `[measured]` 2026-12-27 on planar ramps (world 1346, a run of 7.93 m/s straight up,
  controller read at about 22 Hz): the controller's speed was the run's times the cosine of the slope (5.19, 5.05, 4.93,
  4.79 m/s on 48.37, 49.90, 51.34, 52.70 degrees; 4.33 on 53.97, where the grip is nearly used up), its direction about
  41 to 43 degrees whatever the ramp, and the place went 3.94, 3.67, 3.54, 3.45 and 3.00 m/s across, which is 0.42 to 0.55
  more than the velocity's part across. That is 0.033 to 0.044 of `gravity cos sin`, where the reading has 0.05; Openstar
  takes 0.038 (**PROVISIONAL**). With it, and with a walk that turns into a slide keeping the speed it had along the ground
  it came off, a run gets through one 2 m cell of 55.18 degrees in a 51.34 degree ramp and is stopped by one in a 52.70
  degree ramp, by one of 56.31 and by two of 55.18, as the real client is.
  **The contacts are several, and the edges of the faces beside count.** Each step gathers the triangles round the shape
  and makes of each one it reaches a contact (`FUN_1407b74e0`): the triangle, in the shape's unit space, is kept when it
  meets the box of 1.00001 round the middle and faces it (`FUN_1407b6f20`); the middle is placed among the nine planes of
  the triangle's face, edges and corners and the nearest of those gives the contact's direction (`FUN_1407b7c60`,
  `FUN_1407b7d00`). The directions are sorted, those the same within `DAT_140c3c7a8` are joined, and each is multiplied by
  one over the radii (`+0x1c0`) and made of unit length, which makes it the world's normal: the list at `DAT_140c7f870`
  (count `DAT_140c7f878`) `[code]`. `[measured]` 2026-12-27, world 22 at (-2700.0, -688.1, -4097.9), running west: two
  contacts, (0.6425, 0.6854, 0.3427), which is the face stood on, and (0.6719, 0.7167, 0.1868), then (0.6677, 0.7122,
  0.2168): the edge of the face ahead, changing as the shape nears it.
  `FUN_1407b89b0` and `FUN_1407b8e80` take and give world vectors: the scales at `+0x1d0` (the radii 0.8, 1.3, 0.8) and
  `+0x1c0` (one over them) with the matrices at `+0x320` (world to unit space) and `+0x2e0` (back) cancel, as read from the
  controller's memory. With one contact `FUN_1407b89b0` takes out what points into it. With more, it gives the vector's
  part along the nearest direction that enters none of them: it goes over the corners and edges of the region of
  directions the contacts leave free (the triples at `DAT_140c7f890`, made by `FUN_1407b8180`) and keeps the one with the
  greatest share of the vector `[code]`. For two contacts that both stand in the way that is their crease: for the two
  measured above the crease is (-0.729, 0.684, 0.000), up the slope along the heading with nothing across, which is why
  the unit keeps its line on a slope tilted across its way, and why its stored velocity on a climb points 39 to 43
  degrees up whatever the ramp. **Not built**: Openstar's ground rule knows one normal.
  **Steep ground.** The same test decides what holds: with `P(A)` the pull along the ground and `N` the push
  into it, the shape starts to slide when `|P(A)| > +0x110 * |N|`, which for gravity alone is ground steeper than
  50° for a unit of gravity 32, and once sliding (`+0xb4`) it goes on while `|P(A)| > +0x114 * |N|`, steeper than 45°
  `[code]`. Both frictions being over the normalised gravity, a lighter unit stands on steeper ground: a player whose
  `prop[130]` is 0.8 on up to `atan(tan 50° / 0.8)` = 56.1°, and slides on until 51.3°. So a slide
  that begins on a 55° face carries on across 47° ground that a walker could stand on. While it slides the
  friction is the kinetic one, so along the slope it gathers `g (sin − cos)`: 11.7 m/s² on 60°, against 27.7
  with no friction. The friction still points toward the wanted velocity, so the keys steer a slide but cannot
  hold it. Running into such a face does not stop the shape: the face becomes its ground and what speed it has
  along it carries it up, losing `g (sin − cos)` a second with the keys held (7.8 m/s² on 55°, the push of its speed coming on
  top), so a run crests a short steep bank that a walk from its foot cannot. On ground that holds, the same rule leaves less
  grip uphill (`tan 50° g cos − g sin`, nothing at 50°) and more downhill.
  **Loose footing.** `+0xb4` is also set once the unit has been off the ground for 0.1 s (`+0xac >= 0.1`, in the branch with no
  ground), so what a fall lands on has to be flat enough to stop a slide, and a jump (`+0xa0`) clears it `[code]`.
  **PROVISIONAL**, the jump: an earlier reading of the same function has its launch set the flag ([`locomotion.md`](locomotion.md)
  §3.1, bit 4). Openstar clears it for the friction and still sends bit `0x10` at once; after 0.1 s the two are the same. `FUN_1407ba0d0` (the step up, which also refuses a step that would
  land on ground that slides, `docs/WORLD_LOADING.md` "The mover"; its `out`) and the first block of the ground branch (the vector at `+0x80`) were not worked
  through.
  **The step in time.** `FUN_1407ba850(controller, dt)` repeats the ground rule and the step until the frame's `dt` is used up, 64
  times at most, each repetition as long as what is left, 0.1 s and the first contact ahead allow: on open ground one a frame, with
  one acceleration `[code]`. Each begins with the velocity `v` (`+0x60`) less what points into the contacts, goes
  `P(v + a * 0.05) dt`, or `(v + a * 0.05) dt` as it is in a step, and leaves `v + a dt` behind, with what presses into the ground still
  in it. So a velocity read from memory holds `a dt` of the way ahead already: the 0.033 to 0.044 by which a climb's place outran it
  above are 0.05 less a frame. Nothing cuts the velocity down to the way the place made; only a contact takes from it. A place that
  gets nowhere (less than `DAT_140c3c7a8` squared in 0.1 s) has its velocity set to 0. `[measured]` 2026-12-29: in 6330 recorded steps
  on one contact, not steps up, the acceleration was the rule's above to within 0.001 m/s^2, and the place's way that of the lead,
  0.02 m/s off in the median.
  **A step's reach and way** `[code]`: `FUN_1407ba0d0` tries it one horizontal radius (0.8 m for a player) along the heading, not a
  frame's way, and its `out` is `|m| share` along the straight line from where the shape is to where it comes down, `share` being the part
  of that line across the map; it is taken when that is at least the slide's `ratio`. Openstar still tries it as far as a frame's move goes.
  **Swapping strafes on a slope.** At every swap the grip is used up, and what is left of the pull carries the unit down the slope until
  it holds again; nothing carries it up. `[measured]` 2026-12-29, world 51 at (4239.60, -809.68, -2182.87), facing -139.93 degrees up
  ground of 8 to 12 degrees, a move of 12 m/s, 6 s from a stand; the controller was called as often a frame as makes the steps a second:

  | Swap every | Swaps | Back, at 24 to 43 steps a second | Back, at 144 |
  |---|---|---|---|
  | 0.5 s | 11 | 2.17, 1.70 m | 1.76, 1.18 m |
  | 0.25 s | 23 | 2.32, 1.58 m | 1.82, 2.10 m |
  | 0.1 s | 59 | 1.96, 1.81 m | 1.86, 1.86 m |

  (starting to the right and to the left). That is 0.03 to 0.2 m a swap, the more the longer the unit has gathered speed. A steady strafe
  goes back by 0.07 to 0.17 m in the first second and a start of 0.3 s by 0.07 to 0.09 m. With the steps of the runs at 144, Openstar
  went 2.2 to 3.6 m forward, up the slope, when it started to the right, and between 0.9 m back and none to the left: it took the
  millimetres its shape keeps off the ground's faces for a wall and cut one axis of the velocity, which turned it (`Body::stopped`). With
  that for walls alone it goes back by 1.1 to 2.1 m on the same steps, and as far at 60 frames a second as at 240.
  The directions' weights (`+0x78fc..+0x7908`) are not ramped in `FUN_1403a25c0`.
  The player's own shown position is the raw one: the easing of `FUN_140783690` is skipped for the controlled
  unit (`+0xd54`, [`locomotion.md`](locomotion.md) §1.1) `[code]`.
- **Falls.** What a contact takes off the velocity at once is told to the server when it is more than the unit bears:
  the state's `+0x90`, [0x00FB](../protocol/0x00FB-FallReport.md). Nothing but the drag bounds the speed of a fall `[code]`.
- **Roads.** After the gear's speed, `FUN_1403a25c0` multiplies the move by `GameFormula` 1072
  (`0x430`) `datafloat0` (1.12; 1.1 without the row) on foot, or `datafloat01` (1.07) when the controlled unit's
  vtable `+0x20` says it is a vehicle, while the unit's `+0x1778` has bit 0 and it is not in combat (`+0x2ac`
  clear), swimming (`+0x1088` 1), flying (3) or in the state of `local_42c` (`world + 0x70a4` and `+0x70a8`, not
  followed; it also picks the gears) `[code][table]`. The gear stays 4, so the run sequence plays: 8 × 1.12 is under the sprint gear's cutoff
  ([`locomotion.md`](locomotion.md) §4.1). Bit 0 is a road's: `+0x1778` is the flags of the ground under
  the unit, at `+0x38` of what `FUN_1405b5070` asks the scene for each frame (`CScene` vtable `+0x1b8`, `FUN_14036d040`,
  into the unit's `+0x1740`), and on terrain that is the byte of the cell's zone map at `trunc(64 · frac)`
  (`FUN_140387780`, the `.area` cell's field 16, `docs/WORLD_LOADING.md`). While it holds the player has a buff for it, "Buff
  given by moving on the road" ([spell-effects.md](spell-effects.md) §4.2) `[code][table]`. **PROVISIONAL**: what a prop has there
  was not read; Openstar takes none, so a bridge is no road. The speed a player has out of combat comes from `prop[100]`, which the gear's speed is multiplied by
  (`FUN_1405b45e0`, unit `+0x8e4`).
  Bits 1 and 2 of the same field cut the gravity by 0.25 and 0.5 (the modifiers of the jump's `g` above, `0x1403a45a2`)
  `[code]`. **PROVISIONAL**: Openstar adds the two up, so that ground with both leaves a quarter, and divides the ground's
  friction by the gravity that is left as by the rest of it. In the shipped maps `[data]` all of Halon Ring (`Map/HalonRingNew`,
  worlds 1068 and 1463) has both bits, and a patch of Eastern round 2816, -4032 (world 51) has bit 1 alone; Infinite Labs and
  Mordechai Returns have some, and elsewhere it is a few metres here and there (`vfs_ls <Patch dir> ground:<map>` lists them). The
  factor applies to a dash and a knockdown break as to a run `[code]`.
- **Sprint key.** Each frame `FUN_140398360` wants the sprint while a move key or autorun is down
  (`DAT_140c89aa0`, `FUN_1404daac0`, `FUN_1404dab80`, `FUN_1404dacf0`, `FUN_1404dad90`, `+0x70b8`) and either
  `+0x6824` is set or `SprintModifier` (action 33) is down. Starting it (`FUN_1403980a0`, `+0x6820` clear): in
  combat (`+0x2ac`), or in state 3 or 8 of `world + 0x7258`, it casts the spell of `GameFormula` 415 (`0x19f`);
  out of combat only when `player.moveSpeed` is 1, the spell of `GameFormula` 1227 (`0x4cb`). The row's
  `dataint0..3` are picked by `FUN_1403982a0`: 1 when `FUN_14047be40`, 2 when `FUN_14039e1a0`, 3 while the player
  rides a unit of kind 7, else 0. It then sends `0x017E` with 1 and sets `+0x6820`; stopping (`FUN_1403981c0`)
  cancels that spell or sends `0x017E` with 0 `[code]` ([0x017E](../protocol/0x017E-Sprint.md)). Openstar
  sends the two requests; the spell's cast check, its local start and its cancel are not built, nor are states 3 and 8 of
  `world + 0x7258`.
- **Sprint meter.** `SprintStateUpdated(1)` is fired when a cast of the player's own starts (`FUN_14053dd00`) and
  its spell (`cast + 0x130`) is the one `FUN_1403982a0(world, 1)` gives, or the one `FUN_1403982a0(world, 0)` gives
  while `player.moveSpeed` (`DAT_140c45df0[min(*DAT_140c63750, DAT_140c45de0)]`, the variable block at
  `0x140c45dd8`) is 1. `SprintStateUpdated(0)` is fired by the same test when the cast is removed
  (`FUN_140561ad0`, reached from [0x07FE](../protocol/0x07FE-SpellFinish.md) and from a
  [0x0811](../protocol/0x0811-SpellTargetsRemoved.md) that leaves the cast no target). Both read the player's mount
  state at that moment `[code]`. Row 415 (in combat) names the
  tier 1 spells, which cost sprint energy: 1316 `Sprint`, 56621 `Hoverboard Sprint`, 45956 `Spaceship Boost`,
  56476 `Mount Sprint` for states 0 to 3. Row 1227 (out of combat) names the free tier 2 spells: 80529, 80531,
  none, 80530 `[table]`. The states are: 1 the player's vehicle has `UnitVehicle.vehicleTypeEnum` 4, 2 it has 7
  (`FUN_14039e1a0`), 3 its unit is of kind 7, 0 otherwise `[code]`.

### 6.8 Escape (`FUN_1404d8a90`)

The handler takes the first step that applies `[code]`:

1. The modal state at `world + 0x7198` (`+0x18 != 0`, kind `+0xc`): kind 1 with `*(*state + 8)` calls
   `FUN_14062cf20(*state)`, kind 2 calls `FUN_1405ce500()`; then it returns. If `FUN_1405ccde0` still reports a
   modal state, nothing else happens.
2. An edit box with the focus (`ui = world + 0x7340`, `ui + 0xd38`) is offered the key (`vtable + 0x178`) and, if it
   does not take it, loses the focus (`FUN_1400e9a00`, which raises window event `0x1b` with its text).
3. A ground reticle armed (`world + 0x6ce8`): `FUN_1403a1510` cancels it, with its telegraphs at `world + 0x6348`, and
   nothing else happens ([ground-reticle.md](ground-reticle.md)).
4. `world + 0x6648 < 11`: it is set to 11.
5. `FUN_1400ed670(ui)` closes every shown escapable window: for each stratum (`ui + 0xc80`, count `+0xc88`) and each
   window in it, `FUN_1400cb050` walks a window that is shown (`+0x288 > 0` and `+0x1c` bit 0), its children first,
   and closes it with `FUN_1400ca0f0` when it has the `Escapable` flag (`+0x290` bit 17). It returns whether any
   window closed. If one did, the input manager's `+0x5c` is cleared (`vtable + 0x90`) and, with a trade open
   (`world + 0x6718`), [0x018F P2PTradeCancel](../protocol/0x018F-P2PTradeCancel.md) is sent
   (`FUN_1403f4900(world, 399, {0})`).
6. Otherwise, the player's cast (`FUN_1404695e0(player)`, `+0x50 != 0`) is cancelled:
   `FUN_14039cce0(world, cast + 0x5c, 6)` sends [0x0801 CancelCast](../protocol/0x0801-CancelCast.md) with
   `Spell4CastResult` 6 and stops the cast bar.
7. Otherwise, a target (`player + 0x108`) is cleared: `FUN_14055b0e0(world, 0)`.
8. Otherwise, `DAT_140c659f8 + 200` set: `FUN_1404b8050()`.
9. Otherwise, on the press only: the input manager disables every action (`vtable + 0xa0(0)`, the 223 flags at
   `+0x6a888`) but 205 `ExplicitMouseLookHold` (`vtable + 0xa8(205, 1)`) and drops the held state of all others (`vtable + 0x78`,
   `FUN_1407ac5b0`, clearing each action's `+0x17c`); `world + 0x14e8` is told 3 (or, by `DAT_140c45e50`, other
   calls); and `FUN_140016560(DAT_140c635f0, 0)` opens the Options screen (`OpenOptions`).

### 6.9 Mouse buttons

#### 6.9.1 Lookup (`FUN_1407abe40(mgr, modifiers, button, type, context, group)`)

The button lists (`mgr + 0x100a0`) are walked with the same modifier cascade as §6.3. Unlike the keyboard's
lookup, an entry matches only when its event type is the one asked for, its context matches and (while paused) its
action is 7. Entries of another type are passed over, so a button can have a `Click` and a `DoubleClick` binding
with the same context `[code]`.

#### 6.9.2 Press (`FUN_1407aaf60(mgr, button, can_hold)` → `FUN_1407ab070` per group)

The press keeps, per button, the held modifiers `mgr + 0x60` unmasked (`+0x69f60`), the context (`+0x6a77c`) and
the look movement at that moment (`(button + 0x6a7f) * 0x10`: `mgr + 0x6a7e0..` while mouse look is on,
`mgr + 0x6a874`, else 0). The record `mgr + 0x68420 + (modifiers + button * 8) * 0x58` shifts its press times like
the keyboard's. For each group `[code]`:

1. `Raw` is dispatched (`FUN_1407ac2c0`) with the listeners told, its down flag set only when `can_hold`.
2. The typed binding is the first found of:
   - a double press (`now − previous ≤ input.doubleClickTime`): `Rapid` (when the press before was also within
     the time), `DoubleClick`, `DoubleHold` (only when `can_hold`);
   - then `Click`, and `Hold` (only when `can_hold`).
3. When one is found, its type is kept on the record (`+0xc`, a `Rapid` record linked at `mgr + 0x6a7a0`). It is
   dispatched with its down flag set when `can_hold`. The listeners are told unless no mouse look is on, the type
   is not `Click` or `DoubleClick`, and `can_hold` is set.

The buttons 0..4 press with `can_hold` 1, the wheel's buttons 5 and 6 with 0 (`0x1407acc3a`, `0x1407acc7a`) `[code]`.

#### 6.9.3 Release (`FUN_1407ab3a0` → `FUN_1407ab450` per group)

The bindings are found with the press's modifiers and context. The typed binding (by the kept type; none after
`Rapid`) is released first, then the `Raw` one with the listeners told. The typed binding's listeners are told
when its type is not `Click` or `DoubleClick`, or when a mouse look is on and the look moved no further than
`limit` since the press `[code]`:

- `drag = look at the press − look now` (`mgr + 0x6a7e0`);
- `limit = max(5, 5 / (held / (8 · input.clickTime)))`, `held` the release time minus the press time (record
  `+0x28 − +0x1c`), `input.clickTime` (`DAT_140c54a70`) 250 ms by default.

So a left click on a unit is heard on the press, and again on the release only while the button's mouse look did
not turn the camera.

### 6.10 Targeting

#### 6.10.1 `SetTarget` (`FUN_14055b0e0(world, id)`)

Nothing without a controlled unit (`world + 0x6490`). A target of kind 7 (a mount) is redirected to the unit
`FUN_14045b6b0` gives. Nothing happens when `id` is already the target (`+0x108`). Then `[code]`:

- `world + 0x66f0` is cleared and the threat list emptied (`FUN_14042e1f0`).
- A target whose flags have `+0x28 & 0x4000` is refused.
- The target and its disposition (`FUN_14045a950`) go to `+0x108` / `+0x10c` of the controlled unit and of the
  player (`world + 0x78`).
- [0x0185 TargetUnitChanged](../protocol/0x0185-TargetUnitChanged.md) is sent.
- Apollo `TargetUnitChanged` fires with the controlled unit's new target.
- Sound 0x27 plays (0x5c when clearing).
- When `player.stickyTargeting` (`DAT_140c45140`, default false) is off, the drop range is set from GameFormula
  1009 (`dataint` by the target's kind and disposition) at `world + 0x6404` / `+0x6408`.

**Who lets go of a target**, by `SetTarget(world, 0)` unless said otherwise `[code]`:

- **Its death** (`FUN_14055afc0`, from `FUN_14045ec90` as the dead flag goes on: 0x088C, or 0x0937 at no health). Only
  when it is the player's target, and not when it is a player (kind 20) of the player's own faction
  (`+0x110`, vtable `+0x18`). A cast of the controlled unit aimed at it (`cast + 0x158`) is cancelled with reason 6
  (0x0801), or released for cast methods 2 and 7 (`FUN_1403bef30`). The new target is the first unit of its cluster
  still alive (`FUN_1403dec00`, `FUN_140625d30`), else 0. Real-client capture of 2026-12-25: 0x0185 with 0 right after
  0x088C at each of four kills.
- Its removal (`FUN_1403d9590`), and 0x0889 setting `+0x28 & 0x4000` on it (`FUN_1403dede0`).
- The player's own return to life (0x088C, `FUN_14045e740`).
- Stealth, 0x0636 and 0x08F4 (their specs), the dialog's end, Escape, and `FUN_14055b960`, each frame, past the drop
  range.

**What gives a player without a target one**, unless `spell.disableAutoTargeting` (`DAT_140c45ed0`) is on `[code]`: in
0x07F4 the caster of a spell that hits the player, when `Spell:IsBeneficial` (descriptor `+0x10c` 0x4000000) is off, else, for the
player's own cast with `Spell4TargetMechanics.targetType` 2, 3, 4, 7 or 8, the nearest unit it hit
(`0x14053ecc4..0x14053ee08`); in 0x07FB the caster of one that missed the player (`0x14053f293`).

#### 6.10.2 The context (`FUN_1404d7600`, each frame)

Stored at `world + 0x75d0` and handed to the input manager (`vtable + 0x178`, `mgr + 0x6a7a8`) `[code]`:

- No target: 0x1. A known target that is not flagged (`+0x24 & 1`) and passes `FUN_140466b90`: by the player's
  disposition to it, hostile 0x2, neutral 0x8, friendly 0x4; flagged or failing the test, 0x4. `FUN_140466b90(player,
  unit)` fails for a harvest node the player may not work ([ability-queue.md](ability-queue.md)) and for a unit with no
  creature record (`+0x18` 0).
- The player: `+0x1b8` 1 → 0x80, 2 → 0x100; `+0x1070 & 0x40` → 0x20; `+0x1088` 1 → 0x40; `+0x1320` 4 → 0x10,
  5 → 0x200.
- Automatic mouse mode (`FUN_14055a260(world + 0x7330)`) → 0x1000.
- The unit under the mouse (`world + 0x64c4`): its activation (`*(unit + 0x1908)`, spec/rules/
  creature-presentation.md §3.5) other than 0x65 (None) → 0x400. Hostile to the player: 0x400 cleared and 0x800
  set. Neutral with activation None: 0x800.

#### 6.10.3 The unit under the mouse (`FUN_1403a1b40`)

The cursor is unprojected through the camera (inverse projection `+0x120`, inverse view `+0xa0`) and the ray cast
into the physics world (`world + 0x7248`, vtable `+0x1a8`): first with flags 0x1011 and radius 0, then 0x1000 with
radius 0.25. The object hit gives a unit, kept when `FUN_1403a2290` accepts it. That filter returns 0 for unit 0,
the controlled unit (`world + 0x6490`) and the player (`+0x78`), a unit with no actor (`+0x16f0` / `+0x16f8`) or
whose actor's vtable `+0x100` answers 0. A unit with no creature record (`+0x18`) that is not a player or ghost
(kind 20 / 23) is accepted. Any other unit must pass `FUN_14046c6a0` (returns 0), and then either `GameFormula`
row 771 (`0x303`) `dataint0` is non-zero, the unit's stealth state (`+0x54`) is below 2, or it is not hidden from
the player (`FUN_14045bed0`) and has a disposition to it (`FUN_14045a950`). Accepted units answer 1, or 2 when
`world + 0x64dc` is set and the unit is last frame's (`+0x64c8`) `[code]`.

`FUN_14046c6a0(unit)` returns 0 when the quest anim state passed (`unit + 0x1900` 2). Otherwise, with `uiFlags`
(`unit + 0x28`) 0x80, it returns 1 unless one of the activation slots 0x02, 0x1C..0x23, 0x59 or 0x5A (the u32 list
at `0x140c593f0`, slots at `unit + 0x1914`, stride 0x48) is active; without 0x80 it returns 1 for a
`DestructibleDoor` (kind 30) out of posture 3 (`+0x1b8`), else 0 `[code]`. So the props the server registers as
units with `uiFlags` 0x80 (the Settler torches: `Creature2` 48185, `uiFlags` 175) are not under the mouse until
their activation is live, and clicking them does not take the target.

The unit is stored at `world + 0x64c4` with the cursor at `+0x64d4`. Each world frame, `FUN_1403a2060` fires Apollo
`MouseOverUnitChanged` with it when it differs from `+0x64c8` `[code]`.

#### 6.10.4 The listener's targeting actions

`player.clickToMove` (`DAT_140c4d230`) sets what holding each mouse button means (`FUN_140559920`):
`world + 0x7230` (MouseTurn) 2 and `+0x7234` (MouseLook) 1 when off, as the world starts; 1 and 0 when on.
`FUN_1404daeb0(world, x)` is true when `FUN_14039e1a0`, automatic mouse mode (x 0), MouseTurn down with
`+0x7230` 2, or MouseLook down with `+0x7234` 2. `FUN_1404daf50` is the same with mode 1 and no other term `[code]`.

| Action | Handler |
|---|---|
| 10 Select | `FUN_1404d8db0`, every dispatch. The cursor is copied to `+0x759c`. A ground reticle (`world + 0x6ce8`, `targetType` 4, 7, 8) takes the click first ([ground-reticle.md](ground-reticle.md)). With nothing under the mouse: the target is cleared unless `player.stickyTargeting`, the world listeners (`+0x7520`) are told, and (no trade open) the world is raycast: `GameClickSky` on a miss, else the listeners with the point. Over a unit: unless `FUN_1404daeb0(world, 0)` holds and automatic mouse mode is off, it becomes the target; the listeners are told. |
| 11 MouseInteract | `FUN_1404d9740`, on the release. No living player (or `world + 0x6748`): Interact with down 1. Over a unit: it becomes the target and game command 3 (ActivateTarget, `DAT_140c89d98`) is activated with 0. |
| 12 Interact | `FUN_1404d9450(world, down)`: the interact target `world + 0x6720` becomes the target, and on the press it is activated (`FUN_14039d2c0`); else the prompts at `+0x7f20`. |
| 13 HostileInteract | `FUN_1404d9690`, on the release. With a living player, no `world + 0x6748` and not `FUN_1404daf50`: the unit under the mouse becomes the target; a living one gets game command 1 (DefaultAttack, `DAT_140c89d88`), a dead one command 3; with none, Interact with down 1. |
| 14 TargetSelf | The controlled unit. |
| 15..18 TargetParty1..4 | The member at that position in the group at `world + 0x6c50` (members `+0x58`, count `+0x60`), the player's own slot (`+0x68`) skipped, by its unit (`FUN_1403d9500`). |
| 19 / 20 TargetNext / PrevEnemy | `FUN_1404d9fd0(world, 1, 1, 0, forward)`. |
| 21 / 22 TargetNext / PrevFriend | `FUN_1404d9fd0(world, 0, 0, 1, forward)`. |
| 23 Assist | `FUN_1404d8a00`: the target's disposition (`+0x10c`) must be friendly, else an error text. `FUN_14055b8b0` then needs a target of kind 20 or 24 (else error text 0x58db9), and targets its target (`+0x108`). |
| 176 / 177 TargetNearestEnemy / Friend | `FUN_14055a5f0` with `nearest` set and a range of 50. |

#### 6.10.5 The tab target (`FUN_14055a5f0(world, hostile, neutral, friendly, nearest, forward, current, range)`)

`FUN_1404d9fd0` calls it with `nearest` 0, the target as `current` and the range at `0x140b7a0a4` (50.0), and sets
the result as the target when it is not 0. The candidates are the units of `world + 0x6f30` that `[code]`:

- are not the controlled unit, are alive (`+0x250` 0) and not flagged `+0x24 & 1`;
- pass `+0x18 == 0 || FUN_140466b90`, and have kind 0 or 20;
- have a disposition the arguments allow, an actor (`+0x16f0` / `+0x16f8`) and an id other than `DAT_140c7dc64`;
- have `+0x54 < 2`, an actor whose vtable `+0x100` is not 0 and `+0x108(0, 1, 1)` is not 1;
- are within `range` of the player.

Each candidate's position is taken into camera space with the camera's view matrix (`camera + 0x60`,
`FUN_140401060`, the camera looking down −z). Then:

- **Nearest**: the smallest squared distance.
- **The current target among them**:
  - each gets `A = max(−z, 0)` and `angle = atan2f(x, −z)`;
  - sorted by `A`, a new band starts at each candidate whose `√A` is at least 1.0 more than the previous one's
    (comparators `LAB_14055a550`, `LAB_14055a580`, `LAB_14055a5b0`);
  - sorted by band then angle, the next one after the target (`forward`) or the one before it, wrapping round.
- **Otherwise**:
  - with `d` the candidate's camera-space position minus the player's, `L = |d|` and `nz = d.z / L`, each scores
    `L · powf(0.45 · nz + 0.55, 8)` (`0x140b79e40`, `0x140b79e5c`, `0x140b7a028`), sorted ascending;
  - the first with `−d.z ≥ 0` is picked, else the last.

The sort is `FUN_1401d3110`; whether it is stable is not known.

## Open questions

- Which keyset `world + 0x7590` holds before 0x025E CharacterInitialize sets it, and whether keysets 0..2 match
  actions by name or by position.
- What the unit flag `+0x24 & 1` and the actor's vtable `+0x108` test in the targeting (§6.10). (Automatic mouse mode,
  `FUN_14055a260`, is in [camera.md](camera.md) §2.1.)
- The wanted velocity on the ground (§6.7): the second vector of `FUN_1407b8e80` and the space it works in, where the reading and
  the real client's velocity disagree, the `out` of `FUN_1407ba0d0`, and what keeps the real client from climbing 51° to 53° ground
  after a slide or from a stand.
- What the held-flag timers of §6.6 (GameFormula 493) change in §6.7's directions.
- Escape's steps that touch `world + 0x6648` and `DAT_140c659f8 + 200` (§6.8): what those
  states are. (Action 205 is ExplicitMouseLookHold, [camera.md](camera.md) §2.1.)
- The record `+0x84` a save tests: `FUN_1406f4860` does not write it, so for the Keybind addon's records it is whatever the
  stack held (Openstar tests the action's category).
- The three words after the slots in a `KeyBindingEntry` (`+0x28`, `+0x2c`, `+0x30`): Openstar sends 0.
