# Openstar — reverse-engineering notes & architecture

Reimplementation of the WildStar client (`Client64/WildStar64.exe`) as a Rust +
Vulkan application. This file records what has been recovered from the shipped
binary and how the Rust project maps onto it.

## Target binary

| Fact | Value |
|------|-------|
| File | `Client64/WildStar64.exe` |
| SHA-256 | `231bb2bb3fc6c37f3e8a43a0ba965cc3645287bbc6ccad83d073a495c396b3e5` |
| Format | PE, x86-64, image base `0x140000000` |
| Procedures (Ghidra) | 25,348 |
| Defined strings | 45,038 |
| Build | Release, symbols stripped (C++ class names survive only inside embedded debug/log strings) |

Evidence was produced with **REA** driving **Ghidra 12.2**. Pseudocode quoted in
this repo is decompiler output, not original source.

## Subsystems (from the import table + strings + decompilation)

| Subsystem | In the binary | Openstar plan |
|-----------|---------------|---------------|
| Rendering | **DirectX** (`d3dx11_43.dll`, `d3dx9_43.dll`) | **Port to Vulkan** (`ash`) |
| Video | `bink2w64.dll` (Bink) | not implemented |
| Game transport | **WS2_32** raw TCP, class `CNetworkDriverIOCompletion` (IOCP/overlapped) | `openstar-net` (blocking I/O thread per connection) |
| Platform / auth | **STS** = NCSoft Platform (`CNpStsConnectionManager`, `IStsUniTxn`), over **WinHTTP**; `StsConnLib64.MT.dll` | `openstar-net::sts`, implemented (below) |
| Crypto | statically linked (only `WINTRUST` imported — Authenticode) → custom packet crypto | `openstar-protocol`: `PacketCrypt`, SRP6, RC4, implemented (below) |
| Platform integration | `steam_api64.dll` | out of scope |

### Game transport — confirmed facts

Decompiled from the `0x14033xxxx` region:

- `CNetworkDriverIOCompletion::CreateSocket` (`FUN_14033bb50`):
  `WSASocketW(AF_INET=2, SOCK_STREAM=1, IPPROTO_TCP=6, …)`, then
  `setsockopt(SO_SNDBUF)` and **`setsockopt(TCP_NODELAY = 1)`**.
  → The transport is plain TCP with Nagle disabled; messages are framed by the
  application layer. `openstar-net` mirrors this (`set_nodelay(true)`).
- `CNetworkDriverIOCompletion::ListenSocket` (`FUN_14033bde0`) and a
  connect/endpoint path (`FUN_14033bc50`) both allocate a **0x218-byte**
  connection object (vtable `PTR_FUN_140b64a88`) with a state field at **+0x118**
  (`2` = connecting / listen, `4` = established, `5` = error) and register it with
  an IOCP via `CreateIoCompletionPort`.
  → `openstar_net::Status` maps onto this state field.
- The binary ships **both client and server** network drivers (shared netcode).

### Auth / platform — confirmed facts

- `StsConnLib64.MT.dll` exports exactly three functions:
  `InitializeStsConnLib`, `CreateStsConn`, `FinalizeStsConnLib`.
- STS messages are carried over HTTP (WinHTTP); the client guards against getting
  HTML where an STS message is expected (`"HTML received when STS message
  expected"`), and against oversized frames (`"STS Message: Protocol/command is
  too long (size = %d)"`).
- Config keys `authServer` / `ncClientAuthServer`; realm handling via
  `GetRealmList`, `RealmListChanged`, `TransferDestinationRealmList`.
- **No IP addresses are hard-coded** in the string table — the server host comes
  from configuration. Pointing Openstar at `192.168.1.11` is therefore a config
  value (`config/client.toml`), not a binary patch.

## Send/receive path decompiled — the header is NOT in the socket layer

Tracing `WSASend`/`WSARecv` out of `CNetworkDriverIOCompletion`:

- **Send** (`FUN_14033c7e0`, the `WSASend` wrapper): gathers up to **16** queued
  buffers into a `WSABUF[]` and sends them. Each buffer's length is computed as
  `*(buf+0x20) - *(buf+0x10)` (write-pos − read-pos). It writes **no length and
  no opcode** — it ships whatever bytes are already in the buffers. The
  connection's public `Send` (`FUN_14033cb10`) just appends a finished buffer to
  the outgoing list at `conn+0x180` and flushes. `Send` lives in a **secondary
  "sender" interface vtable at `0x140b64a50`** (separate from the IOCP vtable at
  `0x140b64a88`).
- **Receive** (`FUN_14033bf90` posts `WSARecv` into a ring buffer at `conn+0x140`);
  the completion handler just advances the buffer — it does not parse framing.

**Conclusion: the game TCP connection is an opaque byte stream. The packet
header is a property of the message-serialization layer above the socket, not of
the transport.** This corrects the earlier assumption that the framing could be
read off the `WSASend` call.

### The real framing layer: `PackMessageIntoStream`

Recovered from the serializer's own diagnostic strings (`.rdata` ~`0x140af1…`):

- `"PackMessageIntoStream -- Serialized Msg <%d, %S> EXCEEDS its maximum network
  packet size(%u>%u), break it up"` — messages carry an **id/opcode** (`%d`) and
  a **name** (`%S`); when a serialized message exceeds the max packet size it is
  **fragmented** ("break it up") across packets.
- `"Written message size does not match calculated message size, message '%s',
  (end-start)=%d, msgSize=%d"` — the serializer computes a **message size** and
  writes it into the stream, then asserts the written span matches.
- Receive-side bound checks: `"(->%s)[%d] Malformed Packet: bad Message size:
  [%u>%u]"` and `"Message size approaching failure size: [%u-->%u]"`.

So the on-the-wire model is a **stream of framed records with fragmentation above
a max packet size**, serialized by a bit/byte-stream writer. The exact field
widths come from the frame writer itself (below).

## Framing — CONFIRMED (`spec/protocol/_MACHINERY.md` section 3)

The frame writer `FUN_1403355e0` and the receive path give the wire format, and
the test server's traffic matches it:

- **6-byte frame header: `[u32 size (LE)][u16 opcode (LE)]`**, then payload.
- `size` **includes the whole header**: `size = 6 + payload_len`, so
  `payload_len = size - 6`. (The client reads the 4-byte `size`, then reads
  `size - 4` more bytes = opcode + payload.)
- **Handshake direction:** on TCP connect the **server sends `ServerHello`
  (0x0003) first**, a bit-packed greeting
  ([`spec/protocol/0x0003-ServerHello.md`](spec/protocol/0x0003-ServerHello.md)):
  `build` u32 = 16042, `realm_id` u32, unread fields (one of them 5 bits wide),
  `message_table_hash` u32 = 0x097998A0. The client checks only `build` and the
  hash, then replies with its hello.
- **Ports:** Auth/STS `6600` and **Realm `23115`** (the test server's, set in
  `config/client.toml`). The world is entered on the realm connection after
  0x00AD (`spec/protocol/_MACHINERY.md` section 5).
- **Key opcodes** (the client's message registry `FUN_14006c290`; one spec file
  each in `spec/protocol/`): `ServerHello 0x0003`, **`ClientHelloAuth 0x0592`**
  ([LoginRequest](spec/protocol/0x0592-LoginRequest.md)), `ClientHelloRealm
  0x058F` ([SessionAuth](spec/protocol/0x058F-SessionAuth.md)),
  `ServerAuthAccepted 0x0591`, `ServerAuthDenied 0x063D`, `ServerRealmInfo
  0x03DB`, `ServerRealmMessages 0x0763`, `Ping 0x0000` / `Pong 0x0001` (bare,
  [`_TRANSPORT-PING.md`](spec/protocol/_TRANSPORT-PING.md)), encrypted wrappers
  `ServerAuthEncrypted 0x0076` / `ServerRealmEncrypted 0x03DC` /
  `ClientEncrypted 0x0244`. (Earlier guesses of `0x0004/0x0005/0x0006` were
  wrong; the realm and auth accept/deny share one opcode each.) The names here
  are the ones `openstar-protocol` uses; the spec files name some of them
  differently.

The framing, envelopes, cipher, connection-state router and every message body
come from `openstar-wire` (generated from `spec/protocol`), which
`openstar-protocol` re-exports as `wire`; `openstar-net` (`conn.rs`) seals and
opens every frame through it and hands each S2C message to the client as a
typed `AnyMessage`. The hand-written codec this section used to describe is
gone. The spec's message names (`LoginRequest`, `SessionAuth`,
`RealmRedirect`, `WorldEntryPrepare`, …) are the ones in the code now.

> **Opcode roadmap:** every client→server opcode in the spec index
> ([`spec/INDEX-opcodes.tsv`](spec/INDEX-opcodes.tsv), direction `C2S` or
> `BOTH`) is listed in [`SERVER_OPCODES_TODO.md`](SERVER_OPCODES_TODO.md),
> grouped by topic, with the implemented ones checked off. Regenerate it with
> `python tools/gen_server_opcodes.py SERVER_OPCODES_TODO.md`.

## Encryption & realm hello — IMPLEMENTED

From the client's codecs (`spec/protocol/_MACHINERY.md` section 2,
[`_CIPHER.md`](spec/protocol/_CIPHER.md)) and checked against the test server:

- **Bit-packed stream** (`wire::bits`): a continuous LSB-first bit stream,
  no byte alignment between fields; LE integers; wide strings are `1-bit
  extended + 7/15-bit length + UTF-16LE`. Only end-of-packet flushes a partial
  byte.
- **`FrameCipher`** (`wire::cipher`): a 16-entry table and an IV from a 64-bit
  seed; each frame is transformed independently from byte 4 (the size word
  stays clear). The startup seed is `0xd283f5b34a8dc685`; a realm connection
  rekeys from the session GUID right after sending 0x058F. The hand-written
  `PacketCrypt` it replaced produced the same bytes (checked before removal).
- **Envelopes** (`wire::envelope`): C2S `0x0244{m}` before the world and
  `0x0244{0x038C{selector, m}}` in it; S2C `0x0076{m}` on the login connection
  and `0x03DC{m}` on a realm connection, the hello included there. Transport
  ids 0-2 are bare.
- **0x0592 LoginRequest** goes out in 0x0244 under the startup cipher
  ([`0x0592-LoginRequest.md`](spec/protocol/0x0592-LoginRequest.md)):
  `guid_a` is the STS `UserId`, `guid_b` the game token, the hardware blocks
  are empty, and `unknown_8` is still the constant `0x1588` (**PROVISIONAL**:
  the spec calls it a file-digest accumulator). The server replies with 0x0591
  LoginFlag and 0x03DB RealmRedirect, or 0x063D LoginFailure.

On connecting, the realm server sends its `ServerHello` before any
credentials. `openstar-net` then performs the full STS login (below), sends the
real `ClientHelloAuth`, and decrypts the server's replies.

## STS auth — IMPLEMENTED (the full login path)

The real login is a two-connection flow, now implemented end-to-end:

1. **STS auth** (`net::sts`, TCP to port 6600): an HTTP-like `STS/1.0` line
   protocol. `/Sts/Connect` (no reply) → `/Auth/LoginStart` (returns SRP6 `salt`
   + `B`) → client computes SRP6 → `/Auth/KeyData` (sends `A` + `M1`; a 200 proves
   the password). **Both sides switch to RC4** keyed by the SRP6 session key
   right after the KeyData reply → `/Auth/LoginFinish` → `/Auth/RequestGameToken`
   returns a GUID `<Token>`. Its 16 bytes (.NET `Guid.ToByteArray` order) are the
   game token. 2-step-verification accounts (`<AuthType>5</AuthType>`) are
   detected and reported (not yet driven). Error codes are mapped (3002 bad
   credentials, 3320 email unverified, 3023 suspended).
   [`spec/protocol/_STS.md`](spec/protocol/_STS.md) has the client side
   (`StsConnLib64.MT.dll`).
2. **SRP6** (`protocol::srp6`): WildStar's variant — 1024-bit `N`, `g=2`,
   SHA-256, little-endian operands padded to 4-byte boundaries, some digests
   reversed in 4-byte chunks, session key via RFC-2945 `SHA_Interleave`. The
   client's computation is in `_STS.md` ("SRP computation checkpoint"), with a
   test vector in `spec/protocol/_STS-SRP-vector.txt`; logging in to the test
   server verifies it end to end.
3. **RC4** (`protocol::rc4`): standard ARC4 (RFC-6229 vector tested); the STS
   stream cipher after key exchange.
4. The resulting token feeds `ClientHelloAuth` on the realm connection, so a
   valid account authenticates all the way to `ServerAuthAccepted`.

## World connection & character select — IMPLEMENTED

After the realm server accepts `ClientHelloAuth`, it sends (encrypted)
`ServerAuthAccepted` + `ServerRealmInfo` (0x03DB). `ServerRealmInfo` carries the
world server address/port, the account id, and a **session key**. `openstar-net`
then:

1. Connects to the world server (port 24000; it reuses the configured host and
   the advertised port — on a LAN the advertised address is often loopback).
2. Reads the realm `ServerHello` — wrapped in 0x03DC under the startup
   cipher.
3. Sends 0x058F SessionAuth in 0x0244 under the startup cipher:
   `realm_token`, the session GUID, `u64 0`, the account name, `3`; then
   rekeys to the session cipher.
4. Sends 0x07E0 CharacterListRequest.
5. Parses `ServerCharacterList` (0x0117) — a dense bit-packed structure — into a
   full `CharacterSummary`: id, name, sex/race/class, faction, level, the two
   `ItemVisual` lists (appearance then gear: slot/display/colour/dye),
   world/zone/realm, spawn position + yaw/pitch, path, locked/rename flags,
   customization `(label, value)` pairs and body-bone sliders. The summary fields
   drive the list; the visuals + customization are retained for the forthcoming
   3D character preview.
6. The client shows the **character-select screen** over the 3D backdrop.
   World 1559 "CharacterSelectionLighting" is the map WildStar uses for both
   login and character select. The UI is the game's own `Character` and
   `CharacterSelection` addons (`crates/client/src/lua_host.rs`), with a
   stand-in `CharacterScreenLib` (`charscreen.rs`). The selected character
   stands on the stage in 3D, built from its costume
   (`CHARACTER_CUSTOMIZATION.md`). Entering the world sends
   `ClientCharacterSelect` (0x07DD, `character_id u64`, encrypted). Create,
   delete and rename are not implemented. Dev hook:
   `OPENSTAR_FAKE_CHARACTERS=1` seeds a sample roster to work on the screen
   offline.
7. The server replies with 0x00AD WorldEntryPrepare, which moves the
   connection into the world state. The client answers 0x00F2 WorldLoaded
   (15-bit `zone_id`, sent as 0 and at once; the real client waits for its
   assets and 0x00F1, **PROVISIONAL**); the server then spawns the player and
   sends 0x0061 WorldEntered. The client loads and draws the world and the
   player walks in it (`WORLD_LOADING.md`). Every other message the server
   sends arrives typed as `NetEvent::Message`. Transport pings go out every
   500 ms once the previous one was answered (`_TRANSPORT-PING.md`).

## Still to reconstruct

1. **Entities**: decode the entity packets around `ServerChangeWorld`
   (`ServerEntityCreate`, stats, movement of other units, ...) and draw the
   other players and creatures. The world itself, the player and its
   movement are done (`WORLD_LOADING.md`).
2. **Gameplay messages**: most of the 278 client→server opcodes
   (`SERVER_OPCODES_TODO.md`), and the in-game native Lua libraries the
   addons need (`LUA_API.md`).
3. **Character create, delete and rename**, and realm selection
   (`RealmSelectScreenLib`).
4. **2-step verification** keypad (`<AuthType>5</AuthType>` →
   `/Auth/VerifySecondaryAuth`), for accounts that have it enabled.

## Rust workspace

```
openstar/
  config/client.toml        server host, realm + STS ports, data_path
                            (the game's Patch folder; default ./Patch)
  crates/wire               generated wire codec (frames, envelopes, cipher,
                            router, every message)
  crates/protocol           re-exports wire; pregame views, command helpers,
                            SRP6, RC4 (no I/O)
  crates/net                STS auth, realm and world connections
                            examples/handshake.rs: headless probe
  crates/vfs                archives, .tex, .m3, .tbl, .area, .sky
                            examples/vfs_ls.rs: list / extract / inspect
  crates/ui                 the game's window system (forms, layout, sprites)
  crates/lua                the addon scripting host and its Lua API
  crates/client             the `openstar` binary: Vulkan renderer, PreGame
                            scenes, world streaming, collision, headless client
```

The per-file breakdown is in `AGENTS.md` ("Workspace layout").

## Client data & textures

`crates/vfs` mounts the game's `.index`/`.archive` pairs (KCAP container; full
format in `ARCHIVE_FORMAT.md`), decodes `.tex` images, and parses `.m3` models.
`.tex` is a `GFX`-signed container (v3, 112-byte header) with two storage modes:
**0** = raw (BGRA8888, 16-bit, L8, DXT1/3/5 — decoded in `vfs::tex`) and **1** =
a bespoke JPEG-like DCT codec (Huffman + zig-zag + 8×8 IDCT + YCoCg, three pixel
modes — decoded in `vfs::tex_dct`). UI art is mostly mode 0; nearly all in-world
model colour/normal maps are mode 1. Both are verified against the real files:
`UI_CRB_LoginScreen.tex` (1920×1080 DXT1), `UI_Login_Logo.tex` (627×203
BGRA8888), the login frame atlas page `UI_CRB_Login_0_0.tex` (476×356 DXT5), and
the mode-1 `PRP_Planet_Nexus_000_Color.tex` (1024×1024, decodes to the Nexus
surface map). `.m3` models are parsed by `vfs::m3` (geometry, submeshes, and
material→texture links), verified by rasterizing `PRP_Planet_Nexus_000.m3` (the
login planet) to the expected ringed sphere. Each `Vertex` also carries its skin
— up to four bone indices (vertex slot 4, resolved through the bone map at slot
`0x1B0`) and weights (slot 5, `byte/255`) — and each `Bone` carries its flags,
scale/translation/rotation tracks, and bind / **inverse-bind** matrices (4×4,
column-major: translation at linear `[12,13,14]`) plus bind position. A posed
skinning matrix is `bone_world(pose) · inverse_bind`; in bind pose that is the
identity, so a character renders undeformed without any skinning. This is the
data the forthcoming GPU vertex skinning (for 3D character preview) needs;
validated against `Mount_Creature_Horse.m3` (83 bones, 48 438/48 438 verts
skinned). The `vfs_ls` example's `m3:` preview prints a skeleton/skin summary.

At startup the client mounts `data_path` (default: `Patch` next to the exe) and
decodes the login art: the WildStar **logo** (`UI_Login_Logo.tex`) and the
holographic **login frame panel** (`TexPieces/UI_CRB_Login_0_0.tex`, the real
`UI_Login_Frame` sprite). The credential form is laid over the frame panel, with
the logo near the top. If no data folder is present it falls back to a plain
panel and still runs. (`.tex` pieces named `<atlas>_<x>_<y>` are atlas *pages*;
full sprite-rect composition — e.g. the button states in `UI_CRB_Login_474_0` —
is a later step.)

**The 3D login scene** (`crates/client/src/scene.rs`) renders behind the UI: the
real-time Nexus planet, the same scene the shipped client shows at login
(`SetMap(1559)` + an animated camera). It is the first slice of the world
renderer. Vulkan 1.3 dynamic rendering composes it with egui — a depth-tested
colour+depth pass draws the planet, then egui loads the same colour image on top.
The model comes from `vfs::m3`; its submeshes are grouped by material blend into
three pipelines — opaque base (writes depth), then alpha (clouds) and additive
(city lights, atmosphere glow) shells (depth-tested, no depth write). Behind it,
the login **skybox** (`vfs::sky` parses the `.sky`; its models are M3s loaded the
same way) draws first, unlit and camera-centred through a rotation-only view, so
star domes and nebulae read as an infinitely distant backdrop (three matching
depth-less pipelines). Celestial sprites (the sun — sky model `kind & 0x1`) are
**billboarded**: a per-frame model-view keeps the sprite's anchor in view space
but screen-aligns its quad so it always faces the camera. Each sky model is
**placed** by its per-model time-of-day track (`vfs::sky` reads the direction +
tint keyed by second-of-day): sampled at the scripts' 06:00, the
direction becomes a rotation-only transform (no translation, matching the
reference) and the tint multiplies into the material — so a black-tinted layer
drops out and the Halon Ring nebula lands where it belongs. A non-billboard
shell is skipped only if an *indexed* vertex sits on the sky origin (unreferenced
padding verts are ignored). The scene itself, the camera and the time of day
now follow the PreGame scripts: see the next section. Shaders are authored in WGSL (`scene.wgsl`) and
compiled to SPIR-V at startup with `naga`, so the build needs no external shader
toolchain. Setting `OPENSTAR_CAPTURE=<file.ppm>` (optionally
`OPENSTAR_CAPTURE_FRAME=<n>`) renders that frame to a PPM and exits — a headless
way to verify the renderer; `OPENSTAR_SCENE_ONLY=1` hides the UI for debugging.

**Frames in flight.** The renderer records up to two frames ahead of the GPU
(`scene::FRAMES_IN_FLIGHT`): each frame slot has its own command buffer, fence
and acquire semaphore, and each swapchain image its own present semaphore.
Everything the CPU rewrites per frame keeps one copy per slot, bound with a
dynamic offset: skin matrices (set 1), the constants of meshes with animated
texture rows (set 2), and the scene lighting and item matrices (set 3); the
UI renderer keeps a vertex buffer per slot. The shared targets (depth, the
post-process chain, the environment cube) are ordered after the previous
frame by their barriers. Changes that free or replace GPU resources wait for
both fences first (`GfxContext::scene_idle`). Not from the client: its own
frame pacing is not traced.

### Layered M3 materials

Props, the pedestal and the alarm lights are drawn through a layered path
(`scene.rs` `MaterialUniform`, `scene.wgsl` `layered`) that follows the client's
forward `ModelPS` shader. Characters keep the single-texture path; sky models
use the layered path too (see *Sky dome and sky models* below). The
evidence is the decompiled client plus the shader archives
`ModelPS.ps_4_0.sho` / `ModelVS.vs_4_0.sho` (STGT v3: the entry table at 0x50
holds (u64 size, u64 offset) pairs relative to the first DXBC; they disassemble
with D3DCompiler_47 `D3DDisassemble`).

- **Texture slots.** t0..t3 are layers 0..3's colour maps (`texture_a`), and
  t4..t7 are their normal/mask maps (`texture_b`).
  - Normal maps (`.tex` pixel mode 1) are sampled raw. `ModelPS` reads
    `t4.yzxw`, rebuilds the normal from A (x) and G (y) as
    `xy·2 − 1, z = sqrt(1 − x² − y²)` (shader 1465), and reads R and B as
    the mask channels the selectors dot with. `tex::decode` used to repack
    them into an RGB normal, which overwrote R and B. That inverted the
    char-select room's traces: its opacity is `0.2·(1 − R)`, and R is the
    inverted trace mask. The permutation bits are
  `0x80 << i` and `0x80 << (i + 4)`. Empty slots get `Art\Dev\BLANK_Color.tex`
  (4×4 white) and `Art\Dev\BLANK_Normal.tex` (64×64, stored 0/128/255/128)
  (`FUN_140725700`). The draw's own fallbacks (renderer +0x860/+0x868) are
  **PROVISIONAL**ly taken to be the same.
- **Layer constants (cb1, 0x1E0 bytes, `FUN_1403283c0`):**
  - Registers 0..19: channel c, layer i at `[4c + i]`. Channels: 0 height,
    1 opacity, 2 gloss, 3 glow, 4 shader.
  - Each register is a selector vector dotted with the sample vector
    (colour.a, mask.b, mask.r, 1).
  - 20..23: per-layer glow colour.
  - 24: `max(height scale, 0)`.
  - 25: `height offset + 0.001`.
  - 26/27: parallax values.
  - 28.zw: near fade; 29.xy: soft-particle fade; 29.zw: facing fade.
- **Selectors** (`DAT_140dc0e20`, built in `FUN_1403282e0`): source 0..6 →
  (0,0,0,1), (1,0,0,0), (−1,0,0,1), (0,1,0,0), (0,−1,0,1), (0,0,1,0),
  (0,0,−1,1). A constant source (0), or a non-zero gate, scales the selector by
  the channel's animated value. Otherwise the selector stands alone
  (`m3::MaterialLayer::channel_selector`).
- **Per-layer state** is evaluated in `FUN_140300fd0`; empty tracks keep the
  initial values from `FUN_1402f39e0`:
  - channel defaults: height 1, opacity 1, gloss 1, glow 0, shader 0
  - height scale 1, height offset 0
  - glow colour (1,1,1,1)
- **Permutation key.** The pixel-shader key comes from `FUN_14030e690`:
  `family · 128 + L0 · 16 + L1 · 8 + L2 · 4 + L3 · 2`, plus 1 when the
  instance material record `+0x50` is set (a variant with a 3D LUT in t14,
  added in `FUN_1403283c0`; not handled).
  - `family` = `DAT_140b64088[material +0x10]`, the table
    `[0,1,2,3,4,5,6,6,7,7,8,8]` (`m3::Material::combine` /
    `combine_family`).
  - `Li` is set when layer i has any non-zero channel source. L1 counts only
    in families above 0, L2 and L3 only above 5
    (`m3::Material::layer_reads_textures`). Where a layer's bit is clear its
    channels use only their constant term (the selector's `.w`); the shader
    doesn't sample them.
  - The draw item's key (item `+0x58`, `FUN_140310f70`) is `0xD80 +` that
    value `+` a pass offset: `+0x2400` deferred opaque, `+0x5A00` deferred
    translucency (blend 2), and `+0x9000`/`0xA200`/`0xB400`/`0xC600` for the
    forward pass (chosen in `FUN_1403283c0` from instance `+0x524` and
    flags). Keys span 13 groups of 0x1200.
  - `ModelPS.ps_4_0.sho` maps keys to shaders through a u32 table at file
    offset `0x4EEC3D0` (`0xEA00` entries; header offsets are relative to
    0x50). The forward families' base shaders are at `0x9D80 + F · 0x80`.
  - The vertex-side key (`FUN_14030e510`) is a different value: vertex class
    7/8/9 (16/32/48-byte GPU vertex, `FUN_14030dbb0`) and submesh `+0x14`. It
    doesn't select the combine.
  - **Verified with Frida** (2026-12-11, real client at the login screen):
    the sky and planet draw items carry keys 0xD80/0xD90 (family 0), 0xF80
    (4) and 0x1090..0x109E (6), matching the materials' `+0x10` and layer
    sources. The base 0xD80 was constant across the capture.
- **Forward combine by family** (`scene.wgsl` `layered`; c = layer colour,
  op = layer opacity; output opacity is layer 0's unless noted):
  - 0: layer 0 alone.
  - 1, 2: layer 1 over layer 0 by `t = v5.w · op1 · height0`.
  - 3: additive, `c0 + op1 · c1`.
  - 4: multiply detail, `c0 · lerp(1, c1, op1)`.
  - 5: overlay detail, `c0 · (1 + op1 · (2 · c1 − 1))`.
  - 6: four layers by normalised squared weights
    `w = h² / Σh²`, `h_i = (height_i · scale_i + offset_i) · v5_i` over
    xyzw; opacity `Σ w · op`.
  - 7, 8: three base layers the same way (v5.xyz), then layer 3 over them by
    `(Σ w · height) · v5.w · op3`; opacity `Σ w · op` of the base.
  - Per layer, diffuse = `A.rgb · (1 − glow)` and emissive =
    `A.rgb · glow · glowColour`.
  - Output rgb = `diffuse · lighting · vcol + emissive`; opacity × vertex
    alpha.
  - Families 1–8 were read from the permutations with no layer bits beyond
    those listed; the shaders also do parallax (v10, cb1[26/27]), which we
    skip, and normal mapping, which we do for family 0 only.
  - **Normal mapping** (family 0: deferred shader 1465, forward 10021):
    `N' = normalize(x·T + y·B + sqrt(1 − min(x² + y², 1))·N)` with
    x = 2A − 1 and y = 2G − 1 of layer 0's normal map (t4). T and B come
    from M3 vertex slots 1 and 3, octahedron-packed like the normal and
    skinned like it (`ModelVS` vs112, o8/o9). **PROVISIONAL**: slot 1 = T
    and slot 3 = B is not traced through the client's vertex repack; the other families' permutations are not read
    for this.
- **Vertex streams.** Slot 6 is colour; `ModelVS` multiplies it by (2,2,2,1),
  so 128 is neutral. Slot 7 holds the layer weights (`v5`).
  - **Byte order.** The client binds every 4-byte vertex element as
    `B8G8R8A8_UNORM`. Its input layouts are built in `FUN_140276670` from the
    declarations at `PTR_DAT_140c38350` (counts at `DAT_140ae5d90`, records of
    semantic, format, slot and class). Vertex class 9's 11 elements are
    POSITION `R32G32B32_FLOAT`; COLOR2–4, BLENDINDICES, BLENDWEIGHT, COLOR0 and
    COLOR1 in format 0; TEXCOORD0/1 `R16G16_FLOAT`; and an instanced R32.
    Format 0 of the DXGI table at `0x140ae7d28` is 0x57, `B8G8R8A8_UNORM`.
  - So the shader's x is the field's byte 2 and z its byte 0, for the colour
    and for `v5`. `m3::read_bgra4` returns `[b2, b1, b0, b3]`.
  - That the client's repacked GPU vertex keeps these bytes unchanged is
    **PROVISIONAL**. Read the other way round, the login plasma domes' and
    nebula's textured layers got no weight and never showed.
- **Blend states** (material blend u16 → src/dst):
  - 3: ONE/ONE
  - 4: SRC_ALPHA/ONE
  - 5: DEST_COLOR/ZERO
  - 6: DEST_COLOR/SRC_COLOR
  - 10: ONE/INV_SRC_COLOR
  - default (2): SRC_ALPHA/INV_SRC_ALPHA
  - cb2[0].w is 1 for blends below 3 and 0 for blends 3..6, which the client
    premultiplies by opacity itself.
  - The output colour is `lerp(cb2[0].xyz, rgb, opacity)`
    (`FUN_1403283c0`; ModelPS `mad o0.xyz, r0.w, rgb − cb2[0], cb2[0]`).
    cb2[0].xyz is the neutral colour of the blend:
    - black (`DAT_140c79700`) below blend 5;
    - white for blend 5 (`DAT_140c79710`, filled with 1.0 by the static
      initialiser `FUN_1401a3470`);
    - 0.5 for blend 6.
  - A clear modulating surface therefore leaves the scene unchanged. We draw
    blends 5 and 6 through one DEST_COLOR/SRC_COLOR pipeline: blend 6 outputs
    `lerp(0.5, rgb, op)`, and blend 5 outputs `lerp(1, rgb, op) / 2`.
  - They used to draw as alpha-over. The Deradune plasma dome (blend 6) was
    then a grey-pink cloud across the right of the login sky.
  - Blend 10 takes the default branch (black, w 1).
  - The sort priority (`FUN_14032ac20`) is 0/1→0, 2→1, 3/4→4, 5/6→2, 8..11→3,
    12→4.
- **Material flags.** 0x4000 enables a near fade `sat(depth · 0.2)` and a
  facing fade `sat(|V·N| · 3.333)` (`DAT_140c423f0`, `DAT_140c42390`).
  0x2000 enables a soft-particle fade (scale 2.0, `DAT_140c422f0`): `ModelPS`
  linearises the scene depth from t11 (cb0[12]) and fades by
  `sat((depth + v1.z) · cb1[29].x + cb1[29].y)`. It is **not implemented**;
  those submeshes draw unfaded. The only one in the PreGame scenes is the
  planets' atmosphere glow (see *Atmosphere glow* below), where the planet
  hides the quad's inner part anyway (**PROVISIONAL**).
- **Atmosphere glow.** `PRP_Planet_All_000` material 11 (blend 4, family 6,
  flags 0x6002; layer 1 = `PRP_Planet_Glow_001`, a soft white disc) is
  submeshes 8 and 12: flat quads (±5.2 in XZ, normal +Y) through the centre
  of each planet, on bones 11 (main planet, vertex colour cyan), 18 (the
  grey moon) and 3 (the orange planet). Those bones have flag 0x1, so the
  bone update (`FUN_140300fd0`) turns their skinning matrices to face the
  camera (`scene.rs` `billboard_bones`): with `e` toward the camera from the
  matrix's translation and `U = (0,1,0)` (`DAT_140c77870`), X ←
  `|X|·normalize(U × e)`, Y ← `|Y|·e`, Z ← `−|Z|·(e × X̂)`. The matrix is
  `inverse bind × pose × instance` (bone `+0x110` times the animated bone,
  then `param_1 + 0x9e`) and lives in view space: `ModelVS` passes the
  palette-transformed position to `ModelPS` as v1, which fades on `−v1.z` and
  against linear scene depth. So `U` is screen up.
  - The glow's colour is the forward light below: texture × vertex colour ×
    SH. Lit by the world-space SH plus the sun term, it got almost no light
    and didn't show. Lit as `ModelPS` does, it is a faint cyan haze around
    the planet, like the real client's.
  - Flag 0x80 (tested before 0x1) turns the matrix the same way but points
    Z at the camera: X ← `|X|·X̂`, Y ← `|Y|·(e × X̂)`, Z ← `|Z|·e`. The
    planet's bones 5 and 10 carry it, under the limb shells of materials 7
    and 8 (blend 4). Unturned, the main planet's shell (submesh 6) showed as
    a jagged band across its lower left.
  - The other modes (0x2, 0x4, 0x8, 0x200, 0x4000) are not ported.

Known gaps:

- **Deferred passes.** Opaque and blend-2 materials without material flag
  0x2 go through the client's deferred G-buffer passes (`+0x2400`,
  `+0x5A00`); we draw everything forward, but light those the way the
  deferred light pass does (see *Deferred sun-and-sky light* below, and
  *Which materials are deferred* there).
  - The deferred-translucency shader for the nebula's material 0 (key
    0x6A9E, shader 6513) computes the same colour and opacity as the forward
    one. It writes them to a G-buffer: colour in o0, emissive share in o0.w,
    opacity in o2.w.
  - The composite is traced under *Deferred translucency* below.
- **Lighting.** Layered materials are lit by the sky's model lighting (see
  *Sky lighting* below). The legacy path, which draws the characters, still
  uses a stand-in `0.45 + 0.55 · N·L`: the client lights characters with the
  CC_LIT light rigs, whose M3 lights are not decoded. Layer normal maps do not
  bend the lighting normal yet.
- **UV modes.** Layer +0x120 (default 3) indexes a table of 4×4 matrices
  (`DAT_140c79e10`); entry `m` scales by `2^(m − 3)` (`scene.rs`
  `uv_mode_scale`). Layer +0x124 is unknown (seen 0, 7, 9).
- **Texture animations.** Submesh `+0x30` holds a `u16` per layer
  (`FUN_1403283c0`): `0xFFFF`, or an index into header slot `0x1E0`
  (152-byte records, `m3::TextureAnimation`). Those records carry scale
  (+0x08), rotation (+0x38) and translation (+0x68) tracks in the bones'
  formats, evaluated with the bones in `FUN_140300fd0` (its `0x20` step)
  into `M = scale · rotation · translation`. The layer's UV matrix is the
  mode matrix times `D · M⁻¹ · D` (row vectors; `FUN_1401afc20` is a 4×4
  inverse, `D` = `DAT_140dc0d60` maps v to 1 − v). `scene.rs`
  `TextureAnimator` rewrites the layer's rows of the material constants
  every frame, on the bones' looped sequence.
  - The login planet's green runes (submesh 7, material 9, rigid to the
    root bone) scroll this way: animation 3 moves U from 0 to 20 over the
    666.6 s loop. The orange planet's layers use animations 0–2.
  - The blend tracks after each (+0x20, +0x50, +0x80) are not read.

### Sky lighting

`vfs::sky` reads the `.sky`'s four lighting blocks (152 bytes each at header
+40; flag, then track arrays: ambient, directional, hemisphere, cone, sphere,
SH, and a base-SH track at +104) and the colour track at +648 and sun track at
+672. Light tracks are sampled clamped (model placement tracks wrap).

- **Accumulation** (`FUN_1407d3ff0`, verified): SH starts at zero; ambient adds
  `c · 2√π` to the DC term; then directional, hemisphere, SH, cone, sphere and
  base-SH lights, in that order. Light directions are
  `(cos az·cos el, sin el, sin az·cos el)` from degrees. The block flag is not
  read there (727 shipped blocks with lights have flag 1, so it is not an
  inherit marker).
- **Projections** (decompiled 2026-12-11):
  - directional `FUN_1401af0b0`: basis(d) × colour × **2.956793**.
    Without this factor our login SH was ≈ 2.9× below the real client's
    forward cb0 (Frida, login screen).
  - hemisphere `FUN_1401aefa0`.
  - cone `FUN_1401af310`: below 0.0001 rad it is directional; otherwise
    colour / sin²(angle), then a disc lobe.
  - sphere `FUN_1401af740`: the same lobe with half-angle
    asin(radius / distance), with no divide and no directional fallback.
    Inside the sphere the decompiled angle is unassigned; we use π/2
    (**PROVISIONAL**).
- **Frame lighting** (`FUN_1407c4fc0`, object +0xbc0): SH rows R/G/B at
  +0xbc0/+0xbf0/+0xc20 = (blended block SH + night ambient (+0x1530) ×
  `DAT_140c56160[q]` on the DC) × `DAT_140c561c0[q]`; +0xc50 = colour track
  648 (`vtbl+0xd0`, `FUN_1407d7260`) × `DAT_140c56220[q]`; +0xc60 = the sun
  track's colour × the same; +0xc70 = toward-sun
  `(−sin az·cos el, sin el, −cos az·cos el)` from the sun track (`vtbl+0xc8`,
  `FUN_1407d7240`). The per-sky blend objects' vtable is at `0x140b79a90`.
  The scale tables' static values: `DAT_140c561c0` 1.0, `DAT_140c56220` 3.0,
  `DAT_140c56160` 0.0. They are tunables indexed by a quality setting
  (`DAT_140c63750`), so a setting could change them at run time
  (**PROVISIONAL**: we use the static values).
- **Evaluation** (`FUN_140262900`, verified): the plain SH basis with no
  cosine convolution, `[Y00, −Y1·y, Y1·z, −Y1·x, Y2a·xy, −Y2a·zy, Y20(3z²−1),
  −Y2a·xz, Y22(x²−y²)]`, plus colour (+0x24) × `saturate(n · dir (+0x2c))`.
  This is a CPU evaluation; the shaders don't use it.
- **Forward light** (`ModelPS` forward permutations, e.g. shader 10161 for
  key 0xA080, family 6 with no layer bits): `diffuse · cb2[6..7] · vcol ·
  SH(n) + emissive`, then fog toward cb2[0] (cb0[7..9], cb2[2].x = 1 unless
  material flag 0x8000). There is no sun term. cb0[0..6] is filled in
  `FUN_1403283c0` by `FUN_140262d50`, the same irradiance-weighted packing
  as the deferred pass (cb0[7..9] by `FUN_140262750`). Normal and SH are
  both in view space (see *View space* below), so `scene.wgsl` evaluates
  it in world space, like `deferred_light`. Not done: cb2[6..7] (instance colour × renderer values, taken as
  1), the rim term toward cb2[9] (instance values +0x40..+0x50, not traced),
  fog, and normal maps.
- We light from block 0 of one sky; the client blends several skies by weight.
  Which block feeds the model SH is **PROVISIONAL** (block 0, not traced in the
  client).
- Login sky 467 at 06:00: SH DC ≈ (0.158, 0.181, 0.187), directional light
  (0.41, 0.56, 0.62) from (30°, 45°), sun track colour (0.29, 0.22, 0.22)
  (× 3 for the specular colour).
- Char-select sky 383 has empty lighting blocks and no colour or sun keys, so
  the room gets no diffuse light and shows only its emissive layers.
- CC_LIT M3 lights (header slot 0x318, 400-byte records of 16 tracks;
  `CC_LIT_CharacterSelected` has 2, `CC_LIT_CharacterSolo` 4) are not decoded.
  The deferred `ModelPS` permutations write a G-buffer, so the real client
  probably applies those lights in a light pass (`LightPS.sho`, not traced).

### Deferred sun-and-sky light

Blend 0–2 materials are lit like the client's deferred light pass,
`LightSunSkyPS.ps_4_0.sho` (96 shaders, first DXBC at 0x650; shader 0
disassembled). `scene.wgsl` `deferred_light` ports its mode-0 case.

- **G-buffer** (family-0 deferred `ModelPS`, key 0x3190 → shader 1465):
  - o0: colour, with the emissive share in o0.w.
  - o1.xy: two lighting-material ids, cb1[28].xy / 255.
  - o1.z: layer 0's shader channel (cb1[16]), the mix between the two ids.
  - o1.w: `saturate(gloss channel (cb1[8]) · cb2[1].w)`.
  - o2: octahedral view-space normal, with o2.z = a vertex term.
- **Lighting ids.** `FUN_1403283c0` fills cb1[28].xy from the runtime
  material's bytes +0x58/+0x59. Each passes through a renderer table
  (+0x8d0 rows, +0x8d4 columns, +0x8d8 data, column = item +0x50) when in
  range, and instance +0x35c/+0x360 override them when ≥ 0.
  - We read the ids from M3 material record bytes +0x18 and +0x1C
    (`m3::Material::light_ids`). The planet's surface gives 43/4 and the sky
    domes 1/1.
  - **PROVISIONAL**: the file-to-runtime mapping and the identity remap are
    inferred, not traced.
- **Tables.** `FUN_140253a90` loads `Art\Dev\MaterialConstant.dds` (t4) and
  `Art\Dev\MaterialData.dds` (t5 and t6); the archive stores them as `.tex`,
  raw format 18 = RGBA16F. It also loads `Art\Dev\SkyReflection.dds`, a
  128² DXT5 cube with 8 mips, as the fallback t7 (see Environment below).
  - The addressing constants come from `FUN_140258fa0`.
  - MaterialConstant is 4 × 69, one row per id:
    - column 0: ambient scale in rgb, environment mip in w;
    - column 1: mode in x (also copied to a CPU table at renderer +0x450),
      mode-1 parameters in y/z;
    - column 2: a colour the light pass doesn't read.
  - MaterialData is 256 × 276, four ramps per id, row `4·id + k`:
    - k = 0: diffuse, by `0.5·N·L + 0.5`;
    - k = 1: specular, by `(N·H)⁴`, with w = how far it is tinted by albedo;
    - k = 2: rim, by `saturate(−N·V)`; |w| − 1 tints it by albedo, and w ≥ 0
      also multiplies it by the sun colour;
    - k = 3: environment, by the same facing term; w desaturates it.
- **Constants** (`FUN_14025e420` cb0, `FUN_14025e8c0` cb1):
  - cb1[0..6]: the frame SH packed by `FUN_140262d50`, with irradiance band
    weights 1, 2/3 and 1/4, as the forward `ModelPS` cb0[0..6].
  - cb1[7]: frame +0xb0, the toward-sun vector, already in view space (see
    below).
  - cb1[8]: +0x90, the colour track × 3; w = +0x2b4, a shadow lerp.
  - cb1[9]: +0xa0, the sun track colour × 3, used for specular.
  - cb1[10]: a cloud-shadow cube transform.
  - Login values (Frida, 2026-12-11): cb1[7] = (−0.666, 0.293, −0.686);
    cb1[8] = (0.41, 0.557, 0.621), equal to our colour track × 3;
    cb1[9] = (0.879, 0.663, 0.663), w = 24; cb1[10] = (0.823, 0.366,
    0.426, 0); cb1[11..14] = 0. The light pass ran in state 8.
- **Mode 0 result:**
  - `albedo · (SH·const0.rgb + ramp0·sun·shadow) + emissive`
  - `+ ramp1·sunSpec·lerp(1, albedo, ramp1.w)·gloss·(0.2 + 0.8·shadow)·ramp0.w`
  - `+ rim`
  - `+ env(R, mip const0.w)·lerp(1, albedo, ramp1.w)·ramp3·gloss`
  - Ids are mixed by o1.z. Mode 1 refracts (ids 61, 64, 65, 67); any other
    mode outputs green.
- **View space** (verified with Frida on the login screen, 2026-12-11).
  The pass reconstructs view-space positions and rotates its reflection
  vector to world space by cb0[10..12] (rows; w = the eye; determinant −1,
  with view x right, y up, z toward the viewer). The frame lighting it
  copies is already in that view space:
  - cb1[7] = (−0.666, 0.293, −0.686) is our world sun (−0.612, 0.5,
    −0.612) along the camera's (right, up, −forward): (−0.661, 0.315,
    −0.682) at the nearest camera time.
  - cb1[0]'s linear terms (−0.115, 0.232, −0.045) are our world SH's,
    rotated the same way: (−0.109, 0.235, −0.044).
  - Every term is a dot product or an SH evaluation of rotated vectors, so
    `scene.wgsl` evaluates the light in world space. The login sun lights
    the planet from behind: the ocean is lit by the SH ambient and the land
    by the diffuse ramp.
  - The earlier port treated cb1[7] and the SH as world values next to
    view-space normals. That lit the ocean from the front, bright and flat,
    and hid the clouds.
  - **Light on/off test**: zeroing cb1[8..9] (sun) or cb1[0..6] (SH) in the
    real client showed the ocean nearly black without the SH and still teal
    without the sun. Our render with the same terms removed matches that
    only with the world-space evaluation.
- **Environment** (`lss0.asm` lines 185–196):
  - R = V − 2(N·V)N in view space, rotated to world by cb0[10..12].
  - `env = sample_l(t7, R, const0.w)`, then lerped toward its luminance
    (0.2125, 0.7154, 0.0721) by ramp3.w.
  - It is multiplied by r14, which line 162 overwrites with the specular's
    metal tint `1 + ramp1.w·(albedo − 1)`; the SH that r14 held at line 155
    is not used. Then by ramp3.rgb and the gloss (o1.w). Mode 1 does the
    same at line 300.
  - **t7** is the per-view cube at +0x2f8 (`FUN_14025e8c0`), and
    `SkyReflection.dds` (renderer +0x718) only when that is null. The
    fallback is a placeholder meadow under a blue sky. Its `.tex` stores all
    six faces of a mip together, smallest mip first.
  - The cube is the sky's env map, redrawn every frame (`FUN_1407cd580`).
    For each face it draws the sky (`FUN_1407cbe00`, flags 0x3c / 0xbc) and
    composites up to four baked sky-layer cubes with `CompositeEnvMapPS`.
    Then, for each mip, it runs `DownsampleEnvMapPS` (`FUN_1407cd220` /
    `FUN_1407cc9a0`) and `FilterEnvMapPS` (`FUN_1407cd3f0`).
  - We do the same in `env_map.rs` and `Scene::draw_env`: six 90° sky draws
    at the sky's origin in world axes, a full mip chain by linear blits, and
    the lookup with the world-space reflection.
  - **PROVISIONAL**: the face size (the client's `lod.envMapSize`; we use
    128); the blit in place of the client's filter kernel; the composited
    sky-layer cubes are not drawn.
  - On the login planet the term only touches the oceans (ramp 3 is about 0
    on land and up to about 0.04 over water) and stays under one 8-bit
    level, so it does not change the picture. On char select it adds 1–3
    levels on a few wall panels.
- **Not done:**
  - shadow (taken as 1);
  - mode 1 (lit as mode 0);
  - cb2[1].w, which is instance +0x28 (taken as 1).
  - The rim term needs no light, so a deferred material under an empty sky
    still shows id-dependent colour.
- **Which materials are deferred** (`FUN_140310f70`): a material goes to
  the deferred lists only when renderer flag 0x20 is clear, its record's
  flags (`+0xC`) lack bit 0x2, and its blend is 0–2 or 7. Blends 0/1 with
  opacity ≥ 0.996 go to list 0 (the G-buffer, key +0x2400/+0x3600/+0x4800),
  the rest of 0–2 and blend 7 to list 1 (+0x5A00, +0x6C00 for 7).
  Everything else, flag 0x2 included, is list 5, the forward pass. We light
  blends 0–2 without flag 0x2 by the deferred light (`scene.rs`
  `MaterialUniform::from_material`), the rest forward.
  - **Verified with Frida** (2026-12-11, real client at char select): the
    room `CharacterCreation_BG_001` (all its materials have flags 0x2) draws
    entirely in the forward pass (state 19) into the main target: submesh
    1 (blend 2) with SRC_ALPHA/INV_SRC_ALPHA, submeshes 0 and 2 (blend 3)
    ONE/ONE, submesh 3 (blend 4) SRC_ALPHA/ONE.
  - So submesh 1, which we had lit by id 41's rim ramp (grey to cyan, never
    below 0.13 red), is forward-lit under the empty char-select sky: black,
    laid over the scene by its opacity `1 − R` of `Grad_Center_02_BnW`. The
    wall's navy comes from submeshes 2 and 3 (`TechGradient_01_BLU`, glow
    colours (0.04, 0.27, 0.23) and (0.06, 0.45, 0.39)). Our capture now
    matches the reference: wall (0, 12, 19) vs ours (0, 0, 0) to
    (7, 36, 40), black at the far sides.
  - The login planet's cloud layer (`PRP_Planet_All_000` material 4, blend
    2, flags 0x2) moved to forward lighting by the same rule and came out
    dimmer than in the real client. Frida on the live login screen
    (instruction hooks in `FUN_1403283c0` at its unmap sites 0x140329114,
    0x1403295c5, 0x14032988b and 0x140329fe7) read the cloud draw's
    constants:
    - cb2[6] = cb2[7] = 0.9961 and cb2[3] = 0, so the instance colours are
      not the cause.
    - cb1[4] = (1, 0, 0, 0) (opacity from colour alpha), glow 0.3, ids 45/0.
    - cb0[0..6] (the SH) was ≈ 2.9× ours, which was the missing directional
      scale above. With it our packed SH is within ≈ 2–4% of the client's
      (constant 0.172 vs 0.168; the x and z terms differ more, possibly from
      the view rotation).
    - The cloud draw is forward shader 10021 (key 0x9D90). With the live
      constants it reduces to rgb = `A.rgb · (0.7 · vcol · SH(n) + 0.3)`
      and alpha = `A.a · vcol.a` (vcol = COLOR0 × 2 from vs112). Fog,
      rim, saturation and the soft-depth fade are all neutral, which is
      what `scene.wgsl` computes. The cloud texture is white, with the
      clouds in alpha (mean 53/255).
    - **Cloud on/off experiment** (Frida, 2026-12-11, 3440×1440): zeroing
      the cloud draw's cb1[4] in the real client shows a cloudless ocean
      that is dark teal, median (0, 25, 19), with a bright cyan limb and a
      strong falloff. The clouds then add crisp white and grey streaks.
      Ours, cloudless, is lit far brighter and flatter, and shows the
      colour texture's own mottling. The low cloud contrast therefore
      comes from the **deferred light on the ocean** (ids 43/4), not from
      the cloud draw. In the same test the environment term changed our
      planet by < 1 level and the SH scale by 2–5 levels. The cause was the
      light pass's view space (see *View space* below); with that fixed the
      ocean is dark teal and the clouds stand out as in the real client.
- **Deferred translucency** (2026-12-11; for blend-2 materials without flag
  0x2):
  - The pass states run from the table at `PTR_FUN_140b60480` (stepped by
    `FUN_14025a310`, current state at renderer +0x30; +0x930..+0x948 are
    MRT 0..3, +0x950 depth, +0x968..+0x970 the engine blend codes applied
    by `FUN_14025ac90` through device +0x1a8). The render targets are
    renderer +0x670..+0x6b8, 8-bit `B8G8R8A8_UNORM` except the depth ones.
  - State 0 is the opaque G-buffer: o0..o3 into +0x688, +0x690, +0x698,
    +0x6b0. State 10 writes +0x688..+0x698 again for list 1. Frida shows
    both with blending **off** (D3D blend state with BlendEnable 0), so a
    translucent pixel's normal, ids and opacity reach the light pass
    unmixed. State 12 lights them into +0x678.
  - The light pass binds its inputs in `FUN_14025e420`: t0 +0x688
    (albedo), t1 +0x690 (ids, gloss), t2 +0x698 (normal, o2.w), t3 the
    depth (+0x6b8; +0x6a8 in state 17), t4..t6 the lighting tables, and in
    state 17 only t8 = +0x670, the lit opaque scene. Light draws add with
    ONE/ONE.
  - `FUN_14025ec20` picks the `LightSunSkyPS` variant
    `c3 + 2·env + 12·[state 17] + 24·[fog 0] + 48·c2`, with c2 = 1 in
    states 8 and 12 and c3 = 1 in state 8 only. The 96 variants are stored
    in order. The state-12 variants (e.g. 50) differ from the opaque ones
    (51) only in not scaling the ambient/diffuse term by the G-buffer's
    o2.w. The state-17 ones (e.g. 14) add a screen-space reflection from
    t8, mixed with the cube.
  - `FUN_140255a10(0)` (state 14) composites into +0x670 with
    `CompositePS` variant 1: rgb = t0 (+0x678, the lit translucents),
    alpha = t1.w (+0x698.w, the opacity), D3D SRC_ALPHA/INV_SRC_ALPHA.
    Our alpha-blended deferred light gives the same result for one layer.
  - The lighting ids pass through a remap table (`FUN_1403283c0` at
    0x14032940c: `table[id · cols + column]`, the table owner's +0x8d0 rows,
    +0x8d4 columns, +0x8d8 data) and an instance override (+0x35c/+0x360
    when ≥ 0). Frida at char select: 60 × 13, column 0 used, which is the
    identity, and no override; the ids reach the shader as stored.

### Sky dome and sky models

- **Dome** (`SkyVS.vs_4_0.sho` / `SkyPS.ps_4_0.sho`, disassembled): `SkyVS`
  colours each dome vertex with SH at its normalised direction (cb0[8..14],
  the same packed basis as `ModelPS`) plus a gradient band colour
  cb0[15 + band] (16 bands, the band index in the vertex's second stream);
  `SkyPS` outputs `min(colour, 1.5)`. We draw it as a camera-centred cube
  evaluated per pixel (`scene.rs` `build_dome_mesh`, `scene.wgsl`
  `sky_dome`).
  - **Verified with Frida** (2026-12-11): the main view's dome draw takes
    its constants from `FUN_1407cad20`, which packs sky manager +0xED0 with
    `FUN_140262d50`. That SH is lighting block 1 accumulated with weight 1 on
    the login screen, equal to our `ModelLighting::dome_sh` value for value.
  - The packing carries the irradiance band weights (1, 2/3, 1/4), as for the
    model SH, so SkyVS sees the bands scaled. We evaluated the raw polynomial,
    which made the login sky about 2× too bright in green and blue.
  - The siblings `FUN_1407ca8e0` (+0xBC0, the model SH × the SH scale) and
    `FUN_1407cb160` (+0xF60, block 2) fill the same constants for other
    draws. The env-cube pass draws one with a flat SH (DC 1.738). The gradient track
  (block +128: yaw, pitch, then 16 RGBA bands at +16) is not read: both
  PreGame skies' bands are black and their yaw/pitch 0. Login sky 467's block 1
  holds three coloured sphere lights; char-select sky 383's is empty, so its
  dome is black.
- **Sky models.** `Sky_HalonRing_Nebula_002.m3` is cards whose materials
  (blend 4, UV mode 3) pick layers by vertex blend weights; the picked layers
  1–2 have opacity 0, so the cards fade out toward their edges. Drawn with
  layer 0 alone (the old path) they were hard-edged translucent panels across
  the login sky. They now go through the layered path, unlit.
  - **Verified with Frida** (2026-12-11): sky models are forward `ModelPS`
    draws in pass states 3 (main view) and 23 (env cube). Keys: star base
    0x9D80, starfield 0x9F80, plasma domes 0xA090, nebula 0xA092/0xA098/0xA09E,
    sun 0x9D90.
  - Their cb0 SH is flat 1 per channel, so they are effectively unlit.
  - cb2[6..7] is the sky track's tint (equal to ours); the tint alpha reaches
    the draw separately (we multiply it into opacity).
  - Disassembled key 0xA090: `(diffuse · vcol + emissive) · tint + cb2[3]`.
    Fog, rim and saturation are neutral with these constants. The result is
    multiplied by opacity when `cb2[0].w` = 0. The star dome
  uses family 4 (tiled stars × a radial detail layer). The plasma domes use
  family 6 with two layers: their vertex weights (read BGRA, see *Vertex
  streams*) put the textured layer 0 on part of the dome and the clear layer
  1 on the rest, and `PlasmaField_000`'s purple tint gives the wash on the
  left of the login screen. With the
  family-correct combines the login sky matched a real-client screenshot
  (blue starfield shading to green, blue rings). That screenshot includes
  the bloom, which roughly doubles the sky (see *Post chain*). The excess
  this left was the dome's SH evaluation (above), not the sky models. With
  that fixed, the sky without post matches the real client's, and with post
  the upper-left sky matches its final frame. The nebula's purple streaks
  are still weaker than the real client's (not traced).
- **Skinned sky models.** `Sky_HalonRing_Nebula_002` has 47 bones and
  sequence 150 (3.3–66.7 s, looping).
  - Its cards are authored at the sky origin and on its +Z side. The bones
    carry them out to z ≈ −2.3..−3.8, in front of the login camera and behind
    the planet: the purple streaks of the real login screen.
  - Drawn in the bind pose, they were behind the camera.
  - Sky models with a skeleton now loop their sequence on the scene clock,
    like map props (`scene.rs` `load_sky_meshes`; **PROVISIONAL**, as for
    props).
  - Models whose per-model flag (`vtbl+0xc0`) has bit 1 instead get sequence
    150 at `time of day / 86400 × length` (`FUN_1407d6080`). No PreGame sky
    model sets it, and that mode is not implemented.
- **Sky model placement** (`FUN_1407d6080`, verified). Each record is 0x20
  bytes:
  - model at +0;
  - elevation at +8 and azimuth at +0xC, in degrees;
  - tint at +0x10, whose alpha (+0x1C) is scaled by a fade.
  - The world matrix is the yaw/pitch rotation `scene.rs`
    `sky_model_rotation` builds, so model +Z goes to
    `(sin az · cos el, −sin el, cos az · cos el)`.
  - A reflection pass (`param_3 & 2`) mirrors it in Y.
- **UV modes** (`DAT_140c79e10`, filled by the static initialiser at
  `0x14093be50`; used in `FUN_1403283c0`). Layer `+0x120` indexes eight 4×4
  matrices; entry `m` is `diag(s, s, s, 1)` with translation `(0, 1 − s, 0)`,
  `s = 2^(m − 3)`: modes 0–7 scale UVs by 1/8, 1/4, 1/2, **1** (default), 2,
  **4**, 8, 16 about v = 1. `ModelVS` gets two rows per layer:
  `u' = s·u`, `v' = s·v + 1 − s`. A layer with an animated texture transform
  (its index is not 0xFFFF) multiplies this by the material's animated matrix
  (instance +0x350 table, stride 0x110, matrix at +0xD0); that is not applied
  yet. Implemented in `scene.rs` `uv_mode_scale` and `scene.wgsl` `layer_uv`.
- **Texture-coordinate sets** (verified: `FUN_14030e510` plus the `ModelVS`
  key→shader map). Submesh record `+0x28..+0x2E` holds one `u16` per layer:
  1 = TEXCOORD0, 2 = TEXCOORD1, 3 = the default (TEXCOORD0). The shader key
  takes one bit per layer where the value is 2:
  `key = ((((class·16 + type − 1)·2 + [+0x28 == 2])·2 + [+0x2A == 2])·2 +
  [+0x2C == 2])·2 + [+0x2E == 2]`, then the four "layer transformed" bits.
  - `ModelVS.vs_4_0.sho` has the same STGT layout as `ModelPS`: 3312
    variants, blobs from 0xCF50, and a u32 map of 12288 keys at header+0x20,
    plus 0x50.
  - Each layer's UV is `o3.xy`, `o3.zw`, `o4.xy` or `o4.zw`. Each is either
    the raw coordinate or a `dp4` with `cb1[2i]`/`cb1[2i + 1]`, taken from
    TEXCOORD0 or TEXCOORD1.
  - Key 8268 (the login planet's cloud submeshes 9 and 11, `[1, 2, 3, 3]`)
    is variant 316, which reads layer 1 from TEXCOORD1. Key 8324 (the
    char-select room, `CharacterCreation_BG_001` submesh 4, `[2, 1, 3, 3]`)
    is variant 372, which reads layer 0 raw from TEXCOORD1.
  - In the PreGame models only submeshes whose two UV sets differ carry
    values other than 3.
  - Sampled with UV0, the room's circuit-lines map (layer 0's mask) was
    stretched across the walls as soft blobs.
  - Implemented in `m3::Submesh::layer_uses_uv1`, `scene.rs`
    `MaterialUniform::uv_set` and `scene.wgsl` `animated_uv`.
- **Billboard placement fix.** Celestial sprites (sky model `kind & 1`) are
  offset from their *unrotated* model-space pivot. `billboard_mvp` used to
  subtract the rotated pivot, which moved the login sun from above the top
  edge (where the real client shows its glow) to beside the planet.
- The Deradune plasma dome (blend 6, family 6) now modulates the sky (see
  *Layered M3 materials*, blend states).

### Post chain: bloom and colour grade

Traced 2026-12-11 (`FUN_140262400` → `FUN_140258740` bloom, `FUN_140258cc0`
grade). Shaders loaded in `FUN_140253a90` (renderer +0x8b8 `Downsample1_2PS`,
+0x8c0 `BrightPassPS`, +0x8c8 `GaussianBlurPS`, +0x8d0 `AccPS`, +0x8d8
`WorldPS`). Implemented in `post.rs` / `post.wgsl`.

- **Source of the values (verified).** One 24-float record, the sky's
  post-processing track (header +760, descriptor count/keys/values like the
  other tracks; `sky.rs` `PostProcess`). Frida on `FUN_140258740`/`cc0`
  (R8) read the live block on the login screen, and it equals
  `Planets_Character_Login.sky`'s key byte for byte.
  - Login: tint 0.5, pivot 1, saturation 1, contrast 1.05, brightness 1.05,
    exponent 1; bloom threshold 0, intensity 0.984, power 1.
  - Char select (sky 383): contrast 1, brightness 0.9; bloom threshold 2,
    intensity 1, power 4.
- **Bloom** (`FUN_140258740`):
  1. Downsample the scene (+0x670) to 1/2 with `Downsample1_2PS` #1
     (`FUN_140257ad0`). This encodes the colour: `m = clamp(max(r, g, b, 1), 4)`,
     rgb/m, alpha `(m − 1)/3`.
  2. Downsample to 1/4 with #0, which copies rgb and writes alpha 0.
  3. `BrightPassPS` (`FUN_1402584d0`, variant `(power ≠ 1) + 2·(threshold ≠ 0)`)
     at 1/4: decode `rgb·(1 + 3a)`, `4·(x/4)^power − threshold`, encode as in
     step 1.
  4. Separable Gaussian (`FUN_140257d20(…, 13, 8/3)`):
     - σ is capped at 13/6 and floored at 5/6;
     - centre weight `2/(√(2π)σ)`, plus three bilinear pairs (taps 1–2, 3–4, 5–6);
     - each of the two draws is scaled by vertex colour 128/255.
  5. Downsample and blur the same way into 1/8, 1/16, 1/32 and 1/64.
  6. `AccPS` (1/4, +0x800): `0.2·Σ levels × intensity`. The intensity is
     passed as a byte vertex colour.
- **Grade** (`WorldPS`, cb0 from `FUN_140258cc0`):
  - `x = scene^exponent + bloom.rgb`
  - `x = lerp(luma·tint, x, saturation)`, luma = (0.2125, 0.7154, 0.0721)
  - `x = lerp(tint·pivot, x, contrast)`
  - `x ×= brightness`
  - `x = x^gamma`; gamma is the user setting `DAT_140c40120[min(DAT_140c40110, quality)]`, 1 by default
  - Variant #1 looks `x·15/16 + 1/32` up in a 3D LUT (texture at the block's
    +0x60) before the gamma. It is enabled at quality 1 (`DAT_140c400e0`)
    but **not implemented**.
- **Effect (Frida, verified).** Each part was turned off in the real client
  (bloom intensity 0; grade values forced to 1) for login screenshots.
  - With the bloom off, the ocean's upper left drops from about (107,149,113)
    to (47,62,31), and the sky to about half.
  - The grade alone changes little (contrast 1.05 darkens the blacks by
    about 6/255).
  - With both off, the real ocean matches our pre-post render. The ocean's
    missing brightness and haze were the bloom, not the light pass.
- **PROVISIONAL** in our port:
  - Target formats: the scene is RGBA16F, the bloom targets RGBA8.
  - The Gaussian tap function `FUN_1408fc7f0` is taken to be `exp(−x²/2σ²)`.
  - The minimum target size (`DAT_140c77768`) is taken to be 1.
  - The block's floats 4, 5, 10–14 and 18–23 are unused by these passes. The
    exe names `LuminanceMin`, `StarBright`, `StarAttenuation`, `StarAdd`,
    `BloomBright`, `BloomAdd`, `BloomExp`, `Decay`, `Weight` and `Exposure`
    together (0x140b54900); their parser is not found.

### How the real client builds the PreGame backdrops

Both PreGame backdrops are real-time 3D scenes in the same map: neither is a
static image or a video. Each is built from the map's own placed props plus
actors that the PreGame Lua adds through `PreGameLib.uScene`. `backdrop.rs`
encodes the findings below and `scene.rs` draws both screens from them (see
"Implementation" at the end of this section). Sources: `UI/PreGame/Login/Login.lua`, `UI/PreGame/Character/Character.lua`,
`UI/PreGame/CharacterSelection/CharacterSelect.lua`, and the map's `.area` files,
all read from the shipped archives.

**Scene setup (both screens; confirmed from the Lua):**
`uScene:SetMap(1559)` (World.tbl → `Map\CharacterSelectionLighting`),
`SetCameraFoVNearFar(50, 0.1, 512)` and `SetMapTimeOfDay(6*60*60)`. The time of
day is **06:00**, not the noon we currently sample the sky at.

**Map tiles.** `.area` files are named `<Map>.<zz><xx>.area`, two hex bytes per
axis, where tile = `floor(coord / 512) + 64`, Z first and then X. This is
confirmed by the prop positions below, each of which falls inside its own tile.
An `.area` file is `aera`, version u32, then blocks `[tag u32][size u32][data]`.
Tags seen in this map are `CHNK` and `PROp`.

**`PROp` block (placed props), parsed by `vfs::area`:** `count u32`, then
`count` records of 104 bytes, then a UTF-16 string heap. `area::load_map_props`
reads every tile of a map and de-duplicates by unique id. `vfs_ls
"props:Map\<Name>"` lists the result. The layout was checked on 2 654 props in 74
tiles across several maps, and every tile of Western (226 122 props), Eastern
(144 555 props), WorldStory01 and CharacterSelectionLighting parses without
errors.

| Offset | Type | Field |
|---|---|---|
| 0x00 | u32 | unique id (a prop that spans tiles repeats in each tile with the same id) |
| 0x04, 0x08, 0x0C | u32 | ids of other props (**PROVISIONAL**: links or groups) |
| 0x10 | u32 | model type: 0 `.m3`, 1 `.i3`, 3 `.dgn`, 4 no model (seen on records with no path) |
| 0x14 | u32 | model path offset, from the start of the block (UTF-16, `Art\...\X.m3`; 0 = none) |
| 0x1C | f32 | uniform scale |
| 0x20 | f32×4 | rotation quaternion (x, y, z, w) |
| 0x30 | f32×3 | world position |
| 0x3C | u16×4 | bounds in 32-unit chunks (**PROVISIONAL**: the login planet's (883, 932)–(892, 940) contains its position) |
| 0x50 | u32 | `0xAARRGGBB`, `ff7f7f7f` on 95 % of props (**PROVISIONAL**: colour) |

Fields 0x48, 0x4C, 0x58 and 0x64 were zero on every prop sampled.

**`CHNK` sky layers.** `vfs::area` parses `CHNK` cells (heights, texture
layers, skies; layout in its module docs). A cell whose flags are `0xC0` carries only layer 6 (sky
ids, 16 × u32) and layer 7 (sky weights, 16 × u8). Summing the weights per tile
(verified on the files):

- Login tile `3a37` → WorldSky **467** = `Sky\Planets_Character_Login.sky`. This
  confirms by position the sky we had picked by name.
- Char-select tiles `3f3f`/`3f40`/`403f`/`4040` (around the origin) → WorldSky
  **383** = `Sky\Character_Creation_New01.sky`, a different sky.

**Login screen.** `Login.lua` places the camera rig
`Art\Cinematics\Zones\Login\Camera_Login.m3` at
`tPlanetPosition = (-4369.47, -879.143, -2812.23)` with zero rotation and scale 1.
It attaches camera 6 (`ModelCamera_Cinematic`) and loops sequence 150. Tile
`3a37` places exactly two props at that same point:

- `Art\Prop\Natural\Planet\PRP_Planet_All_000.m3`, scale 1.0, quaternion
  (0, 0, -0.1175, 0.993), about −13.5° around Z, at (-4369.48, -879.25, -2812.37).
  This is a single **composite** model: the Nexus surface, clouds, the Nexus tech
  overlay, two asteroid belts, the orange Serrasar planet and a moon. It is what
  the live screen shows, not the bare `PRP_Planet_Nexus_000.m3` the first
  version of `scene.rs` used.
- `Art\Sky\NightSky\Sky_Night_StarBase_000.m3` at scale 4.81 (a star shell
  around the planet).

So the faithful login view is: draw the props at their world transforms, draw
the camera at `tPlanetPosition · rig(bone 3)` with no retargeting, use the
sky-467 backdrop at 06:00, and FOV 50. (`SetCameraPosition` in `Login.lua`
points at a second, older planet setup in tile `3336`; the attached cinematic
camera replaces that view. Confirmed: `SetCameraPosition` (`FUN_14004e640`)
writes a look-at view into the ScreenModelManager at +0x30 and clears the
attached camera at +0x18; `AttachCamera` (`FUN_14004ad10`) then sets +0x18/+0x20
to the actor and camera id, and the per-frame update (`FUN_14004d360`) uses the
attached camera whenever one is set.)

**How the client places a model camera** (`FUN_1402fc550`, reached from
`FUN_14004d360` through the model's vtable +0x428):

- The camera's world transform is `instanceWorld · palette[record.bone]`,
  where the palette is the instance's per-bone 0x40-byte matrices; the view is
  its inverse. We take the palette entry to be the skinning matrix
  `pose · inverseBind` (**PROVISIONAL**: inferred from the result, the
  palette's writer was not read). It matters on the login: `Camera_Login.m3`'s
  bone 3 has a 14.5° roll about its own Z in its inverse bind. With it, the
  planet circles the screen centre over the loop (ndc y −0.13…+0.19) and the
  frame matches a real-client screenshot at t ≈ 40–48 s (planet, both rings,
  the sun's glow above the top edge). Without it the planet sat 0…+0.34 above
  centre with too much roll. The char-select camera bones have identity binds,
  so their framing is unchanged.
- Projection: `cot(fov/2)` on y, so the track's FOV is **vertical**. Record
  `+0x04` ≠ 0 selects an orthographic camera; near is `+0x2C` and far `+0x30`
  (so the field the table below calls "near", `+0x28`, is the ortho size).
- `FUN_14004d360` widens the FOV of an attached camera in viewports narrower
  than 16:9 so the horizontal FOV stays that of a 16:9 frame:
  `fov' = 2·atan(tan(fov/2) · 1.7778 / aspect)`; at 16:9 or wider the camera's
  FOV is used as is (`CameraPose::fov_for_aspect`).

**Character select.** `Character.lua` adds these actors at the origin:

- `Art\Prop\Character_Creation\MainScene\CharacterCreation_MainScene.m3`: no
  geometry, 25 bones. It is the **camera and anchor rig**. It attaches camera 7
  (`Cinematic_01`) and plays sequence 150 at speed 0, so the slider picks the
  frame: 0 = full body, 1 = face zoom.
- `PRP_CharacterCreation_BG_Pedistal_000.m3` follows `MainScene` attachment
  `PropMisc01` (17).
- `CharacterCreation_MainScene_CharacterRotation.m3` follows the pedestal's
  `PropMisc01`, and drives the turntable with sequence 1120 at speed 0, where the
  slider is the rotation.
- The character follows the rotation rig's `PropMisc01`.
- Red alarm lights attach to `MainScene` attachments 76 and 77, and the
  `CC_LIT_*` light rigs follow it as well.

The surrounding "data centre" (the vertical light pillars and the circuit floor)
is a **map prop**: `Art\Prop\Character_Creation\Background\CharacterCreation_BG_001.m3`
at scale 0.21, position (0.3, -12.0, -38.6). The same tiles also place an editor
`Human_M.m3` at (0, -26.5, 0), below the floor and probably never visible.

**M3 cameras and attachments, parsed by `vfs::m3` (`Model::cameras`,
`Model::attachments`; `vfs_ls m3:` prints both).**

- Header slot **0x328** = cameras. Each record is **56 bytes**:

  | Offset | Type | Field |
  |---|---|---|
  | 0x00 | u16 | camera id (what `AttachCamera(id)` asks for) |
  | 0x02 | u16 | bone index; the camera looks down the bone's −Z with +Y up |
  | 0x08 | f32 | aspect ratio |
  | 0x10 | track | FOV: 24-byte descriptor (count, key-times pointer, values pointer); u32 ms keys, **half-float radians** |
  | 0x04 | u32 | projection: 0 perspective, else orthographic (`FUN_1402fc550`) |
  | 0x28 | f32 | orthographic size (read as "near" before; 0.1 on every model sampled) |
  | 0x2C | f32 | near (0.01 on every model sampled) |
  | 0x30 | f32 | far |

  Nested data starts at the table base plus align16(56·count).
  - `Camera_Login.m3`: id 6 → bone 3 (the leaf bone we already use), FOV
    0.8726 rad = 50°, which matches `Login.lua`.
  - `MainScene.m3`: id 7 → bone 24, with an animated FOV (105 keys, 35° falling
    to 30°).
  - Player bodies and creatures carry portrait cameras (ids 1, 2, 4, 5, plus
    49–54 on `Human_M`) at 20–33°, and `PRP_Planet_All_000` carries its own id 2
    at 37°.
- Slot **0x338** = camera lookup: a u16 array indexed by camera id (0xFFFF means
  none). It agreed with the records on all 9 models checked by hand.
- Slot **0x260** = attachment points as 4-byte (attachment id u16, bone u16)
  records, and slot **0x270** = attachment lookup, a u16 array indexed by
  attachment id. Lookup and records agreed on all 7 models with attachments.
  Checked against the Lua: `PropMisc01` = 17 → bone 13 on `MainScene`, and the
  alarm-light ids 76/77 resolve.
- A sample of 600 models (every 50th `.m3` in the archive) parses with no
  warnings: 61 cameras, all with 0.1 at +0x28 and aspect 1.0, 1.333 or 1.778.

**Correction:** an earlier note read slot 0x328 as soft-body physics presets
(camera id as "bone count", near/0.01 as "stiffness/damping"). The id lookup at
0x338 and the PreGame camera ids show it is the camera table. `m3::Model` no
longer has `has_physics`.

**Tails and dangle bones.** Tail, ear, hair and cloth chains are ordinary
keyframed bones, and `scene.rs` plays their tracks like any other bone. An
earlier interim held these chains at their bind pose, on the belief that the
client ran a soft-body simulation over them. Removed after checking:

- The real client's Aurin female on character select
  (reference screenshot) shows the tail curled out to the side, as the raw
  idle keyframes put it, not hanging at bind. Held at bind, it was a rigid stick
  glued behind the legs, also while running. The Chua tail was hidden behind
  the body.
- The bone records of the Aurin female tail (`Aurin_F.m3` bones 17–22) carry
  nothing beyond the usual fields: `u16 @0x06` is 1 like the spine, and
  `u32 @0x08` looks like a name hash (consecutive values down the tail).
- No M3 header table populated on `Aurin_F.m3` has a physics shape. The loader
  `FUN_14030cac0` gives the record sizes: 0x2B8 (40-B records with two nested
  arrays) holds 2 empty records, 0x2C8 is 49 8-byte id records, and 0x588 is
  32-byte records with a track. 0x2F8 (160 B), 0x318 (400 B) and 0x598 (76 B)
  are empty on this body. The binary has no physics, cloth, spring or jiggle strings.
  **PROVISIONAL:** this does not rule out a procedural sway somewhere else in
  the client. The render matches the reference without one.

**Renderer gaps these scenes expose:**

- Vertex slots 6 (colour) and 7 (layer blend weights) are now read; the
  layered material path is described under **Layered M3 materials** below.
  UV animation (the scrolling tech textures) and the per-layer UV mode are not
  handled.
- The map's `LIT_*` light props (point and spot lights) are not handled.

**Implementation (`backdrop.rs`, `scene.rs`).** `Scene::new` loads every
`PROp` of map 1559 (via `World.tbl` `assetPath`) whose bounds come within the
far plane (512) of either screen's rig, both skies (`WorldSky.tbl` 467 and 383
→ `assetPath`), `Camera_Login.m3` and the `MainScene`, turntable, pedestal and
alarm-light models. `set_backdrop` switches screens, following the active Lua
screen. Each frame:

- **Login:** the camera is camera 6 of `Camera_Login.m3`, translated to
  `tPlanetPosition`, at `elapsed mod 106.667 s` of sequence 150. Its FOV comes
  from the camera's track (50°). Near and far are 0.1 and 512. `--dump-backdrop`
  shows it 15.6–16.1 units from the planet's centre, looking down −Z with the
  authored roll, and where the planet's centre lands on screen. The camera
  bone's inverse bind is applied (see "How the client places a model camera").
- **Character select:** `MainScene` is held at `start + slider · length` of
  the character's camera sequence (`Character.lua` `c_cameraZoomAnimation`:
  7725–7739 by race, sex and, for humans, faction; 150 with no character). Its
  camera 7 stands at (0, 1.13, 5.33) looking down −Z at slider 0, and at about
  1.3 units from the face at slider 1. The pedestal follows `PropMisc01` (bone
  13, at (0.04, −0.41, −1.25)). The turntable follows the pedestal's
  `PropMisc01` (bone 0), and the character follows the turntable's
  `PropMisc01` (bone 1), whose sequence 1120 turns one revolution over 0–33.3 s
  (slider = `g_nCharCurrentRot`). The alarm lights sit on points 76/77 at
  (5.70, 8.48, −13.27) and (−6.77, 8.48, −13.27).
- **Rig bones with no tracks sit at their `bind` matrix.** `MainScene`'s
  attachment points 76/77 (bones 17/18) have no animation tracks at all. Their
  placement, including a 180° flip about X (they hang from the ceiling), is
  only in the bind matrix. Bones with tracks have identity binds on every rig
  used here. **PROVISIONAL** for bones that have only some tracks.
  - That is not what the client's bone update does for a model it skins
    (`FUN_140300fd0`). There, a missing scale, rotation or translation track
    takes the parent's scale (unless bone flag 0x10), the parent's rotation
    (unless 0x20) and zero translation; the bind matrix isn't read. Skinned
    props and sky models are posed that way (`backdrop::prop_pose`, without
    the inheritance; **PROVISIONAL**). The rigs keep the bind for their
    attachment points; how the client places those is not traced.
  - `PRP_Planet_All_000` shows the difference: its untracked limb-shell bone
    10 has inverse-bind scale 1.0127 and its halo bone 11 has 0.794. Posed
    at the bind, the shell lay exactly on the planet surface (same radius,
    2.913) and the two fought in dashes along the limb, and the halo was
    26% too large.
- `Sky\Character_Creation_New01.sky` (WorldSky 383) has **no sky models**. The
  char-select backdrop is the room prop alone.
- Characters are Y-up models that face +Z. The first renderer flipped Y twice
  (once in the projection, once in naga's SPIR-V coordinate adjustment), so it
  drew everything upside down and mirrored and compensated with a −Y "up". The
  projection is now the plain y-up one, and character meshes cull back faces.

What is still missing:

- The room `CharacterCreation_BG_001.m3` now draws, lit by the sky's model
  lighting (none, for sky 383), so only its emissive teal shell and scanlines
  show. The CC_LIT rig lights, which would add local light, are not drawn.
- Soft-particle submeshes (material flag 0x2000, e.g. `PRP_Planet_All_000`
  material 11) are skipped until the depth fade exists (see **Layered M3
  materials**).
- Which sequence a prop or an actor plays when no script animates it is
  unconfirmed. Skinned props loop sequence 150, else their first looping
  sequence (**PROVISIONAL**). The CC_LIT light rigs and the no-character
  Rowsdower are not added.
