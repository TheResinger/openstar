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
| Video | `bink2w64.dll` (Bink) | out of scope for MVP |
| Game transport | **WS2_32** raw TCP, class `CNetworkDriverIOCompletion` (IOCP/overlapped) | `openstar-net` (blocking I/O thread per connection) |
| Platform / auth | **STS** = NCSoft Platform (`CNpStsConnectionManager`, `IStsUniTxn`), over **WinHTTP**; `StsConnLib64.MT.dll` | stubbed for MVP; real STS client later |
| Crypto | statically linked (only `WINTRUST` imported — Authenticode) → custom packet crypto | TBD once the send path is decompiled |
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
widths were then **confirmed** against a working emulator (below).

## Framing — CONFIRMED (cross-checked against the `bezgelor` emulator)

Source: `bezgelor` (the kirmm.in WildStar server, GPL Elixir) —
`apps/bezgelor_protocol/.../packet.ex` + `framing.ex`, and `docs/protocol/opcodes.md`.
It agrees with the client decompilation, so this is the real wire format:

- **6-byte frame header: `[u32 size (LE)][u16 opcode (LE)]`**, then payload.
- `size` **includes the whole header**: `size = 6 + payload_len`, so
  `payload_len = size - 6`. (The client reads the 4-byte `size`, then reads
  `size - 4` more bytes = opcode + payload.)
- **Handshake direction:** on TCP connect the **server sends `ServerHello`
  (0x0003) first** (a bit-packed greeting via NexusForever's `GamePacketWriter`:
  AuthVersion u32=16042, RealmId u32, RealmGroupId u32=21, …, ConnectionType **5
  bits** =3 auth / 11 world, AuthMessage u32=0x97998A0, …). The client then
  replies with its hello.
- **Ports:** Auth/STS `6600`, **Realm `23115`** (MVP target), World `24000`.
- **Key opcodes** (from the NexusForever `GameMessageOpcode` table the emulator
  is generated from): `ServerHello 0x0003`, **`ClientHelloAuth 0x0592`** (the
  realm hello the client sends), `ClientHelloRealm 0x058F` (world),
  `ServerAuthAccepted 0x0591`, `ServerAuthDenied 0x063D`, `ServerRealmInfo
  0x03DB`, `ServerRealmMessages 0x0763`, `Ping 0x0000` / `Pong 0x0001` (bare),
  encrypted wrappers `ServerAuthEncrypted 0x0076` / `ServerRealmEncrypted
  0x03DC` / `ClientEncrypted 0x0244`. (Earlier guesses of `0x0004/0x0005/0x0006`
  were wrong; the realm and auth accept/deny share one opcode each.)

`openstar-protocol` now implements this framing, these opcodes, the bit-packed
(de)serializer, `PacketCrypt`, and the real `ClientHelloAuth` body.

> **Opcode roadmap:** every client→server opcode the `bezgelor` server actually
> has a handler for (278 of them) is catalogued in
> [`SERVER_OPCODES_TODO.md`](SERVER_OPCODES_TODO.md), grouped by feature with the
> 6 currently-implemented ones checked off. Regenerate it from a fresh bezgelor
> clone with `python tools/gen_server_opcodes.py <bezgelor-repo> SERVER_OPCODES_TODO.md`
> (parses `packet_registry.ex` + `handler_registration.ex` + `opcode/table.ex`).

## Encryption & realm hello — IMPLEMENTED

Cross-checked against `bezgelor`'s `bezgelor_crypto` + `bezgelor_protocol`:

- **Bit-packed stream** (`protocol::bits`): NexusForever `GamePacketWriter`/
  `Reader` style — a continuous LSB-first bit stream, no byte alignment between
  fields; LE integers; wide strings are `1-bit extended + 7/15-bit length +
  UTF-16LE`. Only end-of-packet flushes a partial byte.
- **`PacketCrypt`** (`protocol::crypt`): a 128-byte key is derived from a 64-bit
  seed; each packet runs through a stateless CFB-like XOR cipher
  (`decrypt(encrypt(x)) == x`, unit-tested). The auth/realm seed comes from the
  client build (`key_from_auth_build`, build 16042 + auth message 0x97998A0);
  the world seed would come from the 16-byte session key (`key_from_ticket`).
- **Encrypted envelope** (`wrap_encrypted`/`unwrap_encrypted`): payload is
  `[u32 size][encrypted]`, `size = enc.len()+4`; the encrypted body is
  `[u16 inner-opcode][inner payload]`.
- **`ClientHelloAuth`** (realm, 0x0592, **plaintext** bit-packed): `build u32`,
  `crypt_key_integer u64 = 0x1588`, `email` (UTF-16 fixed wide string), `uuid
  [16]`, `game_token [16]`, `inet/language/game_mode/unused u32`, an empty
  hardware-info block, `realm_datacenter_id u32`. The realm server replies with
  `ServerAuthEncrypted` wrappers (`ServerAuthAccepted` on success, else
  `ServerAuthDenied`).

The MVP "successful handshake" = connect to the realm server and **receive the
`ServerHello`** frame (reached before any credentials). `openstar-net` now also
performs the full STS login, sends the real `ClientHelloAuth`, and decrypts the
server's replies.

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
2. **SRP6** (`protocol::srp6`): WildStar's variant — 1024-bit `N`, `g=2`,
   SHA-256, little-endian operands padded to 4-byte boundaries, some digests
   reversed in 4-byte chunks, session key via RFC-2945 `SHA_Interleave`. Ported
   from the emulator's `SRP6` + its test `Srp6Client`.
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
2. Reads the world `ServerHello` — on the world connection it is wrapped in
   `ServerRealmEncrypted` and encrypted with the build key.
3. Sends `ClientHelloRealm` (0x058F, plaintext): `account_id`, `session_key`,
   `unused u64`, `email` (wide string), `always3`. Both sides then re-key their
   `PacketCrypt` from the session key (`key_from_ticket`).
4. Sends `ClientCharacterList` (0x07E0) inside a `ClientEncrypted` wrapper.
5. Parses `ServerCharacterList` (0x0117) — a dense bit-packed structure — into a
   full `CharacterSummary`: id, name, sex/race/class, faction, level, the two
   `ItemVisual` lists (appearance then gear: slot/display/colour/dye),
   world/zone/realm, spawn position + yaw/pitch, path, locked/rename flags,
   customization `(label, value)` pairs and body-bone sliders. The summary fields
   drive the list; the visuals + customization are retained for the forthcoming
   3D character preview.
6. The client shows the **character-select screen**, composed over the live 3D
   backdrop (World 1559 "CharacterSelectionLighting" is the same map WildStar uses
   for login *and* character select, so the login scene is the char-select stage).
   A translucent holo roster floats on the left (selectable cards with
   locked/rename badges, a stubbed "Create New Character"); a bottom bar has
   **Enter World**, a stubbed Delete, Back, and status. Enter World sends
   `ClientCharacterSelect` (0x07DD, `character_id u64`, encrypted). The selected
   character's 3D model (right of the stage) is not rendered yet. Dev hook:
   `OPENSTAR_FAKE_CHARACTERS=1` seeds a sample roster to iterate the screen
   offline.
7. The server replies with `ServerChangeWorld` (0x00AD) plus the map/entity
   packets. The client acknowledges loading with `ClientEnteredWorld` (0x00F2,
   zero-byte); the server then spawns the player and sends
   `ServerPlayerEnteredWorld` (0x0061), which the UI shows as **In world**.
   A small keepalive `Ping` goes out ~twice a second to keep the session alive.

## Still to reconstruct (post-MVP)

1. **Render the world**: parse the entity/map packets around `ServerChangeWorld`
   (`ServerPlayerCreate`, entity creates, stats, …) and draw them. The client
   now reaches *in-world* on the wire, but only shows status — the 3D renderer
   beyond the egui UI is the remaining work. (Transport, framing and crypto are
   all in place.)
2. **2-step verification** keypad (`<AuthType>5</AuthType>` →
   `/Auth/VerifySecondaryAuth`), for accounts that have it enabled.

## Rust workspace

```
openstar/
  config/client.toml        server target (192.168.1.11), realm + STS ports,
                            data_path (game data folder; default ./Patch)
  crates/protocol           framing + opcodes + bit-packing + PacketCrypt +
                            SRP6 + RC4 + hello/envelope (no I/O)   [unit-tested]
  crates/net                realm + world TCP handshake, STS auth   [unit-tested]
                            examples/handshake.rs  — headless probe
  crates/vfs                KCAP .index/.archive reader + .tex decoder [unit-tested]
                            examples/vfs_ls.rs — list / extract / decode (find:, tex:)
  crates/client             winit + ash (Vulkan 1.3) + egui login &
                            character-select screens; mounts ./Patch at startup
```

The MVP goal — *client at the login screen with a successful handshake* — maps to:
`openstar-client` shows the login form → **Connect** → `openstar-net` performs
TCP + ClientHello/ServerHello → status reaches `Connected`.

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
tint keyed by second-of-day): sampled at noon (the game's default clock), the
direction becomes a rotation-only transform (no translation, matching the
reference) and the tint multiplies into the material — so a black-tinted layer
drops out and the Halon Ring nebula lands where it belongs. A non-billboard
shell is skipped only if an *indexed* vertex sits on the sky origin (unreferenced
padding verts are ignored). The **camera** is the authentic login rig: `vfs::m3` now
decodes bones + animation tracks, and `scene.rs` samples `Camera_Login.m3`'s
animated bone gimbal (the leaf bone's world transform, −Z forward / +Y up) over
its looping sequence, retargeted to frame the planet. If the rig is missing it
falls back to a slow orbit. Shaders are authored in WGSL (`scene.wgsl`) and
compiled to SPIR-V at startup with `naga`, so the build needs no external shader
toolchain. Setting `OPENSTAR_CAPTURE=<file.ppm>` (optionally
`OPENSTAR_CAPTURE_FRAME=<n>`) renders that frame to a PPM and exits — a headless
way to verify the renderer; `OPENSTAR_SCENE_ONLY=1` hides the UI for debugging.

### How the real client builds the PreGame backdrops

Both PreGame backdrops are real-time 3D scenes in the same map: neither is a
static image or a video. Each is built from the map's own placed props plus
actors that the PreGame Lua adds through `PreGameLib.uScene`. The current
`scene.rs` approximates the login screen with a hand-picked planet, a retargeted
camera and noon lighting. The findings below are what a faithful version needs.
Sources: `UI/PreGame/Login/Login.lua`, `UI/PreGame/Character/Character.lua`,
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

**`CHNK` sky layers.** A chunk whose flags are `0xC0` carries only layer 6 (sky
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
  the live screen shows, not the bare `PRP_Planet_Nexus_000.m3` we load now.
- `Art\Sky\NightSky\Sky_Night_StarBase_000.m3` at scale 4.81 (a star shell
  around the planet).

So the faithful login view is: draw the props at their world transforms, draw
the camera at `tPlanetPosition · rig(bone 3)` with no retargeting, use the
sky-467 backdrop at 06:00, and FOV 50. (`SetCameraPosition` in `Login.lua`
points at a second, older planet setup in tile `3336`; the attached cinematic
camera replaces that view, **PROVISIONAL** until the camera override order is
confirmed in the binary.)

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
  | 0x28 | f32 | near |
  | 0x2C | f32 | unknown, 0.01 on every model sampled |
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
  warnings: 61 cameras, all with near 0.1 and aspect 1.0, 1.333 or 1.778.

**Correction:** an earlier note read slot 0x328 as soft-body physics presets
(camera id as "bone count", near/0.01 as "stiffness/damping"). The id lookup at
0x338 and the PreGame camera ids show it is the camera table. `m3::Model` no
longer has `has_physics`. The interim dangle-bone hold in `scene.rs` now gates on
"has cameras", which selects the same character bodies. Where the client's real
physics data lives is still unknown.

**Renderer gaps these scenes expose:**

- Vertex slot 6 (4 × u8, probably colour) is used by `BG_001`, the pedestal and
  `PRP_Planet_All_000`, and `vfs::m3` drops it. `BG_001`'s main 12.5k-vertex
  submesh is textured with `Art\Dev\BLANK_Grey.tex` and a two-layer additive
  material, so its colour must come from the vertex colour and the material
  layers (**PROVISIONAL**).
- Only layer 0's first texture is sampled today. Multi-layer materials and UV
  animation (the scrolling tech textures) are not handled.
- The map's `LIT_*` light props (point and spot lights) are not handled.
