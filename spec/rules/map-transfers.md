---
title: Map Transfers, Load-Screen Gates, Underwater Teleport Grey-Void Diagnosis & Swim-Mode Reset
status: derived
date: 2026-11-20
client_functions:
  - FUN_140022480
  - FUN_140033e00
  - FUN_1400344d0
  - FUN_140034860
  - FUN_1400360f0
  - FUN_140200220
  - FUN_1402030e0
  - FUN_14024acc0
  - FUN_14024d360
  - FUN_140351a20
  - FUN_140353720
  - FUN_140354930
  - FUN_140356560
  - FUN_140367b30
  - FUN_140367c70
  - FUN_1403682c0
  - FUN_140368740
  - FUN_14036d040
  - FUN_14036dd50
  - FUN_14036e3a0
  - FUN_140387910
  - FUN_14039e130
  - FUN_14039e1a0
  - FUN_1403a0980
  - FUN_1403a25c0
  - FUN_1403b5ad0
  - FUN_1403b5f80
  - FUN_1403b67e0
  - FUN_1403b6de0
  - FUN_1403b7f50
  - FUN_1403ba4a0
  - FUN_1403baba0
  - FUN_1403bf780
  - FUN_1403c2230
  - FUN_1403c74d0
  - FUN_1403c9f30
  - FUN_1403d9590
  - FUN_1403d9760
  - FUN_1403d9a60
  - FUN_1403e5ae0
  - FUN_1403e70d0
  - FUN_1403e8000
  - FUN_1403e85d0
  - FUN_1403e9aa0
  - FUN_140454380
  - FUN_140456960
  - FUN_1404586e0
  - FUN_140466490
  - FUN_1404a5f90
  - FUN_1404a6560
  - FUN_140575c50
  - FUN_14057a450
  - FUN_14057a630
  - FUN_14057a7e0
  - FUN_14057a830
  - FUN_1405b3cf0
  - FUN_1405b4ab0
  - FUN_1405b4f50
  - FUN_1405b5070
  - FUN_1405b82a0
  - FUN_1405d0300
  - FUN_1405fe120
  - FUN_140641520
  - FUN_14079ab90
tables:
  - GameFormula.tbl
  - Hazard.tbl
  - MatchingGameMap.tbl
  - WaterSurfaceEffect.tbl
  - World.tbl
  - WorldLocation2.tbl
  - WorldSky.tbl
  - WorldWaterEnvironment.tbl
  - WorldWaterFog.tbl
  - WorldWaterLayer.tbl
  - WorldWaterType.tbl
  - WorldZone.tbl
related_opcodes:
  - 0x0061
  - 0x00AD
  - 0x00F1
  - 0x00F2
  - 0x00FC
  - 0x0109
  - 0x010A
  - 0x010B
  - 0x0111
  - 0x0171
  - 0x0176
  - 0x019B
  - 0x019F
  - 0x01A0
  - 0x025E
  - 0x0262
  - 0x0355
  - 0x05BF
  - 0x05C6
  - 0x05E3
  - 0x0635
  - 0x0636
  - 0x0637
  - 0x0638
  - 0x0639
  - 0x063A
  - 0x0935
---

# Map Transfers, Load-Screen Gates, Underwater Teleport Grey-Void Diagnosis & Swim-Mode Reset (`WildStar64.exe` Build 16042)

This document specifies how `WildStar64.exe` transitions between maps (both cross-world [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) transfers such as Content Finder dungeon teleports and same-world server teleports via [0x0638 UnitCommands](../protocol/0x0638-UnitCommands.md)), whether an active swim or water state ever blocks drawing a new map, why teleporting into a dungeon while swimming underwater produces a **grey void** or leaves the player **stuck in swim mode**, and the exact message and `EntityCommand` sequence (`SetMode`, `SetState`, `SetPlatform`, `SetPosition`, `SetRotation`, `SetVelocity`, `SetMove`, plus breath/hazard resets) required for a clean transfer.

Every claim carries an explicit provenance tag (`[code]`, `[table]`, `[lua]`, `[candidate]`, `[unproven]`) per [README.md](README.md).

---

## 1. Executive Answer: Does Swim or Water State Block Drawing the New Map? -> **NO (`[code][table]`)**

1. **Zero Swim/Water Gates in Map Loading or Rendering (`[code]`):**
   - A binary-wide instruction scan across `WildStar64.exe` for `unit + 0x1088` (`movement_mode`, where `1 = Swim`), `world + 0x7228`, `world + 0x7260`, and `world + 0x6fc0` proves that **none** of the world load, load-screen, or scene render functions ever read `unit + 0x1088` (`movement_mode`), `unit + 0x1070` (`movement_state`, bits `0x200 = InWater` and `0x080 = Pitch3DMode`), `unit + 0x44` (`breath`), or `DAT_140c659a8` (`CHazardManager`):
     - `CWorld::CheckLoadComplete` (`FUN_1403e8000`, `CWorld` vtable `+0x28`, gating `world + 0x7b48 == 0x7f`) `[code]`.
     - `CWorld::Update` (`FUN_1403e85d0`, `CWorld` vtable `+0x30`) and `CWorld::Render` (`FUN_1403e9aa0`, `CWorld` vtable `+0x38`) `[code]`.
     - `CLoadScreen::Update` (`FUN_1400344d0`, vtable `0x140b55660 + 0x30`) and `CLoadScreen::Render` (`FUN_140034860`, vtable `+0x38`) `[code]`.
     - `CScene::IsReady` (`FUN_1403682c0`, vtable `0x140b65830 + 0x98`), `CScene::IsTerrainReady` (`FUN_140368740`, vtable `+0xa0`), `CScene::Update` (`FUN_14036dd50`, vtable `+0x190`), and `CScene::Render` (`FUN_14036e3a0`, vtable `+0x198`) `[code]`.
     - *(Camera update `FUN_1405d0300` reads `unit + 0x1088` and `unit + 0x1070` once at `0x1405d274a` solely to format a one-shot diagnostic log line when `*(int *)(camera + 0x200) == 0`; it does not gate camera matrices or scene rendering `[code]`.)*
2. **Underwater Rendering & Fog Are Purely Geometric Per-Frame Queries on the Active `CScene` (`[code][table]`):**
   - In `CScene::Render` (`FUN_14036e3a0`, `0x14036e6c0..0x14036e7e0`), underwater post-processing and fog are **not** driven by `SetMode(1)` or `SetState(0x200)`. Instead, every rendered frame:
     1. Extracts the camera eye world position into `scene + 0x390..0x398` (`param_1 + 0x72` in `qword` units) from row 3 of the inverse view matrix (`param_3 + 0x30..0x3c`) `[code]`.
     2. Queries the **currently loaded `CScene`** via `CScene::vt[+0x1b8](scene, &camera_pos, &query_out, 0x140)` (`FUN_14036d040 -> FUN_140387910`), where mask `0x140` (`0x40` water height + `0x100` water type) tests only the terrain chunk containing `(camera_x, camera_z)` `[code]`.
     3. Computes camera submergence depth `depth = water_surface_y - camera_y` (`local_138 - *(float *)(scene + 0x394)`, `0.0f` when `vt[+0x1b8]` returns `0`), sets `*(uint32 *)(scene + 0x10f0) = (depth > 0.0f)` (`is_underwater`), resolves `WorldWaterType.tbl -> WorldWaterFog.tbl` (`FUN_140354930`, `fogStartUW` `+0x0c`, `fogEndUW` `+0x10`, `modStartUW` `+0x1c`, `modEndUW` `+0x20`, `skyColorIndex` `+0x24`), and uploads sky/fog constants via `FUN_140367b30` `[code][table]`.
   - When `0x00AD` runs `FUN_1403e70d0`, the old `CScene` (`world + 0x7248`) is released (`0x1403e763a`) and replaced by a brand-new `CScene` (`FUN_140351a20` / `FUN_140353720`) backed by the destination `World.tbl` `.map` asset `[code]`. Source-map water planes and `WorldWaterFog` state **never** carry over into a new `CScene` `[code]`.

**Conclusion:** Leaving swim/water flags set does **not** directly block `CScene` from drawing a loaded map `[code]`. Rather, the underwater group-finder **grey void** and **stuck-swim** symptoms arise from five concrete coordinate, chunk-streaming, and command-reset interactions detailed in §2 `[code]`.

---

## 2. Root-Cause Diagnosis: Why an Underwater Teleport Produces a Grey Void & Stuck Swim Mode `[code][table][lua]`

```mermaid
flowchart TD
    A["Player Underwater in Open World<br/>mode = 1 (Swim), state = 0x280 (InWater | Pitch3DMode)"] --> B{"Did server send<br/>0x00AD WorldEntryPrepare?"}
    B -- "No (moved via 0x0638 / 0x0262 only)" --> M1["Mechanism 1: Old open-world CScene kept at<br/>dungeon (x,y,z) outside loaded chunks.<br/>Sky weights = 0 -> GREY VOID.<br/>FUN_1403a25c0 vt[+0x1b8] returns 0 at 0x1403a595a<br/>-> early abort BEFORE Swim->Land transition!"]
    B -- "Yes (new CScene created, world+0x7260 = 0x00AD pos)" --> C{"Does player 0x0262 entries_98<br/>have SetPosition(dest, blend=0)?"}
    C -- "No ({0,0,0}, blend=1 skew, or stale pre-teleport underwater XYZ)" --> M2["Mechanism 2: 0x019B (FUN_1403b5ad0) OVERWRITES<br/>world+0x7260 with player+0x11e0!<br/>Streaming center jumps outside World.chunkBounds.<br/>scene+0x918 chunk list empty -> FUN_140368740<br/>vacuously returns 1 -> load screen closes onto GREY VOID!"]
    C -- "Yes (world+0x7260 stays on dungeon chunk)" --> D{"Did server reset Mode/State/Platform<br/>& send 0x0636 SetControlledUnit?"}
    D -- "No (copied Swim=1 / Platform, or omitted 0x0636)" --> M3["Mechanism 3: Stale SetPlatform throws camera to void;<br/>missing 0x0636 blocks CLoadScreen (world+0x6490) or<br/>prevents FUN_1403a25c0 from ever leaving Swim=1!"]
    D -- "Yes, but dest Y < terrain or under water plane" --> M4["Mechanism 4: Upward raycast fails -> C2S 0x00FC<br/>BelowWorldReport (camera under single-sided mesh = void)<br/>or camera_y < water_y -> dense WorldWaterFog!"]
    D -- "Yes, valid dry above-ground spawn" --> OK["Chunks stream around dest, CLoadScreen closes,<br/>dungeon renders cleanly in Land mode (0)!"]
```

### 2.1 Mechanism 1 (Soft-Teleport Across Worlds): Missing `0x00AD` Leaves Old `CScene` Active & Aborts `FUN_1403a25c0` Before `Swim -> Land` `[code][table]`

- **Only `0x00AD WorldEntryPrepare` (`FUN_1403b6de0 -> FUN_1403e70d0`) swaps `world + 0x7248` (`CScene`)** to the destination `World.tbl` `.map` asset (e.g. `Map\UltimateProtogamesJuniors` for `World 3173` Protogames Academy, or `Map\EthnDunon` for `World 382` Stormtalon's Lair) `[code][table]`.
- If a server attempts to teleport a queued player into an instance by moving their unit via `0x0638` (or `0x0355` + `0x0262`) **without** `0x00AD`:
  1. **Grey Void:** The open-world `CScene` (e.g. `World 22` Eastern / `World 51` Western) has no `.area` terrain chunks at dungeon coordinates such as `World 3173` `WL2 48284` `(-29439.25, -775.67, -29386.15)` (`chunk (94, 95)`, outside `World 22` `chunkBounds = [736, 794]..[1200, 1200]`) `[table]`. In `FUN_140356560` (`0x140356738`), `CScene::vt[+0x1b8](..., 0x40018000)` returns `0`, zeroing all four `WorldSky.tbl` blend IDs (`local_98[0..3] = 0`) and leaving an unlit **grey fog/sky void** with zero geometry `[code]`.
  2. **Underwater Permanent Swim Lock (`0x1403a595a` Early Abort):** When `0x0638` runs with `reset_commands = 1`, `FUN_1405b3cf0` snapshots the player's current `unit + 0x1088 = 1` (`Swim`) and `unit + 0x1070 = 0x280` (`InWater | Pitch3DMode`) back onto Channels `7` and `6` `[code]`. Then on every frame inside `FUN_1403a25c0` (`0x1403a58f6..0x1403a5962`):
     ```asm
     1403a58f6: MOV RCX, qword ptr [RDI + 0x7248] ; active CScene*
     1403a5928: MOV R9D, 0xa0041                  ; terrain + water + zone query mask
     1403a595a: CALL qword ptr [RAX + 0x1b8]      ; CScene::QueryPoint (FUN_14036d040)
     1403a5960: TEST EAX, EAX
     1403a5962: JZ 0x1403a63a6                    ; ABORT -> returns 0!
     ```
     Because `(x, z)` is outside any loaded terrain chunk, `vt[+0x1b8]` returns `0` and `FUN_1403a25c0` jumps to `0x1403a63a6` **before** reaching the mode computation (`0x1403a5968..0x1403a5a43`) or command emission (`0x1403a60da..0x1403a6200`) — permanently trapping the player in `Swim` mode (`1`) inside the grey void `[code]`!

### 2.2 Mechanism 2 (Primary `0x00AD` Trap): `0x019B AssignLocalPlayer` Overwrites `world + 0x7260` (Chunk-Streaming Focal Point) & `FUN_140368740` Vacuously Reports "Terrain Ready" `[code][table]`

Even when the server **does** send `0x00AD(dungeon_world_id, dest_pos)` with valid dungeon coordinates, `WildStar64.exe` has a two-part streaming trap if the player's subsequent `0x0262` position does not match `0x00AD`:

1. **`0x019B` Overwrites `world + 0x7260` (`FUN_1403b5ad0` lines 35–36, `0x1403b5c05`) `[code]`:**
   - `0x00AD` (`FUN_1403e70d0` lines 3672–3675, `0x1403e79b8`) initializes the 3D terrain/prop streaming focal point `world + 0x7260..0x7268` from `0x00AD`'s `(x, y, z)` `[code]`.
   - However, as soon as [0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md) (`FUN_1403b5ad0`) executes, it **unconditionally overwrites `world + 0x7260..0x7268` with `player_unit + 0x11e0..0x11e8`**:
     ```c
     *(undefined8 *)(world + 0x7260) = *(undefined8 *)(player + 0x11e0); // x, y
     *(undefined8 *)(world + 0x7268) = *(undefined8 *)(player + 0x11e8); // z, w
     ```
     And on later ticks, `FUN_140641520` (`0x1406415a0`) updates `world + 0x7260` from `camera + 0x40..0x48` (which tracks `controlled_unit + 0x11e0`), while `CWorld::Update` (`FUN_1403e85d0` at `0x1403e88be`, `0x1403e8c58`, `0x1403e93c6`) passes `&world[0x7260]` to `CScene` to stream `.area` terrain chunks `[code]`.
   - Meanwhile, the vertical raycast floor-snap in `FUN_1403e8000` (`lines 166–228`, `world + 0x7228 == 0`) is gated on **`*(longlong *)(world + 0x7928) == 0` (offline standalone mode only)** — on a networked client (`world + 0x7928 != 0`), it is completely skipped `[code]`!
2. **Three Ways an Underwater Queue Teleport Corrupts `player + 0x11e0` `[code][table]`:**
   - **Case 2A — Race / Stale Pre-Teleport Coordinates in `0x0262`:** When a player accepts a Content Finder queue pop while **actively swimming underwater** (sending continuous C2S `0x0637 ClientUnitCommands` every `100–125 ms`), if the server sends `0x00AD(dungeon_world_id, dungeon_spawn)` while its player serializer still holds (or a concurrent `0x0637` packet overwrites!) the player's **open-world underwater `(x, y, z)`** before `0x0262` is built, `0x0262` spawns the player in the dungeon `CScene` at their old open-world coordinates `[code]`.
   - **Case 2B — Omitting `SetPosition` (`type 2`) in `0x0262.entries_98`:** `CUnit::CUnit` (`FUN_140454380`) initializes `unit + 0x11e0 = {0.0f, 0.0f, 0.0f}`. Omitting `SetPosition` (expecting `0x00AD` alone to position the player) snaps `world + 0x7260` to **`{0, 0, 0}`** on `0x019B` `[code]`.
   - **Case 2C — `SetPosition(..., blend = 1)` or `spawn_server_time_ms` Clock Skew:** Blending from `{0, 0, 0}` or evaluating a skewed `unit + 0xd5c` clock (`FUN_14079ab90`) places `player + 0x11e0` far from `dest_pos` during `0x019B` `[code]`.
3. **Why `CLoadScreen` Dismisses Immediately Onto a Grey Void (`FUN_140368740` Vacuous `return 1`) `[code][table]`:**
   - Terrain chunks use `32.0 m` grid indexing centered at chunk `(1024, 1024) = (0.0, 0.0)` (`chunk = floor(coord / 32.0 + 1024.0)`). Every instance in `World.tbl` restricts valid chunks to `[chunkBounds00, chunkBounds01] .. [chunkBounds02, chunkBounds03]`:
     - **`World 3173` (*Protogames Academy*):** `chunkBounds = [48, 48] .. [1103, 191]` (`Z` spans `-31,232 .. -26,656 m`). `{0, 0, 0}` (`chunk (1024, 1024)`) and open-world coordinates near `Z > -26,656` lie **completely outside `chunkBounds`** `[table]`!
     - **`World 1149` (*Hycrest Insurrection*):** `chunkBounds = [933, 950] .. [972, 991]` (`{0, 0, 0}` is outside bounds) `[table]`.
     - **`World 3180` (*Fragment Zero!*):** `chunkBounds = [1300, 800] .. [1360, 860]` (`{0, 0, 0}` is outside bounds) `[table]`.
   - When `world + 0x7260` lies outside `chunkBounds`, `CScene` queues **zero** `.area` chunks into its active-chunk linked list `scene + 0x918` (`param_1[0x123]`). In `CScene::IsTerrainReady` (`FUN_140368740`, `vtable + 0xa0`):
     ```c
     lVar3 = scene->active_chunks_918; // NULL when world+0x7260 is outside chunkBounds!
     while (true) {
       if (lVar3 == 0) return 1;       // VACUOUS TRUE: "all 0 chunks are loaded"!
       ...
     }
     ```
     `FUN_140368740` **immediately returns `1`**, `FUN_1403e8000` sets `0x10` and sends `0x00F2 WorldLoaded(zone_id = 0)`, the server answers `0x0061 WorldEntered`, `CLoadScreen` closes, and the player stares into an **empty grey void** — while `FUN_1403a25c0` (`0x1403a595a`) gets `0` from `vt[+0x1b8]` and cannot exit `Swim` mode `[code]`!

### 2.3 Mechanism 3: Persisting Underwater `SetMode(1)` / `SetState(0x280)` / `SetPlatform` or Dropping `0x0636 SetControlledUnit` `[code]`

If the server copies the player's live open-world movement fields directly into the post-`0x00AD` `0x0262.entries_98` (or omits/mis-orders `0x0636`):

1. **Stale `SetPlatform(parent_unit_id)` (`type 1`, Channel `0`):**
   - If the player was standing/swimming on or near a platform unit (`unit + 0xf30 = parent_id`) and `SetPlatform(parent_id)` is echoed into the new world's `0x0262`, either `parent_id` does not exist (`unit + 0xf00 == NULL`, interpreting platform-local offsets around `{0, 0, 0}` in world space!) or `parent_id` collides with an unrelated creature/prop ID in the new instance (`FUN_1405b4f50` / `FUN_1405b5070` multiplies `SetPosition` by that unit's world matrix `parent + 0x11f0..0x1220`, flinging the player and camera into the void) `[code]`.
2. **Missing, Early, or Stale-Mount `0x0636 SetControlledUnit`:**
   - During the loading screen (`world + 0x7b48 != 0x7f`), `CWorld::Update` (`FUN_1403e85d0`) takes its loading `else` branch and `FUN_1403a25c0` (local-player physics + water/land mode transition) **never runs** `[code]`.
   - After `0x0061`, `FUN_1403a25c0` runs **only** when the player holds control (`unit + 0xd50 == 1`, granted by `0x0636 -> FUN_14057a450`). If `0x0636` was sent *before* `0x019B` (ignored because `world + 0x6490 == 0` in `FUN_14057a630`), omitted on transfer, or sent with a pre-teleport mount/vehicle `unit_id` that does not exist in the dungeon (parking `world + 0x6480 = old_mount_id` without ever activating `player + 0xd50`), `FUN_1403a25c0` **never executes** — leaving a carried-over `SetMode(1)` (`Swim`, `+1.0 m` vertical visual offset in `FUN_1405b5070`) and `SetState(0x280)` (`InWater | Pitch3DMode`) permanently stuck `[code]`!
3. **First-Frame Physics Input When `SetMode(1)` Is Sent in `0x0262`:**
   - Even when `0x0636` is sent properly, `FUN_1403a25c0` (`0x1403a2817..0x1403a2847`) feeds `is_swimming = (unit->mode_1088 == 1)` (`[RSP + 0x7c]`) into the physics step (`world->phys_6fc0->vt[+0x28]` at `0x1403a5876`) *before* `vt[+0x1b8]` re-evaluates water depth at `0x1403a595a`. Carrying over `SetMode(1)`, non-zero 3D underwater `SetVelocity`/`SetMove`, or non-zero underwater pitch (`SetRotation.y`) disables ground-snap on the initial step and tilts orientation until the next tick `[code]`.

### 2.4 Mechanism 4: Spawning Below Terrain (`0x00FC BelowWorldReport`) or Below Chunk Water Level (`WorldWaterFog.tbl`) `[code][table]`

- **Below-Terrain Spawn (`0x1403a5cf8..0x1403a5f75`):**
  - If the server carries over a negative vertical offset (e.g. underwater depth relative to surface, or a slightly low `Y`) such that `pos.y < terrain_y - epsilon - half_height` (`0x1403a5d15..0x1403a5d24`), `FUN_1403a25c0` casts an upward ray (`CScene::vt[+0x1a8]`, mask `0x4041`) from `pos.y + half_height` to `terrain_y`. When no floor hit reconciles it (`0x1403a5ea3`), the client snaps camera target `Y` to `terrain_y - half_height`, sends **C2S [0x00FC BelowWorldReport](../protocol/0x00FC-BelowWorldReport.md)** (`0x1403a5f15..0x1403a5f5f`), and latches `*(uint32 *)(world + 0x1b80) = 1` `[code]`. Beneath single-sided dungeon floor meshes (which back-face cull when viewed from below), the camera sees only the sky/fog backdrop — a **grey void** `[code]`.
- **Sub-Water-Table Camera Fog (`FUN_140387910` & `WorldWaterFog.tbl`):**
  - In `FUN_140387910` (the chunk point query backing `CScene::vt[+0x1b8]`), if a chunk has water quad data or base water flag (`chunk + 0x460 & 1`) with `water_surface_y > camera_y`, `CScene::Render` sets `scene + 0x10f0 = 1` and applies `WorldWaterFog.tbl` (`fogStartUW = 0..1 m`, `fogEndUW = 2..160 m`, e.g. `row 5` `fogEndUW = 2.0 m`, `row 7` `35.0 m`, `row 3/4` `70.0 m`), shrouding geometry beyond `fogEndUW` in solid underwater fog `[code][table]`.

### 2.5 Mechanism 5: `CLoadScreen::Update` (`FUN_1400344d0`) Dismissal Gates `[code]`

`CLoadScreen::Update` (`FUN_1400344d0`, lines 1844–1864) dismisses the loading screen and hands rendering back to `CWorld` (`FUN_140048100(loadScreen, world, 1)`) **only when all six conditions hold simultaneously**:

1. `CWorld::CheckLoadComplete` (`FUN_1403e8000`, `world->vt[+0x28]`) returns **`1`** (`world + 0x7b48 == 0x7f`) `[code]`.
2. `world + 0x78 != NULL` (`local_player` assigned by `0x019B`) **and** `*(player + 0x16e8) != NULL` (player `.m3` actor constructed) `[code]`.
3. `world + 0x7198` (`CCinematicManager`, `plVar3[0xe33]`) has no active blocking cinematic (`+0x1c == 0 && +0x24 == 0 && +0x1f0 == 0`) `[code]`.
4. `CScene::IsReady` (`scene->vt[+0x98]`, `FUN_1403682c0`) returns non-zero `[code]`.
5. **`world + 0x6490 != NULL` (`plVar3[0xc92]`, `controlled_unit` pointer)** — Note: `0x019B` initializes `world + 0x6490 = player`, **but [0x0639 ControlRevoked](../protocol/0x0639-ControlRevoked.md)** (`FUN_14057a7e0`) clears control; if `world + 0x6490` is ever `NULL` without a matching `0x0636`, `CLoadScreen` **never dismisses** `[code]`!
6. `CScene::IsTerrainReady` (`scene->vt[+0xa0]`, `FUN_140368740`) returns non-zero (and any optional fade timer `loadScreen + 0x68` has finished) `[code]`.

---

## 3. `CWorld`, `CScene` & `CLoadScreen` Lifecycle Across `0x00AD` `[code][table][lua]`

When the client is already in `world` and receives S2C [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md), world dispatcher `FUN_1403ec6a0` (`0x1403eee2c`) invokes **`FUN_1403b6de0(world, pkt)`** (it does **not** destroy `CWorld` `DAT_140c65898`; it tears down world-scoped state in place and swaps `CScene` via `FUN_1403e70d0`) `[code]`:

### 3.1 Exact State Reset vs. Preserved by `FUN_1403b6de0` -> `FUN_1403e70d0` `[code][table][lua]`

| Subsystem / `CWorld` Offset | Action on In-World `0x00AD` | Consequence for Server |
|---|---|---|
| **All `CUnit`s (`world + 0x6f30` / `+0x6f08`)** | Destroyed in loop via `FUN_1403d9590`; `world + 0x78` (`local_player`) and `world + 0x6490` (`controlled_unit`) zeroed (`lines 652–658`) `[code]`. | Server **must** re-send `0x0262` (with any fresh or reused `unit_id`), `0x019B`, and `0x0636` for the player and all AOI units/bots `[code]`. |
| **`CScene` (`world + 0x7248`) & Map (`+0x7240`, `+0x7250`)** | Old `CScene` released (`0x1403e763a`); new `0x1860`-byte `CScene` (`FUN_140351a20` / `FUN_140353720`) created from `World.tbl` (`FUN_14024acc0(world_id)`) `[code][table]`. | Old map geometry, skyboxes, water quads, and `WorldWaterFog` state are completely discarded `[code]`. |
| **Physics Controllers (`world + 0x6fc0..+0x6fe0`) & AABBs (`+0x6ff0..+0x7028`)** | All 5 `FUN_1407b6140` collision/physics controllers recreated on the new `CScene`; player AABB loaded from **`GF 1059`** (`0x423`: `{0.8, 2.6, 0.8}` m), mount/vehicle AABB from **`GF 1060`** (`0x424`: `{0.75, 3.0, -1.0, 2.5}` m), sprint spell from **`GF 1084`** (`0x43c`: `Spell4 6648` in `FUN_1403a0980`) `[code][table]`. | Physics world is cleanly bound to the new `CScene` `[code]`. |
| **3D Streaming Focal Point (`world + 0x7260..+0x726c`)** | Seeded to `{pkt.x, pkt.y, pkt.z, 0}` in `FUN_1403e70d0` (`lines 3672–3675`), **then overwritten by `0x019B` (`FUN_1403b5ad0`) with `player + 0x11e0`** `[code]`. | **`0x00AD` `(x, y, z)` and `0x0262` `SetPosition` `(x, y, z)` MUST match** (§2.2) `[code]`. |
| **Load Flags (`world + 0x7b48`), `0x00F1` Gate (`+0x6420`), Difficulty (`+0x6424`), Zone (`+0x7150`)** | `world + 0x7b48 = 0` (`line 3688`), `world + 0x6420 = 0`, `world + 0x6424 = 2` (`None`), `world + 0x7150 = 0`, `world + 0x74f4 = 0` (`lines 756–760`) `[code]`. | Server **must** send [0x00F1 WorldSettings](../protocol/0x00F1-WorldSettings.md) on every `0x00AD` transfer (sets `+0x6420 = 1` so `0x00F2` can fire, and sets `+0x6424 = difficulty`) `[code]`. |
| **`CHazardManager` (`DAT_140c659a8`) & Breath / Hazard HUD (`hazards.lua`)** | `FUN_1404a5f90(DAT_140c659a8)` (`line 681`) wipes all active client hazards; Apollo `"ChangeWorld"` (`line 770`) runs `Hazards:ClearInterface()` (`hazards.lua:48`), destroying all hazard & breath meter bars `[code][lua]`. | Client hazard/breath UI is wiped automatically on `0x00AD`, **provided the server stops its own breath/hazard tick timers** so no late `0x0935(stat=19, <100)` or `0x010A` arrives after `0x00AD` `[code][lua]`! |
| **`CLootManager` (`world + 0x7d90`) & `CPublicEventClientManager` (`DAT_140c65b78`)** | Wiped via `FUN_1405fe120` (`line 649`) and `FUN_140575c50` (`line 678`); `PendingWorldRemovalCancel` (`line 651`) and `P2PCancelTrade(1)` (`line 769`) emitted `[code]`. | Send dungeon `0x0112 PublicEventJoin` **after** `0x00AD` (and after `0x0061` / `0x05BF`) `[code]`. |
| **`CLoadScreen` (`0x500` bytes, `FUN_140033e00` / `FUN_1400360f0`)** | Allocated and pushed via `FUN_140048100(world, loadScreen, 1)` whenever `*(int *)(world + 0x28) != 4` (`lines 767–800`); loads `World.screenPath` + `World.screenModelPath` and rotates tips every **`GF 1087`** (`0x43f`: `15,000 ms`) `[code][table]`. | Automatically displays the destination `World.tbl` loading screen until `0x00F2 -> 0x0061` and all §2.5 gates pass `[code][table]`. |
| **Spell & Ability Containers (`world + 0x7D10`, `+0xAA8` `AbilityBook`, `+0x1588` thresholds, `+0xA90` `location == 4` active abilities, `+0x10E8` floating bars, `+0x1480` context shortcuts)** | **WIPED** by `FUN_1403e5ae0`, **`FUN_1403baba0`** (`+0xAA8`), `FUN_1403bf780` (`+0x1588`), **`FUN_1403b7f50`** (`+0xA90`), `FUN_1403c2230` (`+0x10E8`), and `FUN_1403ba4a0` (`+0x1480`) inside `FUN_1403b6de0`, while `0x019B` (`FUN_1403c9f30`) resets `world + 0x6D90` (`stanceMgr + 0x30 = 4`) `[code]`. | **After `0x019B`**, server **must** re-send [0x01A0 AbilityBook](../protocol/0x01A0-AbilityBook.md), [0x0111 ItemAdd](../protocol/0x0111-ItemAdd.md) (`location = 4, reason = 49` for all active LAS/mount abilities **and** unlocked class active innate `Spell4Base` IDs — otherwise `FUN_1405c8ec0` wipes the `R` button icon!), and [0x019F StanceChanged](../protocol/0x019F-StanceChanged.md) (`{stance_index}`), plus [0x0176](../protocol/0x0176-ContextSpellShortcut.md) if applicable; see [ui-lifecycle.md](ui-lifecycle.md#62-what-clears-r-and-active-abilities-on-an-in-world-0x00ad-transfer-code) `[code][table]`. |
| **`CUIManager` (`world + 0x7340`), HUD Strata, Addons, `CDatacubeManager` (`DAT_140c659b0`), `CZoneCompletionManager` (`DAT_140c65a20`), `world + 0x1bf0` (player faction), `CMatchingManager` (`DAT_140c65b98`), `CGroupManager` (`+0x6c10`), `CCharacterNameCache` (`+0x67e8`), Inventory/XP/Quests/LAS (`+0x6dec`)** | **PERSIST** in memory across `0x00AD` (`FUN_14053b3c0` clears only `world + 0x7550` subzone names) `[code]`. | **NEVER re-send [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) on an in-world `0x00AD` transfer:** `0x025E` (`FUN_1403b5f80`) fires `"CharacterCreated"` into surviving `ClassResources.lua` (`self.xmlDoc == nil`), crashing `ClassResources.lua:646`; see [ui-lifecycle.md](ui-lifecycle.md#4-part-a-diagnosis-why-classresourceslua646-crashes-on-warrior--how-to-prevent-it-codelua) `[code][lua]`. Likewise, [0x00E0 ZoneCompletionSnapshot](../protocol/0x00E0-ZoneCompletionSnapshot.md) need **not** be re-sent on in-world `0x00AD` (and on initial login **must** follow `0x019B` once `world + 0x1bf0 != NULL`; see [lore.md](lore.md)) `[code]`. |

### 3.2 The Seven `world + 0x7b48` Load Bits (`FUN_1403e8000` & `FUN_1403c74d0`) `[code][table]`

| Bit | Condition in `FUN_1403e8000` / `0x0061` | Required Server Message(s) |
|---|---|---|
| `0x01` | `CScene::IsReady` (`scene->vt[+0x98]`, `FUN_1403682c0`) != `0` | None after `0x00AD` `[code]`. |
| `0x02` | `world + 0x78 != NULL` **and** `*(player + 0x16e8) != NULL` (player model built) | Player `0x0262` (valid race/sex/class/appearance) + `0x019B` `[code]`. |
| `0x04` | Immediate on `World.type` $\notin \{2, 5, 7, 8\}$; on housing/warplot sky maps (`0x1a4` mask), waits for `0x04DF` + `0x04E1` (`FUN_1405b19b0() == 0`) | `0x04DF` + `0x04E1` on `World.type` `2, 5, 7, 8` only; none on open-world (`0`) or dungeon (`1, 3, 6, 11`) maps `[code][table]`. |
| `0x08` | Reticle/bracket `.m3` assets loaded (`world + 0x73f8`, `FUN_1406095e0`) | None (local archive load) `[code]`. |
| `0x10` | `vt[+0x98] != 0`, **`world + 0x6420 != 0`**, `vt[+0xa0]` (`FUN_140368740` terrain chunks around `world + 0x7260`) != `0`, and pending loaders (`world + 0x6d70`) empty -> client sends **C2S [0x00F2 WorldLoaded](../protocol/0x00F2-WorldLoaded.md)** (`zone_id = *(world + 0x7150)`) | **[0x00F1 WorldSettings](../protocol/0x00F1-WorldSettings.md)** (sets `world + 0x6420 = 1`) + matching `0x00AD` / `0x0262` coordinates `[code]`. |
| `0x20` | Set by [0x0061 WorldEntered](../protocol/0x0061-WorldEntered.md) handler (`FUN_1403c74d0`) | **[0x0061 WorldEntered](../protocol/0x0061-WorldEntered.md)** in reply to `0x00F2` `[code]`. |
| `0x40` | Set immediately by `0x0061` (`FUN_1403c74d0`) if no entry cinematic is playing, else by `FUN_1405cc090` on cinematic end | None after `0x0061` -> `world + 0x7b48` reaches **`0x7f`** (`GameLib.IsCharacterLoaded() == true`, `PlayerEnteredWorld` fired) `[code]`. |

---

## 4. Client Water Physics, Swim Mode (`SetMode` / `SetState` / `SetPlatform`), Breath (`0x0935`) & Hazards (`0x0109`) `[code][table][lua]`

### 4.1 How the Client Enters and Leaves `Swim` Mode (`FUN_1403a25c0` `0x1403a58f6..0x1403a5ca6`) `[code]`

When the local player controls their unit (`unit + 0xd50 == 1`, `world + 0x7b48 == 0x7f`) and stands inside a valid loaded terrain chunk (`CScene::vt[+0x1b8]` returns non-zero at `0x1403a595a`), `FUN_1403a25c0` computes the next movement mode `R13D` (`0 = Land`, `1 = Swim`, `3 = Fly`) and state flags `R15D` every frame:

1. **Fly Check (`0x1403a596b`):** `FUN_14039e130(world)` -> if flying is active, `R13D = 3` (`Fly`), else checks `FUN_14047bf60(player)` (forced land override -> `R13D = 0`) `[code]`.
2. **Water Submergence & `Swim` (`R13D = 1`) vs. `Land` (`R13D = 0`) Hysteresis (`0x1403a5999..0x1403a5a43`):**
   - `vt[+0x1b8]` populates `terrain_y` (`[RBP + 0x100]`) and `water_surface_y` (`[RBP + 0x170]`, `0` / `-FLT_MAX` if dry).
   - **Entering `Swim` (`0x1403a59d8..0x1403a59fb`):** if `unit_y < water_surface_y` **and** `(water_surface_y - terrain_y) > submerge_depth_threshold` (`XMM10` = `[RSP + 0x68]`, scaled from unit height), sets `R13D = 1` (`Swim`) `[code]`.
   - **In shallower water (`0x1403a5a1e..0x1403a5a35`):** with a move held (`R12D != 0`, the frame's own move) and `(unit_y + middle) < water_surface_y` (`[RSP + 0x48]`), `R13D = 1` too; otherwise (or on dry land where no water plane exists above `unit_y`), sets **`R13D = 0` (`Land`)** `[code]`. Both heights are in [swimming.md](swimming.md) §1.
3. **State Bits Computed (`0x1403a5a67..0x1403a5ca6`):**
   - `0x001` (`Stationary`) when `|velocity|^2 < threshold` and no move is held (`R12D == 0`); `0x002` (`Moving`) when `|move|^2 > threshold` `[code]`.
   - **`0x080` (`Pitch3DMode`, bit 7 at `0x1403a5ad0`):** set iff `R13D == 1` (`Swim`) or `R13D == 3` (`Fly`) (`((R13D - 1) & ~2) == 0`) `[code]`.
   - `0x100` (`Grounded`, bit 8 at `0x1403a5b27`) when on ground (`RSI + 0x88 == 0 && R13D != 3` and bit 7 clear); `0x004`/`0x008` (`Airborne`/`Falling`), `0x040` (`Jumping`), `0x800` (`Sprinting`) `[code]`.
   - **`0x200` (`InWater`, bit 9 at `0x1403a5ca6`):** set whenever `water_surface_y > unit_y` (even when wading in shallow water with `R13D == 0`!) `[code]`.
4. **Outgoing C2S `0x0637` Batch (`0x1403a60da..0x1403a6200`):** queues `SetTime(0)`, `SetPlatform(1)`, `SetPosition(2)`, `SetVelocity(8)`, `SetMove(11)`, `SetRotation(14)` (`pitch = 0, roll = 0` at `0x1403a61e8`), `SetState(24)` (`FUN_14079a810`), and — whenever `R13D != unit->mode_1088` — `SetMode(27)` `[code]`.

### 4.2 Why `reset_commands = 1` (`FUN_1405b3cf0`) Does **NOT** Clear `Swim` Mode, `InWater` State, or `Platform` `[code]`

A critical pitfall in both `0x0636` (`reset_commands = 1`) and `0x0638` (`reset_commands = 1`) is assuming `reset_commands = 1` resets a unit to dry-land defaults. Decompilation of **`FUN_1405b3cf0`** proves the exact opposite:

1. `FUN_1405b3cf0` clears the 8 active `EntityCommand` channel tracks (`unit + 0x10f0`), **reads the unit's current fields**, and immediately pushes static snapshot commands back onto Channels `1, 2, 3, 4, 6, 7`:
   - Channel `1`: `SetPosition(unit + 0xf40, blend = 0)` (`type 2`)
   - Channel `2`: `SetVelocity(unit + 0xf90, blend = 0)` (`type 8`)
   - Channel `3`: `SetMove(unit + 0xfa0, blend = 0)` (`type 11`)
   - Channel `4`: `SetRotation(unit + 0xfc0, blend = 0)` (`type 14`, **preserving underwater pitch**!)
   - Channel `6`: **`SetState(*(uint32 *)(unit + 0x1070))` (`type 24`, preserving `0x280 = InWater | Pitch3DMode`!)**
   - Channel `7`: **`SetMode(*(uint32 *)(unit + 0x1088))` (`type 27`, preserving `1 = Swim` at `0x1405b3ddf`!)**
2. **Channel `0` (`SetPlatform`, `type 1`) is never touched by `FUN_1405b3cf0`**, leaving `unit + 0xf30` (`platform_unit_id`) and `unit + 0xf00` (`platform_ptr`) bound to any old platform `[code]`!
3. Likewise, `0x0636` (`FUN_14057a450`) only queues `SetTime(0)` + `SetPosition(blend = 0)` — it does **not** clear `unit + 0x1088`, `unit + 0x1070`, or `unit + 0xf30` `[code]`.

Therefore, **explicit `EntityCommand` overrides are mandatory** whenever teleporting a unit out of water or off a platform (§5.1–§5.2) `[code]`.

### 4.3 Breath Meter (`0x0935 UnitStatFloat` `stat = 19`) & Water Hazards (`0x0109..0x010B`) `[code][table][lua]`

1. **Breath Is Driven Entirely by the Server (`0x0935`, `stat = 19`) `[code][lua]`:**
   - `CUnit` stores current breath as a `float` at **`unit + 0x44`** (initialized to `100.0f`, max breath returned by `CUnit::vt[+0x60]` = `100.0f`) `[code]`.
   - S2C [0x0935 UnitStatFloat](../protocol/0x0935-UnitStatFloat.md) (`stat = 19`) dispatches through `FUN_1403d9a60` to `CUnit::vt[+0x68]` = **`FUN_140466490(unit, value)`** (`0x140466490`):
     ```c
     *(float *)(unit + 0x44) = value;
     if (*(int *)(unit + 0xd50) != 0) { // locally controlled unit!
       float maxBreath = player->vt_0x60(); // 100.0f
       FireApolloEvent("BreathChanged", (int64)value, (double)maxBreath, 0, 0);
     }
     ```
   - In Carbine's stock UI (`UI\Hazards\hazards.lua`, lines 200–225), `Hazards:OnBreathChanged(nBreath)` **destroys and hides the Breath meter iff `nBreath == 100`** (`nBreathMax`), and otherwise creates/shows the flashing Breath bar (`ProgressBar:SetProgress(nBreath)`) `[lua]`.
   - **Ordering note with `0x0636`:** Notice `if (*(int *)(unit + 0xd50) != 0)` in `FUN_140466490`! On a **same-world teleport** (`0x0639 -> 0x0638 -> 0x0636`), `unit + 0xd50` is `0` while control is revoked — so `0x0935(player_id, stat = 19, value = 100.0f)` **must be sent AFTER `0x0636 SetControlledUnit`** (once `unit + 0xd50 == 1`), otherwise `"BreathChanged"` is not emitted and the Breath bar stays frozen on screen `[code][lua]`!
   - On a **cross-world `0x00AD` transfer**, `"ChangeWorld"` automatically calls `Hazards:ClearInterface()` (`hazards.lua:48`), wiping the Breath bar immediately — **as long as the server cancels its underwater breath-drain / drowning damage timer** before `0x00AD` so it does not send a late `0x0935(stat=19, <100)` or [0x092F PlayerHealth](../protocol/0x092F-PlayerHealth.md) (`flags & 0x200` suffocation) after the player arrives in the dungeon `[code][lua]`!
2. **Environmental / Water Hazards (`Hazard.tbl`, `0x0109..0x010B`) `[code][table][lua]`:**
   - Toxic/poison/lava/deep-water volumes in `Hazard.tbl` (`228` rows; `hazardTypeEnum`: `0` Radiation, `1` Temperature, `2` Proximity, `3` Timer, etc.; linked to `WorldWaterType` `6/10` PoisonLake, `8` Lava) are managed on the client by `CHazardManager` (`DAT_140c659a8`) via [0x0109 HazardNotify](../protocol/0x0109-HazardNotify.md) (`FUN_1404a6560`: `action = 0` `"HazardEnabled"`, `1` `"HazardRemoved"`, `3` `FUN_1404a5f90` clear all) and [0x010A HazardStateUpdate](../protocol/0x010A-HazardStateUpdate.md) (`"HazardUpdated"`) `[code][table][lua]`.
   - Cross-world `0x00AD` calls `FUN_1404a5f90(DAT_140c659a8)` automatically; **same-world teleports** out of a hazard volume must send **`0x0109(hazard_id, action = 1)`** (or `action = 3` to clear all active hazards) and stop server hazard ticks `[code]`.

---

## 5. Normative Server Sequences & Packet Contracts `[code][table][lua]`

### 5.1 Cross-World Map Transfer (Dungeon Queue Pop, Instance Portal, Recall, Exit) `[code][table][lua]`

Before building **any** post-transfer packet on the server:

1. **Server-Side Pre-Transfer Cleanup (Mandatory When Source Was Underwater or Mounted):**
   - Cancel any active underwater breath-drain / drowning task and any zone `Hazard` tick task on the player (`[code][lua]` — prevents post-`0x00AD` `0x0935` breath bars on dry land). Set server-side `breath = 100.0f`.
   - If the player was mounted (`kind 7` hoverboard skimming water or ground mount) or seated in an open-world vehicle (`kind 3`), dismount/eject server-side before spawning in the instance (`World.flags` / dungeon mount rules; ensures `0x0636` targets the player's own `unit_id`, never a vanished vehicle `unit_id`) `[code]`.
   - Update the player's server-side `(world_id, position, yaw)` to the **destination spawn** (above terrain floor, inside `World.chunkBounds00..03`) and reset server-side `movement_mode = 0` (`Land`), `movement_state = 0x00000101` (`Stationary | Grounded`), `platform_unit_id = 0`, `velocity = {0, 0, 0}`, `move = {0, 0, 0}`, `pitch = 0.0f`, `roll = 0.0f` — and ignore any in-flight C2S `0x0637` packets from the old map until C2S `0x0635 ControlAck(new_token)` arrives `[code]`!

2. **Ordered S2C / C2S Wire Sequence (`[code]`):**

   | Step | Dir | Opcode | Required Fields & Invariants |
   |---|---|---|---|
   | 1 | S2C | *(If Content Finder entry)* [0x0427](../protocol/0x0427-GroupJoined.md) + [0x0598](../protocol/0x0598-CharacterNameLookupRecord.md) + [0x0466](../protocol/0x0466-GroupMemberStats.md) + [0x0467](../protocol/0x0467-GroupMemberLocation.md) + [0x05C6](../protocol/0x05C6-MatchJoined.md) + [0x05E3](../protocol/0x05E3-QueueState.md) | Instance group (`flags = 0x0008`), bot name cache, phase masks (`1, 1`), `game_map_id`, `current_match_type = 1` (see [group-finder.md](group-finder.md#61-phase-a--instance-group--match-binding-before-0x00ad-code)) `[code]`. |
   | 2 | S2C | **[0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md)** | `world_id = dest_world_id`, `unknown_4[0..2] = {dest_x, dest_y, dest_z}` (valid chunk inside `World.chunkBounds`, above floor), `[3..4] = {0.0f, 0.0f}`. Swaps `CScene`, wipes units/hazards/loot/PEs, seeds `world + 0x7260`, pushes `CLoadScreen` `[code][table]`. |
   | 3 | S2C | [0x0171 PlayerPhaseMasks](../protocol/0x0171-PlayerPhaseMasks.md) + **[0x00F1 WorldSettings](../protocol/0x00F1-WorldSettings.md)** | Phase `{1, 1}`; `0x00F1` sets `world + 0x6420 = 1` (unblocking `0x00F2`) and `world + 0x6424 = difficulty` (`0` Normal / `1` Veteran) `[code]`. *(If `World.type` $\in \{2, 5, 7, 8\}$, also send `0x04DF` + `0x04E1` for bit `0x04`.)* |
   | 4 | S2C | **[0x0262 RegisterWorldUnit](../protocol/0x0262-RegisterWorldUnit.md)** *(local player)* | `unit_kind = 20`, `spawn_server_time_ms = server_tick_ms`, and **`entries_98` from the table below** (`dest_pos` **identical** to `0x00AD` with `blend = 0`, `SetMode(0)`, `SetState(0x101)`, zero pitch, no stale `SetPlatform`) `[code]`. |
   | 5 | S2C | **[0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md)** | `unit_id = player_unit_id`. Sets `world + 0x78` and `world + 0x6490`, zeroes `world + 0x1b80`, rebuilds `world + 0x6D90` (`stanceMgr + 0x30 = 4` via `FUN_1403c9f30`), and **copies `player + 0x11e0` into `world + 0x7260`** (kept on `dest_pos` because Step 4 matched Step 2!) `[code]`. |
   | 5b | S2C | **[0x01A0 AbilityBook](../protocol/0x01A0-AbilityBook.md)** + **[0x0111 ItemAdd](../protocol/0x0111-ItemAdd.md)** (`location = 4, reason = 49`) + **[0x019F StanceChanged](../protocol/0x019F-StanceChanged.md)** | **Must follow Step 5 (`0x019B`); NEVER re-send `0x025E`!** Restores `world + 0xAA8` (`0x01A0`), `world + 0xA90` (`0x0111` `location = 4` for LAS/mount abilities **plus** unlocked class innate `Spell4Base` IDs), and active stance (`0x019F {stance_index}`); see [ui-lifecycle.md](ui-lifecycle.md#63-normative-retail-server-contract-for-r-gcbar-2--abilities-codetable) `[code][table]`. |
   | 6 | S2C | **[0x0636 SetControlledUnit](../protocol/0x0636-SetControlledUnit.md)** | **Must follow Step 5 (`0x019B`).** `token = new_control_token`, `reset_commands = 0` (channels are already clean from Step 4), `unit_id = player_unit_id`. Client replies with C2S `0x0635 ControlAck(new_control_token)` `[code]`. |
   | 7 | S2C | `0x0262` *(party bots, parent platforms/vehicles first, then AOI NPCs/props)* | Spawn party bots (`unit_kind = 20`) and entrance NPCs/props `[code]`. |
   | 8 | C2S -> S2C | [0x00F2 WorldLoaded](../protocol/0x00F2-WorldLoaded.md) -> **[0x0061 WorldEntered](../protocol/0x0061-WorldEntered.md)** | Client streams chunks around `world + 0x7260` and sends `0x00F2`; server answers `0x0061` -> `world + 0x7b48 = 0x7f`, `CLoadScreen` dismisses onto the rendered destination map `[code]`. |
   | 9 | S2C | *(If Content Finder)* [0x05BF MatchEntered](../protocol/0x05BF-MatchEntered.md) + [0x0112 PublicEventJoin](../protocol/0x0112-PublicEventJoin.md) + [0x0135](../protocol/0x0135-PublicEventAuxValueUpdate.md) | Marks `in_game_instance = 1` and starts dungeon Public Event UI `[code]`. |

3. **Mandatory Local-Player `0x0262.entries_98` Commands on Dry-Land Spawn (`[code]`):**

   | Order | `EntityCommand` `type` | Channel | Required Value | Why It Is Required (`[code]`) |
   |---|---|---|---|---|
   | 1 | `0` (`SetTime`) | *(cursor)* | `time_ms = spawn_server_time_ms` | Aligns `entries_98` timestamp cursor with `spawn_server_time_ms` (`+0x90`) in `FUN_1404586e0` `[code]`. |
   | 2 | `2` (`SetPosition`) | `1` | `pos = {dest_x, dest_y, dest_z}`, **`blend = 0`** | Sets `player + 0x11e0` immediately so `0x019B` (`FUN_1403b5ad0`) keeps `world + 0x7260` on the destination chunk (preventing the §2.2 grey void) `[code]`. |
   | 3 | `14` (`SetRotation`) | `4` | `rot = {dest_yaw, 0.0f, 0.0f}`, **`blend = 0`** | Seeds `camera + 0x34` yaw in `0x019B` and **zeroes any underwater 3D pitch** `[code]`. |
   | 4 | `8` (`SetVelocity`) | `2` | `vel = {0.0f, 0.0f, 0.0f}`, `blend = 0` | Clears any pre-teleport 3D swim/fall velocity `[code]`. |
   | 5 | `11` (`SetMove`) | `3` | `move = {0.0f, 0.0f, 0.0f}`, `blend = 0` | Clears normalized movement input vector `[code]`. |
   | 6 | `24` (`SetState`) | `6` | `state = 0x00000101` (`Stationary \| Grounded`) | Clears `0x200` (`InWater`), `0x080` (`Pitch3DMode`), `0x004`/`0x008` (`Airborne`/`Falling`), and `0x800` (`Sprinting`) `[code]`. |
   | 7 | `27` (`SetMode`) | `7` | **`mode = 0` (`Land`)** | Ensures `unit + 0x1088 == 0` (`Land`) from frame 0 (`CUnit::CUnit` defaults `+0x1088 = 0`; never emit `SetMode(1)` unless the destination is genuinely deep water — see §5.3) `[code]`. |
   | *(omit)* | *(Omit `1` `SetPlatform`, or send `SetPlatform(0)`)* | `0` | `platform_id = 0` (`CUnit::CUnit` zeroes `+0xf30 = 0`) | Never carry over a pre-teleport `platform_id` unless the destination spawn is on a platform unit **already registered** via `0x0262` in the new world `[code]`. |

### 5.2 Same-World Teleport Out of Water or Off a Platform (Without `0x00AD`) `[code][lua]`

When teleporting a player within the **same** `world_id` (e.g. an internal dungeon teleporter pad, `/stuck` recall within the same map, or GM teleport while swimming) without `0x00AD`:

1. **S2C [0x0639 ControlRevoked](../protocol/0x0639-ControlRevoked.md)** (empty body): sets `unit + 0xd50 = 0` and `unit + 0xd58 = 1` so `FUN_14057a830` accepts S2C `0x0638` on the player unit `[code]`.
2. **S2C [0x0638 UnitCommands](../protocol/0x0638-UnitCommands.md)** (`unit_id = player_unit_id`, `time = server_tick_ms`, **`reset_commands = 1`**, `server_controlled = 1`, `command_count = 8`):
   Because `FUN_1405b3cf0` (`reset_commands = 1`) snapshots the unit's **old** `Swim` mode (`1`), `InWater | Pitch3DMode` state (`0x280`), and pitch, and **omits `SetPlatform`** (§4.2), `commands[]` **must explicitly overwrite all seven channels**:
   1. `SetTime(server_tick_ms)` (`type 0`)
   2. **`SetPlatform(0)` (`type 1`, Channel `0`)** — detaches any old platform (`unit + 0xf30 = 0, unit + 0xf00 = NULL`) `[code]`.
   3. **`SetPosition({dest_x, dest_y, dest_z}, blend = 0)` (`type 2`, Channel `1`)** — snaps `unit + 0x11e0` without interpolating through terrain `[code]`.
   4. **`SetVelocity({0.0f, 0.0f, 0.0f}, blend = 0)` (`type 8`, Channel `2`)** `[code]`.
   5. **`SetMove({0.0f, 0.0f, 0.0f}, blend = 0)` (`type 11`, Channel `3`)** `[code]`.
   6. **`SetRotation({dest_yaw, 0.0f, 0.0f}, blend = 0)` (`type 14`, Channel `4`)** — clears underwater pitch `[code]`.
   7. **`SetState(0x00000101)` (`type 24`, Channel `6`)** — replaces `0x280` (`InWater | Pitch3DMode`) with `Stationary | Grounded` `[code]`.
   8. **`SetMode(0)` (`type 27`, Channel `7`)** — replaces `1` (`Swim`) with `0` (`Land`) `[code]`.
3. **S2C [0x0636 SetControlledUnit](../protocol/0x0636-SetControlledUnit.md)** (`token = next_token`, **`reset_commands = 0`**, `unit_id = player_unit_id`): restores `unit + 0xd50 = 1` (and triggers C2S `0x063A ZoneChanged` because `unit + 0xd58` was `1`) `[code]`.
4. **S2C [0x0935 UnitStatFloat](../protocol/0x0935-UnitStatFloat.md)** (`unit_id = player_unit_id`, **`stat = 19`**, **`value = 100.0f`**) **sent AFTER Step 3 (`0x0636`)**: sets `unit + 0x44 = 100.0f` while `unit + 0xd50 == 1`, firing `"BreathChanged"(100, 100)` so `hazards.lua` closes the Breath bar `[code][lua]`.
5. **S2C [0x0109 HazardNotify](../protocol/0x0109-HazardNotify.md)** (`action = 1` per active water hazard, or `hazard_id = 0, action = 3` to clear all) if the player was inside a `Hazard.tbl` volume `[code][lua]`.

### 5.3 Returning *To* an Underwater Open-World Bookmark After Leaving an Instance `[code][lua]`

When a player queued for a Content Finder dungeon while underwater later clicks **"Leave Instance"** (`0x05DA LeaveGame` or physical exit portal -> `0x00AD` back to their saved pre-entry open-world `(world_id, pos, yaw)`):

- **Always match `0x00AD` `(x, y, z)` and `0x0262` `SetPosition(pos, blend = 0)`** on the return transfer as well (§2.2) `[code]`.
- Even if the saved open-world return spot is underwater, **sending `SetMode(0)` + `SetState(0x101)` (or `SetMode(1)` + `SetState(0x281)` if server-verified underwater)** works cleanly once the open-world chunk streams in around `world + 0x7260`: on the first post-`0x0061` frame after `0x0636`, `FUN_1403a25c0` (`0x1403a595a..0x1403a59fb`) queries the loaded open-world water plane (`vt[+0x1b8]` != `0`), detects `unit_y < water_surface_y` and `water_depth > threshold`, and smoothly enters `Swim` (`SetMode(1)`, `SetState(0x281)`) via C2S `0x0637`, while `CScene::Render` (`FUN_14036e3a0`) activates underwater `WorldWaterFog` geometrically `[code]`. Only *after* `0x0061` should the server resume underwater breath drain (`0x0935` `stat = 19`) if the player remains submerged `[code][lua]`.

---

## 6. Proven vs. Server-Only (`[unproven]`) Summary

| Aspect | Status | Provenance / Server Guidance |
|---|---|---|
| Swim/water state (`unit+0x1088`, `unit+0x1070`, `unit+0x44`, `CHazardManager`) never gates map loading or `CScene::Render` | **Proven** | `[code]` Binary-wide `INSGREP` (`0x1088]`, `0x7228]`, `0x7260]`, `0x6fc0]`) + `FUN_1403e8000`, `FUN_1400344d0`, `FUN_14036e3a0`. |
| Geometric per-frame underwater fog (`scene+0x10f0 = (water_y - cam_y > 0)`) & `CScene` replacement on `0x00AD` | **Proven** | `[code][table]` `FUN_14036e3a0`, `FUN_140367b30`, `FUN_140354930`, `FUN_1403e70d0`, `WorldWaterType.tbl`, `WorldWaterFog.tbl`. |
| All 5 grey-void & stuck-swim mechanisms (`0x00AD` omission + `0x1403a595a` abort; `0x019B` `world+0x7260` overwrite + `FUN_140368740` vacuous `return 1`; stale `SetMode(1)`/`SetPlatform`/missing `0x0636`; `0x00FC` sub-terrain `Y`; `CLoadScreen` `+0x6490` gate) | **Proven** | `[code][table]` `FUN_1403a25c0`, `FUN_1403b5ad0`, `FUN_140368740`, `FUN_1400344d0`, `World.tbl` `chunkBounds00..03`. |
| `FUN_1405b3cf0` (`reset_commands = 1`) preserving `SetState` (`+0x1070`) & `SetMode` (`+0x1088`) and omitting `SetPlatform` | **Proven** | `[code]` `FUN_1405b3cf0` (`0x1405b3cf0..0x1405b3ddf`). |
| Breath stat (`0x0935` `stat = 19` -> `FUN_140466490` `unit+0x44`, `"BreathChanged"` requiring `unit+0xd50 != 0`) & `CHazardManager` (`FUN_1404a5f90` on `0x00AD`) | **Proven** | `[code][lua]` `FUN_1403d9a60`, `FUN_140466490`, `FUN_1404a5f90`, `FUN_1404a6560`, `hazards.lua`. |
| World physics AABB & load-screen constants (`GF 1059`, `GF 1060`, `GF 1084`, `GF 1087`) | **Proven** | `[code][table]` `FUN_1403e70d0`, `FUN_1403a0980`, `FUN_1400360f0`, `GameFormula.tbl`. |
| Server underwater breath drain/refill rate & drowning damage tick formula | **Server-only** | `[unproven]` Client never ticks `unit + 0x44` locally; it only displays `0..100` values sent via `0x0935(stat = 19)` and suffocation damage via `0x092F` (`flags & 0x200`). |
| `0x025E CharacterInitialize` forbidden on in-world `0x00AD` transfers & `world+0xAA8`/`+0xA90` re-population (`0x01A0` + `0x0111(loc=4)` + `0x019F`) | **Proven** | `[code][lua]` `0x025E` (`FUN_1403b5f80`) fires `"CharacterCreated"` into surviving `ClassResources.lua` (`self.xmlDoc == nil`, crashing `:646`), while `FUN_1403b6de0` wipes `world+0xAA8` (`FUN_1403baba0`) and `world+0xA90` (`FUN_1403b7f50`); see [ui-lifecycle.md](ui-lifecycle.md). |
| Whether retail snapped underwater return bookmarks to the water surface on instance exit | **Server-only** | `[unproven]` Client handles underwater return coordinates cleanly once `0x00AD` and `0x0262` match (§5.3), provided breath drain resumes only after `0x0061`. |
