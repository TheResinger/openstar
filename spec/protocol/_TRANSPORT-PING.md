# Transport-level base messages: ping, pong, no-op (ids 0, 1, 2)

Derived 2026-11-13 from the client binary alone.

The three message ids below 3 ("Base Message Id #%d" in the client's name formatter) are not in `registry.tsv`: the registry
constructor `FUN_1403300b0` registers them itself through `FUN_140333850`, before the game's lists run. They are handled inside
the transport's receive function `FUN_140331990`, before a frame reaches any handler object, so they are valid **in every
connection state** and never reach the world dispatcher.

They use the ordinary frame (`u32 size, u16 id, payload`, registration flags 0). The client sends them with the registry's Send
(vtable +0xF0) directly: **bare, not inside 0x0244, and not passed through the connection cipher** (the cipher is applied by the
callers that build a 0x0244, see `_CIPHER.md`; this path has no such step). Whether the client's bare receive path decrypts is the
open question already listed in `QUESTIONS-from-proto.md`; a server should send these clear until a capture says otherwise.

## 0x0000 Ping (both directions)

`read LAB_14007b1d0 / write FUN_140330000 / size LAB_140088110`, in-memory size 1.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `index` | sender's sample slot, 0..19 from the client. The receiver echoes it |

## 0x0001 Pong (both directions)

`read LAB_14007b1d0 / write FUN_140330000 / size LAB_140088110`, in-memory size 1.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 8 | u8 | `index` | the `index` of the Ping being answered. The client ignores values >= 20 |

## 0x0002 NoOp (S2C seen; C2S sender not found)

`read LAB_14007d8e0 / write FUN_140001ba0 / size FUN_140001b70`, in-memory size 1.

| # | bits | type | name | meaning |
|---|---|---|---|---|
| - | 0 | - | (empty) | no payload. The receive path drops it without calling a handler |

## Behaviour

- **Client pings.** `FUN_140332dd0` runs from the network tick (`FUN_140333430`, when its flag bit 2 is set) at most once every 500 ms
  of the client clock. For every connection that is connected (`socket+0x118 == 3`), not closing (`conn+0x20 == 0`) and **whose
  previous ping was answered** (`(last_answered + 1) % 20 == next_index`), it stores the send time in `conn+0xA8[next_index]`, sends
  `Ping{next_index}` and advances `next_index` modulo 20.
- **Server must answer** each Ping with `Pong{same index}`. `FUN_140333790` then takes the round trip
  (QueryPerformanceCounter delta in ms), replaces that slot's sample, and stores the mean of the 20 slots at `conn+0x2F8` and the last
  sample at `conn+0x2FC`. `GameLib.GetLatency()` returns `conn+0x2F8` of the world connection (registry vtable +0x60).
  If the server never answers, the client sends exactly one Ping and then stays silent: latency reads 0. Nothing in the functions read
  disconnects for a missing Pong.
- **Server pings.** When the client receives `Ping{index}` it immediately sends `Pong{index}` (`FUN_140331990`: id 0 ->
  `Send(conn, 1, &byte)`). A server can use this as its own latency probe and liveness check.
- `NoOp` is accepted and ignored.
- `FUN_140332f60` (same tick) closes a connection when `conn+0x31C > 0` and the value returned by registry vtable +0xB0 for that
  connection exceeds it. What sets `conn+0x31C` (a timeout) and what +0xB0 measures were not read: **open**.

## No game-level time sync was found

- The client's game clock `DAT_140c636a8` (milliseconds, the `time` of 0x0637 and the base of `GameLib.GetGameTime()`) has one writer,
  the local tick `FUN_14018cd50`. No message sets it.
- Server time reaches the client per unit: the `time` of 0x0638 feeds that unit's clock estimator (`FUN_14079ab90` at unit+0xD5C),
  which converts the `SetTime` values of the batch to client time. There is no separate request/reply.
- `GameLib.GetServerTime()` is the local system time plus `DAT_140c658b8`, written by the 0x0117 CharacterList handler
  (`FUN_140021540` at 0x1400215a3), i.e. before world entry.
- `GameLib.GetPingTime()` returns world+0x6C (at least 1); its writer was not found among the handlers read.

## Evidence

- `FUN_140333850`: `Register(0, 1, LAB_140088110, FUN_140330000, LAB_14007b1d0, 0)`, the same for id 1, and
  `Register(2, 1, FUN_140001b70, FUN_140001ba0, LAB_14007d8e0, 0)`.
- `FUN_140330000` writes `*msg` in 8 bits; `LAB_14007b1d0` is `FUN_14006be30(s, msg, 8)`; `LAB_140088110` adds 8 to the bit count.
- `FUN_140331990` tail: `if (id == 0) { b = *msg; (*registry->vtbl[+0xF0])(registry, conn_id, 1, &b); } else if (id == 1) FUN_140333790(registry, conn_id, msg); else if (id != 2) handler->Handle(...)`.
- `FUN_140332dd0` and `FUN_140333790` as described above; the latency field's only writers are `FUN_1403303e0` (constructor) and `FUN_140333790` (InsGrep `+ 0x2f8],`).
