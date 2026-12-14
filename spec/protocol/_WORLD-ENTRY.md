# World entry: from 0x00AD to a player that stands in the world and can move

Derived 2026-11-13 from the client binary: the load state machine `FUN_1403e8000`,
the world dispatcher cases, and the senders of the world send helper. Capture verification is pending for all of it.

Status marks: **derived** = spec file with a complete field table; **partial** = spec exists, layout incomplete; **unknown** = not derived.

## What the client waits for

The client keeps seven load flags at world+0x7B48. `GameLib.IsCharacterLoaded()` is `flags == 0x7F`, and the world tick
(`FUN_1403e85d0`) only runs its in-world branch at 0x7F. `FUN_1403e70d0` (start of a world load) clears them.

| flag | set by | needs from the server |
|---|---|---|
| 0x01 | `FUN_1403e8000`: the world object reports ready (vtable +0x98) | nothing after 0x00AD |
| 0x02 | `FUN_1403e8000`: local player unit exists (world+0x78) and has its model object (unit+0x16E8) | 0x0262 for the player's unit, then 0x019B |
| 0x04 | `FUN_1403e8000`: for `World.tbl` `type` 2 (housing neighbourhood / community maps), 5 (housing sky plots), 7 (warplot sky map) and 8 (warplot map) the residence list of the residence manager (DAT_140c7dfb0, vector at DAT_140c7dfc0) must be non-empty and `FUN_1405b19b0()` 0; other types pass at once | for those four types: **0x04DF** (the residence list) and **0x04E1** (each residence's plots, plot 0 built: state 4). Layouts are now in [0x04DF](0x04DF-HousingResidenceRecords.md), [0x04E1](0x04E1-HousingPlotRecords.md) and [0x04DE](0x04DE-HousingDecorRecords.md); see below |
| 0x08 | `FUN_1403e8000`: `FUN_1406095e0` on the target-reticle manager at world+0x73F8: its 13 reticle, 13 bracket and 9 health-bar models (`UI\Interface\Targeting\*.m3`) have finished loading from the client's own archive | **nothing**: no message feeds it |
| 0x10 | `FUN_1403e8000`: world ready, **world+0x6420 != 0**, terrain ready (vtable +0xA0), pending loaders done; the client then sends **0x00F2** | **0x00F1** (sets world+0x6420) |
| 0x20 | handler of **0x0061** | 0x0061, in answer to 0x00F2 |
| 0x40 | handler of 0x0061 when no entry cinematic is pending, else the cinematic manager `FUN_1405cc090` when it ends | nothing more |

## Sequence

All S2C frames from step 2 on are world-state frames (bare or inside 0x03DC); all C2S frames are `0x0244{0x038C{frame}}` with
selector 3 (`FUN_1403f4900`).

| # | dir | opcode | status | what it does / what the client needs |
|---|---|---|---|---|
| 1 | C2S | 0x07DD CharacterSelect | derived | on the character-screen state |
| 2 | S2C | 0x00AD WorldEntryPrepare | derived (two of its five floats unnamed) | world id + position. The client clears the load flags, starts loading that world, and from here uses the world dispatcher on the same connection |
| 3 | S2C | 0x0262 RegisterWorldUnit (the player's own unit) | **partial** (kind-20 player body and nested layouts documented; minimal model-ready values not capture-verified) | creates the unit object. Its 5-bit-counted `entries_98` is a list of [EntityCommand](_STRUCTS.md#entitycommand): **must** include `SetPosition(dest, blend = 0)` matching `0x00AD` (plus `SetMode(0)`, `SetState(0x101)`, zero pitch, and no stale `SetPlatform` when transferring from water); see [map-transfers.md](../rules/map-transfers.md) |
| 4 | S2C | 0x019B AssignLocalPlayer | derived | world+0x78 = that unit, controlled unit (world+0x6490) = that unit, rebuilds `world+0x6D90` class stance manager (`+0x30 = 4` via `FUN_1403c9f30`), and **overwrites `world+0x7260` (3D terrain chunk-streaming focal point) with `player+0x11e0`**. Needs step 3 first |
| 5 | S2C | 0x025E CharacterInitialize (+ 0x01A0, 0x019D, 0x019F) | derived layout, field meanings mostly unnamed | **Initial login ONLY (never re-send on in-world `0x00AD` or `0x063A`):** character data; sole emitter of Lua `CharacterCreated` (`ClassResources.lua` sets `self.xmlDoc = nil` on first `CharacterCreated` and crashes at `:646` if `0x025E` is sent twice!). `items[]` (`location == 4` -> `world+0xA90`) **must** include unlocked class active innate `Spell4Base.tbl` IDs alongside LAS abilities, followed by `0x019F StanceChanged` after step 4 so the `R` (`GCBar 2`) button displays its icon; see [ui-lifecycle.md](../rules/ui-lifecycle.md) |
| 6 | S2C | 0x00F1 WorldSettings | derived | difficulty, prime level, flags, **movement send interval**; sets world+0x6420. Any time after step 2; must come before the terrain finishes or the client waits |
| 7 | C2S | 0x00D5 ClientOptionFlags, 0x063B ClientOptionValue | derived (bit meanings unknown) | the client's immediate reply to step 6; a server may ignore both |
| 8 | S2C | 0x0636 SetControlledUnit {token, reset, unit_id = player} | derived | **gives the client control**. Needs step 4 first. The client starts its movement timer |
| 9 | C2S | 0x0635 ControlAck {token} | derived | immediate reply to step 8 |
| 10 | C2S | 0x0637 ClientUnitCommands | derived (6 of 30 command types named from client use, the rest layout-only) | first batch one send interval after step 8: `SetTime`, `SetPosition`. **It can arrive before step 11**: the timer does not wait for the load |
| 11 | C2S | 0x00F2 WorldLoaded {zone_id} | derived | sent once flags 0x01..0x08 are set and step 6 has arrived |
| 12 | S2C | 0x0061 WorldEntered | derived | empty. Flags reach 0x7F: loading screen off, `PlayerEnteredWorld`, input live |
| 13 | C2S | 0x0637 (periodic), 0x063A ZoneChanged | derived | the player moves; every `movement_send_interval_ms` while there is something to send |

Steps 6 and 8 have no order between them and can go anywhere after step 4 (step 6 even before step 3). If step 8 comes before
step 6 the timer runs at the built-in default of 125 ms (initial value of DAT_140c3a004) until the next arm.

Alternative for step 8: if 0x0636 names a unit the client does not know yet, the id is parked (world+0x6480) and control is taken
inside the 0x0262 handler when that unit is created. 0x0636 is still ignored entirely while no controlled unit exists, so for the
very first entry this does not remove the "after 0x019B" rule.

## While in the world

| dir | opcode | status | purpose |
|---|---|---|---|
| both | base ids 0 / 1 (Ping / Pong) | derived, see [_TRANSPORT-PING.md](_TRANSPORT-PING.md) | client pings every 500 ms and expects the echo; this is the only periodic client message besides 0x0637 |
| S2C | 0x0262 RegisterWorldUnit | partial | another unit appears |
| S2C | 0x0638 UnitCommands | derived | another unit moves (ignored for the unit the client controls) |
| S2C | 0x0355 UnitDestroy | derived | a unit disappears |
| S2C | 0x08A5 UnitDestroyedByEvent | derived layout, cause fields partly named | a unit disappears with a logged cause |
| S2C | 0x0639 ControlRevoked / 0x0636 | derived | server takes / returns movement control |
| S2C | 0x0634 MovementControlMode | derived layout, values unknown | optional |
| C2S | 0x0185 TargetUnitChanged | derived | target selection |
| C2S | 0x009A / 0x009B / 0x009D / 0x0096 / 0x0099 | derived (0x0096, 0x0099 purpose unknown) | spell cast requests |
| C2S | 0x0801 CancelCast | derived | stop a running cast |
| C2S | 0x0097 ActivateTarget, 0x0098 ActivateUnit | derived (0x0098 purpose unknown) | interact with a unit |
| C2S | 0x00DE Dash, 0x037E Emote, 0x00FB, 0x00FC | derived (0x00FB / 0x00FC meaning candidate only) | movement-related requests |
| C2S / S2C | 0x00BF LogoutRequest, 0x00C0 LogoutConfirm / 0x0092 LogoutUpdate | derived | logout countdown |
| S2C, then C2S | 0x0594 LeaveWorld, 0x07E0 CharacterListRequest | derived | the logout completes: back to the character screen on the same connection |
| S2C | spell, cooldown, buff, vitals, combat-state, death and combat-log messages | derived, see [_COMBAT.md](_COMBAT.md) | everything a fight needs |
| both | quest log, NPC dialog, vendors, items, loot, chat and system messages | derived, see [_QUESTING.md](_QUESTING.md) | 0x035F (the quest log) is sent once at entry; 0x01BC before zone chat works |
| S2C | 0x00AD in world (handler `FUN_1403b6de0`) | derived layout | change of world: destroys every unit (`FUN_1403d9590`), clears loot/PE/hazard managers **and wipes `world+0xAA8` (`AbilityBook`), `world+0xA90` (`location == 4` active abilities), `world+0x7D10`, `world+0x1588`, `world+0x10E8` and `world+0x1480` while preserving `CUIManager` (`world+0x7340`)**, swaps `CScene` (`FUN_1403e70d0`), pushes `CLoadScreen`, clears load flags (`world+0x7b48 = 0`) and `world+0x6420`, fires `ChangeWorld`; sequence restarts at step 3 (`0x00F1`, `0x0262`, `0x019B`, **`0x01A0` + `0x0111(location=4)` + `0x019F`**, `0x0636` must be sent again — **NEVER re-send `0x025E`**; see [map-transfers.md](../rules/map-transfers.md) and [ui-lifecycle.md](../rules/ui-lifecycle.md)) |

## Still unknown, and whether it blocks standing and moving

Blocking:
1. **0x0262 model-ready minimum:** the [registration spec](0x0262-RegisterWorldUnit.md)
   now documents the kind table, the kind-20 player body and the race/sex/class and common display/outfit paths.
   The unresolved part is a captured minimum for the player's model-ready flag 0x02, not the player wire layout.
   The saved kind-0 fixture audit confirms an accepted creature specimen and the explicit-display distinction;
   it does not prove the player minimum.
2. **0x025E content**: the layout is derived, but not which values a minimal valid character needs.
3. ~~Load flag 0x08~~ **closed by:** it waits only on local model files (the targeting reticle set built by
   `FUN_140609470`; constructor `FUN_140608670`, init `FUN_1406085e0` from world construction `FUN_1403e68f0`). No server message is
   missing from the sequence above.

Not blocking, but open:
4. Load flag 0x04, **answered by:** the list is the residence vector of `Game.Residence`'s manager. S2C 0x04DF fills it
   (handler `FUN_1404ba930` -> `FUN_1405b0f50`: u32 count + 0xB0-byte residence records); S2C 0x04E1 fills a residence's plots
   (handler `FUN_1404baf60`: 14-bit realm, u64 residence id, u32 count, 0x50-byte plot records, 3-bit build state at record+0x40).
   `FUN_1405b19b0` reports not ready while any listed residence has no plots, has plot 0 in state 0, has a plot in a state other
   than 0, 4 or 5, or has residence+0x1F4 non-zero (written only by 0x04DE, the decor list; default 0, so 0x04DE is not required).
   0x053B updates one plot later. The field tables are now documented in [0x04DE](0x04DE-HousingDecorRecords.md),
   [0x04DF](0x04DF-HousingResidenceRecords.md), [0x04E1](0x04E1-HousingPlotRecords.md)
   and [0x053B](0x053B-HousingPlotPresentationUpdate.md). The final decor batch must clear +0x1F4;
   later plot batches must not exceed the original plot allocation. Open-world types skip the flag.
5. ~~The server replies to a cast~~ **derived by:** [_COMBAT.md](_COMBAT.md) (0x07FD / 0x07FC answer the request;
   `casting_id` comes from 0x07FD or 0x07FF). talking, quest and service units are not activated with
   0x0097 at all: the click sends C2S 0x07EA {unit, interaction type} and the server answers with 0x0357 (dialog) or 0x090B (vendor);
   0x0098 is the transmat click. See [_QUESTING.md](_QUESTING.md).
6. A cast "cancel by moving": the server-side path exists (0x07F9 with reason 34 `CasterMovement` has its own branch in the client's
   finish code). Whether the client also sends 0x0801 by itself when the player moves was not traced.
7. ~~How a logout completes~~ **derived by:** S2C [0x0594](0x0594-LeaveWorld.md) with `to_character_select` = 1. The
   client sends nothing when the 0x0092 countdown ends; on 0x0594 it installs the character-screen handler on the same connection and
   sends C2S [0x07E0](0x07E0-CharacterListRequest.md) (bare in 0x0244, no 0x038C). A socket close without 0x0594 shows "Network Error:
   Connection Closed", never the character screen.
8. The connection timeout at conn+0x31C (see `_TRANSPORT-PING.md`).
9. Command types 3 to 7, 9, 10, 12, 13, 15 to 23, 25, 26, 28, 29: wire layout derived, meaning not. A server that only relays
   player movement needs types 0, 1, 2, 8, 11, 14 plus whatever the per-frame update `FUN_1403a25c0` emits (its emission rules
   were not read: it may use 24 `SetState` and 27 `SetMode`, and the `Keys` forms).
10. 0x00D5 / 0x063B bit meanings; 0x00F1 flag bits 2 and 3.

## Evidence

- Load flags: InsGrep on `0x7b48]` lists every reader and writer (FUN_1403e8000, FUN_1403c74d0, FUN_1405cc090, FUN_1403e70d0,
  FUN_1403e85d0, FUN_14043ddb0, and the Lua function `IsCharacterLoaded` at 0x1406f6800).
- world+0x6420: written only by FUN_1403b67e0 (0x00F1 handler, = 1), FUN_1403b6de0 and FUN_1403e1400 (reset), and FUN_1403e8000
  itself (`= (world+0x7928 == 0)`, i.e. 1 only without a connection).
- Control: FUN_14057a450 (take control) is called from FUN_14057a630 (0x0636), FUN_1403d9760 (0x0262, parked id) and one site at
  0x1405b9155; unit+0xD50 gates FUN_14057a2c0, FUN_1405b3fc0 and FUN_14039eff0.
- No other world send happens during loading: of the 479 call sites of FUN_1403f4740 / FUN_1403f4900, the only one in the load path is 0x00F2 in FUN_1403e8000 (plus the queued name lookups
  0x0597 / 0x059C flushed by FUN_1403f8940 at the same moment).
