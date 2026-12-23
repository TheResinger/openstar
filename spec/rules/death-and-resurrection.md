---
title: Death, Resurrection, Instance Return, Durability & Repair
status: derived
date: 2026-11-20
client_functions:
  - FUN_1400c05a0
  - FUN_1403968b0
  - FUN_140397ce0
  - FUN_1403a25c0
  - FUN_1403a71f0
  - FUN_1403b5360
  - FUN_1403b5400
  - FUN_1403b54a0
  - FUN_1403b9690
  - FUN_1403c1080
  - FUN_1403c28f0
  - FUN_1403c2a20
  - FUN_1403c9740
  - FUN_1403c9800
  - FUN_1403c98c0
  - FUN_1403db870
  - FUN_14040bee0
  - FUN_14040d160
  - FUN_14041b050
  - FUN_14041b0f0
  - FUN_14041bcc0
  - FUN_140425850
  - FUN_140425910
  - FUN_14045e740
  - FUN_14045ec90
  - FUN_14050ce90
  - FUN_14050cf00
  - FUN_14050e830
  - FUN_140520f80
  - FUN_140521040
  - FUN_14053bcc0
  - FUN_140569f10
  - FUN_140609d70
  - FUN_140640f60
  - FUN_140659070
  - FUN_14065f740
  - FUN_14066fb50
  - FUN_140670050
  - FUN_1406f72b0
  - FUN_1406f8d90
  - FUN_1406f8e80
tables:
  - Class.tbl
  - Creature2.tbl
  - GameFormula.tbl
  - Item2.tbl
  - Item2Category.tbl
  - Item2Family.tbl
  - Item2Type.tbl
  - ItemQuality.tbl
  - ItemSlot.tbl
  - RewardProperty.tbl
  - RewardPropertyPremiumModifier.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - World.tbl
  - WorldLocation2.tbl
---

# Death, Resurrection, Instance Return, Durability & Repair

This document specifies how the unmodified WildStar client (`WildStar64.exe` Build 16042) transitions units into and out of death, renders and gates the resurrection UI (`death.lua`), handles player-to-player resurrection, resolves instance boss locks and return destinations, and computes item durability, broken-gear alerts, and vendor/guild repair costs.

Provenance marks follow [README.md](README.md): **`[code]`** (`WildStar64.exe`), **`[table]`** (`ClientData.archive` `DB\*.tbl`), **`[lua]`** (`death.lua`, `Vendor.lua`, `Character.lua`, `HUDAlerts.lua`, `ToolTips.lua`, `MatchTracker.lua`), **`[candidate]`**, and **`[unproven]`** (server-only rules not computed on the client). Verified instance-flow contracts (§4) are authoritative where cited.

---

## 1. Wire Message Inventory & `CWorld` Death State `[code][lua]`

### 1.1 Protocol Messages Driving Death, Revive & Repair `[code]`

| Opcode | Dir | Spec | Client Role in Death / Resurrection / Repair |
|---|---|---|---|
| `0x088C` | S2C | [0x088C-UnitDeathState.md](../protocol/0x088C-UnitDeathState.md) | Sets `unit + 0x250 = dead` (`FUN_1403db870` -> `FUN_14045e740` -> `FUN_14045ec90`); on `dead == 0`, sets `unit + 0x40 = revive_health` and restores alive state `[code]`. |
| `0x0937` | S2C | [0x0937-UnitHealth.md](../protocol/0x0937-UnitHealth.md) | Non-local unit health update (`FUN_1403db710`); when `current_health == 0 && dead_at_zero == 1`, transitions non-local units to dead (`FUN_14045e740(unit, 1)`) `[code]`. |
| `0x092F` | S2C | [0x092F-PlayerHealth.md](../protocol/0x092F-PlayerHealth.md) | Local player health/damage update (`flags & 0x40` fall damage, `flags & 0x200` suffocation). **Does not set `player + 0x250`** — local player death always requires `0x088C(dead = 1)` + `0x01B3(is_dead = 1)` `[code]`. |
| `0x01B3` | S2C | [0x01B3-PlayerControlState.md](../protocol/0x01B3-PlayerControlState.md) | Master local-player death/revive state (`FUN_1403c1080` -> `FUN_140425850` -> `ShowResurrectDialog(tDeathState)`): binds `dead_camera_unit_id`, sets `is_dead`, `rez_options_mask`, `has_caster_rez_request`, `rez_cost`, `death_penalty_ms`, `wake_here_cooldown_ms`, and `force_rez_timer_ms` `[code][lua]`. |
| `0x01AB` | S2C | [0x01AB-ResurrectOptions.md](../protocol/0x01AB-ResurrectOptions.md) | Live refresh of `world + 0x1b6c` (`option_flags`) and `world + 0x1b88` (`bHasCasterRezRequest`); when `player + 0x250 != 0`, `FUN_140425910` fires `UpdateResurrectDialog(tDeathState)` `[code][lua]`. |
| `0x015A` | C2S | [0x015A-ResurrectRequest.md](../protocol/0x015A-ResurrectRequest.md) | Player's chosen resurrection option `(unit_id, resurrection_type, option_value = 0)` sent by `Unit:Resurrect` (`FUN_140659070` for `0x01, 0x02, 0x04, 0x20`) or `ActionConfirmButton` (`FUN_140520f80` for `0x40`) `[code][lua]`. |
| `0x00E4` | C2S | [0x00E4-TargetPlayerResurrectCast.md](../protocol/0x00E4-TargetPlayerResurrectCast.md) | Empty C2S packet sent by `FUN_140397ce0` when interacting (`Activation 0x4d`) with a dead friendly player (`target + 0x250 != 0`) to cast `Class.spell4IdResAbility` `[code][table]`. |
| `0x015B` | S2C | [0x015B-CasterResurrectedPlayer.md](../protocol/0x015B-CasterResurrectedPlayer.md) | Sets `world + 0x1b88 = 1` and fires `CasterResurrectedPlayer(strCasterName)` (`0x1403ef871`) when another unit finishes a resurrection spell on the dead local player `[code][lua]`. |
| `0x0555` | S2C | [0x0555-InstanceSetBusy.md](../protocol/0x0555-InstanceSetBusy.md) | Sets `world + 0x1b84 = is_busy`, fires `InstanceSetBusy`, marks `world + 0x6f98 = 1`, and suppresses the `0x4d` corpse-resurrect callout during boss encounters `[code]`. |
| `0x05E5` | S2C | [0x05E5-PvpDeathmatchPoolUpdate.md](../protocol/0x05E5-PvpDeathmatchPoolUpdate.md) | Updates Arena `DeathmatchPool` team life counts read by `death.lua` (`tLivesRemaining[eMyTeam] == 0` -> `"No lives remaining!"`) `[code][lua]`. |
| `0x00FC` | C2S | [0x00FC-BelowWorldReport.md](../protocol/0x00FC-BelowWorldReport.md) | Sent once per fall (`world + 0x1b80` latch) by `FUN_140640f60` when the controlled unit drops below terrain floor (`-5000.0f` fallback) `[code]`. |
| `0x01A7` | S2C | [0x01A7-ItemDurability.md](../protocol/0x01A7-ItemDurability.md) | Updates `item + 0x84` (`f32` normalized durability in `[0.0, 1.0]`) and fires `ItemDurabilityUpdate(item, nPrevDurability)` (`FUN_1403b9690`) `[code][lua]`. |
| `0x014C` | C2S | [0x014C-VendorRepair.md](../protocol/0x014C-VendorRepair.md) | Requests single-item (`FUN_1403c28f0`) or repair-all (`FUN_1403c2a20`) settlement via player Credits (`guild_id == 0`) or Guild Bank (`guild_id != 0`) `[code][lua]`. |
| `0x014D` | S2C | [0x014D-RepairItemCompleted.md](../protocol/0x014D-RepairItemCompleted.md) | Empty S2C acknowledgement (`0x1403ee0aa`) firing `RepairItemVendor` to refresh `Vendor.lua` `[code][lua]`. |
| `0x00AD` | S2C | [0x00AD-WorldEntryPrepare.md](../protocol/0x00AD-WorldEntryPrepare.md) | Cross-world transfer used when `ExitInstance (0x20)` or cross-world `SpellCasterLocation (0x04)` revives the player into another world `[code]`. |

*(Note: `0x0100` is not a resurrection-state message: binary handler `FUN_1403c0fd0` proves [0x0100-CountdownTimer.md](../protocol/0x0100-CountdownTimer.md) is the `/countdown` UI timer reading `GameFormula[183].dataint0 = 10000` ms and has no connection to death or resurrection `[code][table]`.)*

### 1.2 `CWorld` Death State Fields & `GameLib.GetPlayerDeathState` (`FUN_14050e830`) `[code][table][lua]`

Both `FUN_140425850` (`ShowResurrectDialog`) and `FUN_140425910` (`UpdateResurrectDialog`), as well as Lua `GameLib.GetPlayerDeathState()` (`FUN_1406f72b0`), call `FUN_14050e830` to serialize `CWorld` (`DAT_140c65898`) offsets `+0x1b48..+0x1b88` into Lua `tDeathState`:

| `CWorld` Offset | Type | Writer(s) | `tDeathState` Lua Key | Semantics |
|---|---|---|---|---|
| `world + 0x1b48` / `+0x1b50` | `u32` / `u64` | `0x01B3` (`FUN_1403c9740`) | `fDeathPenalty` (`f32` s) | Pre-release lockout deadline (`ms * 10000 + utc_filetime`); `FUN_1403c9740` returns remaining ms (`* 0.001f`). Hides all buttons while `> 0` `[code][lua]`. |
| `world + 0x1b58` / `+0x1b60` | `u32` / `u64` | `0x01B3` (`FUN_1403c9800`) | `fWakeHereCooldown` (`f32` s) | Credit `WakeHere` cooldown deadline; while `> 0`, disables Credit `WakeHere` and exposes `WakeHereServiceToken` if `0x40` is set `[code][lua]`. |
| `world + 0x1b68` | `u32` (`bool`) | `0x01B3` (`FUN_1403c1080`) | `bIsDead` (`bool`) | `1` while dead, `0` when alive; `death.lua` closes `wndResurrect` whenever `not bIsDead` `[code][lua]`. |
| `world + 0x1b6c` | `u8` | `CWorld` init (`0`), `0x01B3`, `0x01AB` | `bWakeHere` (`& 0x01`), `bHolocrypt` (`& 0x02`), `bAcceptCasterRez` (`& 0x04`), `bExitInstance` (`& 0x20`), `bWakeHereServiceToken` (`& 0x40`) | Bitmask of allowed `GameLib.RezType` choices (`0x08`, `0x10`, `0x80` unread). Bit `0x04` also gates the living player's `0x4d` corpse-resurrect callout (`§4.2`) `[code][lua]`. |
| `world + 0x1b70` | `u32` | `0x01B3` (`FUN_1403c1080`) | `monRezCost` (`Game.Money`) | Copper cost of `WakeHere` (`Money` currency `1 = Credits`) `[code][lua]`. |
| *(constant)* | `s32` | `GameFormula[1315].dataint0` | `monRezServiceTokenCost` (`Game.Money`) | **Client-computed** (`FUN_14050e830`): `Money` type `15` (`AccountCurrency`), `accountCurrencyTypeId = 9` (`ServiceToken`), amount = **`10`** (`0x523`) `[code][table]`. |
| `world + 0x1b78` | `u64` | `0x01B3` (`FUN_1403c98c0`) | `fForceRezTimer` (`f32` s) | Auto-release deadline (`Death_AutoRelease`). **Silent client expiry** at `0` (`§3.2`) `[code][lua]`. |
| `world + 0x1b80` | `u8` (`bool`) | `FUN_140640f60` | *(internal)* | One-shot latch preventing duplicate `0x00FC BelowWorldReport` sends until back above floor `[code]`. |
| `world + 0x1b84` | `u32` (`bool`) | `CWorld` init (`0`), `0x0555` | *(internal)* | Instance boss busy flag; suppresses `0x4d` corpse-resurrect callouts (`FUN_140609d70`) and marks `world + 0x6f98 = 1` `[code]`. |
| `world + 0x1b88` | `u32` (`bool`) | `0x01B3`, `0x01AB`, `0x015B` | `bHasCasterRezRequest` (`bool`) | `1` when a caster resurrection offer is pending; combined with `bAcceptCasterRez` (`0x04`) to show `CasterFrame` `[code][lua]`. |

```mermaid
sequenceDiagram
    participant C as WildStar Client (death.lua)
    participant S as World Server

    Note over C,S: Lethal hit on local player
    S->>C: 0x092F PlayerHealth (current_health = 0)
    S->>C: 0x01A7 ItemDurability (per damaged equipped item)
    S->>C: 0x088C UnitDeathState (unit_id = player, dead = 1, revive_health = 0)
    S->>C: 0x01B3 PlayerControlState (is_dead = 1, dead_camera_unit_id, rez_options_mask, timers, rez_cost)
    Note over C: FUN_14045ec90 cancels casts/CSI/vendor;<br/>ShowResurrectDialog opens death.lua

    opt Ally casts resurrect spell (e.g. 0x00E4 -> Class.spell4IdResAbility)
        S->>C: 0x015B CasterResurrectedPlayer (caster_unit_id)
        S->>C: 0x01AB ResurrectOptions (option_flags |= 0x04, has_caster_rez = 1)
        Note over C: CasterFrame ("Accept Resurrection") enabled
    end

    C->>S: 0x015A ResurrectRequest (unit_id, resurrection_type, 0)
    Note over S: Deduct Credits/ServiceTokens if 0x01/0x40;<br/>reposition or 0x00AD transfer if 0x02/0x04/0x20
    S->>C: 0x092F PlayerHealth + 0x0938 Shield (restored vitals)
    S->>C: 0x088C UnitDeathState (unit_id = player, dead = 0, revive_health)
    S->>C: 0x01B3 PlayerControlState (is_dead = 0, rez_options_mask = 0x04, timers = 0)
    Note over C: Restores world+0x6490 = player;<br/>death.lua closes wndResurrect
```

---

## 2. Unit Death Transition, Death Prevention, `/stuck`, & Ghost Camera `[code][table]`

### 2.1 Local Player vs. Non-Local Unit Death (`FUN_14045e740` -> `FUN_14045ec90`) `[code]`

1. **Non-mortal `unit_kind` Guard (`0x14045e758`):** `FUN_14045e740(unit, is_dead)` immediately returns without setting `unit + 0x250` if `unit_kind <= 0x24` and `(0x1042ce5d12ULL >> unit_kind) & 1 != 0` (`Pickup`, `Simple`, `Ghost 23`, harvest/prop kinds — see [creature-presentation.md](creature-presentation.md)) `[code]`.
2. **Why Local Player Death Requires `0x088C` + `0x01B3`:** Non-local units update health through [0x0937-UnitHealth.md](../protocol/0x0937-UnitHealth.md) (`FUN_1403db710`), which calls `FUN_14045e740(unit, 1)` automatically when `current_health == 0 && dead_at_zero == 1`. The local player's health arrives via [0x092F-PlayerHealth.md](../protocol/0x092F-PlayerHealth.md), which **never** calls `FUN_14045e740`. To kill the local player, the server **must** send `0x088C UnitDeathState(dead = 1)` (setting `player + 0x250 = 1`) **and** `0x01B3 PlayerControlState(is_dead = 1)` (setting `world + 0x1b68 = 1` and opening `death.lua`) `[code]`.
3. **Client Side Effects on Local Player Death (`FUN_14045ec90`):**
   - Aborts any active spell cast (`FUN_140540070`) and cancels any active Client Side Interaction (`FUN_1403bf1a0`) `[code]`.
   - Emits local combat-log event kind `0x16` (`Death`), plays UI sound `0x121` (`289`), and marks action/ability state dirty (`world + 0x6f98 = 1`) `[code]`.
   - Closes open vendor, bank, mail, crafting, or quest-giver windows via `FUN_1403a71f0(world, 0, 0x65, 1)` `[code]`.
   - Runs `FUN_140640f60` to check whether the corpse is below terrain floor `[code]`.
   - Two seconds later the world turns to `Sky\Death.sky`: one colour, deep blue ([phasing.md](phasing.md) §6.3) `[code][table]`. The low health effects end with the player's life ([full-screen-effects.md](full-screen-effects.md) §5), and the action bar's abilities are red ([action-bar-button.md](action-bar-button.md) §3.3).

### 2.2 Ghost / Corpse Camera & `20.0 m` Tether (`0x01B3.dead_camera_unit_id`, `GF[570]`) `[code][table]`

- **Camera / Controlled-Unit Handoff (`FUN_1403c1080` -> `FUN_1403968b0`):**
  - When `0x01B3` arrives with `is_dead = 1`, `FUN_1403c1080` resolves `dead_camera_unit_id` (`FUN_1403d90d0`). If valid (either the player's own unit ID for a stationary corpse camera, or a spawned `unit_kind = 23` `Ghost` unit), `FUN_1403968b0` sets `world + 0x6490 = camera_unit`, copying tether (`+0x50c`) and target (`+0x108`) from `world + 0x78` `[code]`.
  - When `world + 0x6490` is a **`Ghost` (`unit_kind == 23`, `0x17`)**, client movement physics (`FUN_1403a25c0` at `0x1403a55cf`) tethers the ghost within **`GameFormula[570].datafloat0 = 20.0` meters** (`0x23a`) of the player's corpse (`world + 0x78`) `[code][table]`.
  - When `0x01B3(is_dead = 0)` or `0x088C(dead = 0)` arrives, `world + 0x6490` is restored to `world + 0x78` and the player's target is cleared (`FUN_14055b0e0(world, 0)`) `[code]`.

### 2.3 Death Prevention (`SpellEffectType 121` `DelayDeath` & `0x0940 UnitHealthFloor`) `[code][table]`

Before lethal damage triggers death, the server evaluates active `effectType = 121` (`DelayDeath`) auras (logged to the client via `0x0247` combat-log kind `10` and clamped visually when needed via [0x0940-UnitHealthFloor.md](../protocol/0x0940-UnitHealthFloor.md)):

- **World `3460` Novice Tutorial Death Floor (`Spell4 85503`):** *Tutorial Damage Reduction* (`Spell4Effects` `dataBits02 = 1000`, `effectType = 121`) prevents new level-1 tutorial players from dying during the Cryo-Pod / Dominion tutorial sequence `[table]`.
- **Class Cheat-Death / Delay-Death Spells (`Spell4Effects.effectType == 121`):** Warrior *To the Pain* (`59176`), Engineer *The Trick* (`43203`) & *Self-Destruct* (`60615`), Stalker *Last Stand* (`41079`, `76529`), Esper *Cheat Death* (`57227`) & *From the Grave* (`57806`), Spellslinger *Homeward Bound* (`40868`, `61172`) & *Final Salvo* (`56710`), and Medic *Mending Probes* T9 (`60177`) `[table]`.

### 2.4 `/stuck` Suicide (`GF[994]`, `FUN_14053bcc0`) & Below-World Recovery (`0x00FC`) `[code][table]`

- **`/stuck` Suicide Spells (`GameFormula[994]` = `0x3e2`, `FUN_14053bcc0`):**
  - `GameFormula[994].dataint0` = **`52577`** (*Support Stuck - Free Suicide*): `10,000 ms` cast, **`1,200,000 ms` (`20 min`) cooldown**, `SpellEffectType 130` (`Kill`) with `dataBits00 = 1065353216` (`1.0f` = **exempt from death durability loss**) `[code][table]`.
  - `GameFormula[994].dataint01` = **`53455`** (*Support Stuck - Durability Loss Suicide*): `10,000 ms` cast, `0 ms` cooldown, `SpellEffectType 130` (`Kill`) with `dataBits00 = 0` (**applies normal death durability loss** when `52577` is on cooldown or in housing fallback contexts) `[code][table]`.
- **Falling Below Terrain (`FUN_140640f60` -> C2S `0x00FC BelowWorldReport`):** When the controlled unit's `y` coordinate drops below the map's floor height (`-5000.0f` default), `FUN_140640f60` sets `world + 0x1b80 = 1` and sends `0x00FC`. Retail servers either snap/kill-and-holocrypt or teleport directly to the nearest holocrypt with system message `localizedTextId = 626125` (`"You've fallen off the world and are being sent to a holocrypt."`) `[code][table]`.

---

## 3. What the Client Offers on Death (`death.lua` & `GameLib.RezType`) `[code][table][lua]`

### 3.1 The 5 `GameLib.RezType` Choices (`0x01B3`, `0x01AB`, `0x015A`) `[code][lua]`

`GameLib.RezType` (`0x1407096fd–0x14070993f`) defines five bit values used identically in `0x01B3.rez_options_mask`, `0x01AB.option_flags`, and `0x015A.resurrection_type`:

| Bit (`Hex`) | `GameLib.RezType` | `tDeathState` Field | `death.lua` Widget | C2S Sender & Cost |
|---:|---|---|---|---|
| `1` (`0x01`) | `WakeHere` | `bWakeHere` | `HereFrame` ("Wake Here") | `Unit:Resurrect(0x01, 0)` (`FUN_140659070`); requires `fWakeHereCooldown == 0` and `monRezCost <= GetPlayerCurrency(Credits)` `[code][lua]`. |
| `2` (`0x02`) | `Holocrypt` | `bHolocrypt` | `EldanFrame` ("Revive at Holocrypt") | `Unit:Resurrect(0x02, 0)` (`FUN_140659070`); free (`0` Credits) `[code][lua]`. |
| `4` (`0x04`) | `SpellCasterLocation` | `bAcceptCasterRez` | `CasterFrame` ("Accept Resurrection") | `Unit:Resurrect(0x04, 0)` (`FUN_140659070`); shown only when **`bAcceptCasterRez and bHasCasterRezRequest`** (`world + 0x1b88 != 0`) `[code][lua]`. |
| `32` (`0x20`) | `ExitInstance` | `bExitInstance` | `ExitInstanceBtn` -> `ExitInstanceDialog` | Opens modal confirm dialog; confirming calls `Unit:Resurrect(0x20, 0)` (`FUN_140659070`) `[code][lua]`. |
| `64` (`0x40`) | `WakeHereServiceToken` | `bWakeHereServiceToken` | `HereTokenFrame` (`ActionConfirmButton` `WakeHereService`) | **Rejected by `FUN_140659070`!** Executed exclusively by C++ `ActionConfirmButton` handler `FUN_140520f80`, which checks `ServiceTokens >= GF[1315].dataint0` (**`10`**), sends `0x015A(unit_id, 0x40, 0)`, and fires `WakeHereServiceTokenCompleted` `[code][table][lua]`. |

### 3.2 Timers, Costs, & UI Precedence (`death.lua` `50 ms` Loop) `[code][table][lua]`

`death.lua` runs a `50 ms` repeating timer (`ApolloTimer.Create(0.05, true, "OnResurrectTimer", self)`) that decrements `fDeathPenalty`, `fWakeHereCooldown`, and `fForceRezTimer` locally between S2C updates:

1. **Mandatory Pre-Release Lockout (`fDeathPenalty > 0`, `death.lua:222`):**
   - Hides **all** resurrection frames (`CasterFrame`, `HereFrame`, `HereTokenFrame`, `EldanFrame`, `ExitInstanceBtn`) and displays `CRB_Time_Remaining_2` (`"%.1f seconds"`) `[lua]`.
   - Duration is server-chosen in `0x01B3.death_penalty_ms` (`[unproven]` exact retail ms; typically `2,000–3,000 ms` in PvE).
2. **Wake Here Credits (`monRezCost`), Cooldown (`fWakeHereCooldown`), & Service-Token Bypass (`GF[1315]`):**
   - **Credit Cost (`monRezCost`):** Carried in Copper in `0x01B3.rez_cost` (`world + 0x1b70`). If `monRezCost > playerCredits`, `HereFrame` remains visible (`bWakeHere == true`) with red cost text and button disabled `[lua]`. Exact server Copper-by-level curve is **`[unproven]`** (note: `0` at very low tutorial levels, scaling with character level in open world).
   - **Cooldown (`fWakeHereCooldown`):** Carried in `0x01B3.wake_here_cooldown_ms`. While `fWakeHereCooldown > 0`, `death.lua` disables Credit `HereFrame` (displaying `MM:SS.d`) and — if `bWakeHereServiceToken` (`0x40`) is set — shows **`HereTokenFrame`** (`FUN_140521040` tooltip strings `0xafc2b` *"Wake Here with Service Tokens"* / `0xafa93` costing **`GameFormula[1315].dataint0 = 10` Service Tokens**; if the player has `< 10` Service Tokens and `StorefrontLib.IsLinkValid(StorefrontLib.CodeEnumStoreLink.ServiceTokens)` is true, exposes `MTX_PurchaseServiceToken`) `[code][table][lua]`.
   - **Signature / VIP Cooldown Halving (`RewardProperty 27`):** `RewardProperty.tbl` row `27` (`WakeHereCooldown`, `RewardPropertyPremiumModifier.tbl` rows `112..114, 120`, localized `0xb0384` *"Reduces the cooldown for Wake Here by 50%."*) specifies multiplier **`0.50`** for Hybrid F2P Signature (`tier >= 1`) vs. **`1.00`** for base accounts `[table]`. Because the client receives `wake_here_cooldown_ms` directly from the server, the **server** applies the `0.50x` multiplier before sending `0x01B3` `[code][table]`. Exact base cooldown escalation tiers on consecutive deaths are server-only (`[unproven]`).
3. **Auto-Release Countdown (`fForceRezTimer`, `world + 0x1b78`):**
   - When `0x01B3.force_rez_timer_ms > 0` (typically `360,000 ms` = `6 min` in open world/instances `[candidate]`), `death.lua` displays `Death_AutoRelease` (`MM:SS.d`) at the bottom of the dialog `[lua]`.
   - **Silent Client Expiry (`FUN_1403c98c0`):** When `now_filetime >= *(u64 *)(world + 0x1b78)`, `FUN_1403c98c0` sets `*(u64 *)(world + 0x1b78) = 0`, returns `0`, and **sends no packet to the server** `[code]`. The **server** must track auto-release expiration and force-revive the player (at the holocrypt or instance exit) on its own timer!

### 3.3 PvP Arena & Battleground Overrides (`death.lua:234–260`, `0x05E5`) `[code][lua]`

When `MatchingGameLib.IsInPVPGame()` is true, `death.lua` inspects the active match rules before rendering standard PvE buttons:

- **Arena `DeathmatchPool` (`MatchingGameLib.Rules.DeathmatchPool`, updated by [0x05E5-PvpDeathmatchPoolUpdate.md](../protocol/0x05E5-PvpDeathmatchPoolUpdate.md)):** Reads `MatchingGameLib.GetPvpMatchState().tLivesRemaining[eMyTeam]`. Once `tLivesRemaining[eMyTeam] == 0`, hides all buttons and displays `'No lives remaining!'` (`0x6d777`) `[code][lua]`.
- **Battleground `WaveRespawn` (`MatchingGameLib.Rules.WaveRespawn`):** Immediately hides `wndResurrect` (`death.lua:254`) — battleground wave resurrections are driven by the server's graveyard wave timer (`MatchTracker.lua`) rather than `death.lua` `[lua]`.
- **Open-World PvP Flag Notice on Holocrypt (`death.lua:404`):** When a PvP-flagged player (`GameLib.GetPvpFlagInfo().nCooldown` truthy) clicks **Revive at Holocrypt**, `death.lua` prints `'Your PvP flag has been turned off for 30 seconds.'` (`0x9ad8e`) to system chat `[lua]`.

### 3.4 Legacy / Unfired Events Registered in `death.lua` `[code][lua]`

`death.lua:67–71` registers handlers for `"ForceResurrect"`, `"ScriptResurrect"`, `"ShowIncapacitationBar"`, and `"HideIncapacitationBar"`. Exhaustive string scanning of `WildStar64.exe` proves:
- `"ShowIncapacitationBar"` and `"HideIncapacitationBar"` **do not exist** anywhere in `WildStar64.exe` `[code]`.
- `"ForceResurrect"` and `"ScriptResurrect"` appear **only** in localized combat-log/string token tables (`0x1409d2138`, `0x140affd58`, `0x1409d2148`, `0x140affd70`), never in `FUN_1400ea3e0` Apollo event dispatchers `[code]`.
- Real resurrection dialog dismissal always occurs via **`0x01B3(is_dead = 0)`** (`ShowResurrectDialog`) or **`MatchExited`** (`0x05C0`) `[code][lua]`.
- **Where the two dialog events fire (checked 2026-12-22)** `[code]`: in `FUN_1403c1080` the dead branch `jmp`s and the alive branch (`0x1403c12c3`) falls through to the same `0x1403c1309`, which calls `FUN_140425850`, so `ShowResurrectDialog` fires for **every** `0x01B3` (not only when dying; only a death with no player unit, an assert, skips it). `0x01AB` (`0x1403ee11c`) does nothing without a player unit, and calls `FUN_140425910` (`UpdateResurrectDialog`) only when `player + 0x250 != 0`, so it never passes `bIsDead == false` to close the window.

---

## 4. Player-to-Player & Spell Resurrection (`0x00E4`, `0x015B`, `SpellEffectType 16`) `[code][table][lua]`

### 4.1 Innate Class Resurrection Spells (`Class.spell4IdResAbility`, `FUN_140397ce0`) `[code][table]`

Every playable class in `Class.tbl` (`+0x54` `spell4IdResAbility`) has a level-1 innate out-of-combat resurrection ability (`8,000 ms` cast time, `0 ms` cooldown, `SpellEffectType = 16` `Resurrect` with `dataBits00 = 1048576000` = **`0.25f` (`25%` Max Health)**, `dataBits01 = 0` = `0%` Shield):

| `Class.ID` | Class | `spell4IdResAbility` | Name | Max Range | Cast Time | Restored Vitals (`Spell4Effects`) |
|---:|---|---:|---|---:|---:|---|
| `1` | Warrior | `42839` | *Resuscitate* | **`2.0 m`** | `8,000 ms` | `25%` Health (`0.25f`), `0%` Shield |
| `2` | Engineer | `42838` | *Resuscitate* | **`20.0 m`** | `8,000 ms` | `25%` Health (`0.25f`), `0%` Shield |
| `3` | Esper | `32935` | *Resurrect* | **`20.0 m`** | `8,000 ms` | `25%` Health (`0.25f`), `0%` Shield (`Prereq 21` target dead) |
| `4` | Medic | `30330` | *Resuscitate* | **`20.0 m`** | `8,000 ms` | `25%` Health (`0.25f`), `0%` Shield |
| `5` | Stalker | `42840` | *Resuscitate* | **`2.0 m`** | `8,000 ms` | `25%` Health (`0.25f`), `0%` Shield |
| `7` | Spellslinger | `39079` | *Awaken* | **`20.0 m`** | `8,000 ms` | `25%` Health (`0.25f`), `0%` Shield (`Prereq 21` target dead) |

### 4.2 Dead-Ally F-Key Callout Gate (`Activation 0x4d` & `world + 0x1b6c & 0x04`) `[code]`

> [!IMPORTANT]
> **Subtle C++ Gate on Living Players (`FUN_140609d70` & `0x1404793de`):**
> `CWorld`'s constructor initializes `*(u8 *)(world + 0x1b6c) = 0`. However, `CCalloutManager` (`FUN_140609d70`) and the world cursor interact check (`0x1404793de`) only show **`Activation 0x4d` ("Resurrect", icon `10`)** on a dead friendly `Player` (`unit_kind == 20`, `target + 0x250 != 0`, out of combat) when **BOTH**:
> 1. **`(*(u8 *)(world + 0x1b6c) & 0x04) != 0`** (`SpellCasterLocation` bit set on the **living** viewer's `CWorld`), **AND**
> 2. **`*(int *)(world + 0x1b84) == 0`** (`InstanceSetBusy == 0`).
>
> **Server Rule:** Send `0x01AB(option_flags = 0x04, has_caster_rez = 0)` on world entry and keep `rez_options_mask = 0x04` when sending `0x01B3(is_dead = 0)` on revive! Otherwise `world + 0x1b6c` remains `0` and living players will never see the F-key **Resurrect** callout over dead party/faction allies `[code]`.

When the living player presses **F** (or right-clicks) on a dead friendly player with `0x4d` active, `FUN_140397ce0`:
1. Checks range/preconditions via `Class.spell4IdResAbility`; if out of range (`0x69`, e.g., Warrior/Stalker `> 2.0 m`), initiates auto-approach toward the corpse `[code]`.
2. Dismounts if mounted, sets target to the dead player if needed, and sends empty C2S **[0x00E4-TargetPlayerResurrectCast.md](../protocol/0x00E4-TargetPlayerResurrectCast.md)** `[code]`.

### 4.3 Other `SpellEffectType 16` (`Resurrect`) Spells `[table]`

| `Spell4.ID` | Source | Name | Cast / CD / Range | Restored Vitals (`Spell4Effects` `type = 16`) |
|---:|---|---|---|---|
| `33273` | Esper Utility | *Enliven* | Instant, `300s` CD, `35m` | Flat `250` Health (`dataBits00 = 250`) + `50` Shield (`dataBits01 = 50`) `[table]`. |
| `36809 / 36885 / 36886` | Settler Depot | *Resurrection Station* (T1–T3) | Station aura / interact | Flat `500 / 1,250 / 2,000` Health & Shield `[table]`. |
| `46105` | Settler Buff | *Guardian Angel* | Buff trigger (`Prereq 5095`) | `100%` Health (`1.0f`) + `100%` Shield (`1.0f`) `[table]`. |
| `52797` | Guild Perk | *Emergency Raid Resuscitation* | Out-of-combat mass rez | Mass party/raid resurrection `[table]`. |

### 4.4 Caster Offer & Acceptance Handshake (`0x015B` -> `0x015A(0x04)`) `[code][lua]`

1. When the resurrecting caster finishes the `8,000 ms` cast (or instant combat-rez), the server records the revive destination (caster's world + position/yaw) and sends the dead target:
   - **[0x015B-CasterResurrectedPlayer.md](../protocol/0x015B-CasterResurrectedPlayer.md)** (`caster_unit_id`), which sets `world + 0x1b88 = 1` and passes `strCasterName` to `death.lua` `[code][lua]`.
   - **[0x01AB-ResurrectOptions.md](../protocol/0x01AB-ResurrectOptions.md)** (or `0x01B3`) with bit `0x04` (`bAcceptCasterRez`) set in `option_flags` and `has_caster_rez = 1`, enabling `CasterFrame` in `death.lua:271` `[code][lua]`.
2. When the dead player clicks **Accept Resurrection**, `death.lua` calls `Unit:Resurrect(4, 0)` -> C2S **`0x015A(unit_id, 0x04, 0)`** `[code][lua]`.
3. The server moves the revived player to the saved caster coordinates (`0x0638` / `0x0262` if same world, or `0x00AD` if cross-world), sets `25%` MaxHP (`0x092F`), and sends `0x088C(dead = 0, revive_health)` + `0x01B3(is_dead = 0, rez_options_mask = 0x04)` `[code]`.

---

## 5. Resurrection Sickness & Post-Death Penalties `[code][table][lua]`

### 5.1 Proof That Retail WildStar Does Not Apply Resurrection Sickness `[code][table][lua]`

A full scan of `Spell4Base.tbl`, `Spell4.tbl`, `Spell4Effects.tbl`, `WildStar64.exe`, and `death.lua` establishes:

1. **Single Unused Legacy Row (`Spell4 1842`):** Across all `60,000+` spells in Build 16042, only one row is named *"Rez Sickness"*: **`Spell4.ID = 1842`** (`Spell4Base 1842`, `durationTime = 300,000 ms` = `5 min`, `SpellEffectType = 11` `UnitPropertyModifier` multiplying `UnitProperty 7` `BaseHealth` and `UnitProperty 138` `DamageDealtMultiplierMelee` by `0.75f` = `-25%`) `[table]`.
2. **Zero Cast / Trigger References:** `Spell4 1842` is never referenced by `WildStar64.exe`, `GameFormula.tbl`, `death.lua`, or any resurrection spell. Its sole numeric match in `Spell4Effects.tbl` (`ID 117094` on `Spell4 49426` *"Learn Recipe: Cubacon-Wrapped Cubesteak"*) uses `effectType = 38` (`TradeskillUnlock` for `TradeskillSchematic2.ID = 1842`), an unrelated integer ID collision `[code][table]`.
3. **Actual Retail Death Penalties:** WildStar replaces WoW-style resurrection sickness with four explicit mechanics:
   - **Equipped item durability loss** on PvE death (`§7.4`) `[code][table]`.
   - **Credit cost (`monRezCost`) + escalating cooldown (`fWakeHereCooldown`)** on `WakeHere (0x01)`, bypassable for **`10` Service Tokens** (`0x40`) `[code][table][lua]`.
   - **Walk-back distance & mid-boss holocrypt lockout** (`0x0555` + `0x01B3`/`0x01AB`) on `Holocrypt (0x02)` `[code][lua]`.
   - **30-second PvP flag cooldown** when reviving at a holocrypt while PvP-flagged (`death.lua:404`) `[lua]`.
   *(Whether any legacy alpha script ever applied `Spell4 1842` is `[unproven]`; a retail-accurate server **must not** apply `Spell4 1842` on `Holocrypt` or `WakeHere`.)*

---

## 6. Death in Instances, Boss Lock (`0x0555`), Holocrypts & Return Destinations `[code][table][lua]`

### 6.1 Boss Encounter Lock (`0x0555 InstanceSetBusy` + `0x01B3` / `0x01AB` Mask) `[code][lua]`

> [!WARNING]
> **`death.lua` Does NOT Listen to `InstanceSetBusy` Directly!**
> `0x0555 InstanceSetBusy(is_busy)` (`0x1403f1065`) writes `*(u32 *)(world + 0x1b84) = is_busy`, sets `world + 0x6f98 = 1` (locking gear/LAS swaps), and blocks living players' `0x4d` out-of-combat corpse-resurrect callouts (`FUN_140609d70`), **but `death.lua` has zero references to `InstanceSetBusy`** `[code][lua]`.
>
> Instead, `death.lua:268–270` shows `EldanFrame` whenever **`bHolocrypt or bExitInstance`** is true, and enables the **"Revive at Holocrypt"** button inside `EldanFrame` **iff `bHolocrypt` (`0x02`) is true**!

Therefore, in Dungeons, Adventures, Expeditions, and Raids, the server **must** drive boss-encounter resurrection locking with both `0x0555` and `rez_options_mask`:

| Instance Encounter State | `0x0555` (`world+0x1b84`) | `0x01B3` / `0x01AB` `rez_options_mask` (Dead Players) | Resulting Client UI (`death.lua` + `CCalloutManager`) |
|---|---:|---|---|
| **Out of Boss Combat** (trash / post-kill / post-wipe) | `0` | **`0x26`** (`Holocrypt 0x02 \| SpellCasterLocation 0x04 \| ExitInstance 0x20`; or `0x22` until `0x015B` arrives) | Living allies see **F — Resurrect** (`0x4d`); dead players can click **Revive at Holocrypt** (`0x02`), **Exit Instance** (`0x20`), or **Accept Resurrection** (`0x04` once `0x015B` sets `bHasCasterRezRequest`) `[code][lua]`. |
| **Boss Encounter Active** (mid-pull while allies/bots fight) | `1` | **`0x20`** (`ExitInstance 0x20` only) — or **`0x24`** (`SpellCasterLocation 0x04 \| ExitInstance 0x20`) if a mid-combat rez (`0x015B`) was cast on this player | Living allies cannot use out-of-combat **F — Resurrect** (`world+0x1b84 == 1`); dead players see `EldanFrame` with **Revive at Holocrypt greyed out** (`bHolocrypt == false`) and **Exit Instance** enabled `[code][lua]`. |
| **Boss Killed or Full Party Wipe** | `1 -> 0` | Send `0x0555(0)` + `0x01AB(option_flags = 0x26, has_caster_rez)` to all still-dead players | Immediately un-greys **Revive at Holocrypt** (`0x02`) without resetting active timers `[code][lua]`. |

*(Note: open-world zones offer `WakeHere | Holocrypt | SpellCasterLocation | WakeHereServiceToken` = **`0x47`**; standard Dungeon/Raid instances omit `0x01` and `0x40` so players cannot buy in-place boss revives `[lua][candidate]`.)*

### 6.2 Holocrypt Units & In-Instance Repair Vendors (`Creature2.tbl`) `[table]`

- **Open-World & Settler Holocrypt Props:** `Creature2` rows `32097` (*Generic Respawn*), `32450` (*Holo-Crypt*), `47640`, `47882`, `47883` (`CreationTypeEnum = 10/11`, `displayGroupId = 28535`) `[table]`.
- **Dungeon / Expedition / Raid Repair Holocrypts:** `Creature2` rows **`33306`** (*Ruins of Kel Voreth Holocrypt*), **`36495`** (*[Dungeon] Generic Holocrypt - Repairs*), **`69024`** (*Fragment Zero Holocrypt*), and **`58374`** (*Datascape Holocrypt*) carry **`activationFlags = 1024` (`0x400`)**, which many other active props have too, and like every unit `vendor + 0x36d8 != 0`, doubling as **in-instance repair vendors** so wiped groups can repair broken gear without leaving the dungeon `[code][table]`.
- **Server-Side Checkpoint Unlocking:** `MapZonePOI.tbl` contains `0` holocrypt rows; holocrypt respawn coordinates (`WorldLocation2.tbl`) and progressive checkpoint unlocks (e.g., Stormtalon's Lair string `0xa73af` *"Enable the Invoker's Holocrypt"* after defeating Blade-Wind the Invoker) are **100% server-tracked** (`[table][unproven]` exact per-zone/per-boss `WorldLocation2` mapping).

### 6.3 Where You Return by Context & `GameLib.RezType` `[code][table][lua]`

| Context (`World.type`) | `WakeHere (0x01)` / `Token (0x40)` | `Holocrypt (0x02)` | `SpellCasterLocation (0x04)` | `ExitInstance (0x20)` |
|---|---|---|---|---|
| **Novice Tutorial (`World 3460`)** | Protected by `Spell4 85503` (`DelayDeath`); if killed, in place | Tutorial stage start `WorldLocation2` in `World 3460` | Caster's coordinates | *(Not offered)* |
| **Open World (`World 22` Eastern, `51` Western, starter zones)** | In place at corpse `(x, y, z, yaw)` (`100%` or retail WakeHere HP `[unproven]`) | Nearest eligible faction/discovered holocrypt `WorldLocation2` in same world | Caster's coordinates saved at `0x015B` | *(Not offered)* |
| **Player Housing (`World.type == 4`)** | *(Not offered / or in place)* | Plot arrival socket (`WorldSocket`) inside housing skyplot | Caster's coordinates | *(Not offered)* |
| **Expeditions / Adventures / Dungeons (`World 3180, 1319, 1232, 1149, 1437, 3173, 382, 1336`)** | *(Omitted in Dungeons/Raids; Expeditions optional `[unproven]`)* | **Stays inside the instance** at entrance `WorldLocation2` or latest unlocked boss/stage holocrypt (disabled while `IsInstanceBusy`) | Caster's coordinates inside instance (e.g. Healer bot or Esper `33273`) | **Revives outside via `0x00AD`:** returns to saved pre-entry open-world `(world_id, pos, yaw)` if entered via Content Finder (plus `0x05C0 MatchExited`, **keeping `primary_group` membership** so `0x0606 TransferIntoMatch` / `0x0411` re-entry works!), or outside the walk-in `InstancePortal` in `World 22`/`51` if walked in `[code][lua]`. |
| **PvP Arenas (`DeathmatchPool`)** | *(Not offered)* | *(Disabled; `0` lives -> `"No lives remaining!"` via `0x05E5`)* | *(If rules allow)* | `0x015A(0x20)` / Leave Match -> `0x00AD` to pre-entry world |
| **PvP Battlegrounds (`WaveRespawn`)** | `death.lua` hidden immediately; server wave timer revives dead players at team base holocrypt | *(Wave-driven)* | *(Not offered)* | Leave Match (`0x05BE`) |

### 6.4 Checked on the test server (2026-12-14) `[capture]`

With the headless client (`openstar-lua` `death.rs`, the `death` / `resurrect` commands) on the LAN test server:

- Killing the character (a GM command) arrives as `0x088C(dead = 1)` then `0x01B3(is_dead = 1, rez_options_mask = 0x03, rez_cost = 30, death_penalty_ms ~= 3,100, wake_here_cooldown_ms = 0, force_rez_timer_ms ~= 598,000)`, with `dead_camera_unit_id` = the player's own unit.
- `0x015A(unit_id = player, 0x02, 0)` is answered with `0x088C(dead = 0, revive_health = 1200 = MaxHP)`, `0x01B3(is_dead = 0, rez_options_mask = 0)` and a `ServerChangeWorld` to the holocrypt in the same world.
- `0x015A(0x01, 0)` (with 1,000 credits held) and `0x015A(0x40, 0)` (not on offer) got no answer: the player stayed dead. Whether that is this server's rule for `WakeHere` or a missing condition is **`[unproven]`**; the `0x02` request with the same encoding works.
- This server sends no `0x01AB` on world entry: `world + 0x1b6c` stays `0` while alive (so the `0x4d` callout gate of `§4.2` stays shut).
- As the client keeps them, the timers are not reset by `0x01B3(is_dead = 0)` (`FUN_1403c1080` writes them only when `is_dead != 0`): `fForceRezTimer` keeps counting down after the revive.

---

## 7. Equipment Durability, Broken Gear, & Repair Costs `[code][table][lua]`

### 7.1 Which Equipped Slots Have Durability (`FUN_1403b5400`, `Item2.tbl`, `GF[559]`) `[code][table]`

`FUN_1403b5400` (`Item:GetMaxDurability` `FUN_14041b0a0`) checks `Item2.item2FamilyId`:
- Returns **`effectiveItemLevel + GameFormula[559].dataint01` (`P + 20`)** **strictly** when `item2FamilyId == 1` (`Armor`) or `item2FamilyId == 2` (`Weapon`) `[code][table]`.
- Returns **`0`** for **every other `item2FamilyId`** (`Family 15` `Gear`, `Family 26` `Costume`, `Family 28` `Tool`, `Family 5` `Bag`, etc.) `[code][table]`.

A complete census of all `71,918` rows in `Item2.tbl` confirms that **only 7 equipment slots** ever lose durability:

| `ItemSlot.ID` | Equipped Slot | `item2FamilyId` | `maxDurability` (`FUN_1403b5400`) | `Item2Type.vendorMultiplier` ($M_{\text{vendor}}$) |
|---:|---|---:|---|---|
| `20` | **Primary Weapon** (Heavy Gun, Pistols, Psyblade, Claws, Greatsword, Resonators) | `2` (`Weapon`) | **`P + 20`** | **`1.400`** *(legacy `Types 93/94` = `0.500`)* |
| `1` | **Chest** (Light / Medium / Heavy) | `1` (`Armor`) | **`P + 20`** *(Costume `Fam 26` -> `0`)* | **`1.250`** *(legacy Battle `Type 22` = `1.400`)* |
| `2` | **Legs** (Light / Medium / Heavy) | `1` (`Armor`) | **`P + 20`** *(Costume `Fam 26` -> `0`)* | **`1.125`** *(legacy Battle `Type 23` = `1.200`)* |
| `3` | **Head** (Light / Medium / Heavy) | `1` (`Armor`) | **`P + 20`** *(Costume `Fam 26` -> `0`)* | **`1.000`** *(legacy Battle `Type 24` = `1.000`)* |
| `4` | **Shoulder** (Light / Medium / Heavy) | `1` (`Armor`) | **`P + 20`** *(Costume `Fam 26` -> `0`)* | **`0.875`** *(legacy Battle `Type 25` = `0.800`)* |
| `5` | **Feet** (Light / Medium / Heavy) | `1` (`Armor`) | **`P + 20`** *(Costume `Fam 26` -> `0`)* | **`0.875`** *(legacy Battle `Type 26` = `0.800`)* |
| `6` | **Hands** (Light / Medium / Heavy) | `1` (`Armor`) | **`P + 20`** *(Costume `Fam 26` -> `0`)* | **`0.750`** *(legacy Battle `Type 27` = `0.600`)* |
| `43, 46, 57, 58, 59, 60` | **Energy Shield, Gadget, Weapon Attachment, Support System, Key, Implant** | `15` (`Gear`) | **`0` (Indestructible)** | *(Never damaged)* |
| `7, 47` | **Gathering Tool (`7`), Inventory/Bank Bag (`47`)** | `28`, `5` | **`0` (Indestructible)** | *(Never damaged)* |

### 7.2 Normalized Wire Float (`0x01A7`), 84-ULP Broken Rule (`FUN_1403b5360`), & `IsDamaged` (`FUN_140569f10`) `[code]`

On the wire ([0x01A7-ItemDurability.md](../protocol/0x01A7-ItemDurability.md) and `ItemRecord` in `0x0111`/`0x0188`), durability is stored at `item + 0x84` as a **normalized `f32` in `[0.0, 1.0]`** (`curDur / maxDur`):

1. **Integer Current Durability (`FUN_1403b5360`, `Item:GetDurability` `FUN_14041b050`):**
   - If `maxDur == 0` **or** `durability_f32` is within **`84` (`0x54`) IEEE-754 ULPs of `0.0f`**, returns **`0` (Broken)** `[code]`.
   - For **any** `durability_f32 > 0.0f` above that 84-ULP epsilon:
     $$\text{curDur} = \max\!\left(1,\; \left\lfloor \text{maxDur} \times \text{durability\_f32} + 0.5 \right\rfloor\right)$$
     **Server Implication:** Sending a tiny non-zero float like `0.001f` still displays `1 / maxDur` (not broken)! To break an item, the server **must** send exact **`0.0f`** in `0x01A7` `[code]`.
2. **Damaged Check (`FUN_140569f10`):** Returns `0` (undamaged) if `durability_f32` is within **`85` (`0x55`) IEEE-754 ULPs of `1.0f`** or `maxDur == 0`; otherwise returns `curDur < maxDur` `[code]`.

### 7.3 Server Stat Authority on Broken Gear & Client UI Thresholds `[code][lua]`

- **Server Must Exclude Broken (`0.0f`) Gear from `0x093A UnitProperties`:** An exhaustive audit of every caller of `FUN_1403b5360` (`FUN_1403b54a0`, `FUN_1403b9690`, `FUN_140670050`, `FUN_14041b050`) proves `WildStar64.exe` **never** subtracts or zeroes `UnitProperty2` stats locally when `item + 0x84 == 0.0f` `[code]`. When an equipped Armor or Primary Weapon reaches `0.0f` durability (or is repaired back above `0.0f`), **the server** must recompute the player's Armor, AP/SP, BaseHealth, and ratings excluding `0.0f`-durability items and push [0x093A-UnitProperties.md](../protocol/0x093A-UnitProperties.md) `[code]`.
- **Client UI Durability Alerts (`[lua]`):**
  - **`Character.lua` (`655–1080`):** Slot bar colors: `> 50%` cyan (`ff129faf`), `<= 50%` yellow (`ffd7d017`), `<= 25%` orange (`ffffba00`), `<= 10%` red (`ffaf1212` + `DurabilityAlert` overlay) `[lua]`.
  - **`HUDAlerts.lua` (`340–420`):** Any equipped durable slot `< 20%` triggers yellow `'Equipped items are damaged'` (right-click snoozes for `600s`); any equipped durable slot **`== 0`** triggers red `'Equipped items are broken'` + `DurabilityRunner`, bypassing the `600s` snooze `[lua]`.
  - **`ToolTips.lua` (`1980–2000`):** Renders `curDur / maxDur` in red at `0`, yellow at `<= 25%`, default text above `25%` `[lua]`.

### 7.4 Durability Loss on Death (`GF[559]` `[candidate]` / `[unproven]`) `[code][table]`

Durability decay is **100% server-computed** and pushed per affected item via [0x01A7-ItemDurability.md](../protocol/0x01A7-ItemDurability.md):

- `GameFormula[559]` (`0x22f`) stores six non-zero constants:
  - Client-read: `dataint01 = 20` (`maxDur = P + 20`, `FUN_1403b5400`) and `datafloat03 = 0.25` (`repairCost` `25%` scalar, `FUN_1403b54a0`) `[code][table]`.
  - Unread by client (`[table][candidate]`): `dataint0 = 5000`, `datafloat0 = 0.015`, `datafloat01 = 0.01`, `datafloat02 = 0.0362` (candidate server constants for combat wear / per-hit loss vs. death loss).
- **Clean-Room Server Calibration (`[unproven]`):** Standard retail MMO/WildStar PvE death penalty applies **`10%` (`0.10f`) max-durability loss** to **equipped** durable items (`slots 1..6, 20`; inventory/bank items do not lose durability on death), skipped when `SpellEffectType 130` `dataBits00 == 1.0f` (`/stuck` `Spell4 52577`) and typically suppressed or reduced on PvP player-kill deaths (`[unproven]`).

### 7.5 Exact Repair Base Value & Cost Formula (`FUN_14040d160`, `FUN_14040bee0`, `FUN_1403b54a0`) `[code][table]`

1. **3-Factor Vendor Multiplier (`FUN_14040d160` lines `237–240`):**
   $$M_{\text{vendor}} = \text{Item2Type.vendorMultiplier} \times \text{Item2Family.vendorMultiplier} \times \text{Item2Category.vendorMultiplier}$$
   For all durable gear (`Family 1` Armor = `1.0`, `Family 2` Weapon = `1.0`, `Category` = `1.0`), $M_{\text{vendor}}$ equals `Item2Type.vendorMultiplier` (`1.400` Weapon, `1.250` Chest, `1.125` Legs, `1.000` Head, `0.875` Shoulder/Feet, `0.750` Hands; sum across all 7 equipped slots = **`7.275`**) `[code][table]`.
2. **Unconditional Credit `repairBaseValue` (`powerBlock + 0x88`, `FUN_14040d160` -> `FUN_14040bee0`, `GF[1078]`):**
   Even when `Item2` overrides vendor buy currency (`currencyTypeId0` = Renown, Prestige, Glory, Elder Gems, or `currencyAmount0`), `FUN_14040d160` (line `263`) **always** populates `powerBlock + 0x88` (`repairBaseValue`) from `FUN_14040bee0` using `GameFormula[1078]` (`datafloat02 = 7.5`, `datafloat03 = 2.0`):
   $$\text{repairBaseValueCopper} = \max\!\left(1,\; \left\lfloor 7.5 \cdot P^2 \times \max(1, \text{itemQualityId}) \times M_{\text{vendor}} \right\rfloor\right)$$
   *(Every Prestige, Renown, Glory, Crafted, and Raid drop item therefore repairs for standard Credits using the exact same quadratic curve `[code][table]`!)*
3. **Per-Item Repair Cost (`FUN_1403b54a0`, `Item:GetRepairCost` `FUN_14041b0f0`, Tooltip `monRepair` `FUN_14066fb50`, `GF[559]`):**
   With `GameFormula[559].datafloat03 = 0.25`:
   $$\text{repairCostCopper} = \begin{cases} 0 & \text{if } \text{maxDur} == 0 \text{ or } \text{curDur} \ge \text{maxDur} \\[6pt] \left\lfloor 0.25 \times \dfrac{\text{maxDur} - \text{curDur}}{\text{maxDur}} \times \text{repairBaseValueCopper} + 0.5 \right\rfloor & \text{otherwise} \end{cases}$$
   *(When selling a damaged item to a vendor, `FUN_14041bcc0` deducts `repairCostCopper` from its `15%` turn-in price, floored at `0` `[code]`.)*

#### Worked Repair Cost Examples (Standard 7-Slot Loadout, $\sum M_{\text{vendor}} = 7.275$) `[code][table]`

| Effective `ilvl` ($P$) | `maxDur` ($P + 20$) | Quality (`ID`) | Weapon (`1.4x`) `100%` Broken | Chest (`1.25x`) `100%` Broken | Hands (`0.75x`) `100%` Broken | Full 7-Slot `10%` Loss | Full 7-Slot `100%` Broken |
|---:|---:|---|---:|---:|---:|---:|---:|
| **`10`** (~L6) | `30` | Good (`3`) | `7`s `88`c (`788`c) | `7`s `03`c (`703`c) | `4`s `22`c (`422`c) | `4`s `09`c (`409`c) | `40`s `92`c (`4,092`c) |
| **`20`** (~L16) | `40` | Good (`3`) | `31`s `50`c (`3,150`c) | `28`s `13`c (`2,813`c) | `16`s `88`c (`1,688`c) | `16`s `37`c (`1,637`c) | `1`g `63`s `69`c (`16,369`c) |
| **`25`** (~L20 STL) | `45` | Rare (`4`) | `65`s `63`c (`6,563`c) | `58`s `59`c (`5,859`c) | `35`s `16`c (`3,516`c) | ~`34`s `10`c | `3`g `41`s `02`c (`34,102`c) |
| **`60`** (L50 Vet) | `80` | Superb (`5`) | `4`g `72`s `50`c (`47,250`c) | `4`g `21`s `88`c (`42,188`c) | `2`g `53`s `13`c (`25,313`c) | `2`g `45`s `53`c (`24,553`c) | `24`g `55`s `31`c (`245,531`c) |
| **`100`** (Raid) | `120` | Legendary (`6`) | `15`g `75`s `00`c (`157,500`c) | `14`g `06`s `25`c (`140,625`c) | `8`g `43`s `75`c (`84,375`c) | `8`g `18`s `44`c (`81,844`c) | `81`g `84`s `38`c (`818,438`c) |

### 7.6 Scanned Containers, Vendor Repair (`0x014C` / `0x014D`), & Guild Bank Repair `[code][table][lua]`

1. **The 4 Containers Included in Repair-All (`FUN_1406f8e80`, `FUN_1406f8d90`, `FUN_14065f740`, `FUN_1403c2a20`):**
   - Scans **`world + 0xa0`** (`location 0` **Equipped**), **`world + 0xb8`** (`location 1` **Inventory**), **`world + 0x118`** (`location 8`), and **`world + 0x130`** (`location 9`) `[code]` (locations from `FUN_1403ac780`, see [_BANK.md](../protocol/_BANK.md) §3.1; corrected 2026-12-15 from `9` and `5`).
   - **Excludes** `world + 0xd0` (`location 2` **Character Bank**) and `world + 0xe8` (`location 10` **Shared Realm Bank**) — banked gear is never repaired by **Repair All** `[code]`.
2. **Active Repair Vendor Gate & Strict `<` Cash Quirk (`FUN_14050ce90`, `FUN_1403c28f0`, `FUN_1403c2a20`):**
   - Requires an open vendor interaction (`*(int *)(world + 0x6644) == 0x31`) whose unit has `*(int *)(vendor_unit + 0x36d8) != 0` (`GameLib.IsRepairVendor` `FUN_14050ce90`). `FUN_140456960` sets it to 1 for every unit it registers (`0x140457871`) and nothing clears it, so **every vendor repairs**, whatever its `activationFlags` (corrected 2026-12-23). The vendors include town repair vendors, dungeon holocrypts `33306`/`36495`/`69024`/`58374`, and Guild Perk `28` `Spell4 52787` *Repair Machine Summon* -> `Creature2 51704` for `600,000 ms` = `10 min` `[code][table]`.
   - **C++ Strict Inequality Quirk:** `FUN_14050cf00`, `FUN_1403c28f0`, and `FUN_1403c2a20` test `playerCash <= repairCost` -> fail (`0x80004005`), requiring **`repairCost < playerCash`** (`at least 1 Copper` left over) for personal-Credit repairs `[code]`.
3. **Guild Bank Repair & `0x014C` -> `0x014D` Settlement:**
   - When `bUseGuildFunds` is selected in `Vendor.lua`, `FUN_1403c28f0` / `FUN_1403c2a20` checks the player's `GuildType_Guild` rank allowance (`rankLimit - guild->repairedToday` at `guild + 0x268`; `Vendor.lua:21` treats `>= 2,000p` as unlimited) and sends [0x014C-VendorRepair.md](../protocol/0x014C-VendorRepair.md) with `guild_id != 0` and `available_funds = remainingAllowance` `[code][lua]`.
   - To complete a repair, the server deducts Credits (or Guild Bank funds + increments daily usage), sends **[0x01A7-ItemDurability.md](../protocol/0x01A7-ItemDurability.md)** (`durability = 1.0f`) for each repaired item (plus `0x093A` if any equipped item was `0.0f` broken!), updates player/guild currency, and sends **[0x014D-RepairItemCompleted.md](../protocol/0x014D-RepairItemCompleted.md)** `[code][lua]`.

---

## 8. Summary of Client-Proven vs. Server-Only (`[unproven]`) Rules

| Rule / Parameter | Provenance | Status |
|---|---|---|
| Death state wire layout (`0x088C`, `0x01B3`, `0x01AB`, `0x015A`, `0x00E4`, `0x015B`, `0x0555`, `0x01A7`, `0x014C`, `0x014D`) | `[code][lua]` | **Proven** (`0x015B` trailing fields `1..8` unread by client). |
| Ghost leash (`GF[570] = 20.0 m`), `/stuck` spells (`GF[994]` `52577` free / `53455` dur-loss), Tutorial `DelayDeath` (`85503`) | `[code][table]` | **Proven**. |
| `WakeHereServiceToken` (`0x40`) cost = **`10` Service Tokens** (`GF[1315]`, `AccountCurrency 9`) & Signature `0.50x` cooldown (`RewardProperty 27`) | `[code][table][lua]` | **Proven**. |
| Silent client expiry of `fForceRezTimer` (`FUN_1403c98c0`) & living-player `world + 0x1b6c & 0x04` gate on `Activation 0x4d` | `[code]` | **Proven** (server must enforce force-rez timer and keep `0x04` set when alive). |
| All 6 `Class.spell4IdResAbility` spells (`8s` cast, `2m` melee / `20m` ranged, `25%` HP) & absence of retail Rez Sickness (`Spell4 1842` unused) | `[code][table][lua]` | **Proven**. |
| Instance boss lock (`0x0555` + `0x01B3`/`0x01AB` `0x02` bit toggle) & `ExitInstance (0x20)` return contract (`0x00AD` + `0x05C0`) | `[code][lua]` | **Proven**. |
| Durable slots (`1..6, 20` only), `maxDur = P + 20` (`GF[559]`), 84-ULP `0.0f` broken rule, 3-factor `M_vendor`, `repairBaseValue` (`GF[1078]`), `repairCost` (`0.25x`), & 4 scanned containers | `[code][table][lua]` | **Proven**. |
| Exact `monRezCost` Copper curve by level, `death_penalty_ms`, and base `wake_here_cooldown_ms` escalation curve | `[unproven]` | **Server-only** (sent in `0x01B3`; calibrate from retail captures). |
| Exact per-death / per-hit durability loss formula (`GF[559]` `0.015, 0.01, 0.0362` `[candidate]` vs standard `10%` on death) | `[unproven]` | **Server-only** (sent via `0x01A7`). |
| Per-zone / per-dungeon holocrypt `WorldLocation2` tables & boss checkpoint unlock triggers | `[unproven]` | **Server-only** (`MapZonePOI.tbl` has `0` holocrypt rows). |
