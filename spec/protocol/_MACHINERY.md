# The client's message machinery (WildStar64.exe, final build 0x3EAA = 16042)

Derived 2026-11-13 from the client binary alone (Ghidra project `WildStarFinal`, program
`WildStar64.exe`, read-only). All addresses are image addresses (base 0x140000000).
The extraction scripts and raw decompiles are not kept in this repository.

## 1. Where the client knows its messages: the registry

The client has one **message registry** object (global `DAT_140c65808`, 0x108 bytes, constructed by
`FUN_1403300b0`, vtable `0x140b647b0`, created in `FUN_140333960`, destroyed in `FUN_140333a50`).
Every message type is registered at startup with one call of **vtable slot 0 = `FUN_1403309a0` Register**:

```
Register(registry, id, byteSize, sizeFn, writeFn, readFn, flags)
```

- `id`: the message id (what we call the opcode). 16 bits on the wire.
- `byteSize`: size of the in-memory message struct (not the wire size).
- `sizeFn(msg, &bits, &bytes)`: adds the message's wire size in bits (used for the frame header and a size check).
- `writeFn(stream, msg)`: serializer (bit writer). Null for messages the client never sends (S2C only).
- `readFn(stream, arena, msg)`: deserializer. Null for messages the client never receives (C2S only).
- `flags`: 0 for all game messages; 1 or 3 only for ids with a non-zero high word (0x1xxxx, 0x3xxxx), which
  the frame writer treats as "foreign" (different header rules, see 3).

The registrations live in two functions, both straight-line lists of Register calls:

| function | size | registrations | note |
|---|---|---|---|
| `FUN_1400a8190` | 1.5 KB | 29 | sets `DAT_140c65828 = &DAT_140c1f210` (the name table, see below) and `DAT_140c1e564 = 0xD2F` |
| `FUN_14006c290` | 56 KB | 1103 | the main list |

**1132 message types** are registered in total, ids 3 .. 0x972 plus the foreign ids; no duplicates (Register
logs "Duplicate message registration id: %s" otherwise). Parsing the calls gives, per id:
size, sizeFn, writeFn, readFn, flags (the `struct_size`, `size_fn`, `write_fn` and `read_fn` columns of
[`../INDEX-opcodes.tsv`](../INDEX-opcodes.tsv)).

Direction follows from which functions are registered: **731 ids have a reader only (S2C), 366 a writer only
(C2S), 35 both** (messages the client both reads and writes, e.g. realm list 0x761, 0x862). Ids 0x03B6, 0x08D8,
0x08D9, 0x08DA and 0x0957 are **not registered by this client**: this client build cannot parse them.

### The name table is empty in retail
`FUN_140335f10(buf, id)` formats a message name from a table of 16-byte entries (`u32 maxSize`, `char* name`)
at `DAT_140c65828 + (id-3)*16`; ids below 3 are "Base Message Id #%d", unknown ones "Invalid or foreign
Message Id #%d". The table `DAT_140c1f210` is all zeros in the image and nothing writes names into it, so the
retail client has no message names. Names in this repo are ours.

### Other registry slots used by the game code
| slot | function | what it does |
|---|---|---|
| +0x00 | `FUN_1403309a0` | Register (above) |
| +0x30 | | look up the registration entry for a connection/message (used by the receive path `FUN_140014f10`) |
| +0x58 | | create an output buffer object (used by CreateCharacter before serializing) |
| +0xF0 | `FUN_140332580` | **Send(registry, connectionId, id, msg)**: looks the entry up (slot +0x130), finds the connection in the registry's connection array (`registry[0x15]`, count `[0x16]`), and writes the frame through `FUN_140333fc0` → `FUN_1403355e0`. Profiler label `"H Network_SendMessageById"`. |
| +0x100 | `FUN_140331620` | deserialize a received frame into a message struct (receive path) |
| +0x108 | `FUN_140332920` | **Serialize(registry, &buffer, id, msg)**: frames the message into a standalone buffer (same `FUN_1403355e0`); used to build the payload of an envelope message |
| +0x130 | | entry lookup by id |

## 2. Bit stream

All payloads are one **continuous little-endian bit stream, LSB first**. A value of n bits is placed at the
current bit position: `*(u64*)p = (*(u64*)p & ((1<<pos)-1)) | (value << pos)`, then `p += (pos+n)>>3`,
`pos = (pos+n)&7` (`FUN_14007d010` fast path; generic `FUN_140336470` WriteBits(stream, value, nbits)).
There is no padding between fields and no alignment inside a message.

Writer primitives (stream object: +8 buffer, buffer+0x18 end, buffer+0x20 write pointer, stream+0x10 bit pos):

| function | writes |
|---|---|
| `FUN_140336470(s, v, n)` / `FUN_1400a7110(s, v, n)` | n bits |
| `FUN_1400a7300(s, v)` | 3 bits |
| `FUN_1400a7360(s, v)` | 16 bits |
| `FUN_14007d010(s, &u32)` | 32 bits |
| `FUN_1400a7160(s, v)` / `FUN_14007d840(s, &u64)` | 64 bits |
| `FUN_140336040(s, wstr)` | **wide string**: 1 bit `long` (length > 0x7F), then the length in 7 bits (long=0) or 15 bits (long=1), then length UTF-16LE code units, each 16 bits, unaligned (`FUN_1403360d0`). No terminator. |
| `FUN_1400c2f70(s, wstr, max)` | **fixed-capacity wide string**: 16 bits count (characters + 1, including the terminator), then count UTF-16 units. Used by the login request. |
| `FUN_1403360d0(s, begin, end)` | raw bytes, unaligned, packed 8/16/32/64 bits at a time |
| `FUN_1403365e0(s, begin, end)` | raw bytes, **byte-aligned**: if the bit position is not 0 it moves to the next byte first. Used only by the envelope messages. |

Reader primitives (stream: +0x10 buffer, +0x18 read pointer, +0x20 bit pos, +8 bytes consumed; `arena` is a
bump allocator `FUN_1403374e0(arena, bytes)` for strings and arrays):

| function | reads |
|---|---|
| `FUN_14006c090(s, &u32, n)` | n bits into a u32 |
| `FUN_14006be30(s, &u8, n)` | n bits into a u8 |
| `FUN_14006bf60(s, &u16, n)` | n bits into a u16 |
| `FUN_14006c1c0(s, &u32)` / `FUN_1400a80f0` | 32 bits (u32 or f32; the handler decides) |
| `FUN_14006c120(s, &u64)` | 64 bits |
| `FUN_140336a40(s, arena, &wchar*)` | wide string (same encoding as the writer; the reader allocates and NUL-terminates) |
| `FUN_140337160(s, dst, nbytes)` | raw bytes, unaligned |
| `FUN_140336c60(s, &v, n)` / `FUN_140336d60` | generic bit reads |

Every deserializer has the signature `readFn(stream, arena, msg)`; it returns 0x80004005 if `msg` is null and
a negative HRESULT on a short read. Every field read is a call to one of the primitives above with the
destination `msg + offset`, so **a message's wire layout is the ordered list of primitive calls in its readFn
(or writeFn)**. The decompiler drops the bit-width and destination arguments of nested calls, so read the
disassembly too; widths come from `MOV R8D, n` before each `CALL`.

## 3. Framing

`FUN_1403355e0(stream, entry, msg, &outBytes, allocHint)` writes one frame:

```
u32  size      total frame length in bytes, header included        (flags 0 only)
u16  id        message id                                           (flags 0 and 1)
bits payload   writeFn(stream, msg), then the stream is flushed to the next byte
```

Checks before writing: `sizeFn` computes the payload bits (starting from 16 for the id, +32 for the size
field when flags is 0); if the result exceeds the registered max (default 0x1FFFE bytes) the send is refused
("Message Id #%d" log, return 1). Flags 3 writes the payload with no header; flags 1 writes the header but
the size does not include the 4 size bytes (used only for the foreign 0x1xxxx/0x3xxxx ids).

The client serializes the inner frame, encrypts it from byte 4 when the connection has a cipher, and sends it inside a clear `0x0244`. Character creation encrypts the `0x025C` frame once, including its embedded `0x025B`. World sends encrypt the `0x038C` frame once, including its embedded application frame. See [connection cipher and frame boundaries](_CIPHER.md).

The S2C envelopes [`0x0076`](0x0076-InboundPregameEnvelope.md) and [`0x03DC`](0x03DC-InboundWorldEnvelope.md) share a reader and unwrap path. The client also handles bare frames. A decoded `0x0763` updates client string state after decoding.

## 4. Dispatch: four handler objects, one per connection phase

Received frames reach `FUN_140014f10(net, ?, connectionId, id, msg)`, which deserializes through the registry
and calls the current **handler object**'s vtable slot +0x58 `Handle(handler, connectionId, id, msg)`.
Each handler checks the connection id against the connection it owns (`connection+0x98`) and switches on
the message id. Handlers are swapped with `FUN_14003e380` as the client moves through the phases:

| phase | handler `Handle` | ids it handles | sends |
|---|---|---|---|
| login server | `FUN_1400370d0` | 3 (hello → `FUN_140037b70`), 0x3DB, 0x3EF (ignored), 0x591, 0x63D | 0x592 in 0x244 |
| realm server, first contact | `FUN_1400370d0` (second connection) / `FUN_140045a70` (from realm select) | 3 (hello → `FUN_140038120` / `FUN_140046340`) | 0x58F in 0x244 |
| realm list | `FUN_140045a70` | 0x36A, 0x3E1, 0x594, 0x715, 0x717, 0x761, 0x7A1, (0xE7) | 0x7DF in 0x244 (`FUN_140045b70`) |
| character screen | `FUN_140020ea0` | 0x36, 0xAD, 0xDC, 0xE6, 0xE7, 0x116, 0x117, 0x14B, 0x162, 0x33D, 0x36A, 0x3E1, 0x594, 0x6EA, 0x715, 0x717, 0x761, 0x765, 0x862 | 0x25B/0x25C, 0x142, 0x352, 0x6E7, 0x786, 0x7DD in 0x244 |
| world | `FUN_1403ec6a0` | 0x61 .. 0x972 through a jump table at `0x1403f1344` (0x912 entries, 635 distinct case blocks, the rest fall to the "Message Id #%d" default at `0x1403f12d2`) | anything, through `FUN_1403f4740` in 0x244{0x38C} |

Parsing the world jump table gives, per opcode, the case block and the functions the
case calls (the `world_handlers` column of [`../INDEX-opcodes.tsv`](../INDEX-opcodes.tsv)); it is the starting point for every world-message spec: the case's callee is the handler, the
registry gives the readFn.

The Lua side: the pregame addons (`UI/PreGame/Login`, `RealmSelect`, `CharacterSelection`, `Character`)
never see messages. They call C functions registered in luaL_Reg tables (`CharacterScreenLib` at
`0x140c56330`: `SelectCharacter → FUN_140024d60`, `CreateCharacter → FUN_140023e90`, `DeleteCharacter →
FUN_140024c10`, `RenameCharacter → FUN_140024dd0`, `RealmTransfer → FUN_140027d80`, `InitiatePTRCharacterCopy →
FUN_140022270`; `PreGameLib` at `0x140c566b0`: `SelectRealm → FUN_140047680 → FUN_140045b70`,
`GetRealmList → FUN_140046790`) and receive Apollo events fired by the handlers (`CharacterList`,
`CharacterSelectFail`, `CharacterCreateFailed`, `CharacterDelete`, `CharacterRename`, `CharacterDisabled`,
`QueueStatus`, `QueueFinished`, `RealmBroadcast`, `RealmListChanged`, `RealmTransferResult`, `LoginError`,
`SubscriptionExpired`, `GameTimeHoursRemaining`, `RealmTransferFlags`, `MaxCharacterLevelAchieved`,
`PTRCharacterCopyQueued`). Our field names come from those events and from the Lua table keys the handlers
build (`nRealmId`, `nPopulation`, `nRealmStatus`, `nCount`, `nRealmPVPType`, `strName`, `bIsFree`, ...).

## 5. The login-to-world flow as the client runs it

```
login server                     client                                   realm server / world server
 3 ServerHello  ───────────────► check build 0x3EAA and table hash 0x97998A0 (FUN_140037b70)
                ◄─────────────── 0x244{0x592 LoginRequest}
 0x63D LoginFailure ──────────► LoginError event (0x15 = too many attempts, retry seconds)
 0x591 LoginFlag ─────────────► stores bit 0
 0x3DB RealmRedirect ─────────► connect to ip:port; keep 16-byte session key; cipher = f(key) (FUN_140037f30)
                                                                           3 ServerHello ◄─────── realm
                                                 0x244{0x58F SessionAuth} ──────────────────────► realm
                                                 install character-screen handler (state 3)
                                                 0x761 RealmList / 0x3E1 RealmBroadcast / 0x717 QueueStatus ◄─
                                                 0x244{0x7DF SelectRealm} ──────────────────────►
                                                 0x7A1 RealmJoinRedirect ◄── (other realm: reconnect, 3, 0x58F)
                                                 0x117 CharacterList, 0x36, 0x33D, 0x116, 0xE7 ◄─
                                                 0x244{0x7DD CharacterSelect} ──────────────────►
                                                 0xAD WorldEntryPrepare ◄── (state 4 → 5)
                                                 client starts world load on the existing realm connection
```

On successful character selection, `FUN_140022480` passes the existing connection from the character screen at `+0xb8` into `FUN_140034330`. That function forwards it into `FUN_1403e7ea0`, which retains it at `+0x7928` and begins the world load via `FUN_1403e70d0`. The world dispatcher matches incoming connection IDs against that retained object. This path has no second connection setup or hello exchange in the functions traced here. The `0x36A` branch instead displays a localized reason. See [0x036A](0x036A-EnterWorldHandoff.md).

The initial world and in-world change paths both call `FUN_1403e70d0` with the world key and three coordinates. [0x025E](0x025E-CharacterInitialize.md) initializes character state and emits `CharacterCreated` after [0x019B](0x019B-AssignLocalPlayer.md) assigns the local-player unit. The unit must already be in the world index when 0x019B arrives. [0x0262](0x0262-RegisterWorldUnit.md) registers the unit. Its nested wire layout is still partial.

## 6. World phase: senders, selectors, base messages (added 2026-11-13)

- **Every world C2S message leaves through two helpers.** `FUN_1403f4900` (343 call sites) writes `0x038C` selector 3 and
  `FUN_1403f4740` (136 call sites) selector 11. Selector 3 carries the gameplay messages (movement, casts, target, quests, vendors,
  housing edits, ...); selector 11 carries chat channels, friends, guild / group / housing-neighbour and similar social messages.
  Two more helpers on the game-client object (not the world object) write selector 11 (`FUN_140016010`) and selector 19
  (`FUN_1400161d0`, friends / account-level calls). So the 5-bit field names the server-side service the frame is for; the client
  never sends any other value. The two world helpers have 479 call sites; the opcode at each site and the Lua functions bound
  to the sender are the `world_senders` and `lua_bindings` columns of [`../INDEX-opcodes.tsv`](../INDEX-opcodes.tsv).
- **Base messages 0, 1, 2** (ping, pong, no-op) are registered by the registry constructor and handled in the transport receive
  function before any handler: [_TRANSPORT-PING.md](_TRANSPORT-PING.md).
- **World entry order and the load flags** the client waits on: [_WORLD-ENTRY.md](_WORLD-ENTRY.md).
- **Movement** is a list of typed commands (`EntityCommand`, 30 types, per-type codec tables at 0x140c1ee90 / 0x140c1ef80 /
  0x140c1f070) carried by 0x0637 (C2S), 0x0638 (S2C) and 0x0262; see `_STRUCTS.md`. 16-bit values in those commands are IEEE
  half floats.
- Walking a codec's ordered primitive calls with widths and destination offsets (following nested codecs) is enough for flat
  messages; inlined fast paths hide some writes, so read the disassembly for writers.

## 7. Finding handlers by what the UI shows (added 2026-11-13)

- The world dispatcher's own calls carry no references in the Ghidra project, so "which opcode fires this Apollo event" is answered
  by walking the callers of the event-name string upward until reaching a function a dispatcher case calls. The forward direction
  lists every string a dispatcher case reaches within n call levels.
- The client has 3492 luaL_Reg entries (table address, Lua name, native function); `docs/lua_api_catalogue.md` lists them.
  Consecutive entries are one library, so a getter such as `GetHealth` or `GetBuffs` leads straight to the unit field a
  message must fill. Most unit state reaches the UI through these getters, not through events.
- The messages of a fight and their order: [_COMBAT.md](_COMBAT.md).
