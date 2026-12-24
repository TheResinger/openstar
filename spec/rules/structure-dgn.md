---
title: Buildings (.dgn): the structure, its dressings, and how a map places them
status: verified
date: 2026-12-24
client_functions:
  - FUN_1402d5650
  - FUN_1402ca6c0
  - FUN_1402d5d40
  - FUN_1402d5560
  - FUN_1402d54b0
  - FUN_1402d5b70
  - FUN_1402d5aa0
  - FUN_1402cb440
  - FUN_1402cb820
  - FUN_1402cc040
  - FUN_1402cc710
  - FUN_1402cd310
  - FUN_1402cd410
  - FUN_1402cd600
  - FUN_1402cd6d0
  - FUN_1402cd7b0
  - FUN_1402cd870
  - FUN_1402cd930
  - FUN_1402d1280
  - FUN_1402d7e30
  - FUN_1402e33e0
  - FUN_1402e3710
  - FUN_1402e3ba0
  - FUN_1402e3bc0
  - FUN_1403763a0
  - FUN_140376790
  - FUN_140376f30
  - FUN_1403773f0
  - FUN_140395080
  - FUN_140395240
  - FUN_140395460
  - FUN_1403957d0
---

# Buildings: `.dgn`

A `.dgn` is a building as a map places it: an `.i3` structure and the **dressings** it can wear, sets of props that furnish
it. A placement shows **one** dressing, which its record in the `.area` names; one that names none shows the first.

The layouts and rules are read from the client (disassembly of the functions named). "`[data]`" marks what was counted in the
shipped files: 221 `.dgn` and 765 dressings, and the 1283 `.dgn` and 6454 `.i3` placements of all maps. **PROVISIONAL**
marks the rest. All numbers are little-endian, all strings UTF-16 with a NUL that their count takes in, and every offset
is a `u64` of which 0 is a valid value: it is the count that says whether an array is empty.

## 1. The `.dgn` (`FUN_1402d5650`)

Offsets in the header count from its end, `0x50`.

| Offset | Type | Field |
|---|---|---|
| `0x00` | u32 | signature `0x444E474E`, `NGND` |
| `0x04` | u32 | version, 6 |
| `0x08`, `0x10` | u32, u64 | a GUID as text: count, offset |
| `0x18`, `0x20` | u32, u64 | the building's name |
| `0x28`, `0x30` | u32, u64 | the `.i3`'s path (`Art\Structure\...\Foo.i3`) |
| `0x38`, `0x40` | u32, u64 | the dressings: count, offset of entries of `0x28` bytes |
| `0x48` | u64 | not read by the loader; 0 `[data]` |

A dressing's entry (`FUN_1402ca6c0`; the `.i3` index has a list of the same shape):

| Offset | Type | Field |
|---|---|---|
| `0x00` | u32 | id |
| `0x08`, `0x10` | u32, u64 | name |
| `0x18`, `0x20` | u32, u64 | path of the dressing's file |

Their strings' offsets count from the end of the table, rounded up to 16 bytes.

`[data]` The path is always `<stem>.<id>.dgn` beside the `.dgn`, and every one exists. The client uses the path, not the
rule. The first entry is always id 0, `Default Dressing`. The others are named for a place (`Algoroc:Tremor Ridge`), a use
(`Skullcano_BossRoom`) or a season (`Winterfest`); buildings have 1 to 21, and ids may skip numbers.

## 2. A dressing's file (`FUN_1402d5560`)

It has no signature. Offsets in the header count from its end, `0x30`.

| Offset | Type | Field |
|---|---|---|
| `0x00` | u64 | the dressing's id; not read by the loader |
| `0x08`, `0x10` | u32, u64 | the props: count, offset (0 `[data]`) of entries of `0x80` bytes |
| `0x18`, `0x20` | u32, u64 | the sectors' skies: count, offset of entries of `0x14` bytes |
| `0x28` | u64 | not read by the loader; 0 `[data]` |

A file that cannot be read counts as an empty dressing (`FUN_1402d5aa0`).

### 2.1 A prop (`FUN_1402d54b0`)

Offsets in it count from the end of the props' table.

| Offset | Type | Field | Read by |
|---|---|---|---|
| `0x00` | u32 | id in the dressing, unique and never 0 `[data]`. With the placement's `+0x5C` it makes the prop's world id ([doors-and-barriers.md](doors-and-barriers.md) §2.3) | `FUN_1402cd7b0` |
| `0x04` | u32 | flags, below | `FUN_1402cd870` |
| `0x08`, `0x10` | u32, u64 | the model's path, always an `.m3` `[data]` | `FUN_1402cd310` |
| `0x18` | 8 bytes | 0 `[data]` | |
| `0x20` | f32×4 | tint, red first; 1 is neutral. The neutral `0x7F` of a map prop's colour is 0.996 here: a byte × 2 / 255 (`FUN_1402e3a90`). Alpha is always 1 `[data]` | `FUN_1402cd600` |
| `0x30` | f32 | uniform scale | `FUN_1402cd410` |
| `0x34` | 12 bytes | 0 `[data]` | |
| `0x40` | f32×3 | position | `FUN_1402cd410` |
| `0x4C` | 4 bytes | 0 `[data]` | |
| `0x50` | f32×4 | rotation, a quaternion (x, y, z, w) | `FUN_1402cd410` |
| `0x60`, `0x68` | u32, u64 | the sectors it stands in: count, offset of u32 indices into the `.i3`'s sectors | `FUN_1402cd930` |
| `0x70`, `0x78` | u32, u64 | details: count, offset of 12-byte entries (§4.2) | `FUN_1402cd6d0` |

**Flags** go through the same steps as those of a map's prop (`+0x44` of its record): `FUN_140376790` for the one,
`FUN_140376f30` for the other.

| Bit | Props `[data]` | Meaning |
|---|---|---|
| `0x20` | 7,886 | the camera is not kept out of it: the prop answers no at its vtable `+0x110` (`FUN_14037a110`), which keeps its drawn triangles out of the camera's query (`FUN_140379200`, query bit `0x10`; `spec/rules/camera.md` §7). It does not hide the prop: the real client draws the map's plants that have it (checked in Illium, 2026-12-24) |
| `0x40` | 16,866 | starts without collision |
| `0x80` | 328 | casts no shadow (`area.rs`, `FUN_1403640d0`) |
| `0x100`, `0x200`, `0x400` | 480, 602, 24,283 | copied to the prop's own flags at the same bits; what reads them there was not traced |
| `0x800` | 2,441 | the model's keyed parts: set, every key that is on by default in the model's table is turned on (`+0x2E0`, `FUN_1402f9aa0`); clear, every key is turned off and then those of 61 to 64 that are on by default are turned on (`+0x2E8`, `FUN_1402f9b90`, table at `0x140af1418`). A submesh with a key is drawn only while its key is on (`FUN_1402fd330`). In `Map\Western` the weapons placed as props always have the flag and the collision volumes (`Art\FX\Collision`, key 75) never do, so those are not seen `[data]`; the real client shows none in Luminous Gardens |
| `0x2` | none | copied to the prop's own flags; not traced |

**Rotations** of 3,057 props of 386,573 have a length more than about half a percent off 1 (from 0.7 to 1.7) `[data]`. The client builds
the matrix from the quaternion as it is (`FUN_1401aff00` neither divides nor takes a root), so those are skewed.

**Sectors.** 343,367 props are in one sector, 35,380 in two and the rest in more; none is in no sector `[data]`. When the
building is ready each prop is linked to its sectors (`FUN_140395460`). One in a sector whose flag 1 is set, the open air, is
marked as an outdoor prop (`+0x418`); one in another is put in that sector's list. An index past the last sector (1,198 of
440,167 `[data]`) is skipped. That a prop is then drawn when one of its sectors is seen is **PROVISIONAL**: the pass that
walks the lists was not read.

### 2.2 A sector's sky

| Offset | Type | Field |
|---|---|---|
| `0x00` | u32 | hash of the sector's name (§3) |
| `0x04` | u32 | `WorldSky.tbl` id, 0 for none |
| `0x08` | 12 bytes | 0 `[data]`; not read |

For each of its sectors the building looks its name's hash up here (`FUN_1402cb820`) and gives the sector that sky
(`FUN_1402d1280`), by which the scene's sector finds its sky (`FUN_140391230`). With 0 or no entry it takes the sector's own
from the `.i3`, then the `.i3`'s for all (header `+0x0C`), then 35 (`Sky\Interoir_Test01.sky`). The placement's details can
override it (§4.2, kind 1). `[data]` 3,116 of the 3,172 entries name a sector of the building's `.i3`.

## 3. Names as hashes

Sectors and passes are named by the hash of their names' UTF-16 units, as they are written (`FUN_1402cb820`):

    h = 0;  for each unit c:  h = h × 0xAA7F8EA9 + c        (the low 32 bits)

`Sector_Exterior` is `0x04EC49A9`, `HousingExtravaganza` `0x3B55F8A9`.

## 4. The placement in the `.area`

A `PROp` record of type 3 places a `.dgn`, one of type 1 an `.i3` alone. It has the fields of every prop's record
(`crates/vfs/src/area.rs`): id, group, path, scale, rotation, position, flags, colour and sunlight mean the same. Two more
matter for a building:

| Offset | Type | Field |
|---|---|---|
| `0x60` | u32 | type 3: the id of the dressing to show, `0xFFFFFFFF` for none named (`FUN_1402e3ba0`). It is another thing for other types: type 2's seems to be a sound event's id (**PROVISIONAL**, `FUN_1403963b0`); for type 1 it is not read |
| `0x18` | u32 | offset of its details from the start of the block, 0 for none: a u32 count, then 12-byte entries (`FUN_1402e33e0`) |

There is no seed, and no variant but the dressing and the pass (§4.2). `+0x48`, `+0x58` and `+0x64` are 0 for every structure,
and `+0x4C` for all but 23 `.i3`s `[data]`.

### 4.1 Which dressing is shown

`FUN_140395080` hands the record's `+0x60` to the building (`FUN_1402cb440`), and `FUN_1402cc040` loads one dressing by it:

1. the entry with that id;
2. if there is none, **the first entry**. That is what `0xFFFFFFFF` comes to: such a building shows its default dressing,
   not an empty one.

Never more than one is shown, and the default's props are not added to another's. A `.dgn` without entries has no dressing.

`[data]` Of 1278 placements whose `.dgn` exists, 956 name another dressing than the default, 147 name 0 and 175 none; every id
named is one of the building's. 112 of the 221 default dressings have props, up to 6,848. Five placements name a `.dgn`
that was not shipped.

So the season is not a rule of this code: a map shows `Winterfest` where its record says so, and the names are not looked at.
If a placement's dressing id changes, the building is built anew (`FUN_1403957d0`, `FUN_140377140`). An `.area` record's never
does; whether another source of placements, such as housing, uses this was not traced.

### 4.2 Details

Each is a u32 kind, a u32 key and a u32 value, looked up by kind and key (`FUN_1402e3c50`, `FUN_1402deb60`). A map's prop, a
structure's placement and a dressing's prop all have such a list. A dressing's prop takes its own and the building's
together (`FUN_1403773f0`; which wins where both have a kind and key was not traced).

| Kind | Key | Value |
|---|---|---|
| 0 | a sector's hash, 0 for all of them | the `WorldZone.tbl` id there. Without it a sector has its own from the `.i3`, then the `.i3`'s |
| 1 | a sector's hash | the `WorldSky.tbl` id of the sector, over §2.2's |
| 2 | a sector's hash, 0 for all of them | hash of the name of the `.i3`'s pass to show; without it, the first |
| 3 | a key in the model's materials | a colour to multiply by, `0xAARRGGBB`, each byte × 2 / 255; without it 1 (`FUN_1402d7e30`) |
| 4 | the same | a colour to add, the same way with alpha 1; without it 0 |
| 5 | 0 | the `ModelSequence.tbl` id the model plays, 1118 (`AP_State0_Idle`) without it |
| 6 | the id of a prop in the dressing shown | not known. Its values are in the range of those of `+0x58` of a map prop's record, which is not known either `[data]` |
| 7 | `0xFFFFFFFF` | not known; on 379 dressing props |

Kinds 0 to 2 are read by `FUN_1403957d0`. It reads kind 1 with key 0 too, for all sectors, but only once the scene has them:
whether that shows at a building's first loading was not settled.

**Kind 2 matters to what is drawn.** An `.i3` has named passes, and a placement names one: 431 of the 432 names given are in the
building's `.i3` `[data]`. The passes tend to be named as the dressings are: the Housing Extravaganza's `.i3` has
`Default_Pass`, `HousingExtravaganza` and `Winterfest`, and its placement in `Map\Western` names dressing 1
(`HousingExtravaganza`) and the pass of that name. What a pass changes in the structure belongs to the `.i3`.

## 5. Where the props stand

In the building's frame: a prop's matrix is its own scale, rotation and position, then the building's (`FUN_1402cd410`):

    world = building.position + building.rotation × (building.scale × (prop.position + prop.rotation × (prop.scale × v)))

The building's own is its record's, put through its group's and through that group's, as far as they go (`FUN_1402e3710`).
`[data]` That way all 7737 placements of structures fall within the cells their records give (`+0x3C`), to one cell of 32 units, and so do the 19,304
records of any type whose group is itself in a group; with the first group's transform alone none of those do.

A dressing's prop also takes from the building (`FUN_140376790`) how much of the sun the baked shadows leave it (`+0x54` of
the record), and starts by its own flags, not the building's.

**The `.i3`'s own props come first.** An `.i3` can hold props itself, and the building's list is those of the `.i3`'s first set and
then the dressing's (`FUN_1402cd310`: an index below the set's count is the `.i3`'s). 22 of 413 `.i3` files have any, 437 in
all `[data]`. They are in every dressing. Their layout belongs to the `.i3`.

## 6. Checked against the data

All 221 `.dgn` and 765 dressings parse with `openstar-vfs`, 386,573 props in all, and every string ends where its count says. In
`Art\Structure` alone: 217, 741 and 386,492. 8 of the 4,639 models they name were not shipped.

The Housing Extravaganza at (−3309.1, −904.7, −881.0) in `Map\Western` shows dressing 1. Its 939 props come out at x −3350.0 to
−3253.5, z −922.2 to −823.8 and y −917.5 to −871.9, all within the cells of its record (x −3392 to −3200, z −992 to −768), half
of them within two metres of y −903; the ground there is at −905.25. No picture of the real client was compared.

## 7. In Openstar

`crates/vfs/src/dgn.rs` reads both files, `crates/vfs/src/area.rs` the placement (`Prop::dressing`, `Prop::details`), and
`vfs_ls dgn:<path>` prints a building. Departures and gaps:

- `crates/client/src/structure.rs` draws a building from both files, multiplying matrices as the client does.
  `DressedProp::placed` multiplies quaternions: the same, but for the rotations not of unit length.
- Details of kinds 0, 1 and 3 to 7 are not used yet, nor are the dressings' skies.
- `openstar-nav` takes `0xFFFFFFFF` for no dressing (`area::dressings`), so it misses the default dressings of 175 placements.
