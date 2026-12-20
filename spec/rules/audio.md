---
title: Audio (sound banks, media, events, mixing, volumes, and the zones' music and ambience)
status: verified
date: 2026-12-20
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
tables:
  - SoundEvent.tbl
  - SoundContext.tbl
  - SoundUIContext.tbl
  - SoundParameter.tbl
  - SoundZoneKit.tbl
  - SoundMusicSet.tbl
  - SoundStates.tbl
  - WorldZone.tbl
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
| `STMG` | only in `Init` (`FUN_140841040`): `f32` volume threshold, `u16` most voices; the state groups and the switch groups that follow a parameter (each: 8 bytes, `u32` count, 12 bytes per entry); then `u32` count of game parameters: `u32` ID, `f32` default |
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

1. Effects (`FUN_1408500f0`): `u8` replace the parent's, `u8` count; with any, `u8` bypass bits and 7 bytes each.
2. `u32` bus (0: the parent's), `u32` parent, 2 bytes of priority flags.
3. Properties (`FUN_1408502f0`): `u8` count, that many `u8` IDs, then that many 32-bit values. Then the same with
   **two** values each, the random range the property is offset by (`FUN_140850240`).
4. Positioning (`FUN_140850410`): `u8` own settings; if set `u8` 2D, `u8` 3D; with 2D one byte; with 3D `u32` kind,
   `u32` attenuation, `u8`; then one byte when `kind & 3 == 1`, else 10 bytes, a list of 16-byte path points, and a
   list of paths (8 + 8 bytes).
5. Auxiliary sends (`FUN_140850010`): 3 bytes, `u8` has sends, then 16 bytes if set. Voice limits
   (`FUN_14084f950`): 13 bytes.
6. States (`FUN_140853c70`): list of `u32` group, `u8`, `u16` count, 8 bytes each.
7. Parameter curves (`FUN_140854560`): `u16` count of: `u32` parameter, `u32` property, `u32` curve ID, `u8` scaling,
   `u16` points, each `f32` x, `f32` y, `u32` interpolation.

| Property | Meaning | Property | Meaning |
|---|---|---|---|
| 0 | volume, dB | 11, 12 | pan |
| 2 | pitch, cents | 14 | delay, ms (integer) |
| 3 | low-pass filter | 15 | fade time, ms (integer) |
| 4 | bus volume, dB | 5, 6 | priority and its distance offset |
| 7 | times to play (integer, 0 = for ever) | | |

A curve with scaling 2 holds a **gain stored as the gain less one** (`FUN_1408688f0` adds it back) `[code]`. Interpolation
4 is linear and 9 holds the value. The other shapes are drawn as lines: **PROVISIONAL**.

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
| Bus (`FUN_14085c240`) | `u32` parent bus; properties (no ranges); 13 bytes; `u32` ducking recovery, `f32` most ducking; list of 18-byte ducks; effects (with no "replace" byte); parameter curves; states |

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
| 0x13 | set a game parameter | not done |
| 0x19 | set a switch | `u32` group, `u32` value |

| Scope | Applies to |
|---|---|
| 0x02 / 0x03 | the target and what is below it: everywhere / on the event's game object |
| 0x04 / 0x05 | everything: everywhere / on the event's game object |
| 0x08 / 0x09 | everything but the exceptions: everywhere / on the event's game object |

## 5. Media (`.wem`)

A RIFF WAVE file. The `fmt ` tag gives the codec.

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

**PROVISIONAL**, not traced: mono goes to both sides at equal power (-3 dB); surround channels are folded down to
stereo.

Not done: effects, filters, ducking, voice limits and priorities, positions and attenuation, and (but for music, §3.3)
switching what plays when a switch changes.

## 7. What the client plays

`SoundContext.tbl` maps a fixed number the code uses to a row: `type` 1 a `SoundEvent`, 2 a `SoundParameter`, 6 a
`SoundZoneKit` (`FUN_1400518a0`), 3 a `SoundStates` row to set (`FUN_140051cc0`, §7.5), each in `eventId`.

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

How `sound.mute` and `sound.playInBackground` silence the client is not traced. Ours plays on unheard: **PROVISIONAL**.

### 7.2 UI sounds

`Sound.Play(id)` (`FUN_1401218f0`) looks `id` up in `SoundUIContext.tbl` and posts the `hash` of its `soundEventId`'s
`SoundEvent` row.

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

Ours has layers 0 and 5 and not the environments: **PROVISIONAL**.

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
([ServerTimeOfDay](../protocol/0x0845-ServerTimeOfDay.md)) sets. Ours takes it as day before that message, and does not
know when the camera is under water: **PROVISIONAL**.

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

So **most fights have no combat music** `[table]`. Of the 59 music switches that go by combat, 50 leave the calm music only
from 7 on, against a creature two levels or more above the player; in between, and with no difficulty, their tree names the
calm playlist for the player in combat too. 2 do from 5 on, 1 from 3 on, and 6 in any fight.

`SoundCombatLoop.tbl`, which `FUN_14062d5c0` plays while two or more such creatures fight the player, is no music: its one
row is the buzzing of three insect creatures `[table]`. Ours does not play it yet.

A `SoundContext` of type 3 names a
`SoundStates.tbl` row, whose `soundGroupHash` is set to its `nameHash`; 0x56 and 0x57 post an event as the camera goes
under water and comes out.
