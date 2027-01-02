# Mount unlock, attachment and control

- **Mandatory Two-Container Unlock & Login Sync (`world + 0xAA8` AND `world + 0xA90`, `[code][lua]`):**
  1. **`world + 0xAA8` (`AbilityBook` via [0x01A0](0x01A0-AbilityBook.md) / [0x017B](0x017B-AbilityUpdate.md)):** `CollectiblesLib.GetMountList()` (`FUN_140766e20`) checks **`*(u8 *)(book_record + 8) != 0`** (spec `0`'s tier byte!) for each `Spell4Tag == 5` mount `Spell4Base.ID` in `CSpellManager + 0x7f0`, and `GameLib.SetShortcutMount(spell4Id)` (`FUN_1403a9cd0`) requires the mount to be active in `world + 0xAA8` (`FUN_1403bb170`). Every unlocked mount **must** be sent with **`tier = 1`** in spec `0` (use `spec_index = 4` all-specs in `0x017B`, which also fires `"AbilityBookChange"` so `ActionBarFrame:RedrawMounts()` reveals `MountFlyout` immediately!).
  2. **`world + 0xA90` (`location = 4` ability item container in [0x025E](0x025E-CharacterInitialize.md) / [0x0111](0x0111-ItemAdd.md)):** Both `GCBar 26` (`MountFlyout` / `InputAction 0xC5` `Mount`, `FUN_14077fc00` / `FUN_14077fc70` -> `FUN_1405c9900`) and `DDNonCombat` secondary-bar drag (`FUN_1406c9280 -> FUN_1403c1780 -> FUN_1403c2020`, sending [0x016A](0x016A-ActionBarShortcutSet.md) `shortcut_type = 4, object_id = Spell4Base.ID` on slots `12..47`) look up `entry + 0x40 == Spell4Base.ID` in `world + 0xA90`. Without a `location = 4` item entry, `FUN_1405c9900` and `FUN_1403c1780` return early without sending any C2S packet!
  3. **[0x0129](0x0129-MountUnlocked.md)** (`18`-bit tier-1 `Spell4.tbl` ID) is the toast/chat unlock notification (`MountUnlocked` Apollo event).
- **Mount Bar (`GCBar 26`) & Summon Cast (`[0x009A](0x009A-CastAbilitySlot.md)` vs `[0x01AF](0x01AF-VehicleDisembarkRequest.md)`, `[code][table]`):**
  - `GameLib.SetShortcutMount` (`FUN_1403a9cd0`) stores the selected tier-1 `Spell4.ID` locally at `world + 0x7F6C` (saved per character by `ActionBarFrame.lua`; no C2S packet on picker selection).
  - Because mount spells carry `Spell4Tag == 5`, `FUN_1403d8c10(spell)` returns `1`, so both `GCBar 26` (`MountFlyout` click / `0xC5` keybind) and secondary-bar `shortcut_type == 4` buttons route through `FUN_1403bd6d0 -> FUN_14039a040(..., param_4 = 0)` and send **C2S [0x009A CastAbilitySlot](0x009A-CastAbilitySlot.md)** `{u32 client_cast_id, u16 slot, u32 target_unit_id, bool flag}` (where `slot` is `*(u16 *)(ability_item + 0x24)` in `world + 0xA90`; still support `0x04DB` for any tagless `effectType == 36` spell).
  - **Shallow vs. deep water gate (`GameFormula 1173`, `[code][table]`):** when unmounted in water (`state_flags & 0x200`), `FUN_14039a040` rejects any `SpellEffectType == 36` spell locally with `Spell4CastResult 279` (`Caster_CannotBe_Swimming`) if `pos.y + GameFormula[1173].datafloat0 (1.0 m) < water_surface_y (+0x17d0)` (and `Spell4Conditions 9` mask `0x3EF` rejects `locomotion_mode == 1`, `InCombat` `0x002`, `Moving` `0x008`, `Falling` `0x004`, `Jumping` `0x200`, `Dead` `0x001` in `FUN_1403afb10`).
  - **Toggle vs. mount-to-mount swap (`FUN_14039a040`, `[code]`):** when already riding a `kind == 7` mount (`FUN_14039e0a0`), activating a `SpellEffectType == 36` spell sends [0x01AF](0x01AF-VehicleDisembarkRequest.md) (`FUN_14039e400`). If the current mount's `Creature2.ID == dataBits00`, `FUN_14039a040` returns `0` (pure toggle dismount); if **different**, it queues deferred cast `world + 0x6648 = 4` (`world + 0x66a0 = slot`) so the new mount auto-casts `0x009A` as soon as [0x08C7](0x08C7-VehiclePassengerRemove.md) completes!
- [0x086F](0x086F-VehiclePassengerAdd.md) / [0x08C7](0x08C7-VehiclePassengerRemove.md) (or inline `passengers` in [0x0262](0x0262-RegisterWorldUnit.md) `kind == 7` plus [0x089B](0x089B-UnitMountLink.md)) seats and detaches a rider on a spawned `kind == 7` mount. **Critical `mount + 0x190` & `maxHealth > 0` rules (`[code][lua]`):** `0x089B` (`FUN_14047b710`) stores `rider + 0xc0 / +0xc4 / +0xc8` and emits the Lua `Mount` event, **without** inserting `(seat_type = 0, seat_index = 0, rider_unit_id)` into `mount + 0x190`. Because `FUN_1405b45e0` scans `mount + 0x190` to resolve the rider for `MountSpeedMultiplier` (`prop 191`), spawning a `kind == 7` mount with `passenger_count = 0`, `owner_unit_id = player_unit_id`, **`health > 0` and `maxHealth > 0`** (the `ClusterTargetMini` mount bar of `TargetFrame.lua` shows without it, but divides by the maximum), and `entries_b8` `Visual16` attachments (**`slot = 65`** hoverboard deck `dataBits04` `ItemDisplay` + **`slots = 66..69`** equipped `PetFlair` `ItemDisplay`s; updated live via [0x0933](0x0933-UnitVisualSlotsUpdate.md)), followed by **`0x086F`** and **`0x0636`** (paired on dismount with **`0x08C7`** -> **`0x0636`** -> **`0x0355`**), satisfies all client invariants. See [../rules/mounts-and-taxis.md](../rules/mounts-and-taxis.md) and [../rules/vehicles.md](../rules/vehicles.md).
- On attachment (`FUN_14039e4d0`), if `mount->kind == 7`, the client resets the 3000 ms `0x01AF` debounce (`world + 0x66e4`) and runs an immediate tight-space / indoor collision check (expanding the physics capsule to `world + 0x7010..0x702c` unless `UnitVehicle.vehicleTypeEnum == 4` Hoverboard, plus 5 vertical raycasts) and auto-sends [0x01AF](0x01AF-VehicleDisembarkRequest.md) if blocked (`[code]`). Crossing into a subzone whose `WorldZone.flags` has `0x10` (forbid ground/hoverboard mounts) while `UnitVehicle.flags & 0x400 != 0` also auto-sends `0x01AF` (`FUN_1403a6590 -> FUN_1403c9500`, `[code]`). Entering combat (`0x0908`) does **not** make the client auto-send `0x01AF` (`[code]`).
- On a road (`unit + 0x1778` bit 0) and out of combat, `FUN_1403a25c0` multiplies velocity by `GameFormula[1072].datafloat01 = 1.07` when `IsVehicleUnit` (`kind 3, 7, 9`), compared with `datafloat0 = 1.12` on foot (`[code][table]`; [key-bindings.md](../rules/key-bindings.md) §6.7).
- [0x0636](0x0636-SetControlledUnit.md) is the separate operation that
  makes an entity the player's movement controller. The handler at
  `0x14057a630` calls `FUN_14057a450` at `0x14057a76a`. If the unit does
  not exist yet, the create path applies the pending control assignment
  at `0x1403d983a`. The third reference at `0x1405b9155` is a tail call:
  `FUN_1405b9140` checks that control was already requested (+0xd54) and
  has not yet been taken (+0xd50). None of these is a direct call from the
  attachment handler. Send 0x0636 when authority actually changes; this
  does not establish it is sent for every mount, passenger, or taxi.

## Speed evidence

Neither 0x089B nor 0x0636 carries a speed. Lua
`Unit:GetPlayerMovementSpeed` resolves the unit, then returns an integer
from the client option array at `0x140c45df0`, indexed by
`min(DAT_140c45de0, *DAT_140c63750)` (native registration at
`0x140c5b830`, function `0x140661c40`). It does not read a mounted
unit's speed. The same option appears in the sprint path at
`0x1403980e9` and is sent to the server in 0x063B. The speed calculation is separate from that option.

The normal controlled-unit speed branch in `FUN_1405b45e0` computes:

```text
base = FUN_1405b4780(controlled_unit, movement_index, mode)
speed = base * rider.MountSpeedMultiplier * controlled_unit.MoveSpeedMultiplier
```

The rider factor applies only if the controlled unit has a Creature2 record with `CreationTypeEnum` (+0x04) equal to 7 and its matching rider entry resolves to a live unit object. The function scans the controlled unit's 12-byte entries at +0x190 for the first with u32 +0x00 and u8 +0x04 both zero, then resolves the rider ID at entry+0x08 with `FUN_1403d90d0`. It reads the rider's effective property 191 at rider+0xBBC (`0x1405b4733`), multiplies it at `0x1405b4740`, and multiplies the controlled unit's effective property 100 at controlled+0x8E4 (`0x1405b4758`). If the mount/rider checks fail, only the second factor applies. An earlier branch at `0x1405b4603–0x1405b46bb` applies only
to world unit kinds **24 and 25**. It is not the kind-9 taxi
or ordinary kind-7 mount speed path:

- The unit's +0x2b0 must name another resolvable world unit.
  On resolution, the function replaces the movement index with
  that unit's +0x1088. It also replaces the mode with that
  unit's +0x1320, unless the latter is 2.
- When the original unit's +0x2ac is zero and the resulting
  mode is 0, 4 or 5, it recursively computes speed on the
  linked unit using those inputs. It multiplies by the
  cached float at the GameFormula 1279 row's +0x18.
  The lookup at `0x1405b4674–0x1405b4698` uses 1.0
  when the row is absent.
- A positive product returns immediately without the original
  unit's own multipliers. Otherwise, or when those additional
  tests fail, the usual calculation continues, using the
  replaced index and mode if the link resolved.

The exact gameplay labels for kinds 24 and 25 and that
formula's live effect remain unverified.

Both properties are in the regular unit property table: an entry from [0x093A](0x093A-UnitProperties.md) stores the first float at unit+0x5C0+8×id and the effective float four bytes later (`FUN_140466a90`). The Lua enum registrations for IDs 100 and 191 are at `0x140c35560` and `0x140c35a90`. To affect the normal mount speed path, the 191 update belongs on the rider; the 100 update belongs on the unit being moved.

The base helper reads the controlled unit's **Creature2DisplayInfo** row at unit+0xD08, resolved by `FUN_14047c210` → `FUN_1401f8b20`. The 17-bit `display_info_id` in the common tail of [0x0262](0x0262-RegisterWorldUnit.md#common-display-and-outfit-records) supplies it at initial registration. For movement indices 0, 1, 2, 3, respectively, the table columns are walk and run speeds, in land, water, hover and air order; its two float inputs come from row offsets `[0x90, 0x98, 0x9C, 0x94]` and `[0xA0, 0xA8, 0xAC, 0xA4]`. With no display row it starts from the arrays at `0x140b21338` (3, 2.25, 3, 9) and `0x140b21328` (8, 6, 8, 24). The helper can also substitute a Race row value for the first input. For the ordinary numeric modes after those lookups, return the first input in modes 1 or 3, the maximum of the first and second in mode 4, or the maximum of the first and half the second in mode 0. The outer function remaps mode 5 to 4 before calling the helper.

This scalar is used for actual local motion: the update at `0x1403a4442` multiplies the direction vector by it; `0x1403a54e1` also uses it to adjust the movement limit. A named mount's observed speed and the exact packet order for a live mount summon still need a capture.
