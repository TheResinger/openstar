---
opcode: 0x0805
name: SpellInteractionResult
direction: C2S
client_functions:
  size: FUN_1400943c0
  write: FUN_1400943d0
  sender: FUN_1405465a0
  send: FUN_1403f4900
  uses: FUN_14053d1f0, FUN_14053dd00, FUN_14055de80, FUN_14055e180, FUN_140568540, FUN_140565020, FUN_1403b92a0, FUN_1403ba550, FUN_1403bad30, FUN_14053df40, FUN_14053e1b0, FUN_14039ce20, FUN_14077bd10, FUN_140779580, FUN_140779660, FUN_1407798c0, FUN_1407799e0, FUN_140779a70, FUN_140779bc0, FUN_140779be0, FUN_140779d40, FUN_140779e40, FUN_140779f80, FUN_14077a000, FUN_14077a120, FUN_14077a260, FUN_14077a5c0, FUN_14077ab20, FUN_14077ad70, FUN_14077adb0, FUN_14077b650, FUN_14077b6f0, FUN_14077b750, FUN_14077b780, FUN_14077b7b0, FUN_14077b7c0, FUN_14077b830, FUN_14077b860, FUN_14077ba30, FUN_14077bb20, FUN_14077bb50, FUN_14077bbe0, FUN_14077bc40, FUN_14077bc90, FUN_140755000, FUN_1407550d0, FUN_140755100, FUN_140755130, FUN_1407551c0, FUN_140755220, FUN_140755330
status: verified
date: 2026-12-24
---

# 0x0805 SpellInteractionResult (C2S)

Reports client-side interaction (CSI) minigame start and terminal outcome states (`3` started, `1` succeeded, `0` failed/aborted after start, `2` cancelled/aborted before start) for an active local-player spell cast whose `Spell4Base.castMethod == 5`.

**Where in the flow:** in world, after S2C [0x07FD SpellStartOwn](0x07FD-SpellStartOwn.md) or [0x07FF SpellStart](0x07FF-SpellStart.md) starts a `castMethod == 5` cast on the local player (`world + 0x78`). Strictly **C2S** (`FUN_14006c290` at `0x140074353..0x140074382` registers `size = FUN_1400943c0`, `write = FUN_1400943d0`, `read = 0`, in-memory size `0x0c`; the world S2C jump-table slot at `0x1403f31d4` resolves to the default unhandled label `0x1403f12d2`; `FUN_1405465a0` sends `0x0805` through `FUN_1403f4900`: `0x0244{0x038C{frame}}` with `0x038C` selector `3`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 32 | u32 | `casting_id` | Server-assigned cast ID (`*(uint32_t *)(cast + 0x5c)`), bound from S2C [0x07FD](0x07FD-SpellStartOwn.md) or [0x07FF](0x07FF-SpellStart.md) `casting_id` (not the client's `client_cast_id` at `cast + 0x60`) |
| 1 | 3 | bits | `interaction_result` | Unsigned 3-bit CSI callback state (`+0x04`): `3` started (non-terminal), `1` succeeded (terminal), `0` failed/aborted after start or destructor cleanup (terminal), `2` cancelled/aborted before start (terminal); `4..7` never sent |
| 2 | 32 | u32 | `spell4_base_id_plus_one` | `(Spell4Base.ID + 1) mod 2^32` (`+0x08`), computed in `FUN_1405465a0` (`0x1405465cf..0x1405465db`) as `*(uint32_t *)(*(cast + 0x138)->+0x70 + 0x04) + 1`, where `descriptor + 0x04` is the raw `Spell4Base.ID` (`Spell4.spell4BaseIdBaseSpell`, i.e. the unincremented `spell4_base_id` key of [0x01A0 AbilityBook](0x01A0-AbilityBook.md)) |

Types: `bits` = unsigned value of that many bits, LSB first in the stream; `u32` = 32-bit unsigned integer. Total payload size is **67 bits** (`0x43` bits in `FUN_1400943c0`), packed continuously with **no byte alignment** before `spell4_base_id_plus_one` (`FUN_1400943d0` advances by `0x20`, `0x03`, and `0x20` bits at `0x140094458`, `0x1400944f9`, and `0x14009459d`).

## Behaviour

### 1. Cast Binding (`0x07FD` / `0x07FF`) and CSI Registration (`FUN_14053dd00` -> `FUN_14077bd10`)

- **Server `casting_id` source (high confidence):**
  - On S2C [0x07FD SpellStartOwn](0x07FD-SpellStartOwn.md), `FUN_1405a4e60` binds the pending cast to `msg.casting_id` via `FUN_14055de80` (writing `cast + 0x5c`) and calls `FUN_14053dd00(cast)` (`0x1405a4ef1`).
  - On S2C [0x07FF SpellStart](0x07FF-SpellStart.md), `FUN_1405a51a0` creates/populates the cast via `FUN_140561780` -> `FUN_14053d1f0` (`0x14053d214`: `*(uint32_t *)(cast + 0x5c) = params->casting_id`) and calls `FUN_14053dd00(cast)` (`0x1405a541a`).
- **Registration guards in `FUN_14053dd00` (`0x14053dd0f..0x14053dda2`, high confidence):**
  `FUN_14053dd00` is the sole caller of the CSI factory `FUN_14077bd10` in `WildStar64.exe` (`0x14053dda2`). It registers the `0x0805` callback `FUN_1405465a0` **only** when all three conditions hold:
  1. `*(int *)(*(cast + 0x138)->+0x70 + 0x18) == 5` — `Spell4Base.castMethod == 5` (copied from `Spell4Base` row `+0x50` in `FUN_140568540`). Note: `46` rows in `Spell4Base.tbl` have non-zero `clientSideInteractionId` with `castMethod` `0` or `8`; those never enter `FUN_14077bd10` via `FUN_14053dd00`.
  2. `*(DAT_140c65898 + 0x78) != 0` — local player unit (`world + 0x78`) exists.
  3. `*(uint32_t *)(cast + 0x154) == *(uint32_t *)(*(world + 0x78) + 0x08)` — `caster_unit_id` matches the local player unit's ID (other units' `castMethod == 5` casts do not instantiate a CSI on this client).
- When satisfied, `FUN_14053dd00` releases any existing `*(cast + 0x210)` (`vtable + 0x08`) and calls `FUN_14077bd10(cast + 0x210, &init)` with `init = { csi_id, caster_unit_id, target_unit_id, 0, callback = FUN_1405465a0, ctx = cast }`.

### 2. Minigame Selection (`Spell4Base.clientSideInteractionId`) vs Wire Trailing Key (`Spell4Base.ID + 1`)

- **Minigame factory key (`Spell4Base.clientSideInteractionId` -> `ClientSideInteraction.tbl`, high confidence):**
  - `FUN_14053dd00` (`0x14053dd61..0x14053dd7b`) reads `csi_id = *(uint32_t *)(*(cast + 0x138)->+0x08 + 0x30)`, populated in `FUN_14055e180` (`0x14055fd08..0x14055fd10`) from `Spell4Base` row `+0x78` (`Spell4Base.clientSideInteractionId`).
  - `FUN_14077bd10` looks up `csi_id` in `ClientSideInteraction.tbl` (`FUN_1401f42e0`, `1057` rows; `1133` `Spell4Base.tbl` rows have `castMethod == 5`, of which `6` have `clientSideInteractionId == 0` — IDs `3360, 4659, 26476, 27351, 41719, 47360` — and abort at `0x14077bd20` without creating a CSI or sending `0x0805`).
  - `FUN_14077bd10` switches on `ClientSideInteraction.interactionType` (`row + 0x04`, cases `0..7` via jump table `0x14077c17c`). `FUN_140755330` registers the corresponding `CSIsLib` Lua constants:

    | `interactionType` | `CSIsLib` constant | Vtable | Init (`+0x80`) | Auto-starts in Init? |
    |---:|---|---|---|---|
    | `0` | `ClientSideInteractionType_PressAndHold` | `0x140b76a50` | `FUN_140779d40` | No |
    | `1` | `ClientSideInteractionType_RapidTapping` | `0x140b76810` | `FUN_14077a000` | No |
    | `2` | `ClientSideInteractionType_PrecisionTapping` | `0x140b768a0` | `FUN_14077a3a0` | No |
    | `3` | `ClientSideInteractionType_Metronome` | `0x140b76930` | `FUN_14077ab20` | No |
    | `4` | `ClientSideInteractionType_YesNo` | `0x140b76780` | `FUN_14077b650` | **Yes** (`0x14077b6cf`) |
    | `5` | `ClientSideInteractionType_Memory` | `0x140b766f0` | `FUN_14077b7c0` | No |
    | `6` | `ClientSideInteractionType_Keypad` | `0x140b76660` | `FUN_14077bbe0` | No |
    | `7` | `ClientSideInteractionType_RapidTappingInverse` | `0x140b76810` | `FUN_14077a000` | **Yes** (`0x14077a0a3`) |

- **Wire trailing field (`Spell4Base.ID + 1`, high confidence):**
  - Neither `ClientSideInteraction.ID` nor `interactionType` is sent on the wire.
  - `FUN_140568540` looks up `Spell4.tbl` (`puVar2 = FUN_140236580(spell4_id)`) and `Spell4Base.tbl` (`FUN_140236e00(puVar2[4])`), storing `*descriptor = puVar2[0]` (`Spell4.ID`) and `*(descriptor + 0x04) = puVar2[4]` (`Spell4.spell4BaseIdBaseSpell` at `Spell4` row `+0x10`, which equals `Spell4Base.ID`).
  - [0x01A0 AbilityBook](0x01A0-AbilityBook.md) (`FUN_1403b92a0` -> `FUN_1403ba550`) keys the `world + 0xaa8` ability map by raw `Spell4Base.ID` (`spell4_base_id`, unincremented), and `FUN_140565020` passes `*(descriptor + 0x04)` directly to `FUN_1403bad30(world, base_id, spec)`.
  - `FUN_1405465a0` (`0x1405465cf..0x1405465db`) loads `EAX = *(uint32_t *)(*(cast + 0x138)->+0x70 + 0x04)` (`Spell4Base.ID`) and executes `INC EAX` before writing `msg.spell4_base_id_plus_one`. Thus the wire field is **`Spell4Base.ID + 1`** (one greater than `0x01A0`'s `spell4_base_id`).

### 3. 3-Bit `interaction_result` Codes (`3`, `1`, `0`, `2`)

`FUN_1407798c0` stores `callback = FUN_1405465a0` at `csi + 0x80`, `ctx = cast` at `csi + 0x88`, registers the active CSI at `*(world + 0x7188)` via `FUN_14039ce20`, and fires `ProgressClickWindowCompletionLevel(0, false)` (derived `Init` methods then fire `ProgressClickWindowDisplay(true)`). Exhaustive cross-reference analysis of `FUN_140779a70` and all 19 callers of `FUN_140779660` proves all four emitted codes (high confidence):

| Code | State | Client emission paths (proven from `WildStar64.exe`, `CSI.lua`, and `CSI.xml`) |
|---:|---|---|
| `3` | **Started** (non-terminal) | `FUN_140779a70`: when `*(int *)(csi + 0xa8) == 0`, calls `callback(3, cast)` **before** setting `*(int *)(csi + 0xa8) = 1` (`CSIsLib.IsCSIRunning() == true`) and recording start tick `csi + 0x9c`. Reached via: (1) `CSIsLib.StartActiveCSI()` (`FUN_1407550d0` -> `vtable + 0x50`: `FUN_140779a70`, `FUN_14077ad70`, `FUN_14077b830`) on Interact key down (`CSI.lua:658,667`), first `Keypad` digit (`CSI.lua:734`), or `Memory` Start button (`CSI.lua:786`); (2) `CSIsLib.CSIProcessInteraction(true)` (`FUN_1407551c0` -> `vtable + 0x28`: `FUN_140779f80`, `FUN_14077a260`) on `PressAndHold` / `RapidTapping`; (3) **automatically during `Init`** for `YesNo` (`4`, `FUN_14077b650`) and `RapidTappingInverse` (`7`, `FUN_14077a000` at `0x14077a0a3`). |
| `1` | **Succeeded** (terminal) | `FUN_140779660(csi, 1)`: guarded by `*(int *)(csi + 0x08) == 0` (sets `+0x08 = 1` and `+0xa8 = 0`, invokes `callback(1, cast)`, hides UI via `ProgressClickWindowDisplay(false)`, and clears `world + 0x7188`). Reached on: `PressAndHold` bar `>= 1.0` (`FUN_140779e40`); `RapidTapping` bar `>= 1.0` / `RapidTappingInverse` bar `<= 0.0` (`FUN_14077a120`); `PrecisionTapping` bar `>= 1.0` with active tap windows hit (`FUN_14077a5c0`); `Metronome` target swing count reached (`FUN_14077adb0`); `YesNo` Yes button (`CSI.lua:227` -> `FUN_14077b780`); `Memory` completing `ClientSideInteraction.threshold` rounds (`FUN_14077b860`); `Keypad` entering integer matching `ClientSideInteraction.threshold` (`CSI.lua:760` -> `FUN_14077bc40`). |
| `0` | **Failed / Aborted after start** (or destructor cleanup; terminal) | `FUN_140779660(csi, 0)`: standard post-start failure/abort outcome across all types, plus fallback destructor cleanup: (1) `ClientSideInteraction.duration` timeout after start (`FUN_1407799e0` at `0x140779a5d`, all types except `5` `Memory` when `duration != 0`); (2) `PrecisionTapping` mistimed tap or missed window (`FUN_14077a5c0`); (3) `Metronome` misses `> threshold` (`FUN_14077adb0`); (4) `YesNo` No/Close button (`CSI.lua:214` -> `FUN_14077b750`), cancel (`FUN_14077b7b0`), or player movement when `(flags & 1) == 0` (`FUN_14077b6f0`); (5) `Memory` wrong option (`FUN_14077bb50`), per-round input timeout `duration * round` (`FUN_14077bb20`), or movement when `(flags & 1) == 0` (`FUN_14077b6f0`); (6) `Keypad` wrong code (`FUN_14077bc40`) or movement when `(flags & 1) == 0` (`FUN_14077bc90`); (7) UI cancel (`FUN_140779bc0`), spell-range loss (`FUN_1407799e0` -> `FUN_140779be0`), superseding CSI (`FUN_14039ce20`), or S2C `0x07FA`/`0x07FE`/`0x07F9` cast end (`FUN_14053df40` / `FUN_14053e1b0`) **while running (`+0xa8 != 0`)**; (8) base destructor `FUN_140779580` (`0x14077959e`) if destroyed while `+0x08 == 0`. |
| `2` | **Cancelled / Aborted before start** (terminal) | `FUN_140779bc0` (`vtable + 0x58` on types `0, 1, 2, 3, 5, 6, 7`): passes `2` to `FUN_140779660` whenever `*(int *)(csi + 0xa8) == 0` (`StartActiveCSI` has not run, so `3` was not sent; note `4` `YesNo` and `7` `RapidTappingInverse` auto-start in `Init` so `+0xa8` is already `1` after `Init`). Reached via **four verified client paths**: (1) **UI cancel before starting** (`CSI.lua:626-635`, `CSI.xml:40,65,108,161,163,166,194`: pressing `Escape` on `PressAndHold`, `RapidTapping`, `PrecisionTapping`, `Metronome`, `Keypad`, or `Memory`, or clicking `CloseBtn` on `Keypad`/`Memory`, calls `CSIsLib.CancelActiveCSI()` `FUN_140755100` -> `vtable + 0x58`); (2) **pre-start spell-range/cast loss** in per-frame tick `FUN_1407799e0` (`FUN_140779be0` -> `FUN_1403ad690 == 0` -> `vtable + 0x58`); (3) **1000 ms reopen throttle or superseding CSI** in `FUN_1407798c0` -> `FUN_14039ce20` (reopening type `1, 2, 3, 7` within `1000 ms` of `world + 0x7190` fails `FUN_14039ce20` and calls `vtable + 0x58` before `+0xa8` is set; replacing an unstarted `world + 0x7188` CSI also calls `vtable + 0x58`); (4) **S2C cast termination before start** (`FUN_14053df40` on `0x07FA`, `FUN_14053e1b0` on `0x07FE`/`0x07F9` calling `(*csi + 0x58)()` on `cast + 0x210` while `+0xa8 == 0`). |

### 4. Session Ordering and Server Implementation Rules

1. **At-most-once terminal packet per CSI (`csi + 0x08`):** `FUN_140779660` sets `*(int *)(csi + 0x08) = 1` before invoking `callback`, so a normal CSI session emits either `[3]` followed by a single `[1]` or `[0]`, or a single `[2]` (without `[3]`) if cancelled/aborted before starting.
2. **Ignore late `0x0805` (`2` or `0`) after server-initiated cast end (`FUN_14053df40`, `FUN_14053e1b0`):** When the server ends or fails an active `castMethod == 5` cast with [0x07FA SpellFailed](0x07FA-SpellFailed.md), [0x07FE SpellFinish](0x07FE-SpellFinish.md), or [0x07F9 SpellFinishWithReason](0x07F9-SpellFinishWithReason.md) while the client's CSI is still open (`*(int *)(csi + 0x08) == 0`), `FUN_14053df40` / `FUN_14053e1b0` invokes `(*csi + 0x58)()`, causing the client to echo a trailing `0x0805` (`2` if unstarted, `0` if running) for that just-terminated `casting_id`. A server must silently ignore `0x0805` for unknown/completed `casting_id` values. Conversely, if the client already sent `1`, `0`, or `2` (`+0x08 == 1`), the server's reply `0x07FE` / `0x07F9` / `0x07FA` does **not** emit a second `0x0805`.
3. **Server must finish the cast after terminal `0x0805`:** `FUN_140779660` closes the CSI UI (`world + 0x7188 = 0`) and sends `0x0805`, but leaves the cast object (`cast + 0x150 == 2`) alive in `DAT_140c65b70` until S2C `0x07FE` / `0x07F9` / `0x07FA` arrives.

## Second-reading verification

- **Confirmed:** C2S direction; 67-bit unaligned `{u32 casting_id, 3-bit interaction_result, u32 spell4_base_id_plus_one}` layout (`FUN_1400943c0`, `FUN_1400943d0`, `FUN_1405465a0`); `casting_id` sourced from `0x07FD`/`0x07FF` (`cast + 0x5c`); `FUN_14053dd00` `castMethod == 5` + local-player (`world + 0x78`) registration guards; `Spell4Base.clientSideInteractionId` (`+0x78` -> `[+0x138]->+0x08 + 0x30`) factory lookup in `ClientSideInteraction.tbl` (`FUN_14077bd10`); and `Spell4Base.ID + 1` trailing wire word (`0x01A0` `world + 0xaa8` key + 1).
- **Corrected / completed:**
  1. Added `size: FUN_1400943c0` and full helper chain to `client_functions`, reformatted to standard repo spec layout, and promoted status from `partial` to `derived`.
  2. Proved `interaction_result == 2` is **actively emitted** by the stock client (4 verified paths via `FUN_140779bc0`: Escape/Close UI cancel before start in `CSI.lua`/`CSI.xml`, pre-start range loss in `FUN_1407799e0` -> `FUN_140779be0`, 1000 ms reopen throttle / superseding CSI in `FUN_14039ce20`, and S2C `0x07FA`/`0x07FE`/`0x07F9` before start in `FUN_14053df40`/`FUN_14053e1b0`), resolving the earlier draft's "2 unverified" open item.
  3. Expanded `interaction_result == 1` and `0` from single examples (`Memory` completion and destructor cleanup) to all 8 CSI types (`0..7`), including auto-start of `3` during `Init` on `YesNo` (`4`) and `RapidTappingInverse` (`7`), duration/round timeouts, movement checks (`flags & 1`), and late `0`/`2` echo on server cast termination.
  4. Verified `descriptor + 0x04 = Spell4.spell4BaseIdBaseSpell` (`Spell4Base.ID`) directly in `FUN_140568540` alongside `0x01A0`'s `FUN_1403b92a0` / `FUN_1403ba550`.

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`, `.tbl` metadata/rows, and stock `CSI.lua`/`CSI.xml`):** C2S-only registration, 67-bit wire layout, `casting_id` binding from `0x07FD`/`0x07FF`, `castMethod == 5` local-caster registration, all 8 `ClientSideInteraction` types, all 4 `interaction_result` codes (`3, 1, 0, 2`) and absence of `4..7`, and `Spell4Base.ID + 1` computation.
- **Unproven from client binary alone:**
  1. Whether the server validates `spell4_base_id_plus_one == active_cast.spell4_base_id + 1` strictly or keys solely on `casting_id`.
  2. Exact server-side timer grace tolerances when enforcing `ClientSideInteraction.duration` after receiving `interaction_result == 3`.

## Evidence

- Registry entry: opcode 2053 (`0x0805`, `0x140074353..0x140074382`).
- Capture (real client, the exit of the Novice tutorial, 2026-12-24 20:51:47): F on a departures terminal, then `{casting_id = 0x24085, interaction_result = 3, spell4_base_id_plus_one = 0x50ac}`, and on the Yes 1.2 s later the same with `interaction_result = 1`; the server then finished the quest objective and moved the player. The spell is `Spell4` 34681, whose base is `0x50ab` (20651): the base id plus one, as derived. Its `ClientSideInteraction` is row 357 (`YesNo`).
