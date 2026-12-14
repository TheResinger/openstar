---
opcode: 0x0355
name: UnitDestroy
direction: S2C
client_functions:
  read: FUN_14007c340
  dispatcher: 0x1403ed400
  handler: FUN_1403d98f0
  uses: FUN_1403d9590 (unit removal), FUN_1404550d0 (unit destructor), FUN_140369aa0 (CWorldProp unbind), FUN_1403790a0, FUN_140379330
status: derived
date: 2026-11-22
---

# 0x0355 UnitDestroy (S2C)

Removes a unit from the client's world `[code]`.

**Where in the flow:** in world — when a unit leaves visibility range, despawns, or logs out `[code]`.

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `unit_id` | world unit ID to remove (`+0x00`; unknown IDs are ignored) `[code]` |
| 1 | 1 | bool | `unknown_4` | play despawn sequence flag (`+0x04`): when `unit + 0x80 == 1` (`NonPlayer`) and `unknown_4 != 0`, `FUN_1403d98f0` sets `unit + 0x1350 = 1`, which causes destructor `FUN_1404550d0` (`0x1404552f5..0x1404553bf`) to trigger the model's despawn animation (`FUN_14046e5f0` on `unit + 0x16E8`) and override the default fade-out time (`GameFormula` `0x1E5`) with that sequence's duration (`seq + 0x14`) `[code]` |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `bool` = 1 bit; `f32` = 32 bits read with the
32-bit primitive and used as an IEEE float; nested `struct`s are in `_STRUCTS.md`. Offsets in the `unknown_<hex>` names are
the field's offset in the client's in-memory struct, which is how the codec addresses it.

## Behaviour

- `FUN_1403d9590` fires `UnitDestroyed`, clears the player's target (sending [0x0185](0x0185-TargetUnitChanged.md)) if `unit_id` was targeted, unregisters the unit from the world map, and destroys it (`FUN_1404550d0`) `[code]`.
- If `unit_id` is the local player, clears `world + 0x78`; if it is a controlled vehicle/unit distinct from the player, control reverts to the player unit `[code]`.
- **`CWorldProp` unbind side effect (`0x0262` `variant_f0` tag `1` doors/barriers)**: the client **never** auto-destroys a registered `CUnit` on distance (all 7 callers of `FUN_1403d9590` are `0x0355`, `0x08A5`, `PinataLoot` walkover `FUN_14045ef50`, `CUnit::~CUnit` child cleanup `FUN_1404550d0`, `0x021D` cinematic end `FUN_1405cae70`, `0x00AD` world change `FUN_1403b6de0`, and `CWorld::~CWorld` `FUN_1403e3350`). When `0x0355` destroys a unit with non-zero `unit + 0x1708` (`world_prop_guid`) and no fallback cinematic override (`unit + 0x1718 == 0 && unit + 0x1720 == 0`), `CUnit::~CUnit` (`FUN_1404550d0` at `0x140455b75..0x140455c30`) calls `CScene::vt[+0x140](scene, &unit->guid_1708, unit->aux_1710, 0)` (`FUN_140369aa0`), which zeroes `prop + 0x68 = 0`, invokes `FUN_1403790a0` (`prop->vt[+0x128](prop, 1)` -> **re-enables physics collision**), and invokes `FUN_1403791a0` -> `FUN_140379330` (**re-plays `prop + 0x16c = 0x45e` `AP_State0_Idle` = Closed**). Because `variant_f0`-bound `CWorldProp`s skip `CUnit` AOI opacity fade (`FUN_140459330` returns early when `unit + 0x16f0 == NULL`) and render out to `CScene`'s `640.0 m+` view distance (`0x140c42a10`), **never** send `0x0355` on normal `176 m` AOI exit for `variant_f0` doors: keep `Door` (`4`) / `DestructibleDoor` (`30`) units registered **instance-wide** in dungeons/raids/instances (and out to `>= 700–1024 m` in open world) in `state_enum = 4` ([0x093C](0x093C-UnitPostureStateUpdate.md)); see [doors-and-barriers.md](../rules/doors-and-barriers.md) `[code][table]`.

## Evidence

- Registry entry: opcode 853 (`struct_size = 8`, `read = FUN_14007c340`), from `FUN_14006c290` `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290`, `FUN_14007c340`, `FUN_1403ec6a0` at `0x1403ed400`, `FUN_1403d98f0`, `FUN_1403d9590`, `FUN_1404550d0`) matched the 33-bit (`32 + 1`) layout field-for-field and newly resolved `unknown_4` (`unit + 0x1350` despawn animation sequence in `FUN_1404550d0`). Kept `status: derived` per standing rule because `unknown_4` was newly resolved on this pass.
