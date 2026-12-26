---
title: UI Addon Lifecycle, Apollo.LoadForm, CharacterCreated & Class Innate (R) Action-Bar Button
status: derived
date: 2026-11-20
client_functions:
  - FUN_140016c70
  - FUN_140016e90
  - FUN_140022480
  - FUN_140034330
  - FUN_1400446d0
  - FUN_1400447f0
  - FUN_1400d6530
  - FUN_1400e2ef0
  - FUN_1400e7280
  - FUN_1400ea3e0
  - FUN_1400f52e0
  - FUN_1400f5890
  - FUN_1400f6b10
  - FUN_1400f86d0
  - FUN_14011cf30
  - FUN_14012a180
  - FUN_14012a990
  - FUN_14012d680
  - FUN_14012f270
  - FUN_140139ae0
  - FUN_14013b140
  - FUN_140195960
  - FUN_14039a040
  - FUN_1403b5ad0
  - FUN_1403b5f80
  - FUN_1403b6de0
  - FUN_1403b77d0
  - FUN_1403b7f50
  - FUN_1403b8380
  - FUN_1403b92a0
  - FUN_1403b9530
  - FUN_1403b9fb0
  - FUN_1403ba4a0
  - FUN_1403ba550
  - FUN_1403baba0
  - FUN_1403bad30
  - FUN_1403badb0
  - FUN_1403baf90
  - FUN_1403bf780
  - FUN_1403c1780
  - FUN_1403c2230
  - FUN_1403c74d0
  - FUN_1403c9f30
  - FUN_1403e1400
  - FUN_1403e5ae0
  - FUN_1403e68f0
  - FUN_1404218a0
  - FUN_14045ffd0
  - FUN_1404d7a10
  - FUN_14050bd50
  - FUN_140538fd0
  - FUN_140539640
  - FUN_14053a990
  - FUN_14053b3c0
  - FUN_14053b4a0
  - FUN_14057a630
  - FUN_1405a4b80
  - FUN_1405a6580
  - FUN_1405b3270
  - FUN_1405c7620
  - FUN_1405c7960
  - FUN_1405c8600
  - FUN_1405c8ec0
  - FUN_1405c9900
  - FUN_1405cacc0
  - FUN_1405d6c10
  - FUN_1405e7330
  - FUN_1405e73e0
  - FUN_1405e7490
  - FUN_14063e440
  - FUN_1406c7e60
  - FUN_1406f7080
  - FUN_14077de30
  - FUN_14077dfa0
  - FUN_14077e040
  - FUN_14077f830
  - FUN_14077f8d0
  - FUN_14077fd60
  - FUN_14077fdd0
tables:
  - Class.tbl
  - GameFormula.tbl
  - Prerequisite.tbl
  - Spell4.tbl
  - Spell4Base.tbl
related_opcodes:
  - 0x0061
  - 0x00AD
  - 0x0111
  - 0x016F
  - 0x0176
  - 0x019B
  - 0x019D
  - 0x019F
  - 0x01A0
  - 0x025E
  - 0x0262
  - 0x0636
  - 0x0637
  - 0x0638
  - 0x0639
  - 0x063A
  - 0x0938
---

# UI Addon Lifecycle, `Apollo.LoadForm`, `"CharacterCreated"` & the Class Innate (`R`) Action-Bar Button (`WildStar64.exe` Build 16042)

This document specifies:
1. How `WildStar64.exe` constructs `CUIManager` (`world + 0x7340`), its six HUD strata, and stock Lua addons (`ActionBarFrame`, `ClassResources`), and what persists vs. resets across an in-world [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) transfer.
2. Every S2C packet and client path that fires Lua character/UI lifecycle events (`"CharacterCreated"`, `"ActionBarLoaded"`, `"PlayerChanged"`, `"ChangeWorld"`, `"PlayerEnteredWorld"`), every condition under which `Apollo.LoadForm` (`FUN_14011cf30`) returns `nil`, and the exact server bug that causes `"ClassResources.lua:646: attempt to index field 'wndMain' (a nil value)"` on a Warrior around login -> Content Finder transfer -> Warrior *Leap*.
3. How the class innate stance manager (`world + 0x6D90`) and the `ActionBarInnate` (`R`) shortcut (`GCBar 2`, `DAT_140c89d90`) are initialized, why `R` appears empty at login on every class **and** after an in-world `0x00AD` transfer even when [0x019F StanceChanged](../protocol/0x019F-StanceChanged.md) `{0}` is sent, and the exact retail server contract that keeps `R` populated and castable.

Every claim carries an explicit provenance tag (`[code]`, `[table]`, `[lua]`, `[candidate]`, `[unproven]`) per [README.md](README.md).

---

## 1. `CUIManager`, HUD Strata, Async `XmlDoc` Loading & `0x00AD` Persistence `[code][lua]`

### 1.1 When `CUIManager` (`world + 0x7340`) and the Six HUD Strata Are Built `[code]`

`CWorld::InitUI` (`FUN_140538fd0`) has **only two callers in the entire binary** (`xrefs` to `0x140538fd0`):

1. **Initial character login (`CWorld::Init`, `FUN_1403e68f0` at `0x1403e6af8`):** invoked once when pregame [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) (`FUN_140022480`, `character_select` state `4 -> 5`) constructs `CWorld` (`DAT_140c65898`) `[code]`.
2. **Explicit UI reload (`FUN_14053b4a0` at `0x14053b526`):** invoked **only** by `/reloadui` (`Apollo.ReloadUI` `FUN_1400447f0 -> FUN_1400446d0`) or `RequestReloadUI()` (`FUN_14050bd50`, setting `*(uint32 *)(world + 0x7328) = 1`, consumed on tick by `FUN_14053a990`) `[code]`. **No network packet sets `world + 0x7328` or calls `FUN_14053b4a0`** `[code]`.

Inside `FUN_140538fd0`, initialization proceeds in strict deterministic order:

1. **Allocate `CGameUIManager` (`0x17d0` bytes at `world + 0x7340`, `0x140539040..0x140539064`) `[code]`:**
   - Constructor `FUN_1404218a0` calls base `CUIManager::CUIManager` (`FUN_1400e2ef0`), which registers `"DefaultStratum"` and `"TooltipStratum"`, and then (`0x1404229b1..0x1404229e7`) registers `"FixedHudStratumHigh"`, `"FixedHudStratum"`, `"FixedHudStratumLow"`, and `"InWorldHudStratum"` `[code]`.
   - **Invariant:** All six HUD strata exist inside `CUIManager` **before** a single Lua addon file is loaded `[code]`.
2. **Load all addons (`FUN_140139ae0(uiMgr + 0x9c0, ...)` at `0x1405393e8`) `[code][lua]`:**
   - Executes each addon's Lua chunk (`Apollo.RegisterAddon` `FUN_14013b140` sets `uiMgr + 0x9e0 = addon` while synchronously calling `addon:OnLoad()`, then resets `uiMgr + 0x9e0 = 0`) `[code]`.
   - In `ActionBarFrame.lua:192-206`, `ActionBarFrame:OnLoad()` synchronously loads `ActionBarResources` (`Apollo.LoadForm("ActionBarFrame.xml", "ActionBarResources", "FixedHudStratumLow", self)` — note `Apollo.RegisterAddon` calls `OnLoad` with `uiMgr + 0x9e0` cleared after `Init`, or `ActionBarFrame` loads via `XmlDoc`), assigns the **Lua global `g_wndActionBarResources`**, and fires Lua generic event **`"ActionBarLoaded"`** (`ActionBarFrame.lua:206`) `[lua]`.
   - In `ClassResources.lua:51-58`, `ClassResources:OnLoad()` calls `XmlDoc.CreateFromFile("ClassResources.xml")` (`FUN_14012d680`) and `self.xmlDoc:RegisterCallback("OnDocumentReady", self)` (`FUN_14012f270 -> FUN_14012a180`), which, for a loaded document, queues `FUN_14012a180` on the engine's own event queue with a delay of 0 (`FUN_140195960`, `0x14012f53d`; the event is embedded in the document at `+0x310`); that function fires the UI event `"ADL_%d"` and so `OnDocumentReady` `[code][lua]`. It is not one of the UI's timers.
3. **Replay `"UnitCreated"` on `/reloadui` (`0x14053957f..0x1405395e9`) `[code]`:**
   - Iterates existing `world + 0x6f30` units and emits `"UnitCreated"` (never `"CharacterCreated"`) `[code]`.

The documents' job runs with the UI's next tick, after every message handled in the frame of the 0x00AD. What a server
sends together with it is handled in that frame: in the real-client capture of 2026-12-25 the client's clock stands
still from 0x00AD to 0x084C (the player's 0x0262, 0x019B, 0x025E, 0x035F and the rest), while the UI's construction takes
1.2 s, and the answers to the client's 0x00F2 come 2 s and 10 s later (other units, 0x01BC, 0x0061) `[measured]`. So:

- `OnDocumentReady` finds the player's unit, and a handler registered in it does not see that login's
  `CharacterCreated`, `QuestInit` or first `UnitCreated`. The stock addons look for `GameLib.GetPlayerUnit()` and
  `QuestLib.IsInitialized()` there instead `[lua]`.
- `GameLib.IsCharacterLoaded()` is still `false` in it. FloatTextPanel sets its `bIsCharacterLoaded` from that and
  from `QuestInit`, so after a login it never shows "Episode Unlocked"; after `/reloadui` in the world it does `[lua]`.

The character's settings file is read before any of this: on the first 0x00AD `FUN_140034330` closes the last character's
(`FUN_140016e90`), takes the new one's name and id, raises the settings layer to Character and reads its file
(`FUN_140016c70`), and only then makes the world (`FUN_1403e1400`) `[code]`. So the addons see the character's console
variables from the start, and what they set on a login is saved for that character.

Openstar loads the in-game addons as it takes the first 0x00AD (`headless.rs`, `main.rs`) and fires the events of the
messages up to the first unit after 0x035F, or 0x0061, before the documents' callbacks (`DocumentsAt`, `ui_event.rs`): it
sends 0x00F2 at once, so the answers can be there in the same frame.

### 1.2 `CUIManager`, Strata & Addon State Persist Across In-World `0x00AD` `[code]`

When an in-world map transfer occurs (such as accepting a Content Finder queue pop into Stormtalon's Lair), `0x00AD` handler `FUN_1403b6de0` does **not** call `FUN_140539640` (UI teardown) or `FUN_140538fd0` (`InitUI`). Its only UI-adjacent call is `FUN_14053b3c0(world)` (`0x1403b6fa2`), which clears the subzone name list at `world + 0x7550` `[code]`.

Consequently, across every in-world `0x00AD` transfer:
- `CUIManager` (`world + 0x7340`), all six HUD strata, `g_wndActionBarResources`, and every addon's Lua table (`ClassResources` instance, `self.wndMain`, `self.xmlDoc`) and `Apollo.RegisterEventHandler` subscriptions **remain alive and untouched in memory** `[code][lua]`.

---

## 2. Complete Character & Action-Bar Lua Lifecycle Event Matrix `[code][lua]`

Exhaustive xref inspection of all string literals and all 80 builtin UI events (`PTR_DAT_140c2c4d0[0..79]`) in `WildStar64.exe` establishes every emitter of character/HUD lifecycle events:

| Lua Event | C++ / Lua Emitter(s) (`WildStar64.exe` / UI Lua) | Fired at Login? | Fired on In-World `0x00AD`? | Fired on `/reloadui`? | Fired on `0x0639` / `0x0638` / `0x0636`? |
|---|---|---|---|---|---|
| **`"CharacterCreated"`** | **S2C [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) (`FUN_1403b5f80` at `0x1403b6738`) — SOLE emitter in the entire binary** `[code]` | **Yes** (once, when `0x025E` is handled) | **No** (unless server erroneously re-sends `0x025E`!) | **No** (`LuaDocData/data.xml:1532` documents this explicitly) | **No** |
| **`"ActionBarLoaded"`** | **Zero C++ emitters**; fired solely in Lua by `Event_FireGenericEvent("ActionBarLoaded")` at `ActionBarFrame.lua:206` `[code][lua]` | **Yes** (once during addon load) | **No** | **Yes** (once during addon reload) | **No** |
| **`"PlayerChanged"`** | S2C [0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md) (`FUN_1403b5ad0` at `0x1403b5dac`) `[code]` | **Yes** | **Yes** (when new map's `0x019B` arrives) | **No** | **No** |
| **`"ChangeWorld"`** | In-world S2C [0x00AD WorldEntryPrepare](../protocol/0x00AD-WorldEntryPrepare.md) (`FUN_1403b6de0` at `0x1403b724a`) `[code]` | **No** (pregame `0x00AD` uses `FUN_140022480`) | **Yes** | **No** | **No** |
| **`"PlayerEnteredWorld"`** | S2C [0x0061 WorldEntered](../protocol/0x0061-WorldEntered.md) (`FUN_1403c74d0` at `0x1403c7656`) `[code]` | **Yes** | **Yes** | **No** | **No** |
| **`"StanceChanged"`** | S2C [0x019F StanceChanged](../protocol/0x019F-StanceChanged.md) (`FUN_1403b9530`) **and** `CUnit::SetLevel` (`FUN_14045ffd0` at `0x140460026`, when `unit == local_player` and `world + 0x6D90 != NULL`) `[code]` | When `0x019F` / `0x0938(Level)` arrives | When `0x019F` arrives after `0x019B` | **No** | **No** |
| *(Control handoff)* | S2C `0x0639` (`FUN_14057ab40`), `0x0638` (`FUN_14057a830`), `0x0636` (`FUN_14057a630`) `[code]` | *(None)* | *(None)* | *(None)* | **Fires zero character/UI Lua events** — **however**, `0x0639` sets `unit + 0xD58 = 1`, which causes `0x0636` (`FUN_14057a630`) on `local_player` to send **C2S [0x063A ZoneChanged](../protocol/0x063A-ZoneChanged.md)** (`§4.2`) `[code]`! |

### 2.1 No UI frames while a world loads `[code]`

`FUN_1400e74a0`, the UI manager's frame, advances the timers (`ui + 0x9c0`), fires `"NextFrame"` and `"FrameCount"` and works out the UI's
size. For the in-game UI it has two callers:

- `CWorld::InitUI` (`FUN_140538fd0`, `0x140539541`): one frame of no length, right after the addons are loaded. The documents'
  callbacks do not come from it: they are on the engine's event queue (§1.1).
- `FUN_14053a990` (`0x14053abb7`), which only `CWorld::Update` (`FUN_1403e85d0`, `0x1403e92cd`) calls, on the branch where
  `world + 0x7b48 == 0x7f` (`0x1403e8750`).

`0x00AD` clears `world + 0x7b48` (`FUN_1403e70d0`) and `0x0061` sets bit `0x20` of it (`FUN_1403c74d0`), so from the one to the other no
addon sees `"NextFrame"`, `"FrameCount"` or a timer. `world + 0x78`, which `GameLib.GetPlayerUnit()` reads (`FUN_1406f6560`), is null from
`0x00AD` (`FUN_1403b6de0`) to `0x019B`, inside that span. The stock addons rely on it: `ClassResources:OnEsperUpdateTimer`
(`ClassResources.lua:142`), a `"NextFrame"` handler, uses the player's unit without asking whether there is one `[lua]`.

---

## 3. Complete `Apollo.LoadForm` (`FUN_14011cf30`) `nil`-Return Matrix `[code]`

Decompilation of `Apollo.LoadForm(xmlOrFile, strFormName, wndParentOrStratum, tLuaEventHandler)` (`FUN_14011cf30` -> `FUN_1400f52e0` / `FUN_1400f5890` -> `CWindowManager::LoadFormFromNode` `FUN_1400f6b10`) proves **every** condition under which `Apollo.LoadForm` pushes `nil` onto the Lua stack:

| # | Condition in `FUN_14011cf30` / `FUN_1400f6b10` | Exact Mechanism (`[code]`) | Returns `nil`? |
|---|---|---|---|
| **1** | **Arg 1 (`xmlOrFile`) is `nil` (or any non-string, non-`Apollo.XmlDoc` value)** | `lua_isstring(L, 1)` is `0`, and `FUN_14012a990(L, 1)` checks userdata metatable `"Apollo.XmlDoc"` — returning `0` **silently without raising a Lua type error** -> `FUN_14011cf30` pushes `nil` `[code]`. *(This is the exact branch hit at `ClassResources.lua:645`!)* | **YES (`nil`)** |
| **2** | **Arg 1 is a filename string called synchronously inside `Init()` (`uiMgr + 0x9e0 != 0`)** | Logs `"Cannot call LoadForm with string from Init"` (`0x140a1ec60`) and pushes `nil` `[code]`. | **YES (`nil`)** |
| **3** | **Arg 1 is an `Apollo.XmlDoc` whose XML tree is not loaded (`*(xmlDoc + 0x2e8) == 0`) or failed to parse, or whose root tag is not `<Forms>`** | `FUN_1400f5890` / `FUN_1400f52e0` checks root tag `L"Forms"` (`0x140a173d8`) and returns `0` -> pushes `nil` `[code]`. | **YES (`nil`)** |
| **4** | **Arg 2 (`strFormName`) matches no `<Form Name="...">` or `<Control Name="...">` child** | `FUN_1400f5890` / `FUN_1400f52e0` child scan finds no matching `Name` attribute and returns `0` -> pushes `nil` `[code]`. | **YES (`nil`)** |
| **5** | **`CWindowManager` uninitialized (`windowMgr->uiMgr == NULL`) or unknown XML `Class="..."` widget type (when `uiMgr + 0xb09 == 0`)** | `FUN_1400f6b10` (`line 135`) checks `param_1[1] == 0`, then calls widget factory `FUN_1400f86d0`; if unknown and fallback `*(char *)(uiMgr + 0xb09) == 0`, logs error and returns `0` -> pushes `nil` `[code]`. | **YES (`nil`)** |
| 6 | **Arg 3 (`wndParentOrStratum`) is `nil` OR a destroyed `Apollo.Window` userdata (`*(wrapper + 8) == 0`)** | `FUN_1400d6530(L, 3)` returns `0` when the C++ `CWindow` was destroyed -> `FUN_14011cf30` treats `parent = NULL` and `stratum = L""`. Inside `FUN_1400f6b10`, `FUN_1400e7280(uiMgr, wnd, L"")` **defaults empty/NULL stratum to `L"DefaultStratum"` and succeeds** `[code]`. | **NO — succeeds on `"DefaultStratum"`!** |
| 7 | **Arg 3 (`wndParentOrStratum`) is an unrecognized stratum name string** | Unless strict flag `*(uint32 *)(uiMgr + 0xc90) != 0` is set (default `0`), `FUN_1400e7280` falls back to `L"DefaultStratum"` and succeeds `[code]`. | **NO — succeeds on `"DefaultStratum"`!** |

> **Key Negative Proof (`[code]`):** Neither a `nil` `g_wndActionBarResources`, nor a destroyed parent window, nor a missing stratum name **ever** makes `Apollo.LoadForm` return `nil` — all three fall back to `"DefaultStratum"` in `FUN_1400e7280` and return a valid `Apollo.Window`! In `ClassResources.lua:645`, `WarriorResourceForm` is a standard `<Form Name="WarriorResourceForm" Class="Window">` in `ClassResources.xml`, so **Condition 1 (`self.xmlDoc == nil`) is the only condition that makes `Apollo.LoadForm(self.xmlDoc, "WarriorResourceForm", g_wndActionBarResources, self)` return `nil`** `[code][lua]`.

---

## 4. Part A Diagnosis: Why `ClassResources.lua:646` Crashes on Warrior & How to Prevent It `[code][lua]`

### 4.1 Step-by-Step Client Execution Chain (`ClassResources.lua:51-95, 643-678`) `[code][lua]`

```mermaid
sequenceDiagram
    participant S as Server
    participant C as Client C++ (CWorld / CUIManager)
    participant L as ClassResources.lua

    Note over C,L: 1. Login: Pregame 0x00AD -> CWorld::Init -> InitUI (FUN_140538fd0)
    C->>L: OnLoad() -> XmlDoc.CreateFromFile("ClassResources.xml") (queues 0 ms ADL timer)
    C->>L: ADL timer fires OnDocumentReady() BEFORE 0x019B sets world+0x78
    Note over L: GameLib.GetPlayerUnit() == nil!<br/>Registers "CharacterCreated" -> "OnCharacterCreated" (line 67)
    S->>C: 0x0262 + 0x019B (sets world+0x78) + 0x025E CharacterInitialize
    C->>L: FUN_1403b5f80 fires "CharacterCreated"
    Note over L: OnCharacterCreated() -> OnCreateWarrior():<br/>Loads WarriorResourceForm into self.wndMain (line 645)<br/>SETS self.xmlDoc = nil (line 678)!<br/>NEVER unregisters "CharacterCreated"!
    Note over S,L: 2. Group Finder Transfer into Stormtalon's Lair (0x00AD) -> Warrior Leap
    S->>C: 0x00AD (CUIManager & ClassResources instance SURVIVE with self.xmlDoc == nil!)
    S--xC: BUG TRIGGER A: Server re-sends 0x025E on 0x00AD transfer<br/>OR BUG TRIGGER B: Leap sends 0x0639->0x0638->0x0636 -> client sends 0x063A ZoneChanged -> server re-sends 0x025E!
    C->>L: FUN_1403b5f80 fires "CharacterCreated" a SECOND time!
    Note over L: OnCharacterCreated() -> OnCreateWarrior():<br/>Apollo.LoadForm(nil, "WarriorResourceForm", ...) -> nil (line 645)<br/>self.wndMain = nil -> self.wndMain:ToFront() (line 646)<br/>CRASH: "attempt to index field 'wndMain' (a nil value)"!
```

1. **Login Race Registers `"CharacterCreated"` (`ClassResources.lua:60-74`) `[code][lua]`:**
   - When the `0 ms` `"ADL_%d"` `XmlDoc` timer fires `ClassResources:OnDocumentReady()` -> `OnRequiredFlagsChanged()` *before* [0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md) has populated `world + 0x78` (the normal login timing while waiting on network packets after `CWorld::Init`), `GameLib.GetPlayerUnit()` (`FUN_1406f6560`, reading `world + 0x78`) returns `nil` `[code][lua]`.
   - Line 67 therefore registers the `"CharacterCreated"` event handler to invoke `OnCharacterCreated` on `self` (see the initialization lifecycle summarized in §4.1 above).
2. **First `0x025E` Consumes and Nils `self.xmlDoc` Without Removing the Handler (`ClassResources.lua:80-95, 643-678`) `[lua]`:**
   - When login's `0x025E CharacterInitialize` arrives, `FUN_1403b5f80` emits `"CharacterCreated"` `[code]`.
   - `ClassResources:OnCharacterCreated()` (`line 80`) checks `unitPlayer:GetClassId() == GameLib.CodeEnumClass.Warrior` (`line 88`) and calls `self:OnCreateWarrior(unitPlayer)` (`line 643`), which loads `"WarriorResourceForm"` from `self.xmlDoc` into `self.wndMain` (`line 645`, parented to `g_wndActionBarResources`), brings `self.wndMain` to the front (`line 646`), and then clears `self.xmlDoc` to `nil` (`line 678`, as summarized in the sequence diagram above).
   - **Every single class constructor in `ClassResources.lua` sets `self.xmlDoc = nil` to free the parsed XML document** (Esper `:257`, Spellslinger `:342`, Medic `:474`, Engineer `:552`, **Warrior `:678`**, Stalker `:828`), and **`OnCharacterCreated` never calls `Apollo.RemoveEventHandler("CharacterCreated", self)`** `[lua]` — because Carbine's client contract guarantees `"CharacterCreated"` fires **at most once per UI session** (`LuaDocData/data.xml:1532`)!
3. **Second `0x025E` Fires `"CharacterCreated"` Into `self.xmlDoc == nil` (`ClassResources.lua:645-646`) `[code][lua]`:**
   - Because `CUIManager` and `ClassResources` survive `0x00AD` (§1.2), **any second `0x025E CharacterInitialize` sent during the same session** invokes `OnCharacterCreated` -> `OnCreateWarrior` while `self.xmlDoc == nil`.
   - `Apollo.LoadForm(nil, "WarriorResourceForm", g_wndActionBarResources, self)` hits `FUN_14012a990 == 0` (§3 Condition 1) and returns `nil`, setting `self.wndMain = nil`, and line `646` (`self.wndMain:ToFront()`) immediately throws:
     ```text
     ClassResources.lua:646: attempt to index field 'wndMain' (a nil value)
     ```
   - *(Note: The exact same bug crashes Esper at `:219`, Spellslinger at `:316`, Medic at `:454`, Engineer at `:519`, and Stalker at `:827` if `0x025E` is re-sent!)* `[lua]`

### 4.2 Why Warrior *Leap* (`0x0639 -> 0x0638 -> 0x0636`) Interacted With This Session `[code]`

Two independent server bugs explain why this surfaced around **Login -> Group Finder transfer into Stormtalon's Lair (`0x00AD`) -> Warrior *Leap* (`0x0639 -> 0x0638 -> 0x0636`)**:

1. **Re-sending `0x025E` on the `0x00AD` Group Finder Transfer (or `0x00F2`):** If the server's instance-entry / `0x00F2` handler re-runs its login character-init routine and sends `0x025E` after `0x019B` on the dungeon map, `ClassResources.lua:646` crashes immediately upon entering Stormtalon's Lair `[code][lua]`.
2. **Spurious C2S `0x063A ZoneChanged` Triggered by `0x0639 -> 0x0638 -> 0x0636` After Warrior *Leap*:**
   - As proven in [forced-movement.md](forced-movement.md#12-the-unit--0xd50-mutual-exclusion-invariant-code), Warrior *Leap* (`Spell4 48251 -> 48279`, `effectType = 3` `ForcedMove` `mode = 3`) is **self-executed on the caster's own client** (`unit + 0xD50 == 1` -> C2S `0x0637`). The server **must not** send `0x0639 -> 0x0638 -> 0x0636` to a locally controlled caster on an `effectType 3` leap `[code]`.
   - When the server *does* send `0x0639 ControlRevoked` (`FUN_14057ab40`), the client sets `unit + 0xD58 = 1` (`server_controlled`). When the server then sends `0x0636 SetControlledUnit` (`FUN_14057a630`), the handler checks:
     ```c
     if (controlled->server_controlled_d58 != 0 && world->local_player_78 != NULL
         && msg->unit_id == world->local_player_78->unit_id) {
       send_0x063A_ZoneChanged(world->zone_id_7150, world->zone_id_7150);
     }
     ```
     and **immediately sends C2S [0x063A ZoneChanged](../protocol/0x063A-ZoneChanged.md)**! Any server handler that reacts to `0x063A` (or first post-transfer zone sync) by re-sending `0x025E CharacterInitialize` triggers `"CharacterCreated"` right at the end of Warrior *Leap*, crashing `ClassResources.lua:646` `[code][lua]`!

### 4.3 Normative Server Rules to Prevent `ClassResources.lua:646` `[code][lua]`

1. **Send [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) STRICTLY ONCE per character world session:** send `0x025E` **only** during initial character login from `0x07DD CharacterSelect` (after `0x0262` + `0x019B`). **Never** send `0x025E` on an in-world `0x00AD` map/instance transfer, on subsequent `0x00F2 WorldLoaded` completions, or in response to `0x063A ZoneChanged` `[code][lua]`.
2. **Never bracket a locally controlled player's `effectType 3` (`ForcedMove`) or `effectType 142` (`VectorSlide`) ability with `0x0639 -> 0x0638 -> 0x0636`:** let the caster's client execute `CSpellEffectForcedMove` locally via `0x07F4` -> C2S `0x0637`, and broadcast S2C `0x0638` **only** to other AOI viewers (`unit + 0xD50 == 0`) `[code]`.

---

## 5. Class Innate Stance Manager (`world + 0x6D90`) & All Callers of `FUN_1405c7960` `[code][table][lua]`

### 5.1 Initialization & Exact Struct Layout of `world + 0x6D90` (`FUN_1403c9f30` -> `FUN_1405e7330`) `[code][table]`

Cross-referencing `0x1403c9f30` across the entire binary proves that **`FUN_1403c9f30(world, class_id)` has a SINGLE caller**: **[0x019B AssignLocalPlayer](../protocol/0x019B-AssignLocalPlayer.md) handler `FUN_1403b5ad0` at `0x1403b5d63`**, passing `class_id = *(uint32 *)(local_player + 0xdc)` `[code]`.

`FUN_1403c9f30` destroys any previous `*(world + 0x6D90)` (`vt[+0xa0]`), looks up `Class.tbl[class_id]` (`FUN_1401f31e0`), allocates a `0x90`-byte class stance manager (`CClassInnateManager`, base vtable `0x140b66590`, overridden with the class-specific subclass vtable for `Class` `1..5, 7`), and runs **`FUN_1405e7330`**:

| Offset | Type | Field | Initialized Value in `FUN_1405e7330` (`[code][table]`) |
|---|---|---|---|
| `+0x00` | `void**` | `vtable` | Base `0x140b66590`, then class subclass vtable in `FUN_1403c9f30` `[code]` |
| **`+0x08..+0x10`** | `u32[3]` | `active_spell4_ids[0..2]` | Copied from `Class.spell4IdInnateAbilityActive00..02` (`Class + 0x1c..+0x24`) `[code][table]` |
| `+0x14..+0x1c` | `u32[3]` | `passive_spell4_ids[0..2]` | Copied from `Class.spell4IdInnateAbilityPassive00..02` (`Class + 0x28..+0x30`) `[code][table]` |
| `+0x20..+0x28` | `u32[3]` | `prereq_ids[0..2]` | Copied from `Class.prerequisiteIdInnateAbility00..02` (`Class + 0x34..+0x3c`; `39778` = Player Level $\ge 6$, `39779` = Player Level $\ge 10`) `[code][table]` |
| **`+0x30`** | **`u64`** | **`current_stance_index`** | **Initialized to `4` (NOT `0`!)** — `4` is the "unselected" sentinel `[code]`! |
| **`+0x38`** | **`u64`** | **`total_active_count`** | Count of non-zero `active_spell4_ids[0..2]` (`1` on Esper/Medic/Spellslinger, `2` on Warrior/Engineer, `3` on Stalker). Note: `FUN_1405e73e0(mgr)` (`GameLib.GetNumClassInnateAbilitySpells`) iterates `0 .. total_active_count - 1` and counts entries whose `prereq_ids[i]` passes on `local_player` (`1..3`) `[code][table]`. |

> **Refutation of the "`+0x30` Starts at `0`" Hypothesis (`[code]`):**
> Because `FUN_1405e7330` initializes `*(uint64 *)(mgr + 0x30) = 4`, when `0x019F StanceChanged {0}` arrives **after** `0x019B`, `stance_index (0) != *(mgr + 0x30) (4)` is **`true`**, so `FUN_1403b9530` **does** execute `FUN_1405c7960(DAT_140c89d90, active_spell4_ids[0])`!
> *(Bonus bug while `+0x30 == 4` before `0x019F` arrives: `GCBar 2` tick `FUN_14077e040` evaluates `*(uint32 *)(mgr + 8 + *(mgr + 0x30) * 4)` = `*(uint32 *)(mgr + 0x18)` = `passive_spell4_ids[1]`, reading out of bounds into the passive array — `0` on Esper/Medic/Spellslinger, and passive stance spells `44932`/`41504`/`45058` on Warrior/Engineer/Stalker — until `0x019F` overwrites `+0x30` and `DAT_140c89d90`!)* `[code]`

### 5.2 Complete `Class.tbl` Active / Passive Innate `Spell4.tbl` & `Spell4Base.tbl` Table `[table]`

| `Class` ID & Name | Index `k` | Unlock Prereq (`Prerequisite.tbl`) | Active Innate `Spell4.ID` (`+0x08 + 4k`) | Active **`Spell4Base.ID`** (Required in `world + 0xA90`!) | Icon Sprite (`Spell4Base.icon`) | Passive Stance `Spell4.ID` (`+0x14 + 4k`) |
|---|---:|---|---:|---:|---|---:|
| **1 — Warrior** | `0` | `0` (Level 1) | `46867` (*Onslaught - Activate*, 60s CD) | **`30828`** | `ClientSprites:Icon_SkillWarrior_Juggernaut` | `44926` (*Onslaught - Passive*, `base 29035`) |
| **1 — Warrior** | `1` | `39778` (**Level $\ge 6$**) | `47022` (*Juggernaut - Activate*, 60s CD) | **`30978`** | `Icon_SkillWarrior_Bulwark` | `44932` (*Juggernaut - Passive*, `base 29041`) |
| **2 — Engineer** | `0` | `0` (Level 1) | `47866` (*Mode: Eradicate - Activate*, 60s CD) | **`31779`** | `Icon_SkillEngineer_Eradication_Mode` | `45000` (*Mode: Eradicate - Passive*, `base 29076`) |
| **2 — Engineer** | `1` | `39778` (**Level $\ge 6$**) | `47881` (*Mode: Provoke - Activate*, 60s CD) | **`31794`** | `ClientSprites:Icon_SkillEngineer_Survival_Mode` | `41504` (*Mode: Provoke - Passive*, `base 25700`) |
| **3 — ESPer** | `0` | `0` (Level 1) | `58586` (*Spectral Form*, 30s CD) | **`38012`** | `ClientSprites:Icon_SkillEsper_Catharsis_Alt` | `0` *(none)* |
| **4 — Medic** | `0` | `0` (Level 1) | `69450` (*Energize*, 30s CD) | **`46615`** | `ClientSprites:Icon_SkillMedic_energize` | `0` *(none)* |
| **5 — Stalker** | `0` | `0` (Level 1) | `46073` (*Stealth - Offensive*, 25s CD) | **`30075`** | `ClientSprites:Icon_SkillStalker_Stance_Offensive` | `45057` (*Nano Skin: Lethal*, `base 29131`) |
| **5 — Stalker** | `1` | `39778` (**Level $\ge 6$**) | `46074` (*Stealth - Defensive*, 25s CD) | **`30076`** | `ClientSprites:Icon_SkillStalker_Stance_Defensive` | `45058` (*Nano Skin: Evasive*, `base 29132`) |
| **5 — Stalker** | `2` | `39779` (**Level $\ge 10$**) | `38782` (*Stealth - Nano Skin: Agile*, 25s CD) | **`23164`** | `ClientSprites:Icon_SkillStalker_Stance_Antagonistic` | `46059` (*Nano Skin: Agile*, `base 30061`) |
| **7 — Spellslinger** | `0` | `0` (Level 1) | `47273` (*Spell Surge*, 0.5s CD) | **`31213`** | `Icon_SkillSpellslinger_power_torrent` | `0` *(none)* |

### 5.3 All Eight Callers of `FUN_1405c7960` (`CActionBarShortcut::SetSpellById`) `[code][table]`

Every xref to `FUN_1405c7960(shortcut, spell4_id)` in `WildStar64.exe` (`FUN_1405c7960` resolves `CSpell` via `FUN_1403acd90` and calls `FUN_1405c7620`, writing `*(uint32 *)(shortcut + 0x114) = spell4_id` and `*(uint32 *)(shortcut + 0x118) = spell4BaseId`):

| Caller | Trigger / Opcode | Target Shortcut | Role (`[code][table]`) |
|---|---|---|---|
| **`FUN_1403b9530`** | **S2C [0x019F StanceChanged](../protocol/0x019F-StanceChanged.md)** (`0x1403ef726`) | **`DAT_140c89d90` (`GCBar 2` Innate)** | Validates `world + 0x6D90 != NULL`, `idx < FUN_1405e73e0(mgr)`, `active[idx] != 0`; when `idx != *(mgr + 0x30)`, sets `*(mgr + 0x30) = idx` and calls `FUN_1405c7960(DAT_140c89d90, active[idx])`; fires `"StanceChanged"` `[code]`. |
| **`FUN_1403b9fb0`** | **S2C [0x0176 ContextSpellShortcut](../protocol/0x0176-ContextSpellShortcut.md)** (`0x1403ef6dd`) | `world + 0x1480` (`type = 9` context shortcut) | Creates/updates floating quest/path/public-event/challenge spell shortcut (`ShowActionBarShortcut` bar `8`); **never touches `GCBar 2`** `[code]`. |
| **`FUN_1405e7490`** | Lua `GameLib.SetCurrentClassInnateAbilityIndex` (`FUN_1406f7080`), `ActionBarButton` stance flyout (`FUN_14063e440`), `SetStance1..3` keybinds (`FUN_1404d7a10` cases `0x67..0x69`) | **`DAT_140c89d90` (`GCBar 2` Innate)** | Validates `idx < FUN_1405e73e0(mgr)`; when `idx != *(mgr + 0x30)` and `active[idx] != 0`, sets `*(mgr + 0x30) = idx`, calls `FUN_1405c7960(DAT_140c89d90, active[idx])`, and when `send_packet != 0` sends **C2S [0x016F SetClassInnateAbilityIndex](../protocol/0x016F-SetClassInnateAbilityIndex.md)** `[code]`. |
| `FUN_14077de30` | `GCBar 1` per-frame `vt[+0x30]` | `DAT_140c89d88` (`GCBar 1`) | Primary Weapon / Unarmed Attack (`FUN_140397740`) `[code]`. |
| `FUN_14077f830` | `GCBar 18` per-frame `vt[+0x30]` | `GCBar 18` | Recall to Bind Point (`GF 777 = 0x309 -> Spell4 8568`) `[code][table]`. |
| `FUN_14077f8d0` | `GCBar 19` per-frame `vt[+0x30]` | `GCBar 19` | Recall to House (`GF 778 = 0x30a -> Spell4 38408`) `[code][table]`. |
| `FUN_14077fd60` | `GCBar 28` per-frame `vt[+0x30]` | `GCBar 28` | Recall to Thayd/Illium (`GF 1112 = 0x458`) `[code][table]`. |
| `FUN_14077fdd0` | `GCBar 29` per-frame `vt[+0x30]` | `GCBar 29` | Alternate Capital Recall (`GF 1111 = 0x457`) `[code][table]`. |

---

## 6. Part B Diagnosis: Why the Innate (`R`) Button Is Empty at Login & After `0x00AD` `[code][table]`

### 6.1 The Per-Frame Icon Wipe in `FUN_1405c8ec0` (`world + 0xA90` Lookup Failure) `[code][table]`

In `ActionBarFrame.xml:65`, the `R` button is `<Window Class="ActionBarButton" Name="ActionBarInnate" ContentType="GCBar" ContentId="2"/>`, bound to global `GCBar 2` shortcut **`DAT_140c89d90`** (vtable `0x140b77af0`, constructed once in `CWorld::CWorld` `FUN_1403e1400 -> FUN_1405b3270 -> FUN_14077dfa0`, where `vt[+0x08]` `FUN_14019acd0` returns shortcut type **`3` (`GCBar`)**) `[code][lua]`.

Even after `0x019F StanceChanged {0}` (`FUN_1403b9530`) runs `FUN_1405c7960` -> `FUN_1405c7620` and populates:
- `*(uint32 *)(DAT_140c89d90 + 0x114) = Spell4.ID` (e.g. `46867` on Warrior), and
- `*(uint32 *)(DAT_140c89d90 + 0x118) = Spell4Base.ID` (`param_1[0x23]`, e.g. `30828` on Warrior),

on **every UI frame**, `ActionBarButton::OnUpdate` (`FUN_1406c7e60`) invokes `DAT_140c89d90->vt[+0x30]` (`FUN_14077e040` -> **`FUN_1405c8ec0`**):

*(The other built-ins: `FUN_1405b3270` builds `DAT_140c89d80[0..35]` (7, 22, 24, 25 are never built) and copies each one's default icon (vtable `+0xb0`, `Icon_ItemMisc_gadget_0001` for most, `sprAlert_InteractMarkBase` for 17) into `+0x10`; the icon only changes in `FUN_1405c8ec0`, so a built-in whose refresh stops before it (bind point recall 18 without a `BindPoint.tbl` row, ...) keeps the icon it had. Their refreshes are summarised in `crates/lua/src/gc_bar.rs` `[code]`.)*

0. `FUN_14077e040` first, **only while no spell is bound** (`+0x114 == 0`): reads the innate record's `u32` at `world + 0x6D90` `+0x08 + (+0x30) * 4` (the current index's active; before any `0x019F` the index is `4`, which reads the **second passive**, `+0x18`) and, when non-zero, binds it the same way `FUN_1405c7960` does (the player's spell copy `FUN_1405a5b90`, else the static spell `FUN_1407a0fd0`, then `FUN_1405c7620`). `FUN_1405c7960` (from `0x019F` `FUN_1403b9530` and `FUN_1405e7490`) changes nothing for a spell id of `0` or one neither lookup finds. Neither path clears `+0x114`, so a binding outlives `0x019B`'s fresh record **PROVISIONAL** (no other writer of `+0x114` checked) `[code]`.

1. Line `1485`: `vt[+0x38]` (`FUN_1405c8600`) resolves the `CSpell`'s icon (`Spell4Base.icon`) and copies the sprite name into `DAT_140c89d90 + 0x10` (`param_1 + 2`, read by `ActionBarButton` to draw the icon) `[code]`.
2. Lines `1486–1626`: Immediately afterwards, `FUN_1405c8ec0` switches on `vt[+0x08]()` (`case 3`: `GCBar`, shared with `case 4` `LASBar` and `case 13`):
   ```c
   int spell4BaseId = *(int *)(shortcut + 0x118);           // param_1[0x23], e.g. 30828
   longlong entry = FUN_1403c1780(world, spell4BaseId);     // linear scan of world + 0xA90[0..count-1]!
   if (entry == 0) {
     if (spell4BaseId == 0) return;
     FUN_1405cacc0(shortcut + 0x10);                        // WIPES ICON SPRITE & VISUALS TO L""!
     return;
   }
   FUN_14039a040(world, *(uint32 *)(entry + 0x24), ...);    // evaluates castability / range / cooldown
   ```
3. **And pressing `R` (`vt[+0x50]` = `FUN_1405c9900`) requires the exact same `world + 0xA90` + `world + 0xAA8` entries:** `FUN_1405c9900` scans `world + 0xA90[0..count-1]` for `*(entry + 0x40) == *(shortcut + 0x118)` (`spell4BaseId`), calls `FUN_1405a4b80(entry, 1)` -> `FUN_1403bad30(world, spell4BaseId, current_spec)` (looking up `spell4BaseId` in `world + 0xAA8`), and sends the cast request `[code]`.

**Why `R` was empty at login on EVERY class (`[code][table]`):**
- `world + 0xA90` is populated **only** by `ItemRecord`s with **`ItemLocation.location == 4` (`Ability`)** — delivered in [0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) `items[]` (`FUN_1403b5f80 -> FUN_1403b77d0`) or [0x0111 ItemAdd](../protocol/0x0111-ItemAdd.md) (`FUN_1403b8380 -> FUN_1403b77d0`) `[code]`.
- Class innate abilities (`Spell4Base` `30828, 30978, 31779, 31794, 38012, 46615, 30075, 30076, 23164, 31213`) are **not** in `AbilityBook.tbl` and **not** in the 8-slot LAS ([0x019D ActionSet](../protocol/0x019D-ActionSet.md)).
- When a server populates `location == 4` `ItemRecord`s only from `AbilityBook.tbl` / LAS spells and omits the class's active innate `Spell4Base.tbl` ID(s), `FUN_1403c1780` returns `0` and **`FUN_1405cacc0` wipes the `R` button's icon sprite to `L""` on every single frame** (leaving an empty button frame that also cannot be cast) `[code][table]`!
- Conversely, as soon as the active innate `Spell4Base.tbl` ID is added via `location == 4` (`FUN_1403b77d0`), `FUN_1403b77d0` **also** calls `FUN_1403ba550(world, spell4BaseId)` to insert it into `world + 0xAA8`, and because all 10 active innate `Spell4.tbl` rows have `tierIndex == 1`, zero tier prerequisite (`+0x190 == 0`), and neither property `5` nor `8` (`+0x198`), `FUN_1403baf90` returns `1` and `FUN_1403badb0` **automatically activates `tier = 1` across all 4 specs in `world + 0xAA8`** `[code][table]`!

### 6.2 What Clears `R` (and Active Abilities) on an In-World `0x00AD` Transfer `[code]`

Decompiling the six spell/ability cleanup helpers called inside in-world `0x00AD` handler `FUN_1403b6de0` reveals a critical correction: **in-world `0x00AD` WIPES all client spell/ability containers**:

1. `FUN_1403e5ae0(world)`: wipes `world + 0x7D10` / `+0x7D30` / `+0x7D50` (cached `CSpell` instances) `[code]`.
2. **`FUN_1403baba0(world)`**: **wipes the entire `world + 0xAA8` `AbilityBook` RB-tree** `[code]`!
3. `FUN_1403bf780(world)`: wipes `world + 0x1588` (multi-tap spell thresholds, firing `"ClearSpellThreshold"`) `[code]`.
4. **`FUN_1403b7f50(world)`**: **destroys and zeroes every `location == 4` entry in `world + 0xA90[0..count-1]`** `[code]`!
5. `FUN_1403c2230(world)` & `FUN_1403ba4a0(world)`: wipes `world + 0x10E8` floating action bars and `world + 0x1480` (`0x0176`) context shortcuts `[code]`.
6. Then, on the destination map, `0x019B AssignLocalPlayer` (`FUN_1403b5ad0`) calls `FUN_1403c9f30`, replacing `world + 0x6D90` with a fresh `CClassInnateManager` whose `+0x30 = 4` `[code]`.

*(Note: `0x0636 SetControlledUnit` does **not** clear `world + 0x6D90`, `DAT_140c89d90`, `world + 0xAA8`, or `world + 0xA90` `[code]`.)*

### 6.3 Normative Retail Server Contract for `R` (`GCBar 2`) & Abilities `[code][table]`

1. **At Initial Login (`0x07DD -> 0x00AD -> 0x0262 -> 0x019B -> 0x025E`):**
   - After `0x0262` and `0x019B`:
     - Send **[0x01A0 AbilityBook](../protocol/0x01A0-AbilityBook.md)** (learned class abilities & per-spec tiers in `world + 0xAA8`) and **[0x019D ActionSet](../protocol/0x019D-ActionSet.md)** (current LAS + gadgets/mounts/potions).
     - In **[0x025E CharacterInitialize](../protocol/0x025E-CharacterInitialize.md) `items[]`** (with `update_reason = 49` silent), include `ItemLocation.location = 4` (`Ability`, unique `slot = 0..N-1`, `item_id = spell4BaseId`, `stack_count = 1`) records for **every active ability AND every unlocked class active innate `Spell4Base.ID` from §5.2** (`L1`: index `0` for all classes; `L6+`: add index `1` for Warrior `30978`, Engineer `31794`, Stalker `30076`; `L10+`: add index `2` for Stalker `23164`) `[code][table]`. *(Alternatively, push those `location = 4` records via [0x0111 ItemAdd](../protocol/0x0111-ItemAdd.md) with `reason = 49`.)*
     - Send **[0x019F StanceChanged](../protocol/0x019F-StanceChanged.md) `{saved_stance_index}`** (`0` by default) **strictly AFTER `0x019B`** (and apply the matching passive stance spell from §5.2 `Class.spell4IdInnateAbilityPassive00..02` on the player unit for Warrior, Engineer, and Stalker) `[code][table]`.
2. **On Every In-World `0x00AD` Map / Dungeon Transfer (Where `0x025E` MUST NOT Be Re-Sent!):**
   - Because `FUN_1403b6de0` wiped `world + 0xAA8` and `world + 0xA90` while `CUIManager` survived (§4.3, §6.2), **do NOT send `0x025E`**. Instead, **after** the destination map's `0x0262` and **`0x019B AssignLocalPlayer`**:
     1. Send **[0x01A0 AbilityBook](../protocol/0x01A0-AbilityBook.md)** to restore `world + 0xAA8` tiers `[code]`.
     2. Send **[0x0111 ItemAdd](../protocol/0x0111-ItemAdd.md)** (`location = 4`, `slot = 0..N-1`, `item_id = spell4BaseId`, `reason = 49`) for all active LAS/mount abilities **and** all unlocked class active innate `Spell4Base.ID`s (§5.2) to restore `world + 0xA90` (and auto-activate innate `tier = 1` in `world + 0xAA8`) `[code][table]`.
     3. Send **[0x019F StanceChanged](../protocol/0x019F-StanceChanged.md) `{current_stance_index}`** **after `0x019B`** so `*(mgr + 0x30)` transitions `4 -> current_stance_index` and `DAT_140c89d90` binds the stance's `Spell4.ID` `[code]`.
     4. Re-send [0x0176 ContextSpellShortcut](../protocol/0x0176-ContextSpellShortcut.md) for any active quest/path/PE context shortcut in the destination zone `[code]`.
3. **On Level-Up Unlocking a New Stance (`L6` Warrior/Engineer/Stalker, `L10` Stalker) & C2S `0x016F`:**
   - When [0x0938 UnitStatInteger](../protocol/0x0938-UnitStatInteger.md) (`stat = 10` `Level`) reaches Level `6` (`Prereq 39778`) or Level `10` (`Prereq 39779`), `CUnit::SetLevel` (`FUN_14045ffd0`) automatically emits `"StanceChanged"` to refresh the UI stance flyout; the server **must** also send **`0x0111 ItemAdd` (`location = 4`, `item_id = newly_unlocked_innate_spell4BaseId`, `reason = 49`)** so selecting the new stance displays its icon immediately `[code][table]`.
   - When the client sends **C2S [0x016F SetClassInnateAbilityIndex](../protocol/0x016F-SetClassInnateAbilityIndex.md) `{innate_index}`** (`FUN_1405e7490`), validate `innate_index` against class and level (§5.2), swap the server-side passive stance buff (`Class.spell4IdInnateAbilityPassive00..02`), persist `current_stance_index` on the character for future `0x00AD` transfers / relogs, and confirm with `0x019F {innate_index}` if overriding/rejecting `[code][table]`.

---

## 7. Proven vs. Server-Only (`[unproven]`) Summary

| Aspect | Status | Provenance / Server Guidance |
|---|---|---|
| `CUIManager` (`world+0x7340`), 6 HUD strata, addon load (`FUN_140538fd0`), and persistence across `0x00AD` (`FUN_14053b3c0`) | **Proven** | `[code][lua]` `FUN_1403e68f0`, `FUN_140538fd0`, `FUN_1404218a0`, `FUN_1400e2ef0`, `FUN_14053b4a0`, `FUN_1403b6de0`. |
| `0x025E` (`FUN_1403b5f80`) as sole `"CharacterCreated"` emitter & `ClassResources.lua:646` `self.xmlDoc = nil` crash on duplicate `0x025E` | **Proven** | `[code][lua]` String/event xrefs, `FUN_14011cf30`, `FUN_14012a990`, `FUN_1400f6b10`, `FUN_1400e7280`, `ClassResources.lua:67, 88, 645, 678`. |
| `0x0639 -> 0x0638 -> 0x0636` setting `unit+0xD58 = 1` and emitting C2S `0x063A ZoneChanged` on local leap caster | **Proven** | `[code]` `FUN_14057ab40`, `FUN_14057a630`, `FUN_1405d6c10`. |
| `world + 0x6D90` initialization (`0x019B` -> `FUN_1403c9f30` -> `FUN_1405e7330`, `+0x30 = 4` sentinel) & all 8 `FUN_1405c7960` callers | **Proven** | `[code][table]` `FUN_1403b5ad0`, `FUN_1403c9f30`, `FUN_1405e7330`, `FUN_1405e73e0`, `FUN_1403b9530`, `FUN_1403b9fb0`, `FUN_1405e7490`, `Class.tbl`. |
| `GCBar 2` (`DAT_140c89d90`) per-frame `FUN_1405c8ec0 -> FUN_1403c1780(world+0xA90)` icon wipe (`FUN_1405cacc0`) & `0x00AD` `world+0xAA8`/`+0xA90` wipe (`FUN_1403baba0`, `FUN_1403b7f50`) | **Proven** | `[code][table]` `FUN_14077e040`, `FUN_1405c8ec0`, `FUN_1405cacc0`, `FUN_1405c9900`, `FUN_1403b77d0`, `FUN_1403baf90`, `Spell4.tbl`, `Spell4Base.tbl`. |
| Exact `slot` numbering convention inside `ItemLocation.location == 4` (`world + 0xA90`) on retail | **Server-only** | `[unproven]` `FUN_1403c1780` and `FUN_1405c9900` scan `world + 0xA90[0..count-1]` linearly by `spell4BaseId` (`*(entry + 0x40)`), so any dense non-overlapping `0..N-1` slot assignment works identically on the client `[code]`. |
| Whether retail echoed `0x019F` back to the sender on a valid C2S `0x016F` stance change | **Server-only** | `[unproven]` `FUN_1405e7490` already updates `*(mgr + 0x30)` and `DAT_140c89d90` locally before sending `0x016F`, and `FUN_1403b9530` treats `stance_index == *(mgr + 0x30)` as an idempotent `"StanceChanged"` event; echoing `0x019F` is safe and reconciles rejected switches `[code]`. |

---

## 8. Sibling draw order: `NewControlDepth`

Which window covers which is in [window-drawing.md](window-drawing.md) §5: a window raises the drawing depth by twice its `NewControlDepth` (`+0x2a0`, which the form loader `FUN_1400f0870` reads from the attribute and clamps at 0 `[code]`), for itself and the siblings after it (`FUN_1400d0a00`).

Two captures of the real client (2026-12-21) agree with it `[capture]`:

- `NonCombatSpellbook.xml` has its `CloseButton` (2) and `Entries` (1) before `MainBG` (no depth). The close button and the list's scroll bar show over that frame.
- `MailForms.xml` has `BGArt_Frame` (1) before `BGArt_Header` and `MailLabel` (no depth). The header and title show over that frame: they come after its raise.
