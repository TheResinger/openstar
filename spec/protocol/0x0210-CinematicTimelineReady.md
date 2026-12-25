---
opcode: 0x0210
name: CinematicTimelineReady
direction: S2C
client_functions:
  read: FUN_14007d8e0
  dispatcher: 0x1403ee816
  uses: FUN_1405cca00, FUN_1405cc090, FUN_1405ccee0, FUN_1405cd070, FUN_1405cd150, FUN_1405ce500, FUN_14053b9c0, FUN_1406016c0
status: rig-verified
date: 2026-11-18
---

# 0x0210 CinematicTimelineReady (S2C)

Empty S2C barrier packet telling the client's cinematic director (`*(world + 0x7198)`) that the server has finished streaming pre-start setup and timeline commands for the current cinematic, so playback may start immediately or arm deferred readiness.

**Where in the flow:** in world, sent at the end of a cinematic setup batch (after [0x0232](0x0232-CinematicNotify.md) / optional [0x0222](0x0222-CinematicMessage0222.md), actor/sound/model prep packets, and queued `timeline_offset_ms` commands such as `0x0211..0x0231`). Strictly **S2C** (`FUN_14006c290` at `0x14006e53c..0x14006e568` registers struct size `0x01`, `size = 0`, `write = 0`, `read = FUN_14007d8e0`; world S2C jump-table slot `0x1403f1a00` dispatches to `0x1403ee816..0x1403ee857`).

## Fields in wire order

| # | bits | type | name | meaning |
|---|---|---|---|---|
| — | 0 | — | — | Empty payload (`FUN_14007d8e0` returns `1` immediately without reading the bitstream) |

Total payload size is **0 bits** (`registry.tsv` allocates a 1-byte dummy C++ struct `0x01`).

## Behaviour

### 1. Immediate vs Deferred Start Gate (`0x1403ee816..0x1403ee857`)

Let `D = *(world + 0x7198)` be the client cinematic director (`R14 = *(RBX + 0x7198)` in `FUN_1403ec6a0`). If `D == NULL`, `0x0210` does nothing. Otherwise, the handler checks four readiness conditions (high confidence):

1. `*(int *)(D + 0x1c) == 0` — pre-start hold timer (`D + 0x20`, armed by [0x0222](0x0222-CinematicMessage0222.md) via `FUN_1405cdad0`) is not active.
2. `*(uint64_t *)(D + 0x260) == 0` — pending [0x0228](0x0228-CinematicActor.md) cinematic actor-load list (`D + 0x258`, count at `+0x260`) is empty.
3. `*(int *)(D + 0x28) == 0` — director is not already in the post-readiness `world + 0x28 == 0` wait stage.
4. `FUN_1405ccee0(D) == 0` — walks the prepared sound list at `D + 0x308` (populated by `FUN_1405cf8e0`) and returns `1` if any sound object returns non-zero (still loading) from `(*sound + 0x20)(sound)`.

- **Immediate start:** When all four checks pass, `0x1403ee845` calls `FUN_1405cca00(D)` directly.
- **Deferred start:** If any check fails, `0x1403ee84c` sets `*(uint32_t *)(D + 0x24) = 1`. On subsequent client ticks (`FUN_1405cc090` at `0x1405cc7d6..0x1405cc852`), while `D + 0x24 != 0`, the director re-evaluates `D + 0x1c == 0`, `D + 0x260 == 0`, `D + 0x308` sound readiness, and spawned `D + 0x230` actor `(*(unit + 0x16f0))->vtable[0x168]() != 0`. Once satisfied, it transitions `*(D + 0x24) = 0`, `*(D + 0x28) = 1`; as soon as `*(int *)(world + 0x28) == 0`, `FUN_1405cc090` (`0x1405cc848`) clears `*(D + 0x28) = 0` and calls `FUN_1405cca00(D)`.

### 2. Timeline Activation (`FUN_1405cca00`)

`FUN_1405cca00(D)` (`0x1405cca00..0x1405ccb15`) starts timeline playback (high confidence):

1. **Cancels pre-start fade-out timer and fades screen back in:** Cancels timer `D + 0x1e0` (`FUN_14036e820`) and calls `FUN_14053b9c0(<screen_fade_mgr>, *(int *)(D + 0x38))` (`0x1405cca0a..0x1405cca1e`), fading out any screen cover established by [0x0222](0x0222-CinematicMessage0222.md) over `D + 0x38` ms (`0x0222`'s 4th `u16` field, `fade_in_ms`).
2. **Anchors timeline clock and dispatches `offset == 0` commands:** Sets `*(uint32_t *)(D + 0x18) = DAT_140c636a8` (`now_ms`, non-zero anchor marking the timeline started) and calls `FUN_1405cd070(D)` (`0x1405cca30`), which pops and executes all priority-queue commands (`D + 0x240`) whose `timeline_offset_ms <= now_ms - *(D + 0x18)` via `FUN_1405cd200` and arms the next command wakeup timer at `D + 0xc0` (`callback = FUN_1405cd130`).
3. **Marks post-hold actor unhide:** Sets `*(uint32_t *)(D + 0x7c) = 1` (`0x1405cca35`), causing the next `FUN_1405cc090` tick to decrement `unit + 0x1338` hold-hide refcounts applied during pre-start hold.
4. **Activates prepared models:** Iterates `D + 0x268` (`count = *(D + 0x270)`) and calls `(*model + 0x128)(model, 1)`.
5. **Arms overall cinematic duration timer (`D + 0x108`):** Reads `duration_ms = *(int *)(D + 0x10)` (from [0x0232](0x0232-CinematicNotify.md)) and, unless it is 0 (then the cinematic lasts until it is ended), arms timer **`D + 0x108`** (`0x1405cca9f`, `callback = FUN_1405cd150`), which calls `FUN_1405ce500(D, 1)` when the cinematic's total duration elapses.
6. **Refreshes world units and spell visuals:** Iterates active units in `world + 0x6f30` calling `(*(unit + 0x18b0))->vtable[0x3a8]()` where non-null, and calls `FUN_1406016c0(*(world + 0x6c50), 0)`.

## Second-reading verification

- **Confirmed:** S2C-only registration; 0-bit empty reader `FUN_14007d8e0`; world dispatch at `0x1403ee816`; immediate call to `FUN_1405cca00` vs deferred flag `D + 0x24 = 1`; timeline start clock `D + 0x18 = DAT_140c636a8`, `FUN_1405cd070` queue drain, and `D + 0x10` overall expiry timer (`0x0210` setup-complete barrier).
- **Corrected / completed:**
  1. Verified `FUN_1405ccee0(D)` (`0x1405ccee0..0x1405ccf1e`) checks the prepared sound list at `D + 0x308` (`(*sound + 0x20)() == 0`), completing the fourth immediate-start gate alongside `+0x1c`, `+0x260`, and `+0x28`.
  2. Traced the two-stage deferred readiness path in `FUN_1405cc090` (`D + 0x24 -> D + 0x28 -> world + 0x28 == 0 -> FUN_1405cca00`).
  3. Identified in `FUN_1405cca00` (`0x1405cca0a..0x1405cca1e`, `0x1405cca9f`) that `D + 0x38` (set by `0x0222`) is passed to `FUN_14053b9c0` as the pre-start screen cover `fade_in_ms`, and distinguished the overall duration timer `D + 0x108` (`FUN_1405cd150`) from the per-command queue timer `D + 0xc0` (`FUN_1405cd130`).

## Confidence and open questions

- **High confidence (derived directly from `WildStar64.exe`):** Empty 0-bit wire payload, S2C-only registration, all four immediate-start guards in `0x1403ee816`, two-stage deferred wakeup in `FUN_1405cc090`, and every side effect of `FUN_1405cca00`.
- **Unproven from client binary alone:**
  1. Exact server ordering conventions when no `0x0222` pre-start hold is used (**PROVISIONAL**, no capture in this repo: taxi rides are believed to send `0x0232`, timeline commands `0x0218`/`0x0215`/`0x0216`, and end the setup batch with `0x0210`; live capture verification for non-taxi cutscenes remains pending).

## Evidence

- Registry entry: opcode 528 (`0x0210`, `0x14006e53c..0x14006e568`).
- Decoded live and carried out in the window client (2026-12-25), from what the test server sends as a new character first enters the world. Not compared with the running client. What each start sends is in [cinematics.md](../rules/cinematics.md) §9.
