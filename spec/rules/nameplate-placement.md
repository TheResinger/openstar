---
title: Nameplate and Unit-Frame Placement for Remote Units, 3D Model Attachments, Scale, and Relog / AOI Ordering
status: derived
date: 2026-11-20
client_functions:
  - FUN_140022480
  - FUN_140096fa0
  - FUN_1400cb690
  - FUN_1400cb960
  - FUN_1400cc680
  - FUN_1400cc870
  - FUN_1401569a0
  - FUN_1401572b0
  - FUN_140158750
  - FUN_1401dab50
  - FUN_1401dfee0
  - FUN_140237680
  - FUN_1402cf660
  - FUN_1403688a0
  - FUN_140379f50
  - FUN_140379f70
  - FUN_14037a2a0
  - FUN_1403b2c40
  - FUN_1403b48b0
  - FUN_1403b5ad0
  - FUN_1403b6de0
  - FUN_1403c6090
  - FUN_1403c74d0
  - FUN_1403d2400
  - FUN_1403d90d0
  - FUN_1403d9760
  - FUN_1403e1400
  - FUN_1403e3350
  - FUN_1403e8000
  - FUN_1403e85d0
  - FUN_1404218a0
  - FUN_140454380
  - FUN_140456960
  - FUN_1404586e0
  - FUN_140459330
  - FUN_14045a590
  - FUN_14045a950
  - FUN_140466ec0
  - FUN_1404670b0
  - FUN_1404674c0
  - FUN_140467990
  - FUN_140467f50
  - FUN_140475370
  - FUN_1404775f0
  - FUN_14047a060
  - FUN_14047a940
  - FUN_14047b6d0
  - FUN_14047bd80
  - FUN_14057a830
  - FUN_1405b4f50
  - FUN_1405b5070
  - FUN_1405b82a0
  - FUN_1405d8bd0
  - FUN_140601260
  - FUN_140620de0
  - FUN_140641520
  - FUN_1406415c0
  - FUN_140649c40
  - FUN_140659ce0
  - FUN_1406c2f10
  - FUN_1406c2fc0
  - FUN_1406c3500
  - FUN_1406c3700
  - FUN_1406c3c70
  - FUN_140750ce0
  - FUN_14079ab90
tables:
  - CCStates.tbl
  - Creature2.tbl
  - Creature2DisplayGroupEntry.tbl
  - Creature2DisplayInfo.tbl
  - Creature2OutfitGroupEntry.tbl
  - Creature2OutfitInfo.tbl
  - GameFormula.tbl
  - ModelAttachment.tbl
  - ModelCamera.tbl
  - Race.tbl
  - UnitVehicle.tbl
related_opcodes:
  - 0x0061
  - 0x00AD
  - 0x00F2
  - 0x019B
  - 0x025E
  - 0x0262
  - 0x0355
  - 0x0594
  - 0x0638
  - 0x07F4
  - 0x086F
  - 0x087F
  - 0x0880
  - 0x0889
  - 0x08A5
  - 0x08AC
  - 0x08C7
  - 0x08F5
  - 0x0905
  - 0x0931
  - 0x0933
---

# Nameplate and Unit-Frame Placement for Remote Units, 3D Model Attachments, Scale, and Relog / AOI Ordering

While [creature-presentation.md](creature-presentation.md) covers nameplate visibility flags (`ShouldShowNamePlate`, `0x0889`), Con/disposition colors, tagging, and activations, this document specifies **how the WildStar client (`WildStar64.exe` Build 16042) computes the exact 3D and 2D screen placement of remote units' nameplates, overhead anchors, and HUD unit-frame portraits** — and **what a clean-room server must send (and in what order) so nameplates sit directly on their units on initial login, after a relog, and upon AOI re-entry**:

1. **Architecture Split (`WorldFixedWindow` vs. Overhead Anchors vs. 2D HUD Unit Frames)** — which UI elements track 3D `ModelAttachment` points and which are fixed 2D HUD windows with 3D `CostumeWindow` camera framing.
2. **`Apollo.WorldFixedWindow` C++ Internals (`FUN_1406c3c70`, `FUN_1406c2f10`, `FUN_1406c2fc0`)** — `InWorldHudStratum` depth sorting, `NameplateNew` XML/Lua layout, `SetUnit(unit, attachmentId)`, the `world + 0x7b48 == 0x7f` loading gate, `UseMountUnit` redirection, `Blind`/PvP position freezing (`FUN_1403d2400`), hardware occlusion (`FUN_140379f70`), CVars, and `Window_ApplyScreenAnchor` (`FUN_1400cc680`).
3. **3D Attachment Point, Height Above Model, and Ground-Root Fallback** — `ModelAttachment.tbl` IDs (`1 = NAME`, `25 = TEXT`, `8 = CHEST`, `46 = CHESTCTR`), the 4 conditions gating `IModel::vt[+0x368]`, **proof that model bounds (`IModel::vt[+0x490]`) are never used for nameplate height**, and every condition that drops a nameplate onto the unit's ground origin (`unit + 0x11e0`).
4. **Scale & Vertical Offset Rules** — how `S_world` (`Creature2.modelScale * Creature2DisplayInfo.scale * S_mount * S_cmd * S_spell`), platform scale, and `groundOffsetHover`/`Fly` scale 3D attachment height while 2D nameplate pixel dimensions remain non-perspective (`1 / uiScale`).
5. **Remote Unit-Frame Placement & 3D `CostumeWindow` Framing** — `TargetFrame`, `FocusFrame`, `ToTFrame`, `ClusterTargetMini`, and `GroupDisplay` 2D anchors vs. `ModelCamera.tbl` (`2 = Target`, `1 = Portrait`, `48 = HoverboardTarget`); see [costume-window.md](costume-window.md).
6. **Root Causes of Offset Nameplates (Especially After Relog or AOI Re-Entry)** — five binary-proven mechanisms, led by **`0x0262.unknown_90` (`spawn_server_time_ms`) clock-estimator skew across in-process relogs** (`FUN_1404586e0 -> FUN_14079ab90`), warm-cache `.m3` loading while `world + 0x7b48 != 0x7f`, missing `0x0355` duplicate-ID drops (`FUN_1403d9760`), unordered parent `Mount`/`Vehicle`/`Platform` spawns, and pooled `WorldFixedWindow` freeze state (`wfw + 0x410..0x420`).
7. **Normative Server Contract & Packet Ordering** — exact `0x0262` field requirements and world-entry / relog / AOI-exit / AOI-reentry message sequences.

**In Openstar**: `openstar-lua`'s `world_window` (§2); the client gives it where the attachment points are on the screen (`play.rs`).

---

## 1. UI Placement Architecture Split `[code][table][lua][xml]`

Carbine's UI uses four distinct mechanisms for unit-related UI elements; confusing them leads to looking in the wrong table or packet when diagnosing placement bugs:

| UI Surface | Addon / XML Form | C++ Backing Class & Stratum | What Controls Screen Position | Uses `ModelAttachment`? | Uses `ModelBounds` (`vt+0x490`)? |
|---|---|---|---|---|---|
| **Unit Nameplate** | `Nameplates.lua` / `Nameplates.xml` (`NameplateNew`) | `Apollo.WorldFixedWindow` (`0x140b70540`) in `"InWorldHudStratum"` | 3D world projection (`FUN_1406c2fc0 -> FUN_1400cc870 -> FUN_1400cc680`) | **Yes**: **`1` (`NAME`)** (`wfw + 0x438`); falls back to `unit + 0x11e0` root | **No** (only `FUN_140379f70` GPU occlusion AABB uses scene bounds) `[code]` |
| **F-Key Interact Prompt** | `HUDInteract.lua` | `Apollo.WorldFixedWindow` in `"InWorldHudStratum"` | 3D world projection (`wnd:SetUnit(unit, 8)`) | **Yes**: **`8` (`CHEST`)** (`HUDInteract.lua:123`) `[lua][table]` | **No** `[code]` |
| **NPC Speech Bubble** | `Dialog.lua` / `DialogNPCBubble` | Standard `Apollo.Window` positioned via `Unit:GetOverheadAnchor()` (`FUN_140659ce0 -> FUN_1404775f0`) | 2D `{x, y}` screen point projected from overhead anchor | **Yes**: **`25` (`TEXT`)**, fallback **`1` (`NAME`)**, fallback `unit + 0x11e0` `[code][table]` | **No** `[code]` |
| **Overhead Quest / State `.m3` Icon** | Engine-native (`Activation Table` `0x140c48150`) | Child `IModel` attached via `FUN_14047a060` (`IModel::vt[+0x380]`) | Rendered in 3D scene graph directly on parent `.m3` | **Yes**: **`1` (`NAME`)** `[code][table]` | **No** `[code]` |
| **Combat / Damage Floater** | `FloatText.lua` (`CombatFloater.ShowTextFloater`) | `CCombatFloater` (`FUN_140750ce0 -> FUN_1403c6090 -> FUN_140475370`) | 3D particle/text projected from attachment or root | **Yes**: per-floater ID (`eLocation`; `CodeEnumFloaterLocation` offers `1` `NAME` = Top, `4` `BACK`, `9` `BASE` = Bottom, `14` `CHESTCTR_BB` = Chest, `15` `HEAD`, set in `FUN_140752690`) `[code][table]` | **No** `[code]` |
| **Remote Unit Frames (`Target`, `Focus`, `ToT`, `Group`, `Raid`)** | `TargetFrame.lua` / `TargetFrame.xml`, `GroupDisplay.lua`, `RaidFrameBase.lua` | Standard 2D `Apollo.Window` in `FixedHudStratumLow` / HUD strata + inner `CCostumeWindow` (`TargetModel`) | **Window**: fixed 2D screen anchor (`{0.76, 1}` target, `{0.24, 1}` player). **3D Portrait**: `ModelCamera.tbl` | **Portrait camera only**: the model's own camera of the `ModelCamera` id `[table][xml]` | No (`FUN_1401dfee0` reads `ModelBounds` for the size of a pixel at the model, not for a camera) `[code]` |

---

## 2. `Apollo.WorldFixedWindow` C++ Internals (`FUN_1406c3c70`, `FUN_1406c2f10`, `FUN_1406c2fc0`) `[code][lua][xml]`

### 2.1 Object Layout, XML Flags, and `"InWorldHudStratum"` Depth Sorting `[code][lua][xml]`

- **Construction (`FUN_1406c3c70`)**: allocates **`0x450` bytes** via `FUN_14018b280(0x450, 0)` (**unzeroed heap** `[code]`), runs `CWindow::CWindow`, installs vtable `0x140b70540` (Lua method table registered under `"WorldFixedWindow"`), and parses two XML boolean attributes into `uint32` flags at **`wfw + 0x298`** `[code][xml]`:
  - **Bit `0` (`0x01`) — `AutoDestroyWithUnit`**: if set, `WorldFixedWindow::Update` (`FUN_1406c3500`) destroys the window automatically when its bound `CUnit` handle expires. `NameplateNew` (`Nameplates.xml:213`) leaves this **`0`** because `Nameplates.lua` recycles up to `100` windows in `arWindowPool` `[code][lua][xml]`.
  - **Bit `1` (`0x02`) — `UseMountUnit`**: if set, redirects 3D tracking from a mounted rider to their `Mount` (`unit_kind == 7`) unit. **`NameplateNew` sets `UseMountUnit="1"`** `[code][xml]`.
- **Key `WorldFixedWindow` Fields (`0x400..0x448`) `[code]`**:
  - `wfw + 0x40..0x4c` (inherited `CWindow` self-anchor vector): `{ float screenX, float screenY, float projDepth, float clipW }` written by `FUN_1400cc680`.
  - `wfw + 0x400..0x40c` (`XMFLOAT4`, **not initialized in `FUN_1406c3c70`!**): active 3D world anchor `{ x, y, z, 1.0f }` projected this frame.
  - `wfw + 0x410..0x41c` (`XMFLOAT4`, **not initialized in `FUN_1406c3c70` or `FUN_1406c2f10`!**): cached "last not frozen" 3D world anchor.
  - `wfw + 0x420` (`uint8`, `0` in ctor, **not cleared by `SetUnit`!**): `1` while 3D anchor updates are frozen by `FUN_1403d2400`.
  - `wfw + 0x428` (`uint64`): freeze transition timestamp (`ms`).
  - `wfw + 0x430` (`CUnitWeakRef*`): refcounted weak handle to `unit + 0x78` (`*(handle + 0x08)` -> `CUnit*`, cleared to `NULL` by `CUnit::~CUnit` `FUN_1404550d0`).
  - `wfw + 0x438` (`int32`): `ModelAttachment.tbl` ID (`1` by default).
  - `wfw + 0x43c` (`uint8`): `isNowhere` (`1` when unbound or target `CUnit` no longer exists).
  - `wfw + 0x43d` (`uint8`): `isOnScreen` (`1` when projected `z >= 0.0f` and inside viewport bounds; read by Lua `wnd:IsOnScreen()`).
  - `wfw + 0x43e` (`uint8`): `isOccluded` (current hardware occlusion state; read by Lua `wnd:IsOccluded()`).
  - `wfw + 0x43f` / `+0x440`: pending occlusion debounce state and `100 ms` timer before firing Lua `"UnitOcclusionChanged"`.
- **The `SELF` anchor (`FUN_1400d45e0`, `FUN_14014e9c0`, `FUN_1400cb0e0`) `[code]`**: one `*AnchorPoint="SELF"` among the four makes the whole anchor a point (bit `0` of the anchor's `+0x50`, `window + 0x90`). All four edges are then that point (`window + 0x40`, `+0x44`) plus their offsets; the points and named anchors of the other edges and the parent's size count for nothing. The loader starts the point at `(700, 350)`, so the window has its final size before it is placed: an addon may arrange what is in it right after `LoadForm`, with only one edge that says `SELF`.
- **Back-to-Front Depth Sorting in `"InWorldHudStratum"` (`FUN_1404218a0`, `FUN_1401569a0`, `FUN_1401572b0`) `[code]`**:
  - `FUN_1404218a0` creates `"InWorldHudStratum"` via `FUN_1400e7190(..., 1)` -> `FUN_1401569a0`, setting `*(byte *)(stratum + 0x08) = 1` (`bSortByDepth`) `[code]`.
  - In `CStratum::Update` (`FUN_1401572b0`), after updating child windows, `if (*(byte *)(stratum + 0x08) != 0)` calls `FUN_140158750(stratum + 0x30)` to sort child windows by projected depth **`wfw + 0x48`** so closer units' nameplates draw on top of farther units' nameplates `[code]`.
- **`NameplateNew` 2D Box Layout Around the Projected Point (`Nameplates.xml`, `Nameplates.lua`) `[lua][xml]`**:
  - `NameplateNew` (`Nameplates.xml:213–255`) specifies `LAnchorPoint="SELF"` (`0,0,0,0` points) with initial offsets `LAnchorOffset="-150"`, `TAnchorOffset="-93"`, `RAnchorOffset="150"`, `BAnchorOffset="37"`, `RelativeToClient="1"`, `IgnoreMouse="1"` `[xml]`.
  - `Nameplates.lua` (`UpdateNameplateLayout`) dynamically adjusts the left/right offsets to `(-nBiggestHalf - 17, -93, nBiggestHalf + nRewardWidth + 17, 37)` and calls `wndMain:ArrangeChildrenVert(Window.CodeEnumArrangeOrigin.RightOrBottom)`, stacking visible child bars, cast bar, name/guild text, and quest/challenge/public-event icons **upward from `+37` UI pixels below the projected `NAME` anchor** `[lua]`.

### 2.2 `wnd:SetUnit(unit, iAttachmentPoint)` (`FUN_1406c3700 -> FUN_1406c2f10`) `[code][lua]`

1. Lua `WorldFixedWindow:SetUnit(unit, attachmentId)` (`FUN_1406c3700`) resolves the optional `CUnit` userdata and optional integer `attachmentId` (`0` if omitted) and calls `FUN_1406c2f10(wfw, unit, attachmentId)` `[code]`.
2. `FUN_1406c2f10`:
   - Releases any prior weak handle at `wfw + 0x430`; if `unit != NULL`, acquires `unit + 0x78` into `wfw + 0x430` and sets `wfw + 0x43c = 0`, else sets `wfw + 0x43c = 1` (`isNowhere`) `[code]`.
   - Sets **`wfw + 0x438 = (attachmentId > 0) ? attachmentId : 1`** — so omitting `attachmentId` or passing `<= 0` always defaults to **`ModelAttachment` `1` (`NAME`)** (`Nameplates.lua:492` passes `1` explicitly) `[code][lua]`.
   - Calls `FUN_1406c2fc0(wfw, 0)` to attempt an immediate synchronous anchor calculation `[code]`.
   - **Does NOT zero or overwrite `wfw + 0x400..0x41c` or `wfw + 0x420`** `[code]`.

### 2.3 Exact Per-Frame Evaluation (`FUN_1406c3500 -> FUN_1406c2fc0`) `[code][table]`

Every UI tick (`WorldFixedWindow` vtable `+0xe0`, `FUN_1406c3500`), if `wfw + 0x430` is valid (`*(handle + 0x08) != NULL`), the client runs `FUN_1406c2fc0(wfw, 1)` in six strict steps `[code]`:

1. **World-Ready Gate (`world + 0x7b48 == 0x7f`) `[code]`**:
   ```c
   if (g_pWorld == NULL || *(int *)(g_pWorld + 0x7b48) != 0x7f) return;
   ```
   While the world is still loading (before C2S [0x00F2 WorldLoaded](../protocol/0x00F2-WorldLoaded.md) and S2C [0x0061 WorldEntered](../protocol/0x0061-WorldEntered.md) set all 7 load-stage bits `0x7f` at `world + 0x7b48`), **`FUN_1406c2fc0` is a complete no-op** — including the synchronous call inside `wnd:SetUnit(unit, 1)` `[code]`.
2. **`UseMountUnit` Redirection (`(wfw + 0x298) & 0x02`) `[code]`**:
   - Let `U` be the bound `CUnit*`. If `(wfw->flags_298 & 2) != 0`, `FUN_14047bd80(U)` is non-zero (`U + 0xc0` resolves in `world + 0x6f30` to a unit with `unit_kind == 7` `Mount`), and `mount = FUN_14047b6d0(U)` is non-null and alive (`mount + 0x250 == 0`), **`U` is replaced by `mount`** for the rest of `FUN_1406c2fc0` `[code]`.
   - Consequently, a mounted player's nameplate tracks the **mount's** `ModelAttachment 1` (`NAME`) at the mount's world scale, while `Unit:ShouldShowNamePlate()` (`FUN_140649c40`) returns `false` on the `Mount` unit itself whenever seat `(0, 0)` is occupied so two nameplates never stack `[code]`. *(Note: multi-seat `Vehicle` `kind 3` and `Taxi` `kind 9` units do **not** match `FUN_14047bd80`, so passengers keep their own rider attachment `NAME` `[code]`.)*
3. **`Blind` / PvP Position Freeze (`FUN_1403d2400`) `[code][table]`**:
   - `FUN_1403d2400(world, U, localPlayer)` returns `1` ("freeze 3D anchor") iff `localPlayer != NULL` and **either** `[code][table]`:
     - **`*(uint64 *)(localPlayer + 0x3c8) != 0`** — `localPlayer + 0x2d8 + 15 * 0x10`, i.e., **`CCStates.tbl` row `15` (`Blind`)** is active on the local player (verified in `FUN_1403b2c40` bit `15`), preventing a blinded player from tracking moving units via nameplates `[code][table]`; **or**
     - **An unseen PvP hostile**: `FUN_1403b48b0(U) != 0` AND `FUN_1403b48b0(localPlayer) != 0` (where `FUN_1403b48b0` tests `(*(uint8 *)(unit + 0x15a8) & 1) != 0`, recursing to the driver on `kind 3`/`7`: the PvP flag of [0x08BD](../protocol/0x08BD-UnitPvpFlagsUpdate.md), not the stealth state, which is `unit + 0x54` of [0x08F5](../protocol/0x08F5-UnitStealth.md)) AND `FUN_14045a950(localPlayer, U->unit_id) == 0` (`Hostile`) AND (`sceneObj` is hardware-occluded `vt[+0x108] != 0`, frustum-culled `vt[+0x100] == 0`, or behind camera `proj.z < 0.0f`) `[code]`.
   - *Client debounce bug (`0x1406c3118`)*: `FUN_1406c2fc0` writes `wfw->freezeTick_428 = now` **before** testing `if (now - wfw->freezeTick_428 < 100)`, so `0 < 100` is always true and `wfw + 0x420` flips on the very first frame `[code]`.
   - When `wfw + 0x420 == 0`: seeds `wfw + 0x400..0x40c` and `wfw + 0x410..0x41c` from **`U + 0x11e0..0x11ec` (`U`'s world-space ground/feet root position)** `[code]`.
   - When `wfw + 0x420 != 0`: copies the frozen `wfw + 0x410..0x41c` into `wfw + 0x400..0x40c` and **skips** step 4 (`IModel` attachment lookup) if `localPlayer + 0x3c8 != 0` `[code]`.
4. **3D `ModelAttachment` World-Position Lookup (`IModel::vt[+0x368]`) `[code]`**:
   - Selects scene carrier `S_unit`: if `P = *(CUnit **)(U + 0xf00)` (`platformParent`) is non-null and `P->unit_kind` (`P + 0x80`) is in `{3, 4, 6, 8, 9, 10}`, `S_unit = P`; else `S_unit = U` `[code]`.
   - Resolves `sceneObj = *(UnitSceneObj **)(S_unit + 0x16f0)` (fallback `*(S_unit + 0x16f8)`) `[code]`.
   - Overwrites `wfw + 0x400..0x40c` (and refreshes `wfw + 0x410..0x41c` when `wfw + 0x420 == 0`) by calling **`U->model->vt[+0x368](U->model, wfw->attachmentId_438, &wfw->pos_400, 0)`** **iff ALL four conditions hold** `[code]`:
     1. `sceneObj != NULL && sceneObj->vt[+0x100](sceneObj) != 0` (`0x140379f50`: `sceneObj->lastRenderedFrame [+0x46c] == scene->currentFrame [+0x350]`);
     2. `U->model` (`*(IModel **)(U + 0x16e8)`) `!= NULL`;
     3. `U->model->vt[+0x350](U->model, wfw->attachmentId_438) != 0` (`HasAttachment`);
     4. `localPlayer == NULL || *(uint64 *)(localPlayer + 0x3c8) == 0` (local player not `Blind`).
5. **Hardware Occlusion Query (`UnitSceneObj::vt[+0x108]` = `FUN_140379f70`) `[code][lua]`**:
   - Calls `sceneObj->vt[+0x108](sceneObj, 0, 1, 1)`. `FUN_140379f70` checks that the scene AABB at `sceneObj + 0x2b0..0x2c8` is non-degenerate (`max.xyz > min.xyz`) and queries the GPU occlusion result `[code]`.
   - Updates `wfw + 0x43e` (`isOccluded`); when `param_2 != 0` and the state remains changed for `> 100 ms` (`wfw + 0x440`), fires Lua window event `"UnitOcclusionChanged"(bOccluded)` (`Nameplates.lua` hides occluded nameplates unless the unit is the player's current target) `[code][lua]`.
6. **CVar Gates & Camera Projection (`FUN_1400cc870 -> FUN_1400cc680`) `[code]`**:
   - Three engine CVars (`0x140c539a0..0x140c53aa8`) gate screen-anchor writes:
     - `ui.occludeNameplatePositions` (`0x140c53a78`, default `1`): if non-zero and `wfw + 0x43e != 0`, returns without updating `wfw + 0x40..0x4c` `[code]`.
     - `ui.smoothNameplatePositions` (`0x140c539a8`, default `1`) & `ui.smoothNameplateThresh` (`0x140c539e8`, default `1.0`, clamped to `0..256`): if smoothing is enabled, skips updating `wfw + 0x40..0x4c` when squared screen-pixel movement $\Delta x^2 + \Delta y^2$ is below threshold `[code]`.
     - The defaults are what the variables' static initializers store (`0x14094a670`, `0x14094a550`, `0x14094a5d0`; `tools/gen_cvar_defaults.py`) `[code]`.
   - Projects `wfw + 0x400..0x408` through active `CCamera` (`*(world + 0x71a8)` if non-null, else `*(world + 0x71a0)`) view-projection matrix `cam + 0x160..0x19c`, divides clip `x, y, z` by **`|w|`** (`w & 0x7fffffff` — so points behind the camera still yield finite numbers and **must** be hidden via `wfw + 0x43d` `IsOnScreen()`, which checks `proj.z >= 0.0f` and viewport bounds `cam + 0x1e0..0x1ec`), divides pixel coordinates by `uiScale` (`*(float *)(*(world + 0x7340) + 0x58)`), and calls `FUN_1400cc870 -> FUN_1400cc680` to write `(screenX, screenY, projDepth, clipW)` into `wfw + 0x40..0x4c` and recompute window rects (`FUN_1400cb690`, `FUN_1400cb960`) `[code]`.

---

## 3. 3D Attachment IDs, Height Above the Model, and Ground-Root Fallback `[code][table]`

### 3.1 Key `ModelAttachment.tbl` IDs Used by Unit UI `[code][table][lua]`

`ModelAttachment.tbl` (`152` rows in Build 16042) maps integer attachment IDs to bone/socket points authored inside each `.m3` asset:

| `ModelAttachment.ID` | `EnumName` | Client UI / Engine Consumers |
|---:|---|---|
| **`1`** | **`NAME`** | **Default & `Nameplates.lua` nameplate anchor** (`FUN_1406c2f10` default `1`, `Nameplates.lua:492`), `Unit:GetOverheadAnchor()` secondary fallback (`FUN_1404775f0`), overhead quest/activation `.m3` icons (`FUN_14047a060`), and `CombatFloater` head/top anchor `[code][table][lua]`. |
| **`8`** | **`CHEST`** | `HUDInteract.lua:123` (`wnd:SetUnit(unit, 8)`) world F-key interaction prompt and `CombatFloater` torso anchor `[code][table][lua]`. |
| **`21`** | **`FX_MISC01`** | Secondary fallback player lighting probe in `FUN_140467990` (after `46`) and `Pickup` (`kind 31`) child `.m3` attachment in `FUN_140467f50` `[code][table]`. |
| **`22`** | **`FX_MISC02`** | `PinataLoot` (`kind 18`) Need/Greed dice & quest-bang child `.m3` attachment (`FUN_140467f50`) `[code][table]`. |
| **`25`** | **`TEXT`** | **Primary `Unit:GetOverheadAnchor()` speech-bubble anchor** (`FUN_1404775f0`, used by `Dialog.lua` / NPC barks before falling back to `1 = NAME`) `[code][table][lua]`. |
| **`46`** | **`CHESTCTR`** | Primary player lighting probe (`0x2e` in `FUN_140467990`) and center-mass combat floater anchor `[code][table]`. |
| **`168`** | **`ICON`** | `PinataLoot` (`kind 18`) item/coin `.m3` attachment (`0xa8` in `FUN_140467f50`) `[code][table]`. |

### 3.2 Proof That Model Bounds Are Never Used for Nameplate Height — and When Nameplates Drop to the Ground `[code][table]`

- **Model Bounds (`IModel::vt[+0x490]` -> `unit + 0xce0..0xcf0`) Have Zero Effect on Nameplate Height `[code]`**:
  When `CCostume::Update` (`ccostume->vt[+0x100]`) returns `0x200a0002` in `FUN_140467990`, the client copies the model's bounding sphere `{ cx, cy, cz, radius }` (`vt[+0x490] + 0x20..0x30`) into `unit + 0xce0..0xcf0`. Exhaustive cross-reference trace confirms `unit + 0xce0..0xcf0` is read **only** for scene lighting/LOD (`FUN_140467990`) and the costume's level of detail (`FUN_1401dfee0`) — **never** by `FUN_1406c2fc0` (`WorldFixedWindow`) or `FUN_1404775f0` (`GetOverheadAnchor`) `[code]`.
- **Exact Conditions Where `wfw + 0x400` Falls Back to `unit + 0x11e0` (Ground / Feet Origin) `[code][table]`**:
  Whenever Step 4 of `FUN_1406c2fc0` (§2.3) does not execute `model->vt[+0x368]`, the nameplate sits at **`unit + 0x11e0` (height `0` at the unit's feet)** instead of above its head:
  1. **`0x0262.display_info_id == 0` on a `Creature2` unit** (and no custom model path at `unit + 0xd20`): `FUN_140466ec0` has no `Creature2DisplayInfo` row (`unit + 0xd08 == NULL`), `unit + 0x16e8` stays `NULL` permanently, and `FUN_1406c2fc0` (plus a 2026-11-17 real-client session, see [0x0262](../protocol/0x0262-RegisterWorldUnit.md)) confirm the unit registers a ground-level nameplate with no model `[code]`.
  2. **Async `.m3` streaming in progress (`unit + 0x16e8 == NULL`)**: between `0x0262` (`FUN_1404674c0`) and the tick where `CCostume::Update` returns `0x200a0004` (`FUN_140467990 -> FUN_140467f50` writes `unit + 0x16e8`), `U->model` is `NULL` `[code]`.
  3. **First-frame / off-frustum scene visibility (`sceneObj->vt[+0x100]() == 0`)**: `0x140379f50` returns `1` **only** when `sceneObj + 0x46c == scene + 0x350` (updated during `CWorld` camera scene culling `FUN_1406415c0`). Before the unit's `UnitSceneObj` has been frustum-rendered in the current frame — or whenever its scene AABB is culled off-screen — `vt[+0x100]` returns `0` and `FUN_1406c2fc0` uses `unit + 0x11e0` `[code]`.
  4. **`.m3` asset lacks `ModelAttachment 1` (`NAME`)**: `model->vt[+0x350](model, 1) == 0` (common on bare environment/trigger props not meant to show nameplates; creatures without `NAME` normally set `Creature2.uiFlags & 0x20` `HideNameplate`) `[code][table]`.

---

## 4. Scale, Transform Binding, and Vertical Offset Composition `[code][table]`

1. **World Transform Pipeline (`CUnit` -> `UnitSceneObj` -> `IModel`) `[code]`**:
   - `FUN_1405b5070` evaluates unit position (`unit + 0x11e0..0x11e8`), orientation, locomotion vertical offset, and composite scale (`unit + 0x110c` / `+0x12c4`), building the unit's $4 \times 4$ world matrix (`unit + 0x11b0` / `+0x1240`) `[code]`.
   - `FUN_1405b82a0` (`CUnit_PushTransformToScene`) converts `unit + 0x1240` (`FUN_1401afb10`) and calls `sceneObj->vt[+0x140](sceneObj, matrix)`, updating `sceneObj + 0xb0` (`UnitSceneObj::vt[+0x38]` = `0x1402cf660`: `LEA RAX, [RCX + 0xb0]; RET`) `[code]`.
   - When `FUN_140467f50` installs `unit + 0x16e8 = model`, it calls `sceneObj->vt[+0x150](sceneObj, model)` (`0x14037a2a0`) and zeroes `unit + 0x36e4 = 0`; on `CUnit::Update` (`FUN_140459330`), standalone units bind `model->vt[+0x48](model, sceneObj->vt[+0x38]())`, whereas platform-attached (`unit + 0xf30 != 0`, `unit + 0xf38 = 1`) and seated/mounted (`unit + 0xc0 != 0`, `unit + 0x36e4 != unit + 0xc0`) units set `model->vt[+0x48](model, IdentityMatrix_140c78390)` and attach as a child of the parent's bone/attachment via `parentModel->vt[+0x380]` `[code]`.
   - Skeletal animations and attachment bones (`NAME`) are stepped on the worker job `0x1403d90b0 -> FUN_14045a590` `[code]`.
2. **3D Nameplate Height Scales Linearly with `S_world(u)` (`FUN_14047a940`, `FUN_1405b5070`) `[code][table]`**:
   $$Y_{\text{nameplate}}(u) = Y_{\text{pos}}(u) + \Delta Y_{\text{mode}}(u) + S_{\text{world}}(u) \cdot y_{\text{NAME,local}}(\text{anim})$$
   where:
   - $S_{\text{world}}(u) = \max\!\big(0.001,\; \text{Creature2.modelScale} \times \text{Creature2DisplayInfo.scale} \times S_{\text{mount}}(u) \times S_{\text{cmd}}(\text{unit+0x10e0}) \times S_{\text{spell}}(\text{unit+0xe8c})\big)$ (multiplied by `parent->worldScale` when `SetPlatform` attaches $u$ to a scaled platform in `FUN_1405b4f50`) `[code][table]`.
   - $\Delta Y_{\text{mode}}(u)$ (`FUN_1405b5070`): `+0.0m` (`mode 0` Land), at least `1.0m` above the ground below and none otherwise (`mode 1` Swim, [swimming.md](swimming.md) §6), `+Creature2DisplayInfo.groundOffsetHover` (`+0x150`, `mode 2` Hover when `!= -1.0`), or `+Creature2DisplayInfo.groundOffsetFly` (`+0x154`, `mode 3` Fly when `!= -1.0`) `[code][table]`.
   - Live scale changes via `0x0638` (`SetScale` `22` / `SetScaleKeys` `23`) or `0x07F4` (`SpellEffectType 19` `Scale`, `FUN_1405d8bd0` blending over `GF 189 = 0.1` of duration or `GF 191 = 1000 ms`) automatically raise or lower the `NAME` attachment smoothly with the model `[code][table]`.
3. **2D Nameplate Pixel Size Is Constant Across Camera Distance `[code][xml]`**:
   - `FUN_1400cc870 -> FUN_1400cc680` writes only the projected origin `wfw + 0x40..0x4c` (divided by `uiScale`) and preserves `wfw + 0x50..0x90` (`L/T/R/BAnchorOffset`). Nameplate bars and fonts never shrink with 3D distance `[code][xml]`.

---

## 5. Remote Unit-Frame Placement & 3D `CostumeWindow` Framing `[code][table][lua][xml]`

1. **2D HUD Screen Anchors (`TargetFrame.lua`, `TargetFrame.xml`, `GroupDisplay.lua`, `RaidFrameBase.lua`) `[lua][xml]`**:
   - All unit frames (`TargetFrame`, `FocusFrame`, `ToTFrame`, `ClusterTargetMini`, `GroupDisplay`, `RaidFrameBase`) are standard 2D `Apollo.Window` forms in HUD strata (`FixedHudStratumLow` / normal HUD), **never** `WorldFixedWindow` `[lua][xml]`.
   - Default anchors in `TargetFrame.lua` place the player frame around horizontal anchor `0.24` (bottom `1.0`) and the remote target frame symmetrically around `0.76` (bottom `1.0`), overridden by saved user positions via `"WindowManagementAdd"` `[lua]`. Nothing on the wire moves a unit frame on screen.
2. **3D Unit-Frame Portrait Framing (`CostumeWindow` `TargetModel`, `FUN_1404670b0`) `[code][table][lua][xml]`**:
   - Inside `TargetFrame.xml`, `<Window Class="CostumeWindow" Name="TargetModel" Camera="Target" FallbackCamera="Portrait" .../>` renders the selected remote unit via `wndModel:SetCostumeToCreatureId` / unit costume binding `[lua][xml]`.
   - **`ModelCamera.tbl` Selection**: camera `"Target"` (`ModelCamera.tbl` ID **`2`**, or **`48` `HoverboardTarget`** when `TargetFrame.lua` detects a hoverboard mount), with none of its own to fall back on: the form's `FallbackCamera="Portrait"` is an attribute of the `ModelWindow`, which a CostumeWindow does not read `[code][table][lua][xml]`; where the client looks for them on the model is not read ([costume-window.md](costume-window.md) §3). `FUN_140620de0` has nothing to do with it: it moves a missile's models with its unit `[code]`.
   - **Level of detail (`FUN_1401dfee0`)**: transforms the center of `model->vt[+0x490]` (`ModelBounds` `+0x20..0x28`) by `model->vt[+0x50]` and gives the costume (its `vt[+0x38]`) the size of a pixel at that distance from the camera. It frames nothing `[code]`.
   - **Portrait Override Costume (`Creature2.creature2DisplayInfoIdPortraitOverride`, `FUN_1404670b0`)**: if non-zero (`+0x2b4` in `Creature2.tbl`), `CUnit` builds a dedicated portrait `CCostume` at `unit + 0xcc8` so colossal/non-standard models frame cleanly in `TargetFrame` `[code][table]`.
   - **Async Model-Ready Refresh (`FUN_140601260`)**: when `FUN_140459330` finishes binding a newly streamed `unit + 0x16e8` model, `FUN_140601260` notifies active `CostumeWindow` controls so portraits targeted during streaming update without re-targeting `[code]`.

---

## 6. Why Nameplates Draw Offset From Their Units (Relog & AOI Re-Entry Root Causes) `[code][lua]`

Binary trace of `0x0262`, `CWorld::Update`, `CUnit`, and `WorldFixedWindow` identifies **five concrete client mechanisms** capable of drawing a remote unit's nameplate offset from its visual model — three of which specifically manifest **after an in-process relog or AOI re-entry** (`[inferred]`: read from the code, not reproduced on the real client):

### 6.1 Mechanism 1 (Primary Relog Culprit): `0x0262.unknown_90` (`spawn_server_time_ms`) Clock-Estimator Skew Across In-Process Relog `[code]`

- **Binary proof (`FUN_140456960` @ `0x140457a28` -> `FUN_1404586e0` @ `0x14045871e` -> `FUN_14079ab90`)**:
  - `0x0262` offset `+0x90` (`unknown_90`, `32` bits right before `count_94` / `entries_98`) is **not** unused padding: `FUN_140456960` passes `param_2[0x24]` (`pkt->unknown_90`) as `param_2` into `FUN_1404586e0(unit, spawn_server_time_ms, entries_98, count_94, unit_flags_80 & 2)` `[code]`.
  - Before `FUN_1404586e0` applies a single command in `entries_98`, line `0x14045871e` executes:
    ```c
    uint32 client_tick_ms = GetClientTickMs(); // monotonic process uptime (DAT_140c636a8)
    FUN_14079ab90(unit + 0xd5c, pkt->unknown_90, client_tick_ms);
    ```
    seeding sample `#0` of the unit's 16-point linear-regression clock-offset estimator (`unit + 0xd5c`, the exact same estimator fed by S2C [0x0638 UnitCommands](../protocol/0x0638-UnitCommands.md) `server_tick` in `FUN_14057a830`) with `(server = unknown_90, client = client_tick_ms)`, `count = 1`, `slope = 1.0f`, `intercept = 0.0f` `[code]`.
  - Only if **`(unit_flags_80 & 0x02) != 0`** does `FUN_1404586e0` reset `*(uint32 *)(unit + 0xd5c) = 0` after `entries_98` finishes (`0x140458793`) `[code]`.
- **Why it breaks specifically on a relog**:
  - Across a relog (`0x0594 LeaveWorld` -> Character Select -> re-enter world in the **same `WildStar64.exe` process**), `client_tick_ms` (`DAT_140c636a8`) **never resets** (it is already hundreds of thousands of ms), whereas on initial launch `client_tick_ms` is small, or a new world/session clock on the server starts at a fresh epoch `[code]`.
  - If a server leaves `unknown_90 = 0` with `unit_flags_80 & 0x02 == 0`, and then **either** includes `SetTime(T_srv)` (`type 0`) in `entries_98` **or** sends a follow-up `0x0638` (`server_tick = T_srv`), `FUN_14079ab90` regresses sample `#0 = (0, t_cli0)` against sample `#1 = (T_srv, t_cli1)`! Whenever `(int32)((T_srv - 0) - (DAT_140c3a004 >> 1)) >= 0`, the fitted clock slope (`param_1[2]`) and offset (`param_1[3]`) jump wildly, causing `FUN_1405b5070` to evaluate any blended `SetPosition` (`blend = 1`) or `SetPositionPath` spline at a corrupted time — offsetting the unit/nameplate trajectory on spawn until 16 subsequent `0x0638` samples age sample `#0` out of the ring buffer `[code]`.

### 6.2 Mechanism 2 (Relog Warm-Cache Window): Pre-`0x0061` Loading Branch (`world + 0x7b48 != 0x7f`) + `SetPosition` Omission / `blend = 1` `[code][lua]`

- During world entry (`world + 0x7b48 != 0x7f`, prior to `0x0061 WorldEntered`), `CWorld::Update` (`FUN_1403e85d0`) takes its loading-screen `else` branch: it ticks `FUN_140467990` (`CUnit::UpdateCostume`) on every registered unit **without** running `FUN_140459330` (`CUnit::Update`), `FUN_1405b5070` (movement step), or `FUN_1406c2fc0` (`WorldFixedWindow::Update`, which early-returns while `world + 0x7b48 != 0x7f`) `[code]`.
- On a **cold first login**, `.m3` streaming finishes asynchronously *after* `0x0061`. On an **in-process relog**, `.m3` models are already warm in memory (`world + 0x7250`), so `FUN_140467990 -> FUN_140467f50` attaches `unit + 0x16e8` *during* the loading screen while `FUN_140459330` (`unit + 0xf38` / `unit + 0x36e4` model-transform rebinding) and `FUN_1406c2fc0` are still gated off `[code]`.
- If `0x0262.entries_98` omits `SetPosition(type 2, blend = 0)` (leaving `unit + 0x11e0` and `sceneObj + 0xb0` at `{0, 0, 0}` until a later `0x0638`) or sets `blend = 1` (blending from `{0, 0, 0}` to spawn coordinates), or if `ui.smoothNameplatePositions` / `ui.occludeNameplatePositions` holds an initial `{0, 0}` / ground-root anchor before `sceneObj->vt[+0x100]()` (`0x140379f50`) turns `1` on the first post-`0x0061` camera cull (`FUN_1406415c0`), the nameplate visibly lags or sits offset from the unit `[code][lua]`.

### 6.3 Mechanism 3 (AOI Re-Entry): Missing `0x0355 UnitDestroy` Causes `0x0262` Silent Drop (`FUN_1403d9760`) `[code]`

- `0x0262` handler `FUN_1403d9760` (`0x1403d9770`) checks `if (FUN_1403d90d0(world, pkt->unit_id) != NULL) return 0;` `[code]`.
- If a unit leaves AOI (or teleports/respawns under the same `unit_id` within the same `CWorld`) without the server first sending [0x0355 UnitDestroy](../protocol/0x0355-UnitDestroy.md) (or `0x08A5`), the re-entering `0x0262` is **completely ignored**, leaving the existing `CUnit` and its nameplate stranded at its old pre-AOI-exit world coordinates unless a fresh `0x0638` moves it `[code]`. *(Full map transfers via `0x00AD` destroy every registered `CUnit` in `world + 0x6f30` via `FUN_1403b6de0 -> FUN_1403d9590` and replace `CScene` via `FUN_1403e70d0` on the existing `CWorld`; soft teleports that omit `0x00AD` do not — see [map-transfers.md](map-transfers.md) `[code]`.)*

### 6.4 Mechanism 4 (Relog / AOI Dump Order): Parent `Platform`, `Vehicle`, or `Mount` Sent *After* Attached Unit `[code]`

- When dumping all visible units in an AOI cell on relog or zone-in from an unordered map:
  - If a unit carrying `SetPlatform(parent_id)` (`type 1` in `0x0262.entries_98`) arrives **before** `parent_id`'s `0x0262`, `FUN_1405b4f50` cannot resolve `parent_id` in `world + 0x6f30` (`unit + 0xf00 = NULL`) during `FUN_1404586e0`, so `FUN_1405b5070` / `FUN_1405b82a0` interprets platform-local coordinates as world-space coordinates near `{0, 0, 0}` `[code]`.
  - Similarly, if a mounted player (`kind 20`) arrives before their `Mount` (`kind 7`) — or if `Mount` omits the rider in `passengers` and delays `0x086F` — `Nameplates.lua` binds the nameplate before `FUN_14047bd80` (`UseMountUnit="1"`) and `FUN_140459330` (`unit + 0x36e4` seat bone attachment) can resolve the mount's `.m3` `[code][lua]`.

### 6.5 Mechanism 5: Pooled `WorldFixedWindow` Uncleared Freeze State (`wfw + 0x410..0x420`) & `display_info_id == 0` `[code][lua]`

- Because `Nameplates.lua` recycles `WorldFixedWindow` instances in `arWindowPool` (`<= 100`) and `SetUnit` (`FUN_1406c2f10`) **never clears `wfw + 0x420` (`isFrozen`) or `wfw + 0x410..0x41c`**, binding a pooled window while `FUN_1403d2400` returns `1` (e.g., an uncleared `CCState 15 = Blind` at `localPlayer + 0x3c8`, or an off-screen/occluded hostile while both units are PvP flagged) pins the newly spawned unit's nameplate to the **previous unit's last cached 3D coordinates** (or uninitialized heap bytes if the window was freshly allocated by `FUN_1406c3c70` while blinded) until `FUN_1403d2400` returns `0` `[code][lua]`.
- Separately, sending `display_info_id = 0` on any `Creature2` unit leaves `unit + 0x16e8 == NULL` so its nameplate sits permanently at ground origin `unit + 0x11e0` rather than overhead `NAME` `[code]`.

---

## 7. Normative Server Contract & Packet Ordering `[code][table][lua]`

### 7.1 Mandatory Fields Inside Every Remote Unit's `0x0262 RegisterWorldUnit` `[code][table]`

To guarantee that a remote creature, NPC, pet, mount, or player draws its model and sits its nameplate on `ModelAttachment 1` (`NAME`) from the very first rendered frame:

| `0x0262` Field | Required Value & Rule | Why Required (`WildStar64.exe` Evidence) |
|---|---|---|
| `unit_id` (`32b`) | Fresh ID not currently present in the viewer's `world + 0x6f30` | `FUN_1403d9760` (`0x1403d9770`) silently drops `0x0262` if `unit_id` already exists `[code]`. |
| `display_info_id` (`17b`) | **Non-zero `Creature2DisplayInfo.tbl` ID** for all `Creature2`-backed kinds (`0` for `Player` `20` / unmorphed `Ghost` `23`) | `FUN_140456960` never rolls `Creature2DisplayGroupEntry.tbl` on the client; `0` leaves `unit + 0x16e8 == NULL`, pinning the nameplate to ground feet `unit + 0x11e0` `[code][table]`. |
| `outfit_info_id` (`15b`) | Weighted-sampled `Creature2OutfitInfo.tbl` ID if `Creature2.creature2OutfitGroupId != 0`, else `0` | Required for dressed humanoid NPCs (`FUN_1404674c0`) `[code][table]`. |
| `unknown_90` (`32b` = **`spawn_server_time_ms`**) | **Current `u32` server world clock in ms** (the exact same clock domain sent in `SetTime` and `0x0638.server_tick`) | Passed to `FUN_14079ab90(unit + 0xd5c, unknown_90, client_tick_ms)` at `0x14045871e` before `entries_98`; matching `SetTime` / `0x0638.server_tick` prevents post-relog clock-estimator skew `[code]`. *(If a static prop never sends `SetTime` or `0x0638`, you may also set `unit_flags_80 |= 0x02` to clear `unit + 0xd5c` after `entries_98` `[code]`.)* |
| `entries_98` (`EntityCommand[]`) | **Always include in order**:<br>1. `SetTime` (`type 0`, `spawn_server_time_ms`)<br>2. `SetPlatform` (`type 1`, **only** if standing on a registered `Platform` `kind 11`)<br>3. **`SetPosition` (`type 2`, `{x, y, z}`, `blend = 0`)**<br>4. `SetRotation` (`type 14`, `yaw`, **`blend = 0`**) (or `SetRotationDefaults(0)` `type 21` if mid-path)<br>5. `SetScale` (`type 22`, binary16, if `S_cmd != 1.0`)<br>6. `SetMode` (`type 27`, `2` Hover / `3` Fly / `1` Swim if `mode != 0`)<br>7. Mobile defaults `10, 13, 26` (and active `SetPositionPath` `4` if spawning mid-patrol; see [locomotion.md](locomotion.md)) | `FUN_1404586e0` runs `FUN_1405b4f50 -> FUN_1405b5070 -> FUN_1405b82a0` immediately during `0x0262`. **`blend = 0`** snaps `unit + 0x11e0` and `sceneObj + 0xb0` to `{x, y, z}` immediately instead of blending from `{0, 0, 0}`; `SetMode` applies `groundOffsetHover`/`Fly` on frame 0 `[code][table]`. |
| `entries_88` (initial stats) | Stat `0` (`Health` > `0` for live mortal units; `0` only for corpses) and Stat `10` (`Level`) (plus Stat `15` = `1` if sheathed armed NPC) | Mortal kinds (`!(0x1042ce5d12 >> kind & 1)`) auto-set `is_dead` (`unit + 0x250 = 1`) when `Health == 0`, causing `Nameplates.lua` to hide the nameplate `[code][lua]`. |
| `faction_id` & `initial_faction_id` (`14b`, `14b`) | Valid `Faction2.tbl` IDs (`Creature2.factionId`) | Drives disposition color and `FUN_1403d2400` hostile PvP freeze check `[code][table]`. |

### 7.2 Mandatory Packet Ordering: Initial Login, Relog, AOI Entry, AOI Exit, and Live Updates `[code][lua]`

1. **World Entry & Relog (`0x00AD` -> `0x0061`) `[code][lua]`**:
   - **Step 1 — World Tear-Down & Terrain Setup**: send [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) (destroys every unit, replaces the `CScene` and clears `world + 0x7b48 = 0`; [map-transfers.md](map-transfers.md) §3.1), followed by [0x00F1 WorldSettings](../protocol/0x00F1-WorldSettings.md) and `0x0171` / `0x0172` phase/plane bitmasks.
   - **Step 2 — Local Player First (`0x0262` -> `0x019B` -> `0x025E`)**: register the local player's `0x0262` (and if mounted on login, register the `Mount` `kind 7` `0x0262` immediately before/with `0x086F`), then send **[0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md)** and **[0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md)** **before** streaming remote AOI units. Having `world + 0x78` (`GameLib.GetPlayerUnit()`) valid when remote `"UnitCreated"` events fire ensures `FUN_140456960`, disposition checks, and `Nameplates.lua` (`playerPos` range checks) initialize cleanly without overflowing `arPreloadUnits` / `arWindowPool` (`100` cap) `[code][lua]`. Also ensure stale `CCState 15` (`Blind`) is not left active across transfers unless genuinely active `[code]`.
   - **Step 3 — Remote Parent Units (`Platform` `11`, `Vehicle` `3`, `Mount` `7`, `Taxi` `9`) Before Dependents**: send `0x0262` for any platform, vehicle, mount, or taxi **strictly before** sending `0x0262` for riders/passengers (`passengers` array or `0x086F`) or platform-standing units (`SetPlatform` `type 1`) `[code]`.
   - **Step 4 — Remote Standalone Units (`0x0262` Self-Contained)**: send each nearby creature/NPC/player `0x0262` with all §7.1 fields (`unknown_90`, `display_info_id`, `SetPosition(..., blend = 0)`, `Health`, `faction_id`) **inside the `0x0262` packet itself**, rather than spawning at `{0, 0, 0}` / `display_info_id = 0` and patching via later `0x0638` or `0x0905` packets `[code]`.
   - **Step 5 — Finish Load Gate (`0x00F2` -> `0x0061`)**: after C2S `0x00F2 WorldLoaded`, send S2C `0x0061 WorldEntered` (`world + 0x7b48 = 0x7f`). Because every unit's `sceneObj + 0xb0` and `CCostume` are already seeded at their true spawn transform, the first post-`0x0061` camera pass (`FUN_1406415c0`) marks visible `sceneObj->vt[+0x100]() == 1` and `WorldFixedWindow::Update` (`FUN_1406c2fc0`) snaps every nameplate straight to `ModelAttachment 1` (`NAME`) `[code]`.
2. **AOI Exit & AOI Re-Entry `[code][table][lua]`**:
   - **AOI Radius Margin**: keep server AOI exit distance $\ge D_{\max} = 32 \cdot 2^{\text{creature2AoiSizeEnum}}$ (`128 m` for default enum `2`; always $> 70\text{ m}$ `Nameplates.lua` `knMaxRange`) with hysteresis so units fade out smoothly and already hide their nameplates (`> 70 m`) before despawning `[code][table][lua]`.
   - **Mandatory `0x0355` on AOI Exit**: always send [0x0355 UnitDestroy](../protocol/0x0355-UnitDestroy.md) when a unit leaves a viewer's AOI so `world + 0x6f30` drops `unit_id` and `Nameplates.lua` detaches its pooled `WorldFixedWindow` (`SetUnit(nil)`) `[code][lua]`.
   - **AOI Re-Entry**: send a fresh, self-contained `0x0262` (parents before riders/platform children, current `spawn_server_time_ms` in `unknown_90` and `SetTime`, current world `{x, y, z}` in `SetPosition(..., blend = 0)`, current `display_info_id` / `outfit_info_id`, current `Health`, and active spline/locomotion commands if moving mid-path) `[code]`.
3. **Live Post-Spawn Model, Mount, or Position Changes `[code]`**:
   - **Live Morph / Appearance Swap**: send [0x0905 UnitModelUpdate](../protocol/0x0905-UnitModelUpdate.md) (`FUN_1404674c0 -> FUN_140467f50` swaps `unit + 0x16e8` and `sceneObj->vt[+0x150]`; `WorldFixedWindow` automatically queries the new `.m3`'s `NAME` attachment on the very next frame) `[code]`.
   - **Live Teleport / Evade Snap**: send `0x0638` with `server_tick = current_server_time_ms` and `SetPosition(..., blend = 0)` so neither the unit nor its nameplate interpolates across the map `[code]`.
   - **Live Mount / Dismount**: spawn the `Mount` (`kind 7`) via `0x0262` at the rider's position (`blend = 0`) **before** (or with inline `passengers` in `0x0262` / immediate `0x086F`) attaching the rider; on dismount, send `0x08C7 VehiclePassengerRemove` and `0x0355 UnitDestroy` for the mount so `UseMountUnit="1"` cleanly reverts to the rider's own `NAME` attachment `[code]`.

---

## 8. Proven vs. Unproven (`[unproven]`) Summary

- **Proven from client binary, tables, Lua, and XML (`[code][table][lua][xml]`)**:
  - `Apollo.WorldFixedWindow` (`FUN_1406c3c70`, `FUN_1406c2f10`, `FUN_1406c2fc0`, `FUN_1400cc680`) and `"InWorldHudStratum"` depth sorting (`FUN_1401572b0`).
  - `ModelAttachment 1` (`NAME`) default & `Nameplates.lua` attachment, `25` (`TEXT`) speech-bubble priority (`FUN_1404775f0`), `8` (`CHEST`) `HUDInteract` prompt, and **complete non-use of `ModelBounds` (`vt[+0x490]`) for nameplate height** (used only for the costume's level of detail `FUN_1401dfee0` and GPU occlusion AABBs `FUN_140379f70`).
  - All four conditions gating `IModel::vt[+0x368]` (`sceneObj->vt[+0x100]` current-frame frustum render, `unit + 0x16e8 != NULL`, `HasAttachment(1)`, local player not `CCState 15 = Blind`), ground-root fallback (`unit + 0x11e0`), `UseMountUnit` mount redirection, linear 3D height scaling with `S_world`, and non-perspective 2D window sizing.
  - **`0x0262.unknown_90` (`32` bits) = `spawn_server_time_ms`** seeding `FUN_14079ab90(unit + 0xd5c, ...)` in `FUN_1404586e0`, and all five offset-nameplate / relog / AOI failure mechanisms.
- **Unproven without retail packet captures (`[unproven]`)**:
  - Whether retail servers always set `unit_flags_80 & 0x02` (`0` vs `1`) on purely static props that never emit `0x0638`, or always populated `unknown_90 = server_tick_ms` with `unit_flags_80 & 0x02 == 0` across all unit kinds `[unproven]`.
  - Exact retail server AOI cell size and enter/exit hysteresis distances beyond the client's $D_{\max} = 32 \cdot 2^{\text{aoiSize}}$ opacity-fade ceiling `[unproven]`.
