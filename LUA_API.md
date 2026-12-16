# WildStar UI Lua API (reverse-engineered)

This document describes how `WildStar64.exe` hosts the Lua UI addons. It is a
reference for the `openstar-lua` crate. Addresses are virtual addresses in the
shipped 64-bit client (image base 0x140000000, `FUN_<addr>` = function start as
Ghidra names it). Facts carry their source; guesses are marked **PROVISIONAL**.

The full machine-generated list (every native table, function address, enum,
event signature, and the PreGame cross-reference) is in
[`docs/lua_api_catalogue.md`](docs/lua_api_catalogue.md). Regenerate it with
the scripts in `tools/lua_api/` (see "Regenerating" at the end).

## 1. Lua variant

| Item | Finding | Source |
|---|---|---|
| Version | Stock PUC-Rio **Lua 5.1.4** | `"$Lua: Lua 5.1.4 Copyright (C) 1994-2008 ..."` @0x140a121af; `_VERSION = "Lua 5.1"` @0x140c3a3a8 |
| State creation | Custom `luaL_newstate`: FUN_1400598c0, allocator FUN_140058040 (forwards to the engine heap FUN_14018c320), panic FUN_140058070 | FUN_1400f1a80 (CLuaState init) |
| Standard libs | `luaL_openlibs` FUN_14078b630 iterates the list @0x140b50620: base, package, table, io, os, string, **bit32**, math, debug | table @0x140b50620/0x140b50630 |
| `io` | **Removed**: its opener is a stub (`xor eax,eax; ret` @0x140001ba0), so there is no `io` global | disassembly |
| `coroutine` | **Absent**: the base opener FUN_140794fe0 does not register it; the coroutine `luaL_Reg` @0x140b50b50 has no code reference | xref scan |
| `os` | Trimmed to `clock`, `date`, `difftime`, `time` (no `execute`/`remove`/`rename`/`getenv`/`exit`/`tmpname`) | table @0x140b50dd0 |
| `bit32` | Back-ported Lua 5.2 `bit32` (12 functions: `arshift` ... ) | table @0x140b507b0 |
| `_G` | assert, collectgarbage, dofile, error, gcinfo, getfenv, getmetatable, loadfile, load, loadstring, next, pcall, print, rawequal, rawget, rawset, select, setfenv, setmetatable, tonumber, tostring, type, unpack, xpcall, plus ipairs/pairs/newproxy | table @0x140b50be0 |
| `debug` | Full 5.1 debug library (14 entries) | table @0x140b506c0 |
| `package` | Present, default `package.path` `".\?.lua;!\lua\?.lua;..."` @0x140c3a728. Addons rely on `require` for engine libs (see 2b) | table @0x140b50e20 |
| Watchdog | A count hook (`LUA_MASKCOUNT`, every 100 instructions, hook FUN_1400f45f0) raises `"Lua event handler has exceeded %d ms."` after **15000 ms**, or **2500 ms** (0x9c4) when the UI manager flag at +0x188 is set | FUN_1400f45f0 |

Not changed, as far as checked: the VM, `string`, `table`, `math`.
`dofile`/`loadfile`/`loadstring` are still present in `_G`. Whether `dofile`
and `loadfile` can reach the file system through the engine's file layer was
not checked (**PROVISIONAL**: they look like stock `fopen`-based code).

Implication for Openstar: a stock Lua 5.1 interpreter (e.g. `mlua` with
`lua51`) matches. Remove `io` and `coroutine`, trim `os`, and add a `bit32`
module.

Implemented in `crates/lua/src/stdlib.rs`, with two deliberate deviations
for memory safety (the shipped UI uses neither):
- `debug` keeps only `traceback`, `getinfo`, `getlocal` and `gethook`;
  `getregistry`, `setmetatable`, `setupvalue`, `sethook` and the rest can
  corrupt host userdata or replace the watchdog hook.
- `package` cannot load native modules: `loadlib` and the C searchers are
  removed. Lua-file `require` and `package.preload` behave as stock.

The watchdog defaults (`crates/lua/src/profiler.rs`) match the client: a
check every 100 instructions and the same error message after 15000 ms.

## 2. How natives are registered

Each UI environment owns a **CUIMgr** (0xe30 bytes, constructor FUN_1400e2ef0,
named `"ApolloMgr #%d"`). It holds the `CLuaState` at +0x180 and the
`lua_State*` at +0x190, the addon manager at +0x9c0/+0x9e0, and the event
multimap at +0xce0. All managers are listed in the global DAT_140c63650
(+0x2f8 vector, +0x300 count; +0x308/+0x310 is the addon currently running).
**Every native function first scans that list for the manager whose
`lua_State` matches its `L`.** So natives are per-environment, not per-addon.

Lua C API addresses (useful when reading decompiled natives):
`luaL_register` FUN_140057020, `luaL_newmetatable` FUN_1400569b0, `luaL_ref`
FUN_1400578c0, `luaL_unref` FUN_1400579e0, `lua_pushlstring` FUN_140058710,
`lua_createtable` FUN_140058900, `lua_call` FUN_140061d30, `lua_error`
FUN_14005ab30, `index2adr` FUN_1400580e0, `luaH_new` FUN_14005c1b0,
`luaV_settable` FUN_14005ea50, `luaC_step` FUN_14005e2c0,
`luaF_newCclosure` FUN_140060ab0. In `lua_State`, +0x10 is `top` and +0x78 is
the globals table.

Mechanisms (all confirmed in decompilation):

a. **Libraries**: `luaL_register(L, "Name", luaL_Reg[])`. This also sets
   `package.loaded.Name`, so `require "Name"` works afterwards.
b. **Lazy libraries**: `package.preload[name] = opener` via FUN_1400f2440
   (CLuaState*, name, opener). This is why addons start with
   `local X = require "X"`. 92 preload names in total.
c. **Plain globals**: FUN_1400e9c20(CUIMgr*, luaL_Reg*, count) pushes each
   function as a closure into `_G`. The array is counted, not NULL-terminated.
d. **Userdata classes**: `luaL_newmetatable("Game.X" | "Apollo.X" | "Client.X")`,
   `mt.__index = mt`, the methods are set from a `luaL_Reg`, and then a small
   static library is registered (usually `{is, new}` or `{is}`, e.g.
   `Unit.is`). Most classes define `__eq` and `__gc`.
e. **Window classes**: the 151-entry base window method table @0x140c56a80 is
   merged with the subclass table, and both go into
   `luaL_newmetatable("Apollo.<Class>")`. Every window userdata therefore has
   all base `Window` methods.
f. **Enums**: there are three shapes.
   - Inline `createtable` + `t[key] = number`.
   - FUN_1400eff50(L, _, key, int).
   - Reflection enums via FUN_1400f0490(L, _, name, desc, count), where
     `desc` is `{wchar_t* name; int value;}` with a 16-byte stride.

   FUN_1400f06f0(L, _, wide key, int) sets one field. It is used both for
   enums and to build return tables.
g. **Engine-data enums**: some constants are generated at run time from the
   engine's reflection registry, so they cannot be listed statically. Examples:
   - The `Sound.PlayUI*` constants, from the `SoundUIContext` enum
     (FUN_140121730).
   - The `AccountItemLib.CodeEnum*` tables (FUN_1404e7f60).

   **PROVISIONAL**: the values have to come from game data or a capture.

### Environments

All callers of the CUIMgr constructor:

| Environment | Setup function | Extra registration |
|---|---|---|
| Base (every env) | FUN_140119860 | `Apollo` (+ enums DragDropQueryResult, DragDropCancelReason, AddonLoadStatus), WindowLocation, ApolloCursor, ApolloTimer, Vector2, Vector3, AaRect, Quaternion, EulerAngles, Time, Sound, CColor, GenericDialog (preload), `Window` (preload, + Anchor_*/TPT_*/CodeEnumArrangeOrigin/MoveMethod), the Apollo window classes (Window, Button, EditBox, MenuBarWindow, GridWindow, ProgressBar, TreeControl, SliderBar, Spinner, ComboBox, ModelWindow, IconListBox, TabWindow, MLWindow, XmlDoc, TickerWnd, ColorPicker, MovieWindow). The constructor also adds `Menu` and `ApolloColor`. Global `GetLoadingModuleFolder` (table 0x140c57760) is registered in every environment. |
| Console | FUN_14002a3d0 | console callbacks (OnConsoleInputReturn ...) |
| ErrorScreen | FUN_140033780 | stratum ErrorScreen |
| **PreGame** | FUN_14003e2c0 (singleton DAT_140c63618), FUN_140040310 | see section 5 |
| Options | FUN_140042520 | 35 globals @0x140c567e0 (CallConfigure..DoAddonsHaveErrors), OptionsScreen lib, DemoSummary (preload), AlienFxLib, AccountItemLib; addon `ProtectedAddons\Options` |
| In-game (GameMgr) | FUN_1404218a0 | 68 globals @0x140c59af0 (Print, ...), 38 `Event_*` globals @0x140c59100 (callback FUN_140422f30), class preloads FUN_14050a3c0, lib preloads FUN_14050b520 (GameLib, ...) |
| Storefront | FUN_140434a00 | 7 globals @0x140c59360 |
| Gacha | FUN_140727a70 | 5 globals @0x140c5ebf0 |

### Catalogue summary

- 225 native function tables with 3548 entries: libraries, class methods and
  global sets. Examples: `Apollo` 70, `GameLib` 241, `Game.Unit` 276, the base
  `Window` methods 151.
- 237 enum tables with 1977 values, plus 517 loose fields.
- 689 distinct events fired from C++ with a format string. This is a lower
  bound: arguments built in registers are missed.

All of it is listed in `docs/lua_api_catalogue.md`.

## 3. Addon loading and lifecycle

1. **Discovery.** Addon folders come from `Addons.xml` (FUN_1401380c0 and
   FUN_140138940; attributes `Addon`, `Folder`, `Carbine`, `LoadOnStart`,
   `LoadCondition`, `IgnoreVersionForceLoad`, `SubLoc`, `APIVersion`). User
   addons are under `%APPDATA%\NCSOFT\WildStar\Addons`, built with path format
   `L"%s\\%s\\%s\\%s"` in FUN_1400446d0 and FUN_140135ad0. The engine adds
   built-in addons itself with FUN_1401395d0(addonMgr, folder, name, flag, 2, 0, 0).
2. **toc.xml.** Parsed by FUN_140135ad0. Root `<Addon>` has the attributes
   `APIVersion`, `Author` (default `[Unknown]`), `Version`, and
   `FrontEndScreen` (PreGame addons) / `ExternalTool` / `OptionsScreen`.
   Child elements are `<Script Name=.../>` (in file order), `<Form>` /
   `<FormXMLFile>`, `<SpriteXMLFile>` and `<ReplaceAddon>`.
3. **Run.** Each `Script` runs as a chunk in the environment's shared
   `lua_State`; there is no per-addon environment table. A script calls
   `Apollo.RegisterAddon(tAddon, bHasConfigure, strConfigureText, tDependencies)`
   (FUN_14013b140), which does `luaL_ref` on the table, creates the addon
   record (FUN_140137c20) and records dependency names. FUN_140134800 binds
   the callback names `OnLoad`, `OnRestore`, `OnSave` and
   `GetAsyncLoadStatus`, plus `OnConfigure` when bHasConfigure is set.
   `OnDependencyError` is called if a dependency is missing (FUN_140137770).
   Dependency names are matched **case-sensitively**: FUN_14013b140 looks each
   name up in the environment's addon-node tree (`env + 0x9f0`) with a plain
   UTF-16 compare (FUN_1400454d0), creates a placeholder node (FUN_140133e40)
   for a name it does not find, and links the two (FUN_140185980: the
   dependent's pending set `+0xc0`, the dependency's dependents `+0xa0`); a node
   loads once its pending set is empty (FUN_140185550). An addon failing
   removes itself from its dependents' sets and calls their
   `OnDependencyError(strDependency, strError)` (FUN_1401852b0 through
   FUN_140137770). A placeholder with no package fails with "Package not
   found" when FUN_140139ae0 walks the nodes. If `OnDependencyError` returns
   true the dependency is dropped from the pending set and the dependent
   loads once the set is empty; otherwise the dependent fails with "Error in
   <dependency>: <error>". That is how the stock Nameplates loads: it asks
   for `Tooltips` while the addon is `ToolTips`, and its `OnDependencyError`
   returns true. Openstar's loader (`runtime.rs` `load_addons`) does the same.
4. **Load all.** FUN_140139ae0 calls `OnLoad` once every script has run, in
   dependency order (**PROVISIONAL**: ordering details not traced).
   `GetAsyncLoadStatus` is polled when present. `Apollo.GetAddonInfo` exposes
   the record fields `arErrors`, `arReplacedAddons`, `bCarbine`,
   `bHasConfigure`, `bIgnoreVersion`, `bLoadOnStart`, `bRunning`, `eStatus`,
   `fCallTimePerFrame`, `fCallTimePerSecond`, `fLastModified`,
   `fLongestCall`, `fTotalTime`, `nAPIVersion`, `nMemoryUsage` and
   `nTotalCalls` (FUN_14013bd30).
5. **Forms.**
   - **XmlDoc.CreateFromFile(path)** (FUN_14012d680) resolves `path` relative
     to the running addon's folder (current addon at DAT_140c63650+0x310,
     joined with `\`). It returns nil and logs `"Asset does not exist"` if the
     file is missing.
   - **xmlDoc:RegisterCallback("OnDocLoaded", self)** (FUN_14012f270) creates
     a unique internal event name `"ADL_%d"` and registers it like an event
     handler. When the document finishes its (asynchronous) load, the engine
     fires that event, which calls `self:OnDocLoaded()`. If the document is
     already loaded, it queues the call instead (FUN_14012a290 /
     FUN_14012a180). **PROVISIONAL**: exactly which frame the callback runs on.
   - **Apollo.LoadForm(xmlDocOrFile, strFormName, parent, tHandler)**
     (FUN_14011cf30):
     - arg 1 is either an XmlDoc userdata (FUN_1400f5890) or a file-name
       string (FUN_1400f52e0).
     - arg 3 is a parent window userdata or a string (stratum/parent name),
       or nil.
     - arg 4 is the handler table (stored with `luaL_ref`).
     - Returns the new window userdata, or nil.
     - The XML event names (`<Event Name="ButtonSignal" Function="OnX"/>`)
       resolve against the handler table.
6. **Reload/diagnostics.** The console commands `pregamereloadui` and
   `pregameGetLuaErrors` exist (FUN_14003d9b0).

## 4. Event dispatch

- **Apollo.RegisterEventHandler(strEvent, strHandler, tObj)** is
  FUN_140119b60.
  - It takes a `luaL_ref` on tObj, then FUN_1400e8d60 maps the name to the
    80-entry built-in window event table PTR_DAT_140c2c4d0. Index 0 (`"UDE"`)
    means "user-defined"; ApplicationWindowSizeChanged, WindowLoad,
    ButtonSignal, ..., ModelLoaded are built-in.
  - FUN_1400eb7d0 stores (event, handler name, addon, ref) in the multimap at
    CUIMgr+0xce0.
  - `RemoveEventHandler` undoes this. Timers (`Apollo.RegisterTimerHandler`,
    `ApolloTimer.Create`) use the same mechanism.
- **C++ fires** an event with FUN_1400ea3e0(CUIMgr*, "Event", fmt, ...),
  which goes through FUN_1400ea400 (va_list form).
  1. It iterates the handlers for that name.
  2. It skips addons whose status is <= 5 (not running).
  3. It sets the current addon (used for per-addon time accounting and
     relative paths).
  4. It calls FUN_1400f3040.
- **FUN_1400f3040** gets `obj[handlerName]` from the registry reference and
  calls it as a method (`self` first). With ref -2 it calls a global function
  instead. The call goes through `pcall` (FUN_1400f2730) with error handler
  FUN_1400f3ff0. It returns "handled".
  - When `obj[handlerName]` is nil it looks up the global of that name
    instead. If that is not a function either, it returns "not handled"
    without an error (Housing's HousingList registers an
    `OnClosePanelControl` it never defines). A field holding any other
    non-function value is still called, and the call fails. **PROVISIONAL**:
    a nil field with a global function of that name calls the global; Openstar
    still reports that case as an error.
- **Format string.** There is one character per argument; after a `>` come
  the expected return values. For example, `LoginError` is `"S>b"`: the
  handler returns a bool, matching `return false` in Login.lua.
  Per-character marshallers live at CLuaState+0x28+ch*8 (FUN_1400f1b30,
  base set FUN_1400f16e0).

| Code | Type |
|---|---|
| `i` | integer |
| `b` | boolean |
| `f` | number |
| `s` | string |
| `S` | string (from UTF-16) |
| `T` | table |
| `C`, `c` | CColor |
| `2` | Vector2 |
| `v` | Vector3 |
| `q` | Quaternion |
| `E` | EulerAngles |
| `r` | AaRect |
| `A` | Client.ScreenModelActor (PreGame) |
| `W`, `K`, `X` | **PROVISIONAL**: unknown (base set) |

  Game userdata codes (`Q` Quest, `Z` Game.Guild, `m` Money, `o`/`O`
  Game.ItemData, ...) are listed in the catalogue.
- **Lua-side events.** `PreGameLib.Event_FireGenericEvent(name, ...)`
  (@0x140040e30) and the in-game `Event_FireGenericEvent` call FUN_1400e9d50.
  They dispatch any name with the Lua arguments passed through unchanged. Most
  addon-to-addon events (SelectCharacter, LoadFromCharacter, ShowDialog,
  Pregame_CharacterSelected, ...) travel this way and have no C++ source.
  Dispatch is synchronous: `FUN_1400ea400` calls each live handler in turn
  (`FUN_1400f3040`), so an event fired from a handler runs before the fire
  returns. The client has no re-entrancy guard, only its Lua stack check
  (8000 slots); `Host::fire` stops at 24 nested fires and logs a warning
  (**PROVISIONAL**, to stay within our native stack).
- **Frame events.** The UI's frame (FUN_1400e74a0) counts the frame
  (`ui + 0x30`), fires `NextFrame` (no arguments) and, every 4th frame,
  `FrameCount` (`"i"`, the count), then does the rest of its work.
  `DAT_140c3c440[...]` gates both and `DAT_140c3c480[...]` holds the period.
  Both arrays are indexed by `min(*DAT_140c63750, 1)`; the gate's two
  entries are 0 and the period's are 4. `LuaRuntime::update` fires both
  before the timers. The unit frames (`TargetFrame`) and class resources
  update on `NextFrame`.
- Some events are fired from tiny tail-call thunks, e.g.
  `AccountCurrencyChanged` at 0x140023d42/0x140426b2e/0x1404356a2. The scanner
  counts these; see `scan_lua_envs.py`.

## 5. PreGame (login, realm select, character select/create)

The setup is FUN_140040310:

1. Create the CUIMgr.
2. Add strata.
3. FUN_14003e5b0 registers the PreGame libraries.
4. Register `GetLoadingModuleFolder`.
5. Load the `Util` addon (`UI\Util`: Util.lua, Promise.lua,
   ItemWindowSubclass.lua).
6. Load each screen's addons via FUN_1401395d0(mgr, L"PreGame", name, 1, 2, 0, 0).
7. Run FUN_140139ae0 (load all), then FUN_1400e74a0.
8. Call the per-screen virtual hook (vtable+0x88), which registers that
   screen's library.

| Screen | Function | Strata | Addons | Screen library |
|---|---|---|---|---|
| Login | FUN_140036bf0 | Top, Login | Login, Credits | Login globals table @0x140c56540: OnLoginReturn ... OnIpVerifyWebsite (23 native form handlers). **PROVISIONAL**: registration site not found. Login.lua drives most of the form through these XML event names. |
| RealmSelect | FUN_140045760 | Realm, DefaultStratum | RealmSelect | `RealmSelectScreenLib` FUN_140046750: GetRealmList, GetRealmMessages, SetCurrentRealm, SelectRealm, ExitToLogin, ExitToCharacter |
| Character (select + create) | FUN_140020bc0 | Top, AccountServices, Navigation, DefaultStratum, TempBlocker | Character, CharacterSelection, AccountServices, Credits, MicroStore | FUN_140023c00: `CharacterScreenLib` (32 + enum CodeEnumGameMode), `AccountItemLib` (29), `AlienFxLib` (12), `StorefrontLib` (42, via FUN_1404f2860) |

PreGame-wide libraries (FUN_14003e5b0):

- `PreGameLib` (18 functions):
  - IsDemo, GetDemoType, SetMusic, GetTimeBasedSeed, InvokeOptions,
    GetVersionString, Event_FireGenericEvent, String_GetWeaselString,
    GetLastRealmMessages, GetRandomName, GetGameMode, GetTextTypeMaxLength,
    GetTextTypeMinLength, OnEULA, OnEULAClose, OnCredits, HideCredits,
    GetCredits.
  - Enums: CodeEnumMusic, CodeEnumGender, CodeEnumFaction, CodeEnumRace,
    CodeEnumClass, CodeEnumCreationGearSet, CodeEnumRealmPopulation,
    CodeEnumRealmPVPType, CodeEnumModelSequence, ...
  - `PreGameLib.uScene`, the `Client.ScreenModelManager` userdata for the 3D
    scene.
- Classes:
  - `Client.ScreenModelManager` (FUN_14004dcf0): AddActorByFile,
    AddActorByRaceGenderClass, GetActor, SetCameraPosition,
    SetCameraFoVNearFar, SetMap, RemoveAllActors, SetMapTimeOfDay.
  - `Client.ScreenModelActor` (FUN_140049d20, 29 methods): SetPosition,
    FollowActor, AttachToActor, Animate, SetBone, SetLook,
    SetItemsByCreationId, SetItemsByCreationGearSet, Get/SetBySliderCodes,
    SetWeaponSheath, SetDefaultSequence, SetMouseInteraction,
    SetHighlightColor, ...
  - `Apollo.ActorFixedWindow` (FUN_1400016d0).
  - Window classes `Apollo.CostumeWindow` (55 methods: character creator
    preview), `Apollo.CashWindow` and `Apollo.BinkWindow`.
- `Money` (preload, `Game.Money` userdata, 23 methods).
- `Item` (preload, `Game.ItemData` userdata, 79 methods).

### PreGame minimum API

Below is what the PreGame + Util addons actually reference (from
`tools/lua_api/scan_addon_usage.py`, cross-checked in the catalogue). This is
the first target for `openstar-lua`.

- **`require` names:** AccountItemLib, AlienFxLib, Apollo, ApolloTimer,
  CharacterScreenLib, Money, PreGameLib, Sound, StorefrontLib, Window,
  WindowLocation.
- **Apollo (12):** AddAddonErrorText, CreateTimer, GetConsoleVariable,
  GetString, LoadForm, RegisterAddon, RegisterEventHandler,
  RegisterTimerHandler, StartTimer, StopTimer, StringLength, StringToLower.
- **PreGameLib:** IsDemo, GetCredits, HideCredits, OnCredits, OnEULA,
  InvokeOptions, SetMusic, GetGameMode, GetLastRealmMessages, GetRandomName,
  GetTextTypeMax/MinLength, GetTimeBasedSeed, GetVersionString,
  Event_FireGenericEvent, String_GetWeaselString, `uScene`, and the enums
  CodeEnumAccountCurrency, CharacterCreationStart, CharacterModifyResults,
  CharacterSelectResults, Class, Faction, GameMode, Gender, ModelAttachment,
  ModelSequence, Music, PlayerPathType, Race, RealmPVPType, RealmStatus and
  UserText.
- **CharacterScreenLib (27 of 32):**
  - Navigation: ExitToLogin, ExitToRealmSelect.
  - Character management: CreateCharacter, DeleteCharacter, SelectCharacter,
    RenameCharacter.
  - Character creation data: GetCharacterCreation(+ById, IdsByValues),
    GetPlayerPaths, GetBaseCharacterSlots, IsCharacterCreationStartAllowed,
    IsCharacterName(Part)Valid.
  - Preview: ApplyCharacterToActor, ApplyCharacterToCostumeWindow.
  - Realm and account: GetRealmInfo, GetFactionRestriction,
    GetRealmTransferDestinations, RealmTransfer, GetSubscriptionExpired,
    GetGameMode, HasReceivedCharacterList, InitiatePTRCharacterCopy,
    GetFreeLevel50sRemaining, WasDisconnectedForLag.
  - The CodeEnumGameMode enum.
- **RealmSelectScreenLib (5):** GetRealmList, GetRealmMessages,
  SetCurrentRealm, SelectRealm, ExitToCharacter.
- **AccountItemLib (15 + 4 enums), StorefrontLib (14 + 4 enums), AlienFxLib
  (CanUse, IsReady, SetLocationColor).** Stubs are enough for
  login/select/create; these drive the store and account panels.
- **Small classes:** ApolloTimer.Create, ApolloColor.new, CColor.new,
  Money.new, Vector3.New/Zero, WindowLocation.new, XmlDoc.CreateFromFile,
  Window.is, Window.CodeEnumArrangeOrigin, Sound.Play plus `Sound.PlayUI*`
  constants (engine data, see 2g).
- **Methods:** 135 distinct method names used on native objects. Most are base
  Window methods (FindChild, Show, SetText, SetData, SetAnchorOffsets,
  ArrangeChildrenVert, SetSprite, SetCheck, Grid*, ...), plus ScreenModelActor
  and CostumeWindow methods and XmlDoc `RegisterCallback`/`IsLoaded`. The full
  list is in the catalogue.
- **Events.** The 52 events the PreGame addons register for, with their C++
  formats where found:
  - Login and network: LoginError `S>b`, NetworkStatus `S`, RealmListChanged,
    RealmBroadcast `Si`, QueueStatus `iib`, QueueFinished,
    SubscriptionExpired, ResolutionChanged `ii`.
  - Characters: CharacterList `iTTi`, CharacterDelete `ii`,
    CharacterSelectFail `i`, CharacterCreateFailed `i>b`, CharacterRename
    `iS`, CharacterDisabled `ib`.
  - 3D actors: AnimationFinished `Aii`, ActorClicked `Ab`,
    ActorMouseEnter/Exit `A`.
  - Account, transfer and store: TransferDestinationRealmList `T`,
    RealmTransferResult `i`, CREDDRedeemResult `i`, TrustedIPListReady,
    Character/AccountEntitlementUpdate `TSb`, PTRCharacterCopyQueued,
    AccountItemUpdate, AccountCurrencyChanged, StoreCatalogReady.
  - The built-in window event ApplicationWindowSizeChanged.
  - The rest (SelectCharacter, LoadFromCharacter, ShowDialog,
    Pregame_CharacterSelected, OpenCharacterCreateBtn, ...) are fired from
    Lua through `PreGameLib.Event_FireGenericEvent`. `KeyDown` only appears in
    a comment in Credits.lua.

Names the addons use that are **not** native: `Promise.*`, `LuaEnumState.*`
and `Item.CodeEnumItem2Family`, which Util defines in Lua.

## Implementation status in `openstar-lua`

| Area | Status |
|---|---|
| Lua state, library set, watchdog | Done (`stdlib.rs`, `profiler.rs`); deviations in section 1 |
| Registration (`luaL_register` / `package.preload`) | Done (`ApiModule::preload`) |
| toc.xml, script loading, `RegisterAddon`, `OnLoad` in dependency order, `OnDependencyError` (a true result loads the addon anyway), `GetAsyncLoadStatus` polling | Done (`addon.rs`, `runtime.rs`); ordering details **PROVISIONAL** |
| Event multimap, dispatch to running addons under a caught error, global handlers, `RemoveEventHandler` | Done (`host.rs`) |
| Named timers and `ApolloTimer` (start on creation) | Done; timer callbacks get no arguments (**PROVISIONAL**). `ApolloTimer` follows the client: `Create(period, repeat, fn, target)` (`FUN_1401335b0`, `FUN_140132d40`) and `Set(period, repeat, catch_up)` (`FUN_140133810`) take a non-boolean flag as true, keep the period in whole milliseconds and start the timer; `Set` keeps the callback; `Start` (`FUN_140133080`) leaves a running timer alone; a late repeating timer with catch-up (the default) fires once per period it missed, one without starts its next period afresh (`FUN_1401330e0`) |
| `Apollo`: addon/event/timer/console-variable/string/key-state functions, `GetAddonInfo`, `GetAddon` (`FUN_14011a720`: the first table the named addon registered, else nil), `RegisterWindowSubclass` / `IsWindowSubclassRegistered` (see window subclasses below), `SetGlobalAnchor`, `FormatNumber`, enums | Done (`apollo.rs`). `FormatNumber(value, nDigits, bGroup)` (`FUN_14011f4f0` -> `FUN_14034c610` / `FUN_14034c240`): `%.*lf` through `GetNumberFormatW` with `nDigits` decimals and grouping only for a truthy `bGroup`; a non-number gives ""; **PROVISIONAL**: en-US separators stand in for the client's locale. `SetGlobalAnchor(name, x, y, bUpdate)` (`FUN_14011f020` -> `FUN_14014e400`) adds a named anchor or, when the flag is true (a non-boolean is true), moves an existing one; the host reads them with `LuaRuntime::global_anchor`; nothing draws from them yet |
| `ApolloColor` | Done (`color.rs`); named colours resolve through the UI colour table (`ApolloColors.xml` + the built-in names) |
| `PreGameLib`: `Event_FireGenericEvent`, `IsDemo`, `GetGameMode`, all enums, `GetVersionString`, `GetTimeBasedSeed`, `String_GetWeaselString`, `GetLastRealmMessages`, `SetMusic`/`InvokeOptions`/`OnEULA`/`OnCredits` (queued as requests for the client) | Done (`pregame.rs`); `uScene` is a logging stub (no 3D bindings yet) |
| `GameLib` (preloaded, `FUN_140709460`): `GetPlayerUnit`, `GetControlledUnit`, `IsControlledUnit`, `GetTargetUnit`, `SetTargetUnit` (queues 0x0185 for the host), `GetUnitById`, `GetPlayerLevel`, `GetPlayerCurrency` (`0x1406f7b60`), `GetPlayerDeathState`, `IsCharacterLoaded`, `GetPlayerCharacterName`, `GetRealmName`, `GetCurrentWorldId`, `GetGameTime`, `GetTickCount`, `GetGameMode`, and every constant `FUN_140709460` sets (from the catalogue, `catalog.rs`) | Done (`gamelib.rs`), each from its binding (`0x1406f6560` ...); session facts come from the host through `GameInfo`. PROVISIONAL: `GetTickCount` counts from when the library was built; `GetPlayerCurrency` of war coins is 0 (the group entry it reads is not modelled). Not yet: key bindings, zones and maps, tutorials and the other ~225 functions (they raise "not implemented" errors). `MapZone` is filled from the map zones' rows at runtime and stays empty; `CodeEnumPetStance`, also set in a loop, is read by luaregs |
| `Apollo.LoadForm`, `XmlDoc`, `WindowLocation`, `Window` (all 151 base methods), Button, EditBox, MLWindow, Grid, ProgressBar and SliderBar methods; the `Apollo` window functions (`GetScreenSize`, `FindWindowByName`, `GetStrata`, `GetTextWidth`, ...) | Done (`window.rs`, over the `openstar-ui` window tree); other catalogue methods are logged no-ops; see "Window system" below |
| `Vector3`, `CColor` | Done in Lua over tables (`vector.rs`, `ccolor.rs`); **PROVISIONAL** semantics |
| `CharacterScreenLib`, `AccountItemLib`, `StorefrontLib`, `AlienFxLib`, `Sound` | Stand-ins in the client (`crates/client/src/charscreen.rs`): enough for Character/CharacterSelection to list, select and enter; store/entitlement data are defaults |
| `Unit` class: handles (`LuaRuntime::unit`) over the client's `Units`, nil once the unit is gone; `IsValid`, `__eq`, `GetLevel`, `IsHeroismUnlocked` and the ~90 stat getters (`GetCritChance`, `...Rating`, `...RatingPercent`, mitigations, power, PvP, shields, focus, CC) | Done (`unit.rs`, `unit_stats.rs`) over `openstar-rules`, transcribed from the bindings' decompilation (`spec/rules/combat-formulas.md` §2.1). Vitals (`GetHealth`, `GetMaxHealth`, `GetShieldCapacity[Max]`, `GetAbsorptionValue` / `Max`, `GetHealingAbsorptionValue`, `GetFocus`, `GetMaxFocus`, `GetInterruptArmorValue` / `Max`, `IsInCombat`, `IsDead`) are done from their bindings (`0x14064a4e0` ...). Class resources (`GetResource`, `GetMaxResource`, `GetMinResource`, `0x14064fdb0` / `0x140650300` / `0x140650480`) are done. Creatures' properties are synthesized from the creature tables when they register (`openstar-rules::creature`). `Units::apply` (`unit_sync.rs`) keeps the store in step with 0x0262, 0x0355, 0x093A, 0x0937, 0x092F, 0x0938, 0x0935, 0x093D, 0x089A, 0x088C and 0x093C; the headless client feeds it (`units` command) and attaches it to the in-game Lua state. Casts (`cast.rs`): the spell messages 0x07FF, 0x07FD, 0x07FC, 0x07F4, 0x07F9, 0x07FA, 0x07FE, 0x0818, 0x0811, 0x0810, 0x0813, 0x07F5, 0x07F8, 0x07F6 and 0x07FB keep casts, the caster's cast bar and target nodes, and queue `CombatEvent`s (damage, misses, refusals; `combat` command); `IsCasting`, `GetCastDuration`, `GetCastElapsed`, `GetCastTotalPercent` and `ShouldShowCastBar` (`FUN_140469530`: a cast bar type and time left) are done, with `GetCastBarType` (`FUN_140656440`: the spell's cast bar type, 0 without a cast; PROVISIONAL: the no-cast `world + 0x1ad0` case reads 0) and `GetCastName` (`FUN_140654400`: PROVISIONAL, the spell's name text; "" without a cast). Abilities (`ability.rs`): 0x025E / 0x0111 location-4 records, 0x014A, 0x01A0, 0x017B and 0x0175 keep the ability list (`world + 0xA90`) and the Ability Book tiers (`world + 0xAA8`); `Units::request_cast` builds 0x009A CastAbilitySlot (binding the server's 0x07FD to it) and `ability_button` 0x04DB AbilityButton, which the headless `cast` / `press` commands send. Combat state (`combat_state.rs`): 0x093E / 0x0183 / 0x0936 tagging, 0x093F / 0x0940 health limits, 0x087F / 0x0880 crowd control (active once the causing effect has also arrived), 0x0908 / 0x090A / 0x0909 targets, aggro and the target's threat list, and 0x0804 / 0x080E the local player's cooldowns; `IsTagged`, `IsTaggedByMe`, `GetHealthCeiling`, `GetHealthFloor`, `IsInCCState`, `GetCCStateTimeRemaining`, `GetTarget`, `GetTargetOfTarget` are done, and so are `GetAlternateTarget` / `SetAlternateTarget` (`0x140652ce0` / `0x140652d00`: the local player's focus target, `world + 0x6400`, whatever unit they are called on; setting it from a known unit fires `AlternateTargetUnitChanged` (`"U"`) when it changes, and anything not a known unit clears it), and `Units::cooldown_remaining_ms` / `cooldown_time_ms` back `Spell:GetCooldownRemaining` / `GetCooldownTime`. Death (`death.rs`, `spec/rules/death-and-resurrection.md`): 0x01B3 / 0x01AB / 0x015B / 0x0555 keep the local player's death state (`world + 0x1b48..0x1b88`), which `Units::death_state` reads as `GameLib.GetPlayerDeathState` does (`FUN_14050e830`), which `GameLib.GetPlayerDeathState` returns; 0x088C applies the revive health; `Unit:Resurrect` (`FUN_140659070`) is done and queues 0x015A for the host (`Units::drain_requests`), and the headless `death` / `resurrect` commands use it. Buffs (`buff.rs`, `openstar-rules::buff`, `spec/rules/spell-effects.md` §4): attaching a target node (0x07F4 / 0x0818, `FUN_140717990`) gives the unit a buff entry unless `Spell4.uiFlags` hides it, or joins the entry of the same spell and caster; 0x0810 / 0x0813 change its count, 0x0812 restarts its timer, and a node that goes (0x0811, a stopped or finished cast) leaves it; `Unit:GetBuffs` (`FUN_1406538a0`) is done, and the buff events reach the headless `combat` log. PROVISIONAL: the spell object's `+0x50` in the "no duration" gate is taken as `Spell4.spellDuration`; `strTooltip` is unformatted; 0x080F and 0x0819 are not applied. Name, faction, `GetCastName` and the rest are not started |
| `Unit` class, the player's items: `GetInventoryItems` (`FUN_14065ccd0`), `GetEquippedItems` (`FUN_14065c780`) | Done (`item.rs`): for the local player, `{ itemInBag = Game.ItemData }` per occupied inventory slot (location 1, world `+0xb8`, `FUN_1403d6710`) in slot order, and the equipped `Game.ItemData`s (location 0, world `+0xa0`) as a plain list; empty for any other unit |
| `GameLib.GetTotalInventorySlots` (`FUN_1406d69a0`) | Done (`item.rs` `active_slots`): the inventory's active slots (`world + 0xc4`), 16 plus the bag slots (`Item2.maxStackCount` of a flag-0x100 kind) of the bags in equipped slots 17..20 (`FUN_1403d2e10`, `spec/protocol/_BANK.md` §3.1). PROVISIONAL: the client takes a BagWindow argument's location (`wnd + 0x44c`) instead; BagWindows are not modelled, so any argument reads as none, and the shared realm bank's size (entitlements 74 / 75) is not kept |
| `GameLib.GetEmptyInventorySlots` (`FUN_1406d6a40`) | Done (`item.rs` `empty_slots`): the active slots of the same container `GetTotalInventorySlots` counts that hold no item. PROVISIONAL: the BagWindow argument is read as none, so the inventory |
| `GameLib.DoAnyItemsBeginQuest` (`FUN_1406d6f10` -> `FUN_1406d2cb0`) | Done (`item.rs` `any_item_begins_quest`): true when an inventory item's kinds have flag 0x200 and its `quest2IdActivation` (`item2 + 0x1b0`) names a `Quest2.tbl` quest (`FUN_1405a8a40`) that is not in the active quests (`FUN_140552f50`, `mgr + 0x08`; a completed quest still counts). PROVISIONAL: the quest registry is taken to hold every row; the BagWindow argument is read as none, as for `GetTotalInventorySlots` |
| `Unit` library (preloaded, `FUN_1406481d0`): `is` (`FUN_140662410`), `GetVitalTable` (`FUN_140660680`: `{ [Vital.ID] = { strName } }` from `Vital.tbl` `localizedTextIdDisplayText`) and the 21 enums (`CodeEnumDisposition`, `CodeEnumCCState`, `CodeEnumRank`, `CodeEnumProperties`, ...); `PathMission` (`FUN_140679e50`: `is`, `PathMissionDisplayType`) and `P2PTrading` (`FUN_14074be90`) as with no trade open (`IsTrading`, `GetTradeItems`, `GetMyTradeMoney`, `GetPartnerTradeMoney`, `IsPartnerCommitted`, `AmICommitted`, `GetMinimumTradeLevel`); `Apollo.RegisterSlashCommand` (`FUN_14011abd0`: a handler of `SlashCmd_<command>`) | Done for `Unit` (`unit_lib.rs`); the looped enums read from their arrays in the binary (`0x140c33250` ...). `PathMission` / `P2PTrading` partial (`trading.rs`): `PathMission.is` recognises `path_episode`'s `Game.PathMission` objects; the trade actions and `CanInitiateTrade` are not provided. PROVISIONAL: `GetVitalTable` does not name vitals from the player's class resources, nor the game-mode special case; `GetMinimumTradeLevel` is 1. Nothing types slash commands yet. With these, `TargetFrame` loads; its `OnDocumentReady` stops at `GameLib.GetKeyBinding` (`0x1406f4cd0`: the input manager at `world + 0x7588`, else text 63 "Error !"), which needs the key bindings |
| `Spell` library (preloaded, `FUN_1405e8230`): `is` (`FUN_1405e8070`), `ShowFloater` (`FUN_1405e9470`: fires `GenericFloater` "US" with argument 2's unit, nil unless known, and argument 4's text) and the 11 enums (`CodeEnumCastResult`, `CodeEnumSpellEffectType`, `CombatMessageType`, `CodeEnumCastMethod`, ...) | Done (`spell_lib.rs`); the looped enums read from their arrays in the binary (`0x140c2f290` ...). `CodeEnumCastMethod.Multiphase` is 8 (`0x1405e8a3f`); the generated catalogue's 7 is a misread. With it, `CombatLog` stops next at `require "ChatSystemLib"` and `FloatText` at `require "CombatFloater"` |
| `CombatFloater` library (preloaded, `FUN_140752690`): `ShowTextFloater` (`FUN_140750ce0`), `HideTextFloater` (`FUN_140751f40`), `ShowParticleEffect` (`FUN_140751fa0`), `AddDigitSpriteSet` (`FUN_1407523f0`), `AddTextBGSprite` (`FUN_140752460`), `SetMaxFloaterCount` / `SetMaxFloaterPerUnitCount` (`FUN_140752650` / `FUN_140752670`) and the 6 enums | Partial (`combat_floater.rs`). The option tables are read key by key as the client reads them (frames: `FUN_140750220`), and the requests are queued in `Floaters`; nothing draws them yet. `ShowTextFloater` returns nil for an unknown unit, otherwise a light userdata handle; a number text is formatted `%d` / `(%d)` / `%d (%d)` with argument 3. `ShowParticleEffect` picks a model from the table at `0x140b4bc10` and falls back to the player. Limits start at 500 and 5. **PROVISIONAL**: `AddTextBGSprite` does not check the sprite is loaded (the client returns -1 then), and the keyframes the client builds from the fade durations are not built. Not yet: `TestTextFloater` (`FUN_140752500`: fires `DamageOrHealingDone` at units passing two unidentified checks) |
| `DialogSys` library (preloaded, `FUN_14050f270`): `GetState`, `GetResponses` (`FUN_14050f630`), `End` (`FUN_14050f770`), `GetViewableQuest` (`FUN_14050f800`), `GetCommCreatureId`, `GetNPC`, `GetResponseText` (`FUN_14050fa10`), `IsItemQuestGiver` (`FUN_14050fa60`) and the nine `DialogState_*` constants, set on the library itself | Partial (`dialog.rs`), over the dialog state in `Units` (`DAT_140c7dc60`). `End` and 0x0358 DialogEnd reset it and fire `Dialog_Close`. No dialog opens yet: the client builds the responses itself on 0x0357 DialogStart (`FUN_1405546b0`, from quests and services), which is not built, so the state stays `Inactive` and the getters return what the client returns then (mostly no values). **PROVISIONAL**: `IsItemQuestGiver` reads false (the unit flag at `+0x28` is not kept); no interaction is tracked, so `End` never sends 0x07EA `{0, 0x65}`. Not yet: `GetNPCText` (`FUN_14050f8f0`) |
| `Quest` library (preloaded, `FUN_1406625d0`, which also registers the `Game.Quest` metatable): `is` (`FUN_14066a2a0`), `GetActiveQuest` (`FUN_140664840`), `GetCallbackList` (`FUN_140664880`), the `Quest2RewardType_*`, `QuestState_*` and `kQuest*` constants on the library itself and the `QuestRepeatPeriod` enum (array at `0x140c2e630`) | Partial (`quest.rs`). No active quest or callback map is kept, so `GetActiveQuest` returns nil and `GetCallbackList` an empty table, as the client does with none. `LuaQuest` is the `Game.Quest` handle (a `Quest2` id), which `Episode:GetAllQuests` hands out. The other `Game.Quest` methods raise errors naming their client function |
| `Game.Quest` getters: `GetState` (`FUN_140663320`), `IsKnown` (`FUN_140664200`), `IsInLog` (`FUN_1406650d0`), `IsIgnored` (`FUN_140664290`), `IsTracked` (`FUN_140664370`), `ShouldHideFromQuestLog` (`FUN_14066a250`), `GetConLevel` (`FUN_140665b00`), `GetTitle` (`FUN_140663470`), `GetSummary` (`FUN_1406636b0`), `GetEpisode` (`FUN_140668e70`), `IsOptionalForEpisode` (`FUN_140668ed0`), `GetCategory` (`FUN_140668ff0`) | Done (`quest.rs`, `quest_log.rs`): the state (`FUN_1405fbc40`), known for any state, in the log for 1, 2 and 4, ignored when the inactive map holds 7 (`FUN_14054f410`), tracked from the active entry's bit 0x2 (`FUN_14054f480`), `Quest2.flags` 0x800000, `conLevel`, the title with "[PvP] " (text `0xb8529`) for `type` 3, the `localizedTextIdText` text (**PROVISIONAL**: unformatted; `FUN_14054f9e0` passes the player, target and objectives), the lowest-ID episode, the `EpisodeQuest` row's flag 0x1, and `questCategoryId` (1 for 0) as a `Game.QuestCategory` when the row exists |
| `Game.Quest` row and inactive getters: `GetMinLevel` (`FUN_140665b70`), `GetType` (`FUN_1406682f0`), `GetSubType` (`FUN_140668360`), `GetRepeatPeriod` (`FUN_140669fe0`), `IsContract` (`FUN_140669ea0`), `IsPvPQuest` (`FUN_14066a200`), `IsBreadcrumb` (`FUN_140669f40`), `IsMentioned` (`FUN_140664300`), `IsInactive` (`FUN_140664560`), `CanAbandon` (`FUN_140665060`), `GetContactInfo` (`FUN_140663eb0`) | Done (`quest.rs`): `preq_level`, `type`, `quest2SubTypeId`, `questRepeatPeriodEnum`, `flags` 0x80000, `type` 3 and 6; an inactive entry other than 7 (`FUN_14054f3a0`), any inactive entry (`FUN_140552fd0`); in the log unless not Botched with `flags` 0x4000, or Achieved with 0x8000 (`FUN_140552930`). `GetContactInfo` is nil: **PROVISIONAL**, the player's communicator contacts (`player + 0x118`) are not kept. The other `Game.Quest` methods raise errors naming their client function |
| `Game.Quest` texts: `GetCompletedSummary` (`FUN_140663840`), `GetMoreInfoText` (`FUN_1406639f0`), `GetCompletionObjectiveText` (`FUN_140663db0`), `GetCompletionObjectiveShortText` (`FUN_140663cb0`) | Done (`quest.rs`): `localizedTextIdCompletedSummary`; with an active entry or Completed, the `MoreInfoSay` / `MoreInfoText` pairs as `{strSay, strResponse}` up to the first with an empty text (`FUN_140550680`); `localizedTextIdCompletionOverride` / `localizedTextIdCompletedObjectiveShort` (`FUN_140550860`). **PROVISIONAL**: unformatted, and without the override the client formats text 0x4c3 with the quest's first receiver contact, which is not kept, so this is empty |
| `Game.Quest:GetRewardData` (`FUN_140665c80`) | Done (`quest.rs`): `{arRewardChoices, arFixedRewards}` from `Quest2Reward.tbl`. The choices are those `FUN_140551c60` offers (not items, flag 0x2, or an item whose `classRequired` / `raceRequired` mask holds the player's class / race), or the first choice when none is. The fixed list starts with the money (`reward_cashOverride`, else `pow(conLevel, GameFormula[0x212].datafloat0) * Quest2Difficulty.cashRewardMultiplier + 0.5`, `FUN_1405542b0`) and ends with the reputation rows summed by faction (`Faction2.flags` 0x1 left out). **PROVISIONAL**: the item proficiency check passes (the player's mask from 0x025E is not kept). Tradeskill (4, 5) and unlock (8, 9) rewards are left out, as the client does without the tradeskill manager and unlock table. Type 10, the zone's bonus account currencies and the quest's own reputation are not built |
| `Game.Quest:CalcRewardXP` (`FUN_140665a90` -> `FUN_1405534b0`) | Done (`quest_log.rs`): the quest's `conLevel` minus the player's level (scaled, else base), clamped to `LevelDifferentialAttribute.tbl`'s least and greatest `levelDifferentialValue` (`DAT_140c65a10`, `FUN_1404ccce0`), picks a row by value (ID 1 if none) and its `questXpMultiplier` by ID. The XP is `reward_xpOverride` if set, else `XpPerLevel.baseQuestXpPerLevel[conLevel] * Quest2Difficulty.xpMultiplier * questXpMultiplier` truncated, and 0 if any of those rows is missing |
| `Game.Quest:GetSpell` (`FUN_140668cc0`), `CanShare` (`FUN_140668470`) | Done (`quest_log.rs`, `quest.rs`): 0x0176 ContextSpellShortcut's shortcuts are kept (`world + 0x1480`). `GetSpell(nObjective)` gives the shortcut of the quest objective in that slot, or `GetSpell()` the quest's own, as a `Game.Spell`, nil while the quest is Achieved (the quest's own only without `Quest2.flags` 0x2000). `CanShare`: in a primary group, `questShareEnum` set and the quest Accepted, Achieved or Completed. **PROVISIONAL**: 0x0176 fires none of its events (`AddSpellShortcut`, the owner refresh), and the list is not cleared on 0x00AD |
| `PlayerPathLib` (preloaded, `FUN_1406f1490`) over the path manager (`DAT_140c65970`, `spec/rules/paths.md` §1.1): `GetPlayerPathType` (`0x1406f0740`), `GetPathXP` (`FUN_1406edea0`), `GetPathLevel` (`FUN_1406eddd0`), `GetPathXPAtLevel` (`FUN_1406edf70`: `PathLevel.tbl` `pathXP` of the path's row `nLevel - 1` through `FUN_140491cf0`, 0 past the rows, 1 without a manager), `IsPathUnlocked` (`FUN_1406f1430`); `Unit:GetPlayerPathType` (`FUN_140658f70`) | Partial (`path.rs`). `Units::apply` keeps the manager from 0x06BC PathInitialization (`FUN_14056e070`: levels from `PathLevel.tbl` by `FUN_140491d60`'s search, then `PlayerPathRefresh`), 0x01AA PathXp (`FUN_14056e610`: `UpdatePathXp`, `PathLevelUp`), 0x06BE PathUnlockResult, 0x06B3 PathChangeResult and 0x06B4 PathRefresh, and a unit's path from 0x08B8 (`unit + 0x3700`, read only for players). Checked live: the test character's Scientist path and its unit's path both arrive. The event texts (0x26a7a `+$c(XP) Path XP`, 0x26a7c `Path Level $c(level)`) are formatted with their variable (`pregame::weasel_named`). PROVISIONAL: `PathLevelUp` is not gated on `world + 0x6490`. Not yet: the per-path mission state beyond the episodes', caps and costs |
| `PlayerPathLib.GetPathStatuses` (`FUN_1406f0b30`) | Done (`path.rs`): `{ tPaths = { [0..3] = { bUnlocked, bActive } }, fCooldownRemaining, monCooldownBypassCost }` from the manager's unlocked mask and active path, the swap cooldown left (`FUN_140527540`: GameFormula 2366 `dataint0` less the whole seconds since `mgr + 0x30`, 0 once passed) and a `Game.Money` of GameFormula 2366 `dataint01` Service Tokens (account currency 9); nil without a manager. **PROVISIONAL**: `+0x30` (0x06BC's offset from the wall clock on arrival) is measured on the client clock, and the second manager the client needs (`DAT_140c65968`) is taken to exist with the path manager |
| `PlayerPathLib.ScientistHasScanBot` (`FUN_1406ef240`) | Done (`path.rs`): with a local player whose active path is Scientist, whether the scanbot is out (`mgr + 0xc0`); nothing otherwise. 0x0669 ScanBotState (`FUN_1406120b0`, Scientist only) sets it and the cooldown's end (`+0xc4`) and fires `PlayerPathScientistScanBotDeployed`, or `...Despawned` and `...Cooldown(fSeconds)` |
| `Game.PathEpisode:GetNumCompleted` (`FUN_140679960` -> `FUN_1404a1aa0`) | Done (`path_episode.rs`): the held episode's mission records that are complete (vtable `+0x38`), optional missions included (the third argument 1 skips the `PathMission.tbl` flag 0x40 filter); 0 without a manager, player, static episode or the episode held (`mgr + 0x40`) |
| `PlayerPathLib.GetCurrentEpisode` (`FUN_1406eda40`), `PlayerPathLib.GetEpisodes` (`FUN_1406edaa0`), `PathEpisode.is` (`FUN_1406783d0`), `PathMission.is` (`FUN_140678650`), and the `Game.PathEpisode` / `Game.PathMission` objects (`spec/rules/paths.md` §1.5) | Partial (`path_episode.rs`). `Units::apply` keeps 0x06B5's episode snapshots (mission records) and 0x06BF's current episode, with their `PlayerPathRefresh` events, and 0x06B4 clears them. The static episodes and missions come from `PathEpisode.tbl` / `PathMission.tbl`. Episode: `__eq`, `GetName`, `GetWorldZone`, `GetPathType`, `GetMissions` (filtered by path unlock and the player's 0x0262 `initial_faction_id`). Mission: `__eq`, `GetId`, `GetName`, `GetType`, `GetDisplayType`, `GetEpisode`, `GetMissionState`, `IsComplete`, `IsStarted`, `GetMapIcon`. `GetEpisodes` lists the path's held episodes that are current or have a mission in state 2 or more. Checked live: "Levian Bay Research" (Scientist, Levian Bay) with 3 missions in state 3, and `GetEpisodes()` returns just that episode. With this, MiniMap moves on to `QuestLib.GetTrackedEpisodes`. `PathMission:GetSummary` (`FUN_14067b9c0`) is `localizedTextIdSummary` with `target` bound to the player's name once the mission shows, else ""; `GetUnlockString` (`FUN_14067c550`) is `localizedTextIdUnlock` the same way, with no variable bound by name (PROVISIONAL: the summaries' `$(creature=N)` and `$?f/...` variables are not expanded). Errors where the client reads what is not kept: missions with a prerequisite in `GetMissions`, the state of types 0 and 18, and every other method. PROVISIONAL: episode membership by `pathEpisodeId`; 0x06BF's mission activation and `PlayerPathMissionActivate` are not done. `Game.PathMission:GetNumCompleted` (`FUN_14067c370` -> `FUN_14056d0d0`): 0 until the mission shows (state 2 or more), then by type the record's progress (`+0x1c`, vtable `+0x40`) or its set bits (vtable `+0x48`), with `PathSoldierActivate.tbl` (`soldierActivateModeEnum`), `PathScientistCreatureInfo.tbl` (a percentage of `checklistCount`, 100 once complete) and `PathExplorerActivate.tbl` for the types that read them; types 0x10 and 0x12 raise an error naming the function (they need the scientist experimentation manager and the `PEMP` component); `GetSubType` (`FUN_14067bd30`): -1 until the mission shows, then a holdout's `PathSoldierEvent.pathSoldierEventType` (the soldier event manager's object per row, `FUN_140616f80`), a scan's `PathScientistCreatureInfo.scientistCreatureTypeEnum` (types 2, 0xe), a demolition or rescue's `soldierActivateModeEnum` (5, 6), else -1; `GetNumNeeded` (`FUN_14067c3f0` -> `FUN_14056d330`): 0 until the mission shows, then 100 for types 2, 0xe and 0x10, the objective row's `count` (4-7, 0x11), `collectQuantity` (0x12) or `missionCount` (0x13 through the settler hub manager, **PROVISIONAL**: every `PathSettlerHub` row; 0x15), its non-empty checklist / objective / slot texts (0x14, 0x17, 0x19), its nonzero sheriff quests (0x1a), else 0; types 3, 0xd, 0xf, 0x18 and 0x1b raise an error naming the function (the explorer node and scavenger managers at `DAT_140c65978`, the datacube counts at `DAT_140c659b0`); `GetDistance` (`FUN_14067c090`): `FLT_MAX` until the mission shows (state 2 or more) or once complete, else the distance from the player (`set_player_position`) to the nearest of its `WorldLocation2.tbl` locations (`FUN_14056c320`) less that location's radius, `FLT_MAX` without one. The locations by type: all four `worldLocation2Id`s for 8-0xb, 0x11, 0x13, 0x16 and 0x1a, for a revealed scan (2, 0xe) and an unstarted scavenger hunt (0xd); the first or the last three by record state bit 0 (4-7) or the holdout's state (0); the open slots of `PathScientistFieldStudy` (0x14) and `PathScientistSpecimenSurvey` (0x17), the nearest open `PathSettlerMayor` slot (0x19); each kept only in the current world (`GameInfo::world_id`) and phase. Errors for types 3, 0xc, 0xd (started), 0xf, 0x10, 0x12, 0x15, 0x18 and 0x1b (explorer, datacube, power map and settler managers) and for any nonzero `questDirectionId` (`FUN_14056cff0`). PROVISIONAL: the phase mask is the world's initial 1 (0x0171 is not applied) and another world's locations are never shown; `GetMapRegions` (`FUN_14067cfd0`): an empty table with no record, before the mission shows, for type 3 or once complete; else, for each of its locations (`FUN_14056c320` with its last argument 0: as `GetDistance`, except a mayor gives every open slot) in this world, `{ tHexes, tIndicator }` with the hexes within the location's radius (`map_zone::hexes_within`, `spec/rules/map-zones.md` §2.1) as `{ x, y }` tables (PROVISIONAL: the client's `Vector2` is userdata) and the position as a `Vector3`; the same types error; `GetSoldierHoldout` (`FUN_140680e30`): nil without a record or for a mission other than a holdout (type 0); a holdout's state raises an error, and so would its `SoldierEvent` object. Every other `Game.PathMission` method the client registers raises an error naming its function. With these PathTracker runs |
| `QuestLib.GetTrackedEpisodes` (`FUN_14074a270`), `QuestLib.IsInitialized` (`0x140749de0`: `mgr + 0x94`, set once 0x035F has been handled), `QuestLib.GetMaxCount` (`FUN_14074a700`: `GameFormula` 655 `dataint0`, 40 without the row), `QuestLib.GetCount` (`FUN_14074a670` -> `FUN_1405fc680`: the active quests with a `Quest2` row that are not contracts, `flags` 0x80000), `Episode.is` (`FUN_14072d160`) and the `Game.Episode` object (`spec/rules/quests.md` §4.1) | Partial (`quest_log.rs`). `Units::apply` keeps the quest log from 0x035F QuestInit and 0x035C QuestState: the active quests (state, flag word, 10 s accept deadline), the inactive states and the completed set, with `QuestInit` fired. The episodes come from `Episode.tbl` / `EpisodeQuest.tbl` (quests no row links go to episode 1); each state set recomputes the quest's episodes from `Quest2.questCategoryId`, `QuestObjective.flags` and `EpisodeQuest.flags`, fires `EpisodeStateChanged` and keeps the active episodes in the order they became active. `GetTrackedEpisodes` lists those with a tracked, just-accepted or botched quest that is not a contract. Episode: `__eq`, `GetId`, `GetState`; the other methods raise errors. Checked live: the test character's log has no active quests, so the list is empty. With this, MiniMap moves on to `MatchMakingLib.IsQueuedForMatching`, and QuestTracker loads without errors (`IsInitialized` is true live). Errors: the distance sort (a truthy argument with episodes to list). PROVISIONAL: 0x035C fires no `QuestStateChanged`; 0x0361's objective progress, the callback map and the periodic quest groups are not kept |
| `QuestLib.GetKnownCategories` (`FUN_14074a7e0`), `QuestCategory.is` (`FUN_14069f000`) and the `Game.QuestCategory` object: `__eq`, `GetId`, `GetTitle`, `GetCategoryType`, `GetEpisodes` (`FUN_14069ef50` ...) | Done (`quest_log.rs`). The categories (`QuestCategory.tbl`) with an episode whose state for the category is not 0 and which holds a stated, non-contract quest of the category (`FUN_14077d8b0`, episode vtable `+0xc8` / `+0xa0`). PROVISIONAL: derived when asked rather than kept on each category state change, and listed by ID rather than in the client's hash order |
| `QuestLib.GetAllEpisodes` (`FUN_140749e70`) | Done (`quest_log.rs`). The state-2, state-1 and (with `bShowCompleted`) state-3 episode lists, then (with the second argument) the state-0 list's episodes with a quest hub for the player's faction; the state-0 list keeps every episode not yet through state 0 (`FUN_140724340`), so an episode can be listed twice. PROVISIONAL: the faction is the player's initial faction |
| `Episode:IsWorldStory` / `IsZoneStory` / `IsRegionalStory` (`FUN_14072ec40` / `FUN_14072eca0` / `FUN_14072ed00`) | Done (`quest_log.rs`): `Episode.tbl` `flags` bit 0x20 / 0x40 / 0x80 (vtable `+0x68..+0x78`); false for anything but an episode |
| `Episode:GetAllQuests([category])` (`FUN_14072ea40`) | Done (`quest_log.rs`): the episode's quests in list order with a state, not contracts, in the category (a number or numeric string; any otherwise) (vtable `+0xa0`, `FUN_140788910`), less abandoned ones whose `Quest2.flags` lack 0x4, as `Game.Quest` |
| `Episode:GetConLevel` (`FUN_14072d9f0`) | Done (`quest_log.rs`): the episode's con level (`CEpisode + 0x14`, vtable `+0x18`), which `FUN_140787bd0` sets while `FUN_140723ce0` links the `EpisodeQuest.tbl` rows whose episode and quest exist: the first quest's `Quest2.tbl` `conLevel`, then the lowest (a 0 so far is replaced by the next); nothing for anything but an episode |
| `Episode:GetColoredDifficulty` (`FUN_14072da50`) | Done (`quest_log.rs`): the level differential table's lookup (`DAT_140c65a10` vtable `+0x10`, `0x1404cd1b0`) of the player's level (`unit + 0x3c`, else `+0x38`) against the con level: `con - level` clamped to the least and greatest `levelDifferentialValue`, the `LevelDifferentialAttribute.tbl` row ID with that value, 1 when none has it; nil without a player |
| `Episode:GetHub` (`FUN_14072ed60`) and `Game.QuestHub`: `GetName` (`FUN_140741750`), `GetSubZoneName` (`FUN_140741a40`), `GetWorldZoneName` (`FUN_140741800`), `GetWorldZoneId` (`FUN_140741940`), `GetLocation` (`FUN_140741c40`), `__eq` (`FUN_140741360`) | Done (`quest_log.rs`): the episode's hub for the player's faction (vtable `+0x80`: `questHubIdDominion` for 166, `questHubIdExile` for 167) as a `Game.QuestHub` when `QuestHub.tbl` has the row, else nil. The hub reads its `localizedTextIdName`, its `WorldLocation2` row's `worldZoneId` zone (sub zone) and the root of that zone's `parentZoneId` chain (world zone; nil name and id 0 when the chain breaks), and `{ x, y, z }` from `position0..2`. **PROVISIONAL**: the faction is the player's initial faction, as in `GetAllEpisodes`. Not yet: `GetSubZoneId` (`FUN_140741b30`, which reads a zone through `FUN_140448be0`, not the hub's location) |
| `Episode:GetProgress([category])` (`FUN_14072e500`) | Done (`quest_log.rs`): `{nTotal, nCompleted}` over the episode's quests in the category (vtable `+0x98`, `FUN_1407886f0`) that are not contracts and whose `EpisodeQuest` row has neither flag 0x1 nor 0x2; completed counts state 3 |
| `Episode:GetTitle` / `GetDesc` / `GetSummary` / `IsTaskOnly` (`FUN_14072d700` / `FUN_14072d790` / `FUN_14072d8c0` / `FUN_14072db10`) | Done (`quest_log.rs`): `Episode.tbl` `localizedTextIdName`, `localizedTextIdBriefing` and `localizedTextIdEndSummary` (**PROVISIONAL**: given as stored; the client formats the last two with no arguments), and `flags` bit 0x10 |
| `Unit` identity (`unit_identity.rs`): `GetName` (`FUN_140651bd0`), `GetRaceId` (`FUN_14064a080`), `GetClassId` (`FUN_14064a1a0`), `GetGender` (`FUN_14064a200`), `GetType` (`FUN_140649e20`), `GetRank` (`FUN_1406569f0` → `FUN_14045ba60`), `IsRare` (`FUN_1406568b0`), `IsElite` (`FUN_1406567d0`), `GetBaseFaction` (`FUN_140653480`), `IsCertainDeath` (`FUN_140654c00`), `GetUnitOwner` (`FUN_140661d20`), `IsThePlayer` (`FUN_140653700`), `IsACharacter` (`FUN_140653820`), `GetGroupValue` (`FUN_140656a80`), `IsScaled` (`FUN_1406614b0`), `IsSoftKill` (`FUN_140661420`), `GetLevelDifferential` (`FUN_140654a90`), `GetArchetype` (`FUN_14064a260`), `GetTargetMarker` (`FUN_1406616c0`), from the second method array at `0x140c5a7b0` (the catalogue's Unit table misses it) | Done for players: the 0x0262 kind-20 body's name, race, class, sex, premium tier (`unknown_74`) and title, as `FUN_140456960` applies them. Creatures take their `Creature2.localizedTextIdName` (`FUN_140458a40` → `FUN_14045b030`; "Unknown", text 0x6c, without one). Checked live (the player's name, race and class; nearby NPCs' names). PROVISIONAL: a creature's race and sex come from its `Creature2DisplayInfo` row, which is not resolved, so they read 0 and 2; its class is taken as 0; Scanbot (27) and kind 31 names (`$p(owner) ...`) and the names in other kinds' bodies are not built; a player body with a zero identity or out-of-range race or sex is not rejected. `GetRank`: a unit with no creature record (`unit + 0x18`: players, creatures with no `Creature2` row) ranks 1; a creature's `creature2DifficultyId` (25 when 0, `FUN_1404852b0` / `FUN_140482720`) ranks `(id - 1) % 6`, 0 below 1 and 5 past 24, when `Creature2Difficulty` has its row, and 6 (the `CCreatureDef + 0x158` default) when it has not; a missing unit raises "invalid unit". `IsRare`: bit 0x10 of the creature's `Creature2.uiFlags` (the record's copy, not the live `unit + 0x28`), false without one, "invalid unit" for a missing unit. `IsElite`: the same record's bit 0x40, or its `Creature2ArcheType` row 12 (Elite) or 31 (MiniBoss). `GetBaseFaction`: the 0x0262 `initial_faction_id` when `Faction2` has it, else 0, nil for a missing unit (**PROVISIONAL**: nil while 0x0889's `flags_28` has 0x08, which is not tracked). `IsCertainDeath`: `GameFormula` 1317's comparison of the player's average item level (`FUN_1403a7c50`, from the equipped items and `ItemSlot` weights) and group size against the creature's level, rank value, tier and group value (`spec/rules/creature-presentation.md` §3.3); nil for a missing unit, no player, a player-controlled unit or a world of type 3, 8 or 9 (**PROVISIONAL**: an item's level is its `powerLevel`; 0x0889's `flags_24` 0x08 is not tracked). `GetUnitOwner`: a pet's (kind 24) owner from its 0x0262 body (`unit + 0x2b0`), nil for other kinds or an unknown owner. `IsThePlayer` / `IsACharacter`: the local player / kind 20. `GetGroupValue`: the creature's `Creature2Difficulty.groupValue` ("invalid unit" for a missing unit). `IsScaled`: `Creature2.flags & 8` with the player's effective level in `minLevel..=maxLevel`. `IsSoftKill`: not `FUN_14045bd30` (spec/rules/creature-presentation.md). `GetLevelDifferential(other)`: the other's effective level minus this one's. `GetArchetype`: `{ idArchetype, strIcon }` from `Creature2ArcheType`, nil without a record or row. `GetTargetMarker`: the primary group's mark on the unit (0x045B GroupTargetMarkerSet and 0x0427's marks, which fire `Group_SetMark`; **PROVISIONAL**: the client fires it only once the marked unit's model is loaded, here once the unit is known), nil for none |
| `Unit:GetDispositionTo` (`FUN_140654830` -> `FUN_14045a950`, `disposition.rs`) | Done: Unknown (3) unless both are known units, asked from the local player's side when the argument is it; each side's controller (a player or ghost, or its owner `unit + 0x2b0`: a mount's or scanbot's `owner_unit_id`); Hostile when the other unit's threat map (0x0908 / 0x090A) holds this one; a PvP-flagged local player goes by its faction; else Neutral without a faction object, Friendly for the local player and a unit in its group (`FUN_140561e60`), else the factions (`openstar_rules::faction`: `Faction2` parent chains, `Faction2Relationship` levels, 0..2 Hostile, 8..10 Friendly). A unit's faction is 0x0262 `faction_id` when `Faction2` has it, else `initial_faction_id`. **PROVISIONAL**: no duel state (`world + 0x6ee4`), so a duel opponent is not made hostile; no reputations, so the faction object's reputation callback is never asked; the `Creature2` prerequisite faction overrides (`FUN_14046c580`) are not applied (spec/rules/creature-presentation.md §3.4) |
| `Unit:IsPvpFlagged` (`FUN_140661240` -> `FUN_1403b48b0`, `disposition.rs`) | Done: bit 0 of the unit's PvP flags (`unit + 0x15a8`, 0x0262 / 0x08BD), or for a vehicle (kind 3) or mount (7) its driver's (`FUN_14047b670`: the rider in seat type 0, index 0); false for a missing unit. The client recurses without a bound; a chain of drivers stops after 8 here |
| `Unit:IsInYourGroup` (`FUN_140660d00`, `disposition.rs`) | Done: the local player's primary group has the unit's group id (`unit + 0x18a0`, 0x0936); false without one |
| `GameLib.GetKeyBinding` (`FUN_1406f4cd0`, `spec/rules/key-bindings.md`) | Done over `UI/InputMap_Base.xml` (`keybinding.rs`): slot 0 of the named action in the client's short form (`FUN_1407a9760`: its own key-name table at `0x140b52e30`, mouse buttons, `C-` / `A-` / `S-` modifiers, "Unbound"), "Error !" (text 63) for an unknown action. PROVISIONAL: keys the client names with `GetKeyNameTextW` get the US layout's names; `Order` is the slot. Not yet: the keyset files, the server's 0x056F bindings, the user's own map |
| `GameLib.GetInputKeyNameText` (`FUN_1406f4bd0`), `GetKeyBindingByEnum` (`FUN_1406f5050`), `GetInputActionNameByEnum` (`FUN_1406f53a0`), `CanEditKeySet` (`FUN_1406f60c0`), `spec/rules/key-bindings.md` §4 | Done (`keybinding.rs`): a `{eDevice, nCode, eModifier}` key in the long form (`CONTROL-`, `SHIFT-`, "Right Mouse Button"); an action's slot 0 short, or its localized name, by `InputAction.tbl` id ("Error !" without it); keysets above 2 are editable. Same PROVISIONAL key names as `GetKeyBinding` |
| `GameLib.GetKeyBindings` (`FUN_1406f5d80` -> `FUN_1406f5730` with list 0) | Done (`keybinding.rs`): the input manager's actions from `InputAction.tbl` except categories 1 and 9, each `{strAction, strActionLocalized, idAction, idCategory, nDisplayIndex, iInputKeyLookupGroup, arInputs}` with the 8 binding slots as `{eDevice, nCode, eModifier}` from the input map. PROVISIONAL: the manager's list order (`+0x88`) is not known and the table's is used; `iInputKeyLookupGroup` (record `+0x98`) is 0 |
| `GameLib.GetCurrentZoneMap` (`0x1406fb130`, `spec/rules/map-zones.md`) | Done (`map_zone.rs`): the hex under the player's position (`FUN_140448be0`), the map zones joined to the world (`MapZoneWorldJoin.tbl`) and their children (`MapZoneHex.tbl` flags), matched against the player's `WorldZone` chain, with the optional hint zone; the table (`FUN_14052ed60`) with `strFolder`, `strName`, `id`, `nWorldId`, `fNorth` / `fSouth` / `fEast` / `fWest`, `continentId`, `parentZoneId`, nothing for a hidden continent. PROVISIONAL: a world's zones are searched in `ID` order. Not yet: `rtZoneRewardTrack` (no `RewardTrackLib`) |
| `GameLib.IsZoneInZone` (`FUN_1406faf60` -> `FUN_1403c9450`) | Done (`zone.rs`): true when the zones are equal or the first's `WorldZone.tbl` `parentZoneId` chain reaches the second; false at a row the table lacks |
| `GameLib.IsInWorldZone` (`FUN_1406fae20` -> `FUN_1403c92e0`) | Done (`zone.rs`): true when the current zone (`world + 0x74ec`) is the argument or one of its `WorldZone.tbl` `parentZoneId` ancestors is |
| `GameLib.GetCurrentZonePvpRules` (`0x1406fb0f0` -> `FUN_1403c9210`) | Done (`zone.rs`): the first non-zero `WorldZone.tbl` `zonePvpRulesEnum` up the current zone's parent chain, else `Pvp` (4) for a flagged and forced player, else 0. The units' PvP flags (`unit + 0x15a8`) come from 0x0262 RegisterWorldUnit (`unknown_70`, `0x140456f3a`) and 0x08BD UnitPvpFlagsUpdate, which raises `UnitPvpFlagsChanged(unit)` (`FUN_1403ddc60`). Not yet: that handler's tutorial trigger (`0xae`) and its calls for the local player |
| `GameLib.GetPvpFlagInfo` (`FUN_140700cc0`) | Done (`zone.rs`): `bIsFlagged` / `bIsForced` from the player's `unit + 0x15a8` bits 0 / 1 (false / true with no player), `bIsInCrossFactionGroup` the primary group's flag 0x100, and `nCooldown` the seconds left of the unflag countdown (`world + 0x6de8`), which 0x013E PvpFlagCooldownSet starts, 0x013D PvpFlagCooldownClear and an unflagging 0x08BD end, and the native clears once it has run out or the player is not flagged. PROVISIONAL: 0x08BD's flagging alert and sound are not raised |
| `GameLib.TogglePvpFlags` (`FUN_140701090`) | Done (`zone.rs`): with a player not forced into PvP, sends 0x0173 `enable_pvp` false when flagged with no unflag countdown running (`FUN_1403b5ea0`), true otherwise. **PROVISIONAL**: the unit `+0x2ac` and `FUN_1405fd420` gates are taken as passing. |
| `GameLib.GetOmnibitsBonusInfo` (`FUN_1407087c0`) | Partial (`reward_property.rs`): `nWeeklyBonusMax` is `FUN_140006ac0`, `GameFormula[0x4e3].dataint0` times reward property 33 (`OmnibitCap`, `FUN_1403ac060`: the float value of a type-0/2 entry, else 1.0), which `Units::apply` keeps from 0x092C RewardProperties (upserted by `(property_id, object_id)`, `world + 0x1c00`). PROVISIONAL: `nWeeklyBonusEarned` (`AccountItemMgr + 0x168`, set by the unspecced 0x096F) is 0; 0x092C's modifiers and its `UpdateRewardProperties` event are not kept |
| `GameLib.GetNumBankBagSlots` (`FUN_1406f8cf0` -> `FUN_1403b4d60`) | Done (`reward_property.rs`): reward property 13 (`BankSlots`) object 0 from 0x092C when it is an integer, else 0 |
| `AccountItemLib.GetPlayerRewardProperty` (`FUN_1404e7500` -> `FUN_1403abc00`) | Partial (`reward_property.rs`): `{ eValueType, nValue, tModifiers }` from 0x092C's stored property, else the `RewardProperty.tbl` row's `rewardModifierValueTypeEnum` with 1.0 / 0; `{}` for an unknown property. `tModifiers` is always empty (modifier breakdowns are not kept) |
| `GameLib.GetErrorCategories` (`FUN_1406ffbf0`) | Done (`bug_report.rs`): `BugSubcategory.tbl` rows grouped by `bugCategoryId` in ascending order, each `{ nId, strName, tSubCategories = { { nId, strName } } }` with the rows' `localizedTextId` strings; categories no subcategory names are left out. The `strName` key is taken from the stock ErrorDialog (the native's key argument is not visible in the decompilation) |
| `PlayerTicket_GetErrorTypeList` / `PlayerTicket_GetSubtype` (`FUN_14050e160` / `FUN_14050e4b0`) | Done (`bug_report.rs`, tables loaded by `crates/client/src/units.rs`): `TicketCategory.tbl` in row order as `[row + 1] = { index = ID, localizedText }` for each row whose `localizedTextId` has a text (`FUN_14034bdd0`); the subtypes of a category: its `TicketSubCategory.tbl` rows (`ticketCategoryId`) with a text, numbered from 1, and nothing for a missing or 0 category. **PROVISIONAL**: an empty text counts as none. |
| `GameLib.GetTutorialLayouts` (`FUN_1406fd3b0`) | Done (`tutorial.rs`, `TutorialLayout.tbl` loaded by `crates/client/src/units.rs`): `{ [i] = { nId, strForm, bIsRelative } }` in row order from the row's `ID`, `form` and `flags & 1`; nothing with no rows. The `strForm` key is read from the assembly (`0x140b41778` at `0x1406fd5ae`). `GameLib.GetPendingTutorials` (`FUN_1406fd0b0`): the character's pending set in the tutorial manager (`+0x48`, filled by `FUN_140437a10` when a popup is queued), in ascending ID order as `{ [i] = { nTutorialId } }`, nothing before the character has one; Openstar does not apply 0x0179 TutorialPopup yet, so the answer is nothing |
| `GameLib.OpenAccountInventory` (`FUN_1407086c0`) | Done (`account_inventory.rs`): with a world, fires `OpenStore` (`FUN_1403fa490`, which also switches the input mode to 0xcd and logs a telemetry record, neither kept here) then `AccountInventoryWindowShow`, both with no arguments, and returns nothing. The stock `AccountInventory` addon calls it again from `AccountInventoryWindowShow`, so it recurses until the dispatch depth limit (see "Lua-side events") |
| `GameLib.IsTutorialViewed` / `MarkTutorialViewed` (`FUN_1406fd2b0` / `FUN_1406fd350`) | Done (`tutorial.rs`): the tutorial manager's viewed set (`DAT_140c658d8 + 0x20`): a non-zero id in it; marking (with a player, `FUN_140437dd0`) adds the id for a truthy second argument, also dropping it from the character's pending set, else removes it. **PROVISIONAL**: the client saves the manager afterwards (`FUN_140438f60`); here the set starts empty each session. |
| `GameLib.GetAllTutorials` / `GetTutorialsForCategory` / `GetTutorial` / `IsTutorialNoPageAlert` (`0x1406fd2a0` / `FUN_1406fd270` / `FUN_1406fbfe0` / `FUN_1406fda40`) | Done (`tutorial.rs`, `Tutorial.tbl` and `TutorialPage.tbl` loaded by `crates/client/src/units.rs`): the lists (`FUN_140438080`, category 31 for all) give `{ id, title, tutorialCategoryEnum, viewed }` per tutorial in id order without `flags & 8` and with a page, the title the first page's; `GetTutorial` gives `{ nTutorialId, eTutorialCategory, bIsViewed, [i] = { strTitle, nLayoutId, strLayoutForm, tSprites, tBody } }`, nil without pages; the no-page alert is `flags & 4`. **PROVISIONAL**: the manager's tutorial map is taken as every row with its pages in `page` order, and bodies are the plain text (the client formats them with `unitSelf` / `unitTarget`). |
| `GameLib.GetTutorialVisibilityFlags` / `IsTutorialCategoryVisible` / `ToggleTutorialVisibilityFlags` / `ResetTutorials` (`FUN_1406fd6d0` / `FUN_1406fd980` / `FUN_1406fd9e0` / `FUN_1406fd940`) | Done (`tutorial.rs`, `cvars.rs`): bits of the console variable `tutorial.visibilityFlags` (`FUN_1409373c0`, default -1): `{ [1..31] = bit i - 1 }`, bit `e & 31`, flip that bit; reset sets every bit and empties the viewed and pending sets (`FUN_140437f00`). |
| `GameLib.PlayTutorialSound` / `StopTutorialSound` / `HasTutorialSound` (`FUN_1406fdaf0` / `FUN_1406fdb80` / `FUN_1406fdbb0`) | Done (`tutorial.rs`): the page argument is 1-based (1 when absent); play (`FUN_14043a1f0`) starts the page's `soundEventId` on the tutorial manager's sound channel when it has one and the tutorial has `flags & 2` or a visible category; stop clears the channel; has is whether the page has a sound, nothing for an unknown tutorial. No sound system: the playing sound is `Units::tutorial_sound`. **PROVISIONAL**: the end-of-sound callback is not modelled, and a page out of range (unchecked by the client) gives false. |
| `GameLib.SetShortcutMount` / `GetShortcutMount` / `SetShortcutPotion` / `GetShortcutPotion` (`FUN_1407056b0` / `0x140705700` / `FUN_140705730` / `0x1407057b0`) | Done (`shortcut.rs`): the ids at `world + 0x7f6c` / `+ 0x7f70`, 0 until set. The mount setter (`FUN_1403a9cd0`) takes a spell with tag 5 whose base has a non-zero tier for the current spec in the Ability Book (`FUN_1403bb170`); the potion setter takes an item the inventory (location 1) holds (`FUN_1403ac840`, flag 2). Each returns whether it stored the id. **PROVISIONAL**: the player's own spell copies (`world + 0x7d18`) are not modelled. |
| `GameLib.GetLootRolls` (`FUN_1406ff290`, rows `FUN_1406fed70`), `GameLib.CanVacuum` (`FUN_1406f8850`) | Done (`loot.rs`): the loot manager's roll set from 0x07F2 LootList (`needs_roll`, the wire's `unknown_14`), less 0x08A3 results and the local player's own 0x08A2 choices (identity from the kind-20 body, `unit + 0x1a0` / `+0x1a8`); 0x08A1 and 0x08A5 drop the entries. Each row `{ nLootId, nTimeLeft, itemDrop }` for an `Item2` drop the client knows. PROVISIONAL: `itemDrop` is the `Item2` row (the drop's instance data is not kept); the master-loot map and the loot events are not built. `CanVacuum` reads the world flag `+0x66e0`, which the world update (`FUN_1403e85d0`) recomputes each frame from the drops (`FUN_1405fdfd0`) and the vacuumable loot units in range (`FUN_1403a64f0`), firing `CanVacuumChange`; **PROVISIONAL**: no loot units are kept, so it is false |
| `GameLib.RollOnLoot` / `PassOnLoot` (`FUN_1406ff680` / `FUN_1406ff820`) | Done (`loot.rs`): 0x015D LootRollChoice `{ owner, nLootId, choice }` for a drop in the roll set and the drops map; choice 0 need (truthy `bNeed`), 1 greed, 2 pass. |
| `GameLib.GetGameExitInfo` (`FUN_140701bd0`) | Done (`game_exit.rs`): the exit manager (vtable `0x140b6c620`) as 0x0092 LogoutUpdate starts or cancels it (`FUN_14054ef90`, firing `PlayerCampStart` / `PlayerCampCancel`); `{ fTimeRemaining, ePendingEvent, bConfirmed, tSignatureBonuses = { nXp, nElderPoints, tCurrencies, tAccountCurrencies } }` from its countdown and `LogoutInfo`. PROVISIONAL: `nElderPoints` is the info's second word; `Camp` / `ExitGame` / `CancelExit` and the 0x00C0 confirmation are not built, so the local request and `bConfirmed` stay 0 |
| `AccountItemLib.GetDailyLoginRewardsAvailable` (`FUN_1404e65a0`) | Done (`daily_login.rs`): the `DailyLoginReward.tbl` rows after 0x096E's claimed day up to its login day (counting the day rollovers since), type 0 with an `AccountItem.tbl` row, as `{ nLoginDay, eDailyLoginRewardType, eDailyLoginRewardTier, bRewarded, tReward }` with `tReward` from `FUN_1404e34b0`. The `DailyLoginUpdate` event is not fired (its argument is not derived) |
| `AccountItemLib.GetDailyLoginRewards` (`FUN_1404e67e0`) | Done (`daily_login.rs`): `(nFrom = 1, nTo = -1)`, the same rows as `GetDailyLoginRewardsAvailable` for the days `nFrom..=nTo` (read unsigned, so by default all), claimed or not |
| `AccountItemLib.GetPremiumLockboxKeyInfo` (`FUN_1404e7d00`) | Done (`daily_login.rs`): `{ itemKey, ePremiumKeyStatus, fSecondsUntilNextKey }` from 0x096E's key days and status; `itemKey` is the `Item2` row of the AccountItem `GameFormula` row 0x932 names. 0x096E also fires `DailyLoginUpdate` with these and `nLoginDaysTotal` / `nRewardsAvailable`. PROVISIONAL: the key time runs on the client clock from 0x096E's arrival (the client uses the system FILETIME); the rollover timer's own `DailyLoginUpdate` is not fired |
| `AccountItemLib.GetEntitlementCount` (`FUN_1404e4ea0`) | Done (`entitlement.rs`): in the world `FUN_1403d2140`, the character's count (0x025E `records_500`, 0x0918) plus the account's (0x0968, 0x0973), at most `Entitlement.tbl` `maxCount` (unlimited for 0 or no row); before it the account's alone. Each upsert in the world fires `AccountEntitlementUpdate` / `CharacterEntitlementUpdate({nEntitlementId, nCount}, strUnlockAnnouncement, bForLoad)`, the announcement "Entitlement Unlocked: $1n" (0xB2C93) when an update raised a listed entitlement's count. Not yet: the announcement's chat line, the Shared Realm Bank slots (74 / 75), `GetAccountEntitlement(s)` / `GetCharacterEntitlement(s)` / `GetEntitlementInfo` |
| `AccountItemLib.GetLoginDays` (`0x1404e62b0`) | Done (`daily_login.rs`): 0x096E's login day (`mgr + 0x180`) with the day rollovers since |
| Window subclasses: `Apollo.RegisterWindowSubclass` 0x140119de0, `SetWindowSubclass` 0x1400df760, `GetWindowSubclass` 0x1400df9e0, `ResetSubclass` 0x1400df690 | Done (`apollo.rs`, `window.rs`). A registration keeps the registrar table and its `{strEvent, strFunction}` handler rows (false unless the registrar is a table; **PROVISIONAL**: a repeated name keeps the first and returns false). A form control whose `Subclass` attribute names a registered subclass gets it as `LoadForm` creates it (FUN_1400c6ff0, from window creation at 0x1400f7115): the registrar's `SubclassWindow(wnd, strName, strParam)` runs and is expected to call `SetWindowSubclass(obj, strParam)`, which returns nothing when an object is already set, false for a non-table, else keeps it, calls `obj:OnAttached(wnd, strParam)` and returns true. `ResetSubclass(strName, strParam)` does the same on request, first calling `OnDetached(wnd)` on a different current subclass. Window events listed in the handler rows call the object's method with (wnd, wnd, args...). **PROVISIONAL**: strParam from forms is nil (no form sets one), and the subclass handler runs before the form's own handler. `OnShow` / `OnHide` / `OnDestroyed` callbacks are not called yet. |
| `CashWindow` class (`SetAmount` 0x1405071c0, `GetAmount` 0x1405075a0, `GetCurrency` 0x1405078f0, `SetAmountLimit` 0x140507640, `GetAmountLimit` 0x140507850, `SetMoneySystem` 0x140506f50, `SetExchangeItem` 0x1405070d0, `GetDisplayWidth` 0x140508000) | Partial (`window.rs`, `openstar-ui` `Window.cash`): two amounts with limits and currency; `GetDisplayWidth` sums each shown denomination (2 + count text width + 16-px coin, zeroes skipped with `SkipZeroes`) plus a spacer per amount (PROVISIONAL: the font's space width + 1; flag 0x298 bit 0 taken as unset). Amounts change at once (no count-up animation) and coins are not drawn; `GetAMLDocForAmount` / `GetAMLDocForPrice` not built. |
| `P2PTrading.CanInitiateTrade` (`FUN_14074acc0`), `P2PTrading.CancelTrade` (`FUN_14074bb60`) | Done (`trading.rs`). `CanInitiateTrade(unit)`: 3 unless a known player (kind 20); 19 when reward property 14 (`Trading`, an integer, `FUN_1403a6930`) is 0; 2 with no local player; then `FUN_1403ad990` / `FUN_1403ada10`: 7 when either rides a unit of kind 9 or 3 (`unit + 0xc0`), 10 when either is in combat, 11 when either is dead, else 0 (4 needs an open trade, which is never kept). PROVISIONAL: other units' positions and radii are not kept, so the range check (8, gap above 6) never fails. `CancelTrade` queues 0x018F P2PTradeCancel (`ClientRequest::CancelTrade`, sent by the headless client) whether or not a trade is open, and returns 1 |
| `MarketplaceLib.RequestOwnedItemAuctions` (`FUN_1407607f0`), `MarketplaceLib.RequestOwnedCommodityOrders` (`FUN_14075f110`) | Done (`marketplace.rs`). Each queues its empty request (0x03ED / 0x03EC, `ClientRequest::RequestOwnedItemAuctions` / `RequestOwnedCommodityOrders`, sent by the headless client) and returns nothing. The replies (0x064D OwnedItemAuctions, the commodity orders) are not applied yet |
| `CREDDExchangeLib.RequestExchangeInfo` (`FUN_1407123c0`) | Done (`credd.rs`). Queues the empty 0x0269 RequestCREDDExchangeInfo (`ClientRequest::RequestCreddExchangeInfo`, sent by the headless client) and returns nothing; the client skips it when `-gmode` is 1, which the West build never is. The exchange's replies are not applied yet |
| `CraftingLib.GetUniversalSchematicsOwned` (`FUN_140598d90`) | Done (`crafting.rs`). The `Game.ItemData` of each item in the inventory, bank and shared realm bank, in that order, whose id is the `item2IdMaterial00` of a one-use (`flags & 4`) `tier` 0 `TradeskillSchematic2.tbl` row, as the static tradeskill database keeps them at `DAT_140c65b90 + 0xB0` (`FUN_1405bcf90`, which skips rows whose output costs a non-Credit currency). The other natives are not built |
| `CraftingLib.IsAtCraftingStation` / `IsAtEngravingStation` (`FUN_14059b270` / `FUN_14059b2b0`) | Done (`crafting.rs`): the game's station map (`+0x66c8`) at key 0x2c / 0x4f (`FUN_1405a4850`), filled only by a unit's frame update (`FUN_14045a640` → `FUN_1404824c0`) for the station components it carries once the player is in range. **PROVISIONAL**: no unit carries those components here, so both are false. |
| `ContractsLib.GetMaxActiveContracts` / `GetActiveContracts` / `GetPeriodicContracts` / `IsAtContractBoard` (`FUN_140762f10` / `FUN_140762ac0` / `FUN_140762620` / `FUN_140762ed0`) | Done (`contracts.rs`): the integer reward property 37 (object 0) from 0x092C, 0 when absent; `{ [1] = {...}, [2] = {...} }` per `ContractType`; the station map's key 0x55. **PROVISIONAL**: the contract manager's state is not received here, so the lists are empty, and no unit fills the station map. |
| `MatrixWindow:GetResourceConversions` (`FUN_1406ecd40`) | Done (`resource_conversion.rs`): the conversions of the groups `GameFormula.tbl` row 0x955 names (`dataint0..3`), from the store `FUN_1404ab490` builds of `ResourceConversion.tbl` / `ResourceConversionGroup.tbl`. A currency conversion (type 4) with an `AccountCurrencyType.tbl` surcharge is listed with `idConversion`, `idSource` / `monSource`, `idTarget` / `monTarget`, `surchargeSprite`, `surchargeTooltip`, `monSurcharge` (money type 1, account currency `surchargeId`), `nSourceCount`, `nAvailableCount` (the player's source currency less its remainder by `sourceCount`, `FUN_1404ab2b0`), `eType` and `nTargetCount`; the others are left out. |
| `MatrixWindow:GetTotalPendingCosts` / `HasPendingChanges` (`FUN_1406eb390` / `FUN_1406eb570`) | Done (`window.rs`): `{nRed, nGreen, nBlue, nPurple}`, the window's pending costs (`+0xa90..+0xa9c`), and whether any is non-zero or a node's pending rank is above its allocated one. **PROVISIONAL**: only allocating a node (`FUN_1406e4e90`, from the window's input) raises them, and nothing allocates nodes here, so the costs are 0 and nothing is pending. |
| `MatrixWindow:GetAllocationCount` / `GetPendingAllocationCount` / `GetTotalAllocationCount` (`FUN_1406eb160` / `FUN_1406eb230` / `FUN_1406eb2c0`) | Done (`primal_matrix.rs`): sums over the window's nodes of the saved rank (0x06DF PrimalMatrixStateUpdate), the rank above it and the `PrimalMatrixNode` row's `maxAllocations`. The nodes are every `PrimalMatrixNode.tbl` row whose `primalMatrixNodeTypeEnum` is not 1 (the store `DAT_140c65a50`, `FUN_1404d64d0`; type 1 rows are sectors). **PROVISIONAL**: nothing allocates in the window, so nothing is pending. |
| `MatrixWindow:GetStarterNode` (`FUN_1406e9b70`) | Done (`primal_matrix.rs`): the node table (`FUN_1406e9330`) of the last node with `flags` bit 0 (the window's `+0x940`), nil without one: `id`, `eVisualType` (the colour of its only essence cost, Mixed for none or several, `FUN_1406df690`), `eState` (Started / Completed once ranked, else Unlocked for the starter and Locked for the rest, and a Locked node next to a ranked one is Unlocked), `nAllocations`, `nMaxAllocations`, `nSavedAllocations`, `tPrice` (`monRed` / `monGreen` / `monBlue` / `monPurple`, currencies 11 / 13 / 12 / 14) and, with a player, `arCurrentRewards` (when ranked) and `arNextRewards` (below the maximum): the class's `PrimalMatrixReward.tbl` row's slots at that rank (`FUN_1406e8a60`): `{tRewardProperty = {idRewardProperty, idSubRewardProperty, fValue}, eType}`, `{nAbilityPoints, eType}`, `{nAMPPoints, eType}`, `{tUnitProperty = {idProperty, fValue}, eType}`. **PROVISIONAL**: AbilityUnlock slots (checked against the Ability Book, `FUN_1403acd90`) are left out of these lists; `idSubRewardProperty` is the name `PrimalMatrix.lua` reads (the native passes it in a register). |
| `MatrixWindow:GetAllRewards` (`FUN_1406eb610`) | Done (`primal_matrix.rs`): nil without a player; else, over the nodes and the class's reward rows, the saved rank and the maximum rank times each reward's value, by `CodeEnumPrimalMatrixRewardType`: AbilityPoint (2) and AMPPoint (3) as `{nCurrent, nMax}`, UnitProperty (5, `UnitProperty2.tbl` rows with `flags` 0x20 or 0x40 and 0x4 but not 0x8) and RewardProperty (1, rows `RewardProperty.tbl` has) as `{fCurrent, fMax}` by property id, AbilityUnlock (4) as a list of `{nCurrent, nMax, spellAbility}` (the ranks, not times the value; `spellAbility` a `Game.Spell`, `FUN_1403d3470`). |
| `GalacticArchiveArticle` (`FUN_14066aa40`): `GetArticles` (`FUN_14066ad50`), `GetAllCategories` (`FUN_14066af40`), `is`; `GalacticArchiveEntry` (`FUN_14066c710`): `is` | Done (`galactic_archive.rs`). The archive (`DAT_140c65990`) keeps the articles 0x0104 sends that `ArchiveArticle.tbl` has, with their unlocked and viewed masks, and fires `GalacticArchiveArticleAdded`, `GalacticArchiveEntryAdded` and `GalacticArchiveRefresh` as `FUN_140499a20` does; 0x0102 empties it. `GetArticles` lists the articles with unlocked bit 31 in id order; `GetAllCategories` the `localizedTextId` text of each `ArchiveCategory.tbl` row, in row order. **PROVISIONAL**: an entry exists when its `archiveEntryId<n>` is not 0. Article methods (need a player and the article in the archive, all but `GetTitle` it unlocked): `GetTitle` (`FUN_14066b300`), `GetText` (`FUN_14066b3e0`, `localizedTextIdText00..05` joined), `GetEntries` (`FUN_14066b6f0`, the entries unlocked or without `archiveEntryFlags` bit 1, **PROVISIONAL** in id order), `GetWorldZone` (`FUN_14066bb20`), `GetCategories` (`FUN_14066bd30`, name -> index), `GetHeaderIcon` / `GetHeaderCreature` (`FUN_14066bf10` / `FUN_14066c040`), `IsViewed` (`FUN_14066c0f0`, unlocked bit 30), `SetViewed` (`FUN_14066c1a0`, sets bit 30 and the viewed mask, sends 0x0105), `GetCompletionTitle` (`FUN_14066c540`, a `Game.CharacterTitle`). Entry methods (the article listing the entry, `FUN_14066dab0`; **PROVISIONAL** the lowest id for the two entries two articles list): `GetTitle` (`FUN_14066cb20`), `GetText` (`FUN_14066cc50`, the Scientist texts for a Scientist when flag bit 0 is set), `IsUnlocked` / `IsViewed` (`FUN_14066d0c0` / `FUN_14066d1a0`, the entry's slot bit). The links, chat links, `IsComplete`, the entries' styles, images and progress, and the other natives are not built |
| Window class globals (`window_class.rs`): `ZoneMapWindow` (`FUN_1405379e0`), `MatrixWindow` (`FUN_1406e7f70`) | Done: each class's registration `luaL_register`s a global of its name with an empty function list and sets its enums on it; `ZoneMapWindow.CodeEnumDisplayMode` (SuperPanning=1 .. SolarSystem=6); `MatrixWindow.CodeEnumPrimalMatrixRewardType` (None=0, RewardProperty=1, AbilityPoint=2, AMPPoint=3, AbilityUnlock=4, UnitProperty=5, from the pairs at `0x140c33d50`), `CodeEnumPrimalMatrixNodeVisualType` (Red=0 .. Mixed=4) and `CodeEnumPrimalMatrixNodeState` (Locked=0 .. Completed=3). **PROVISIONAL**: registered in every environment. The `ZoneMapWindow` class's `CreateOverlayType` (`FUN_140531cb0`) returns the map's next overlay type (6, 7, ..., from 5 set by the constructor `FUN_140528bd0`), 5 for a window that is not a zone map; the type's sprites and colours are not kept (**PROVISIONAL**, nothing is drawn). The display mode (`GetDisplayMode` `FUN_140531000`, `SetDisplayMode` `FUN_140530dd0`, `SetMinDisplayMode` / `SetMaxDisplayMode` `FUN_140530ec0` / `FUN_140530f60`) starts at 3 (Scaled) within [1, 5] (constructor `FUN_140528bd0`); `ZoneMapPlayerIndicatorUpdated` is not fired. `SetZone` (`FUN_14052ea60`) loads a `MapZone.tbl` zone by id through the map-zone manager (`FUN_140448420`), none for an unknown id. `GetWorldLocAtPoint` (`FUN_140531360` / `FUN_14052af60`) is `{x, y = 0, z}`: the world's minimum corner (-32768, -32768) (`DAT_140c7d6c0`, set by a static initializer) with no zone; over a zone in the Scaled mode, the point's offset from the letterboxed map rect (`FUN_14052b440`, `FUN_14052b810`) times the zone's world units per pixel (`FUN_14052b130`) from its minimum hex corner; in Panning / SuperPanning (1, 2) the drawn rect is only centred on the axes the map fits (`FUN_14052b440`), its corner moves by the pan (`+0x4e0`) and the scale is not divided (halved in SuperPanning). The Continent, World and SolarSystem modes over a zone raise errors (continent not modelled; World / SolarSystem read a map size `FUN_14052b440` never sets). `CenterOnPlayer` (`FUN_14052ed40` / `FUN_14052e3d0`) sets the pan in the panning modes so the player's map pixel (`FUN_14052ab00`) is centred, held to `[0, map size - drawn size]` (`FUN_14052e280`, doubled map in SuperPanning); **PROVISIONAL**: it reads the player's current position for the frame update's stored one (`+0x520`, `FUN_14052a8c0` / `FUN_140529e90`), and that update's own re-centring as the player moves (`FUN_14052e160`) is not modelled. `GetHexAtPoint` (`FUN_140531050`) is `{x, y}`, the hex (`FUN_14052ad50`, `map_zone::hex_at`) under that world location. `GetContinentZoneInfo` (`FUN_14052feb0`) is always a table (nothing for a window that is not a zone map): the continent's `MapZone.tbl` zones as `GetCurrentZoneMap` builds them (`FUN_14052ed60`), in ID order, when the continent is known with `MapContinent.tbl` `flags` bit 2 set and bit 0 clear, else empty (the constructor `FUN_140528bd0` fills the continent-to-zones map at `+0x490` through `FUN_140527f50`; a continent with bit 0 set passes `FUN_14052feb0`'s current-world check only for `FUN_14052ed60` to refuse each zone) |
| `RewardTrackLib.GetActiveRewardTracks` (`FUN_1406f2e90`), `GetActiveRewardTrackByType` (`FUN_1406f2fd0`), `RewardTrack.is` (`FUN_1406bbcf0`), `Game.RewardTrack` `__eq` / `GetId` / `GetType` / `IsActive` / `GetRewardPointsEarned` / `GetAllRewards` (`FUN_1406ba350`) | Done (`reward_track.rs`, `spec/rules/challenges.md`): the reward track manager over 0x07D3 RewardTracksSnapshot, 0x07CD RewardTrackEntryUpdate and 0x07D5 RewardTrackProgressUpdate, checked against the track templates (`RewardTrack.tbl` rows whose `rewardPointCost00..09` up to the first 0 do not decrease, `FUN_1404d2150`) and the reward templates (`RewardTrackRewards.tbl` rows with valid choices, `FUN_1404d3050`); `GetAllRewards` lists each milestone, resolved from the player's entry, with its cost, money, choices and claim state. **PROVISIONAL**: without an entry the template's prerequisite-picked candidate is not resolved, `bIsStatic` / `bIsCasque` / `bIsAutoSoulbind` / `bIsAutoClaim` are read from `flags` as documented in the code, and a choice's middle integer is left out, with `RewardTracksLoaded`, `RewardTrackActive` and `RewardTrackUpdated`. Not yet: the points-gained notice (`FUN_1404283d0`), `GetAllRewardTracks`, `ChooseRewardTrack` and the other `Game.RewardTrack` methods (they raise errors naming their functions) |
| `ChallengesLib.GetActiveChallengeList` (`FUN_1407109c0`), `ChallengesLib.GetRewardTrackByZone` (`FUN_140711010`; nil for every zone: the manager's zone → track map at `mgr + 0x48` is cleared by `FUN_14048d060` and has no writer in the client, **PROVISIONAL**), `Challenges.is` (`FUN_140684d90`), `Game.Challenges` `__eq` / `GetId` / `GetType` / `IsActivated` / `GetTimer` / `GetDuration` / `IsInCooldown` / `GetCurrentTier` / `GetCompletionCount` / `GetCompletionTotal` / `IsTimeTiered` / `GetName` / `GetDescription` / `GetZoneInfo` / `GetZoneRestrictionInfo` / `GetDistance` / `GetCurrentCount` / `GetTotalCount` / `GetDisplayTier` / `GetAllTierCounts` | Done (`challenge.rs`, `spec/rules/challenges.md`): the entries 0x00C7 ChallengeStateList carries (their remaining times as deadlines on the client clock), the running challenge per type, `ChallengeTimeUpdated` and `ChallengeUpdated`, and the definitions `FUN_14048cb50` builds from `Challenge.tbl` and `ChallengeTier.tbl`. An id's first entry copies its tier goals over the definition's and seeds the display tier; `GetCurrentCount` / `GetTotalCount` count in percent through the tier for a Combat challenge whose `total_count` is above 1 (`FUN_14048f880` / `FUN_14048f9f0`). Not yet: the left-area timer, the display tier's later changes (`FUN_14048d200`), zone completion counts, 0x00C6, the shared challenges, the other `ChallengesLib` natives and `Game.Challenges` methods (they raise errors naming their functions) |
| `GameLib.IsPvpServer` (`0x140701310`) | Done (`world_state.rs`): world `+0x751c`, the bit 0x025E CharacterInitialize carries at `+0x4f4` (`unknown_4f4`, stored at `0x1403b6234`), false before it. The realm's flag, not the player's own |
| `GameLib.IsTutorialZone` (`FUN_140703ce0`, `spec/rules/map-zones.md`) | Done (`map_zone.rs`): bit 2 (0x4) of the map zone's `MapZone.tbl` `flags` (slot `0x40`, row `+0x34`), false for an unknown id; the argument must be a number (`FUN_140056d60`). The flagged zones are the Arkship and new-player tutorial zones |
| `GameLib.GetAllZoneCompletionMapZones` (`FUN_1406fb750`) | Done (`map_zone.rs`): the zone completion manager (`DAT_140c65a20`, filled by `FUN_1404ce7d0` from `ZoneCompletion.tbl` in table order) keeps rows with `zoneCompletionFactionEnum` 0 or 1 on the Exile list (`+0x10`) and 0 or 2 on the Dominion list (`+0x18`); the player's faction (166 / 167, else nothing) picks one, giving `{nMapZoneId, strName, nWorldZoneId}` for each entry with a `MapZone` row. PROVISIONAL: the faction is the player's initial faction |
| `GameLib.GetZoneCompletionTypes` (`FUN_140703d60`) | Done (`map_zone.rs`): seven `{nTypeEnum, strTypeName}` for categories 0..6, the names being the texts the zone completion manager's constructor (`FUN_1404cebc0`) looks up: `0x6f3ca` Episode Quests, `0x6f3cb` Tasks, `0x6f3cc` Challenges, `0x9e3b4` Unknown (taxi nodes), `0x6f3ce` Datacubes, `0x6f3d4` Tales, `0x6f3d5` Journals |
| `GameLib.GetWorldCompletionPercent` (`FUN_140704bc0`), `GameLib.GetZoneCompletion` (`FUN_140704190`) | Done (`zone_completion.rs`, `spec/rules/lore.md` §3.3): the zone completion manager's per-zone counters for the player's faction (`FUN_1404cedc0`, built at 0x019B), counted by 0x00C7 (`FUN_1404cf010`, category 2), and the percentage / per-zone tables over the counters, each zone's exploration weight (`GameFormula` 1015) and its path episode's missions. **PROVISIONAL**: the explored fraction (0x01B4 is not applied, so nothing is explored) and the datacube and quest counts (0x00E0..0x00E2, `FUN_1405fbdc0`) are not built |
| `GameLib` world state (`world_state.rs`): `GetWorldDifficulty` (`0x1406f6350`), `GetWorldPrimeLevel` (`0x140708da0`), `GetPrimeLevelAchieved` (`FUN_140708d50`), `GetPrimeLevelsAchieved` (`FUN_1407089c0`), `GetWorldMaxPrimeLevel` (`FUN_140708dd0`), `GetWorldHeroismMenaceLevel` (`0x140708e60`), `GetInstanceSettings` (`FUN_140701530`), `GetPendingRemovalWarningRemaining` (`0x1406f5690`), `LeavePendingRemovalInstance` (`FUN_1406f56f0`), `IsNavPointSet` (`0x140704df0`), `ClearNavPoint` (`FUN_140705210`), `CanSetNavPoint` (`FUN_140704e20`), `SetNavPoint` (`FUN_140704e90`) | Done: 0x00F1 WorldSettings' difficulty, prime level and flag bit 0; `GetPrimeLevelAchieved(nWorldId)` is the first 0x01B2 PlayerPrimeLevels entry for the world (1 without one; each 0x01B2 replaces the list), capped at the world's highest prime level from `World.tbl` and `VeteranTier.tbl` (`FUN_1403fa980`, 0 without the world row); `GetPrimeLevelsAchieved` lists `{ strWorldName, nLevel }` for the 0x01B2 entries whose world has `World.tbl` flag 0x40 and a nonzero level, uncapped; `GetWorldMaxPrimeLevel` and `GetWorldHeroismMenaceLevel` read the current world's row (0 without it) (a world change resets the difficulty to 2 until the next 0x00F1); the 0x0689 warning's timer (GameFormula 1123, 30 s fallback) with `PendingWorldRemovalWarning(reason)`, cancelled by 0x0687 / 0x0688 or its expiry with `PendingWorldRemovalCancel`; 0x057C sent only while the timer runs; `SetNavPoint` stores the table's `x`, `y`, `z` and the map zone id at world `+0x7ee0` / `+0x7ef0` and fires `NavPointSet`, `ClearNavPoint` zeroes them and fires `NavPointCleared`; `SetNavPoint` and `CanSetNavPoint` need a player. PROVISIONAL: a world change keeps the removal timer and nav point (not traced); the player's scene actor is taken as outside every scene volume (not modelled), so `SetNavPoint` never takes the `FUN_14042fbc0` path. `GetNavPoint` (`FUN_1407053b0`): nil while unset, else `{ tPosition = { x, y, z }, nMapZoneId, strZoneName }` with the map zone's name (left out without the zone; PROVISIONAL: also when its `MapZone.tbl` `flags` bit 0 is set). `GetInteractHintArrowObject` (`FUN_140708120`): `{ eHintArrowType, nExtraData, objTarget }` from world `+0x7f20..+0x7f28`, which world creation sets to None (10, `FUN_1403e1400`); `objTarget` is the number 0 for types 2, 5 and 10 and the unit for type 6. `SetInteractHintArrowObject` (`FUN_140707eb0`): by the argument's class, a challenge (7), path mission (0), public event (3), quest (1, the second argument as extra data, -1 without it) or known unit (6, refused when it and the player are both PvP flagged and it is hostile), else the nav point (8) when it is off the origin, else None (10); PROVISIONAL: public event objectives (4) and the server point (9) are not modelled. Not yet: `GetInteractHintArrowObject`'s target kinds other than a unit |
| `GetCurrentZoneName` / `GetCurrentSubZoneName` (both `FUN_14050bcd0`), `GameLib.GetCurrentZoneId` (`0x1406fb0c0`, world `+0x74ec`) and the `SubZoneChanged` event (`FUN_14053a990`) | Done (`zone.rs`): the client feeds the terrain zone under the player (`Units::set_player_zone`, headless only so far); the name walks `WorldZone.parentZoneId` to the first named zone (`FUN_14053b190`); the event fires 500 ms after the name changes, or at once with an empty name when it stays the same. PROVISIONAL / not built: housing worlds' names, the zone-name override map (world `+0x7560`), the cinematic gate on the event, interiors overriding the terrain, sending 0x063A ZoneChanged. Not yet: `GameLib.GetCurrentZoneMap` (`FUN_1406fb130`, the map-zone lookup `FUN_140448be0` / `FUN_14052ed60`) |
| `AbilityBook` (preloaded, opener `0x140749690`): `GetAbilitiesList` (`FUN_1407478d0` -> `FUN_1403bb990`), `GetNumUnlockedSpecs` (`0x140748ea0`: the action sets whose 0x019D `set_flags` has bit 0, `world + 0x1448`), `GetCurrentSpec` (`0x140748e60`: `world + 0x6DEC` plus one, set by 0x025E `+0xa4` and 0x0175 SpecChanged) | Done (`ability_book.rs`): nil with no player, else an entry per Ability Book ability the tag keeps, built as `FUN_1403bbb90` (combat tags; drops spells with `uiFlags` bit 0, which `FUN_140568540` copies to descriptor bit `0x40000000`) or `FUN_1403bc9a0` (Path, Misc, Mount, VanityPet: `nMaxTiers`, tier promoted to 1, `nTierSpellId`). PROVISIONAL: `nLevelReq` 0, `bCanPurchase` false, no prerequisite lock, no `world + 0x1460` tier override, raw texts; the description and tier texts are matched to `Spell4` / `Spell4Base` columns by meaning |
| `GameLib.SetWorldTooltipContainer` / `GetWorldTooltipContainer` (`FUN_140704c00` / `FUN_140704ce0`) | Done (`window.rs`): the in-game UI's (`world + 0x7340`) world tooltip window, kept on the `UiHost`; a non-window clears it. **PROVISIONAL**: `FUN_1400d42f0(window, 1, 1, 4.0)` on the new container is not modelled |
| `GameLib.GetClassInnateAbilitySpells` (`FUN_1406f69e0`) | Done (`innate.rs`): the player's `Class.tbl` innate tiers (`FUN_1405e7330`: actives up to the first 0, with their passives and prerequisites), `nSpellCount` = the first tier plus each next one whose prerequisite passes (`FUN_1405e73e0`), `tSpells` each counted tier's active then passive `Game.Spell`. Prerequisites go through `prerequisite.rs` (`FUN_1404a1ca0` / `FUN_1404a2100`), which evaluates type 1 (level, comparisons `FUN_1404a2090`), type 11 (nested), type 177 (own level) and type 250 (base faction, `FUN_14049c6a0`) only; **PROVISIONAL**: a tier whose prerequisite needs any other type counts as locked |
| `GameLib.IsCurrentInnateAbilityActive` (`FUN_1406f6f00`); 0x019F StanceChanged (`FUN_1403b9530`) | Done (`innate.rs`). The record's current index (`+0x30`) is 4 from 0x019B on, and 0x019F selects a counted tier whose active is non-zero, then fires `StanceChanged`. The native is true when the player holds a target node (`unit + 0x15c8`) of a cast whose spell or root spell is the record's `u32` at `+0x08 + index * 4`. Before any 0x019F, index 4 reads the second passive. **PROVISIONAL**: the cast's vtable `+0x08` is read as its `Spell4` id. The innate bar binding (`FUN_1405c7960`) is not modelled |
| `GameLib.GetAbilityPoints` / `GetTotalAbilityPoints` (`0x1406feb50` / `0x1406feb90`) | Done (`ability_book.rs`): 0x0169's unspent (`world + 0x6DD8`) and total (`+0x6DE0`) points; the staged count `+0x6DDC` is never set, as nothing stages edits yet |
| `AbilityBook.GetTotalPower` / `GetAvailablePower` / `GetAvailableLockedInPower` (`0x140748f00` / `FUN_140748f40` / `FUN_140748f80`) | Done (`ability.rs`, `ability_book.rs`): AMP power from `GameFormula` 942 and the player's level plus 0x025E / 0x01A1's bonus (`FUN_1403cdbf0`), less the `EldanAugmentation.powerCost` of the current spec's 0x01A3 AMPs (`FUN_1403cdd00`). PROVISIONAL: the Primal Matrix bonus (0x06DF, not decoded) is 0, pending AMPs are not kept, and the total is computed on demand rather than stored when the messages arrive |
| `ActionBarButton:GetContent` (`FUN_1406ca170`) | Done for a button with no shortcut (`window.rs`): `strType` (the content type, window `+0x5c0`), empty `strIcon` / `strText`, `bReady = false`. PROVISIONAL: the shortcut lookup (`FUN_1406c5440`), which adds `strText`, `strIcon`, `bReady` and `spell`, is not modelled |
| `IsActionBarSetVisible` (global, `FUN_14050c310`) | Done (`ingame.rs`, `ability.rs`): the nine shortcut bars' shown flags (`world + 0x10C0`) from 0x016C / 0x016B, which also fire `ShowActionBarShortcut` where its count is known; no argument means bar 7, a bar past 8 is false. PROVISIONAL: 0x016C shows a bar without checking `ActionBarShortcutSet.tbl` has the row, and does not fire the event when showing |
| `ActionSetLib` (preloaded, opener `0x140758630`): `GetCurrentActionSet` (`FUN_140758510`), `IsSlotUnlocked` (`FUN_140758020`) | Done (`action_set.rs`): `IsSlotUnlocked` answers 23 with no player, 24 past the `ActionSlotPrereq.tbl` list (one entry per row, `FUN_1404aaba0`), else 1 when the slot's `prerequisiteIdUnlock` is 0 or passes (type 177, the unit's own level `+0x38`) and 2 when it fails. `GetCurrentActionSet`: nil with no player, else slots 0..11 of the current spec's 0x019D action set, each the shortcut's `Spell4Base` id (`+0x118`) or 0; slots 0..7 show only `ClassAbility` spells (`Spell4Base.spell4SpellTypesIdSpellType` 5), 8..11 only others (`FUN_1403c1ea0`). PROVISIONAL: only ability shortcuts (types 4, 6, 13) have a spell; built-in `GCBar` resolution and override spells are not modelled |
| `Tooltip` (opened at startup, `FUN_1406f26c0`): `GetItemTooltipForm`, `GetSpellTooltipForm`, `GetBuffTooltipForm`, `GetHousingBuffTooltipForm` | Done (`tooltip.rs`): all four are `FUN_1406dcea0`, which returns nil, until the ToolTips addon replaces them (`ToolTips:CreateCallNames`) |
| `CollectiblesLib` (preloaded, `0x140768dd0`): `GetMountList` (`FUN_140766e20`) | Done (`collectibles.rs`): the tag-5 `Spell4` rows' bases in row order (spell manager `+0x7f0`), each with its tier-1 spell, `bIsKnown` from the Ability Book's first record, unknown tag-11 mounts left out, the first `effectType` 36 effect's preview ids, the `Creature2` → `UnitVehicle` hoverboard and customization flags, tag 9 rentals, and `Game.Spell` / `Game.PetCustomization` objects. **PROVISIONAL**: the load-time row checks, the Weasel formatting of `strDescription`, the player's spell copies (`world + 0x7d18`) and the effect-type flag check are not applied; `Game.PetCustomization` has no methods |
| `PetCustomizationLib` (preloaded, `0x1406f3de0`): `CanCustomize` (`FUN_1406f3d40`) | Partial (`collectibles.rs`): nothing without a type or for type 3; type 0 true; types 1 and 2 ask the pet customization manager (`DAT_140c65a18` vtable `+0x28`, `FUN_1404ce430`): the spell's first `effectType` 36 effect, its `dataBits00` creature's `UnitVehicle` row, and that row's `flags & 0x4000` clear; other types false. **PROVISIONAL**: only the tag-5 spells' effects are loaded. Not yet: the customization objects and the other natives |
| `HousingLib` (preloaded, `FUN_140737da0`): `SetEditMode` (`FUN_140736a50`), `GetControlMode` (`FUN_140736cb0`), `GetDecorColorOptions` (`FUN_1407324b0`), `IsResidenceOwner` (`0x140731aa0`), `GetResidence` (`FUN_140736230`), `RefreshUI` (`FUN_140733330`), `RequestVendorList` (`FUN_1407363b0`), `GetPlot` (`FUN_140736270`), `IsHousingWorld` (`FUN_140731a20`), `IsOnMyResidence` (`FUN_140731ad0`), `IsOnMyCommunity` (`0x140731b30`), `SetControlMode` (`FUN_140736d30`) | Done for no housing plot (`housing.rs`): `IsHousingWorld` is whether the current world's `World.tbl` type is 2, 5 or 7 (mask 0xa4), false with no row; `IsOnMyResidence` is false with no plot (it compares the plot's owner with the player); `IsOnMyCommunity` is false with no residences listed; `SetControlMode` does nothing with no plot; `GetPlot` returns no value with no residence; `RequestVendorList` sends nothing with no residence; `RefreshUI` fires `HousingPanelControlClose` and `WarPartyBattleClose` (on a warplot map, `World.tbl` type 8, `HousingPanelControlOpen(0, 0, false)` instead; PROVISIONAL residence id 0) when there is a player; `GetResidence` returns no value at all, as the client does with no current residence; `SetEditMode` keeps the edit flag (`*DAT_140c659f0`) and fires `HousingEditModeChanged(bool)` when it changes (`FUN_1404b59b0`); `GetControlMode` is 1 with no plot; `GetDecorColorOptions` lists the dye set at `DAT_140c659f8 + 0xe8` against `ColorShift.tbl`, empty since its filler is not traced (**PROVISIONAL**). `IsResidenceOwner` is whether 0x010E HousingIdentifiers' owned residence id (`world + 0x7508`) is not 0; 0x010E also fires `HousingBasicsUpdated`, and `HousingPrivacyUpdated` when its flags' bit 0x1 changes (`FUN_1403cd6d0`). Not yet: plots, residences, the other natives |
| `CSIsLib` (preloaded, `FUN_140755330`): `IsCSIRunning` (`FUN_140755130`) | Done as the client answers with no interaction at world `+0x7188` (`csi.rs`): always false, since none of the messages that start one are handled. Not yet: the interactions and the other natives |
| `FriendshipLib` (preloaded, `FUN_14070f700`): `GetList` (`FUN_14070ddc0`), `GetById` (`FUN_14070dcc0`), `GetInviteList` (`FUN_14070d6e0`), `GetInviteById` (`FUN_14070d8d0`), `IsLoaded` (`0x14070dfb0`), `IsLocked` (`0x14070dfe0`), `GetSuggestedList` / `GetAccountList` / `GetAccountInviteList` (`FUN_14070f180` / `FUN_14070e880` / `FUN_14070e690`) ; `GetLocations` (`FUN_14070e070` -> `FUN_1405de9c0`: 0x03BF with the identities of the character friends among the table's 1..255 distinct ids; account friends are not tracked, so none are asked for); `GetPersonalStatus` (`FUN_14070e2a0` -> `FUN_1405e2d90`: `nPresenceState`, `strDisplayName`, `strPublicNote` and `bIgnoreStrangerInvites` from 0x03A6, the last also from 0x03A5's bit 1, firing `FriendshipAccountPersonalStatusUpdate`; strings are nil until 0x03A6; the away and busy messages have no traced writer and stay nil; 0x039C's self update is not handled, the account key it compares against is not tracked) | Partial (`friendship.rs`). The friendship manager (`world + 0x6838`) keeps the character entries (list at `world + 0x6a90`) and invites (`world + 0x6a98`), each pushed at the head so the lists read newest first; `nId` is a client counter (`+0x288`) the two share, not the wire uuid. Applied: 0x03BE FriendshipSnapshot (`FriendshipLoaded`, sets `IsLoaded`), 0x03B5 FriendshipAdded (`FriendshipAdd`), 0x03C3 FriendshipRemoved (`FriendshipRemove`, `FriendshipPostRemove`), 0x03CB FriendshipTypeUpdated (`FriendshipUpdate`), 0x03CA FriendshipOnlineStatusUpdate (last-online time), 0x03BA FriendshipInvitesSnapshot (`FriendshipInvitesRecieved(tNewInvites)`), 0x03BB FriendshipInviteRemoved (`FriendshipInviteRemoved`). Entry tables per `FUN_1405dab80`, invite tables per `FUN_1405db6b0`. `IsLocked` is bit 1 of 0x00FE's character flags. The character-info and realm lookups that fill an entry's name, realm, class, path, level, zone, faction and online flag (0x0597 / 0x0599, `FUN_1405e2a30` / `FUN_1405e2c10`) are not built, so those keys show `FUN_1405da9f0`'s defaults or are left out. **PROVISIONAL:** `fLastOnline` / `fDaysUntilExpired` are the received day counts, not counted on from a timestamp. The suggested and account lists are empty (no codecs for their snapshots). Not yet: 0x03C6 / 0x03C9 (no codec), 0x03C4's event, the request natives |
| `CustomerSurveyLib` (preloaded, `FUN_14073d980`): `GetPending` (`FUN_14073db00`), `GetPendingCount` (`FUN_14073dc80`); `CustomerSurveyTypeLib` (preloaded, `FUN_14073c7d0`) | Partial (`customer_survey.rs`). The survey manager (`DAT_140c659e0`) queues 0x033E's `{ survey id, object id }` unless an equal entry is queued, erasing the oldest at 50, and fires `NewCustomerSurveyRequest(count)` every time (`FUN_1404b40b0`). `GetPending(n)` is the `n`th entry as a `Game.CustomerSurvey` (a copy, `FUN_14073c950`), nothing past the end, and all of them for no or a non-positive `n`. `CustomerSurveyTypeLib` returns the `Game.CustomerSurvey` metatable (13 functions at `0x140c5f030`); built: `isCustomerSurvey`, `GetSurveyId` (`+0x00`), `GetObjectId` (`+0x04`), `GetSurveyType` (`CustomerSurvey.tbl` `customerSurveyTypeEnum`), `__eq`. Not yet: `GetTitle`, `GetQuestions`, `GetResults`, `GetComment`, `SetResults`, `SetComment`, `SendResult`, `Cancel` |
| `CharacterTitle` (preloaded): `is` (`FUN_14072c340`), `GetAvailableTitles` (`FUN_14072c690`), `SetTitle` (`FUN_14072c8c0`), `CanUseTitle` (`FUN_14072c960`), `IsActiveTitle` (`FUN_14072ca50`); `Game.CharacterTitle` (`FUN_14066db90`): `__eq`, `GetTitle`, `GetCategory`; `Unit:GetTitle` (`FUN_140652a40`), `Unit:GetTitleOrName` (`FUN_140652b00`) | Partial (`character_title.rs`). The held titles from 0x018B / 0x018A, the active title from 0x0189 (`PlayerTitleUpdate`, `PlayerTitleChange`, `UnitTitleChanged`); usable as `FUN_1403d6d10`; listed when usable or without `playerTitleFlagsEnum` bit 4; `SetTitle` sends 0x078E; `GetTitle` renders `localizedTextIdTitle` with the player as `self`. A named unit's title text (`unit + 0x170`, `FUN_14045b6f0` from 0x0262 and 0x0189) is the row's `localizedTextIdName` with the unit as `self`; `Unit:GetTitle` is nil until it is set and "" for a missing unit. PROVISIONAL: `world + 0x6490` taken as the player's vehicle. Not yet: `AlertTitle`, `GetForUnit`, `GetSpell`, `GetLifetime`, `CannotRemove` |
| `Unit:GetGuildName` (`FUN_140660bd0`), `Unit:GetGuildType` (`FUN_140660c80`) | Done (`unit_identity.rs`). The tag (`unit + 0x90`, nil when its name was empty) and type (`unit + 0x98`, nil while 0) from a player's 0x0262 kind-20 body and from 0x04AE UnitGuildNameplateChanged (`FUN_14045b940`, fires `UnitGuildNameplateChanged(unit)`). Kind 23's are not decoded |
| `Unit:GetUnitProperty` (`FUN_140651850` -> `FUN_140651400`) | Done (`unit_property.rs`). A player's (kinds 20, 23) property with a `UnitProperty2.tbl` row flagged 0x20 or 0x40: `{ idProperty, fValue, fBase, strDisplayName, nTooltipDisplayOrder }` when the row has 0x4 and not 0x8, else `{}`; nil otherwise. `fBase` is 0x0262's / 0x093A's `base_value` (`FUN_140466a90`). PROVISIONAL: a property no message set reads its value as its base |
| `Unit:GetEffectiveItemLevel` (`FUN_14065c700`) | Partial (`unit_identity.rs`): the local player's equipped-item average (`FUN_1403a7c50`, `item::average_item_level`); nil for a missing unit. PROVISIONAL: any other unit's `unit + 0xd4c` is not set, so reads 0 |
| `AchievementsLib` (preloaded, opener `0x14074ff00`): `GetAchievementPoints` (`0x14074fe60`) | Partial (`achievement.rs`). 0x00AE AchievementList and 0x00AF AchievementUpdate apply each record as `FUN_140643f00` does: a new entry needs an `Achievement.tbl` row, a revoke erases one, and a completed record (non-zero `value_c`) adds 10 / 25 / 50 for `achievementPointEnum` 1 / 2 / 3 (none with `flags` bit 2) to the character's points (`world + 0x7f74`), or the guild's (`+0x7f78`) with `flags` bit 4. Not yet: the `Game.Achievement` objects, the other natives and the events `FUN_140643f00` fires |
| `AchievementsLib.GetAchievementCategoryTree` (`FUN_14074e4f0`) | Done (`achievement.rs`): the category tree (`mgr + 0x88`, built at load by `FUN_1406431b0` / `FUN_140644c60` from `AchievementCategory.tbl` in table order under `achievementCategoryIdParent`), three levels as `{nCategoryId, strCategoryName, tGroups = {{nGroupId, strGroupName, tSubGroups = {{nSubGroupId, strSubGroupName}}}}}`, keeping the categories `FUN_1406449a0` collects: those of the manager's entries (rows with `percCompletionToShow` not above 0 from creation, `FUN_14048c540`, and the server's) whose `flags` lack bit 1 and match the argument on bit 2 (guild), whose root category (`FUN_140644d30`) is not 5 or 46 and whose `prerequisiteId` passes, with every category above. PROVISIONAL: a prerequisite the checker here cannot evaluate fails |
| `AchievementsLib.GetRecentCompletedAchievements` (`FUN_14074d090`) and the `Game.Achievement` object | Partial (`achievement.rs`): the recent list (`mgr + 0x100`) gains each applied record with a completion time whose row lacks `flags` bit 1 and is not under root category 5 or 46, duplicates included, sorted newest first (`0x140642c30`); the getter returns up to `nMax` (5) of the kind `bGuild` asks for that are still in the map. `Game.Achievement` answers `GetId`, `GetName` / `GetDescription` / `GetProgressText` (the row's texts), `GetCategoryId`, `IsComplete`, `GetPoints`, `GetParentTier` / `GetChildTier` (`achievementIdParentTier`; the child is the first row naming it, in table order), `IsGuildAchievement`, `IsChecklist` (`FUN_1406428d0` kinds 1, 3, 5), `IsCurrencyShown` / `GetCurrencySystem` (type 0x4B, `objectId`) and `__eq`. PROVISIONAL: the title's player substitution is not applied; equal completion times keep their order. Not yet: the counts, checklist items, date, rewards and category names |
| `AchievementsLib.GetAchievementsForCategory(nCategoryId, bIncludeSubcategories, bGuild)` (`FUN_14074d400` -> `FUN_140644610`) | Done (`achievement.rs`): the manager's entries in id order that pass the category tree's filter (`flags` bit 1 clear, bit 2 matching `bGuild`, root category not 5 or 46, prerequisite) and whose category is `nCategoryId`, or with the second argument has it among its ancestors, as `Game.Achievement` objects |
| `HazardsLib` (preloaded, `FUN_140754df0`): `GetHazardActiveList` (`FUN_140754600`) | Partial (`hazard.rs`). The hazard manager (`DAT_140c659a8`) keeps a record per `Hazard.tbl` row (`FUN_1404a5620`), the active hazards from 0x010A HazardStateUpdate by id (`FUN_1404a63a0`; 0x0109 HazardNotify action 1 removes one, 3 all) and 0x010B's (scale, offset) pairs by hazard id and by type (`FUN_1404a67a0`). The list gives, in id order, each active hazard with a row: `nId`, `eHazardType` (the row's `hazardTypeEnum`), `fMeterValue`, `fMaxValue` (`FUN_1404a60e0`: `id_scale * type_scale * max + id_offset + type_offset`), `strTooltip` (`localizedTextIdTooltip`) and, with `flags & 0x80`, `tMeterThresholds` (`meterThreshold00-02`). **PROVISIONAL:** scale 1, offset 0 before any 0x010B. Not yet: `GetHazardDisplayString` (`FUN_140754ce0`, a name map at `+0x68`), the `HazardEnabled` / `HazardRemoved` / minimap events |
| `MacrosLib` (preloaded, `FUN_140747770`): `GetMacrosList` (`FUN_140746ce0`) | Partial (`macros.rs`): the global macros and the player's own (`FUN_140778290`: `+0x04` set, or `+0x50` the character name), in id order, as `{ nId, strName, strSprite, bIsGlobal, arCommands }` (`FUN_1407469d0`). The client reads and saves them in the local `LocalMacros.xml`; no message carries them. **PROVISIONAL**: that file is not read yet, so the list is empty, as for a character without it. Not yet: creating, saving and running macros, and the icon list |
| `LeaderboardLib` (preloaded): `GetLeaderboard` (`FUN_14076dc20`), `GetNextUpdate` (`FUN_14076dac0`) | Partial (`leaderboard.rs`). The PvP boards 0-6 (`DAT_140c65a40`) keep the last 0x057A PvpLeaderboardData of their type (`FUN_1404d3cd0`, which fires `LeaderboardUpdate(eType)`). A board without a snapshot or with one over an hour old by the UTC clock (`FUN_1404d3820`) sends 0x0799 PvpLeaderboardRequest, at most once per 5 s (`FUN_1404d3b40`), and answers `{ bUpdateRequested, bReady = false }`; a fresh one `{ bReady = true, eType, tEntries, tOwnEntry }`, entries `{ nRank, nLastRank, strName, eClass, nRating, tTeamMembers }`. `tOwnEntry` (`FUN_14076d880`) is the character's name when the player's class is the battleground board's, else text 0x6d975 "---", with the rank, last rank and rating of the entry with the character's id. `GetNextUpdate` is text 0xba5b6 with the time left, or 0xba5b7 once stale. **PROVISIONAL:** `$1t` written as `h:mm:ss`; the arena board's own entry (the player's 3v3 team) stays "---". Not yet: the PvE boards 7-9 and their 0x079A request (answer nothing) |
| `CostumesLib` (preloaded): `GetCostumeIndex` (`0x1407632c0`), `GetCostumeCount` (`0x140763220`), `GetCostumeMaxCount` (`FUN_140763130`) | Partial (`costume.rs`). `GetCostumeIndex` is the active slot `world + 0xa40` (0x025E CharacterInitialize `+0xd8`) plus 1, 0 for none; `GetCostumeCount` the reward property `CostumeSlots` (11, object 0) from 0x092C when an integer; `GetCostumeMaxCount([nTier])` the static `CostumeSlots` at that tier (the highest when omitted), counting entitlements. The static per-tier properties (`reward_property.rs`) are built as `FUN_140436310` does from `RewardPropertyPremiumModifier.tbl`: the premium system's rows by tier, flag 1 carried to the higher tiers (`FUN_140436700`), entitlement rows adding `Entitlement.maxCount` (`FUN_1403aaba0`), combined by `RewardProperty.rewardModifierValueTypeEnum` (`FUN_1403aaec0`: 1 + sum, sum, product). On the West build that is 4 + 8 = 12. Not yet: `SetCostumeIndex` (0x0256), `GetCostume` and the costume records (0x00D9 / 0x00D8), the unlocks and the cooldown |
| `GuildLib` (preloaded): `GetGuilds` (`FUN_14075c0d0`), `IsLoading` (`0x14075c270`: a guild invite is pending, `DAT_140c7de28`; 0x0491 is not handled, so false), `CanCreate(eGuildType)` (`FUN_14075c2a0`: the integer reward property 21 for object 0 plus the one for the type, `FUN_1403abfe0`, is non-zero); `GuildTypeLib.is` (`FUN_140695a60`); `Game.Guild` (`FUN_140695c20`): `__eq`, `GetType`, `GetName`, `IsNameplate`, `GetMemberCount`, `GetOnlineMemberCount` | Partial (`guild.rs`). The list (`DAT_140c7de18`) is kept in descending guild id order (`FUN_1405845f0` / `FUN_1405848f0`): 0x0497 GuildSnapshot adds or updates each guild, drops the unlisted ones, fires `GuildChange` and then `GuildMessageOfTheDay(guild)` per added guild with a message (`FUN_140583ca0`); 0x0493 GuildJoined adds or updates (`FUN_140584190`); 0x0495 GuildLeft removes by id (`FUN_140584b00`). A `Game.Guild` holds the id; its getters answer nothing once the guild has gone. Not yet: the roster, ranks, bank, perks, logs, the other guild messages and the guild chat channels; the other `Game.Guild` methods raise errors naming them |
| `ChatSystemLib` (preloaded): `GetEmotes` (`FUN_1407312b0`), `GetChannels` (`FUN_140730890`); `Game.ChatChannel`: `__eq`, `GetUniqueId`, `GetName`, `GetCommand`, `GetAbbreviation`, `GetAlternate`, `GetType`, `IsCustom`, `IsOwner`, `IsModerator`, `IsMuted`, `CanSend`, `SetProfanity`, `GetProfanity`, `SetData`, `GetData` | Partial (`chat.rs`). Channels: the manager's setup (`FUN_140404ee0`) builds one per `ChatChannel.tbl` row with flag 0x8 and not 0x80 (unique id 0), kept sorted by (type, unique id); `GetChannels` lists them without flag 0x100 rows as (type, unique id) handles (`FUN_140433380`). The channel's texts are the row's `localizedTextIdName` / `Command` / `Abbreviation` / `Alternate00-01` (`FUN_140401690`); `GetUniqueId` is `type + (unique id << 32)` as `%llu`; `CanSend` is `FUN_140401cb0` (row flag 0x4, then the party / instance group checks; guild types false without guilds; custom: member flags `& 0xc` clear). Not yet: joinable channels from 0x01BC, guild channels (`FUN_140403e90`), 0x01DA's zone names, `Send`, `Post` and the member natives. Emotes: The chat manager's setup (`FUN_1404050c0`) pushes, for each `Emotes.tbl` row in row order, the text of `localizedTextIdCommand` (row `+0x40`, read with `FUN_14034bdd0`, which gives the empty string for an id with no text) onto the vector at `+0x38`; `GetEmotes` returns that vector as a sequence, empty strings included (`ChatLog` skips them). Not yet: every other native (the chat channels, messages and slash commands) |
| `MailSystemLib` (preloaded, `FUN_1406b5f60`): `is` (`FUN_1406b5d90`), `GetInbox` (`FUN_1406b45e0`), `IsThereUnreadMail` (`FUN_1406b4c70`); `Game.MailSystem:GetIdStr` (`FUN_1406b4420`) | Partial (`mail.rs`). The inbox (`world + 0x6be8`) in descending mail id order: 0x05A3 MailList inserts the ids not there yet (`FUN_140629c20`), 0x05A7 MailRemoved takes one out. `GetInbox` lists message objects holding the id; `IsThereUnreadMail` is any mail without flag 0x02; `GetIdStr` is the held id as `%I64u`. Not yet: `GetMessageInfo` (`FUN_1406b33f0`) and the other message methods, the `AvailableMail` / `UnavailableMail` events, 0x05A2 / 0x05A8, `AtMailbox` and the requests (`spec/protocol/_MAIL.md`) |
| `LiveEventsLib` (preloaded, `FUN_1406f3ad0`): `GetBonusLiveEventList` (`FUN_1406f37f0`) | Partial (`live_event.rs`). The client lists the started live events (map at `DAT_140c65988 + 0xd8`) whose `LiveEvent.tbl` row has flag 0x20, as `LiveEvent` objects (`FUN_1406b91f0`). No message that starts a live event is specified yet, so the list is always empty. Not yet: those messages, the `LiveEvent` object, `GetVisibleLiveEventList`, `GetActiveLiveEvents`, `GetLiveEvent` |
| `AlienFxLib` (preloaded, `FUN_1404ea090`): `CanUse` (`0x1404e9290`), `IsReady` (`0x1404e9300`) | In game (`alienfx.rs`): false, as the client answers with no AlienFX manager started (`DAT_140c63658 + 0x2c` / `+0x28`); Openstar has no AlienFX runtime. The other natives are the catalogue's errors |
| `Sound` (eager, `FUN_140121730`): `Play` (`FUN_1401218f0`), `PlayFile` (`FUN_140121970`) | In game (`sound.rs`): `Play(id)` (an integer, 0 when absent) and `PlayFile(path)` (a string) queue `SoundRequest`s the host drains (`SoundLib::drain`); the headless client logs them. The constants are the catalogue's `SoundUIContext` rows. PROVISIONAL: there is no sound system, so the `SoundUIContext` lookup and the path resolution are left to whoever plays them. PreGame keeps the client's stand-in |
| `GameLib.GetPlayerTaxiUnit` (`FUN_1406f7190` -> `FUN_14039def0`) over riders and vehicles | Done (`vehicle.rs`): 0x086F VehiclePassengerAdd (`FUN_14047b820`), 0x08C7 VehiclePassengerRemove (`FUN_14047b9b0` / `FUN_14047bac0`) and 0x089B UnitMountLink (`FUN_14047b710`) keep each rider's link (`unit + 0xc0..+0xc8`) and each vehicle's seats (`unit + 0x190`), and fire `Mount(bool)` for the local player; the taxi is the ridden unit when its kind is 9. PROVISIONAL / not done: 0x0262's inline passengers, postures, camera and sounds, the vehicle's `vtable + 0x20` check, and whether a detaching 0x089B fires `Mount(false)` |
| `GameLib.GetPlayerMountUnit` / `GetPlayerVehicleUnit` / `GetPlayerGenericVehicleUnit` (`FUN_14039de90` / `FUN_14039df50` / `FUN_14039dfb0`, `spec/protocol/_VEHICLES.md` §1.1) | Done (`vehicle.rs`): the unit the player rides when its kind is 7, 3, or any of 3 / 7 / 9. PROVISIONAL: the generic check (`vtable + 0x20`) is taken as those three kinds |
| `Unit:IsMounted` (`FUN_140661900`), `Unit:IsInVehicle` (`FUN_140661880`) | Done (`vehicle.rs`): whether the unit rides (`unit + 0xc0`) a known unit of kind 7 (a mount) / 3 (a vehicle) |
| `Unit:GetVehicle` (`FUN_140659010`), `Unit:GetUnitMount` (`FUN_140661b90`) | Done (`vehicle.rs`): the unit it rides (`unit + 0xc0`) when known; `GetUnitMount` only for a mount (kind 7). PROVISIONAL: the mount's `vtable + 0x20` check is taken as true |
| `Unit:GetClusterUnits` (`FUN_140652dd0`) | Done (`cluster.rs`): the other units of its cluster (0x0262 `variant_108` tag 1, keyed with the faction), in join order; empty without one, nil for a missing unit. PROVISIONAL: the key's faction is the unit's at registration |
| `GameLib.GetTextTypeMaxLength` (`FUN_1407014c0`) | Done (`user_text.rs`): the bound `FUN_1403e0b60` sets for each of the 29 `CodeEnumUserText` types (type 27 from `GameFormula` 1213, 500 000 without it), less one; nothing for a type outside `0..=28`. PreGame's `GetTextTypeMaxLength` is still its PROVISIONAL stand-in (24) |
| `GameLib.IsTextValid` (`FUN_1407013d0`) | Done (`user_text.rs`): the validator `FUN_1403e1170` with each type's flags and minimum length from `FUN_1403e0b60` (spaces, line breaks, `_`, a letter first, capitalisation, letters/digits only, the accented letters of `FUN_1403e09d0`, the characters `FUN_1403e0ae0` refuses). PROVISIONAL: the word filter (third argument) is not loaded, so every word passes, and the closing `IsTextUnicode` statistics test is taken to pass |
| `GameLib.GetDefaultRecallCommand` / `SetDefaultRecallCommand` (`FUN_1406fbf10` / `FUN_1406fbed0`) | Done (`recall.rs`): the stored recall command, `BindPoint` (18) at start-up (`FUN_1403e1400`); the setter keeps only the five `CodeEnumRecallCommand` values (mask `0x302c0000`) |
| `GameLib.HasBindPoint` / `GetBindPoint` (`FUN_1406fbe80` / `FUN_1406fbcf0`) | Done (`recall.rs`): the bind point from 0x025E `+0xd4` and 0x016D; `HasBindPoint` is whether `BindPoint.tbl` has its row, `GetBindPoint` renders text 173882 (the row's name, or `Unbound`). PROVISIONAL: that text's `$?b/.../.../;` conditional is read from the text, not from the formatter |
| `GameLib.GetStuckCooldowns` (`FUN_140700480`) | Done (`recall.rs`, `combat_state.rs` `spell_cooldown`): `{[1..3] = {fCooldownPercent, fCooldownTime}}` for RecallBind, RecallHouse and RecallDeath, over the recall spells of `GameFormula` 0x3cb / 0x3cc / 0x3e2 `dataint0` (49881 / 49882 / 52577 without the rows): the fraction of the longest running spell or group cooldown gone and its seconds left. PROVISIONAL: the global cooldown, the casting short-cut and the innate spell swap of `FUN_1405650e0` are not modelled |
| `GameLib.GetReputationLevels` (`FUN_1406fe760`) | Done (`reputation.rs`): nil without a world, else `{strName, nMin, nMax}` for levels 5 (Neutral) to 10 (Beloved), keyed from 1; names are texts `0x3039 + level` (`FUN_140616130`), thresholds the client's fixed 0/2000/4000/8000/16000/32000 (`FUN_1407a2950`), `nMax` the next level's (Beloved's own). |
| `GameLib.GetRapidTransportDestinationsForWorld` (`FUN_140707640`) | Done (`taxi.rs`): the world's `TaxiNode.tbl` rows (type not 1, with a `WorldLocation2` row, in `ID` order), without `flags` 0x2 / 0x4 and of the player's faction; `idNode`, `eType`, `strName`, `bUnlocked` (flag 0x1 or `autoUnlockLevel`), levels, `bRapidTransportAllowed` / `bTransportAllowed` / `bTaxiAllowed`, `monCostRapidTransport` and `monAltCostRapidTransport` (credits from `GameFormula` 1310 / 952 and the distance, account currency 9 during the 82922 cooldown), `tLocation`, `idMapZone`. PROVISIONAL: the player's faction is its initial faction. |
| `GameLib.GetRapidTransportCooldown` (`FUN_1407076d0`) | Done (`taxi.rs`): the seconds left on the player's kind-1 cooldown whose id is `GameFormula` 1307 `dataint0`, 0 without one or a player |
| `GameLib.GetLevelCap` (`FUN_1407057e0`), `GetUnlockedLevelCap` (`FUN_140705830`), `GetTeleportIlliumSpell` (`FUN_1406fbf40`), `GetTeleportThaydSpell` (`FUN_1406fbf90`), `GetPlayerBaseFaction` (`FUN_1406f6690`), `GetClassName` (`FUN_1406f68a0`) | Done (`player_info.rs`): `GameFormula` 145 `dataint0` (50 without it); 145 with entitlement 10, else 1098 (1 without the row, nil without the unit store); a `Game.Spell` of `GameFormula` 1112 / 1111 `dataint0`; the player's initial faction (nil without a player); `Class.tbl` `localizedTextId`, or `localizedTextIdNameFemale` for form 1, text 249089 for an unknown class, nil for a missing text |
| `GameLib.GetMoneyTradeLimit` (`FUN_1406f7d60`) | Done (`gamelib.rs`, `money.rs`): nil unless reward property 20 is a nonzero integer, else credits of world `+0x1670` (0x025E `+0x88`, 0x0919 type 30) |
| `GameLib.GetGameCommand` (`FUN_140702c60`) | Done (`game_command.rs`): nil without a player, past 35 or for the empty slots 7/22/24/25; `nGameCommandId`, `strName` (`FUN_1405b2fe0`: a text per command, the path action and scanbot by path, else "Unknown game command"), `eActionType` (1 gadget, 3 others), `strIcon` (each class's vtable `+0xb0`), `splAbility` for Sprint (`GameFormula` 415). PROVISIONAL: Sprint states 1/2; no `itemAbility` / `splAbility` for the gadget, default attack and class innate. |
| `GameLib.AreQuestUnitCalloutsVisible` / `ToggleQuestUnitCallouts` / `AreSettlerStructureCalloutsVisible` / `ToggleSettlerStructureCallouts` (`0x1406f6260` / `FUN_1406f6230` / `0x1406f62f0` / `0x1406f62c0`) | Done (`callouts.rs`): the callout object's eleven hidden flags, all clear at game set-up; the quest toggle flips all of them (the settler one too) and fires `QuestCalloutToggle` (PROVISIONAL: with no arguments), the settler toggle flips its own |
| `GameLib.SetSharedChallengePreference` (`FUN_1407055b0`) | Done (`preference.rs`): sends 0x012B SetPlayerPreferenceOption `{ option_type: 1, value }`; keeps nothing |
| `GameLib.IsIgnoringDuelRequests` / `SetIgnoreDuelRequests` (`0x140701260` / `FUN_140701290`) | Done (`character_flags.rs`): bit 3 of the character flags from 0x00FE (which fires `CharacterFlagsUpdated`); the setter sends 0x0170 only when the bit would change and waits for the server's 0x00FE |
| `GameLib.GetDuelState` / `GetDuelOpponent` / `InitiateDuel` / `AcceptDuel` / `DeclineDuel` / `ForfeitDuel` (`0x1407011e0` / `FUN_140701210` / `FUN_140701120` / `FUN_140701150` / `FUN_140701180` / `FUN_1407011b0`) | Done (`duel.rs`): the duel state and opponent at `world + 0x6ee4` / `+ 0x6ee0`, kept from 0x0896 / 0x0893 / 0x0895 / 0x0894 with the events `DuelStateChanged` (`"iU"` or `"i"`), `DuelAccepted` (GameFormula 896), `DuelLeftArea` (GameFormula 953, 0x0114) and `DuelCancelWarning` (0x00C1). Initiate sends 0x00EC; accept and decline send 0x00E8 / 0x00E9 while waiting to accept; forfeit sends 0x00EA while dueling. **PROVISIONAL**: the chat lines and `FUN_14055bac0` are not modelled. |
| `GameLib.GetGuildHolomarkVisible` / `CanShowGuildHolomark` / `GetGuildHolomarkDistance` (`FUN_1406f9e90` / `FUN_1406f9db0` / `0x1406f9fb0`) | Done (`character_flags.rs`): holomarks 0 and 1 need the integer reward property 28 (`FUN_1403abfe0`), then show while character flag bit 5 / 6 is clear; holomark 2 shows while bit 7 is clear; others raise "bad GuildHolomark". `CanShowGuildHolomark` is the property for 0 and 1, true for 2; the distance is bit 9 |
| `Apollo.GetConsoleVariable` (`FUN_14011eb60`) built-in variables; `Unit:GetPlayerMovementSpeed` (`FUN_140661c40`) | Done for the `hud.*` group and `player.moveSpeed` (`FUN_14093ddc0`, default 2 `Sprint`, which `GetPlayerMovementSpeed` answers for any known unit, nil otherwise) (`cvars.rs`): the defaults their static initializers set (`FUN_140942280` .. `FUN_140942ba0`): `hud.myUnitFrameDisplay` 1, `hud.healthTextOnMouseOver` true, the other `hud.*Display` options 0. Other names stay nil until traced; the player's saved settings are not loaded |
| `Unit:GetBasicStats` (`0x1406505d0`) | Done (`unit.rs` `basic_stats`): nil unless the unit is known and of kind 3, 7, 20 or 23; else `strName`, `nLevel` (`+0x38`), `nEffectiveLevel` (`+0x3c`), `nHealth` / `nMaxHealth` (not for kind 23), `nResource0..10` (`+0x21c`), `nResource*min` 0 and `nResource*max` (`ResourceMax_i`), and the death penalty from `world + 0x1b48/0x1b50` (`FUN_1403c9640` / `FUN_1403c9740`): `bShouldShowDeathPenalty`, `nPercentageOfDeathPenaltyTimer`, and `nDeathPenaltyMinutes` / `nDeathPenaltySeconds`, which the client takes as the ms left / 60 and % 60. PROVISIONAL: the `unit + 0x28` flags that hide the levels, health or resources are not modelled |
| `Unit:IsRallied` (`0x140654160`), `Unit:IsMentoring` (`0x1406540c0`) | Done (`unit.rs`): false for a missing unit or one with no effective level (`unit + 0x3c`); else whether the current world's `World.tbl` `type` (the row `FUN_1403e70d0` stores at `world + 0x7258`, `+0x14`) is non-zero (rallied) or zero / unknown (mentoring). The world id is `GameInfo::world_id`, which `GameLib` attaches as Lua app data when it is registered (`ApiModule::attach`) |
| `GetXp` (`0x14050cac0`), `GetXpToCurrentLevel`, `GetXpToNextLevel`, `GetXpPercentToNextLevel`, `GetRestXp`, `GetRestXpKillCreaturePool` (`FUN_14050cbf0`), `GetElderPoints`, `GetPeriodicElderPoints` | Done (`xp.rs`): `world + 0x1678..+0x1690` from 0x025E (`+0x90..+0xa0`), 0x01AC (`FUN_1403c8760`: XP added, rested part taken from the pool) and 0x01A4 (both Elder Point totals, `ElderPointsGained(base, rested)`); the level progress as `FUN_1403c6d80` recomputes it over `XpPerLevel.tbl` (`FUN_140029820`'s binary search over rows `0..=GameFormula[145]`), firing `UI_XPChanged(xp, levelStart, toNext, restXp)`; the kill pool is the rest pool times `1 / GameFormula[341].datafloat0 + 1`. **PROVISIONAL**: 0x01AC's `ExperienceGained` events and both messages' floaters are not raised |
| `GameLib.GetLevelUpUnlock` (`FUN_1407032b0`) over the level-up unlock manager (`DAT_140c659d8 + 0x48`, `FUN_1404b0e10`) | Done for unlocks without a prerequisite (`level_up.rs`): the `LevelUpUnlock.tbl` row as `nId`, `nSystem`, `nLevel`, `nType`, `strHeader` (`LevelUpUnlockType.localizedTextId`), `strDescription`, `strIcon`, `nExtraData` (`levelUpUnlockValue`), `bViewed` (in the viewed set, `FUN_1404b39c0`); an unknown id gives no values. The table's entries apply to any path and class (`FUN_1404b36e0` sets 4 / 0x17); the manager's own path-reward and `SpellLevel.tbl` entries (`FUN_1404af8c0`) are not built. PROVISIONAL: the description is not run through the markup builder. An unlock with a prerequisite goes through the prerequisite checker (`FUN_1404a1ca0`, `prerequisite.rs`): it does not apply without a player or when the check fails, and raises when the prerequisite needs a condition type not built. Not yet: types, marking viewed |
| `GameLib.GetPendingLevelUpUnlocks` (`FUN_1407033e0`, `FUN_1404b0e70`) | Done (`level_up.rs`): no values without a player or without this character's pending set (`DAT_140c659d8 + 0x88`); otherwise the set gains every unviewed, applicable unlock at a level from 1 up to the character level (system 0) or the active path's level (system 1, `FUN_140575870`), and its unlocks come back sorted by level as a 1-based list. The pending and viewed sets are client-local (`LevelUpUnlocks.xml`, `FUN_1404b1bb0` / `FUN_1404b2680`) and a character's set is otherwise made by `GetUnlocksForLevel`; the file is not read or written, so there is no pending set until then, as on a fresh client. PROVISIONAL: the sort is taken as stable |
| `GameLib.IsLevelUpUnlockViewed` / `MarkLevelUpUnlockViewed` / `ResetLevelUpUnlocks` (`FUN_140703a00` / `FUN_140703aa0` / `FUN_140703b10`) | Done (`level_up.rs`): a non-zero id in the viewed set; marking (with a player, `FUN_1404b10f0`) adds a truthy id to the viewed set and drops it from the character's pending set, or removes it from the viewed set, and hands its last argument back; reset (`FUN_1404b11b0`) empties the viewed set and drops the pending sets. The client saves `LevelUpUnlocks.xml` after each; not done here. |
| `GameLib.GetUnlocksForLevel` (`FUN_140703900`, `FUN_1404b1290`) | Done (`level_up.rs`): `(nLevel, nSystem, bPeek)`, level and system defaulting to 0 and `bPeek` true unless nil or false. No values for a system past 1, or without `bPeek` and a player; otherwise the applicable unlocks (`FUN_1404af7d0`) of that system at `nLevel` then at level -1, sorted by level, as a 1-based list of unlock tables. Without `bPeek` each joins this character's pending set (made when missing) and the level -1 ones the viewed set. PROVISIONAL: the level `FUN_1404af7d0` puts in the prerequisite context (`+0x1c`) is not used |
| `GameLib.RequestRewardUpdate` (`FUN_1407091e0`) over the reward rotation manager (`DAT_140c65c20`) | Done (`reward_rotation.rs`): an integer argument (`FUN_140056d60`, `luaL_checkinteger`); for a content type below 7, 0x07CC RequestRewardRotationUpdate goes out unless that type's send limit drops it (`FUN_140636ba0`: one send per 1000 ms, set by `FUN_140635840`), as `ClientRequest::RequestRewardUpdate`. PROVISIONAL: the manager is taken to exist whenever a unit store is attached; a negative type sends nothing. Not yet: `GetRewardRotation`, `GetRewardRotations` and the rotations |
| `GameLib.GetLocalTime` (`FUN_1406f7920`) and `GameLib.GetServerTime` (`FUN_1406f78b0`) | Done (`wall_clock.rs`): the table `FUN_1406f7570` builds from a `SYSTEMTIME` (`nYear`, `nMonth`, `nDay`, `nDayOfWeek` = `wDayOfWeek + 1`, `nHour`, `nMinute`, `nSecond`, and `strFormattedTime` from `GetTimeFormatW` when it succeeds). `GetLocalTime` is Win32 `GetLocalTime`; `GetServerTime` is `GetSystemTimeAsFileTime` plus the offset 0x0117 CharacterList sets (`FUN_140021540`, `DAT_140c658b8`), 0 before any list. The host attaches a `WallClock` to `GameInfo` (the client's is `crates/client/src/wall_clock.rs`); without one both raise. PROVISIONAL: the time format's locale is `LOCALE_USER_DEFAULT` (the client's `DAT_140c7aac0 + 0xc` is not traced); a server time `FileTimeToSystemTime` refuses gives all zeros |
| `GroupLib` (preloaded, `FUN_140744d60`) over `CGroupManager` (`world + 0x6c10`, `spec/protocol/_GROUPS.md`): `InGroup` (`0x140742450`), `InRaid` (`0x140742480`), `InInstance` (`0x1407424d0`), `AmILeader` (`0x140742510`), `GetMemberCount` (`0x140742580`), `GetGroupMaxSize` (`0x1407425c0`), `GetInstanceDifficulty` (`0x140743ee0`), `GetLootRules` (`0x140744210`), `IsReadyCheckOnCooldown` (`0x140743d30`), `GetGroupMember` (`0x1407426d0`) | Partial (`group.rs`). `Units::apply` keeps the primary and secondary groups from 0x0427 GroupJoined (`FUN_140602320`, `Group_Join`), 0x042D GroupLeft (`FUN_140602ae0`, `Group_Left`), 0x0405 / 0x0450 member add and remove (`FUN_1406026e0` / `FUN_1406027e0`, `Group_Add` / `Group_Remove`; members sorted by `FUN_14079ee60`, rejected when full or present, cross-faction flag 0x100 recomputed as `FUN_14079ec20` does), 0x0447 leader (`Group_MemberPromoted`), 0x0410 flags (`Group_FlagsChanged`), 0x0462 max size, 0x0414 difficulty, 0x042F loot rules (`FUN_140603560`, `Group_LootRulesChanged`; `GetLootRules` without a group answers 1 / 2 / 3 / 0) and 0x044C ready check (`FUN_140603970`: `Group_ReadyCheck(nMemberIdx, strMessage)` and a `GameFormula` row 1128 timer, 60 s without the row, that `Units::set_clock` ends with `Group_ReadyCheckCooldownExpired`). PROVISIONAL: 0x0462 and 0x0414 fire no event (the client marks a queue at addons `+0x11b8` instead). `GetGroupMember` builds `FUN_1406054d0`'s table: the leader at index 1 and the other members in slot order, `nMemberIdx`, `nOrder`, ids, name, path, `bIsLeader`, `bIsOnline` (flag 0x8 clear) and the 15 named flag bits of `member + 0x08` (`PTR_DAT_140c39100`, bit 0 named ""); PROVISIONAL: the race and class names are empty and the effective level, vitals, marker and mentoring fields 0 / empty, since the store keeps neither the member's live unit nor the record's `+0x78..+0x128`. Not yet: `GetUnitForGroupMember`, member flags and stats (0x0437, 0x0466), invites, marks, mentoring and the requests |
| `MatchingGameLib` (preloaded, `FUN_140768e00`) over `CMatchingManager` (`DAT_140c65b98`, `spec/rules/group-finder.md` §1.1): `GetQueueEntry` (`FUN_14076a080`), `GetPvpMatchState` (`FUN_140769a00`), `IsInGameInstance` (`0x14076a800`), `IsFinished` (`0x14076a7c0`), `IsRoleCheckActive` (`0x14076a950`), `IsPendingGame` (`0x14076a870`) | Partial (`matching.rs`). `Units::apply` keeps the current match's map (`+0x108`), type (`+0x10c`), role check and instance / finished flags from 0x05C6 MatchJoined (`FUN_1405c4140`), 0x05BF MatchEntered, 0x05C0 MatchExited, 0x05BE MatchFinished, 0x05DC MatchLeft (`FUN_1405c1850`) and 0x05E3 QueueState (`FUN_1405c3e40`), with their events. `GetQueueEntry` and `GetPvpMatchState` give nil with no current match, as the client does; with one they raise, since the `Game.MatchMakingEntry` object (`FUN_14073a540`) and the `MatchingGameMap` / `MatchingGameType` rows are not built. The queue entries (`+0x40`) come from 0x05E3's queued bits (`FUN_1405c0760`, with `MatchingLeaveQueue`) and 0x05DF QueueJoined (`FUN_1405c0b80`, with `MatchingJoinQueue`). `IsPendingGame` is whether the ready timer (`+0xc0`, `GameFormula` 618) runs or an ally or enemy is still to accept (`+0xac`, `+0xb4`), from 0x05CA MatchReady (`FUN_1405c39f0`), 0x05C4 MatchReadyInProgress (`FUN_1405c3af0`), 0x05CC PendingMemberUpdate (`FUN_1405c3c00`), 0x05BC MatchReadyCancel (`FUN_1405c3c90`), 0x05C6, 0x05E1 QueueResult (`FUN_1405c3d30`) and the timer's end (`FUN_1405c4260`), with their events. Not yet: `GetPendingInfo` and the ready response, PvP state (0x05E8), votes, replacements, penalties and requests |
| `MatchMakingLib` (preloaded, `FUN_14076acb0`): `IsQueuedForMatching` (`0x14076c300`), `IsQueuedAsGroupForMatching` (`0x14076c340`), `GetPvpSeason` (`FUN_14076c1e0`), `GetMatchMakingEntries` (`FUN_14076b940`) | Done (`matching.rs`, `content_finder.rs`): whether a queue entry (`DAT_140c65b98 + 0x40`) is not the current match's (`+0x3c`, `FUN_1405bfa40`), and also has the group bit 4 in its options (`+0x40`, `FUN_1405bfac0`). `GetPvpSeason(nSlot = 3)`: `GameFormula` row 0x4ba `dataint0` for slots 0-3, `dataint01` for slot 4, 0 without the row, nil past 4. `GetMatchMakingEntries(eMatchType, bVeteran, bAll)` returns nil for a type past 15. Otherwise it lists, in order: a random entry when `FUN_1405c3790` finds two eligible maps for the type in the startup list `FUN_1405c27f0` builds (`spec/rules/group-finder.md` §2.4); for Arena, Warplot and OpenArena, one entry per offered `MatchingGameType` row of the type; for every other type, one entry per offered `MatchingGameMap` row whose prerequisite passes and whose game type is offered, matches the type and veteran flag, and lacks flag 0x100. Unless `bAll` is set, entries also need the player's level in the game type's range. Types 10-12 carry the world's highest prime level. Not yet: the queue lists, the entries' queue methods, eligibility, penalties, ratings and the queue requests |
| `ContentFinderLib` (preloaded, `FUN_140765f00`): `GetSuggestedContent` (`FUN_140765b00`); `MatchMakingEntry` (preloaded, `FUN_14073a250`): `is` (`FUN_14073a110`); `Game.MatchMakingEntry` (`FUN_14073a540`): `__eq` (`FUN_14073a060`), `GetInfo` (`FUN_14073aa80`), `IsPveGame` (`FUN_14073bbb0`), `IsPvpGame` (`FUN_14073bc20`), `IsRandom` (`FUN_14073beb0`), `IsVeteran` (`FUN_14073bf20`) | Partial (`content_finder.rs`). `matchPvE` / `matchPvP` follow `FUN_140765410`: the `MatchingGameMap.tbl` rows offered (flag bit 0), whose `prerequisiteId` passes for the player and whose `MatchingGameType.tbl` row is offered, of a PvE (`MatchType` 1, 2, 8) or PvP (0, 3..7) type, with the player's level in `[minLevel, maxLevel]`; shuffled with `rand()` (`FUN_140766220`), stably sorted by `FUN_140764420` (level minus `minLevel`, then distance from the recommended item level) or `FUN_140764550` (level minus `minLevel`, then the per-`MatchType` priority `DAT_140b76280`), first one wins. `GetInfo` gives `strName`, `strDescription` (the game type's texts for Arena, Warplot, OpenArena; the map's otherwise; fixed text ids for a random entry), `nGameId`, `nRewardRotationContentId` (`World.tbl`), `eMatchType`, `nTeamSize`, `nMinLevel`, `nMaxLevel`, `tPrimeLevels` (`VeteranTier.tbl` rows of the world's scaling type, veteran entries only), `nRecommendedItemLevel`, `nMaxPrimeLevel`. `FUN_1405c3960`'s `MatchingMapPrerequisite.tbl` check passes every map (0 rows in build 16042). **PROVISIONAL**: the player's average item level (`unit + 0xd4c`) reads 0, the `rand()` state starts at the CRT default seed, and a prerequisite the checker cannot evaluate fails. Not yet: `tQuestInfo` (`FUN_140764640` / `FUN_140764a20` over the episode manager `DAT_140c665d8`'s state lists, needing the quest hub and quest objects), `FindQuests`, and the entry's queue methods (they raise errors naming their natives) |
| `PublicEvent` (preloaded, `FUN_140687d40`) over `CPublicEventClientManager` (`DAT_140c65980`, `spec/rules/public-events.md`): `GetActiveEvents` (`FUN_140688c50`) | Partial (`public_event.rs`). `Units::apply` keeps the joined events and their teams from 0x0112 PublicEventJoin until 0x0113 PublicEventLeave, and 0x00D6 PublicEventEnd's result. `GetActiveEvents` gives `{}` when the player is in none, as the client does; with any it raises, since the `PublicEvent` object (`FUN_140432c80`) is not built and the client's activity test (`vtable + 0x68`, `event + 0x1d4`) is not traced. Not yet: the objects and their methods, objectives, stats, timers, votes and the events |
| `PublicEventsLib` (`0x140b76100`): `GetActivePublicEventList` (`FUN_140762360`) | Done (`public_event.rs`). 0x0700 ActivePublicEventState adds or removes the zone's active events (`DAT_140c65988 + 0xd0`) and fires `PublicEventStart` / `PublicEventCleared` with a `Game.PublicEvent` (**PROVISIONAL**: only for ids with a `PublicEvent.tbl` row). The list is `{ [id] = event }` for active ids with a row whose `liveEventIdLifetime` is not a `LiveEvent.tbl` row flagged 0x8. The `Game.PublicEvent` object has only `__eq`; its methods raise errors naming their natives |
| `StorefrontLib.IsLinkValid` (`FUN_1404f1560`) | Done without a store catalog (`storefront.rs`): `Signature` (-1) is always valid (`0x1404f15da`); every other link is valid only once the catalog has resolved it (`FUN_14044d450`, after 0x0987), which Openstar never requests (0x082D), so it is false, as in the client before the store is opened. Not yet: the catalog and the rest of `StorefrontLib` in-game (the PreGame stand-in in `charscreen.rs` is separate) |
| `StorefrontLib.IsStoreReady` (`FUN_1404eadb0`) | Done (`storefront.rs`): the store manager's ready flag (`DAT_140c65908 + 4`), set by 0x0987 StoreCatalogReady (which also clears the dirty flag and fires `StoreCatalogReady` and `StoreLinksRefresh`); 0x0989 StoreCatalogUpdated sets the dirty flag and fires `StoreCatalogUpdated`. Openstar never asks for the catalog (0x082D), so it is false unless the server sends 0x0987 unasked |
| `AccountItemLib` (preloaded, `FUN_1404e9220`): `GetPremiumSystem`, `GetPremiumTierMax`, `GetPremiumCurrency`, `GetAlternativeCurrency` (`0x1404e7af0` ...), `GetPremiumTier` (`FUN_1404e7b30`); `Unit:GetPremiumTier` (`FUN_140662110`); `GetAccountCurrency` (`FUN_1404e5640`: a `Game.Money` of type 15 holding the wallet's account currency, nothing past type 0x12) | Partial (`account_item.rs`). The premium system comes from the game mode at startup, not from the server (`spec/protocol/0x097F-AccountTier.md`): West (mode 0) gives `Hybrid` (1), tier max 1, premium currency 11, alternative currency 6. The tier is 0x097F's, 255 before it; the headless client keeps the pre-game messages and applies 0x097F with `Units::apply_pregame` (no event, as the client fires `PremiumTierChanged` only in a world). A player unit's own tier is its 0x0262 body's (`unknown_74`), which 0x097F then replaces for the local player. `GetPendingAccountItemGroups` (`FUN_1404e2120`, `account_inventory.rs`): the pending groups 0x0979 / 0x0976 / 0x0977 / 0x097D keep (also before the world, without the `AccountPendingItemsUpdate` / `AccountItemUpdate` events) with their `AccountItem.tbl` / `Entitlement.tbl` rows, `canGift` / `canReturn` / `canClaim`, `icon`, `bIsNew` (0x0976's) and `giftReturnTimeRemaining` from the host's wall clock; an item is `item` (`Game.ItemData`) in the world and `staticItem` before it, as the caller check against the in-game UI's Lua state (`world + 0x7340`) gives; **PROVISIONAL**: a multi-redeem item is never taken as bound; no unlock flags. `GetAccountItems` (`FUN_1404e3e10`): in the world, the bound items 0x096D / 0x0975 / 0x097C keep (0x096D merges by guid; each item counts 1 toward its account currency in the wallet) whose row has no account currency, with `FUN_1404e34b0`'s fields (`multiRedeem`, `item`, `entitlement`, `instantEvent`, `monCurrency`, `cooldown`, `canClaim`, `prereqId`, `icon`) and `bIsNew` (0x0975's); **PROVISIONAL**: prerequisites pass, cooldowns are 0. The PreGame stand-in in `charscreen.rs` still answers 0 for these. Not yet: reward properties |
| Every other library the client registers (`catalog.rs`, generated `generated/lua_libs.rs`, see "The library catalogue"): `LuaRuntime::register_catalog` registers each library no module builds, with its constants. Its natives raise `"<Lib>.<Fn> is not implemented (client FUN_...)"`. `register` also gives any catalogued library the natives its module leaves out, unless its table has a metatable (the PreGame stand-ins) | Done for constants. Natives are only the hand-written modules'. The headless client registers all of them in-game, so 143 of 148 in-game addons load (from 26). The first natives the others stop on are listed by `openstar --headless ... --cmd "addons"`. Most read state the server sets (the path, group, premium system, friends, mail, public events), so each waits for its messages to be applied |
| In-game globals (`ingame.rs`, GameMgr `FUN_1404218a0`): the 68 functions at `0x140c59af0` and the 38 `Event_*` at `0x140c59100` | Partial. Done: `Event_FireGenericEvent` (`FUN_14042e320` -> the dispatcher `FUN_1400e9d50`, as PreGame's), `String_GetWeaselString` (`FUN_14050da00`, PreGame's formatter; PROVISIONAL: units and items are inserted with `tostring`, not by name), `Print` (`FUN_140512010`: to the log, as no chat log is kept), `IsInGame`, `IsGameValid`, `IsDemo`, `GetDemoType`, `GetUnit` (`FUN_14050c130`) and `GetMouseOverUnit` (nothing under a mouse). The rest raise "not implemented" errors |
| `Event_ShowTutorial` (global, `FUN_14042e610` -> `FUN_140437a10`) | Partial (`ingame.rs`): takes its arguments and raises nothing, the client's path for a tutorial its manager does not hold. PROVISIONAL: the tutorial manager (`Tutorial.tbl` rows, seen sets, the run-time category mask `DAT_140c3b3a0`) is not modelled, so `ShowTutorial` is never raised |
| Combat events (`ui_event.rs`, `combat_log.rs`): `Units::apply` queues the Apollo events the client fires for the messages it applies, with the client's gates evaluated then, and `LuaRuntime::fire_unit_events` fires them (the headless client after each batch). 0x0247: all `CombatLog*` kinds but 30 (`FUN_1403c3190`: the `cmbtlog.disable*` gate `FUN_1403c2ee0`, `Units::set_combat_log_filter`, on the header's caster; "player involved" `FUN_14060b170`; kind 3's header quirk; result 0 silent; the per-kind keys of `_STRUCTS.md`), with `FloaterMultiHit` / `FloaterMultiHeal` / `FloaterTransference` when the player is caster or target; the client's own death / resurrect records (`CombatLogDeath` / `CombatLogResurrect`). `DamageOrHealingDone` (`FUN_140429630`: damage effects 8 / 12 / 33 / 138 and heals 10 / 118 involving the player), `AttackMissed`, `SpellCastFailed` for 0x07FC (`FUN_1403a12a0`, texts from `Spell4CastResult.tbl`), `ApplyCCState` / `RemoveCCState`, `TargetThreatListUpdated`, `UnitEnteredCombat` / `EnteredCombat`, `CasterResurrectedPlayer`, and `BuffAdded` / `BuffUpdated` / `BuffRemoved` (for group members, or while a `BuffContainerWindow` shows the unit: `Window:SetUnit`, `FUN_1405bac80`) | Partial. PROVISIONAL: unit owners and pets, the controlled unit, `cmbtlog.disableOtherPlayers`, the effect delay and amount scaling of `DamageOrHealingDone`, Shield Overload, `strTriggerCapCategory`, kind 30's `ChannelUpdate_Loot`, unit names (`CasterResurrectedPlayer` passes "") and the formatting of cast-result texts are not modelled; `UnitEnteredCombat` fires for every 0x089A. Not yet: cast events (`StartSpellThreshold`, cast bars), `UnitGibbed`, the death dialog events, the GUI client (it does not feed `Units` yet) |
| `Game.Spell` class (methods table `0x140c5a480`, pushed by `FUN_1403d3470` as a handle on a `Spell4` id): `__eq`, `GetId`, `GetBaseSpellId`, `GetTier`, `GetCastMethod`, `GetSchool`, `GetClass`, `IsBeneficial`, `GetName`, `GetIcon`, `GetCooldownTime`, `GetCooldownRemaining`, and the tooltip getters `GetCastTime` (`0x1405e9d50`), `GetCastTimeOverride`, `GetCastInfoString`, `GetCostInfoString`, `GetThresholdTime`, `GetMinimumRange`, `GetMaximumRange`, `GetCasterInnateCosts`, `GetCasterInnateRequirements`, `GetChannelData`, `GetRequiredLevel`, `GetSpellServiceTokenCost`, `GetTooltips`, `IsFreeformTarget`, `IsMovingInterrupted`, `IsSelfSpell`, `ShouldHideCooldownInTooltip`, `GetAbilityCharges`, `GetLasTierDesc`, `GetLasBonusEachTierDesc` (`0x1405eeab0`) | Partial (`buff.rs` `LuaSpell`), each from its binding (`0x1405e7fd0` ...) over the spell descriptor and text record (`SpellCasts`, from `Spell4`, `Spell4Base`, `Spell4TargetMechanics`, `Spell4Thresholds` (`FUN_140561340`, by `orderIndex`), `SpellLevel` (`FUN_140560b20`) and `Spell4ServiceTokenCost`); names come from `en-US.bin` (`Units::with_spell_texts`). An unknown spell answers 0 from the time, range and info-string getters, nil from the tables and texts, false from the flags, as the client does. **PROVISIONAL**: texts skip the Weasel formatter; the Creature2 activate override (`spellMgr + 0x598`) and the player's spell copies (`world + 0x7d18`) are not applied; `GetAbilityCharges` takes `Spell4.abilityChargeCount` / `abilityRechargeTime` / `abilityRechargeCount` as the charge record and has no charges-left (0x0914) or bonus-charge state, so it reports 0 left and 100. Not yet: the `Spell` library and its enums and the remaining methods |
| `Money` (preloaded, `FUN_140500a10`): `new`, `is`, `CodeEnumCurrencyType`, `CodeEnumGroupCurrencyType`; the `Game.Money` userdata (amount, type, alt type, exchange item, account currency) with `__eq`, the getters and setters, `IsZero`, `IsAltType`, `IsExchangeType`, `IsAccountCurrencyType`, `SetAmount` (one count per denomination, smallest first), `Multiply`, `GetDenomInfo`, `GetDenomAmounts`, `GetMoneyString`, `GetTypeString`, `CanAfford` | Done (`money.rs`), each from its binding (`0x1405012a0` ...). Denominations follow `FUN_140503600`: credits split into copper, silver, gold and platinum (1 / 100 / 10 000 / 1 000 000); any other currency has one, from its `CurrencyType.tbl` / `AccountCurrencyType.tbl` row; names come from `en-US.bin` (`LuaRuntime::attach_currencies`, loaded by `crates/client/src/units.rs`). The wallet in `Units` (`Units::wallet`) is kept from 0x025E `currency_totals`, 0x0919 types 0..13 (type 29 restarts the Wake Here cooldown), 0x0966 and 0x0967; `CanAfford` and `GameLib.GetPlayerCurrency` read it, and the headless `money` command prints it. PROVISIONAL: `GetMoneyString` writes counts as plain digits (`$c(...)` formatting not read). `GetExchangeItem` / `SetExchangeItem` use `Game.ItemData`. Not yet: `AddToTooltip` / `AppendToTooltip`, an exchange item's denomination and count, war coins (never affordable), the `PlayerCurrencyChanged` / `AccountCurrencyChanged` events |
| `Item` (preloaded, `FUN_140413a20`): `isInstance`, `isData`, `isModdableData`, `isRuneData`, `GetDataFromId`, `GetItemFromInventoryLoc`, `GetPropertyName` and the 8 enums; the `Game.ItemData` userdata (an instance of the player's or an `Item2` row; every getter also takes an item id) with `__eq`, `GetItemId`, `GetName`, `GetIcon`, `GetItemType` / `Category` / `Family` and their names, `GetItemQuality`, `GetRequiredLevel`, `GetPowerLevel`, `GetEffectiveLevel`, `GetMaxStackCount`, `GetMaxCharges`, `IsEquippable`, `IsUnique`, `GetSlot`, `GetSlotName`, `GetDurability`, `GetMaxDurability`, `GetStackCount`, `GetCharges`, `GetInventoryId` | Partial (`item.rs`, `spec/rules/item-data.md`). The record follows `FUN_1404445d0` over `Item2`, `Item2Type`, `Item2Category`, `Item2Family` and `ItemSlot` (`LuaRuntime::attach_items`, loaded by `crates/client/src/units.rs`). The items in `Units` (`Units::items`) come from 0x025E / 0x0111 (not location 4) and change with 0x0148, 0x017F, 0x00CA, 0x01A7 and 0x0569; the headless `items` command prints them. PROVISIONAL: instances count as data and moddable data; template items (`flags & 0x4000`) use their own row; the effective level is the item level. `CanEquip` (`FUN_140417fc0` -> `FUN_1403b4710`) checks the item is equippable, the player's race and class against its masks and the player's level against `requiredLevel`; **PROVISIONAL**: the faction, prerequisite and `+0x19c` checks pass, and the level is the row's (the client reads an instance's). Not yet: prices, item power, runes, imbuements, stats, tooltips and ~50 other methods, `CanCombineInEldanForge`, the item events. `GetDetailedInfo(item, itemCompare)` (`FUN_140417de0` -> `FUN_14066de30`) gives `{tPrimary, tCompare}` (a side is absent for a value naming no item); each side so far holds only the start of the base section (`FUN_14066e860`): `nId`, `strName`, `eFamily`, `eCategory`, `eType` and `eQuality` (**PROVISIONAL**: the client reads the quality from its per-item info block, taken as the `Item2` quality). The level, flavour, stat, rune, price and other sections (`FUN_14066e6d0`'s flag bits) are not built |
| `Item.GetVirtualItems` (`FUN_1404165e0`) | Partial (`item.rs`, `quest_log.rs`): one `{strName, strFlavor, nCount, strIcon, eType, queOwner}` per `VirtualItem.tbl` token the quest manager holds (`FUN_1405fcd70`). These are each active quest's `virtualItemIdPushed00..03` with a count: while Achieved when its `virtualItemPushedObjectiveFlagsEnum` has 0x40, else when a flagged objective is incomplete and open (`FUN_140553790`). Then its type-32 objectives (from the last back, a completed 0x800 one ends the scan) that can be worked on (`FUN_140550f70`), with the objective's `data` and progress. **PROVISIONAL**: the progress is 0x035F's (0x0361 is not handled), and the path missions', challenges' and public events' tokens (`pmOwner`, `clgOwner`, `peoOwner`) are not built |
| `RealmSelectScreenLib`, the other window classes (TreeControl, ComboBox, ModelWindow, ...) | Not started |
| Saved variables (`OnSave` / `OnRestore`) | Not started |
| In-game addons | Loaded by the window client on entering the world and drawn over it, and by `openstar --headless` (both through `crates/client/src/ingame_ui.rs`): each folder directly under `UI` or `UI/Addons` with a `toc.xml` and no `FrontEndScreen` / `ExternalTool` / `OptionsScreen`, `UI/Util` first. The in-game setup (FUN_140538fd0) reads the per-user `Addons.xml` (FUN_1401380c0: `<Addons APIVersion>` of `<Addon Folder SubLoc Carbine LoadOnStart IgnoreVersionForceLoad>` with `<LoadCondition>`s), then lists `UI\Addons\*`, `UI\*` and the user's `Addons` folder one level deep (FUN_1401396e0), so `UI/PreGame/*` is never loaded in-game. **PROVISIONAL** order. 146 addons, all running; `addons` prints the missing natives, most hit first |

The client runs the PreGame addons from the game data
(`crates/client/src/lua_host.rs`), one fresh Lua state per screen:

- Login: `UI/Util`, `UI/PreGame/Login`, plus the client's own `LoginWindow`
  form; strata `Top`, `Login`.
- Character select: `UI/Util`, `UI/PreGame/Character`,
  `UI/PreGame/CharacterSelection`; strata `Top`, `AccountServices`,
  `Navigation`, `DefaultStratum`, `TempBlocker`.

Both load and run with no Lua errors. Login.lua's
`LoadForm("Login.xml", "WildstarLogo")` returns nil because Login.xml has no
such form (the logo is a child of `LoginWindow`); the addon never uses the
result, so the shipped client must behave the same.

### Window system

The forms are drawn by our own retained window tree (`crates/ui`,
`openstar-ui`) and Vulkan pass (`crates/client/src/ui_render.rs`,
`ui.wgsl`); egui only hosts the F8 log and F9 profiler overlays.

- **Forms.** `<Forms><Form Class Name ...>` with nested `<Control>`,
  `<Event Name Function/>` and `<Pixie>`; `zzControl` elements are editor
  leftovers and are skipped. Edges are `parent edge + point * size + offset`
  (`L/T/R/BAnchorPoint`/`Offset`), relative to the parent's client area when
  `RelativeToClient="1"`. `LoadForm(file, name, parent, handler)` takes a
  colon path for nested forms (`"CreditsHolder:CreditsForm:GroupHeader"`,
  Credits.lua) and a parent that is a window, a stratum name or nil (the
  `DefaultStratum`, or the last stratum when there is none). `FindChild`
  (`FUN_1400d6bc0`) with a plain name searches the window itself, then its
  descendants pre-order (`FUN_1400d3940`); with a `:` each segment names a
  direct child, a segment no child has is skipped and only the last must be
  found (`FUN_1400d3830`; ChallengeLog.lua's
  `"RightSide:Reward:Tracker:ChallengeControls:..."` names two windows the
  form lacks).
- **Event dispatch.** A window event goes to the first window from the target
  upwards that has an `<Event>` binding for it and a handler table; the call
  is `handler[Function](handler, wndHandler, wndControl, ...)`. Arguments as
  the addons read them: ButtonSignal `eMouseButton`; MouseButtonDown/Up
  `eButton, nX, nY, bDoubleClick`; EditBoxReturn/Changed `strText`.
  `XmlDoc:RegisterCallback("OnDocLoaded", ...)` and `WindowLoad` are queued
  until the next dispatch (**PROVISIONAL** timing).
- **Strings.** `TextId` / `Apollo.GetString` keys resolve through
  `ClientData://DB/LocalizedEnum.tbl` (enum name → `localizedTextId`) and
  the LTEX file `ClientDataEN://en-US.bin` (`openstar-vfs::ltex`). Weasel
  strings (`String_GetWeaselString`) substitute `$1`..`$9` with an optional
  type letter (`$1n`, `$2c`, seen: `n c f t p s`); only plain substitution is
  implemented (**PROVISIONAL**: no plural/gender forms).
- **Colours.** `ApolloColors.xml` plus the client's built-in names (table at
  0x140b581d0).
- **The native login form.** `LoginWindow` (`UI/ClientLoginForms.xml`) is
  driven by the client's handler table at 0x140c56540: OnLoginReturn,
  OnLoginTab, OnLoginEscape, OnLoginSaveCheck, OnLoginOptions, OnEULA,
  OnEULAAccept/Decline, OnCredits, OnIpVerifyOkay, OnSaveIpCheck,
  OnOtpAuthInputA..J, OnOtpAuthSubmit/Cancel/Backspace and
  OnCharacterDeleteYes/No. We implement Return (log in with the Account and
  Password edit boxes), Tab and Escape; the others log. `CapsLockIndicator`
  is shown while Caps Lock is on.
- **MLWindow `SetText`** parses markup: CharacterSelect.lua:306 passes
  `<P Align="Center"><T ...>` to `RealmLabel:SetText`.
- Not done: grids, tooltips, easing curves for `TransitionMove`
  (linear, **PROVISIONAL**), drag and drop, the 3D model windows.

## 6. Open questions

- Where the Login handler table @0x140c56540 is registered. (What it
  handles is in "Window system" above: the `LoginWindow` form's events.)
- The marshaller codes `W`, `K`, `X`, `y`, `F`, `@`, `e`, `M` and `U` have no
  type string. (`U` is presumably Game.Unit.)
- `PreGameLib.CodeEnumGameMode`, `CharacterScreenLib.CodeEnumGameMode`,
  `AccountItemLib.CodeEnum*` and `Sound.PlayUI*` are filled at run time from
  engine data. Their values need game data or a capture of the real client
  (e.g. a Frida dump of the tables after login).
- The exact order and timing of OnLoad, OnDocLoaded and
  GetAsyncLoadStatus.
- The arguments and return shapes of most natives are not decompiled; only
  names and addresses are. Decompile on demand, starting with the PreGame
  minimum set.
- Not cross-checked yet against the community API docs
  (Hammster/wildstar-api-docs). Carbine's own documentation database ships
  in the game data and is the better source (section 7).
- Whether the trailing `b...` parameters in section 7's event lists
  (`bStopPropagation`, `bConsumeMouseWheel`, `bAllowed`, `bOkToChange`)
  are flags the client passes in, or values a handler can change. In Lua a
  handler cannot write back to a boolean argument, so we would need to see
  how the client reads them after the call.

## 7. Carbine's API documentation (`UI/LuaDocData/data.xml`)

The Addon Studio (`Client64/Houston64.exe`, "Houston - the WildStar Addon
Studio", the same engine build as WildStar64.exe) generates the API pages
of `Houston.chm` from a documentation database in the game archives:
`ClientData://UI/LuaDocData/data.xml` (1.3 MB). Extract it with
`vfs_ls -- <Patch> ClientData://UI/LuaDocData/data.xml <out>`, outside the
repo. Nothing in the repo reads it yet.

What it holds. These are the counts of each element:

| Element | Count | Notes |
|---|---|---|
| `Library` | 47 | `Apollo`, `GameLib` (247 functions, 61 enum sets), `HousingLib`, ..., and the PreGame ones |
| `Object` | 65 | Game objects (`Unit`, `Item`, ...) with `Method`s |
| `WindowControl` | 37 | `Window` (152 methods, 36 events), `Button`, `EditBox`, `GridWindow`, `TreeControl`, `ComboBox`, `ModelWindow`, `CostumeWindow`, `BinkWindow`, ... |
| `Function` / `Method` | 1,430 / 2,138 | `Param Name Type`, `ReturnValue` (548) |
| `Event` | 915 | Global events under `<Global>`; window events under each control; 461 have typed `Param`s |
| `EnumSet` / `Enum` | 234 / 3,575 | Names only, **no numeric values** |
| `ApolloConstant` | 655 | Names only |

Entries carry `Desc` (4,554 of them), `InternalNotes`, and the flags
`Deprecated`, `DevOnly` and `Incomplete`. `Types` gives the Hungarian
prefixes the addons use (`b` Boolean, `n` Integer, `f` Float, `str` String,
`fn` Function, `t` Table). Treat the database as Carbine's description and
not as the binary's truth: many entries are `Incomplete`, and the
PreGame libraries list names only.

### Window event arguments it documents

The arguments come after `wndHandler, wndControl`. The left column is what
the documentation says. The right column is what `openstar-ui`
(`crates/ui/src/input.rs`) passes today.

| Event | data.xml | Ours |
|---|---|---|
| `MouseButtonDown` | `eMouseButton, nLastRelativeMouseX, nLastRelativeMouseY, bDoubleClick, bStopPropagation` | no `bStopPropagation` |
| `MouseButtonUp` | `eMouseButton, nLastRelativeMouseX, nLastRelativeMouseY` | same |
| `MouseMove` | `nLastRelativeMouseX, nLastRelativeMouseY` | same |
| `MouseEnter`, `MouseExit` | `x, y` | same |
| `MouseWheel` | `nLastRelativeMouseX, nLastRelativeMouseY, fScrollAmount, bConsumeMouseWheel` | no `bConsumeMouseWheel` |
| `ButtonSignal`, `ButtonCheck`, `ButtonUncheck`, `ButtonDown`, `ButtonUp`, `ButtonUpCancel`, `ButtonHoldBegin` | `eMouseButton` | only Signal, Check, Uncheck, Down and Up are sent |
| `EditBoxReturn`, `EditBoxChanged` | `strText` | same |
| `EditBoxTab` | `strText` | **sent with no argument** |
| `EditBoxEscape`, `EditBoxTextTooLarge` | none | Escape only |
| `EditBoxChanging` | `strNewText, strOldText, bAllowed` | not sent |
| `SliderBarChanged` / `SliderBarChanging` | `fNewValue, fOldValue` / `+ bOkToChange` | not sent |
| `WindowKeyDown` | `strKeyName, nScanCode, nMetakeys` | not sent |
| `WindowKeyReturn`, `WindowKeyTab`, `WindowKeyEscape` | none | Return and Escape |
| `WindowMove` | `nOldLeft, nOldTop, nOldRight, nOldBottom` | not sent |
| `WindowToFront` | `bOkToBringToFront` | not sent |
| `GenerateTooltip` | `eToolTipType, x, y` | not sent |
| `AnimStarted`, `AnimStopped`, `AnimEnded` | `strAnimDataId` | not sent |
| `GridSelChange`, `GridDoubleClick` / `GridSelChanging` / `GridSort` | `iRow, iCol` / `iRow, iCol, iCurrRow, iCurrCol, bAllowChange` / `iCol` | not sent (no grids) |
| `TreeSelectionChanged` / `TreeNodeExpand`, `TreeNodeCollapse`, `TreeDoubleClick` | `hSelected, hPrevSelected` / `hNode` | not sent |
| Drag and drop: `QueryBeginDragDrop`, `QueryDragDrop`, `DragDrop`, `DragDropEnd`, `DragDropCancel` | e.g. `x, y, wndSource, strType, iData, eResult` | not sent |
| `WindowLoad`, `WindowShow`, `WindowHide`, `WindowClosed`, `WindowSizeChanged`, `WindowGainedFocus`, `WindowLostFocus`, `WindowTransitionComplete` | none | `WindowLoad` only |

The mismatches to fix first are `EditBoxTab` (its `strText` is missing)
and the extra trailing booleans on `MouseButtonDown` and `MouseWheel`.

### The PreGame libraries in it

All three are marked `DevOnly`, and their functions have no parameter
lists. They still give the complete name sets to implement:

- `PreGameLib`: 17 functions. Ours (`pregame.rs`) lacks `GetCredits`,
  `GetRandomName`, `OnEULAAccept` and `OnEULADecline`. Events:
  `NetworkStatus`, `ShowCredits`, `HideCredits`.
- `CharacterScreenLib`: 26 functions. The stand-in (`charscreen.rs`) lacks
  - `ExitToRealmSelect`;
  - `CreateCharacter`, `DeleteCharacter`, `RenameCharacter`;
  - `GetCharacterCreation`, `GetCharacterCreationIdsByValues`;
  - `GetRaceName`, `GetClassName`;
  - `IsCharacterNameValid`, `IsCharacterNamePartValid`;
  - `GetRealmTransferDestinations`, `RealmTransfer`;
  - `GetGameTimeHoursRemaining`, `GetDeletedCharacterInfo`,
    `InitiatePTRCharacterCopy`.

  It has 17 events: `CharacterList`, `CharacterCreateFailed`,
  `CharacterDelete`, `CharacterRename`, `CharacterSelectFail`,
  `CharacterDisabled`, `CharacterBack`, `QueueStatus`, `QueueFinished`,
  `RealmTransferFlags`, `TransferDestinationRealmList`,
  `RealmTransferResult` (and the misspelt `RealmTrasnferResult`),
  `SubscriptionExpired`, `GameTimeHoursRemaining`, `RealmBroadcast` and
  `PTRCharacterCopyQueued`.
- `RealmSelectScreenLib`: `GetRealmList`, `GetRealmMessages`,
  `SetCurrentRealm`, `SelectRealm`, `ExitToLogin` and `ExitToCharacter`.
  Its events are `RealmListChanged`, `RealmBroadcast` and `RealmBack`. This
  library is "Not started" in the status table.

### How to use it

- Fill `docs/lua_api_catalogue.md` from it. The catalogue comes from the
  binary's registrations and has addresses but no parameter names, types
  or descriptions; `data.xml` has the names, types and descriptions but no
  addresses. Join the two on library and function name in
  `tools/lua_api/build_catalogue.py`, and list the names found in only one
  of them.
- Its enum sets list the member names of each `CodeEnum*` table without
  values. Use them to check that our enum tables have every name, and take
  the values from the binary (`parse_enums.py`).
- It also names the in-game libraries the headless client stops on
  (`GameLib`, `Unit`, `ChatSystemLib`, ...), so stubs can be generated
  with the right shape.

### Other Houston files for the window bindings

- `ClientData://UI/Houston/NewControlDefaults.xml` holds the attributes
  Houston writes into a newly created control of each class. Some examples
  are `RelativeToClient="1"`, `Font="Default"`,
  `BGColor="UI_WindowBGDefault"`, `TooltipType="OnCursor"`, Button
  `Font="DefaultButton"` and ProgressBar `UseValues="1"` /
  `SetTextToProgress="1"`. These are **editor** defaults, which are not
  necessarily what the engine assumes when a form leaves an attribute out
  (**PROVISIONAL** as runtime defaults).
- Houston's Window Properties dialog names form features that `openstar-ui`
  does not handle yet:
  - template Adornments (`bDrawAdornments`);
  - a `Mod2X` toggle next to every colour, probably a 2× colour modulate
    (**PROVISIONAL**);
  - for ProgressBar: Radial Min/Max, Shear with an angle, polygonal clip
    points, edge glow and tick marks;
  - sprite frame start and end colours;
  - per-control StylesEx flags such as `DrawAsCheckbox`,
    `RadioAlwaysSignal`, `IfHoldNoSignal` and `UseBaseButtonArt`.

  These are UTF-16 strings around file offset 0x6D7CB0 in Houston64.exe.
  Houston also **saves** forms, so its XML writer would list every
  attribute and its type, if someone decompiles it.
- `UI/HoustonSprEd/` is Houston's sprite editor. It is itself an addon
  (`toc.xml` with `ExternalTool="1"`). That is the kind of addon the
  headless client already leaves out.

## Regenerating

The binary is `Client64/WildStar64.exe` (never commit it or its output).
Write JSON to a scratch directory outside the repo.

```sh
python -I tools/lua_api/scan_lua_regs.py   Client64/WildStar64.exe $T/regs.json [$T/regs.md]
python -I tools/lua_api/scan_lua_envs.py   Client64/WildStar64.exe $T/regs.json $T/envs.json
python -I tools/lua_api/scan_marshallers.py Client64/WildStar64.exe $T/marsh.json
python -I tools/lua_api/parse_enums.py     <dir of Ghidra pseudocode <addr>.c> Client64/WildStar64.exe $T/envs.json $T/enums.json
python -I tools/lua_api/scan_addon_usage.py <dumps>/UI/PreGame $T/pregame_usage.json
python -I tools/lua_api/build_catalogue.py $T/regs.json $T/envs.json $T/enums.json $T/marsh.json $T/pregame_usage.json docs/lua_api_catalogue.md
```

**Known gap:** `parse_enums.py` misses enum tables a registration function builds inline with
`luaS_newlstr` keys (`FUN_140062650`) rather than through a helper: `GameLib`'s first seven (`RezType`,
`CodeEnumMapOverlayType`, `CodeEnumEquipItemResult`, `CodeEnumAddonSaveLevel`, `CodeEnumInputDevice`,
`CodeEnumInputEventType`, `CodeEnumInputMouse`) are absent from `docs/lua_api_catalogue.md`. The generated
library catalogue below has them. `GameLib.DuelStateDuelState` and
`GameLib.CharacterRecustomizationResultCharacterRecustomizationResult` are not misreads: the client's own
string literals are doubled (`0x140b449b8`, `0x140b449d0`), and the addons use `CodeEnumDuelState`.

### The library catalogue (`crates/lua/src/generated/lua_libs.rs`)

`openstar-lua` takes every library's constants and native names from a file generated from the binary:

```sh
python -I tools/lua_api/gen_lua_libs.py Client64/WildStar64.exe
```

It runs `tools/lua_api/luaregs` (a standalone Rust crate, built by the script) on each registration function
listed in `tools/lua_api/lua_lib_openers.txt`: the 92 `package.preload` openers and the base environment's
`Sound`, `Tooltip` and `ApolloCursor`. luaregs emulates the function's machine code over an abstract Lua stack and
models the Lua helpers it calls:
- `luaL_register` `FUN_140057020`;
- `lua_pushlstring` `FUN_140058710`;
- `luaS_newlstr` `FUN_140062650`;
- `luaH_new` `FUN_14005c1b0`;
- `index2adr` `FUN_1400580e0`;
- `settable` `FUN_14005ea50`;
- `gettable` `FUN_14005e8e0`;
- `lua_setfield` `FUN_140058a40`;
- the enum helpers `FUN_1400f06f0`, `FUN_1400eff50` and `FUN_1400f0490`;
- the `GuildResult_*` loop `FUN_1400f0340`, over the 128 UTF-16 names at `0x140c30dd0`.

It steps into any sub-function that calls one of these helpers. It runs twice:
- In the first run, every `GameFormula.tbl` lookup (`FUN_140200220`) finds its row, which names the row and field a
  constant reads (for example `MarketplaceLib.kMaxCommodityOrder` = row 1081 `dataint02`).
- In the second run, every lookup misses, which gives the client's own fallback (200).

Indirect calls return 0, so loops over a table's rows run zero times. The script also copies GameMgr's in-game
global arrays (`0x140c59af0`, 68 entries; `0x140c59100`, 38 `Event_*`) from the PE.

The hand-written modules (`GameLib`, `Unit`, `Spell`, `CombatFloater`, `DialogSys`, `Quest`, `PathMission`,
`P2PTrading`, `Item`, `Money`) take their constants from it (`catalog::set_library_constants`). Before that
switch, their hand-transcribed tables matched it everywhere they overlapped. `tests/catalog.rs` checks that every
catalogued constant reads the same through each module.

Constants the registration builds from a table's rows are set from rows the host attaches
(`catalog::ROW_CONSTANTS`, `LuaRuntime::attach_lib_rows`):

| Constants | Source |
|---|---|
| `ChatSystemLib.ChatChannel_<enumName>` | `ChatChannel.tbl` |
| `GuildLib.Perk[luaName]` | `GuildPerk.tbl` |
| `StorefrontLib.CodeEnumStoreLink[enumName]` | `StoreLink.tbl` |
| `Sound[luaVariableName]` | `SoundUIContext.tbl`, rows with a `soundEventId` |

**Not yet read** (built from rows at runtime; absent until someone needs them):
- `GuildTypeLib`'s permission flags (`GuildPermission.tbl` `luaVariable`, `FUN_140695c20`);
- `Costume`'s dye ramps (`DyeColorRamp.tbl`, `FUN_14073ffc0`);
- `CraftingLib.kfCoordinateBonusLoyaltyRadius` and `CREDDExchangeLib.kfCREDDExchangeBuyTaxMultiplier`, which read
  other tuning data.

`CustomerSurveyTypeLib`'s opener (`FUN_14073c7d0`) registers no library luaregs can see: it returns the
`Game.CustomerSurvey` metatable (`customer_survey.rs`).

`parse_enums.py` needs Ghidra pseudocode of the enum-building functions (the
callers of FUN_1400eff50, FUN_1400f0490 and FUN_1400f06f0). Every other script
reads only the PE file.
