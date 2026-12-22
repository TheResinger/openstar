# Server bug: other players' movement uses two different clocks

**Symptom.** A player seen by another client moves in jerks and snaps from point to point instead of walking
smoothly. The real WildStar client should be affected the same way, since the client logic described below is
the shipped client's (`WildStar64.exe` build 16042). This is not yet checked in the real client; see
[Checking a fix](#checking-a-fix).

**Cause, in one line.** For a player unit, 0x0262 RegisterWorldUnit carries a spawn time on the server's clock,
but every 0x0638 UnitCommands for that unit carries the moving player's own client clock, relayed unchanged.
The observing client fits one clock to both, and the fit never recovers.

## What the client expects

Each unit the client draws has a clock estimator (unit `+0xd5c`, `FUN_14079ab90`). It turns the server times in
0x0638 into the observer's own clock, so that each movement key lands at the right moment and the unit glides
between keys.

1. **Seed at spawn.** `FUN_1404586e0`, called from the 0x0262 handler, adds one pair to the estimator:
   `(spawn_server_time_ms, observer clock now)`. `spawn_server_time_ms` is 0x0262 field `unknown_90`, packet
   `+0x90`. It then applies the spawn commands (`entries_98`). **Only if `unit_flags_80 & 0x02` is set** does it
   then empty the estimator (`*(u32 *)(unit + 0xd5c) = 0`), throwing the seed away. See
   `spec/protocol/0x0262-RegisterWorldUnit.md`, fields 8 and 32.
2. **A pair per 0x0638.** The 0x0638 handler (`FUN_14057a830`) offers `(packet time, observer clock now)` to the
   estimator. A pair is taken only when its server time is at least `DAT_140c3a004 / 2` (62 ms) **after** the
   newest pair. The comparison is signed, so a time before the newest pair is ignored. Up to 16 pairs are kept,
   and the mapping is a least-squares line through them.
3. **Command times.** In 0x0638, each `SetTime` (`EntityCommand` type 0) gives the time of the commands after it.
   `FUN_1405b4ab0` maps it through the estimator onto the observer's clock. The `SetPosition` keys
   (`blend = 1`) are then interpolated between those times, and the state, move and rotation take effect at them.

So the client requires that **0x0262 `spawn_server_time_ms`, 0x0638 `time` and every `SetTime` value in 0x0638
are on one clock**. The spec states this for 0x0262 field 32: "Must match the server's `SetTime` / `0x0638.server_tick` clock domain".
The only exception is when `unit_flags_80 & 0x02` is set, which discards the spawn pair.

## What the test server sends

Captured by Openstar on 2026-12-18, with logging in `crates/client/src/entities.rs` (log target
`entities::commands`). The observer was Openstar, logged in as `Aurin Female`. The moving player was a real
WildStar client.

Registration of the moving player (unit `536870931`):

```
unit 536870931 registered: flags 0x0, spawn time 47560252, now 2690
```

The 0x0638s that followed for the same unit (`t` is the packet `time`; `time N` are its `SetTime`s):

```
unit 536870931 t 3458223 now 11343 reset 0: time 3458360, pos (409.76,-854.84,-6283.13) b1, SetVelocity, move (0.0,0.0), SetRotation, state 0x101, time 3458370, move (3.4,-4.9), ...
unit 536870931 t 3459821 now 12985 reset 0: time 3459937, pos (412.79,-854.83,-6287.46) b1, time 3460061, SetVelocity
```

- `spawn_server_time_ms` = **47,560,252**: the server's clock (about 13 h of server uptime).
- 0x0638 `time` and `SetTime` ≈ **3,458,223**: about 58 min, the uptime of the moving player's client. It is
  that client's own millisecond clock: what it put in its 0x0637 ClientUnitCommands. Its `time` is
  `DAT_140c636a8` at send and each `SetTime` is that clock plus `2 * DAT_140c3a004`; see
  `spec/protocol/0x0637-ClientUnitCommands.md`.
- `unit_flags_80` = **0x0**, so the client keeps the spawn pair.
- `reset_commands` = 0 on every 0x0638.

It looks like the server forwards a player's 0x0637 to observers as 0x0638 with `time` and the `SetTime`s
untouched, while it fills in 0x0262's spawn time from its own clock.

## What goes wrong in the client

1. The spawn seeds the estimator with server time 47,560,252.
2. Every 0x0638 time (~3.4M) is before that pair, so the signed check in step 2 rejects all of them. The
   estimator keeps the single spawn pair forever.
3. Each `SetTime` therefore maps to `observer_now + (3.4M − 47.5M)` ≈ **44,110,000 ms in the past**. Openstar
   logged this as `Some(-44110441) ms from now` on every packet.
4. All keys are already in the past when they arrive, so there is nothing to interpolate. The unit is set to the
   newest key on each packet (about every 130 ms), and the client's easing (`FUN_140783690`) turns each jump
   into a short lurch. State, move and rotation changes all apply on arrival instead of at their times, so the
   run and stand animations flicker.

The same thing happens in the other direction. Openstar's own 0x0637 times count from its start. A real client
watching an Openstar player receives them under a spawn time on the server's clock, and stays stuck the same way.

A second, related problem: a client's clock restarts when the client restarts. If a player relogs or reconnects
while an observer keeps the unit, the relayed times jump backwards and get stuck the same way, unless the server
sends `reset_commands = 1`.

## Is it the client's own smoothing?

Read again in the binary on 2026-12-22, to tell a client quirk from a server fault:

- The client does compensate for lag, and this estimator is how. The moving client stamps its keys
  `2 * DAT_140c3a004` = 250 ms ahead of its clock (`DAT_140c3a004` is 125), and the observer maps those times onto
  its own clock and plays them back between keys. That buffer is what makes other units glide. It only works when
  the times it is given share one clock.
- `FUN_14079ab90` has no way back from a bad seed. A pair is taken only when
  `(int)(time - newest_time - 62) >= 0`; there is no test for a time far from the fit and no timeout. The estimator
  is emptied in two places only: `reset_commands` in 0x0638 (`FUN_14057a830`) and `unit_flags_80 & 0x02` in 0x0262
  (`FUN_1404586e0`).
- The mapping at the end of `FUN_1405b4ab0` takes `time - oldest_time` as an unsigned number and turns it into a
  float. A `SetTime` 44 million ms before the seed becomes about 4.25 billion, where a float steps by 256 ms,
  so besides lying in the past the mapped times are also rounded to those steps.

So with times from two clocks the client's estimator stays stuck, and nothing on the client's side can be
configured to avoid that.

Measured again on 2026-12-22 with Openstar watching a real client's character walk: the server still sends both
clocks (0x0262 spawn time 35,267,969 with `unit_flags_80` 0; the 0x0638s that followed had `time` 433,137 and up,
`reset_commands` 0).

**Confirmed in the running client** (2026-12-22, Frida on `FUN_14079ab90` and the `SetTime` case of
`FUN_1405b4ab0`): for another player, every one of 167 `SetTime` values mapped to about 35,800,000 ms before the
client's own clock, so each key is long past when it arrives. The same client's fits for creatures, whose times
are all on the server's clock, were healthy (slope 1.0000 to 1.0003, 16 pairs).

What it looks like is less than this report first assumed. A key in the past puts the unit at its newest key on
each packet, about every 125 ms, and `FUN_140783690` eases the shown position toward it, so a player walking in a
line still looks smooth: it was reported on 2026-12-22 that other players do not visibly snap in the real client.
The snapping seen in Openstar when creatures chase a player was Openstar's own: it did not apply
`SetPositionPath`, which the server moves creatures with.

## Fix options for the server

Pick one. Option 1 matches what the client expects most closely.

1. **Put relayed times on the server's clock (recommended).** When a player's 0x0637 arrives, convert its times
   before relaying them as 0x0638:
   - Keep a per-connection offset, `server_now − client_time`, measured as each 0x0637 arrives. Smooth it (a
     running minimum or average) so network jitter does not wobble it.
   - In the relayed 0x0638, set `time` to the server clock, and add the same offset to every `SetTime` value.
   - Keep using the server's clock for 0x0262 `spawn_server_time_ms`, as now.

   Then all three values share one domain, and each observer's estimator fits a single clean line.
2. **Discard the spawn seed for player units.** Set `unit_flags_80 |= 0x02` in 0x0262 for units whose movement
   is relayed from a client. The client then drops the spawn pair, and its fit runs on the relayed clock alone.
   This works because the moving client keeps `time` and `SetTime` on one clock, but it still breaks if that
   client restarts (see below).
3. **Either way, send `reset_commands = 1`** on the first 0x0638 after the moving player's client clock may have
   restarted (relog, reconnect, controlled-unit change). The client then restarts the estimator
   (`FUN_14057a830` → `FUN_1405b3cf0`).

Option 1 also covers clock restarts on its own: the offset is measured again for the new connection, so observers
never see the jump.

## Related: 0x0638 sent one byte too long

Some 0x0638s for the same moving player arrive with one whole zero byte after their last command. These were
mostly the ones sent while it was in the air. Captured on 2026-12-18 (logged by `crates/net/src/lib.rs` for
messages that do not decode):

```
<- 0x0638 (34 bytes, not decoded: 8 bits left after the message): 13000020d7303a000c701ca30320c8ac9e874888a988331a898ba301ca4662568d00
```

Decoded field by field: unit `0x20000013`, time `3813591`, reset 0, server-controlled 0, 3 commands. They are
`SetTime(3813831)`, `SetPosition(414.67, -851.06, -6289.64, blend 1)` and `SetVelocity` (halves `0x9403 0xc48d
0x1aac`, blend 1). That is 264 bits, exactly 33 bytes, but the frame holds 34. Every such message in a 150 s
session had exactly 8 bits left over, all zero. A message decoder that requires the payload to end with the
message drops these. Openstar did, so the player froze mid-jump until the next update, and any state change in
the dropped packet was lost.

Openstar now accepts whole zero bytes after a message that otherwise decodes (`zero_padded` in
`crates/net/src/conn.rs`). The server should size the payload to the bits it writes, rounded up to the next byte.

## Openstar's side

Openstar now follows the client, including the `unit_flags_80 & 0x02` reset. On top of that it has one guard of
its own that the client lacks (`CLOCK_RESYNC_MS`, `crates/client/src/unit_track.rs`): when a 0x0638 time lands
more than 10 s from where the fit puts it, the estimator starts again. With a server that keeps one clock, this
guard never fires. On this server it turns the stuck fit into a working one after the first packet. It does not
help the real client, so the server fix is still needed.

## Checking a fix

- Watch a moving player from Openstar with
  `RUST_LOG=info,entities::commands=debug,entities::shown=debug`. Each 0x0638's `SetTime`s should map to
  roughly 0–300 ms **ahead** of now (`(Some(120) ms from now)` and the like), and the `clock: ... starting
  afresh` line should not appear.
- Watch the same player from a real client: it should glide and play its walk, run and strafe animations,
  rather than lurching every ~130 ms.
