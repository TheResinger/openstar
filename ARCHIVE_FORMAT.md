# WildStar archive format (`.index` / `.archive`)

Findings for building a native loader so Openstar can read the game's packed
client data. Goal: the user drops WildStar's **`Patch`** folder next to the
Openstar exe and the client mounts the archives from there — no installer, no
unpacking step.

**Reference implementation:** [`adarec1994/The-Ham-Sandwich`](https://github.com/adarec1994/The-Ham-Sandwich)
(a C#/Godot WildStar Studio port). The format below is reverse-engineered from
its `Godot/src/WildStar/Archive/*.cs` (`WsArchive`, `WsBlock`, `WsFile`,
`WsDirectory`, `WsFileSystem`) and `Compression/WsLzma.cs`, then **confirmed byte
for byte against the real files** in `D:/WildStar/Patch/`. We are porting the
*format knowledge*, not the code — check that repo's LICENSE before copying any
source.

All multi-byte integers are **little-endian** unless noted. The two 4-byte
signatures are the only big-endian reads (they're FourCCs the tool compares as
big-endian constants, so on disk they look byte-reversed — see below).

---

## 1. Files on disk

Client data is split into `.index` / `.archive` **pairs** that share a basename:

| File | Role |
|------|------|
| `ClientData.index` | directory tree + file metadata (12 MB) |
| `ClientData.archive` | the actual file bytes (**~13 GB**) |
| `ClientDataEN.index` / `.archive` | English locale data |

An `.index` is only mountable if a sibling `.archive` with the same name exists.
In `D:/WildStar/Patch/` that means **`ClientData` and `ClientDataEN`** mount;
`Client64.index` and `Patch.index` have no `.archive` and are ignored. The
reference tool mounts a game dir by recursively globbing `*.index` and keeping
only those with a matching `.archive` (`WsFileSystem.FindIndexFiles`).

Each archive is namespaced by its basename; the tool addresses files as
`ClientData://Art/foo.tex`. For Openstar, mounting every pair found under the
dropped `Patch/` folder (and `Bootstrap/` if present) reproduces the full VFS.

---

## 2. KCAP container (both `.index` and `.archive`)

Both file types share one container format. Header is **556 bytes** = 8 fixed +
a 548-byte body.

| Offset | Size | Field | Notes |
|--------|------|-------|-------|
| `0x000` | 4 | magic | bytes `4B 43 41 50` = **`KCAP`** (read big-endian = `0x4B434150`) |
| `0x004` | 4 | version | `= 1` (only version supported) |
| `0x008` | 548 | header body | mostly unknown; only two fields below are used |
| `0x218` | 8 | **blockTableOffset** | = body offset 528; `u64` file offset of the block table |
| `0x220` | 4 | **blockCount** | = body offset 536; number of block-table entries |

### Block table

At `blockTableOffset`, an array of `blockCount` **16-byte** entries:

| Offset | Size | Field |
|--------|------|-------|
| `+0` | 8 | `offset` (`u64`) — byte offset within *this same file* |
| `+8` | 8 | `size` (`u64`) — length in bytes |

Everything else (directory blocks, descriptor blocks, file payloads, lookup
tables) is just a **block index** into this table. Block `0` is typically empty
(`offset=0, size=0`). Blocks are *not* sorted or contiguous; treat them as a
heap addressed by index.

---

## 3. Index file: the directory tree

### 3.1 AIDX descriptor block

Exactly one block in the `.index` is the index descriptor. Find it by scanning
every block for one whose first 4 bytes are the AIDX signature:

- On disk: bytes `58 44 49 41` = **`XDIA`** (`"AIDX"` stored little-endian; the
  reference reads big-endian and compares to `0x58444941`).

AIDX block layout (first 16 bytes):

| Offset | Size | Field | Observed |
|--------|------|-------|----------|
| `+0` | 4 | signature `XDIA` | |
| `+4` | 4 | version | `1` |
| `+8` | 4 | unknown | `16042` — the **client build number**; loader ignores it |
| `+12` | 4 | **rootBlockIndex** | block index of the root directory block |

### 3.2 Directory block

A directory block (root, and every subdirectory, referenced by block index):

```
+0   u32  directoryCount
+4   u32  fileCount
+8   directoryCount × 8-byte directory records
     then fileCount × 56-byte file records
     then the name heap (to end of block)
```

**Directory record (8 bytes):**

| Offset | Size | Field |
|--------|------|-------|
| `+0` | 4 | `nameOffset` — byte offset into the name heap |
| `+4` | 4 | `childBlockIndex` — block index of that subdirectory's directory block |

**File record (56 bytes):**

| Offset | Size | Field |
|--------|------|-------|
| `+0` | 4 | `nameOffset` |
| `+4` | 4 | `compression` (see §5) |
| `+8` | 8 | `writeTime` — Windows `FILETIME` (0 ⇒ unknown) |
| `+16` | 8 | `uncompressedSize` |
| `+24` | 8 | `compressedSize` |
| `+32` | 20 | **SHA-1 hash** of the file content — the key into the archive |
| `+52` | 4 | unknown / padding (reference reads only the first 52 bytes) |

**Name heap:** starts at `8 + directoryCount*8 + fileCount*56`; NUL-terminated
UTF-8 strings. `nameOffset` is relative to the start of the heap. The tool sorts
dirs/files case-insensitively and matches names case-insensitively.

The tree is lazy: a directory block names its children and their block indices,
and you parse each child block only when descended into.

---

## 4. Archive file: locating file bytes

The `.archive` is the same KCAP container with its own block table. File bytes
are keyed by the SHA-1 from the index's file record, via an AARC lookup table.

### 4.1 AARC descriptor block

Scan the `.archive` blocks for one starting with the AARC signature:

- On disk: bytes `43 52 41 41` = **`CRAA`** (`"AARC"` little-endian; compared
  big-endian as `0x43524141`).

| Offset | Size | Field |
|--------|------|-------|
| `+0` | 4 | signature `CRAA` |
| `+4` | 4 | version — observed `2` (unused by the loader) |
| `+8` | 4 | `entryCount` |
| `+12` | 4 | `tableBlockIndex` — block index holding the entry table |

### 4.2 AARC entry table

Block `tableBlockIndex` holds `entryCount` **32-byte** entries:

| Offset | Size | Field |
|--------|------|-------|
| `+0` | 4 | `dataBlockIndex` — block index (in the `.archive` block table) of the payload |
| `+4` | 20 | SHA-1 hash (matches a file record's hash) |
| `+24` | 8 | unknown (reference reads only the first 24 bytes) |

Build a `map[SHA1] → dataBlockIndex`.

### 4.3 Read path

```
file record  →  SHA-1 hash
             →  AARC map  →  dataBlockIndex
             →  archive block table[dataBlockIndex] → (offset, size)
             →  read `size` raw bytes at `offset` in the .archive
             →  decompress (§5) to `uncompressedSize`
```

Files are deduplicated by content hash: identical files share one archive block.

---

## 5. Compression

`compression` field (`WsCompression`):

| Value | Meaning |
|-------|---------|
| `1` | Uncompressed — raw bytes are the file |
| `3` | **ZLib** — zlib-wrapped DEFLATE; inflate to `uncompressedSize` |
| `5` | **LZMA** — see below |

**LZMA is a raw stream:** `[5-byte props][compressed data]`, with **no** 8-byte
uncompressed-size field (the size comes from the index record). Feed the props +
stream to an LZMA decoder and decode exactly `uncompressedSize` bytes. The
reference also clamps the dictionary-size dword inside the props down to the
output window when it's larger (`WsLzma.Decode`).

Heuristic fallback: if the enum is neither ZLib nor LZMA but the raw bytes start
with `0x5D` (the canonical LZMA props byte `lc=3,lp=0,pb=2`), treat it as LZMA.

Rust crates: `flate2` (zlib) and `lzma-rs`/`xz2` raw-LZMA mode, or a hand-rolled
LZMA1 decoder, cover both.

---

## 6. Verified facts (from the real files)

- `D:/WildStar/Patch/ClientData.{index,archive}` both begin `4B 43 41 50`
  (`KCAP`), version `1`.
- `ClientData.index`: `blockTableOffset = 0xBBA020`, `blockCount = 8680`.
- AIDX block = block **#2** (`XDIA 01000000 AA3E0000 01000000`): version 1,
  unknown = `0x3EAA` = **16042** (build), **rootBlockIndex = 1**.
- `ClientData.archive` is **13,112,843,208 bytes** (~12.2 GiB) — the loader must
  be 64-bit-offset throughout and memory-map / stream, never read it whole.
  `blockTableOffset = 0x13778D850`, `blockCount = 115006`.
- `ClientData.archive` AARC block = block **#1** (`CRAA`): version `2`,
  **115,003 file entries**, `tableBlockIndex = 2`; first entry maps
  SHA-1 `16202fef…05783` → data block 3.

---

## 7. Implementation plan for Openstar

Add a crate, e.g. `openstar-vfs` (or a module under an existing data crate):

1. **KCAP reader** — parse header, read the block table (`Vec<Block{offset,size}>`).
2. **Index** — find the AIDX block, read `rootBlockIndex`, lazily parse directory
   blocks into a tree (`Dir{ subdirs, files }`, `File{ name, compression,
   sizes, sha1 }`).
3. **Archive** — find the AARC block, build `HashMap<[u8;20], u32>`; keep the
   `.archive` open as a seekable/`mmap` handle.
4. **Read** — `read(path) -> Vec<u8>`: resolve path in the tree → hash → AARC →
   data block → slice → decompress. Add a `read_prefix(path, n)` for cheap peeks.
5. **VFS mount** — `mount(dir)`: glob `*.index` with sibling `.archive`, open
   each, expose a namespaced lookup (`ClientData://...`) plus a merged view.
   Point it at `./Patch` (relative to the exe) by default, with the existing
   config able to override the path.
6. **Milestone 1 target:** mount `Patch/`, list the tree, and extract one known
   small file (e.g. a `.tbl`) correctly for each of the three compression modes.

This is read-only; no writing/repacking is needed for the client.
