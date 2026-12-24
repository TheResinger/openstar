---
opcode: 0x025B
name: CharacterCreate
direction: C2S
client_functions:
  write: FUN_14007eb30
  size: FUN_14007eaa0
  sender: FUN_140023e90 (`CharacterScreenLib.CreateCharacter`), inside `0x0244{0x025C{0x025B}}`
  uses: FUN_1401efee0 (`CharacterCreation.tbl` lookup)
status: derived
date: 2026-12-24
---

# 0x025B CharacterCreate (C2S)

Requests creating a new character on the current realm `[code]`. Serialized into a [0x025C PlainEnvelope](0x025C-PlainEnvelope.md) frame, encrypted once as part of `0x025C` from byte `+4`, and sent inside cleartext [0x0244 EncryptedEnvelope](0x0244-EncryptedEnvelope.md) (`FUN_140023e90`, see [_CIPHER.md](_CIPHER.md)) `[code]`.

**Where in the flow:** `character_select` — `CharacterScreenLib.CreateCharacter` `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `creation_id` | `CharacterCreation.tbl` row ID (`+0x00`, read from `DAT_140c66da8 + 0xE0` and validated via `FUN_1401efee0` on `DAT_140c649d8` `"CharacterCreation"`; encodes race, class, gender, faction and start (`characterCreationStartEnum`) combination) `[code][table]` |
| 1 | str | wstring | `name` | requested character name (`+0x08`, from `DAT_140c66da8 + 0xC8`) `[code]` |
| 2 | 3 | bits | `path` | `PreGameLib.CodeEnumPlayerPathType` (`+0x10`, `0..3` = Soldier, Settler, Scientist, Explorer, Lua arg 4 of `CreateCharacter`, 0 when left out) `[code]` |
| 3 | 32 | u32 | `custom_count` | number of `(label, value)` appearance customization pairs (`+0x14`) `[code]` |
| 4 | custom_count x 32 | u32[custom_count] | `custom_labels` | raw block of `custom_count * 4` bytes (`+0x18`, `FUN_1403360d0`): `CharacterCustomizationLabel.tbl` ids, ascending: the keys (`node + 0x20`) of the actor's whole customization map (`actor + 0x1298`), so also the labels with a single value that `GetLooks` leaves out `[code]` |
| 5 | custom_count x 32 | u32[custom_count] | `custom_values` | raw block of `custom_count * 4` bytes (`+0x20`, `FUN_1403360d0`): the value chosen for each label (`node + 0x24`), as `CharacterCustomization.tbl` `value00` / `value01` hold it `[code][table]` |
| 6 | 32 | u32 | `bone_count` | number of bone-slider values (`+0x28`) `[code]` |
| 7 | bone_count x 32 | u32[bone_count] | `bones` | raw block of `bone_count * 4` bytes (`+0x30`, `FUN_1403360d0`): IEEE 754 floats the actor's model gives for its bone sliders (`vtable + 0x140` of the model at `actor + 0x10`, over the sliders at `actor + 0x12D0`): the list the server sends back in `CharacterEntry.bones`, not the slider values of `GetBones` `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `wstring` = 1 bit long-flag, 7 or 15 bits
length, then length UTF-16LE units (see `_MACHINERY.md`); nested `struct`s are in `_STRUCTS.md`. Offsets in the
`unknown_<hex>` names are the field's offset in the client's in-memory struct, which is how the reader addresses it.

## Behaviour

- Answered by [0x00DC CharacterCreateResult](0x00DC-CharacterCreateResult.md) (`character_select` state 1 meanwhile, in
  which no other request starts) `[code]`. On success the client enters the world with the new character; it neither asks
  for nor waits for another [0x0117 CharacterList](0x0117-CharacterList.md) `[code]`.
- Both customization counts are 0 when the script passes no actor `[code]`.
- What stops it before it is sent, and the event that reports it: [character-creation.md](../rules/character-creation.md)
  §3 `[code]`.
- The test server answered a create from a full account with result 9, `CreateFailed_AccountFull` (2026-12-24)
  `[rig]`.

## Evidence

- Registry entry: opcode 603 (`struct_size = 56`, `size = FUN_14007eaa0`, `write = FUN_14007eb30`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007eaa0`, `FUN_14007eb30`, `FUN_140023e90`, `FUN_1401efee0`, `CharacterCreation.tbl`) matched all 8 wire fields bit-for-bit, confirmed `creation_id` is a `CharacterCreation.tbl` row ID validated via `FUN_1401efee0`, and confirmed `bones` carries actor `vtable + 0x140` bone-slider floats as raw 32-bit words. Kept `status: derived` because `creation_id` / `bones` were newly confirmed on this pass and server-side validation of `custom_labels` / `custom_values` remains `[inferred]`.
