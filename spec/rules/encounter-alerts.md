---
title: Encounter Alert Banners, Datachron Chat Lines & Boss Barks
status: derived
date: 2026-11-21
client_functions:
  - FUN_140003890
  - FUN_140080ee0
  - FUN_140080f80
  - FUN_140081080
  - FUN_140081090
  - FUN_140081120
  - FUN_1400811a0
  - FUN_140081250
  - FUN_1400b6390
  - FUN_1400b6660
  - FUN_1400b67c0
  - FUN_1400b67e0
  - FUN_1400b69f0
  - FUN_1400b7480
  - FUN_1400b7660
  - FUN_1400b7d60
  - FUN_1400bd6c0
  - FUN_1400bdd50
  - FUN_140211280
  - FUN_1402402c0
  - FUN_1403c9b30
  - FUN_1403e0020
  - FUN_140402f20
  - FUN_140403330
  - FUN_1404033a0
  - FUN_140404ee0
  - FUN_14042a360
  - FUN_14043b7b0
  - FUN_14043bf30
  - FUN_140472ed0
  - FUN_140475ef0
  - FUN_1404db7e0
  - FUN_1404dc000
  - FUN_1404dc400
  - FUN_1404ddb40
  - FUN_14050d0b0
  - FUN_140568540
  - FUN_1406416d0
  - FUN_140641ae0
  - FUN_140641bd0
  - FUN_140641d80
  - FUN_140641fa0
  - FUN_140642060
  - FUN_140642240
  - FUN_140718120
  - FUN_14071bdf0
tables:
  - StoryPanel.tbl
  - LocalizedText.tbl
  - ChatChannel.tbl
  - SoundEvent.tbl
  - Spell4.tbl
  - Spell4Base.tbl
  - Spell4Effects.tbl
  - Creature2.tbl
  - Creature2ActionText.tbl
  - CommunicatorMessages.tbl
  - GameFormula.tbl
---

# Encounter Alert Banners, `[Datachron]` Chat Lines & Boss Barks

This document specifies how the WildStar server makes the client display **red-triangle centre-screen boss alert banners**, **`[Datachron]` chat-log lines**, **Weasel `<player>` unit-name substitutions**, and **boss voice-over barks**, how retail encounters wired those alerts to spells (`Spell4` / `Spell4Effects`), and the complete alert/bark catalog for **Stormtalon's Lair** (`PublicEvent 145`).

Everything below is derived from read-only inspection of `WildStar64.exe` (Build 16042), client `.tbl` data and `en-US.bin`, stock Carbine UI addons (`StoryPanel`, `ChatLog`, `Datachron`, `CommDisplay`, `FloatText`, `MessageManager`), and cited retail-era public addons/guides.

---

## 1. Executive Summary & S2C Delivery Matrix `[code][table][lua][retail-addon]`

### 1.1 One S2C Packet Produces Both the Red-Triangle Banner and the `[Datachron]` Chat Line `[code][lua]`

In WildStar, the red-triangle centre-screen boss alert banner and its matching `[Datachron]` chat-log line are **not** sent as two separate packets, nor are they driven by a client-side `Spell4Effects` type or public-event objective packet:

1. **Inline Encounter Alert — [0x075B StoryPanelText](../protocol/0x075B-StoryPanelText.md) (S2C, `handler FUN_140642240`):**
   - Carries an inline `LocalizedMessage` (`text_id` = `LocalizedText.tbl` row ID, plus `LocalizedArg[]` Weasel arguments), `sound_event_id`, `window_type`, `duration_ms`, and `style` `[code]`.
   - **All Stormtalon's Lair mechanic alerts** (`327845`, `327846`, `327847`, `328312`, `328935`, `347212`, `347214`, `330305`, `536893`, `330419`, `330449`, `331227`, `331228`, `334955`) are absent from `StoryPanel.tbl` and every other client `.tbl` aside from `LocalizedText.tbl` (`[table]`, verified across all 270 `.tbl` files), proving retail encounter scripts sent them dynamically via **`0x075B StoryPanelText`** with **`window_type = 6` (`GameLib.CodeEnumStoryPanel.Urgent`)** `[code][table]`.
2. **Table-Driven Alert — [0x075A StoryPanelById](../protocol/0x075A-StoryPanelById.md) (S2C, `handler FUN_140642060`):**
   - Carries a single `LocalizedMessage` whose `text_id` is a **`StoryPanel.tbl` row ID** (`FUN_1402402c0`), reading `localizedTextIdBody`, `soundEventId`, `windowTypeId`, `durationMS`, and `storyPanelStyleEnum` from the table row and formatting `localizedTextIdBody` with `message.args` `[code][table]`.
   - Used where designers pre-authored `StoryPanel.tbl` rows with `windowTypeId = 6` (`Urgent`, `149` rows in Build 16042, e.g. world boss Metal Maw `2331`/`2345` and Redmoon Terror bosses Matuk `2527..2528` / Laveka `2558..2571`) `[table]`.
3. **Dual UI + Chat Effect (`duration_ms != 0`):**
   - Whenever `duration_ms != 0` (`msg[+0x20]` in `0x075B`; `row->durationMS [+0x10]` in `0x075A`) and the formatted string is non-empty, **both** handlers execute the exact same pair of calls `[code][lua]`:
     - `FUN_14042a360(world->uiMgr [+0x7340], window_type, wstrText, duration_ms, style)` — splits `wstrText` on `\r\n` / `\r` / `\n` into a 1-indexed Lua table `tLines` and fires Apollo event `StoryPanelDialog_Show(eWindowType, tLines, (float)duration_ms * 0.001f, eStyle)` (`"iTfi"`). For `eWindowType = 6` (`Urgent`), `StoryPanel.lua` opens `StoryPanelUrgent` (top-center yellow header text framed with the left **red exclamation-triangle** icon `BK3:UI_BK3_StoryPanelAlert_Icon`) `[code][lua]`.
     - `FUN_140003890(DAT_140c658a0, 0x17, 0, wstrText, 0, 0)` — posts `wstrText` to **chat channel `23` (`0x17 = ChatSystemLib.ChatChannel_Datachron`)** with `unit_id = 0` and empty sender `""`, which `ChatLog.lua:2584-2608` prints in `ChannelNPC`/`ChatNPC` colour as `[HH:MM] [Datachron] : <text>` and exposes to Lua addons via the `"ChatMessage"` event on channel `"Datachron"` (`ChatSystemLib.ChatChannel_Datachron`) `[code][lua][retail-addon]`.

### 1.2 Complete S2C Encounter Messaging Matrix `[code][table][lua]`

| S2C Opcode | Handler | Centre-Screen UI | Chat Channel Posted | Audio Played | Primary Encounter Role |
|---|---|---|---|---|---|
| **[0x075B StoryPanelText](../protocol/0x075B-StoryPanelText.md)** (`window_type = 6`, `duration_ms > 0`) | `FUN_140642240` | `StoryPanelUrgent` (**red-triangle** banner) | `23` (`Datachron`, sender `""`) | `sound_event_id` if `!= 0` | **Inline boss mechanic alerts** (all STL alerts, dynamic Ravel signals) `[code][table]` |
| **[0x075A StoryPanelById](../protocol/0x075A-StoryPanelById.md)** (`row.windowTypeId = 6`, `durationMS > 0`) | `FUN_140642060` | `StoryPanelUrgent` (**red-triangle** banner) | `23` (`Datachron`, sender `""`) | `row.soundEventId` if `!= 0` | Table-authored boss/quest `Urgent` alerts (`149` rows in `StoryPanel.tbl`) `[code][table]` |
| **`0x075B` / `0x075A`** (`window_type = 8`, `duration_ms > 0`) | `FUN_140642240` / `2060` | `StoryPanelInformational` (`CRB_Basekit` toaster, no red triangle) | `23` (`Datachron`, sender `""`) | `sound_event_id` if `!= 0` | Non-urgent informational toasters (`308` rows in `StoryPanel.tbl`) `[code][table][lua]` |
| **`0x075B` / `0x075A`** (`window_type = 0`, `duration_ms > 0`) | `FUN_140642240` / `2060` | **None** (`self.tVariants[0]` is `nil` in `StoryPanel.lua:63-70`) | `23` (`Datachron`, sender `""`) | `sound_event_id` if `!= 0` | **`[Datachron]`-only Weasel-formatted chat line** with no screen banner (`9` rows in `StoryPanel.tbl`, e.g. `1968..1971`) `[code][table][lua]` |
| **[0x0759 StoryPanelDialogHide](../protocol/0x0759-StoryPanelDialogHide.md)** | `0x1403ee72a` | Hides all 8 `StoryPanel` variants immediately | None | None | Early dismissal of an active `StoryPanel` banner (`Spell4 64887` *Hide Messaging Signal*) `[code][table][lua]` |
| **[0x01C6 ChatSystemTextId](../protocol/0x01C6-ChatSystemTextId.md)** / **[0x01CA ChatSystemText](../protocol/0x01CA-ChatSystemText.md)** (`channel = {23, 0}`) | `FUN_140403330` / `33a0` | None | `23` (`Datachron`) | None | Direct `[Datachron]` chat line (parameterless `LocalizedText` ID in `0x01C6`, or pre-formatted `wstring` in `0x01CA`) `[code]` |
| **[0x0753 UnitSay](../protocol/0x0753-UnitSay.md)** | `FUN_140641bd0` | 3D speech bubble over `unit_id` (unless `as_emote = 1`) | `20` (`NPCSay`), `8` (`Emote` if `as_emote=1`), or none (`bubble_only=1`) | Unit VO (`FUN_140472ed0` on `text_id` / `text_line_id`) | **Boss aggro, cast, kill & death VO barks** (requires `unit_id` spawned in AOI) `[code][retail-addon]` |
| **[0x075C UnitYell](../protocol/0x075C-UnitYell.md)** | `FUN_140641d80` | 3D speech bubble if `unit_id` spawned | `21` (`NPCYell`, falls back to `creature_id` name if unspawned) | Unit VO or 2D fallback (`DAT_140c7dc80`) | Zone-wide / off-AOI boss yells `[code][table]` |
| **[0x0738 LocalizedFloater](../protocol/0x0738-LocalizedFloater.md)** | `FUN_140641ae0` | `FloatText:OnGenericFloater` (brief floating combat text, no frame/icon) | None | None | Short personal screen notice with no `[Datachron]` log line `[code][lua]` |
| **[0x0757 CommunicatorMessage](../protocol/0x0757-CommunicatorMessage.md)** / **[0x073A CommunicatorText](../protocol/0x073A-CommunicatorText.md)** | `FUN_14043b7b0` / `641fa0` | `CommDisplay` NPC 3D portrait call window | `23` (`Datachron`, **with `<CreatureName>` sender** via `Chat_PostDatachronMsg`) | Communicator VO | Quest / post-boss NPC communicator calls (e.g. STL `6753` Belle Walker, `6758` Axis Pheydra) `[code][table][lua]` |

> **Dead UI paths ruled out `[code][lua]`:**
> - Stock `MessageManager.lua` defines `LuaEnumMessageType.BossBattleNotifications = 3` (`PopupText`), but binary string/event cross-references and a full-UI scan confirm **zero callers** in `WildStar64.exe` and stock Lua `[code][lua]`.
> - `FUN_14042a360` (`StoryPanelDialog_Show` emitter) has **only three callers** in the entire client binary: `FUN_140642060` (`0x075A`), `FUN_140642240` (`0x075B`), and `FUN_14071bdf0` (local cinematic keyframe track reading `StoryPanel.tbl` via `FUN_1402402c0`) `[code]`.

---

## 2. `StoryPanel` Wire Mechanics, Window Types, Sprites, Timers & `[Datachron]`-Only Mode `[code][table][lua]`

### 2.1 Handler Execution (`FUN_140642060` & `FUN_140642240`) `[code][table]`

In **0x075B `StoryPanelText`** (`read FUN_140081250`, `handler FUN_140642240`), the wire payload is:
1. `message` (`LocalizedMessage`, `+0x00..+0x17`): `u32 text_id` (`LocalizedText.tbl` ID), `u32 text_line_id` (unread by `0x075A`/`0x075B`, send `0`), `u8 arg_count`, `LocalizedArg[arg_count]` `[code]`.
2. `sound_event_id` (`u32`, `+0x18`): `SoundEvent.tbl` ID, or `0` `[code][table]`.
3. `window_type` (`u32`, `+0x1C`): `GameLib.CodeEnumStoryPanel` (`0..8`) `[code][lua]`.
4. `duration_ms` (`u32`, `+0x20`): display duration in milliseconds `[code]`.
5. `style` (`u32`, `+0x24`): `GameLib.CodeEnumStoryPanelStyle` (`0..7`) `[code][lua]`.

`FUN_140642240` executes `[code]`:
1. Constructs a Weasel formatter (`FUN_1400b6f30`) and calls `FUN_1406416d0(&fmt, msg, 0)`. If `FUN_1406416d0` returns negative (`HRESULT < 0`, e.g. invalid `LocalizedArg.type >= 6`), returns immediately.
2. Evaluates `wstrText = FUN_1400b7660(&fmt)`. If `wstrText` is empty (`len == 0`), skips both UI and audio.
3. Performs a dead lookup `FUN_140211280(msg->text_id)` at `0x140642351` whose `RAX` return value is discarded without playing `LocalizedText.soundEventId` — **StoryPanel never auto-plays VO attached to `LocalizedText.tbl`; audio comes solely from `sound_event_id`** `[code]`.
4. **Gate on `duration_ms != 0` (`0x14064235a`):**
   - Calls `FUN_14042a360(world->uiMgr, msg->window_type, wstrText, msg->duration_ms, msg->style)`: splits `wstrText` on `\r\n`, `\r`, or `\n` into Lua array `tLines[1..N]` and fires `StoryPanelDialog_Show(window_type, tLines, (float)duration_ms * 0.001f, style)` (`DAT_140b79d04 = 0.001f`) `[code]`.
   - Calls `FUN_140003890(DAT_140c658a0, 0x17, 0, wstrText, 0, 0)`: posts `wstrText` to `ChatChannel_Datachron` (`23`) `[code]`.
   - When `duration_ms == 0`, **both** `StoryPanelDialog_Show` and `[Datachron]` chat posting are skipped (`sound_event_id` still plays if non-zero) `[code]`.
5. **Gate on `sound_event_id != 0` (`0x140642388`):** calls `(*(DAT_140c63628 + 0x2d8))->vtable[+0x10](..., sound_event_id)` to play the 2D UI sound event `[code]`.

In **0x075A `StoryPanelById`** (`FUN_140642060`), `row = FUN_1402402c0(msg->text_id)` looks up `StoryPanel.tbl` (`2,413` rows; columns `ID [+0x00]`, `localizedTextIdBody [+0x04]`, `soundEventId [+0x08]`, `windowTypeId [+0x0C]`, `durationMS [+0x10]`, `prerequisiteId [+0x14]`, `storyPanelStyleEnum [+0x18]`), passes `row->localizedTextIdBody` as the 3rd parameter of `FUN_1406416d0`, and runs the identical `durationMS != 0` and `soundEventId != 0` logic `[code][table]`. Disassembly of `0x140642060..0x14064223e` proves **`row->prerequisiteId` (`+0x14`, non-zero on `32/2,413` rows) is never read by the client** — `StoryPanel.tbl` prerequisites are 100% server-evaluated `[code][table]`.

### 2.2 `GameLib.CodeEnumStoryPanel` (`window_type`) & Red-Triangle `StoryPanelUrgent` `[code][table][lua]`

`WildStar64.exe` registers `GameLib.CodeEnumStoryPanel` at `0x140c33e70` (`8` entries, `1..8`). `StoryPanel.lua:43-52` maps each enum value to one form in `StoryPanel.xml`:

| `window_type` | `GameLib.CodeEnumStoryPanel` | `StoryPanel.xml` Form | `StoryPanel.tbl` Rows | Visual Layout & Encounter Usage |
|---|---|---|---|---|
| `0` | *(unlisted)* | None (`tVariants[0] == nil`) | `9` | **`[Datachron]`-only mode:** `StoryPanel:OnStoryShow` returns early (`0 > 8` is false, `tVariants[0]` is `nil`), showing **no banner** while C++ still posts to `[Datachron]` chat (when `duration_ms > 0`, e.g. `StoryPanel 1968..1971` AH47 Augmentor scan lines) `[code][table][lua]` |
| `1` | `Default` | `StoryPanelBubble` | `1,303` | Standard narrative parchment/electronic dialog box (`T = 139..322`) `[table][lua]` |
| `2` | `Low` | `StoryPanelBubbleLow` | `322` | Lower-screen narrative dialog box (`B = -335..-152`) `[table][lua]` |
| `3` | `Center` | `StoryPanelBubbleCenter` | `298` | Mid-screen narrative dialog box (`V = 0.5 ± 92`) `[table][lua]` |
| `4` | `FullScreen` | `StoryPanelFullScreen` | `25` | Full-screen translucent dark narrative overlay (`CRB_HeaderGigantic`) `[table][lua]` |
| `5` | `Whiteout` | `StoryPanelWhiteout` | `4` | Full-screen white flash narrative overlay `[table][lua]` |
| **`6`** | **`Urgent`** | **`StoryPanelUrgent`** | **`149`** | **Red-triangle boss/mechanic alert banner:** top-center (`L/R = 0.5 ± 225`, `T = 112..220`), frame `BK3:UI_BK3_StoryPanelAlert_Frame`, **left 64×64 red exclamation-triangle icon `BK3:UI_BK3_StoryPanelAlert_Icon`** at `(-6, 9)..(58, 73)`, flash overlay `BK3:UI_BK3_StoryPanelAlert_Highlight`, yellow `CRB_HeaderMedium` text (`UI_WindowTitleYellow`) `[code][table][lua]` |
| `7` | `FullScreenBlackNoFlash` | `StoryPanelBlackout` | `5` | Full-screen opaque black transition text (`NoTransition`) `[table][lua]` |
| `8` | `Informational` | `StoryPanelInformational` | `298` | Compact top-center informational toaster (`CRB_Basekit:kitBase_HoloBlue_TinyNoGlow`, `CRB_Interface11_BO`, no warning triangle) `[table][lua]` |

*(Note: `StoryPanel.tbl` also has `10` rows with legacy `windowTypeId = 9`, which `StoryPanel.lua:63` clamps to `1` (`Default`) because `eWindowType > #self.tVariants` `[table][lua]`.)*

#### `StoryPanelUrgent` (`window_type = 6`) Display, Line-Wrapping & Overwrite Rules `[lua]`

In `StoryPanel.lua:62-135`:
- **Immediate Pop-In:** Variants `6` (`Urgent`) and `8` (`Informational`) call `wndVariant:Show(true, false)` (`bImmediate = true`), bypassing the slow fade-in used by narrative bubbles, and trigger `AlertFlash:Show(false, false, 2.0)` to pulse the highlight border `[lua]`.
- **Multi-LineAML Formatting:** Each line in `tLines` is escaped for `&`/`<`/`>` (preserving `<P>`/`</P>`) and wrapped in `<P Font="CRB_HeaderMedium" Align="Center" TextColor="UI_WindowTitleYellow">...</P>`, then auto-sized vertically around its center (`math.max(nTextHeight + nHeightPadding, nDefaultHeight)`) `[lua]`.
- **Single-Slot Overwrite (Back-to-Back Alerts):** `StoryPanel.lua` keeps **one** shared window and **one** `ApolloTimer` (`tTimer`) per `eWindowType` (`1..8`). Sending two `window_type = 6` packets in the same tick (for example, Stormtalon's *Static Charge* firing `536893` `'STORMTALON RADIATES WITH POWER!'` followed immediately by `330419` `'STORMTALON BURSTS WITH ELECTRICITY!'` `[retail-addon]`) logs **both** lines sequentially in `[Datachron]` chat, while the second packet replaces the on-screen `StoryPanelUrgent` banner text and resets its countdown timer `[code][lua]`.
- **Early Dismiss:** S2C **[0x0759 StoryPanelDialogHide](../protocol/0x0759-StoryPanelDialogHide.md)** (`0` bits) fires `StoryPanelDialog_Hide`, stopping all variant timers and hiding all 8 forms (`StoryPanel.lua:137-149`) `[code][lua]`.

### 2.3 `GameLib.CodeEnumStoryPanelStyle` (`style`), Duration & Sound Conventions `[code][table][lua]`

- **`style` (`GameLib.CodeEnumStoryPanelStyle`, `@0x140c317d0`):**
  `0 = Default`, `1 = Paper`, `2 = Electronic`, `3 = Eldan`, `4 = Arcane`, `5 = Natural`, `6 = Exile`, `7 = Dominion` `[code][lua]`.
  Although `FUN_14042a360` passes `style` as the 4th argument of `StoryPanelDialog_Show`, stock `StoryPanel:OnStoryShow(eWindowType, tLines, nDisplayLength)` (`StoryPanel.lua:62`) **only accepts 3 parameters and ignores `style` completely** `[lua]`. On the `149` `StoryPanel.tbl` `Urgent (6)` rows, designers wrote `0` (`Default`, 97 rows) or `2` (`Electronic`, 45 rows); sending `style = 0` on `0x075B` is always equivalent in stock UI `[table][lua]`.
- **Duration (`duration_ms`):**
  Across all `149` `windowTypeId == 6` (`Urgent`) rows in `StoryPanel.tbl`, the Build 16042 duration distribution is `[table]`:
  - **`5000 ms` (`5.0 s`) — `45` rows (modal default for boss mechanic alerts**, e.g. Redmoon Terror Laveka `2558..2571`, Matuk `2527..2528`, Metal Maw `2331/2345`).
  - `1000 ms` (`1.0 s`) — `25` rows (per-second `5..1` countdown ticks).
  - `6000 ms` (`6.0 s`) — `20` rows; `4000 ms` — `19` rows; `3000 ms` — `12` rows; `8000 ms` — `11` rows.
  - Because `0x075B`-sent Stormtalon's Lair alerts do not store a row in `StoryPanel.tbl`, their exact retail millisecond values are server-only (`[unproven]`), with **`5000` ms** (`5.0 s`) calibrated from the `StoryPanel.tbl` `Urgent` modal standard `[table]`.
- **Alert Audio (`sound_event_id` vs `0x0178 PlayAlertSound`):**
  - `128` of the `149` `Urgent (6)` rows in `StoryPanel.tbl` set **`soundEventId = 0`** (silent banner + `[Datachron]` line); the `21` audible rows use UI alert cues such as **`60383`** (`Play_UI_StoryPanel_Urgent`), **`7754`** (`Play_UI_AlertPopUp_GeneralOpen`), or **`5698`** (`Play_UI_60_MessageAlert_Digital`) `[table]`.
  - Do **not** rely on S2C **[0x0178 PlayAlertSound](../protocol/0x0178-PlayAlertSound.md)** (`FUN_1403c9b30` -> `GameFormula.tbl[1263]`): in Build 16042, `GameFormula.tbl` row `1263` (`0x4ef`) has `dataint0 = 0`, making `0x0178` a silent no-op `[code][table]`.

---

## 3. Weasel `LocalizedMessage` & `<player>` Unit-Name Substitution `[code][table]`

### 3.1 How `$(LightningRod_Target.name)` Resolves `<player>` `[code][table]`

In `en-US.bin`, Stormtalon's targeted *Eye of the Storm* / *Lightning Rod* alert (`LocalizedText 330449`) is stored literally as `[table]`:

```text
ELECTRICITY FLOWS THROUGH $(LightningRod_Target.name)!
```

Other boss and dungeon alerts in `en-US.bin` use the same named-token Weasel convention — e.g. `$(rvl_target.name)` (`495392`, `514122`), `$(rvl_me.name)` (`497882`), `$(Beacon_Target.name)` (`345005` Kel Voreth Slavemaster Drokk), `$(InkBomb_Target.name)` (`391378` Skullcano Bosun Octog), `$(Absorb_Target.name)` (`403673`), and `$(boss.name)` `[table]`.

`FUN_1406416d0` (`FormatLocalizedMessage`, called by `0x0738`, `0x073A`, `0x0753`, `0x075A`, `0x075B`, and `0x075C`) builds one `WeaselArg` object (`vtable 0x140b69170` / `0x140b69300` / `0x140b693c0`) per `LocalizedArg` entry (`read FUN_140080ee0`; see [LocalizedMessage](../protocol/_STRUCTS.md#localizedmessage)) `[code]`:

| `LocalizedArg.type` (`3` bits) | Wire Body (`body`) | Client Builder | Properties Exposed to Weasel (`$(token.prop)`) |
|---|---|---|---|
| `0` (`Creature`) | `18-bit creature_id` | `FUN_1404dc400` | `name` (`Creature2.localizedTextIdName`), gender (`+0x10`), faction (`+0x14`) `[code][table]` |
| `1` (`String`) | `wstring text` | `FUN_1404ddb40` | `name` = literal wide string `[code]` |
| `2` (`TextId`) | `21-bit text_id` | `FUN_1400b6390` + `vt[+0x88]` | `name` = `LocalizedText.tbl[text_id]` `[code][table]` |
| `3` (`Character`) | `u32 unit_id`, `wstring name`, `u32 level`, `2b gender`, `5b race`, `5b class`, `14b faction`, `3b path`, `14b title_id` | `FUN_1404dc000` | Inline player metadata (`name`, `level`, `gender`, `race`, `class`, `faction`, `path`, `title`, `fulltitle` if `unit_id` spawned, `player` flag if `unit_id == localPlayer`) — works even when the player is outside the receiver's AOI `[code]` |
| **`4` (`Unit`)** | **`u32 unit_id`, `18-bit creature_id`** | `FUN_1404db7e0` (or `FUN_1404dc400` fallback) | **Primary encounter unit/player binding:** looks up `unit = FUN_1403d90d0(world, unit_id)`. When spawned (`unit != NULL`), `FUN_1404db7e0` populates **`name` from `*(wchar_t **)(unit + 0x88)`** (the player or NPC's live display name), `level`, `gender`, `faction`, `race`, `class`, `title`, `fulltitle`, `path`, and `player` if `unit == world->localPlayer`. If `unit == NULL`, falls back to `Creature2[creature_id]` `[code]` |
| `5` (`LocalPlayer`) | `u32 unused` (`0`) | `FUN_1404db7e0(world->localPlayer)` | Always binds the receiving client's own `localPlayer` (`world + 0x78`) `[code]` |

### 3.2 Token Naming, Automatic Aliases & `count` (`+0x38`) `[code]`

For each `args[i]` (`0 <= i < arg_count`), `FUN_1406416d0` registers up to three lookup keys on the `WeaselArg` (`arg + 0x18` RB-tree, queried by `FUN_1400b6530` during `FUN_1400b7780` `$(key.prop)` evaluation) `[code]`:
1. **Explicit `arg.name` (`AsciiString` at `+0x40`):** when non-empty, `FUN_1406416d0` widens `arg.name` to UTF-16 and calls `vt[+0x48]` (`FUN_1400b67c0`), binding that exact placeholder identifier (e.g. `"LightningRod_Target"`). Matching in `FUN_1400b6530` (`FUN_14018e2c0`) is **case-sensitive** `[code]`.
2. **Built-in `self` / `target` Aliases:** `args[0]` automatically receives alias `L"self"` (`0x140b0a7c8`) and `args[1]` automatically receives alias `L"target"` via `vt[+0x50]` (`FUN_1400b67e0`), in addition to their explicit `arg.name` `[code]`.
3. **1-Based Positional Index:** `FUN_1400b7480` increments `fmt.argCount` (`+0x50`) and binds `"1"`, `"2"`, … (`L"%d"` at `0x1409d2fa4`), answering `$1n` / `$(1.name)` `[code]`.
4. **Integer `count` (`+0x38` -> `WeaselArg + 0x08`):** `FUN_1406416d0` unconditionally calls `vt[+0x68]` (`FUN_1400b69f0`), overwriting `WeaselArg + 0x08` (initialized to `1` in `FUN_1400b6390` and read via `vt[+0x18]` `FUN_1400b6660`) with `arg.count`. `IWeasel` (`FUN_1400bd6c0` / `FUN_1400bdd50`) reads `vt[+0x18]` for `$c` (integer), `$p` / `$#` / `$+` (`{p:...}` singular `count == 1` vs plural `count != 1`), `$t` (`ms` -> `MM:SS` / `HH:MM:SS`), and `$?q/.../`. **Normative server rule:** set **`count = 1`** on unit/player/string arguments (or the actual integer quantity when formatting `$c` / plural nouns) `[code]`.

### 3.3 Worked Wire Recipe — `330449` (`"ELECTRICITY FLOWS THROUGH <player>!"`) `[code][table]`

To show the red-triangle centre-screen alert and `[Datachron]` line `"ELECTRICITY FLOWS THROUGH Zephyr!"` for targeted player `target_unit_id`:

- **Opcode:** `0x075B StoryPanelText` (S2C)
- **`message.text_id` (`u32`):** `330449`
- **`message.text_line_id` (`u32`):** `0`
- **`message.arg_count` (`u8`):** `1`
- **`message.args[0]` (`LocalizedArg`):**
  - `type` (`3` bits): `4` (`LocalizedArgUnit` — or `3` `LocalizedArgCharacter` / `1` `LocalizedArgString` if `target_unit_id` might not be spawned)
  - `body.unit_id` (`u32`): `target_unit_id`
  - `body.creature_id` (`18` bits): `0`
  - `count` (`u32`): `1`
  - `name` (`AsciiString`): `long_form = 0`, `length = 19` (`7` bits), `chars = "LightningRod_Target"` (`19` ASCII bytes)
- **`sound_event_id` (`u32`):** `0` (or `60383` `Play_UI_StoryPanel_Urgent`; `[unproven]` which retail STL script passed)
- **`window_type` (`u32`):** `6` (`GameLib.CodeEnumStoryPanel.Urgent`)
- **`duration_ms` (`u32`):** `5000` (`5.0 s`, modal `StoryPanel.tbl` `Urgent` duration `[table]`)
- **`style` (`u32`):** `0` (`GameLib.CodeEnumStoryPanelStyle.Default`)

---

## 4. How Retail Tied Encounter Alerts to Spells (`Spell4` & `Spell4Effects`) `[code][table]`

### 4.1 Negative Client Proof: Spells Never Trigger Alerts Client-Side `[code]`

Decompilation of the `Spell4.tbl` client descriptor loader (`FUN_140568540`) and the 151-entry `CSpellEffect` factory (`FUN_140718120`, documented in [spell-effects.md](spell-effects.md)) proves `[code]`:
1. **Zero `Spell4.tbl` columns trigger StoryPanel or `[Datachron]` text on the client.** Specifically, `Spell4.ravelInstanceId` (`row + 0x18`), `spell4IdCastEvent00..03` (`row + 0x88..+0x94`), `castEventConditionEnum00..03` (`row + 0x17c..+0x188`), and `castEventTargetFlags00..03` (`row + 0x18c..+0x198`) are **completely unread by `WildStar64.exe`** `[code]`.
2. **Zero `Spell4Effects.tbl` `effectType` values trigger StoryPanel or `[Datachron]` text on the client.** None of the 22 client-active `CSpellEffect` subclasses call `FUN_14042a360`, `FUN_140003890`, or `FUN_1406416d0`, and **`effectType = 81` (`SpellEffectType_RavelSignal`)** instantiates the base no-op `CSpellEffect` (`vtable 0x140b6e240`) `[code]`.

### 4.2 Positive Table Proof: Retail's Server-Side `RavelSignal` (`effectType = 81`) & `[MESSAGING]` Spells `[table]`

Although ignored by the client, `Spell4.tbl` and `Spell4Effects.tbl` ship with Carbine's server-side encounter hooks intact (`554` Phase-1 rows / `1,300+` global rows of `effectType = 81` `RavelSignal`, `226` `Spell4` rows with `ravelInstanceId != 0`, and `23` `Spell4` rows with `spell4IdCastEvent00..03 != 0`) `[table]`:

1. **Embedded `effectType = 81` (`RavelSignal`) on Boss Mechanic Spells `[table]`:**
   When a boss spell starts, pulses, lands on a player, or is interrupted, its `Spell4Effects` row fires a server-side Ravel signal (`dataBits00` = signal delivery scope `1..5`, where `1` = caster/encounter script, `2` = radius broadcast using `dataBits03` float metres e.g. `100.0f`, `3` = team/warplot, `4` = target/instance, `5` = world/vignette; `dataBits01` = integer Ravel signal ID; `dataBits02` = optional integer payload; `targetFlags` = `1` Caster, `2` Target, `4` AoE Target) `[table]`:
   - **Targeted player mechanic (`targetFlags = 2`):** e.g. Stormtalon *Lightning Rod* (`Spell4 39793`) carries `Spell4Effects 87988` (`effectType = 81, targetFlags = 2, db0 = 4, db1 = 12648`) and `106182` (`db0 = 1, db1 = 15611`), passing the hit player (`targetFlags = 2`) to the Ravel script so it sends `0x075B` `330449` with `args[0] = { type = 4, unit_id = target, name = "LightningRod_Target" }`. Similarly, Aethros *Twister* (`Spell4 39648`) carries `Spell4Effects 90120` (`effectType = 81, targetFlags = 2, db0 = 1, db1 = 11708`) alongside `87275` (`effectType = 3` `ForcedMove` launch), signaling Ravel to send `0x075B` `328312` (`"A zephyr sweeps you off your feet!"`) to the launched player `[table]`.
   - **Cast / Phase / Interrupt hooks (`targetFlags = 1`):** e.g. Stormtalon *Static Charge* (`39613` / Veteran `63127`: signals `12633`, `20726`), *Lightning Storm* (`39825` / `63116`: signals `12642`, `15612`), *Thunder Call* (`39633`: signal `12835` `r = 100 m`), *Static Wave* (`40014` / `40016`: signals `15608`, `15607`), Aethros *Air Shift* (`26621` / `70570`: signals `7920`, `12594`, `21891` with `db2 = 3` gusts), Aethros *Tempest* (`39682` Normal `30 s` / `63114` Veteran `15 s`: signals `12916`, `12592`, `15601`, `15606`), and *Tempest* MoO interrupt (`39683`: signals `12916`, `15605`) `[table]`.
2. **Dedicated Server-Helper `[MESSAGING]` Spells (`Spell4.tbl`) `[table]`:**
   Carbine also authored zero-visual helper spells whose sole effect is `effectType = 81` (`RavelSignal`), allowing AI cast tables or cast-events to trigger boss VO barks and `0x075B` banners:
   - `Spell4 45583` — *Blade-Wind the Invoker Thunder Cross Messaging* (`[STL] e312 - Invoker - Thunder Cross - Messaging`, signal `15588`)
   - `Spell4 45586` — *Blade-Wind the Invoker Channel Phase Start Messaging* (`[STL] e312 - Invoker - Channel Phase Start - Messaging`, signal `15590`)
   - `Spell4 45592` — *Blade-Wind the Invoker Electrostatic Pulse Messaging* (`[STL] e312 - Invoker - Electrostatic Pulse - Messaging`, signal `15593`)
   - `Spell4 45595` — *Aethros Torrent Messaging* (`[MESSAGING][STL] e313 - Aethros - Torrent`, signal `15600`)
   - `Spell4 45597` — *Stormtalon Static Wave Interrupt Messaging* (`[STL] e314 - (N/V) Stormtalon - Static Wave Interrupt`, signal `15609`)
   - `Spell4 45599` — *Stormtalon Static Wave Start Messaging* (`[STL] e314 - (N/V) Stormtalon - Static Wave Start`, signal `15607`)
   - `Spell4 45682` — *Stormtalon Manifest Cyclone Messaging* (`[MESSAGING][STL] Miniboss - Manifest Cyclone`, signal `15630`)
   - `Spell4 45683` — *Electro Storm Messaging* (`[STL] Miniboss - Overseer Drift-Catcher Electro Storm Messaging`, signal `15631`)
   - `Spell4 64887` — *Hide Messaging Signal* (`[GA] e412 - Genetic Architect - Hide Signal Cast Event`, signal `20993` -> sends `0x0759 StoryPanelDialogHide`) `[table]`.

---

## 5. Stormtalon's Lair (`PE 145`) Encounter Alerts & Boss Barks `[table][code][retail-addon]`

### 5.1 Centre-Screen Red-Triangle Alerts (`0x075B StoryPanelText`, `window_type = 6`) `[table][code][retail-addon]`

None of the active Stormtalon's Lair alert `LocalizedText` IDs below appear in `StoryPanel.tbl` (only an unused early-beta wording `StoryPanel.tbl[1993]` -> `textId = 312396` `'The Thundercall Chanters channel their energies at the Invoker making him invincible!'` with `windowTypeId = 1`, `durationMS = 8000`, `style = 2` exists in `StoryPanel.tbl`) `[table]`. All live STL alerts below are sent via **`0x075B StoryPanelText`** with **`window_type = 6` (`Urgent`)** (producing both the red-triangle centre-screen banner and the `[Datachron]` chat line), **`style = 0`**, and recommended **`duration_ms = 5000`** (`[table]` `StoryPanel.tbl` `Urgent` modal duration; exact per-line retail ms/sound are `[unproven]`):

| Boss / Encounter | `LocalizedText` ID | Exact `en-US.bin` Text `[table]` | `LocalizedArg[]` | Recipient Scope | Trigger Mechanic, Linked `Spell4` / `RavelSignal` & Retail Context `[table][retail-addon]` |
|---|---|---|---|---|---|
| **Blade-Wind the Invoker** (`C2 17160` N / `33405` V) | **`331227`** | `"The channelers have made The Invoker invulnerable!"` | `0` args | Encounter party | Phase 2 split at **60% HP** (`BossMods v0.37` `{60, 0}`, CrashCourse, DungeonHelper): Blade-Wind disarms party, casts *Sonic Barrier*, and `Spell4 45586` (*Channel Phase Start Messaging*, `RavelSignal 15590`) fires while 4 `Thundercall Channeler`s (`C2 17173` N / `34702` V) channel invulnerability. |
| **Blade-Wind the Invoker** | **`334955`** | `"Static Wisps have appeared!"` | `0` args | Encounter party | Phase 2 channeler death: killing a `Thundercall Channeler` spawns an orbiting `Static Wisp` (`C2 36598` N / `67379` V; 1 wisp per dead channeler up to 4 `[retail-addon]`). *(Fires on first wisp spawn or per wave; exact single-vs-repeat cadence `[unproven]`.)* |
| **Blade-Wind the Invoker** | **`331228`** | `"The Invoker has lost his protection!"` | `0` args | Encounter party | Phase 3 transition when all 4 `Thundercall Channeler`s are dead: invulnerability barrier drops, second disarm fires, and *Electrostatic Pulse* (`45592`, `RavelSignal 15593`) begins. |
| **Aethros** (`C2 17166` N / `32703` V) | **`327845`** | `"Aethros starts to dissipate!"` | `0` args | Encounter party | Phase 1 -> Add split (**80% and 40% HP** per `BossMods v0.37`; Dulfy: *"At end of this cast [Air Shift], he will disappear and summon three adds ... You will also see a text on your screen that says Aethros starts to dissipate!"*): `Spell4 26621` (*Air Shift*, `2000 ms`, `RavelSignal 7920` / `12594`, `db2 = 3`) spawns 3 `Gust of Aethros` (`C2 17316` N / `34707` V). *(Note: `290528` `'((Aethros tears apart, creating gusts of wind!))'` is an older/emote-style sibling string in `en-US.bin` `[table]`; whether sent alongside `327845` is `[unproven]`.)* |
| **Aethros** | **`327846`** | `"Aethros has coalesced!"` | `0` args | Encounter party | End of Gust split / Phase 2 start when all 3 `Gust of Aethros` adds die and Aethros re-forms at the far end of the hall, knocking players back to the entrance. |
| **Aethros** | **`327847`** | `"Aethros begins to gather power!"` | `0` args | Encounter party | Start of Aethros's lethal *Tempest* cast (`Spell4 39682` Normal `30,000 ms` / `Spell4 63114` Veteran `15,000 ms`; `RavelSignal` `12916`, `12592`, `15601`, `15606`). |
| **Aethros** | **`328935`** | `"Aethros has reached 25% power!"` | `0` args | Encounter party | **25% elapsed** of *Tempest* cast (`7.5 s` Normal / `3.75 s` Veteran; Dulfy: *"The text on the screen (Aethros has reached X% power), tells you how far he has casted Tempest"*). |
| **Aethros** | **`347212`** | `"Aethros has reached 50% power!"` | `0` args | Encounter party | **50% elapsed** of *Tempest* cast (`15.0 s` Normal / `7.5 s` Veteran); stop sending remaining progress banners if *Tempest* is interrupted (`Spell4 39683` MoO, `RavelSignal 15605`). |
| **Aethros** | **`347214`** | `"Aethros has reached 75% power!"` | `0` args | Encounter party | **75% elapsed** of *Tempest* cast (`22.5 s` Normal / `11.25 s` Veteran). |
| **Aethros** (`Aethros Twister` `C2 31592` N / `34712` V) | **`328312`** | `"A zephyr sweeps you off your feet!"` | `0` args | **Hit player only** | Sent to the individual player struck by `Spell4 39648` (*Twister*, `eff 87275` `ForcedMove` + `eff 90120` `RavelSignal 11708` with `targetFlags = 2` Target; also tracks Challenge `"Defeat Aethros without anyone being caught by a tornado"` `296170`). |
| **Stormtalon** (`C2 17163` N / `33406` V) | **`330305`** | `"STORMTALON IS GATHERING ELECTRICITY!"` | `0` args | Encounter party | Cast-start / wind-up sibling of *Static Charge* (`Spell4 39613` / `63127`, `2000 ms` cast) or *Static Wave* (`40016` / `45599`, `RavelSignal 15607`) (`[candidate]` exact trigger between `63127` start vs `40016`). |
| **Stormtalon** | **`536893`** | `"STORMTALON RADIATES WITH POWER!"` | `0` args | Encounter party | *Static Charge* completion (`Spell4 39613` / `63127`, `RavelSignal 12633` + `20726`), paired immediately before `330419` as Stormtalon gains his stacking damage buff (`534671`; Dulfy: *"Immediately after this cast, you will see two text messages on your screen: Stormtalon Radiates with Power! ... Stormtalon Bursts with Electricity!"*). |
| **Stormtalon** | **`330419`** | `"STORMTALON BURSTS WITH ELECTRICITY!"` | `0` args | Encounter party | *Static Charge* / *Lightning Strike* AoE barrage start (`Spell4 39613` / `63127` -> `39596` / `63252..63259`, `RavelSignal 20729`). `BossMods v0.37` matches `"ELECTRICITY!"` on channel `"Datachron"` to start a `6 s` `"Run for your life!"` bar `[retail-addon]`. |
| **Stormtalon** | **`330449`** | `"ELECTRICITY FLOWS THROUGH $(LightningRod_Target.name)!"` | `1` arg: `type=4` (`Unit`), `unit_id=target`, `count=1`, `name="LightningRod_Target"` | Encounter party | Phase 2 (*Eye of the Storm*, `<= 55%` HP, repeating every `~35 s` per `BossMods v0.37` or `55%/30%/5%` HP per Dulfy): `Spell4 75872` (*Target Selection*, `RavelSignal 26702`) -> `Spell4 39793` (*Lightning Rod*, `eff 87988` `RavelSignal 12648` `targetFlags = 2`, `eff 106182` `RavelSignal 15611`) + `Spell4 39825`/`63116` (*Lightning Storm*, `RavelSignal 12642`, `15612`). `BossMods v0.37` matches `"ELECTRICITY FLOWS"` on channel `"Datachron"` to start a `35 s` `"Next Eye of the Storm"` timer `[retail-addon]`. |

### 5.2 Companion Boss VO Barks (`0x0753 UnitSay` / `0x075C UnitYell`) & Post-Boss Communicator Calls `[table][code][retail-addon]`

Separate from `0x075B` mechanic banners, Stormtalon's Lair bosses speak voiced combat lines over **[0x0753 UnitSay](../protocol/0x0753-UnitSay.md)** (`as_emote = 0, bubble_only = 0` -> `ChatChannel_NPCSay = 20` + 3D bubble + `FUN_140472ed0` VO; confirmed on `"NPC Say"` by `BossMods.lua:276-294` `[retail-addon]`) or **[0x075C UnitYell](../protocol/0x075C-UnitYell.md)** (`ChatChannel_NPCYell = 21`):

1. **`Creature2ActionText.tbl` Combat Barks (On-Aggro / On-Kill / On-Death) `[table]`:**
   - **Blade-Wind (`Creature2ActionText 708`, linked on `C2 17160` — apply to `33405` Veteran as well):**
     - Aggro (`event 11`): `430096` (`"You dare face Stormtalon's champion?"`, also `331221..331223`, `534455..534472` scripted cast/phase barks).
     - Player Kill: `430069` (`"It is death to oppose the will of Stormtalon..."`), `430070` (`"The storm has destroyed you!"`), `430071` (`"Feeble outsiders. This cave shall be your tomb..."`).
     - Death: `430066` (`"Stormtalon... I have... failed you..."`), `430067` (`"The Masters... will be... displeased."`), `430068` (`"Soon... you all... will die..."`).
   - **Aethros (`Creature2ActionText 709`, linked on `C2 17166` — apply to `32703` Veteran as well):**
     - Intro / Aggro: `430311` (`"Aethros guards the way to the Godmaker. You will find only death here."`), `430237..430241`.
     - Split / *Tempest* / MoO Interrupted (`45595`, `39682`/`63114`, `39683`): `430217..430221` (split), `430242..430244` (*Tempest* start), `430255..430260` (*Tempest* progress), `430247..430251` (*Tempest* wipe), `430212..430216` (*Tempest* interrupted MoO, e.g. `430216` `"Arrrgghh! My Tempest has been shattered!"`).
     - Player Kill: `430076..430079`; Death: `430072..430075` (`430073` `"Aethros... has... fallen."`).
   - **Stormtalon (`Creature2ActionText 710`, linked on both `C2 17163` Normal and `33406` Veteran):**
     - Intro / Aggro: `430268..430272` (`430269` / `438396` `"STORMTALON ARISES!"`).
     - *Static Wave* / *Lightning Rod* (`45599`, `45597`, `39793`): `430294..430298` (`430297` / `438383` `"STORMTALON HAS CHOSEN!"`), `430301..430305`, `430278..430282` (interrupted).
     - Player Kill: `430084..430087`; Death: `430080..430083` (`430081` `"I... AM... STORM... talon..."`).
2. **Post-Boss Communicator Calls (`0x0757 CommunicatorMessage`) `[table]`:**
   - `CommunicatorMessages 6753` (Exile, `Creature2 12953` Belle Walker, text `550170`) and `6758` (Dominion, `Creature2 28759` Axis Pheydra, text `550183`) fire after Blade-Wind's death (`flags & 1`), opening `CommDisplay` and posting `[Datachron] <Caller>: ...` `[code][table][lua]`.

---

## 6. Provenance Boundary — What Remains `[unproven]`

- **Exact per-alert `duration_ms` and `sound_event_id` on `0x075B`-sent alerts `[unproven]`:** Because retail sent STL's mechanic alerts via `0x075B StoryPanelText` rather than `0x075A StoryPanelById`, their exact millisecond durations and whether `sound_event_id` was `0` or `60383` (`Play_UI_StoryPanel_Urgent`) lived only in server-side Ravel scripts (`5000 ms` and `0` / `60383` are calibrated from the `149` `StoryPanel.tbl` `windowTypeId = 6` rows `[table]`).
- **Server-side Ravel signal dispatch table `[unproven]`:** `Spell4Effects` `effectType = 81` (`dataBits00` scope, `dataBits01` signal ID) names the exact signal integers (`7920`, `11708`, `12592`, `12594`, `12633`, `12642`, `12648`, `12835`, `12916`, `15588..15631`, `20726`, `20729`, `21891`, `26702`), but the mapping from signal ID to Ravel state-machine action is server-only.
- **Unused / legacy STL `en-US.bin` strings `[unproven]`:** Whether `290528` (`'((Aethros tears apart, creating gusts of wind!))'`) or `330305` (`'STORMTALON IS GATHERING ELECTRICITY!'`) still fired alongside `327845` / `536893` + `330419` in Build 16042 or belonged to an earlier beta revision (`StoryPanel[1993]` `312396`) is not recorded in client tables or public boss mods.
