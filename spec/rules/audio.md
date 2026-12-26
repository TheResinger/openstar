---
title: Audio (sound banks, media, events, mixing, positions, volumes, the zones' music and ambience, and the units' sounds)
status: verified
date: 2026-12-25
client_functions:
  - FUN_14034b030
  - FUN_14083f1f0
  - FUN_1408413c0
  - FUN_140841040
  - FUN_14083fd40
  - FUN_1408546e0
  - FUN_1408500f0
  - FUN_1408503a0
  - FUN_1408502f0
  - FUN_140850240
  - FUN_140850410
  - FUN_140850010
  - FUN_14084f950
  - FUN_140853c70
  - FUN_140854560
  - FUN_140869cc0
  - FUN_14084bba0
  - FUN_1408557d0
  - FUN_140855e70
  - FUN_14086dcf0
  - FUN_14086b660
  - FUN_14086eb20
  - FUN_140865960
  - FUN_140869d80
  - FUN_14085c240
  - FUN_1408688f0
  - FUN_140891280
  - FUN_140896160
  - FUN_140892390
  - FUN_1408947c0
  - FUN_140893020
  - FUN_140892a90
  - FUN_1408939d0
  - FUN_140879c30
  - FUN_140881150
  - FUN_1408edcc0
  - FUN_1408f01b0
  - FUN_1408edff0
  - FUN_1408ef290
  - FUN_1408ed5e0
  - FUN_1408ebb00
  - FUN_1408ebe00
  - FUN_140051000
  - FUN_1400516c0
  - FUN_1400518a0
  - FUN_1401218f0
  - FUN_1400338f0
  - FUN_1400344d0
  - FUN_1406139c0
  - FUN_1400bbe10
  - FUN_1400ba340
  - FUN_1400ba9f0
  - FUN_1400bb6b0
  - FUN_1400b9e10
  - FUN_1400b9fd0
  - FUN_1400b9de0
  - FUN_1400b9f30
  - FUN_1400bbca0
  - FUN_14083d630
  - FUN_140835ca0
  - FUN_140837010
  - FUN_140849810
  - FUN_140864810
  - FUN_140864130
  - FUN_140864a80
  - FUN_14087ab50
  - FUN_1408722d0
  - FUN_14087c7e0
  - FUN_140340210
  - FUN_140340550
  - FUN_140340640
  - FUN_140342db0
  - FUN_140343380
  - FUN_140456960
  - FUN_14045aec0
  - FUN_140472d80
  - FUN_140472e10
  - FUN_140472f70
  - FUN_140472590
  - FUN_140472700
  - FUN_140472cd0
  - FUN_140387270
  - FUN_1402fe940
  - FUN_1402d9040
  - FUN_14062f9d0
  - FUN_14062f300
  - FUN_14062f230
  - FUN_14062f570
  - FUN_140050d30
  - FUN_1400513c0
  - FUN_140543630
  - FUN_14054eb60
  - FUN_140579f60
  - FUN_140719510
  - FUN_140719ef0
  - FUN_14071a070
  - FUN_140719fc0
  - FUN_1407191f0
  - FUN_140719bb0
  - FUN_140719390
  - FUN_1407199a0
  - FUN_1403dc950
  - FUN_1403dc300
  - FUN_140827b80
  - FUN_1403451d0
  - FUN_1408776d0
  - FUN_140877de0
  - FUN_140878910
  - FUN_14084eef0
  - FUN_14085ac00
  - FUN_140843fb0
  - FUN_14084d690
  - FUN_14085c7e0
  - FUN_140867fd0
  - FUN_140864b80
  - FUN_14089f730
  - FUN_1408bf110
  - FUN_1408d1e50
  - FUN_1408d2380
  - FUN_1408d2bc0
  - FUN_140719090
  - FUN_1403469f0
tables:
  - SoundEvent.tbl
  - SoundContext.tbl
  - SoundUIContext.tbl
  - SoundParameter.tbl
  - SoundZoneKit.tbl
  - SoundMusicSet.tbl
  - SoundStates.tbl
  - WorldZone.tbl
  - SoundSwitch.tbl
  - SoundImpactEvents.tbl
  - ModelEventVisualJoin.tbl
  - VisualEffect.tbl
  - Spell4Visual.tbl
  - Creature2.tbl
  - UnitRace.tbl
  - Race.tbl
  - ItemDisplay.tbl
  - WorldLayer.tbl
---

# Audio

The client links Audiokinetic's Wwise 2013.2 (bank version 88). Game code never names a sound file: it posts an
*event* by a hash from `SoundEvent.tbl`, and the banks say what that event does. `openstar-audio` implements this
document.

How it was checked: every object of the client's 140 banks (164,070) is read to its last byte with the layouts of §3
and §4, and all 56,170 media files decode to exactly the length their header gives (§5), bar the 453 in banks that are
only the start of a streamed file. What is marked **PROVISIONAL** is our reading of behaviour that was not traced.

---

## 1. Files and IDs

| What | Where |
|---|---|
| Banks | `ClientData://Audio/<name>.bnk`, `ClientDataEN://Audio/English(US)/<name>.bnk` |
| Loose media | `<id>.wem` in the same folders |

Wwise asks for both by number (`"%u.bnk"`, `"%u.wem"`, `FUN_14034b030`) `[code]`. A name's number is the **32-bit FNV-1**
hash of its lowercase bytes:

```
hash = 2166136261
for each byte b: hash = (hash * 16777619) ^ b
```

`SoundEvent.hash` is its `name` hashed this way (`Stop_All_Delayed_Soft` = 569583137), and a bank's ID its file name's
(`Init` = 1355168291) `[table]`.

The objects are in a few banks: `Init` (buses, global settings), `Events` (all 43,659 events and 50,307 actions),
`Structure_SFX`, `Structure_Music` and `Structure_Voice` (the sounds and containers). The others hold media, and
`SoundEvent.soundBankId00..07` names the ones an event needs. A sound also names its own media's bank (§3.2).

## 2. Bank chunks (`FUN_14083f1f0`)

Each chunk is a 4-byte tag, a `u32` size and that many bytes. All numbers are little-endian.

| Tag | Content |
|---|---|
| `BKHD` | `u32` version (88), `u32` bank ID, ... |
| `DIDX` | media in the bank: `u32` ID, `u32` offset in `DATA`, `u32` size, each |
| `DATA` | the media files |
| `HIRC` | `u32` count, then each object: `u8` type, `u32` size, the body (its `u32` ID first) |
| `STMG` | only in `Init` (`FUN_140841040`): `f32` volume threshold, `u16` most voices; the state groups and the switch groups that follow a parameter (each: `u32` group, `u32` parameter, `u32` count, entries of `f32` from which value on, `u32` switch, `u32` curve, always 9, constant); then `u32` count of game parameters: `u32` ID, `f32` default |
| `STID`, `ENVS` | bank names, environments: not used |

## 3. Objects (`FUN_1408413c0`)

| Type | Object | Type | Object |
|---|---|---|---|
| 2 | sound | 9 | blend container |
| 3 | action | 10 | music segment |
| 4 | event | 11 | music track |
| 5 | random / sequence container | 12 | music switch container |
| 6 | switch container | 13 | music playlist |
| 7 | actor-mixer | 14 | attenuation |
| 8 | bus | 18, 19, 20 | effects, auxiliary bus |

"List" below means a `u32` count, then the entries.

### 3.1 The node every playable object has (`FUN_1408546e0`)

1. Effects (`FUN_1408500f0`): `u8` replace the parent's, `u8` count; with any, `u8` bypass bits, then each `u8` slot,
   `u32` effect object (type 18 or 19), `u8` shared, `u8` rendered (a rendered one is not run). A bus has no "replace"
   byte.
2. `u32` bus (0: the parent's), `u32` parent, 2 bytes of priority flags.
3. Properties (`FUN_1408502f0`): `u8` count, that many `u8` IDs, then that many 32-bit values. Then the same with
   **two** values each, the random range the property is offset by (`FUN_140850240`).
4. Positioning (`FUN_140850410`): `u8` own settings (else the parent's); if set `u8` 2D, `u8` 3D; with 2D one byte;
   with 3D `u32` kind (`kind & 3 == 1`: heard from where its game object is), `u32` attenuation (§3.4), `u8` from
   the object's direction (spatialised); then one byte when `kind & 3 == 1`, else 10 bytes, a list of 16-byte path points, and a
   list of paths (8 + 8 bytes).
5. Auxiliary sends (`FUN_140850010`): `u8` override the game's sends, `u8` use the game's sends, `u8` override the
   user sends, `u8` has user sends, then if set four `u32` auxiliary buses (`FUN_14084ff60`, 0 for none). Voice limits
   (`FUN_14084f950`), 13 bytes: `u8` how a silent voice comes back, `u8` drop the newest, `u8` keep the dropped one running
   unheard, `u16` the most at once (0: any number), `u8` counted over all game objects, `u8` what a voice below the
   threshold does, `u8` its own limit counts besides its parent's, `u8` what is below the threshold is its own setting, `u8` of
   the dynamic range, `u8` **own loudness setting**, `u8` **bring the media to one loudness** (§6.1), `u8` of the dynamic range.
6. States (`FUN_140853c70`): list of `u32` group, `u8`, `u16` count, 8 bytes each.
7. Parameter curves (`FUN_140854560`): `u16` count of: `u32` parameter, `u32` property, `u32` curve ID, `u8` scaling,
   `u16` points, each `f32` x, `f32` y, `u32` interpolation.

**Voice limits** `[code]`. Each *sound* that starts goes up its parents (`FUN_14084eef0`): the limit of the nearest object with
one of its own (the eighth byte), else of the topmost, is the one asked, on its game object or everywhere. Then up its buses
the same way (`FUN_14085ac00`), always everywhere. With the most reached, the voice of the lowest priority goes
(`FUN_140843fb0`; property 5, of the nearest object whose first priority byte is set, else of the topmost): the new one when its
priority is lower, or as low with "drop the newest"; else the old one. It ends, or runs on unheard. `[table]` The buses with a limit:
1276053785, of the units' and the communicator's voices, has **one, the newest dropped**; the top bus 100, the oldest dropped.
`[data]` The announcer's lines (`Play_GameEvent_Announcer_*`) are below 923815847: one everywhere, the newest dropped. The level-up
is cast twice, 2 s apart, and its line takes 2 to 4 s, so **it is spoken once**. Its music (`Play_Level_Up_Rock`) has no limit, but
its stop ends every one on the unit (§8.3). **PROVISIONAL**: of equals the oldest goes; one that fades out is not counted; the
distance is not taken off the priority (property 6, on 4,126 nodes); music counts for no limit, and what a voice below the
volume threshold does (`STMG`, -60.3 dB) is left out.

| Property | Meaning | Property | Meaning |
|---|---|---|---|
| 0 | volume, dB | 11, 12 | pan |
| 2 | pitch, cents | 14 | delay, ms (integer) |
| 3 | low-pass filter | 15 | fade time, ms (integer) |
| 4 | bus volume, dB | 5, 6 | priority and its distance offset |
| 7 | times to play (integer, 0 = for ever) | 24 to 27, 28 | an effect slot switched off (at 0.5 or more), all four |
| 25 | seconds before it starts, random range too (`0x14084ed4b`) | 33 | dB more (`0x14084d7b3`) |

The pan (11, 12) is -100 to 100, left to right and behind to in front. 26 to 32 are of a dynamic range no bus uses (all 44 have its
settings at their defaults and off). **PROVISIONAL**: that 33 is just added to the volume.

A curve with scaling 2 holds a **gain stored as the gain less one** (`FUN_1408688f0` adds it back) `[code]`; other
scalings are decibels. Between two points `t` runs from 0 to 1 and the value from the first to the second by the first
point's interpolation (`FUN_140835ca0`, `FUN_140837010`) `[code]`:

| Interpolation | Shape | Interpolation | Shape |
|---|---|---|---|
| 0 | `1 − (1 − t)³` | 5 | `½ − ½ cos(πt)` |
| 1 | `sin(tπ/2)` | 6 | `t(t + 1) / 2` |
| 2 | `(3 − t) t / 2` | 7 | `1 − cos(tπ/2)` |
| 3 | `½ sin(πt)` to the middle, then `1 − ½ sin(πt)` | 8 | `t³` |
| 4 | linear | 9 | holds the first value |

### 3.2 Sounds and containers

| Object | After its ID |
|---|---|
| Sound (`FUN_14083fd40`) | source, node |
| *source* | `u32` plug-in, `u32` streaming, `u32` media ID, `u32` file ID; 8 bytes unless `streaming == 1`; `u8`; with `plug-in & 15` 2 or 5, `u32` size and that many bytes |
| Event (`FUN_14084bba0`) | list of `u32` actions |
| Actor-mixer (`FUN_140869d80`) | node, list of children |
| Random / sequence (`FUN_14086dcf0`) | node; `u16` loops (0 = for ever), 4 bytes of its range; `f32` transition ms, two `f32` of its range; `u16` avoid repeats; `u8` transition mode, `u8` shuffle, `u8` sequence; 3 flags; `u8` continuous, `u8` global; list of children; `u16` count of `u32` child, `u32` weight |
| Switch (`FUN_14086b660`) | node; `u32` 1 for states, `u32` group, `u32` default; `u8`; list of children; list of `u32` value, list of children it plays; list of 18 bytes |
| Blend (`FUN_14086eb20`, `FUN_140865960`) | node, list of children, list of layers: `u32` ID, parameter curves, `u32` parameter, list of `u32` child, `u32` points, 12 bytes each |
| Bus (`FUN_14085c240`, `0x14085c110`) | `u32` parent bus; properties (no ranges); 13 bytes: 2 x `u8`, `u8` drop the newest, `u8` keep it unheard, `u16` most voices, `u8` its own limit counts, `u16` its channels (0: its parent's), 2 bytes, 2 x `u8` dynamic range; `u32` ducking recovery ms, `f32` most ducking; list of ducks: `u32` bus, `f32` dB, `u32` fade out ms, `u32` fade in ms, `u8` curve, `u8` property (0 or 4); effects (with no "replace" byte); parameter curves; states |
| Effect (types 18, 19) | `u32` plug-in, `u32` size and that many bytes of its settings (§6.2), 3 bytes |

- **Plug-in** `0x20001` is ADPCM and `0x40001` Vorbis (§5). A low nibble of 2 is a generator, not a file (135 of them
  silence, `0x650002`); these are skipped for now.
- **Streaming** 0: the media is in the bank `file ID`. 1: it is a loose file. 2: a loose file whose start is also in a
  bank, to play while the rest is read.
- **Transition mode** 3 waits the transition time between entries and 5 starts one each time it is over. 1, 2
  (crossfades) and 4 (sample-accurate) play one after the other with no gap here: **PROVISIONAL** for 1 and 2.
- A container that is not **continuous** plays one entry each time it is started.
- A blend layer's points are gains from 0 to 1 `[table]`.

### 3.3 Music

Segments, playlists and switches start with the music node (`FUN_140891280`): node, list of children, 23 bytes of
grid and tempo, list of 24-byte stingers. Times are `f64` milliseconds.

| Object | Then |
|---|---|
| Segment (`FUN_140892390`) | duration; list of markers: `u32` ID, position, `u32` name size, the name. The first is the **entry cue**, the last the **exit cue** |
| Playlist (`FUN_140893020`) | transitions; list of items: `u32` segment, `u32` item ID, `u32` children, `u32` kind, `u16` loops (0 = for ever), `u32` weight, `u16` avoid repeats, `u8` weighted, `u8` shuffle |
| Switch (`FUN_1408939d0`) | transitions; `u8`; `u32` depth, that many `u32` groups, then that many `u8` (1 = states); `u32` size and `u8` mode of a tree of 12-byte entries: `u32` key, then a leaf's child or the `u16` index and `u16` count of the entries below; weight and probability |
| *transitions* (`FUN_140896160`) | list of: list of `u32` from, list of `u32` to (0xFFFFFFFF: any); leaving: `u32` fade ms, `u32` curve, `i32` offset, `u32` sync, `u32` cue, `u8` play what is after the exit cue; entering: `u32` fade ms, `u32` curve, `i32` offset, 12 bytes of where it starts; `u8` has a segment, 30 bytes if set |

A track (`FUN_1408947c0`, type 11) is: list of sources; list of clips (`u32` sub-track, `u32` source, play at, begin trim,
end trim, duration); `u32` sub-tracks if there are clips; list of automations (8 bytes, `u32` points, 12 bytes
each); node; 8 bytes.

- A clip starts at `play at + begin trim` and lasts `duration - begin trim + end trim` (the end trim is usually
  negative). Where that is longer than the media it goes round again: **PROVISIONAL**.
- Playlist items are stored **depth first**: an item's children follow it (`FUN_140892a90`) `[code]`. Kind 0 plays its
  children in order, 1 the next one each round, 2 all at random, 3 a random one each round: **PROVISIONAL**, though
  only 2 and 3 shuffle in the data.
- The next segment's entry cue falls on this one's exit cue, and what is after the exit cue rings on. Playing what
  comes before an entry cue is not done.
- A music switch **goes on following** its groups while it plays. When their values lead to another child it changes over
  by the transition from the one to the other. Sync 7, the most common, waits for the exit cue of the segment playing; 0
  changes at once, with the fades given (2 to 4 s between combat and calm). **PROVISIONAL**: the last transition in the
  list that is for both applies, as the first is for any two and the more special ones follow; sync 2 to 5 (a grid, a
  bar, a beat, a cue) are made at once; segments in between and the fades' offsets and curves are left out; values
  that lead nowhere give silence until they lead somewhere.

### 3.4 Attenuation (`FUN_14083d630`)

`u32` ID; `u8` has a cone, then 16 bytes of it (none of the client's has one); 5 bytes, the curve each use takes (`0xFF`
none): [0] volume, [1] and [2] the auxiliary sends, [3] low-pass, [4] spread; `u8` count of curves, each `u8` scaling,
`u16` points, 12 bytes a point (§3.1); then parameter curves as in §3.1. The curves' `x` is the distance in metres.
`Structure_SFX` has 42 and `Structure_Voice` 2 `[table]`.

### 3.5 States

An object of type **1** is what a state sets: `u32` ID, then properties without ranges (§3.1) `[table]`. A node's list of
states (§3.1, 6) names for each group (`u32`, then a `u8` that says when music follows it) its states and the type-1 object of each
(`u32`, `u32`). What it sets is added to the node's own, decibels to decibels. A state that is not listed sets nothing, and
a group in which none was set is in the state `None`, 748895195.

`STMG` (§2) has the groups' times: `u32` group, `u32` default ms, a list of `u32` from, `u32` to, `u32` ms; 0 stands for `None`.
They run from 0 to 4 s. **PROVISIONAL**: that the change goes evenly in decibels, and at once on music, whatever the `u8` says.

`examples/dump_event` prints them. The ones on the top bus (3444197610, which all others play into) `[table]`:

| Group | State | Sets | Who sets it |
|---|---|---|---|
| 1227356799 | 2472882549 | −96 dB over 500 ms | a full-screen movie, while it is up ([movies.md](movies.md) §5) |
| 3132607279 | 3321600236 | −96 dB over 1 s | the client while it is silenced (§7.1) |

## 4. Actions (`FUN_140855e70`, made by `FUN_1408557d0`)

`u16` kind, `u32` target, `u8` target is a bus, properties and ranges (14 delay, 15 fade), then by kind. The kind's high
byte is what to do, its low byte the scope. Checked against the events' names: `Stop_All_Ambience_4s_Fade` is 0x0105
with a fade of 4000 `[table]`.

| High | Action | After the properties |
|---|---|---|
| 0x01, 0x02, 0x03 | stop, pause, resume | `u8` fade curve, list of exceptions: `u32` object, `u8` is a bus |
| 0x04 | play | `u8` fade curve, `u32` bank |
| 0x06, 0x07 | mute, unmute | `u8` fade curve, list of exceptions |
| 0x0A, 0x0B | set, reset volume | not done |
| 0x0C .. 0x0F | bus volume, filter | not done |
| 0x12 | set a state | `u32` group, `u32` state |
| 0x13 | set a game parameter over the fade time | `u8` curve, `u8` 1 for the value itself, `f32` value, `f32` x 2 random range, list of exceptions. Two events have it, the loading screen's (§7.2): 2119998174 to 0 over 2 s, and back to 1 over 0.5 s, which every bus but the music's follows |
| 0x19 | set a switch | `u32` group, `u32` value |

| Scope | Applies to |
|---|---|
| 0x02 / 0x03 | the target and what is below it: everywhere / on the event's game object |
| 0x04 / 0x05 | everything: everywhere / on the event's game object |
| 0x08 / 0x09 | everything but the exceptions: everywhere / on the event's game object |

## 5. Media (`.wem`)

A RIFF WAVE file. The `fmt ` tag gives the codec. An `akd ` chunk, where there is one, starts with an `f32`: the **gain** that brings
the file to the loudness of the others (§6.1).

### 5.1 Tag 2: ADPCM (`FUN_140881150`)

Blocks of 36 bytes per channel, one channel after the other: `i16` first sample, `u8` step index, a spare byte, 32
bytes of 4-bit codes, low nibble first. 64 samples a block: the first one and 63 codes. The tables are IMA's
(`DAT_1409a7790`, `DAT_1409a7770`), but the difference is `step * (2 * magnitude + 1) / 8`, truncated once.

### 5.2 Tag 0xFFFF: Vorbis

`fmt ` offsets from the 18-byte header's end; the stream offsets count from the `data` chunk's start:

| Offset | Field |
|---|---|
| +6 `u32` | frames |
| +10, +14 `u32` | the first packet of the loop, and its end |
| +18 `u16` | frames to drop after jumping to the loop's start (`FUN_1408ebb00`) |
| +22 `u32` | size of the seek table; the setup packet follows it |
| +26 `u32` | first audio packet |
| +46, +47 `u8` | log2 of the short and the long block |

Every packet is preceded by its `u16` size. They are the standard's with what the player can do without taken out:

- **Setup** (`FUN_1408edcc0`): no signature. `u8` codebooks less one, each a 10-bit number into the client's library; no
  time domain transforms; floors with no type (always 1, `FUN_1408edff0`); residues with a 2-bit type
  (`FUN_1408ef290`); mappings with no type (always 0, `FUN_1408ed5e0`); modes with only the block flag and the mapping;
  no framing bit.
- **Codebooks** (`FUN_1408f01b0`): the standard's with narrower fields: no signature, 4 bits of dimensions, 14 of
  entries. The library is 599 pointers at `0x140c19230` in the executable's `.data`. It is part of the client, so it is
  read from the user's own `WildStar64.exe` and never kept in this repository.
- **Audio** (`FUN_1408ebb00`): one bit, the mode. The packet type and the window flags are left out: the flags are the
  modes of the packets before and after.

## 6. Mixing

A sound's gain is the sum in decibels of the volume of it and all its parents, then of the buses from the first one
named on that chain, times the gain curves and blend layers on the way. Pitch adds up over the parents. Random
ranges are drawn once, when a sound starts.

**Loudness** `[code][table][capture]`. Where the nearest object with a loudness setting of its own (§3.1, 5), else the topmost, says
so (`0x14084d770`), the media's gain (§5) applies too. It is most of the difference between one sound and another: the
communicator's ringing has 0.279, 11 dB less; the units' own sounds, as the Esper's hits, 0.35. Measured against the
real client on 2026-12-25, 11.4 dB too loud without it.

A sound that is not heard from a place: mono goes to both sides at equal power (-3 dB), stereo to its own, and surround channels are
folded down to stereo: **PROVISIONAL**, not traced. With the 2D byte of its positioning (§3.1, 4) set it is put between the speakers by
its pan `x` and `y` (from 0 to 1; `FUN_140864b80`) `[code]`: `FL² = y(1 - x)`, `FR² = yx`, `BL² = (1 - y)(1 - x)`, `BR² = (1 - y)x`; mono goes to all by
these, and each channel of stereo to its side's times these (`0x140864777`). 958 nodes are.

### 6.1 Where a sound is heard from

The **listener** (`FUN_1406139c0`, `FUN_140340640`, `FUN_140343380`) faces where the camera looks, its top the camera's
up. A sound's **direction** is from the camera, its **distance** from the unit the player controls (`0x14033fca0`), or
from the camera when there is none (`0x14033fc60`) `[code]`; the client's setting for this two-position mode
(`DAT_140c4e5a0`) is on by default. A game object never placed is at the listener's front, at 1 m.

For a sound heard from its place (§3.1, the first node up its parents with positioning settings), the attenuation's
curves at the distance give (`FUN_140849810`, from `FUN_140848120`) `[code]`:

- **volume**: times the volume curve (as §3.1, a gain or decibels);
- **low-pass**: the greater of the sound's own and the curve's;
- **spread**: the percent of the circle the sound fills, 0 with no curve.

A spatialised one is then panned from its direction (`FUN_140864810`), the others as above (`FUN_1408642d0`,
`FUN_140864b80`). Its channels, in the order of `0x140c110c8` (mono `[0]`, stereo `[0,1]`, 3: `[0,2,1]`, 4: `[2,0,1,3]`,
5: `[3,0,2,1,4]`; 5.1 and up without the low-frequency one), are laid side by side over the spread's width round the
direction, each over `spread% · 360° / channels`, heard from `ceil(width / 90°) + 1` points of its part, each with a
share of `1 / (points · channels)` of the power. Each point's power goes to the two of four loudspeakers at ±45° and
±135° it lies between, by `sin²` and `cos²` of where it is between them (`FUN_140864130`, a 512-step `sin²` table built by
`FUN_140864a80`), and the four fold down to stereo (`FUN_14087ab50`): `L² = FL² + BL² / 2`, likewise right (and a centre
channel, which this never fills, `+ C² / 2`) `[code]`. The speaker layout is the client's setting `DAT_140c61c54`, 0 for
loudspeakers; no code that sets it was found: **PROVISIONAL**.

The **low-pass** value `v` (0..100) is a cutoff of `7000 + (30 − v) · 433.333` Hz below 30 and
`16.797443 · 2^((100 − v) · 0.12432813)` Hz from 30 (`FUN_14087c7e0`), through a Butterworth biquad (`FUN_1408722d0`):
`c = 1 / tan(π · min(f / rate, 0.45))`, `b0 = 1 / (1 + √2 c + c²)`, `b1 = 2 b0`, `b2 = b0`, `a1 = 2 (1 − c²) b0`,
`a2 = (1 − √2 c + c²) b0`; at 0.1 or less it is left out `[code]`.

### 6.2 Effects and auxiliary sends

Counted over all 140 banks (`crates/audio/examples/survey_fx.rs`) `[table]`:

- **No node has user auxiliary sends.** 505 take the game's (the environments of §7.3), 5 override them.
- The two auxiliary buses (type 20, in `Init`) are the two `SoundEnvironment.tbl` rows: 29 is 1249806341
  (0x4a7e8805), 30 is 1249000899 (0x4a723dc3). Neither has an effect, so what is sent to them is heard unchanged.
- The game's sends come only from the zone kits (`soundEnvironmentId00` / `01`, the one reader of
  `SoundEnvironment.tbl` in the executable's strings). All 1427 kits have `environmentDry` 1 and only kits 59 and 102 name
  an environment, 17 and 27, which the table does not have. So **the client plays no reverb from the zones**. The real client sends
  every game object an empty list `[capture]`.

Effects are plug-ins (`u32` after the effect's ID: plug-in in the high 16 bits, company in bits 4..15, type 3 in the
low four). A sound has those of the nearest object that replaces its parent's, else of the topmost, run on the resampled voice before its
filter and volume; a bus's run on the sum of what plays into it, before its own volume. One marked rendered is in the media already.

| Plug-in | What | On | Ours |
|---|---|---|---|
| 0x69 | equaliser, 3 bands | buses 1229948536 (ambience, high-pass 60 Hz) and 3170124113 (all voices, high-pass 80 Hz); 15 sounds, 6 containers (56 sounds in all) | built |
| 0x6c | compressor | bus 1030799411: **all voices** | built |
| 0x6e of company 0x100 | small speaker, overdriven | 923815847, the top of 30,888 voices, off but for the communicator (§7.2.1); bus 96258379, which nothing plays into | built, with these settings |
| 0x7e | distortion | one music playlist, 490727513, after an equaliser | no |
| 0x74 | resonances of an impact | 19 sounds | no |
| 0x73, 0x76 | reverbs | 10203051 (2 sounds), 636713675 (5) | no |
| 0x650002, 0x640002, 0x770002 | generators: silence, tone, wind | 135, 3 and 1 sounds | no |

Each of ours gives what the client's own code gives for the same samples `[code]`.

**Equaliser** (`FUN_1408bf110`). Settings: three bands of `u32` kind, `f32` dB, `f32` Hz, `f32` quality, `u8` on; `f32` level in dB, `u8` low-frequency
channel too. Kinds: 0 low-pass, 1 high-pass, 2 band-pass, 3 notch, 4 low shelf, 5 high shelf, 6 peak: the usual biquads by the bilinear
transform, `A = 10^(dB / 40)`. The passes are Butterworth whatever the quality, the shelves have slope 1.

**Compressor** (`FUN_14089f730`, `0x1408a0480`). Settings: `f32` threshold dB, `f32` ratio, `f32` attack s, `f32` release s, `f32` make-up dB, `u8` low-frequency
channel too, `u8` channels linked. The voices' are -40, 3.1, 0.001, 0.1, 7, both set. Each frame, `m` the mean of the channels' squares:

```
s = m + (s - m) * exp(-1 / (0.02322 rate))          the mean square of the last 23 ms
o = max(10 log10 s - threshold, 0)                  dB over
g = o + (g - o) * exp(-2.2 / (rate * t))            t the attack where o >= g, else the release
gain = 10^((g * (1 / ratio - 1) + makeup) / 20)
```

The mean is over **all channels of the bus**, the silent ones too. The client's mix has six where the device does (`[capture]`: front, centre, low, rear;
the centre and low never sound), and so its voices are 3 dB louder there than from two. Ours mixes in stereo and counts six where the
device has six or more.

**The small speaker** (`FUN_1408d2bc0` reads 139 bytes, `FUN_1408d2380` sets it up, `FUN_1408d1e50` runs it). Both effects of the banks have the same settings.
A channel goes through:

1. 12 dB more.
2. A Butterworth high-pass at 560 Hz and low-pass at 4090 Hz, each twice.
3. The drive at 6 % (`FUN_1408d4db0`, `FUN_1408d4fb0`): a gain `(1 + v / f)^(1 / 1.54 - 1)`, `f = 10^-2.4`, from a table of 256 steps, `v` half of what the level is over `f`,
   through a first order low-pass at 103 Hz. The gain is approached by `1 / (6.26 ms)` rising and `1 / (0.73 ms)` falling, the faster the louder.
   Then 9.05 dB more, held to +-1, and a first order high-pass at 20 Hz. So what is quiet comes up and what is loud is bent.
4. The speaker, number 69 at 95 % of its size (`0x1408de7da`): a first order high-pass at 307.56 Hz, peaks of +15, -9, +10.5, +14.36 and 0 dB at 311.3, 500, 2700, 4328.96
   and 10,000 Hz times 0.95 (quality 16, the fourth 8.1; `FUN_1408d9680`), a first order low-pass at 3479.29 Hz, 7 dB less.
5. A gate with a range of 0 dB: it opens over 1 ms as the voice starts, and stays open.
6. **Each third sample held for three**, at 16 bits: the grit in the high notes. First order passes at 20 Hz and 20 kHz.
7. 3 dB more.

Its equaliser, its noise, the other kinds of drive and speakers are not read. `[capture]` The call of Commander Durek (34821) through ours and in the real
client's recording of 2026-12-25: the same to 0.0 dB, coherence 0.99.

### 6.3 Ducking `[code]`

While something plays through a bus, or one below it, each bus in its list of ducks (§3.2) has that many dB less (`FUN_14085c7e0`). It goes down over the fade out at once,
and back over the fade in once nothing has played for the recovery time. The gain itself slides, not its decibels, by the curve (§3.1), and one that falls takes curve
`8 - c` (but 3 and 5; `FUN_140867fd0`, `0x1408682ae`). Ducks on one bus multiply. The ones that matter `[table]`: the voices' bus takes 8 dB off effects, ambience
and music, at once and back over 1.5 s from 1 s after; others take 3 to 11 dB off music, ambience or effects.

Not done: the rows above marked no, cones, the actions on volumes and filters (0x0A to 0x0F, in 6 ambience events), objects with several places (the client sets them for what
lies along a shore), and (but for music, §3.3) switching what plays when a switch changes.

## 7. What the client plays

Every post ends in Wwise's `PostEvent` (`FUN_140827b80`: event hash, game object, flags, callback), and `FUN_1403451d0` is the
callback that tells an emitter its event is over. Wwise plays through its DirectSound sink here (`FUN_1408776d0` writes 1024
frames of 16-bit samples at 48 kHz, `FUN_140877de0` silence); it tries XAudio 2.7 too (`FUN_140878910`) `[code][capture]`.

`SoundContext.tbl` maps a fixed number the code uses to a row: `type` 1 a `SoundEvent`, 2 a `SoundParameter`, 4 a
`SoundSwitch`, 6 a `SoundZoneKit` (`FUN_1400518a0`), 3 a `SoundStates` row to set (`FUN_140051cc0`, §7.5), each in `eventId`.

### 7.1 Volumes (`FUN_140051000`, `FUN_1400516c0` and the functions after it)

Each setting is given to a game parameter as it is, from 0 to 1. `Init.bnk`'s buses have the curves that turn it into a
gain, which go from 0 to 1 in a straight line.

| Variable | `SoundContext` | `SoundParameter` | Hash |
|---|---|---|---|
| `sound.volumeMaster` | 98 | 4 | 12430598 |
| `sound.volumeAmbient` | 99 | 3 | 1672217844 |
| `sound.volumeMusic` | 100 | 5 | 1793453053 |
| `sound.volumeSfx` | 101 | 6 | 165919069 |
| `sound.volumeUI` | 102 | 7 | 3152543886 |
| `sound.volumeVoice` | 103 | 8 | 807569528 |

**Silence** (`FUN_140051e90`, each frame) `[code]`: `SoundContext` 0xa9 with `sound.mute` on, or with the window not active
(app `+0x40` bit 0x2000 clear, `[inferred]` to be that) and `sound.playInBackground` off; else 0xaa. Both are of type 3 and set the state that takes the top
bus down (§3.5), so everything plays on unheard. A movie's sound is not the engine's: ours is silenced apart.

### 7.2 UI sounds

`Sound.Play(id)` (`FUN_1401218f0`) looks `id` up in `SoundUIContext.tbl` and posts the `hash` of its `soundEventId`'s
`SoundEvent` row. The rows without a `soundEventId` have no constant (`FUN_140121730`), so a script that plays one, as
the communicator's `PlayUI37OpenRemoteWindowDigital`, plays nothing.

**The windows' own sounds** `[code]`. A `WindowSoundTemplate` (`UI/Assets/Docs/General/WindowTemplates.xml`,
`FUN_14010b6d0`) names constants of `Sound` for what happens to a window. A window has the one its form names, else
the one its `Template` does (`0x1400f72ae`).

| Attribute | Played by |
|---|---|
| `WindowInvoke`, `WindowClose` | `Window:Invoke` (`FUN_1400ca060`), `Close` (`FUN_1400ca0f0`; Escape too); not `Show` |
| `ButtonDown` | the press of a push button (`FUN_1400c3d70`) |
| `ButtonClick`, `ButtonUpCancel` | its release, on it and beside it (`FUN_1400c3e20`) |
| `ButtonCheck`, `ButtonUncheck` | the release of a check button on it, by what it turns to |
| `MouseEnter`, `MouseLeave` | no stock template has them |

**The client's own** (`FUN_140051af0`, `SoundContext` rows of type 1) `[code][capture]`:

| `SoundContext` | Event | When |
|---|---|---|
| 0x7f, 0x80 | `Set_LoadingScreenDuckingOn`, `Off` | a loading screen comes up (`0x1400363c8`), goes (`FUN_1404d5940`) |
| 0x51, 0x52 | `UI_Game_State_Enter_Death_Mode`, `Exit` | the player's death and revival (`0x14061521b`), and `Exit` once as the world starts |
| 0x69, 0x6a | `Play_Datachron_SFX_Start`, `End` | before and after each voice on the communicator (`FUN_140712ce0`) |

### 7.2.1 Voices

A spoken line is the `soundEventId` of the `LocalizedText.tbl` row of its text; a client set so takes `soundEventIdFemale`
where its language has it (`soundAvailabilityFlagFemale`, `FUN_140472ed0`). So the choice of the line is the choice of the
voice: `Play_GenVO_MordeshMale_HelloScientist_01_V1` is that of the greeting text the dialog picked
([interaction.md](interaction.md)). `[capture]` All ten lines of the recording of 2026-12-25 are rows of this kind.

| Line | Speaker |
|---|---|
| a dialog's text (`CommDialog:PlayVO`, `0x1407423c0`) and its last words (`FUN_140557c30`) | the NPC's unit |
| the same of a communicator dialog, and a call (`CommunicatorLib.PlaySpamVO`, `FUN_14043ca00`) | the communicator |
| a hello to who uses a service, as a vendor's (`FUN_1403dd1c0`) | the unit |

Only the communicator sounds as one `[code][capture]`: before a voice the client sets `SoundContext` 0x68 (parameter 3325302631) to 1 on its game object
(`0x14043caaa`, `0x14043cb7c`), and at 0, as on all others, a curve switches the effect of §6.2 off. The same line face to face is clean.

A quest's text while it is looked at and its more info have none, whatever their rows say (`FUN_140557fd0`: the switches at
`0x140c4d0d0` and `0x140c4d190` are off, those of the greeting, accept, decline, completion and goodbye on)
`[code][capture]`.

The hello comes with an activation whose row has the ninth flag set ([interaction.md](interaction.md) §1). Its text
goes by the states of the quests the creature receives and gives: with none started one of `randomTextLineIdHello00..09`;
with completed ones only `localizedTextIdCompletedGreeting` or `randomTextLineIdCompleted`; else
`localizedTextIdReturnGreeting` or one of `randomTextLineIdReturn00..09`.

Voices wait for each other (`FUN_140712c00`, the queue at `DAT_140c65a28`): the next starts some 500 ms after the last is
over, or not at all when it waited longer than `PlayerNotificationType` 2 `lifetimeMs`, 5 s. After a call's voice
`Communicator_SpamVOEnded` fires (`FUN_14043cbd0`), which closes its window.

Ours: **PROVISIONAL** the queue holds voices only, where the client's has the calls' windows and others too.

### 7.3 Zone kits

A `SoundZoneKit.tbl` row says what music and ambience a place has. Every world frame `FUN_1406139c0` (called by
`FUN_1403e85d0`) fills an array of **layers**, each with one kit or none:

| Layer | Kit |
|---|---|
| 0 | the zone's: from the player's zone (`world + 0x74ec`) up `WorldZone.parentZoneId`, the first `soundZoneKitId` that is not 0 |
| 1 | housing music (`world + 0x79e8`) |
| 2 | a client event's (`world + 0x79ec`, `ClientEvent` action type 4) |
| 4 | the player's path's (`world + 0x79f0`: a soldier holdout's wave) |
| 5 | `SoundContext` 0x61 (kit 700) while the player is dead (`unit + 0x250`) or gone |
| 6 and up | visual effects' (`world + 0x7a18`) and others |

With no controlled unit all layers are empty, which is silence. The PreGame screens put `SoundContext` 8 (kit 619) in
layer 0 (`FUN_1400338f0`) and the loading screen after them `SoundContext` 9 (kit 840, `FUN_1400344d0`). Both kits have
music set 172, so the theme plays on into the loading screen and only its mood changes. Later loading screens leave the
layers as they are, unless a script says otherwise with `SetMusic` (`0x140040ce0`, `FUN_14003dea0`).

**Inheriting** (`FUN_1400bbe10`, `FUN_1400ba340`) `[code]`. `inheritFlags` has two bits for each field: 0 takes the parent
kit's field, set or not, 2 leaves it not set, and 1 or 3 takes the row's own value.

| Shift | Field | Shift | Field |
|---|---|---|---|
| 0 | the music set: all of it | 12 | ambience stop event |
| 2 | intro | 14 | ambience pre-stop override |
| 4 | `introReplayWait` | 16 | `environmentDry` |
| 6 | music mood | 18, 20 | environments 00 and 01, each with its wet level |
| 8, 10 | ambience by day, at night | 22 | ambience under water |

The parent is `soundZoneKitIdParent` if that is above 0, which no row has. Otherwise, if the kit's zone (`worldZoneId`)
names the kit back, it is the kit of the nearest zone above that one which has one, if that kit names its zone back too.

**Merging** (`FUN_1400ba9f0`) `[code]`. Each field is that of the highest layer whose kit has it set, else 0 (the dry
level 1).

Ours has layers 0 and 5 and not the environments, which the data leaves silent (§6.2): **PROVISIONAL** for the layers.

### 7.4 Music (`FUN_1400bb6b0`)

`SoundMusicSet.tbl` has the start and the stop event, `restartDelayMin` / `restartDelayMax` in seconds (made positive and
put in order) and `flags`. Music and ambience each have a game object, and one event kept playing on it.

- Music changes when the **start event** does. Two kits with the same one go on with it, whatever else differs.
- What plays is stopped by the stop event of the set that started it, or with none by fading its start event out over
  500 ms (`FUN_1400b9e10`). Then the mood event is posted, then the start event (`FUN_1400b9fd0`).
- A **mood** that changes is posted at once if something plays (`FUN_1400b9f30`). The mood events set a state group
  (3536986515) that some music switches go by.
- An **intro** is played first when it changes or the music starts over, unless `introReplayWait` seconds have not passed
  since it was last over. The music follows when it ends. A new set waits for a playing intro to end, unless its flag
  bit 0 is set and it has another intro.
- An event is **got ready** before it is set (`FUN_1400bb5e0`; `PrepareEvent`, `FUN_140345e50`). One that is not, 3 s
  after what played was over, is set as none (`FUN_1400bb4e0`): the old music is stopped and nothing follows. So it goes
  with an event whose sounds no bank has. `[data]` 43492 `Play_Aurin_Intro_Cinematic_Music` is one: its action names
  object 353058026, which is in none, and the real client stops the zone's music at the Aurin's arrival and posts
  nothing after it (real-client capture of 2026-12-25).
- Music that **ends** starts over after a time drawn between the two delays at each start: at once with 0, as the login
  theme does. That the event is over is told by Wwise's callback (`FUN_1400b9de0`).

The login theme (`Play_WildStar_Main_Theme`, 3968030176) is one segment of three streamed tracks, 182 seconds long.
`Stop_All_Ambience_4s_Fade` (1510913797) stops it and most zones' music and ambience.

In the data 355 events are zone music: 181 play a playlist, 94 a segment, 73 a music switch (53 of them by combat and
difficulty, 14 by mood) and 13 a sound `[table]`. 14 of 3436 zones end up with a start event that `SoundEvent.tbl` does
not have, and are silent.

### 7.5 Ambience and states

**Ambience** (`FUN_1400bbca0`) is one event: the kit's under water if the camera is, else at night its night one, else its
day one, with nothing in its place where that is 0. It changes when the event does. The new kit's pre-stop override stops
the one before if it has one, else that one's own stop event, else a 500 ms fade. If it ends it starts over, 5 s
after it last started at the soonest.

It is **night** outside 20000 to 75600 seconds of the world's time of day (05:33 to 21:00), which 0x0845
([ServerTimeOfDay](../protocol/0x0845-ServerTimeOfDay.md)) sets. Ours takes it as day before that message: **PROVISIONAL**.

`FUN_1406139c0` also sets two **state groups** each frame:

| Group | State | When |
|---|---|---|
| 3782024871, combat | 3189526517 | the player is in combat (`unit + 0x2ac`) |
| | 1133636385 | not |
| 1687897867, difficulty (`world + 0x7a10`) | 3610904181 | 1, 2 |
| | 3137241669 | 3, 4 |
| | 3741794601 | 5, 6 |
| | 2785888208 | 7, 8 |
| | 1220746149 | 9 |
| | 1820468361 | anything else, and out of combat |

The difficulty is the greatest level differential of the fight `[code]`. For each unit of kind 0, 13, 24 or 25 that is in
combat and targets the player or the unit they control, `FUN_140472f70` looks up the `LevelDifferentialAttribute.tbl` row
for the creature's level less the player's (1 for -4 and below, 5 for the same level, 9 for +4 and above) and raises
`world + 0x7a10` to it. `FUN_1406139c0` puts that back to 10 while the controlled unit (`world + 0x6490`) is out of combat.

And the player's **faction** (`0x140613f11`, by the local player's faction object, `world + 0x1bf0`): `SoundContext` 0x8b for 166
(Dominion), 0x8c for 167 (Exiles), group 1861014819. The housing music (`Play_Housing_Music`, the Protostar skyplot of the
opening, too) is a music switch by this group alone and has nothing for no faction: without it such a zone is silent.

`FUN_140051cc0(category, context)` sets a type-3 row's state when it is not the category's last one. The others: 1, contexts
0x94 / 0x95, whose rows name no state; 3, contexts 0x96 / 0x97 (group 3286112044, which nothing in the banks goes by); 6, 0xa1 as
a world is left (group 2654748154, whose other state, 0xa0, muffles music and effects).

So **most fights have no combat music** `[table]`. Of the 59 music switches that go by combat, 50 leave the calm music only
from 7 on, against a creature two levels or more above the player; in between, and with no difficulty, their tree names the
calm playlist for the player in combat too. 2 do from 5 on, 1 from 3 on, and 6 in any fight.

`SoundCombatLoop.tbl`, which `FUN_14062d5c0` plays while two or more such creatures fight the player, is no music: its one
row is the buzzing of three insect creatures `[table]`. Ours does not play it yet.

A `SoundContext` of type 3 names a
`SoundStates.tbl` row, whose `soundGroupHash` is set to its `nameHash`; 0x56 and 0x57 post an event as the camera goes
under water and comes out (`Game_State_Set_LPF_Underwater`, `Game_State_Set_LPF_Abovewater`: a splash of their own).

## 8. The units' sounds

### 8.1 Emitters (`FUN_140340550`, `FUN_140342db0`)

The sound manager (`DAT_140c65848`, vtable `0x140b65030`) makes an **emitter**, a game object, for each unit when the
unit is set up (`FUN_140456960`, `unit + 0x1588`) `[code]`. It posts events on it (`+0x10` by `SoundEvent` id), sets
switches (`+0x48`, group and value), game parameters (`+0x50`) and its position (`+0x58`, the unit's), and stops what
it started (`+0x30` all, `+0x38` with a fade). The **Events bank has no switch actions** (no action of kind 0x19) `[table]`:
every switch comes from an emitter. What happens to a unit's sounds when its emitter goes is not traced: ours fades
them out over 500 ms, as the client does a visual effect's when the world goes (`FUN_1407199a0`): **PROVISIONAL**.

A post with flag 0x100000 is **culled by distance** (`FUN_140340210`): with the event's `SoundEvent.radius` not 0 and the
emitter farther than it, it is not started. The visual effects post with 0x80100000; the battle cries (§8.6) without.
Most radii are 0, 40 or 25 `[table]`.

A post with flag 0x200000 is **left out when the same event was posted no more than 50 ms ago**, on whatever object (`0x140346a8e`; a table of times by a
detail level, `0x140c43cc0`, 50 at each) `[code]`. The visual effects post with it unless `SoundEvent.flags` has 0x40000 (27 events; `0x1407190ee`), and so do the models' single
sounds. So **a spell that hits five is heard as one hit**, though each target has its effect: of the five due in one frame the first posts. `[capture]`
18 casts of Telekinetic Strike (32893), 2026-12-25: `Play_Esper_AVKit041_Target` posted once a cast. In the four whose messages were recorded too, five units
were hit, and it was on the first of the 0x07F4's list; an event due at other times for each target plays again after 50 ms. The stop events of effects that end (0xC0000000, `0x14071933b`), the cries
and the missiles have neither flag. `limitPriority` is 0 in every row.

On a new unit (`FUN_14045aec0`) the emitter gets the switch of its sex: `SoundContext` 0x3d for sex 0, 0x3c for sex 1,
type 4, the `SoundSwitch` ids 30 and 27 (`groupHash` is the group, `nameHash` the value); and the switch of its `Race`
row's `soundSwitchId` `[code][table]`. Once its model is up, `FUN_140472f70` adds its creature's
`Creature2.soundSwitchIdModel`, else its `UnitRace.soundSwitchIdModel`.

Each frame `FUN_140472f70` sets parameters on it `[code]`: `SoundContext` 0x75 its health over its most (-1 with none),
0x7d 1 for the player's own unit, 0x74 how it stands to the player (0 its own, -2 its target, -3 / -5 in combat with
it or not, -4 friendly, -6 else), 0x78 its squared distance to the camera, 0x79 and 0x84 how it faces and moves
toward it. Of these the banks use **health** (in 300 blend containers' layers) and give the others curves that change
nothing `[table]`; ours sets health only.

### 8.2 Who a unit is

| What | Player (`Race.tbl`) | Creature (`Creature2`, else its `unitRaceId`'s `UnitRace`) |
|---|---|---|
| `unitVisualTypeId` (`unit + 0x134`, `FUN_14045aec0`) | `unitVisualTypeIdMale` / `Female` by sex | `unitVisualTypeId` |
| origin impact (`unit + 0x1590`, `FUN_140472d80`) | `soundImpactDescriptionIdOrigin` | same |
| target impact (`unit + 0x1594`, `FUN_140472e10`) | `soundImpactDescriptionIdTarget` | same |

A unit with a `Race` row takes the race's visual type even as a creature. The **weapon** (item slot 20) decides the
origin when there is one, its `ItemDisplay.soundImpactDescriptionId` even if 0; the **chest** (slot 1) decides the
target when its own is not 0 `[code]`.

### 8.3 A visual effect's sounds (`FUN_140719ef0`, `FUN_140719510`)

`VisualEffect.soundEventId00..05` play at `soundEventOffset00..05` ms after the effect starts (`startDelay`, plus the
`Spell4Visual` row's `preDelayTimeMs` and `modelEventIdDelay` wait, `spec/rules/spell-animation.md` §2), on the unit's
emitter (or, for an effect at a model, there). An effect of any `visualType` can have them: type 7 is sound only (6,505
with events), and 1,467 of type 5, 1,083 of type 0 and 540 of type 6 have them `[table]`.

An event with no delay and no offset is posted as the effect is made, while the message that starts it is handled
(`FUN_140719510` -> `0x1407198e0` -> `0x140719090`); only the others wait for a timer. So of a new effect and an old one that end
and start in one moment the messages' order decides. `[code]` The level-up's second 0x07F4 comes just before the 0x0811 that
ends the first cast: the music starts a second time and the first one's stop then ends both, **2 s in; it does not start over**.
`[capture]` Two level-ups by the test server's command, 2026-12-25, in ms from the 0x0938, to level 4 (to 3 the same,
but the first posts wait up to 440 ms for their banks): 44485 posted at 0 and 2046, 44487 at 2046, both musics over at 2063
of their 4.2 s; in the recording the music's own samples stop there and do not come back. The announcer's event is posted at
0 and 2046 and heard once, to its end; the second is over 450 ms after its post. `[inferred]` This is so only where the second
cast comes while the first lasts (5 s): in a session where the client's 0x07A5 left 5.6 s after the 0x0938 there was no 0x0811.

The effect ends after its `duration` from its start (a timer started by `FUN_14071a070`, even for 0), or when its cast
ends one that lasts until then (flag 4 or duration -1). At its end (`FUN_140719fc0`, `FUN_1407191f0`) `[code]`:

- with `soundEventIdStop`, what it has not played yet never does (its timers are cancelled) and the stop event is posted;
  while one of its events is still loading (`0x8000000a`) it waits 100 ms at a time, up to 20 times, first;
  one its cast ends posts it at once, as it is destroyed (`0x140719d60`);
- without one, its sounds and timers go on: what is left still plays.

Flag 8 makes the first event and the stop a start/stop pair. Flag **0x2000 shares** the sound among the effects on a
unit with the same stop event (`FUN_140719bb0`, `FUN_140719390`): only the first plays; another ending changes nothing;
when the first ends, its stop is posted and the next one's events play.

The **sounds of a `Spell4Visual` row** (`FUN_140579f60`; for spells `FUN_14054eb60` and its neighbours, from
`FUN_140543630`) are those of `visualEffectIdSound` when set (2,128 rows, 10 with no `visualEffectId`), else of
`visualEffectId`; the timing, duration and persistence are the `visualEffectId` effect's. By event, the row's
`soundEventTypeNN` bit 1 takes the event from the impact table (§8.4) instead, with `soundImpactDescriptionIdOriginNN` and
`TargetNN`, each 0 for the caster's origin and the unit's target description; bit 2 plays it only when the caster is
the local player `[code][table]`. Which rows play when, on whom, is `spec/rules/spell-animation.md` §2: the same rows for
sequences and sounds.

### 8.4 Impacts (`FUN_140050d30`, `FUN_1400513c0`)

`SoundImpactEvents.tbl` (`qualifier` 0) by (`origin`, `target`), else (`origin`, 0), else (0, `target`), else (0, 0)
`[code]`.

### 8.5 The models' events (`FUN_140472590`, `FUN_140472700`, `FUN_14062f9d0`, `FUN_14062f300`)

When a unit's sequence comes to one of its model's events (M3 events, `ModelEvent.tbl` ids), `FUN_14062f9d0` looks up
`ModelEventVisualJoin.tbl` (loaded by `FUN_14062f570`) by (`modelEventId`, `unitVisualTypeId`, `materialTypeId`,
`itemVisualTypeId`, `modelSequenceId`), each of the last three also as 0: material in {0, the ground's}, item in {0, the
feet's}, sequence in {0, the one playing}. Every matching row's effect plays, each effect once per event
(`FUN_14062f230`) `[code]`. Only units within the view distance plus 16 of the camera are heard.

The data uses only the steps and moves: `Step` 1, 27 `Jumpstart`, 28 land, 29 `Stepleft`, 30 `Stepright`, 38–43, 58–61
swimming, 67 `LandRun`, 68 `RunStart`, 69, 70 shuffles, 71 stop; item and sequence are always 0 `[table]`.

**Water.** The row's `flags` against where the unit is: dry (0), in shallow water (3, less than half the unit's height
deep), in deep water (6). A row plays when `((~ctx & 2 | ctx & 5) & (flags ^ 2)) != 0`: flag 2 unset for dry ground,
1 shallow, 4 deep `[code]`. The depth is the surface's height over the ground, and half the unit's middle the bound between
the two (`0x140472aed` to `0x140472b30`; [swimming.md](swimming.md) §1) `[code]`. A unit's splashes are in
[swimming.md](swimming.md) §8.

**Ground.** The event casts a ray from half the unit's height (`unit + 0x570` at its size, `+0x12c4`) above its feet to
as far below them (`CScene` vtable `+0x1b0`, flags `0x8009`, `0x140472820` to `0x140472a36`). It meets the terrain and the props'
*drawn* triangles: a prop's bit 1 (`FUN_140379200`), so a model's submeshes whose byte `+0x39` has bit 1 (`0x1402ff790`), and a
structure's triangles with bit 1. The nearest hit whose material is not 22 counts, in or out of doors; a material of 0, or no hit,
keeps the last one (`unit + 0x1334`) `[code]`. A hit names up to four `MaterialType.tbl` ids with weights, and the heaviest is
taken, the first of equals (`FUN_140472cd0`) `[code]`:

- **Terrain** (`FUN_140387270`): each of the four layers has its share of the blend map times its mean height
  (`WorldLayer.AverageColor`'s alpha by `HeightScale`, plus `HeightOffset`), squared; layers of one `materialType` weigh together, those of
  none are left out.
- **A model or a structure**: a material's layer has the id at `+0x124` (`0x140300990`, `FUN_1402d9040`), and the weights are the
  blend weights of the vertices at the hit.

Checked in Exo-Lab 71 against a real-client capture of 2026-12-25: metal on the floor (4031), dirt in the planters (640) and stone (643),
as there. **PROVISIONAL**: ours takes half of 1.8 m at the unit's size for the half height, and no other units are stepped on.

**The models' own sounds.** A model's file also names `SoundEvent` rows itself (718 of 34,712 models have single sounds, 469
have loops `[data]`): the mounts, most props with a motor or a hum, and some creatures. The names say what they belong to
(`Play_HoverBoard_Sprint`). Nothing in the tables refers to them.

| Header slot | What |
|---|---|
| `0x2C8` | the events used: 8 bytes, the `SoundEvent` id at `+4` (`FUN_1402f4233`) |
| `0x280` / `0x290` | the timeline's events (§8.5) of **kind 1**: `u16` 1, `u16` bone, `u16` emitter, `u16` index into `0x2C8` |
| `0x2B8` | the emitters, 40 bytes: `u16` bone; at `+0x08` the game parameters it moves (32 bytes: `u32` `SoundParameter`, a track); at `+0x18` its loops |
| a loop, 32 bytes | `u16` start and `u16` stop event (indices into `0x2C8`); at `+0x08` a track of `u32` times and `u8` values |

- Each emitter is a game object of its own at its bone (`0x140304c38`) `[code]`.
- A **single sound** is posted as the sequence comes to it, with 0x300000, so culled by distance (`0x1403056a5`). An event
  whose `SoundEvent.flags` has 0x20000 is posted with 0x80300000 and a callback; what that is for was not read.
- A **loop** is started when its track's value at the bone's time turns from 0, and stopped when it turns to 0
  (`0x140304cb0`) or the model goes (`FUN_1402f27b0`).

The hoverboard (`Invisible_Board.m3`, which carries every board's sound; the boards themselves have none):

| Sequence | Sound |
|---|---|
| 152 run, 153 | loop 57755 `Play_HoverBoard_Flying_Constant` |
| 154 walk backwards | loop 57758 |
| 282 sprint | loop 59955 `Play_HoverBoard_Sprint` |
| 1589 run start, 556 stop, 5472 double jump, 159 and 266 landing | 57756, 57757, 57752, 57753, 57754 |

It has none for standing, getting on or getting off. Other mounts do: `Mount_DefianceSpeeder.m3` has 7545 in 1334 (birth) and 7546 in
1614 (dismount).

Ours (`m3::ModelSounds`, `UnitSounds::model_sound` and `model_loop`) plays those of the units' models. **PROVISIONAL**: from the
unit's place, not the bone's; a loop plays while the unit is within its event's radius. Not done: the emitters' parameters, and the sounds
of placed props and effect models.

### 8.6 Battle cries

0x0876 PlayUnitVoiceSound plays `Creature2.soundEventIdAggro`, else `UnitRace.soundEventIdAggro` (44598
`Play_GlobalAggro`), on the source's emitter when the listener is the player's own unit (`FUN_1403dc950`); 0x0879
UnitAware `soundEventIdAware` likewise, for any unit (`FUN_1403dc300`) `[code]`. Neither is culled.

### 8.7 Missiles and beams (`CSpellMissile`)

A spell's missiles are its `Spell4.spell4ClientMissileId00..05` rows of `Spell4ClientMissile.tbl`
([spell-visuals-and-beams.md](spell-visuals-and-beams.md) §3). 89 rows have sounds, 61 spells launch one `[table]`.

**Launching** (`FUN_140546060`, `FUN_1405458e0`, `FUN_140545760`, `FUN_140545d40`) `[code]`. A row of `castStage` 1 is
launched when the cast starts (0x07FF), of 0 when it goes off (0x07F4), `clientDelay` ms later. Only `missileType` 1 to 3
are launched, and only when `phaseFlags` is `0xFFFFFFFF` or has the bit of the cast's phase. It flies from the caster
(`originUnitEnum` 0) or the cast's target (1); by `targetFlags`, 1 to the caster, 2 to the cast's target, 4 to each unit
the cast hit but the origin, the cast's target when flag 2 went there, and the caster (unless bit 0x20000000 of the
spell's runtime data at `+0x10c`, which is no table column, not traced). Row flags: 0x800 launches only when the local
player is at one of its ends; 0x1000 (one for each telegraph of the cast) and 0x400 (to a point ahead of the origin
unit) are other paths ([spell-visuals-and-beams.md](spell-visuals-and-beams.md) §6.2, §6.3). Types 1 and 3 get flag 8.

`FUN_1406008c0` copies the row into the missile (at `+0x2d0`), remapping the flags (`+0x380`): row flag 0x10000 becomes
0x400, 0x40 becomes 8. The sounds land at `+0x40c` loop start, `+0x410` loop stop, `+0x414` death, `+0x418` birth.

**Its sounds** `[code]`. The missile has an emitter of its own (`+0x658`, made by the sound manager, `DAT_140c65848`
`+0x28`).

- **Loop**: when the missile is made (`FUN_14061a840`), `soundEventIdLoopStart` is posted on it as a pair with
  `soundEventIdLoopStop` (`+0x20`, the handle at `+0x660`); when the missile ends (`FUN_140622b70`) the pair is stopped.
- **Birth**: posted on the emitter on its first update after its launch (`FUN_14061b900`, `+0x2c8` set once), not culled.
- **Death**: where it hits, only for a missile that ends over a death anchor (`FUN_14061b900`): on the emitter of the
  unit hit (`unit + 0x1588`) when the anchor rides the target's bone (`deathAnchorSpace` 1), else on its own emitter moved
  to where it is. 15 of the 22 rows with this sound have no death anchor, and do not play it `[table]`.
- Each update the emitter goes where the missile model is; with only a beam, to the point of the beam (from its start
  to its tip) nearest the listener (`DAT_140c65848 +0x68`, its `+0x20`), each time an end moves.

**Its life** `[code]`. A missile with a beam (`beamPath`, or type 1) and a type 3 get a timer of `duration` ms unless it is
0 or -1, from when it is made, or from its launch with flag 0x400 (row 0x10000); it ends then, or at 0x07FE if bound to
its cast (row flag 8, `FUN_1406008c0` from `FUN_14053e1b0`). Other missiles end at their impact. A beam with no speed
and no acceleration gets 5 m/s² (`FUN_14061a840`).

Ours posts these from the missiles it flies ([spell-visuals-and-beams.md](spell-visuals-and-beams.md) §6: their
launch, routes, attachment points, trajectories, speeds, beams and revolvers), so that one sounds from where it is
drawn; there is no other model of a missile. One whose models do not load is still flown for its sounds. Ours keeps an ended missile's emitter 5 s for what it still plays: **PROVISIONAL**, the
client releases it with the missile and what that does to its sounds is not traced.

Not done: `SoundCombatLoop` (§7.5), the voices of 0x0753, 0x075C and a creature's action texts, and the `Race.soundEventId*HealthStart` / `Stop` low-health loops.
