---
title: Static Map/Dungeon Props, Boss Barriers, Doors, and Collision Planes (Stormtalon's Lair World 382)
status: derived
date: 2026-11-22
client_functions:
  - FUN_140001ba0
  - FUN_14007c340
  - FUN_140096f30
  - FUN_140096fa0
  - FUN_140097540
  - FUN_1402cd310
  - FUN_1402cd410
  - FUN_1402cd7b0
  - FUN_1402df980
  - FUN_1402e3230
  - FUN_1402e33e0
  - FUN_1402e3b10
  - FUN_1403675c0
  - FUN_140367760
  - FUN_1403698f0
  - FUN_140369a00
  - FUN_140369aa0
  - FUN_1403757e0
  - FUN_140375b60
  - FUN_1403763a0
  - FUN_140376790
  - FUN_1403773f0
  - FUN_1403790a0
  - FUN_1403791a0
  - FUN_140379330
  - FUN_1403793c0
  - FUN_14037a120
  - FUN_14037a1d0
  - FUN_14037a2a0
  - FUN_14037a300
  - FUN_140395080
  - FUN_140395240
  - FUN_1403b6de0
  - FUN_1403d9590
  - FUN_1403d98f0
  - FUN_1403db050
  - FUN_1403e3350
  - FUN_1403e8000
  - FUN_14043ddb0
  - FUN_14043e900
  - FUN_14043e960
  - FUN_14043f0b0
  - FUN_14043f130
  - FUN_1404550d0
  - FUN_140456960
  - FUN_140458140
  - FUN_1404584b0
  - FUN_140458db0
  - FUN_140459330
  - FUN_14045bf30
  - FUN_14045ec90
  - FUN_140467f50
  - FUN_14046cdc0
  - FUN_14046e720
  - FUN_1405fa2d0
  - FUN_14064a4e0
  - FUN_14064a580
  - FUN_1406505d0
tables:
  - ClientEvent.tbl
  - ClientEventAction.tbl
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - GameFormula.tbl
  - ModelSequence.tbl
  - PublicEvent.tbl
  - PublicEventObjective.tbl
  - UnitProperty2.tbl
  - World.tbl
  - WorldLocation2.tbl
related_opcodes:
  - 0x0262
  - 0x093C
  - 0x0355
  - 0x08A5
  - 0x0228
  - 0x08AC
  - 0x088C
  - 0x0937
  - 0x0938
---

# Static Map/Dungeon Props, Boss Barriers, Doors, and Collision Planes (`WildStar64.exe` Build 16042)

This document specifies how the unmodified WildStar client loads, indexes, renders, and toggles physics collision on static `.area` (`pORP`) and `.dgn` (`DNGN`) world props bound to server `CUnit` instances via [0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md) `variant_f0` tag `1` and [0x093C UnitPostureStateUpdate](../protocol/0x093C-UnitPostureStateUpdate.md), together with the complete binary-derived asset and wire specification for **Stormtalon's Lair (`World 382`, `Map\EthnDunon`, `PublicEvent 145`)** boss force fields and collision planes.

---

## 1. Executive Summary: Why Blade-Wind's Red Hex Force Field Stays Up Unless Bound & Opened via `0x093C` `[code][table]`

1. **The Barrier Is a `.3.dgn` Child Prop With Built-In Visuals AND Physics Collision `[table]`**:
   - Blade-Wind the Invoker's (`e312`, `PublicEventObjective 312`, `WorldLocation2 12733`) southwest exit force field is **not** a standalone creature model and **not** an `.area` `pORP` prop. It is `.3.dgn` child record **`#1077` (`dgn_child_id = 5485` / `0x156d`)** inside parent `.area` dungeon prop **`area_prop_id = 49347` (`0x0000c0c3`, `STR_Micro_Earthrender_000_DGN_Stormtalon.dgn`, dressing `3`)**, placed at world `(-120.615, 5.818, 103.980)`, `scale = 1.6309`, `yaw = 64.5°` (`41.41 m` 3D / `37.62 m` XZ southwest of Blade-Wind).
   - Its model, `Art\Prop\Constructed\Walls\Generic\BossIndicator\PRP_Walls_Generic_BossIndicator_Hexagon_001.m3`, contains **both** the glowing red hexagon energy mesh and a built-in physics collision wall (`37.73 m` wide $\times$ `21.60 m` tall $\times$ `1.16 m` thick locally -> **`61.53 m` wide** across the southwest exit canyon after `scale = 1.6309`). Opening this single `.dgn` prop removes both the visible red hex barrier and the solid doorway blocker.
2. **Exact `0x0262` `variant_f0` Tag `1` Key (`0x00156d0000c0c3`, `0`) `[code][table]`**:
   - `CScene` (`*(world + 0x7248)`) registers every static `.area` and `.dgn` `CWorldProp` in hash table `scene + 0x1410` (`FUN_1403675c0`) under `{ u64 world_prop_guid, u32 prop_aux_id }`.
   - For `.dgn` child props (`FUN_140376790`), `world_prop_guid = (((u64)(dgn_child_id & 0x00ffffff)) << 32) | (u64)(u32)parent_area_prop_id` and `prop_aux_id = 0` (`AreaPropDesc::vt[+0x20] = 0x140001ba0`, `xor eax, eax; ret`). For Blade-Wind's barrier (`5485` inside `49347`), **`world_prop_guid = 0x00156d0000c0c3` (`23557895667907`)** and **`prop_aux_id = 0`**.
3. **Default Unbound State Is Closed (`0x45e`) + Collision Enabled `[code]`**:
   - Every `CWorldProp` initializes `prop + 0x16c = 0x45e` (`1118` = `AP_State0_Idle`, looping the visible red hex wall at `3333..6667 ms`) with physics collision **ON** (`prop + 0x168` bit `0x40` clear, `FUN_1403757e0`, `FUN_140376790`). If the server never binds a `Door` unit to `0x00156d0000c0c3`, the barrier stays visible and solid forever.
4. **Live Open Requires Keeping the `Door` Unit Registered Instance-Wide — Sending `0x0355 UnitDestroy` (Either on Boss Kill OR on `176 m` AOI Exit) Snaps the Barrier Closed Again! `[code][table]`**:
   - Bind `Creature2 35180` / `36078` (`unit_kind = 4` `Door`) via `0x0262` (`variant_f0` tag `1`, `entries_88` `stat_id = 12` = `3` Closed).
   - On boss death, **keep the `CUnit` registered** and broadcast **`0x093C { unit_id, state_enum = 4, visual_or_emote_id = 0 }`**. `FUN_14045bf30` + `FUN_14046cdc0` immediately calls `prop->vt[+0x128](prop, 0)` (**disabling physics collision**), plays the `3.333 s` dissolve animation `0x455` (`1109`), and loops the empty invisible frame `0x460` (`1120`).
   - **Never send `0x0355 UnitDestroy` when a player walks `>176 m` away from an opened door** (see §2.4, §3.4, §4.4): `0x0355` (`FUN_1403d98f0` -> `FUN_1403d9590` -> `FUN_1404550d0`) unbinds `prop` via `FUN_140369aa0(scene, &guid, aux_id, 0)`, which runs `FUN_1403790a0` (`prop->vt[+0x128](prop, 1)`) and `FUN_1403791a0` -> `FUN_140379330` (`prop + 0x16c = 0x45e`), **immediately restoring solid collision and redrawing the red hex barrier** while `.3.dgn` (`755.67 m` diagonal) remains visible out to `CScene`'s `640.0 m+` view distance (`0x140c42a10`). There is **no** unit-less prop-state packet or `0x0262`/`0x0355` persist flag; in dungeons/raids/instances, keep `Door` units registered **instance-wide** until world unload (`0x00AD`) `[code][table]`. `0x08AC` (`unit + 0x16f0 == NULL`) and `0x088C` (non-mortal mask `0x1042ce5d12`) are likewise no-ops `[code]`.
5. **The `.area` `Collision_Plane_Vertical_32x64_000.m3` Props (`6700480–6700577`) Are Out-of-Bounds Cliff / Ledge Blockers, NOT the Door `[table]`**:
   - In Build 16042 `EthnDunon.403f.area`, `6700480–6700577` (`12` planes; `6700474–6700479` do not exist in client map data) form a 7-plane northern cliff-rim wall (`z ≈ 153..170`, preventing players from jumping north off Blade-Wind's plateau straight into Aethros' sunken canyon) and 5 upper rock-ledge blockers (`6700576, 6700574, 6700577, 6700498, 6700507`) whose bottom edges (`y_min = -7.03 .. +6.27`) float **`5 to 24 m` above** the walkable southwest exit canyon floor (`y = -10.1 .. -18.1`). Leave all 12 untouched (solid).

---

## 2. Client `CScene` & `CWorldProp` Static-Prop Architecture `[code]`

### 2.1 `CScene` Prop Registry (`scene + 0x1410`) and `CWorldProp` Object Layout

`*(world + 0x7248)` points to `CScene` (vtable `0x140b65830`). Every static `.area` prop and streamed `.dgn` child prop with a non-zero ID is instantiated as a `0x520`-byte `CWorldProp` (`FUN_1403698f0` / `FUN_140395240` -> `FUN_1403757e0`, vtable `0x140b65ae0`) and inserted into the open-addressed hash table at `scene + 0x1410` (`FUN_1403675c0`, removed in `FUN_140375b60` -> `FUN_140367760`) `[code]`:

| `CWorldProp` Offset / Vtable Slot | Type / Function | Role (`WildStar64.exe`) |
|---|---|---|
| `prop + 0x30` | `CPropModelHolder*` | Model wrapper (`vtable 0x140b660c0`, allocated in `FUN_1403763a0` / `FUN_140376790`); `*(holder + 0x10)` is the loaded `IModel*`, returned by `CWorldProp::vt[+0x150]` (`FUN_14037a2a0` `GetModel`) `[code]`. |
| `prop + 0x58` | `u64 world_prop_guid` | Low 8 bytes of the 12-byte hash key in `scene + 0x1410` (`FUN_1403675c0`, `FUN_140369aa0`) `[code]`. |
| `prop + 0x60` | `u32 prop_aux_id` | High 4 bytes of the 12-byte hash key (`0` for all static `.area` and `.dgn` props; non-zero only on dynamic `WorldSocket` / housing plug descriptors) `[code]`. |
| `prop + 0x68` | `u32 bound_unit_id` | World `unit_id` currently bound to this `CWorldProp` (`0` when unbound; set by `FUN_1403675c0` / `FUN_140369aa0`) `[code]`. |
| `prop + 0x70..0xa0` | `f32` world transform | World position, scale, quaternion, and bounding box seeded from `.area` `pORP` or parent `.dgn` $\otimes$ `.N.dgn` child record (`FUN_140395080`, `FUN_1402cd410`, `FUN_1403772e0`) `[code]`. |
| `prop + 0x138` | `IPropDetail*` / physics | Optional `PropAdditionalDetail` / static collision state managed by `FUN_1403773f0` and `FUN_14037a1d0` `[code]`. |
| `prop + 0x168` | `u32 flags` | Bit `0x20` (`>> 5 & 1`, `0x14037a110`) = hidden (`vt+0x118 = FUN_14037a120` `SetVisible`: `visible != 0` clears `0x20`, `visible == 0` sets `0x20`); bit `0x40` (`>> 6 & 1`, `0x14037a1c0`) = **collision disabled** (`vt+0x128 = FUN_14037a1d0` `SetCollisionEnabled`: `enable == 0` sets `0x40` and removes the prop's physics collider; `enable != 0` clears `0x40` and re-enables physics collision) `[code]`. |
| `prop + 0x16c` | `u32 default_seq` | Unbound idle `ModelSequence` ID, initialized to **`0x45e` (`1118` = `AP_State0_Idle`)** at `0x1403759e1` in `FUN_1403757e0`. Across all of `.text`, **only** `0x1403759e1` (`FUN_1403757e0`) and static `PropAdditionalDetail` init `FUN_1403773f0` (`0x1403774cf..0x1403774f8`, fallback `0x45e`) ever write `prop + 0x16c`; server `CUnit` binding and `0x093C` state changes **never** modify `prop + 0x16c` `[code]`. |
| `CScene::vt[+0x138]` | `FUN_140369a00(scene, &guid, aux_id)` | Returns existing `u32 bound_unit_id` (`0` if none) for `(guid, aux_id)` in `scene + 0x1410` (used when chaining a `0x0228` cinematic actor onto an already-bound server prop) `[code]`. |
| `CScene::vt[+0x140]` | `FUN_140369aa0(scene, &guid, aux_id, unit_id)` | Binds (`unit_id != 0`) or unbinds (`unit_id == 0`) `(guid, aux_id)` in `scene + 0x1410` via callback `*(scene + 0x1438) = FUN_14043e900` (which sets `unit + 0x16f8 = prop` and `unit + 0x16e8 = prop->GetModel()`, leaving normal actor pointer **`unit + 0x16f0 == NULL`**). On unbind (`unit_id == 0`), runs **`FUN_1403790a0`** (`prop->vt[+0x128](prop, 1)` -> collision ON) and **`FUN_1403791a0` -> `FUN_140379330`** (restarts `prop + 0x16c = 0x45e`) `[code]`. |

### 2.2 Binary Layouts of `.area` `pORP` and `.dgn` `DNGN` Prop Records `[code][table]`

1. **`.area` `pORP` Chunk (`FUN_1402df980`, `FUN_1402e33e0`, `AreaPropDesc` vtable `0x140b63160`) `[code]`**:
   - Payload begins with `u32 count` (`+0x00`), followed at `+0x04` by `count` records of `0x68` (`104`) bytes, followed by a UTF-16LE string pool whose byte offsets (`+0x14`, `+0x18`) are measured **from the start of the `pORP` payload (`&count`)** (`FUN_1402e33e0` adds `(byte*)chunk_payload`):
     - `rec + 0x00`: `u32 flags_00` (`vt+0x010`)
     - `rec + 0x10`: `u32 prop_type` (`0` = `.m3` model, `3` = `.dgn` dungeon micro-structure; `vt+0x028`)
     - `rec + 0x14`: `u32 path_byte_offset` (UTF-16LE asset path)
     - `rec + 0x1c`: `f32 scale` (`vt+0x080`)
     - `rec + 0x20..0x2c`: `f32 quat[4]` `(qx, qy, qz, qw)` (`vt+0x090`)
     - `rec + 0x30..0x38`: `f32 pos[3]` `(x, y, z)` (`vt+0x0a0`)
     - `rec + 0x5c`: **`u32 area_prop_id`** (`AreaPropDesc::vt[+0xd8] = 0x1402e3b10`: `mov rax, [rcx+0x20]; mov eax, [rax+0x5c]; ret`)
     - `rec + 0x60`: `u32 dgn_dressing_id` (`vt+0x040` / `vt+0x158 = 0x1402e3ba0`; selects `.N.dgn` subfile when `prop_type == 3`)
2. **`.dgn` Base File & `.N.dgn` Dressing Subfile (`CDgnInstance` vtable `0x140b628d0`, `FUN_1402cd310..1402cd870`, `FUN_140395080`, `FUN_140395240`) `[code][table]`**:
   - Each `<Name>.<dressing>.dgn` subfile starts with a **`0x30`-byte (`48`-byte) header**:
     `{ u64 dressing_id, u64 prop_count, u64 runtime_arr_ptr, u64 extra_count, u64 extra_offset, u64 runtime_extra_ptr }`.
   - Immediately at **`+0x30`** sits `prop_count` child records of **`0x80` (`128`) bytes**, followed at `0x30 + prop_count * 0x80` by the UTF-16LE model-path string pool:
     - `child + 0x00`: **`u32 dgn_child_id`** (`CDgnInstance::vt[+0x170] = FUN_1402cd7b0`)
     - `child + 0x08`: `u32` path length with its NUL; `child + 0x10`: `u64` byte offset of the path from `0x30 + prop_count * 0x80` (the whole layout: [structure-dgn.md](structure-dgn.md) §2)
     - `child + 0x30`: `f32 scale`
     - `child + 0x40..0x48`: `f32 local_pos[3]` `(x, y, z)` (`CDgnInstance::vt[+0x158] = FUN_1402cd410`)
     - `child + 0x50..0x5c`: `f32 local_quat[4]` `(qx, qy, qz, qw)`

### 2.3 Exact `(world_prop_guid, prop_aux_id)` Formula for `0x0262` `variant_f0` Tag `1` `[code]`

- **Proof that `prop_aux_id == 0` for all static `.area` and `.dgn` props**:
  - In `FUN_1403763a0` (`.area` prop init), `prop_aux_id` (`prop + 0x60`) is computed only if `desc->vt[+0x20](desc)` returns non-NULL. On `AreaPropDesc` (`0x140b63160`, installed by `FUN_1402e3230`), slot `vt+0x20` is `0x140001ba0` (`33 c0 c3` = `xor eax, eax; ret`), which unconditionally returns `0`.
  - In `FUN_140376790` (`.dgn` child prop init, called by `FUN_140395240`), `childProp->prop_aux_id` (`+0x60`) is copied directly from `parentDgnProp->prop_aux_id` (`0`).
- **Top-level `.area` `pORP` prop (`FUN_1403763a0` + `0x1402e3b10`)**:
  $$\text{world\_prop\_guid} = \text{uint64}(\text{area\_prop\_id}), \qquad \text{prop\_aux\_id} = 0$$
- **`.dgn` child prop (`FUN_140395240` -> `FUN_1402cd7b0` -> `FUN_140376790`, when `dgn_child_id != 0`)**:
  $$\text{world\_prop\_guid} = \bigl((\text{uint64}(\text{dgn\_child\_id}) \mathbin{\&} \text{0x00ffffff}) \ll 32\bigr) \;\mathbin{|}\; \text{uint64}(\text{parent\_area\_prop\_id}), \qquad \text{prop\_aux\_id} = 0$$
  *(Mask `0x00ffffffffffffffULL`: low 32 bits = parent `.dgn`'s `.area` `area_prop_id`; bits `32..55` = 24-bit `dgn_child_id`; bits `56..63` = `0x00`.)*

**Checked `[table]`**: all 122 different bindings the test server sent in the runs logged (the Novice's opening and worlds after it)
name a prop by record `+0x5c` (not by the id at `+0x00`), and the unit stands exactly where the prop does. The unit's own
display is often another model than the prop's: the ship at the Aurins' landing (`Creature2` 48242, display 29364) is bound
to `Cine_EverstarGrove_AurinArrival_collision.m3`, which shows nothing, so no ship stands there; the circuits of the ice cave
all have the display of one piece and are bound to five different ones.

### 2.4 `CScene` (`scene + 0x1410`) Pre-Registration, Chunk Re-Streaming, and Unbind State Machine `[code]`

Each entry in `scene + 0x1410` (keyed by 12-byte `{ u64 world_prop_guid, u32 prop_aux_id }`) stores a **two-part value `{ u32 bound_unit_id, CWorldProp* prop }`**. Tracing all three mutators (`FUN_140369aa0`, `FUN_1403675c0`, `FUN_140367760`) proves the client is explicitly designed so `variant_f0`-bound `Door` `CUnit`s can stay registered **map-wide / instance-wide** before, during, and after `.area`/`.dgn` chunk streaming — and **only** revert to Closed when the `CUnit` itself is destroyed `[code]`:

1. **`0x0262` Arrives BEFORE the `.area`/`.dgn` Prop Streams In (`FUN_140369aa0` with `unit_id != 0`, `prop == NULL`) `[code]`**:
   - `FUN_140456960` (`0x140457dad..0x140457e92`) calls `CScene::vt[+0x140](scene, &unit->guid_1708, unit->aux_1710, unit->unit_id)` (`FUN_140369aa0`).
   - When `(guid, aux_id)` is not yet in `scene + 0x1410`, `FUN_140369aa0` inserts **`{ bound_unit_id = unit_id, prop = NULL }`** (`unit + 0x16f8` remains `NULL` until the chunk streams in; `CWorld_LoadGate` `FUN_1403e8000` only checks `localPlayer + 0x16e8`, so pre-registered off-chunk door units never stall world loading).
2. **`.area`/`.dgn` Prop Streams IN While `bound_unit_id != 0` (`FUN_1403675c0`) `[code]`**:
   - When `CScene` instantiates `prop` (`FUN_14038f600` / `FUN_140395240` -> `FUN_1403675c0`), `FUN_1403675c0` looks up `(prop->guid_58, prop->aux_60)` in `scene + 0x1410`.
   - Finding `bound_unit_id != 0`, it updates the entry to **`{ bound_unit_id, prop }`**, sets `*(uint32_t *)(prop + 0x68) = bound_unit_id`, and immediately invokes `(*(scene + 0x1438))(bound_unit_id, prop, world)` (`FUN_14043e900`), attaching `unit + 0x16f8 = prop` and `unit + 0x16e8 = prop->GetModel()` (`FUN_140467f50` -> `FUN_14046cdc0`). If `unit + 0x1b8 == 4` (`Open`), `FUN_14046cdc0` disables collision (`prop->vt[+0x128](prop, 0)`) and plays `0x460` (`AP_State1_Idle`) **on the very first frame** without ever flashing the red barrier.
3. **`.area`/`.dgn` Prop Streams OUT While `CUnit` Stays Registered (`FUN_140375b60` -> `FUN_140367760`) `[code]`**:
   - When `CWorldProp::~CWorldProp` (`FUN_140375b60` at `0x140375dd4`) calls `FUN_140367760(scene, prop)` because the player moved beyond chunk streaming range, `FUN_140367760` checks `bound_unit_id`:
     - If `bound_unit_id == 0`, it erases the hash entry completely.
     - If **`bound_unit_id != 0`**, it calls `FUN_14043e900(bound_unit_id, NULL, world)` (detaching `unit + 0x16f8 = NULL`) and **preserves `{ bound_unit_id, prop = NULL }` in `scene + 0x1410`**! If the player later walks back into range, step 2 (`FUN_1403675c0`) automatically re-binds the newly streamed `CWorldProp` to the still-registered `Door` `CUnit` in its `Open` (`4`) state.
4. **Bound `Door` `CUnit` Is Destroyed (`0x0355 UnitDestroy` -> `FUN_1403d98f0` -> `FUN_1403d9590` -> `FUN_1404550d0`) `[code]`**:
   - In `CUnit::~CUnit` (`FUN_1404550d0` at `0x140455b75..0x140455c30`), when `*(uint64_t *)(unit + 0x1708) != 0` and no fallback unit sits on the `0x0228` cinematic override chain (`unit + 0x1718 == 0 && unit + 0x1720 == 0`), the destructor resets prop highlight/tint (`vt[+0xe8]`, `vt[+0xd8]`) and calls `CScene::vt[+0x140](scene, &unit->guid_1708, unit->aux_1710, 0)` = **`FUN_140369aa0(scene, &guid, aux_id, 0)`**:
     - If `prop == NULL` (chunk currently unloaded), `FUN_140369aa0` erases `{ bound_unit_id, NULL }` from `scene + 0x1410` (so if the chunk streams back in later without a new `0x0262`, it spawns unbound = Closed `0x45e` + collision ON).
     - If **`prop != NULL`** (chunk still loaded in `CScene` — as in Stormtalon's Lair when walking `>176 m` away while `.3.dgn` `49347` remains rendered out to `640 m+`), `FUN_140369aa0` (`0x140369bc0..0x140369cd5`) executes in order:
       1. `FUN_14043e900(old_unit_id, NULL, world)` -> clears `unit + 0x16f8 = NULL`.
       2. **`FUN_1403790a0(prop)`** (`0x140369bde` / `0x140369c95`) -> strips `CUnit` model callbacks and calls **`prop->vt[+0x128](prop, 1)` (`FUN_14037a1d0` `SetCollisionEnabled(1)`)**, clearing `prop + 0x168` bit `0x40` and **re-enabling solid physics collision**.
       3. `FUN_14043e960(prop, 3, world)` -> checks client-local `ClientEvent.tbl` (`0` rows in `World 382`).
       4. **`FUN_1403791a0(prop)` -> `FUN_140379330(prop, 0)`** (`0x140369c0d` / `0x140369cc2`) -> reads **`*(uint32_t *)(prop + 0x16c)` (`0x45e` = `AP_State0_Idle`)**, calls `FUN_1403793c0` -> `IModel::vt[+0x248]` on track `0` (**redrawing the looping red hex barrier**), and calls `prop->vt[+0x130](prop, 0x45e)` (`FUN_14037a300`).
       5. Zeroes `*(uint32_t *)(prop + 0x68) = 0` and writes `{ bound_unit_id = 0, prop = prop }` back into `scene + 0x1410`.

---

## 3. `.m3` Barrier Sequences, `Door` Collision Logic & Why Other Approaches Fail `[code][table]`

### 3.1 `.m3` Animation Sequences on Boss Hex Barriers & Forcefields `[code][table]`

Both `PRP_Walls_Generic_BossIndicator_Hexagon_001.m3` (all 4 STL `.3.dgn` boss barriers) and `PRP_Door_Generic_Forcefield_Red_Emissive_000.m3` (`Creature2 75729`) share the standard WildStar 5-sequence `AP_State0` / `AP_State1` door rig (`FUN_14046e720`, `ModelSequence.tbl`):

| `ModelSequence` ID | Name | `.m3` Timeline (`ms`) | Flags | Trigger (`unit + 0x1bc -> unit + 0x1b8`) | Visual & Physics State on `Door` (`4`) / `DestructibleDoor` (`30`) |
|---:|---|---|---|---:|---|
| `0x096` (`150`) | `Stand` | `3333 .. 6667` | Loop | `posture == 0` (default `CUnit` ctor) | **VISIBLE red barrier** (identical timeline to `0x45e`!), while `posture == 3` is `false` `[code][table]`. |
| `0x45e` (`1118`) | `AP_State0_Idle` | `3333 .. 6667` | Loop | Unbound `CWorldProp` (`+0x16c`) OR `posture = 3 -> 3` | **CLOSED / LOCKED**: loops visible red barrier; **`CWorldProp` collision ON** `[code][table]`. |
| `0x458` (`1112`) | `AP_State1_To_State0` | `0 .. 2000` (`2.0 s`) | One-shot -> `0x45e` | Live transition `4 -> 3` (`0x093C` `state_enum = 3`) | **CLOSING**: `2.0 s` barrier power-up -> `0x45e`; **collision ON immediately** `[code][table]`. |
| `0x455` (`1109`) | `AP_State0_To_State1` | `10000 .. 13333` (`3.333 s`) | One-shot -> `0x460` | Live transition `3 -> 4` (`0x093C` `state_enum = 4`) | **OPENING**: `3.333 s` hex dissolve -> `0x460`; **collision OFF immediately** `[code][table]`. |
| `0x460` (`1120`) | `AP_State1_Idle` | `13333 .. 13333` (`0 ms`) | Loop | Spawn `posture = 4 -> 4` OR after `0x455` | **OPEN**: loops single empty invisible frame (`13333 ms`); **collision OFF** `[code][table]`. |

The whole choice of a standing unit's sequence by posture (`FUN_14046e720`, jump table `0x14046ec88`), for any unit, not
doors alone. A sequence the player's progress holds the unit in (`+0x35d0`, `Creature2.modelSequenceIdAnimationPriority00..04`)
comes before all of it `[code]`:

| Posture (`+0x1b8`) | Rests in | Coming from (`+0x1bc`), it first plays |
|---:|---|---|
| 0, 12 | its mode's stand (150, 151, 5642) | 1: 1468, 2: 627, 6: 473, 10: 821 (posture 0 only) |
| 1 | 1467 | 0: 1469, 2: 1471 |
| 2 | 625 | 0: 626, 1: 1470 |
| 3 | 1118 | 4: 1112, 5: 1115, 11: 6672 |
| 4 | 1120 | 3: 1109, 5: 1116, 11: 6673 |
| 5 | 1122 | 3: 1110, 4: 1113, 11: 6674 |
| 6 | 472 | 0: 471 |
| 7 | the emote's (`+0x1cc`) | by `EmoteSequenceTransition` |
| 8 | 1664 | |
| 9 | 1213 | |
| 10 | 822 | 0, 7: 819 |
| 11 | 6670 | 3: 6667, 4: 6668, 5: 6669 |
| 13 | the taxi's | |

The four states 1118, 1120, 1122 and 6670 go round for as long as they last, whatever the model's own loop bit says; they
are the only rows of `ModelSequence.tbl` with `flag` bit 0x4. **PROVISIONAL**: what reads that bit was not found. The
screens of the Novice's docking bay (`PRP_DestinationScreen_*`, posture 11) show it: their picture opens and closes within
the 5 s of 6670, which has no loop bit, and stays up in the real client `[capture]`. A sequence can also be one frame
long and is then held: the sim-mines of the same opening (`Creature2` 73463, 73667, 73668) are held in 1120, 0 ms, and lie
still, where their 150 drifts `[table][capture]`.

### 3.2 `FUN_14046cdc0` Per-Frame Collision Gate & Lua `Door` Predicates `[code]`

In `CUnit` animation/state update `FUN_14046cdc0`, when `unit + 0x16f8 != NULL` (`variant_f0`-bound `CWorldProp*`) and `unit_kind` is **`4` (`Door`)** or **`30` (`DestructibleDoor`, `0x1e`)**, the client executes:
```c
// FUN_14046cdc0:
prop->vt[+0x128](prop, *(uint32_t *)(unit + 0x1b8) == 3); // FUN_14037a1d0: collision ON iff posture == 3!
```
All three stock Lua `Door` / `DestructibleDoor` bindings (`FUN_14064a4e0`, `FUN_14064a580`, `FUN_1406505d0`) test the exact same invariant (`*(uint32_t *)(unit + 0x1b8) == 3` = Closed/Intact; `!= 3` = Open).

> **Note on Client-Local `ClientEventAction` Props (`actionType == 7`, `FUN_14043e960` / `FUN_14043f0b0`) `[code][table]`:** While `ClientEventAction.tbl` supports client-local `.area` prop state overrides (`states 3, 4, 5, 11`), Build 16042 `ClientEvent.tbl` contains **zero rows** for `World 382` (`Stormtalon's Lair`). All dungeon boss barriers in `World 382` are 100% server-controlled via `0x0262` + `0x093C`.

### 3.3 Why Every Other Server Approach Fails `[code]`

| Attempted Server Action | Exact Client Code Path (`WildStar64.exe`) | Result in Client |
|---|---|---|
| **Do not spawn a `Door` unit, or spawn `Creature2 35180` with `variant_f0` tag `0`** | `Creature2 35180` resolves `CDI 21780` (`InvisibleMan.m3`) as a normal actor (`unit + 0x16f0`), never calling `CScene::vt[+0x140]` (`FUN_140369aa0`). | `.3.dgn` prop `5485` stays unbound in `scene + 0x1410`, looping `prop + 0x16c = 0x45e` (red hex visible) with collision ON forever `[code][table]`. |
| **Bind `variant_f0` tag `1`, but leave default `posture = 0` (`Stand`)** | `CUnit` ctor zeroes `unit + 0x1b8 = 0`. `FUN_14046e720` selects `ModelSequence 0x096` (`Stand`, `3333..6667 ms`). | `0x096` plays the **exact same visible red hex loop** (`3333..6667 ms`) as Closed `0x45e`, so the red wall never disappears `[code][table]`. |
| **Send `0x08AC UnitVisibility { hidden = 1 }` (or `unit_flags_80 & 0x20`)** | `FUN_140459330` checks `if (*(uint64_t *)(unit + 0x16f0) == 0) return 0;` **before** reading `unit + 0x214`. | Because `variant_f0`-bound units store their prop in `unit + 0x16f8` and leave `unit + 0x16f0 == NULL`, **`0x08AC` is a complete no-op** (neither hides the barrier nor disables collision) `[code]`. |
| **Send `0x088C UnitDeathState { dead = 1 }` or `0x0937` (`health = 0, dead_at_zero = 1`)** | `FUN_14045ec90` tests `(0x1042ce5d12ULL >> unit_kind) & 1` (bits `1, 4, 8, 10..12, 14, 17..19, 22, 23, 25, 30, 36`). | Bit `4` (`Door`) and bit `30` (`DestructibleDoor`) are non-mortal: death transitions are ignored `[code]`. |
| **Send `0x0355 UnitDestroy` when the boss dies — OR when the player walks `>176 m` away (normal creature AOI exit)** | `0x0355` (`FUN_1403d98f0` -> `FUN_1403d9590`) invokes `CUnit::~CUnit` (`FUN_1404550d0`), which calls `CScene::vt[+0x140](scene, &guid, aux, 0)` (`FUN_140369aa0`), running **`FUN_1403790a0`** (`prop->vt[+0x128](prop, 1)`) and **`FUN_1403791a0` -> `FUN_140379330`** (`0x45e`). | **Immediately snaps physics collision BACK ON and redraws the red hex barrier (`0x45e`)!** Because `.3.dgn` (`755.67 m` XZ diagonal) stays rendered out to `CScene`'s `640.0 m+` view distance (`0x140c42a10`), destroying a door unit at `176 m` visibly shuts the barrier across the dungeon `[code][table]`. |

### 3.4 Why No Unit-Less Prop-State Packet, Persist Flag, or World-Prop Table Exists `[code][table]`

Exhaustive audit of `WildStar64.exe` confirms the server **cannot** leave a `.dgn` or `.area` `CWorldProp` open with disabled collision after destroying its bound `CUnit`:

1. **Zero S2C Prop-State Opcodes Outside `CUnit` Binding `[code]`**:
   - Across all 315 world-dispatcher cases (`FUN_1403ec6a0`) and all 128 `.text` instructions referencing `world + 0x7248` (`CScene*`), **no** S2C packet looks up `scene + 0x1410`, writes `CWorldProp + 0x16c` (`default_seq`), or calls `CWorldProp::vt[+0x118]` (`SetVisible`) / `vt[+0x128]` (`SetCollisionEnabled`) directly. The **only** server path to `scene + 0x1410` is `0x0262.variant_f0` tag `1` (plus client-cinematic [0x0228 CinematicActor](../protocol/0x0228-CinematicActor.md), which likewise spawns a temporary `0x40000000` `CUnit` onto `unit + 0x1718/+0x1720`).
   - All 7 callers of `CWorld::RemoveUnit` (`FUN_1403d9590`) are: `FUN_1403d98f0` ([0x0355 UnitDestroy](../protocol/0x0355-UnitDestroy.md); note `0x0356` is `DialogOpened`, unrelated), `FUN_1403db050` ([0x08A5 UnitDestroyedByEvent](../protocol/0x08A5-UnitDestroyedByEvent.md), pinata/vacuum loot pickup), `FUN_14045ef50` (`PinataLoot` walkover), `FUN_1404550d0` (`CUnit::~CUnit` owned child array `unit + 0x3618`), `FUN_1405cae70` (`0x021D` cinematic end), `FUN_1403b6de0` (`0x00AD` world change), and `FUN_1403e3350` (`CWorld::~CWorld`). **The client never auto-destroys a registered `CUnit` on distance** `[code]`.
2. **`world + 0x7308` (`AreaProp` State Map) Is Client-Table-Only, Cannot Key `.dgn` Children, and Never Toggles Collision `[code][table]`**:
   - `CWorld` maintains a small `u32 area_prop_id -> u32 state` map at `world + 0x7308` (`FUN_14043e960`, `FUN_14043f0b0`, `FUN_14043f130`).
   - The **sole** writer `FUN_14043f0b0` is called exclusively by `FUN_1405fa2d0` (`ClientEventAction.tbl` `actionType == 7` from client-evaluated `ClientEvent.tbl` prerequisites; no S2C opcode writes `world + 0x7308`, and `ClientEvent.tbl` has `0` rows for `World 382`) `[code][table]`.
   - Even in open-world zones with `ClientEvent.tbl` rows, `FUN_14043e960` keys `world + 0x7308` by 32-bit `AreaPropDesc::vt[+0xd8]` (`area_prop_id` — incapable of distinguishing `.dgn` child props sharing parent `49347`), and `FUN_14043f130` only plays `0x45e`/`0x460` visuals without **ever** calling `CWorldProp::vt[+0x128]` (`SetCollisionEnabled`) `[code]`.
3. **Zero "Persist / Leave Prop Open" Flags in `0x0262` or `0x0355` `[code]`**:
   - Every bit of `0x0262.unit_flags_80` (`FUN_140456960`) is traced:
     - `0x01` (`unit + 0x2a8`): one-shot spawn/birth animation (`0x536`/`0x452`) on `unit + 0x16f0` (`FUN_140467f50` at `0x14046888c`, cleared at `0x140468d5d`).
     - `0x02`: zeroes `0x0638` clock-estimator sample count (`*(uint32_t *)(unit + 0xd5c) = 0`, `FUN_1404586e0` at `0x140458793`).
     - `0x04` (`unit + 0x36d4`): enables vendor interaction.
     - `0x08`: unread by `FUN_140456960`.
     - `0x10`: initial stealth (`FUN_14047dcf0`).
     - `0x20` (`unit + 0x214`): forced-hidden opacity flag (`FUN_140459330`, skipped when `unit + 0x16f0 == NULL`).
     - `0x40` (`unit + 0x1b0`): skips `1000 ms` spawn fade-in (`actor->vt[+0x170](actor, 0)` in `FUN_140467f50` at `0x14046887b`, only when `unit + 0x16f0 != NULL`).
     - `0x80` (`unit + 0x1b1`): skips `1000 ms` (`GameFormula 485`) despawn fade-out (`actor->vt[+0x178](actor, 0)` in `FUN_1404550d0` at `0x1404552e1`, only on `unit + 0x16f0`; **does not skip `0x140455b75` `CWorldProp` unbind**).
   - Likewise, `entries_88` (`FUN_140458140`), `entries_a8` (`UnitProperty2` `0..196`, `FUN_1404584b0`), `entries_b8` (`Visual16` item displays, `FUN_140458db0`), `variant_e8`, `variant_108`, and `0x0355.unknown_4` (`unit + 0x1350`, `NonPlayer` despawn animation) contain no prop-persistence flag; `CUnit::~CUnit` (`0x140455b75`) **unconditionally** unbinds `unit + 0x1708` `[code]`.

---

## 4. Normative S2C Wire Contract for Doors & Boss Barriers `[code]`

### 4.1 Recipe A — Spawn Barrier Closed / Locked (`0x0262 RegisterWorldUnit`) `[code]`

Use when spawning a boss exit barrier that starts locked (e.g. Blade-Wind `35180` / `5485` or Aethros East Exit `36078` / `5508`), or when a late-joining player enters AOI during an active encounter pull:

- **`unit_id`**: fresh non-zero server unit ID (keep this `unit_id` alive across the boss kill so it can hold `posture = 4`!).
- **`unit_kind`**: **`4`** (`Door`, `FUN_140080d30` -> `18`-bit `creature_record_id`).
- **`kind_body_08.creature_record_id`**: `35180` (`e312`), `40735` (`e313` entrance), `36078` (`e313` exit), or `36079` (`e314`).
- **`unit_flags_80`**: `0x02` (recommended on timeless static props so `unit + 0xd5c` clock estimator stays zeroed) or `0x00`.
- **`entries_88`**: include **`{ stat_id = 12 (0x0c), tag = 0, u32 value = 3 }`** (`FUN_140458140` sets `unit + 0x1b8 = unit + 0x1bc = 3` -> loops `0x45e` visible with collision **ON**). Optional: `{ stat_id = 10, tag = 0, value = 20 }` (level).
- **`spawn_server_time_ms`**: current `server_tick_ms`.
- **`entries_98`**: `SetTime(spawn_server_time_ms)` (`type 0`) + `SetPosition(prop_world_pos, blend = 0)` (`type 2`). *(Note: `FUN_1405b5070` pushes `unit`'s computed transform only to `unit + 0x16f0`, never overwriting `unit + 0x16f8`'s `.dgn`/`.area` matrix, so `prop_world_pos` in `entries_98` only needs to match the barrier's world position for `unit + 0x11e0` AOI/distance queries `[code]`.)*
- **`faction_id` / `initial_faction_id`**: `219` (`Neutral`, matching `Creature2.faction2Id`).
- **`variant_f0`**: **tag `1`**, **`{ world_prop_guid = <u64>, prop_aux_id = 0 }`**.
- **`display_info_id`**: `21780` (or `0`; `FUN_140456960` skips `FUN_1404674c0` when `unit + 0x1708 != 0`).

### 4.2 Recipe B — Open Barrier Live on Boss Kill or Wipe (`0x093C UnitPostureStateUpdate`) `[code]`

When the boss dies (or an encounter wipes and re-opens its entrance barrier):

1. **Keep the `Door` `CUnit` registered** (do **NOT** send `0x0355` on boss death **or** when players later walk `>176 m` away inside the instance!).
2. Broadcast **[0x093C UnitPostureStateUpdate](../protocol/0x093C-UnitPostureStateUpdate.md)** to all players for whom the `Door` unit is registered (in dungeons/raids/instances, **all players in the instance**):
   ```text
   unit_id            = <door_unit_id>   (u32)
   state_enum         = 4                (4 bits: AP_State1 = Open)
   visual_or_emote_id = 0                (14 bits)
   ```
   `FUN_14045bf30` sets `unit + 0x1bc = 3, unit + 0x1b8 = 4`; `FUN_14046cdc0` immediately disables `CWorldProp` physics collision (`vt[+0x128](prop, 0)`), plays the `3.333 s` hex dissolve `0x455` (`1109`), and loops the invisible empty frame `0x460` (`1120`) `[code]`.
3. **Do NOT send [0x0355 UnitDestroy](../protocol/0x0355-UnitDestroy.md) when a player leaves normal `176 m` creature AOI!** In dungeons, raids, adventures, shiphands, and PvP instances, keep all `variant_f0`-bound `Door` (`4`) / `DestructibleDoor` (`30`) units **registered instance-wide until world unload (`0x00AD`)** (see §4.4 for the exact `CScene` `640 m` draw-distance vs `Creature2.creature2AoiSizeEnum` proof; sending `0x0355` at `176 m` is the exact bug that causes Aethros' east exit `5508` to redraw its red hex barrier once players move toward the entrance or launch pads) `[code][table]`.

> **Why `0x093C` instead of `0x0938` (`stat_enum = 12`) for live transitions `[code]`:** `0x0938` (`FUN_14045c200` -> `FUN_140458140`) writes `unit + 0x1b8 = unit + 0x1bc = value`, which skips the `3 -> 4` (`0x455` dissolve) and `4 -> 3` (`0x458` power-up) transition animations and snaps instantaneously. Always use `0x0262.entries_88` (`stat_id = 12`) at spawn and `0x093C` for live state changes.

### 4.3 Recipe C — Spawn Barrier Already-Open (`posture = 4`) & Close Live on Pull (`0x093C` `state_enum = 3`) `[code]`

Use for **encounter entrance doors** before pull (Aethros West Entrance `40735` / `5513` and Stormtalon NE Entrance `36079` / `5507`), AND for **all already-opened exit doors** whenever a player enters or reconnects to the instance (`0x0262` sent immediately on world entry regardless of distance):

1. **Spawn Already-Open (`0x0262`)**: identical to Recipe A except **`entries_88` `stat_id = 12` (`0x0c`), tag `0`, `u32 value = 4`**. Because `FUN_140458140` sets `prev = cur = 4`, the client skips the `3.333 s` `0x455` dissolve and immediately loops `0x460` (invisible) with `CWorldProp` collision **OFF** (`FUN_14046cdc0`) — or, if the prop's chunk has not streamed in yet, pre-registers `{ bound_unit_id, prop = NULL }` in `scene + 0x1410` so `FUN_1403675c0` binds it already-open on the first frame it streams in (§2.4) `[code]`.
2. **Close Live on Boss Pull (`0x093C`)**: broadcast **`0x093C { unit_id, state_enum = 3, visual_or_emote_id = 0 }`**. `4 -> 3` immediately enables physics collision (`vt[+0x128](prop, 1)`), plays the `2.0 s` `0x458` power-up animation, and loops `0x45e` (red hex wall) `[code]`.
3. **Re-Open on Wipe or Boss Kill (`0x093C`)**: broadcast **`0x093C { unit_id, state_enum = 4, visual_or_emote_id = 0 }`** `[code]`.

### 4.4 Far-Door Visibility, `Creature2.creature2AoiSizeEnum`, and AOI Retention Rules (`>176 m` Fix) `[code][table]`

#### Why Culling Door Units at `176 m` Fails in Stormtalon's Lair (`World 382`) `[code][table]`

1. **`CWorldProp`s Do NOT Fade Out at `CUnit` AOI Distance — They Render Out to `CScene`'s `640.0 m+` View Distance `[code][table]`**:
   - Normal `CUnit` actors (`unit + 0x16f0 != NULL`) fade their opacity to `0.0` at $D_{\max} = 32.0 \times 2^{\text{creature2AoiSizeEnum}}$ in `FUN_140459330` (`0x140459985..0x140459aa5`).
   - However, `FUN_140459330` returns `0` immediately at `0x140459985` when **`*(uint64_t *)(unit + 0x16f0) == 0`**, which is true for every `variant_f0`-bound `Door` unit!
   - Instead, `.area` and `.dgn` `CWorldProp`s are culled only by `CScene`'s world view distance (`world + 0x72f0` in `FUN_14043ddb0`), whose default is **`640.0 m`** (`0x140c42a10` / `0x140c44cf0`, minimum floor `256.0 m` at `0x140c44c60`, far clip `1536.0 m` at `0x140c42a14`) `[code]`.
   - In `World 382`, `STR_Micro_Earthrender_000_DGN_Stormtalon.3.dgn` (`area_prop_id = 49347` at `(0, 0, 0)`) spans `x ∈ [-368.80, +218.87]` (`587.68 m`) $\times$ `z ∈ [-102.05, +373.00]` (`475.05 m`, **XZ diagonal = `755.67 m`**) and instantiates all `1,127` child `CWorldProp`s together (`FUN_140395240`).
   - Across `World 382`, real player sightlines to boss barriers routinely exceed `176 m` (and even `256 m`) `[table]`:
     - **Aethros East Exit (`5508`)**: `203.35 m` 3D (`193.49 m` XZ) from Entrance Portal `(34.52, 21.72, -15.59)` and **`260.65–278.51 m`** from Launch Pads `s330`/`s331`.
     - **Blade-Wind SW Exit (`5485`)**: `196.51 m` from Entrance Portal, `233.18 m` from Stormtalon (`e314`), and `300.42 m` from Stormtalon NE Door (`5507`).
     - **Stormtalon NE Door (`5507`)**: `183.28 m` from Aethros (`e313`), `256.80 m` from Aethros West Entrance (`5513`), `328.68 m` from Entrance Portal, and **`369.52–407.66 m`** from Launch Pads `s330`/`s331`.

#### What Client Tables & Code Provide for Long-Range Units & Doors `[code][table]`

1. **`Creature2.creature2AoiSizeEnum` (`row + 0x14`, cached at `CCreatureDef + 0x0c`) `[code][table]`**:
   - `Creature2.tbl` (`53,137` rows) defines six power-of-two AOI buckets (`0..5`, read by `FUN_140459330` with base `_DAT_140c45798 = 32.0f`; `UnitProperty2.tbl` `0..196` has **zero** AOI/view-distance properties):

     | `creature2AoiSizeEnum` | Client $D_{\max}$ (`32 * 2^enum`) | Total `Creature2` Rows | `Door` (`CreationTypeEnum == 4`) Rows (`400` total) | Notable Examples (`Creature2.tbl`) |
     |---:|---:|---:|---:|---|
     | `0` | `32.0 m` | `140` | `0` | Small ambient critters, mines/traps (`16718`, `22912`) |
     | `1` | `64.0 m` | `1,925` | `0` | Town flavor NPCs, indoor vendors |
     | `2` | `128.0 m` | `45,012` (`84.7%`) | `220` (`55.0%`) | Default creatures (our server's `176 m` = `128 m` + `48 m` margin); also `20` dungeon/micro-dungeon doors incl. `44332` (`"Generic Boss Door - Dungeons/Raids"`) & Swordmaiden `28638..28652` |
     | **`3`** | **`256.0 m`** | `5,628` (`10.6%`) | **`157` (`39.3%`)** | **All 4 STL `Door`s (`35180, 36078, 36079, 40735`)**, `75729`, `40770`, **all 3 STL bosses (`24756..24758`)**, `57 / 80` dungeon doors |
     | `4` | `512.0 m` | `355` | `20` (`5.0%`) | Genetic Archives doors (`54891`, `59789`), Protogames door (`65891`), Swordmaiden (`29894`, `39856`), PvP Warplot/BG doors |
     | `5` | `1024.0 m` | `77` | `3` (`0.8%`) | World bosses (`24740` Metal Maw), Datascape doors/platforms (`31147`, `48067`) |

2. **`Creature2.flags` (`row + 0x150` -> `CCreatureDef + 0x90` -> `unit + 0x24`) Bit Audit on Doors `[code][table]`**:
   - All 4 STL `Door` rows (`35180, 36078, 36079, 40735`) carry `flags = 0x01016093`:
     - `0x00000001` (`bit 0`, `393 / 400` Doors): client non-selectable (`FUN_1404585c0`, `FUN_14046cdc0`, `FUN_140479560`, `FUN_14055b0e0`) `[code][table]`.
     - `0x00010000` (`bit 16`, `308 / 400` Doors): tested on the client only in `FUN_14047a1f0` (`0x14047a545`, targeting/LoS helper), unrelated to AOI `[code][table]`.
     - `0x01000000` (`bit 24`, `122 / 400` Doors = `30.5%` vs `7.2%` overall, incl. STL `35180/36078/36079/40735`, Genetic Archives `54891/59789`, Protogames `65891`, Generic Doors `66080/66081`, though unset on `44332` and Datascape `31147/48067`): **zero instructions in `WildStar64.exe` test `0x01000000` on `def + 0x90` or `unit + 0x24`** — it is a server-only `Creature2.flags` bit `[code][table][unproven]`.
3. **Why `scene + 0x1410` Pre-Registration (§2.4) Is the Definitive Solution `[code][table]`**:
   - Even scaling AOI by `creature2AoiSizeEnum` (`3 -> 256 m` base / `~304 m` server AOI) still leaves `260–408 m` sightlines in `World 382` (and `enum = 2` dungeon doors like `44332`) inside `CScene`'s `640.0 m+` prop draw distance.
   - Because `scene + 0x1410` stores `{ bound_unit_id, prop = NULL }` before a chunk streams in and retains `{ bound_unit_id, prop = NULL }` across chunk stream-out/stream-in (§2.4), keeping `variant_f0`-bound `Door` units registered instance-wide has near-zero cost (`4` units in `World 382`) and eliminates any possibility of a `.dgn`/`.area` barrier reverting to `0x45e` Closed while players remain in the instance `[code][table]`.

#### Normative Server AOI Rules `[code][table]`

1. **Instanced Worlds (`Dungeon`, `Raid`, `Adventure`, `Shiphand`, `PvP` — incl. `World 382` Stormtalon's Lair)**:
   - Treat every active `variant_f0`-bound `Door` (`4`) / `DestructibleDoor` (`30`) unit as **instance-wide / always-relevant**: send `0x0262` on player world entry regardless of distance, broadcast `0x093C` to all players in the instance on state transitions, and **never send `0x0355 UnitDestroy` on player movement/distance** (only unload via `0x00AD` world change, or if an encounter script intentionally despawns a temporary unit to snap its prop shut) `[code][table]`.
2. **General `Creature2` Units & Open-World `variant_f0` Doors**:
   - Honour `Creature2.creature2AoiSizeEnum` (`+0x14`) on all `Creature2` spawns so server AOI despawn radius is $\ge D_{\max} = 32.0 \times 2^{\text{enum}}$ plus hysteresis margin (e.g. `0 -> ~48 m`, `1 -> ~96 m`, `2 -> 176 m`, `3 -> ~304–352 m`, `4 -> ~560–640 m`, `5 -> ~1088–1152 m`) — note all 3 STL bosses (`24756..24758`) also use `enum = 3` (`256 m` client fade) `[code][table]`.
   - For **open-world** `variant_f0`-bound `Door` / `DestructibleDoor` units (whose `CWorldProp` skips `FUN_140459330` fade and renders to `CScene`'s `640 m+` view distance even when `creature2AoiSizeEnum == 2`), use an AOI retention radius of **`>= 700–1024 m`** so `0x0355` is never sent while the `.area`/`.dgn` prop is still visible `[code][table]`.

---

## 5. Complete Stormtalon's Lair (`World 382`, `Map\EthnDunon`, `PublicEvent 145`) Reference `[table][code]`

### 5.1 Parent `.dgn` Placement & `PublicEvent 145` Boss `WorldLocation2` Anchors `[table]`

- **Parent Dungeon `.area` Prop (`EthnDunon.3f3f/3f40/403f/4040.area`)**:
  - **`area_prop_id = 49347` (`0x0000c0c3`)**, `prop_type = 3` (`.dgn`), **`dgn_dressing_id = 3`** (`Stormtalon_DRESSING` -> `Art\Structure\Model\Micro\Earthrender\STR_Micro_Earthrender_000_DGN_Stormtalon.3.dgn`, `1,127` child records).
  - Transform: `scale = 1.0000`, `pos = (0.000, 0.000, 0.000)`, `quat = (0.0000, 0.0000, 0.0000, 1.0000)` (identity — `.3.dgn` local coordinates equal `World 382` world coordinates directly).
- **`PublicEvent 145` (`Stormtalon's Lair`) Boss Objective `WorldLocation2` Rows**:
  - **`e312` (`PEO 312`: *Defeat Blade-Wind the Invoker*)**: `WorldLocation2` **`12733`** = `(-88.497, -11.512, 123.556)`, `radius = 0.0`, `phases = 0x7f`.
  - **`e313` (`PEO 313`: *Defeat Aethros*)**: `WorldLocation2` **`12734`** = `(-52.711, -48.685, 220.786)`, `radius = 0.0`, `phases = 0x7f`.
  - **`e314` (`PEO 314`: *Defeat Stormtalon*)**: `WorldLocation2` **`12736`** = `(54.267, -11.571, 257.232)`, `radius = 25.0`, `maxVertical = 25.0`, `phases = 0x7f`.

### 5.2 All 4 Red Hex Boss Barriers in `STR_Micro_Earthrender_000_DGN_Stormtalon.3.dgn` `[table][code]`

All 4 boss barriers use `PRP_Walls_Generic_BossIndicator_Hexagon_001.m3` (also present at identical `dgn_child_id`s and transforms in `.4.dgn`), **`prop_aux_id = 0`**, `unit_kind = 4` (`Door`), `faction_id = initial_faction_id = 219`, and `display_info_id = 21780`:

| Encounter (`PEO`) | Barrier Role & Lifecycle | `.3.dgn` Rec | `dgn_child_id` | `world_prop_guid` (hex / decimal) | World `pos (x, y, z)` | `scale` | `quat (qx, qy, qz, qw)` (`yaw`) | World Collision Wall Span `(x1,z1)->(x2,z2)` & `y` Range | Paired `Creature2` Row (`[table]` + `[candidate]` 1:1 geometric match) |
|---|---|---:|---:|---|---|---:|---|---|---|
| **Blade-Wind (`e312`)** (`PEO 312`) | **Southwest Exit Door**: spawn **Closed (`3`)**; open (`0x093C` -> **`4`**) on Blade-Wind kill (`stl20.mp4` 345s -> 452s). | `#1077` | **`5485`** (`0x156d`) | **`0x00156d0000c0c3`** (`23557895667907`) | `(-120.615, 5.818, 103.980)` | `1.6309` | `(0.0000, 0.5333, 0.0000, 0.8459)` (`64.5°`) | `(-133.85, 131.68) -> (-107.32, 76.16)` (`61.53 m` wide, `41.41 m` 3D / `37.62 m` XZ SW of boss), `y = [-14.47, +20.75]` (canyon floor `y ≈ -10..-11.5`) | **`35180`** (`CreationTypeEnum = 4` `Door`, `"e312 - Stone wall - Blade-Wind Door - Stormtalon"`, `CDI 21780`) |
| **Aethros (`e313`)** (`PEO 313`) | **West Entrance Door**: spawn **Open (`4`)** pre-pull so group can enter from `e464` ramp; close (`0x093C` -> **`3`**) on Aethros pull; re-open (`0x093C` -> **`4`**) on wipe or kill. | `#1097` | **`5513`** (`0x1589`) | **`0x0015890000c0c3`** (`23678154752195`) | `(-137.841, -21.109, 216.899)` | `1.4106` | `(-0.0273, 0.4797, 0.0021, 0.8770)` (`57.4°`) | `(-152.17, 239.24) -> (-123.45, 194.46)` (`53.19 m` wide, `89.57 m` W of Aethros), `y = [-38.66, -8.19]` (floor `y ≈ -38.9`) | **`40735`** (`CreationTypeEnum = 4` `Door`, `"e313 - Stone Wall Entrance - Aethros Door - Stormtalon"`, `CDI 21780`) |
| **Aethros (`e313`)** (`PEO 313`) | **East Exit Door**: spawn **Closed (`3`)** (blocks corridor east of Aethros, incl. during *Tempest* phase); open (`0x093C` -> **`4`**) on Aethros kill. | `#1094` | **`5508`** (`0x1584`) | **`0x0015840000c0c3`** (`23656679915715`) | `(26.247, -40.857, 177.720)` | `2.1855` | `(0.0000, -0.6304, 0.0000, 0.7763)` (`-78.2°`) | `(17.81, 137.46) -> (34.73, 218.16)` (`82.45 m` wide, `90.28 m` ESE of Aethros), `y = [-68.05, -20.84]` (floor `y ≈ -48..-49`) | **`36078`** (`CreationTypeEnum = 4` `Door`, `"e313 - Stone Wall - Aethros Door - Stormtalon"`, `CDI 21780`) *(see `75729` note below)* |
| **Stormtalon (`e314`)** (`PEO 314`) | **NE Entrance / Encounter Door**: spawn **Open (`4`)** pre-pull across NE entry archway into Stormtalon's lair; close (`0x093C` -> **`3`**) on Stormtalon pull; re-open (`0x093C` -> **`4`**) on wipe or kill. | `#1093` | **`5507`** (`0x1583`) | **`0x0015830000c0c3`** (`23652384948419`) | `(102.274, 0.536, 305.330)` | `1.6139` | `(0.0000, 0.9354, 0.0000, -0.3536)` (`221.4°`) | `(125.06, 285.23) -> (79.39, 325.51)` (`60.89 m` wide, `69.03 m` NE of Stormtalon), `y = [-19.54, +15.31]` (floor `y ≈ -10.6`) | **`36079`** (`CreationTypeEnum = 4` `Door`, `"e314 - Stone Wall - Stormtalon Door - Stormtalon"`, `CDI 21780`) |

> **Note on `Creature2 75729` (`"Force Field"`, `"e313 - Stone Wall - Aethros Door - Stormtalon"`) `[table][candidate]`:**
> Build 16042 `Creature2.tbl` also contains high-ID F2P-era row **`75729`** with `CreationTypeEnum = 11` (`Simple`), `faction2Id = 171`, `modelScale = 3.0`, and `displayGroupId = 68381` -> **`Creature2DisplayInfo 37537`** (`Art\Prop\Constructed\Door\Generic\Forcefield\PRP_Door_Generic_Forcefield_Red_Emissive_000.m3`, local collision width `24.27 m` $\times$ `modelScale 3.0 = 72.81 m`). Because `CreationTypeEnum = 11` (`Simple`) does **not** toggle `CWorldProp` collision (`FUN_14046cdc0` checks `unit_kind == 4 || unit_kind == 30`), `.3.dgn` prop `5508` (`0x0015840000c0c3`) **must** still be bound via `unit_kind = 4` (`Creature2 36078`) and opened with `0x093C` `state_enum = 4` so `.3.dgn` prop `5508` neither blocks the east exit nor renders its own hex wall; `75729` is only relevant if a server additionally spawns a standalone `unit_kind = 11` (`variant_f0` tag `0`) visual forcefield actor `[code][table][unproven]`.

### 5.3 All 12 `.area` `Collision_Plane_Vertical_32x64_000.m3` Props (`6700480–6700577`) & `.3.dgn` Collision Blockers `[table]`

Across all 13 `EthnDunon.*.area` files in Build 16042 `ClientData.archive`, **12** `Art\FX\Collision\Collision_Plane_Vertical_32x64_000.m3` records exist (all in `EthnDunon.403f.area`; local collision box `x ∈ [-16.00, +16.00]`, visual/bounds `x ∈ [-16.88, +16.88]`, **`y ∈ [0.00, +64.00]`**, `z ∈ [0.00, +5.02]`). Prop IDs **`6700474–6700479` do not exist** in Build 16042 `EthnDunon.*.area` `[table]`:

| Group & Geometric Purpose | `area_prop_id` (`= world_prop_guid` hex) | World `pos (x, y, z)` | `scale` | `yaw` | World XZ Segment `(x1,z1) -> (x2,z2)` | World `y` Span (`[y_min, y_max]`) | Dist to `e312` (3D / XZ) |
|---|---|---|---|---:|---|---|---|
| **North Cliff Rim `#1`** (blocks jumping N off `e312` plateau into `e313` canyon) | `6700523` (`0x00663deb`) | `(-34.086, -9.688, 163.638)` | `0.6149` | `122.8°` | `(-28.46, 172.37) -> (-39.71, 154.91)` | `[-9.69, +29.66]` | `67.60 m` / `67.58 m` |
| **North Cliff Rim `#2`** | `6700480` (`0x00663dc0`) | `(-48.287, -9.688, 158.532)` | `0.6149` | `196.2°` | `(-38.32, 161.42) -> (-58.25, 155.64)` | `[-9.69, +29.66]` | `53.32 m` / `53.29 m` |
| **North Cliff Rim `#3`** | `6700482` (`0x00663dc2`) | `(-64.258, -9.688, 165.474)` | `0.6149` | `211.0°` | `(-55.36, 170.82) -> (-73.15, 160.13)` | `[-9.69, +29.66]` | `48.46 m` / `48.42 m` |
| **North Cliff Rim `#4`** | `6700484` (`0x00663dc4`) | `(-77.832, -9.688, 168.847)` | `0.6149` | `179.3°` | `(-67.45, 168.71) -> (-88.21, 168.98)` | `[-9.69, +29.66]` | `46.57 m` / `46.53 m` |
| **North Cliff Rim `#5`** | `6700486` (`0x00663dc6`) | `(-95.422, -9.688, 166.234)` | `0.6149` | `164.3°` | `(-85.43, 163.42) -> (-105.41, 169.05)` | `[-9.69, +29.66]` | `43.27 m` / `43.24 m` |
| **North Cliff Rim `#6`** | `6700488` (`0x00663dc8`) | `(-113.874, -9.688, 165.712)` | `0.6149` | `193.5°` | `(-103.78, 168.13) -> (-123.97, 163.29)` | `[-9.69, +29.66]` | `49.24 m` / `49.21 m` |
| **North Cliff Rim `#7`** | `6700491` (`0x00663dcb`) | `(-128.671, -9.688, 158.743)` | `0.7811` | `123.4°` | `(-121.41, 169.75) -> (-135.93, 147.74)` | `[-9.69, +40.30]` | `53.44 m` / `53.41 m` |
| **SW Exit Upper Ledge `#1`** (`5–6 m` **above** canyon floor `y ≈ -10..-11.5`) | `6700576` (`0x00663e20`) | `(-125.536, -5.145, 128.546)` | `0.3890` | `111.0°` | `(-123.18, 122.42) -> (-127.89, 134.67)` | **`[-5.15, +19.75]`** | `37.91 m` / `37.37 m` |
| **SW Exit Upper Ledge `#2`** (`5–6 m` **above** canyon floor `y ≈ -11.5`) | `6700574` (`0x00663e1e`) | `(-132.733, -5.651, 119.682)` | `0.3890` | `147.9°` | `(-127.17, 116.19) -> (-138.30, 123.17)` | **`[-5.65, +19.24]`** | `44.79 m` / `44.41 m` |
| **SW Exit Upper Ledge `#3`** (`5–8 m` **above** canyon floor `y ≈ -12..-15`) | `6700577` (`0x00663e21`) | `(-142.748, -7.034, 119.126)` | `0.3890` | `207.4°` | `(-136.92, 122.15) -> (-148.58, 116.10)` | **`[-7.03, +17.86]`** | `54.62 m` / `54.43 m` |
| **SW Exit High Cliff `#4`** (`20–24 m` **above** canyon floor `y ≈ -14..-18`) | `6700498` (`0x00663dd2`) | `(-149.215, 6.269, 122.477)` | `0.6941` | `69.1°` | `(-153.39, 133.43) -> (-145.04, 111.52)` | **`[+6.27, +50.69]`** | `63.28 m` / `60.73 m` |
| **SW Exit High Cliff `#5`** (`22–24 m` **above** canyon floor `y ≈ -16..-18`) | `6700507` (`0x00663ddb`) | `(-156.024, 6.269, 109.002)` | `0.6941` | `161.6°` | `(-144.91, 105.30) -> (-167.14, 112.70)` | **`[+6.27, +50.69]`** | `71.33 m` / `69.08 m` |

- **Why the 5 West Planes (`6700576, 6700574, 6700577, 6700498, 6700507`) Must Remain Solid**:
  - In `STR_Micro_Earthrender_000_DGN_Stormtalon.3.dgn`, the walkable southwest exit canyon (`z = 93..114`, bounded on the south by Pell rope fences `5061..5064` at `y = -9.44 .. -10.13` and `5079, 5080, 5086..5088` at `y = -13.52 .. -18.09`) passes **underneath** those 5 planes and directly **through** `.3.dgn` hex barrier `5485` (`(-133.85, 131.68) -> (-107.32, 76.16)`, `y = [-14.47, +20.75]`).
  - Because `Collision_Plane_Vertical_32x64_000.m3` extends strictly **upward** from `local y = 0` (`y_world ∈ [pos.y, pos.y + 64 * scale]`), `6700576`, `6700574`, and `6700577` sit on the elevated north rock ledges (`y_min = -5.15 .. -7.03`, `5–8 m` above the canyon floor) to stop players from rock-hopping around the top/north shoulder of hex barrier `5485` or climbing out of the canyon. Leave all 12 `.area` collision planes unbound (default solid).
- **Static `.3.dgn` Collision Blockers (`STR_Micro_Earthrender_000_DGN_Stormtalon.3.dgn` `#1124..#1126`)**:
  - `dgn_child_id = 5549` (`0x0015ad0000c0c3`): horizontal ceiling `Collision_Plane_Vertical_32x64_000.m3` at `(-50.728, 83.644, 244.866)`, `scale = 3.7281`.
  - `dgn_child_id = 7262` (`0x001c5e0000c0c3`) & `7263` (`0x001c5f0000c0c3`): static `Collision_Cylinder_Tall_000.m3` pillar blockers at `(-31.701, 12.980, 191.924)` and `(-18.471, -20.442, 154.220)`.
- **Other Bindable `.area` `pORP` Props in `World 382`**:
  - `area_prop_id = 154856` (`0x00025ce8`, `Instance_Vortex_BLU.m3`) & `154857` (`0x00025ce9`, `Instance_Portal_GRY.m3`) at `(34.520, 21.723, -15.589)` (entrance portal).
  - `area_prop_id = 1085504` (`0x00109040`, `PRP_ControlPanel_Pell_001.m3`) at `(-95.053, -8.980, 158.562)`.
  - `area_prop_id = 1085611` (`0x001090ab`, `PRP_Machinery_Pell_Incubator_000.m3`) at `(40.140, 0.850, 242.670)`.

---

## 6. Provenance Summary & Server-Only (`[unproven]`) Boundary

- **Proven from `WildStar64.exe` & Client Archives (`[code]` / `[table]`)**:
  - `CScene` (`scene + 0x1410`) `{ u32 bound_unit_id, CWorldProp* prop }` pre-registration and chunk re-streaming state machine (`FUN_140369aa0`, `FUN_1403675c0`, `FUN_140367760`), `CWorldProp` (`0x520`B, vtable `0x140b65ae0`) layout (`prop + 0x68` `bound_unit_id`, `prop + 0x168` bit `0x20` hidden / `0x40` collision-disabled, `prop + 0x16c = 0x45e` written only in `FUN_1403757e0` and `FUN_1403773f0`), `AreaPropDesc::vt[+0x20] = 0x140001ba0` (`prop_aux_id = 0`), `.area` and `.dgn` `world_prop_guid` packing (`FUN_1403763a0`, `FUN_140376790`), `.m3` sequences `0x096`/`0x45e`/`0x458`/`0x455`/`0x460`, `FUN_14046cdc0` `Door`/`DestructibleDoor` collision gate (`posture == 3`), `0x0355` (`FUN_1403d98f0` -> `FUN_1403d9590` -> `FUN_1404550d0` -> `FUN_140369aa0` -> `FUN_1403790a0` + `FUN_140379330`) unconditional revert to `0x45e` + collision ON, absence of any unit-less S2C prop-state packet or `0x0262`/`0x0355` persist flag (all `unit_flags_80` bits `0x01..0x80` and all 7 `FUN_1403d9590` callers traced), `CScene` `640.0 m` default view distance (`0x140c42a10`) vs `FUN_140459330` early return (`unit + 0x16f0 == NULL`) and `Creature2.creature2AoiSizeEnum` (`0..5` -> $32 \times 2^{\text{enum}}$), and all `.area`/`.3.dgn`/`.tbl` IDs, transforms, sightline distances, and collision spans in `World 382`.
- **`[candidate]` / Server-Only (`[unproven]`)**:
  - Client `.tbl` files do not ship the server's Ravel encounter spawn table; the 1-to-1 pairing of `Creature2` `35180, 40735, 36078, 36079` to `.3.dgn` `5485, 5513, 5508, 5507` is `[candidate]` proven by exact encounter tag (`e312`, `e313` Entrance/Exit, `e314`) and doorway geometry (and the client's `CWorldProp` binding/collision logic depends only on `unit_kind = 4` + `variant_f0` + `posture 3/4`, not on which `Door` `Creature2` ID is passed).
  - Whether retail ever spawned `Creature2 75729` (`Simple` standalone `PRP_Door_Generic_Forcefield_Red_Emissive_000.m3`) alongside `36078`/`5508`, the server-side meaning of client-unread `Creature2.flags` bit `24` (`0x01000000`), and the exact server mechanism retail used to exempt doors from `176 m` AOI culling (pinning all `variant_f0` / `Door` units instance-wide vs. server-only spawn/AOI flags alongside `creature2AoiSizeEnum`) are server-only `[unproven]`.
