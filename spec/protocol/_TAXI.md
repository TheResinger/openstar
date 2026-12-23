# Taxis, Rapid Transport, Transmat Bind & Recall

Derived 2026-11-18 from `WildStar64.exe` through the read-only Ghidra project, client `.tbl` tables (`TaxiNode.tbl`, `TaxiRoute.tbl`, `BindPoint.tbl`, `UnitVehicle.tbl`, `Spline2.tbl`, `Spline2Node.tbl`, `Creature2.tbl`, `Creature2DisplayGroupEntry.tbl`, `Creature2OutfitGroupEntry.tbl`, `Spell4.tbl`, `Spell4Base.tbl`, `Spell4Effects.tbl`, `Spell4ServiceTokenCost.tbl`, `Spell4CastResult.tbl`, `GameFormula.tbl`, `WorldLocation2.tbl`), and stock UI (`UI/TaxiMap/`, `UI/RecallFrame/`).

Confidence markers used throughout: **[code]** = verified directly in `WildStar64.exe`; **[table]** = verified in client `.tbl` assets; **[lua]** = verified in stock client addon Lua/XML; **[inferred]** = server-side pairing deduced from client handlers/senders; **[unproven]** = server-authored data or retail timing that requires live packet capture or map data.

---

## 1. Message Map

| Opcode | Dir | Spec | Role |
|---|---|---|---|
| `0x0262` | S2C | [0x0262-RegisterWorldUnit.md](0x0262-RegisterWorldUnit.md) | Spawns Taxi Kiosk / Vendor NPCs (`Creature2.taxiNodeId != 0`), Transmat Terminals (`Creature2.bindPointId != 0`, kind `18`), and in-flight **kind-9** Taxi vehicles (`CreationTypeEnum == 9`). Also seeds `player + 0x110` (`initial_faction_id`) for `0x019B`. |
| `0x019B` | S2C | [0x019B-AssignLocalPlayer.md](0x019B-AssignLocalPlayer.md) | **Must precede `0x0188` / `0x0186`:** copies `player + 0x110` into `world + 0x1bf0`, which `0x0188` and `0x0186` read to filter faction-restricted taxi nodes. |
| `0x025E` | S2C | [0x025E-CharacterInitialize.md](0x025E-CharacterInitialize.md) | World-entry character state: loads `bind_point_id` (`param_2[0x35]` -> `world + 0x1694`), cash (`world + 0x1ba8`), and the ability list (`location = 4` -> `world + 0xa90`, required for Recall shortcuts). |
| `0x0188` | S2C | [0x0188-TaxiNodeList.md](0x0188-TaxiNodeList.md) | Replaces the character's unlocked `TaxiNode` set (`DAT_140c659d0 + 0x108`) and fires `FlightPathUpdate`. |
| `0x0186` | S2C | [0x0186-TaxiNodeUnlocked.md](0x0186-TaxiNodeUnlocked.md) | Adds one newly discovered `TaxiNode` (`14` bits) to `DAT_140c659d0 + 0x108`, sets `world + 0x6f98 = 1`, and fires `FlightPathUpdate`. |
| `0x0187` | S2C | [0x0187-TaxiNodesCleared.md](0x0187-TaxiNodesCleared.md) | Clears `DAT_140c659d0 + 0x108` and fires `FlightPathUpdate`. |
| `0x07EA` | C2S | [0x07EA-SetInteraction.md](0x07EA-SetInteraction.md) | Opens taxi/shuttle interaction (`0x2D` Shuttle, `0x2E` FlightPathSettler, `0x2F` FlightPathNew, `0x30` FlightPath; UI opens locally) and closes `0x2E` / `0x30` (`{0, 0x65}`). **Client bug:** `Event_CancelTaxiVendor` omits `0x2F` and `0x2D` (see §3.3). |
| `0x0237` | S2C | [0x0237-InteractionClose.md](0x0237-InteractionClose.md) | Server-forced interaction close (`{unit_id}`); clears `world + 0x6640 / +0x6644` cleanly even when opened as `0x2F` or `0x2D`. |
| **`0x00FF`** | **C2S** | [0x00FF-TaxiTravel.md](0x00FF-TaxiTravel.md) | Requests a taxi flight or shuttle transfer along `{u32 count, u32[count] taxi_route_ids}` from the open `0x07EA` NPC. |
| **`0x086F`** | **S2C** | [0x086F-VehiclePassengerAdd.md](0x086F-VehiclePassengerAdd.md) | Seats a passenger in a vehicle/taxi (`{u32 vehicle_id, 2b seat_type, 3b seat_index, u32 rider_id}`), updates `vehicle + 0x190` and `rider + 0xc0..+0xc8`, plays `soundEventIdTakeoff`, and fires `"Mount"(true)`. |
| `0x089B` | S2C | [0x089B-UnitMountLink.md](0x089B-UnitMountLink.md) | Rider-only attachment link (`{u32 rider_id, u32 vehicle_id, 2b group, 3b index}`); updates `rider + 0xc0..+0xc8` without touching `vehicle + 0x190`. |
| `0x0639` | S2C | [0x0639-ControlRevoked.md](0x0639-ControlRevoked.md) | Revokes local player movement authority (`player + 0xd50 = 0`), halting `0x0637` movement ticks during flight and allowing `0x0638` repositioning on arrival / same-world teleport. |
| `0x0638` | S2C | [0x0638-UnitCommands.md](0x0638-UnitCommands.md) | Drives the kind-9 taxi along a single spline (`EntityCommand` `5` + `16`) or multi-leg spline chain (`EntityCommand` `6` + `17`), and places the player on landing or same-world teleport (`EntityCommand` `2` + `14`). |
| **`0x083A`** | **S2C** | [0x083A-TaxiRideEffect.md](0x083A-TaxiRideEffect.md) | Empty payload; plays `UnitVehicle.soundEventIdLanding` (`+0x68`) while `player + 0xc0` still points to the kind-9 taxi. |
| **`0x08C7`** | **S2C** | [0x08C7-VehiclePassengerRemove.md](0x08C7-VehiclePassengerRemove.md) | Detaches the passenger from `vehicle + 0x190` and `rider + 0xc0`, firing `"Mount"(false)`. |
| `0x0636` | S2C | [0x0636-SetControlledUnit.md](0x0636-SetControlledUnit.md) | Restores local player movement authority (`{u32 token, bool reset_commands, u32 player_unit_id}`) after landing or same-world teleport. |
| `0x0355` | S2C | [0x0355-UnitDestroy.md](0x0355-UnitDestroy.md) | Despawns the temporary kind-9 taxi unit after `0x08C7`. |
| **`0x01AF`** | **C2S** | [0x01AF-VehicleDisembarkRequest.md](0x01AF-VehicleDisembarkRequest.md) | Empty-body disembark request (`GameLib.Disembark()`); **blocked client-side** when `vehicle->kind == 9`. |
| **`0x0141`** | **C2S** | [0x0141-RapidTransportRequest.md](0x0141-RapidTransportRequest.md) | Requests Rapid Transport (`{14b taxi_node_id, u32 client_cast_id}`), casting `Spell4` `82922` (Cash) or `82956` (Service Tokens). |
| **`0x0098`** | **C2S** | [0x0098-ActivateUnit.md](0x0098-ActivateUnit.md) | Activates a Transmat Terminal (`{u32 client_cast_id, u32 target_unit_id}`), casting `GameFormula[472].dataint0 = 8566` (`Bind to Transmatter Terminal`). |
| **`0x016D`** | **S2C** | [0x016D-BindPointSet.md](0x016D-BindPointSet.md) | Updates the character's bound `BindPoint.tbl` ID (`{u16 bind_point_id}` -> `world + 0x1694`), sets `world + 0x6f98 = 1`, and triggers tutorial `0x4A`. |
| **`0x04DB`** | **C2S** | [0x04DB-AbilityButton.md](0x04DB-AbilityButton.md) | Default click path for `RecallFrame`'s `RecallActionBtn` and `CooldownCastBtn` (`{u16 slot, u32 target_unit_id, bool pressed}`). |
| `0x009A` | C2S | [0x009A-CastAbilitySlot.md](0x009A-CastAbilitySlot.md) | Keybind (`RecallBind`) and `holdToContinueCasting == 0` path for `RecallFrame` (`{u32 client_cast_id, u16 slot, u32 target_unit_id, bool flag}`). |
| `0x00AD` | S2C | [0x00AD-WorldEntryPrepare.md](0x00AD-WorldEntryPrepare.md) | Initiates cross-world transfer for cross-world Shuttles, Rapid Transport, and Recall. |

---

## 2. Taxi Data Tables, Manager & Node Discovery

### 2.1 Client Tables (`TaxiNode.tbl` & `TaxiRoute.tbl`) [table]+[code]

**`TaxiNode.tbl`** (`261` rows, accessor `FUN_1402413c0`):

| Offset | Column | Type | Meaning |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | Node ID (`14`-bit wire field in `0x0186` and `0x0141`, `u32` array element in `0x0188`). |
| `+0x04` | `localizedTextId` | `u32` | Display name in `TaxiMap` and `ShuttlePrompt`. |
| `+0x08` | `taxiNodeTypeEnum` | `u32` | `0` = Standard taxi & Rapid Transport (`44` rows), `1` = Flight-path / Settler only — excluded from Rapid Transport `T + 0x30` (`96` rows), `2` = Rapid Transport only (`121` rows). |
| `+0x0c` | `flags` | `u32` | Bit `0` (`0x1`): auto-unlocked (`29` rows). Bit `1` (`0x2`): hidden from map unless custom logic (`14` rows). Bit `2` (`0x4`): Settler taxi network (`111` rows). |
| `+0x10` | `flightPathTypeEnum` | `u32` | `0` = Local Flight Path (`245` rows), `1` = Shuttle (`16` rows). |
| `+0x14` | `taxiNodeFactionEnum` | `u32` | `0` = Neutral (`144` rows), `1` = Exile (`56` rows, requires faction `0xA7 = 167`), `2` = Dominion (`61` rows, requires faction `0xA6 = 166`). |
| `+0x18` | `worldLocation2Id` | `u32` | `WorldLocation2.tbl` row (`worldId` at `+0x28`, `(x, y, z)` at `+0x0c..+0x14`, `worldZoneId` at `+0x2c`). |
| `+0x1c` | `contentTier` | `u32` | Pricing tier (`0..10`), used by both taxi flight pricing (`FUN_1404ae170`) and Rapid Transport pricing (`FUN_1404af1e0` / `FUN_1404af440`). |
| `+0x20` | `autoUnlockLevel` | `u32` | Unmentored character level (`player + 0x38`) auto-unlock threshold (`FUN_1404af6b0(..., 1)` in both `FUN_1404ad9b0` and `FUN_1404ada70`; `0` = never level-unlocked). |
| `+0x24` | `recommendedMinLevel` | `u32` | Recommended minimum level displayed in `TaxiMap` Rapid Transport tooltip (`FUN_140706140`). |
| `+0x28` | `recommendedMaxLevel` | `u32` | Recommended maximum level displayed in `TaxiMap` Rapid Transport tooltip (`FUN_140706140`). |

**`TaxiRoute.tbl`** (`238` rows, accessor `FUN_140241ac0`):

| Offset | Column | Type | Meaning |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | Route leg ID sent in C2S `0x00FF TaxiTravel`. |
| `+0x04` | `taxiNodeIdSource` | `u32` | Origin `TaxiNode.tbl` ID. |
| `+0x08` | `taxiNodeIdDestination` | `u32` | Destination `TaxiNode.tbl` ID. |
| `+0x0c` | `price` | `u32` | Authored copper value (all `238` rows have `100`, **never read by the client** — see §3.2). |

> **Important [table]+[code]:** Neither `TaxiNode.tbl` nor `TaxiRoute.tbl` contains a `Spline2` column. Mapping a `TaxiRoute` leg `(source, destination)` to its world `Spline2` ID is **server-owned data** (derived by matching `TaxiNode -> WorldLocation2 (worldId, x, y, z)` against `Spline2.worldId` and endpoint `Spline2Node` coordinates; see §4.3).

### 2.2 Taxi Manager (`DAT_140c659d0`, `FUN_1404adf20`) [code]

`FUN_1404adf20` prebuilds the client's routing structures at startup from `TaxiNode.tbl` and `TaxiRoute.tbl`:

- `T + 0x00`: map of all valid `TaxiNode` rows with valid `WorldLocation2`.
- `T + 0x30`: map of Rapid-Transport-eligible nodes (`taxiNodeTypeEnum != 1`).
- `T + 0x60`: per-`worldId` graph objects containing node adjacency lists (`FUN_1404afb70`) for **intra-world** routes (`source.worldId == dest.worldId`), weighted by Euclidean distance between node `WorldLocation2` positions (`FUN_1404ae460`).
- `T + 0x90`: map of all `TaxiRoute` rows by route ID.
- `T + 0xF0`: map keyed by `(source_node_id, dest_node_id)` for **cross-world** routes (`source.worldId != dest.worldId`). All 7 cross-world routes in `TaxiRoute.tbl` are Shuttles (`flightPathTypeEnum == 1`):
  - Route `11`: node `8 -> 9` (world `625 -> 170`)
  - Route `12`: node `9 -> 8` (world `170 -> 625`)
  - Route `51`: node `35 -> 38` (world `1229 -> 51`)
  - Route `52`: node `32 -> 35` (world `1221 -> 1229`)
  - Route `53`: node `37 -> 38` (world `1221 -> 51`)
  - Route `77`: node `56 -> 55` (world `1229 -> 22`)
  - Route `78`: node `57 -> 55` (world `1221 -> 22`)
- `T + 0x108`: red-black tree of character-unlocked `TaxiNode` IDs, populated by `0x0188` / `0x0186` and cleared by `0x0187`.
- `T + 0x188`: temporary `u32` destination `taxi_node_id` written by `FUN_1403993c0` during local `0x0141` Rapid Transport cast validation.

### 2.3 Faction Check & World-Entry Ordering (`world + 0x1bf0`) [code]

Both [0x0188 TaxiNodeList](0x0188-TaxiNodeList.md) (`FUN_1404accf0`) and [0x0186 TaxiNodeUnlocked](0x0186-TaxiNodeUnlocked.md) (`FUN_1404aceb0`), as well as `FUN_1404adb70`, resolve the local player's faction from **`*(world + 0x1bf0)`** (`vtable + 0x18` returns faction ID; `0xA7 = 167` Exile matches `taxiNodeFactionEnum == 1`, `0xA6 = 166` Dominion matches `taxiNodeFactionEnum == 2`, `0` matches any).

`InsGrep` across the entire binary (`0x1bf0]`) proves that **`world + 0x1bf0` is initialized ONLY by S2C [0x019B AssignLocalPlayer](0x019B-AssignLocalPlayer.md) (`FUN_1403b5ad0`)**, which copies `*(player_unit + 0x110)` (the `initial_faction_id` faction object seeded when the player unit was registered by [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md)):

- **Mandatory server world-entry rule:** send `0x0262` (with nonzero `initial_faction_id`: `167` Exile or `166` Dominion) **and** `0x019B` **before** sending `0x0188 TaxiNodeList` (or `0x0186`). If `0x0188` arrives before `0x019B` (or while `initial_faction_id == 0`), `*(world + 0x1bf0)` is `NULL`, `iVar5 == 0`, and **every Exile/Dominion taxi node in `0x0188` is silently dropped** (`0x0186` returns `0x80004005` without firing `FlightPathUpdate`).

### 2.4 Node Unlock Rules (`FUN_1404ad9b0` vs `FUN_1404ada70`) [code]

The client uses two distinct unlock predicates:

1. **Flight Path / Shuttle usability (`FUN_1404ad9b0`):** returns `true` when:
   - `(node.flags & 1) != 0` **and** `node.taxiNodeTypeEnum` is `0` or `1`, **OR**
   - `node.ID` is in the character's unlocked set `T + 0x108` (`0x0188` / `0x0186`), **OR**
   - `node.taxiNodeTypeEnum` is `0` or `1`, `node.autoUnlockLevel != 0`, and `*(uint *)(player_unit + 0x38) >= node.autoUnlockLevel` (`FUN_1404af6b0(..., 1)` — note almost all starter-zone and capital standard kiosks have `autoUnlockLevel = 3` or `11`!).
   - Additionally, for **Settler taxis** (`(node.flags & 4) != 0`), `Unit:GetFlightPaths` (`FUN_14065d8f0`) forces `bUnlocked = true` for all reachable settler nodes without requiring `T + 0x108`, and `FUN_1404acfa0` (`0x00FF`) permits travel when `(origin.flags & 4) != 0` and `(dest.flags & 4) != 0`.
2. **Rapid Transport usability (`FUN_1404ada70`):** ignores `T + 0x108` completely! Returns `true` when `node` is in `T + 0x30` (`taxiNodeTypeEnum != 1`), faction matches (`FUN_1404adb70`), and either:
   - `(node.flags & 1) != 0` **and** `node.taxiNodeTypeEnum` is `0` or `2`, **OR**
   - `node.autoUnlockLevel != 0` **and** `*(uint *)(player_unit + 0x38) >= node.autoUnlockLevel` (note: `+0x38` is the player's **actual unmentored level**, not effective/rallying level `+0x3c`).

---

## 3. Taxi & Shuttle NPC Interaction & Route Request (`0x07EA` -> `0x00FF`)

### 3.1 How a Unit Becomes a Taxi Kiosk or Shuttle (`FUN_140479560`) [code]+[table]

`Creature2.taxiNodeId` (`+0x180` in `Creature2.tbl`, cached at `unit->pCreature2 + 0x74`, nonzero on 130+ NPC/kiosk rows) drives taxi activation in `FUN_140479560` (`0x140479560`, range **`6.0` m**, activation handler `FUN_14039d5a0 -> FUN_1403a71f0`):

| `0x07EA` type | Name | Client selection condition (`FUN_140479560`) | Local Apollo event fired |
|---|---|---|---|
| `0x2D` (`45`) | `Shuttle` | `FUN_14047aaa0(unit) != 0` (`TaxiNode.flightPathTypeEnum == 1`) | `InvokeShuttlePrompt(unit)` |
| `0x2E` (`46`) | `FlightPathSettler` | `flightPathTypeEnum != 1` and `FUN_14047ab20(unit) != 0` (`(TaxiNode.flags & 4) != 0`) | `InvokeTaxiWindow(unit, true)` |
| `0x2F` (`47`) | `FlightPathNew` | Not Shuttle/Settler, `FUN_1404ad9b0(node_id) == 0` (not yet unlocked), and `FUN_1404adb70(node_id) != 0` (player faction allowed) | `InvokeTaxiWindow(unit, false)` |
| `0x30` (`48`) | `FlightPath` | Not Shuttle/Settler, `FUN_1404ad9b0(node_id) != 0` (already unlocked), and `FUN_1404adb70(node_id) != 0` | `InvokeTaxiWindow(unit, false)` |

- **Node discovery on `0x2F` (`FlightPathNew`) [code]+[lua]:** When a player interacts with an undiscovered taxi NPC, the client sends `0x07EA {npc_unit_id, 0x2F}` and opens `TaxiMap` immediately. On receiving `0x07EA` with `0x2F` (or `0x30` if unsynced) within 6.0 m and valid faction, the server should persist the node unlock and send S2C [0x0186 TaxiNodeUnlocked](0x0186-TaxiNodeUnlocked.md) `{taxi_node_id}`, which fires `FlightPathUpdate` so `TaxiMap` redraws with the origin unlocked and destinations clickable.

### 3.2 Route Search, Pricing & `0x00FF TaxiTravel` [code]+[table]+[lua]

1. **Multi-hop Flight Paths (`0x2E`, `0x2F`, `0x30`):**
   - `TaxiMap.lua` calls `unitTaxi:GetFlightPaths()` (`FUN_14065d8f0`). For each candidate destination `TaxiNode` in the same `worldId` matching faction (and reachable in the graph when `bIsSettler`), `FUN_1404ad310` computes the route through `T + 0x60`:
     - **Direct-edge shortcut (`FUN_1404ad310`):** if a direct single-leg `TaxiRoute` `(origin -> dest)` exists in `T + 0x60`, the client selects that 1-leg route immediately without searching multi-hop paths.
     - **Multi-hop DFS branch-and-bound (`FUN_1404ad660`, `[code]`):** otherwise, `FUN_1404ad660` runs a depth-first branch-and-bound search **minimizing total copper cost (`FUN_1404ae170`)**, requiring **every intermediate transit node** along the path to pass **both** `FUN_1404ad9b0` (usable/unlocked via `flags & 1`, `T + 0x108`, or `player_level >= autoUnlockLevel`) **and** `FUN_1404adb70` (faction-allowed)! (For Settler networks `bIsSettler`, `FUN_14065d8f0` instead tests general graph reachability via `FUN_1404ae460` when populating `tNodes`.)
   - **Server `0x00FF` validation (`[code][inferred]`):** verify that:
     1. Every `route_id` exists in `TaxiRoute.tbl` and forms a contiguous chain (`leg[i].taxiNodeIdDestination == leg[i+1].taxiNodeIdSource`).
     2. `leg[0].taxiNodeIdSource == npc_creature.taxiNodeId`.
     3. Unless `(origin.flags & 4) != 0 && (dest.flags & 4) != 0` (Settler network), origin, final destination, and intermediate nodes satisfy `FUN_1404ad9b0` (in `T + 0x108`, `(flags & 1) != 0`, or `player_unmentored_level >= autoUnlockLevel`) and match player faction.
   - **Price formula (`FUN_1404ae170`, [code]+[table]):**
     `TaxiRoute.tbl`'s `price` column (`100`) is **ignored** by the client. Instead, for a path of legs $L_1 \dots L_k$, the client sums per leg:
     $$\text{cost}_{\text{copper}} = \sum_{i=1}^{k} \left\lfloor \text{dest}(L_i).\text{contentTier}^2 \times \text{GameFormula}[952].\text{datafloat0} \right\rfloor$$
     where `GameFormula[952].datafloat0 = 132.75` (`0x3b8`). For example, a single leg to a `contentTier = 1` node displays `132` copper (`1s 32c`); `contentTier = 0` displays `0` copper (`TaxiMap.lua` hides `CashWindow` when `nPrice <= 0`). To match the client UI price, the server must charge this exact formula rather than `TaxiRoute.price`.
   - Clicking a destination node calls `unitTaxi:PurchaseFlightPath(idNode)` (`FUN_14065e6c0 -> FUN_1404acfa0`), sending **C2S [0x00FF TaxiTravel](0x00FF-TaxiTravel.md) `{u32 count, u32[count] taxi_route_ids}`** and calling `Event_CancelTaxiVendor()`.

2. **Shuttles (`0x2D`):**
   - `TaxiMap.lua` opens `ShuttlePrompt`, calling `unitTaxi:GetTransferDestination()` (`FUN_14065e760`) to look up the unique outgoing route from `npc_creature.taxiNodeId` (checking `T + 0x60` same-world routes and `T + 0xF0` cross-world routes) and display the destination node's `localizedTextId`.
   - Clicking `Yes` calls `unitTaxi:TakeShuttle()` (`FUN_14065e720 -> FUN_1404ad250`), sending **C2S [0x00FF TaxiTravel](0x00FF-TaxiTravel.md) `{count = 1, taxi_route_ids = [route_id]}`** (cost is `0` for shuttles in `TaxiMap.lua`, or check `contentTier` — all 7 cross-world shuttle destination nodes have `contentTier == 0` except check server policy; `ShuttlePrompt` displays no `CashWindow`).
   - Same-world shuttles fly a spline or teleport within the world; the 7 cross-world shuttles (`T + 0xF0`) transfer the player to `dest_world_loc.worldId` via [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md) (`_WORLD-ENTRY.md`).

### 3.3 Client Close Quirk (`Event_CancelTaxiVendor` Omits `0x2F` and `0x2D`) [code]

`Event_CancelTaxiVendor()` (`FUN_14042efb0`) is implemented as:

```c
if (*(int *)(world + 0x6644) == 0x30 || *(int *)(world + 0x6644) == 0x2e) {
    FUN_1403a71f0(world, 0, 0x65, 1); // sends C2S 0x07EA {0, 0x65}
}
```

It **forgets `0x2F` (`FlightPathNew`) and `0x2D` (`Shuttle`)**!
- When a player opens a newly discovered taxi kiosk (`0x2F`), receives `0x0186`, and immediately purchases a flight (`0x00FF`) or closes the window, `world + 0x6644` is still `0x2F` — so `Event_CancelTaxiVendor()` **does NOT send `0x07EA {0, 0x65}`** and leaves `(world + 0x6640, world + 0x6644) = (npc, 0x2F)` until the range check trips or the server closes it.
- Likewise, closing `ShuttlePrompt` (`0x2D`) calls `self.wndShuttlePrompt:Hide()` without sending `0x07EA {0, 0x65}`.
- **Server rule:** when starting a flight/shuttle on `0x00FF`, send **S2C [0x0237 InteractionClose](0x0237-InteractionClose.md) `{npc_unit_id}`** (which clears `world + 0x6640 / +0x6644` without echoing `0x07EA`) and clear server-side interaction state immediately; never block a player waiting for `0x07EA {0, 0x65}` after `0x2F` or `0x2D`.

---

## 4. Flight Execution: Takeoff, Spline Movement & Landing

### 4.1 Takeoff Packet Sequence [code]+[table]+[inferred]

Upon validating `0x00FF TaxiTravel` and deducting copper (S2C `0x01AA` / currency update):

1. **Close NPC interaction:** S2C [0x0237 InteractionClose](0x0237-InteractionClose.md) `{npc_unit_id}`.
2. **Dismount personal mount if mounted:** clear any active mount buff/link before seating in the taxi.
3. **Revoke player movement authority:** S2C [0x0639 ControlRevoked](0x0639-ControlRevoked.md) `{}` (empty).
   - **Why `0x0639` is required [code]:** `FUN_1403a25c0` (the per-tick player controller) and `FUN_14057a2c0` (the `0x0637` movement-tick sender) check `controlled_unit + 0xd50 != 0` — attaching `player + 0xc0` to a kind-9 taxi does **not** clear `+0xd50` by itself! Furthermore, `FUN_14057a830` (`0x0638 UnitCommands` handler) drops server movement commands for any unit whose `+0xd50 != 0`. Sending `0x0639` stops `0x0637` spam during flight and lets the server reposition the player cleanly at landing.
4. **Spawn the kind-9 Taxi vehicle:** S2C [0x0262 RegisterWorldUnit](0x0262-RegisterWorldUnit.md) with:
   - `unit_id`: fresh server unit ID (`taxi_unit_id`).
   - `unit_kind = 9` (`CreationTypeEnum == 9`, body reader `FUN_140096750`, setup `0x140457414`):
     - `18` bits `creature2_id`, `14` bits `unit_vehicle_id`, `3` bits `passenger_count = 0`.
     - Verified `.tbl` taxi vehicle tuples (`UnitVehicle.vehicleTypeEnum == 5`, `numberPassengers == 1`):
       - **Standard Dropship (`DTA Dropship`):** `creature2_id = 6578`, `unit_vehicle_id = 335` (`soundEventIdTakeoff = 60621`, `soundEventIdLanding = 60620`), `faction_id = initial_faction_id = 219`, `display_info_id = 22110`, `outfit_info_id = 7617`.
       - **World Taxi Speeder:** `creature2_id = 37280`, `unit_vehicle_id = 335`, `faction_id = initial_faction_id = 219`, `display_info_id = 27805`, `outfit_info_id = 0`.
       - **Settler Hover Taxi:** `creature2_id = 26671` (or `36244`), `unit_vehicle_id = 473`, `faction_id = initial_faction_id = 219`, `display_info_id = 29207`, `outfit_info_id = 0`.
   - `entries_88`: health (`id = 0, tag = 0, value = 100`) and level (`id = 10, tag = 0, value = 60`).
   - `entries_98`: initial `SetTime(server_ms)`, `SetPosition(start_pos, blend = 0)`, `SetRotation(start_rot, blend = 0)`.
5. **Seat the player in the taxi:** S2C [0x086F VehiclePassengerAdd](0x086F-VehiclePassengerAdd.md):
   - `{vehicle_unit_id = taxi_unit_id, seat_type = 1, seat_index = 0, rider_unit_id = player_unit_id}`.
   - Updates `taxi + 0x190`, attaches the player model (`FUN_140470650`), sets `player + 0xc0 = taxi_unit_id, +0xc4 = 1, +0xc8 = 0` (`GameLib.GetPlayerTaxiUnit()` now returns the taxi unit), plays `UnitVehicle.soundEventIdTakeoff` (`+0x64`), and fires Lua `"Mount"(true)`.
   - *(Note: embedding the rider directly in `0x0262`'s `passenger_count = 1` array also links `taxi + 0x190` and `player + 0xc0` and plays `soundEventIdTakeoff`, **except** `0x0262` does not fire Lua `"Mount"(true)`. Spawning with `passenger_count = 0` followed by `0x086F` runs both vehicle and Lua hooks cleanly.)*
6. **Start spline movement on the taxi unit:** S2C [0x0638 UnitCommands](0x0638-UnitCommands.md) on `taxi_unit_id` (or included in `0x0262` `entries_98` after `SetPosition`): see §4.2.

### 4.2 Spline Movement Commands (`EntityCommand` `5`/`6` & `16`/`17`) [code]+[table]

While `player + 0xc0` references `taxi_unit_id`, `FUN_1405b5070` (unit movement tick) automatically locks the rider's world transform to the vehicle's seat transform every frame. The server drives **only `taxi_unit_id`** via [0x0638 UnitCommands](0x0638-UnitCommands.md) (`reset_commands = 1, server_controlled = 1`):

#### Single-Leg Flight (`count == 1`): `EntityCommand` `5` (`SetPositionSpline`) + `16` (`SetRotationSpline`)
- **`SetTime` (type `0`):** `value = server_tick_ms`.
- **`SetPositionSpline` (type `5`, `CommandPosition5`, handler `FUN_140713cf0 -> FUN_140781780 -> FUN_140781860`):**
  - `spline2_id` (`u32`): `Spline2.tbl` ID in the current `worldId` (must have `>= 2` rows in `Spline2Node.tbl`).
  - `speed` (`f32`): **`-1.0f`** to use the spline's authored per-node `Spline2Node.frameTime` timing (`FUN_1407a5a70`), or **`> 0.0f`** to override with a constant world-units/second speed (e.g. `30.0f`).
  - `start_progress` (`f32`): `0.0f` (`0.0..1.0` normalized progress at start).
  - `offset` (`HalfVector3`): `{0, 0, 0}`.
  - `spline_mode` (`4` bits): **`0`** (one-shot forward; modes `0, 3, 9, 10` detach/finish at `u >= 1.0`, whereas other modes loop/ping-pong in `FUN_1407814e0`).
  - `elapsed_offset_ms` (`u32`): `0`.
  - `unknown_1c` (`bool`): `0` (copied to `track + 0x5c`).
  - `blend` (`bool`): `0`.
  - `unknown_24` (`bool`): `0` (copied to `track + 0x5d`).
- **`SetRotationSpline` (type `16`, `CommandRotation16`, handler `FUN_140715570 -> FUN_1407825e0 -> FUN_1407826c0`):**
  - `spline2_id` (`u32`): same `Spline2.tbl` ID.
  - `speed_half` (`u16` IEEE-754 binary16, unpacked via `FUN_1401c9770`): **`0xBC00` (`-1.0` half-float)** for authored `frameTime`, or half-float matching `speed` (`> 0`).
  - `start_progress` (`f32`): `0.0f`.
  - `spline_mode` (`4` bits): `0`.
  - `elapsed_offset_ms` (`u32`): `0`.
  - `blend` (`bool`): `0`.
  - `unknown_18` (`bool`): `0`.

#### Multi-Leg Flight (`count >= 1`): `EntityCommand` `6` (`SetPositionSplineChain`) + `17` (`SetRotationSplineChain`)
`FUN_1407819a0` / `FUN_140781d90` is **purpose-built in the client for multi-leg `vehicleTypeEnum == 5` taxi rides** [code]:
- Concatenates `count` `Spline2` IDs (`u32[count]`) into one seamless composite spline (`FUN_1407a5920`), so the server can send the **entire multi-hop route in one command** at takeoff without mid-air handoff jitter!
- When `unit + 0xb8` has `UnitVehicle.vehicleTypeEnum == 5` (Taxi), `FUN_140781d90` and `FUN_1407814e0` automatically trigger taxi takeoff/landing presentation states (`FUN_14045bf30(taxi_unit, 4)` / `FUN_14045bf30(taxi_unit, 3)`) at spline markers `0x65` / `0x66` inserted by `FUN_1407a6e40` according to `endpoint_flags`:
  - `count` (`10` bits): number of `Spline2` legs.
  - `spline2_ids` (`u32[count]`): ordered `Spline2.tbl` IDs for each `TaxiRoute` leg.
  - `speed_half` (`u16` half-float): `0xBC00` (`-1.0` = authored timing) or positive speed half-float.
  - `start_progress` (`f32`): `0.0f`.
  - `start_param` (`f32`): `0.0f` (`-1.0f` or `0.0f`; clamped/passed to `FUN_1407a6e40`).
  - `end_param` (`f32`): **`-1.0f`** (uses full composite spline length `*(float *)(spline + 0x48)`).
  - `offset` (`HalfVector3`): `{0, 0, 0}`.
  - `spline_mode` (`4` bits): `0` (one-shot).
  - `elapsed_offset_ms` (`u32`): `0`.
  - `endpoint_flags` (`u32`, low 4 bits examined by `FUN_1407a6e40`): bit `0`/`1` inserts takeoff marker (`0x66`/`0x65`) at start; bit `2` (`0x4`) inserts landing marker (`0x65`) at end (e.g. `0x5` = takeoff + landing markers; exact retail value is **[unproven — needs capture]**; `0` disables synthetic endpoint markers).
  - `blend` (`bool`): `0`; `unknown_38` (`bool`): `0`.
- Pair with **`SetRotationSplineChain` (type `17`, `CommandRotation17`)** with the identical `count`, `spline2_ids`, `speed_half`, `start_progress = 0.0f`, `start_param = 0.0f`, `end_param = -1.0f`, `spline_mode = 0`, `elapsed_offset_ms = 0`, `endpoint_flags`, `blend = 0`.

### 4.3 Server Route-to-Spline Resolution & Flight Duration [table]+[inferred]

- `Spline2.tbl` (`13,304` rows) stores `{ID, worldId, splineTypeEnum}`; `Spline2Node.tbl` (`380,576` rows, `ID = (spline2Id << 10) | ordinal`) stores `{splineId, ordinal, position0..2, facing0..3, frameTime, splineNodeType, ...}`.
- Because `TaxiRoute.tbl` lacks a `spline2Id` column, the server builds its `(taxiRouteId -> spline2Id, duration_ms, dest_pos, dest_yaw)` table offline or at startup by matching `(sourceNode.worldId == Spline2.worldId)` and minimizing endpoint distances `dist(first_node.pos, source_world_loc.pos) + dist(last_node.pos, dest_world_loc.pos)`.
- Flight duration: when `speed = -1.0`, total duration is determined by the spline's authored `frameTime` curve; when `speed > 0.0`, duration is `arc_length / speed`. Updating the player's server-side AOI position along the spline periodically during flight ensures destination NPCs/terrain stream in smoothly before touchdown.

### 4.4 Landing & Dismount Sequence [code]+[inferred]

When the flight timer reaches touchdown:

1. **Play landing SFX:** S2C [0x083A TaxiRideEffect](0x083A-TaxiRideEffect.md) `{}` (must arrive **while** `player + 0xc0 == taxi_unit_id`).
2. **Remove player from taxi:** S2C [0x08C7 VehiclePassengerRemove](0x08C7-VehiclePassengerRemove.md) `{vehicle_unit_id = taxi_unit_id, rider_unit_id = player_unit_id}`.
3. **Place player at destination:** S2C [0x0638 UnitCommands](0x0638-UnitCommands.md) on `player_unit_id` (`reset_commands = 1, server_controlled = 1`):
   - `[SetTime(server_ms), SetPosition(dest_pos, blend = 0), SetRotation(dest_rot, blend = 0)]`.
   - Accepted by `FUN_14057a830` because `player + 0xd50` is still `0` from `0x0639`!
4. **Restore player control:** S2C [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) `{token = next_token, reset_commands = 1, unit_id = player_unit_id}`.
5. **Despawn taxi vehicle:** S2C [0x0355 UnitDestroy](0x0355-UnitDestroy.md) `{unit_id = taxi_unit_id, flag = 0}`.

> **Disconnect / mid-flight relog safety [inferred]:** If a player disconnects mid-flight, either complete the transfer to the final destination `WorldLocation2` on logout or spawn/resume at a safe ground node on next `0x025E` login rather than leaving the character suspended in mid-air without a taxi unit.

---

## 5. Rapid Transport (`0x0141`)

### 5.1 UI & Eligibility (`TaxiMap.lua`, `FUN_1404adfe0`) [code]+[table]+[lua]

- Opened from `InterfaceMenuList` (`ToggleTaxiMap` without an NPC interaction, `unitTaxi == nil`).
- Lists nodes from `T + 0x30` (`TaxiNode.taxiNodeTypeEnum != 1`) matching player faction (`FUN_1404adb70`).
- Unlocked per `FUN_1404ada70` (§2.4: `flags & 1` with `type in {0, 2}`, or `player_actual_level >= autoUnlockLevel`).
- **Minimum same-world distance (`FUN_1404adfe0`, [code]+[table]):** if `dest.worldId == current_world_id` and 3D Euclidean distance `dist(player_pos, dest_pos) < GameFormula[1323].datafloat0` (**`200.0` m**), `bOrigin` is set in `TaxiMap` and casting fails with `Spell4CastResult` `330` (`RapidTransport_Invalid`).

### 5.2 Spells & Exact Pricing Formulas (`FUN_140520710`, `FUN_1404af1e0`, `FUN_1404af440`) [code]+[table]

`GameFormula[1307]` (`0x51b`) defines the two Rapid Transport spells:
- **Primary (Cash):** `dataint0 = 82922` (`Rapid Transport - Global - Tier 1`, `Spell4Base = 58296`, `castTime = 5000` ms, `spellCoolDown = 3,600,000` ms = 1 hour, `SpellEffectType = 139`). Used whenever `82922` is **not** on cooldown in `player + 0x1608`.
- **Cooldown Bypass (Service Tokens):** `dataint01 = 82956` (`Rapid Transport - Global - Service Tokens - Tier 1`, `Spell4Base = 58330`, `castTime = 5000` ms, `spellCoolDown = 0`, `SpellEffectType = 139`). Used automatically when `82922` **is** on cooldown.

`GameFormula[1310]` (`0x51e`: `dataint0 = 2, dataint01 = 10, datafloat0 = 40.0, datafloat01 = 2500.0, datafloat02 = 2.0`) and `GameFormula[952]` (`0x3b8`: `datafloat0 = 132.75`) govern the exact costs:

1. **Cash Cost (`FUN_1404af1e0`, copper):**
   $$\text{base} = \text{dest.contentTier} \times 40.0 \times 132.75 = \text{dest.contentTier} \times 5310.0$$
   - **Same world (`current_world_id == dest.worldId`):**
     $$\text{cost}_{\text{copper}} = \left\lfloor \sqrt{\Delta x^2 + \Delta y^2 + \Delta z^2} + \text{dest.contentTier} \times 5310.0 \right\rfloor$$
   - **Cross world (`current_world_id != dest.worldId`):**
     $$\text{cost}_{\text{copper}} = \left\lfloor \text{dest.contentTier} \times (5310.0 + 2500.0) \right\rfloor = \text{dest.contentTier} \times 7810$$
2. **Service Token Cost (`FUN_1404af440`, account currency `9`):**
   $$\text{cost}_{\text{tokens}} = \min\!\left(10,\; 2 + \max(0,\; \text{dest.contentTier} - 1)\right)$$

### 5.3 Wire Request & Server Execution [code]+[inferred]

1. Clicking the `ActionConfirmButton` sends **C2S [0x0141 RapidTransportRequest](0x0141-RapidTransportRequest.md) `{14b taxi_node_id, u32 client_cast_id}`** and fires the local Window event `"RapidTransportResult"(taxi_node_id, cast_result)` on the button (`TaxiMap.lua` closes the map when `cast_result == 0`).
2. Server checks whether `82922` is on cooldown for this character to select `82922` (Cash) vs `82956` (Service Tokens), validates node eligibility, 200 m distance, combat/movement state (`Prerequisite` `37806`), and currency:
   - On failure: sends S2C `0x07FC SpellCastResult` (`330 RapidTransport_Invalid`, `19 NotEnoughCash`, `331 ServiceTokens_InsufficentFunds`, etc.).
   - On success: starts the 5000 ms cast (`0x07FD SpellStartOwn` / `0x0807 SpellStart` for `82922` or `82956`, interruptible on movement/damage).
   - When the 5000 ms cast completes (`0x07FE SpellFinish`): deducts Cash or Service Tokens, starts the 1-hour (`3,600,000` ms) cooldown (`0x0804 SpellCooldown`) when `82922` was cast, and executes a same-world or cross-world teleport (§7.4) to `WorldLocation2[dest.worldLocation2Id]`.

---

## 6. Transmat Terminals & Bind Points (`0x0098` -> `0x016D`)

### 6.1 `BindPoint.tbl` & Transmat Terminal Units [table]+[code]

**`BindPoint.tbl`** (`62` rows, accessor `FUN_1401ed460`):

| Offset | Column | Type | Meaning |
|---|---|---|---|
| `+0x00` | `ID` | `u32` | Bind point ID (`u16` in `0x016D` and `world + 0x1694`). |
| `+0x04` | `bindPointFactionEnum` | `u32` | `0` = Neutral (`6` rows), `1` = Exile (`28` rows, requires effective faction `0xA7 = 167`), `2` = Dominion (`28` rows, requires effective faction `0xA6 = 166`). |
| `+0x08` | `localizedTextId` | `u32` | Display name returned by `GameLib.GetBindPoint()` (`FUN_1406fbcf0`). |

> **Important [table]:** `BindPoint.tbl` has **no `worldLocation2Id` column**! However, in `Creature2.tbl`, 55 Transmat Terminal rows (`CreationTypeEnum == 18`, `activationFlags == 0`) carry **`Creature2.bindPointId`** (`+0x178` in `.tbl`, cached at `unit->pCreature2 + 0x6c`). The server maps `bind_point_id -> (worldId, position, yaw)` from the world placement of the corresponding Transmat Terminal creature (plus a safe offset in front of the pad) or an explicit bind-location table.

### 6.2 Terminal Activation (`0x04` `BindPoint`) & `0x0098 ActivateUnit` [code]+[table]

1. **Client interactability (`FUN_140479560` -> `FUN_14045b830`, [code]):**
   - `FUN_14045b830(unit)` returns `true` iff:
     - `unit->pCreature2 + 0x6c` (`bindPointId`) is nonzero,
     - **`*(int *)(world + 0x1694) != bindPointId`** (the terminal is **not** already the player's current bind point!),
     - `BindPoint.tbl[bindPointId]` exists, and
     - `bindPointFactionEnum` is `0`, or `1` with `player_effective_faction == 0xA7` (`unit + 0x118`), or `2` with `player_effective_faction == 0xA6`.
   - When `true`, `FUN_140479560` enables activation entry **`0x04` (`BindPoint`)** (`@0x140c48270`, range `6.0` m, handler `FUN_14039d840`). Overhead/minimap icon state in `FUN_14046c700` also switches from `0x45e` (unbound terminal) to `0x460` (bound terminal, `Unit:IsCurrentBindPoint()` `FUN_140654200 == true`).
2. **Client cast (`FUN_14039d840` -> `FUN_14039c1e0`, [code]+[table]):**
   - Looks up **`GameFormula[472]` (`0x1d8`) `.dataint0 = 8566`** (`Bind to Transmatter Terminal`, `Spell4Base = 7573`, `targetMaxRange = 10.0` m, `castTime = 0` instant, `effectType = 7` on target + `effectType = 11` `2600` ms visual on caster).
   - If sitting/emoting (`controlled_unit + 0x1cc != 0`), stands up first and queues executor case `2`.
   - Runs local cast validation `FUN_1403988d0` and sends **C2S [0x0098 ActivateUnit](0x0098-ActivateUnit.md) `{u32 client_cast_id, u32 target_unit_id}`**.
3. **Server handling & `0x016D BindPointSet` ([code]+[inferred]):**
   - Validate `target_unit_id` exists in world, has `Creature2.bindPointId != 0`, player is alive and within `10.0` m, `bindPointId != current_bind_point_id`, and `BindPoint.bindPointFactionEnum` matches player faction.
   - Complete the instant `8566` spell cast (`0x07FD` / `0x07FE` / visual effect so the 2.6 s bind beam plays), persist `bind_point_id` on the character, and send **S2C [0x016D BindPointSet](0x016D-BindPointSet.md) `{u16 bind_point_id}`**.
   - `FUN_1403cbb10` stores `world + 0x1694 = bind_point_id`, sets `world + 0x6f98 = 1` (triggering unit activation/icon re-evaluation so the terminal immediately becomes non-activatable and displays the active-bind marker `0x460`), and triggers tutorial `0x4A`.
   - **World-entry persistence:** on every subsequent world entry, populate `param_2[0x35]` (`+0xd4`) in [0x025E CharacterInitialize](0x025E-CharacterInitialize.md) (`FUN_1403b5f80`), which writes `world + 0x1694` directly without needing a separate `0x016D`.

---

## 7. Recall to Bind & Teleport Effect `65`

### 7.1 `RecallFrame`, `CodeEnumRecallCommand`, & `GCBar` Shortcuts [code]+[table]+[lua]

`GameLib.CodeEnumRecallCommand` (`0x14070b2dc`, bitmask `0x302c0000` in `GameLib.SetDefaultRecallCommand` `FUN_1406fbed0`, stored at `world + 0x7548`, default `18`) indexes `DAT_140c89d80[content_id]` (`ActionBarButton` `ContentType="GCBar"`):

| Enum | Name | `GameFormula` | `Spell4` ID | `Spell4Base` ID | Cast / Cooldown | Bypass (`Spell4ServiceTokenCost`) | `Spell4Effects` |
|---|---|---|---|---|---|---|---|
| `18` (`0x12`) | `BindPoint` | `777` (`0x309`) | **`8568`** | **`7575`** | `10` s / `20` min (`1,200,000` ms, CD `168`) | `10` Service Tokens (row `4`) | **`effectType = 65`**, `dataBits00 = 0` |
| `19` (`0x13`) | `House` | `778` (`0x30a`) | `38408` | `22919` | `10` s / `20` min (`1,200,000` ms, CD `169`) | `10` Service Tokens (row `5`) | `effectType = 22` + `17` |
| `21` (`0x15`) | `Warplot` | `838` (`0x346`) | `42408` | `26599` | `10` s / `15` min (`900,000` ms) | None | `effectType = 48` |
| `28` (`0x1C`) | `Illium` | `1112` (`0x458`) | `70865` | `47769` | `10` s / `30` min (`1,800,000` ms) | `10` Service Tokens (row `7`) | **`effectType = 65`**, `dataBits00 = 43072` (`WorldLocation2`) |
| `29` (`0x1D`) | `Thayd` | `1111` (`0x457`) | `70864` | `47768` | `10` s / `30` min (`1,800,000` ms) | `10` Service Tokens (row `6`) | **`effectType = 65`**, `dataBits00 = 15408` (`WorldLocation2`) |

### 7.2 Critical Requirement: `world + 0xa90` Ability List & Exact C2S Packets [code]+[lua]

All five `GCBar` Recall slots (`18, 19, 21, 28, 29`) have `vtable + 0x08 -> FUN_14019acd0` returning **`3`** (kind-3 ability shortcut), `vtable + 0x40 -> FUN_1405c9b90`, and `vtable + 0x50 -> FUN_1405c9900`:

1. **Why `Spell4Base` `7575` MUST be in `world + 0xa90` [code]:**
   - `GCBar` `18`'s refresh method `FUN_14077f830` checks `BindPoint.tbl[world + 0x1694] != NULL` and calls `FUN_1405c7960(slot, 8568) -> FUN_1405c7620`, storing `slot + 0x114 = 8568` (`Spell4`) and **`slot + 0x118 = 7575` (`Spell4Base`)**.
   - Both `FUN_1405c8ec0` (icon/tooltip/cooldown refresh) and `FUN_1405c9900` (button/keybind input) look up `slot + 0x118` (`7575`) in **`world + 0xa90` (`count` at `world + 0xa98`)**, matching `*(int *)(entry + 0x40) == 7575` and resolving the active tier via `FUN_1405a4b80(entry, 1)` (`world + 0xaa8` ability book)!
   - **If `Spell4Base` `7575` is missing from `world + 0xa90` (location-`4` item records in `0x025E` / `0x0111`) or inactive in `world + 0xaa8` (`0x01A0` / `0x017B`), `FUN_1405c9900` returns immediately without sending any packet!** Every character must be granted the base Recall ability (`Spell4Base` `7575`, tier `1` -> `Spell4` `8568`; and `22919` / `26599` / `47768` / `47769` when unlocked) in their ability list and ability book.

2. **Two C2S Opcodes Triggered by Recall (`0x04DB` and `0x009A`) [code]:**
   - **Clicking `RecallActionBtn` or `CooldownCastBtn` in `RecallFrame` (with default `spell.holdToContinueCasting == 1`):**
     `ActionBarButton` sends button-down (`param_2 == 2`) and a button-up inside the button (`param_2 == 0`; outside it is `3`, which sends nothing) into `FUN_1405c9900` (`spec/rules/action-bar-button.md` §5), which sends **C2S [0x04DB AbilityButton](0x04DB-AbilityButton.md) `{u16 slot, u32 target_unit_id, bool pressed = 1}`** (`FUN_1403bd3d0`) followed on mouse-up by `0x04DB` with `pressed = 0` (`FUN_1403bd8b0`).
   - **Pressing the `RecallBind` keybind (`0x1404d85ef`) — or clicking with `spell.holdToContinueCasting == 0`:**
     The keybind dispatches `slot->vt+0x40(slot, 0)` (`param_2 == 0` with `slot + 0x110 != 2`), which routes in `FUN_1405c9900` to `FUN_1403bd6d0 -> FUN_14039a040`, sending **C2S [0x009A CastAbilitySlot](0x009A-CastAbilitySlot.md) `{u32 client_cast_id, u16 slot, u32 target_unit_id, bool flag}`**.
   - **Server rule:** handle **both** `0x04DB` (`pressed = 1`) and `0x009A` on the character's ability-list `slot` via the unified server spell-cast pipeline!

3. **Service Token Cooldown Bypass (`CooldownCastBtn`, [code]+[table]+[xml]):**
   - In `RecallFrame.xml`, `CooldownCastBtn` is an ordinary `ActionBarButton` (`ContentType="GCBar" ContentId="18" HideCoolDown="1"`). It sends the **exact same** `0x04DB` / `0x009A` packet as `RecallActionBtn`!
   - `Spell4` rows `8568`, `38408`, `70864`, `70865` all set **`propertyFlags` bit 31 (`0x80000000`)** and have `10`-token entries in `Spell4ServiceTokenCost.tbl`. When the server receives a cast of one of these spells while its cooldown (`168`, `169`, or spell cooldown) is still active:
     - Verify the account has `>= 10` Service Tokens (account currency `9`); otherwise reject with `Spell4CastResult` `331` (`ServiceTokens_InsufficentFunds`).
     - Deduct `10` Service Tokens **on cast completion** (`10,000` ms) and reset/refresh the spell cooldown.

### 7.3 `SpellEffectType` `65` (`Teleport`) [code]+[table]

Across all `389` rows with `effectType == 65` (`0x41`) in `Spell4Effects.tbl`, `FUN_1403b1f40` has **no special client-side effect handler** — `effectType == 65` is executed **100% server-side** when the spell's cast finishes (`10,000` ms for `8568` / `70864` / `70865`, interrupted by movement, jumping, or damage per `Spell4Conditions` / `Prerequisite` `37806`):

- **`dataBits00 != 0` (`376` rows, including `70864` Thayd `-> 15408` and `70865` Illium `-> 43072`):** `dataBits00` is a `WorldLocation2.tbl` row ID; teleport the effect target (`targetFlags = 1` caster, `2` target) to `WorldLocation2[dataBits00]`.
- **`dataBits00 == 0` (`Spell4` `8568` Recall to Bind, effect `15652`):** teleport the caster to their character's bound `BindPoint` destination (`world + 0x1694`). Reject cast start if the character has no valid bind point (`bind_point_id == 0`).

### 7.4 Same-World vs Cross-World Teleport S2C Sequences [code]+[inferred]

`Xr` across all callers of `FUN_1407138f0` (`SetPosition`) and `FUN_1405b3cf0` proves there is **no dedicated S2C "Teleport" packet** for intra-world teleports. Every teleport (Recall, Rapid Transport, Same-World Shuttle, or quest `effectType = 65`) uses one of two standard sequences depending on whether `dest.worldId == current_world_id`:

1. **Same-World Teleport (`dest.worldId == current_world_id`):**
   - Finish cast (`0x07FE SpellFinish`) and start spell cooldown (`0x0804 SpellCooldown`, e.g. `1,200,000` ms for `8568` / cooldown group `168`).
   - Send S2C [0x0639 ControlRevoked](0x0639-ControlRevoked.md) `{}` (so `FUN_14057a830` accepts server position commands on the player).
   - *(Optional fade presentation: S2C `0x022D` fade-out -> wait for C2S `0x0721` -> S2C `0x022C` fade-in; whether retail wraps Recall/Rapid Transport in `0x022D`/`0x022C` is **[unproven — needs capture]**.)*
   - Update server AOI (despawn out-of-range units via `0x0355`, spawn destination AOI units via `0x0262`).
   - Send S2C [0x0638 UnitCommands](0x0638-UnitCommands.md) on `player_unit_id` (`reset_commands = 1, server_controlled = 1`): `[SetTime(server_ms), SetPosition(dest_pos, blend = 0), SetRotation(dest_rot, blend = 0)]`.
   - Send S2C [0x0636 SetControlledUnit](0x0636-SetControlledUnit.md) `{token = next_token, reset_commands = 1, unit_id = player_unit_id}`.
2. **Cross-World Teleport (`dest.worldId != current_world_id`):**
   - Finish cast (`0x07FE`) and persist cooldown/currency changes on the character.
   - Transition via S2C [0x00AD WorldEntryPrepare](0x00AD-WorldEntryPrepare.md) and the standard world-entry sequence ([_WORLD-ENTRY.md](_WORLD-ENTRY.md)), spawning the player at `dest_pos` in `dest.worldId` and re-sending `0x0262` -> `0x019B` -> `0x025E` (with `bind_point_id` in `param_2[0x35]`) -> `0x0188`.

---

## 8. Summary of Unproven / Capture-Pending Details

Everything above regarding wire bit-widths, table lookups, pricing formulas, faction checks, `world + 0x1bf0` ordering, `Event_CancelTaxiVendor` quirks, `EntityCommand` `5/6/16/17` layouts, and `GCBar` `18` -> `world + 0xa90` -> `0x04DB`/`0x009A` routing is **[code]+[table] proven**. The following server-authored details remain **[unproven]** from the client binary alone:

1. **Exact `TaxiRoute.tbl` -> `Spline2.tbl` mapping & direction:** server-side table; must be matched geometrically from `TaxiNode -> WorldLocation2` against `Spline2Node` endpoints in the same `worldId`.
2. **Exact `BindPoint.tbl` -> `(worldId, pos, yaw)` coordinates:** server-side table; derivable from world spawns of the 55 Transmat Terminal `Creature2` rows (`bindPointId != 0`).
3. **Retail `speed` (`-1.0` authored `frameTime` vs explicit speed) and `endpoint_flags` (`0x5` vs `0`) in `EntityCommand` `5`/`6`:** client supports both; exact retail values and exact lead time of `0x083A` before touchdown require a packet capture.
4. **Whether retail wraps same-world Recall / Rapid Transport in `0x022D` / `0x022C` screen fade:** optional presentation; `0x0639 -> 0x0638 -> 0x0636` moves the unit regardless.
