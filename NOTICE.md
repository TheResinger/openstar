# Notice and attribution

Openstar is MIT licensed (see [`LICENSE`](LICENSE)).

Parts of it come from **`wildstar-rs-client-sdk`** by the **Nexus Ascension
Contributors**, a clean-room set of Rust crates and specifications for the
WildStar build 16042 client, released under the MIT License. Openstar was
rebased onto that work and has extended it since:

| In Openstar | From the SDK | Changes since |
|---|---|---|
| `crates/wire` (`openstar-wire`) | `crates/proto` | renamed; `generated/ext_*.rs` and the regenerated message lists come from `tools/gen_wire.py` |
| `crates/tables` (`openstar-tables`) | `crates/tables` | |
| `crates/nav` (`openstar-nav`) | `crates/nav` | the file readers and the layers built on them removed for `openstar-vfs`'s; cells of 0.5 m, slopes and ledges as the client's mover takes them |
| `spec/` (protocol and rule specs, opcode indexes) | `spec/` | corrected and extended where Openstar's own reverse engineering found more |
| `crates/rules` (`openstar-rules`) | written for Openstar from the SDK's `spec/rules` | |

Each imported crate keeps the SDK's license file (`crates/wire/LICENSE`,
`crates/tables/LICENSE`, `crates/nav/LICENSE`):

> MIT License
>
> Copyright (c) 2026 Nexus Ascension Contributors

The game's movies are decoded by **`bink2`** (<https://github.com/codingkoala/bink2-decoder>, commit
`2e709c23023d0af75eead5e93cdeb4e5c19f4128`), a Bink 2 decoder in Rust under the Apache License 2.0, which Openstar links
unchanged. Its licence comes with the releases in `THIRD-PARTY-LICENSES.txt`, as every linked crate's does. Bink and Bink
Video are trademarks of their owner.

The pictures of controller buttons (`crates/client/assets/controller`) are from **Input Prompts** 1.5 by **Kenney**
(<https://www.kenney.nl>), released under CC0 1.0.

The rest of Openstar (the client, renderer, networking, data readers, UI and
Lua host) is Copyright (c) 2026 Openstar Contributors.

WildStar and its data belong to their owners. This repository contains no game
binaries or assets.
