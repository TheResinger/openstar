# Openstar

A from-scratch reimplementation of the **WildStar** client in **Rust** with a
**Vulkan** renderer, reconstructed from `Client64/WildStar64.exe`.

> **MVP:** bring the client up to the **login screen** and complete a
> **successful network handshake** with the server (currently the LAN server at
> `192.168.1.11`).

See [`ARCHITECTURE.md`](ARCHITECTURE.md) for the reverse-engineering notes that
back the design.

## Status

| Component | State |
|-----------|-------|
| `openstar-protocol` | length-prefixed framing + opcodes, unit-tested. Exact header is **provisional** pending decompilation of the send path. |
| `openstar-net` | TCP connect to the configured server, `TCP_NODELAY` (as in the binary), ClientHello/ServerHello handshake state machine, unit-tested. |
| `openstar-client` | winit window + Vulkan 1.3 (ash, dynamic rendering) + egui login form wired to the net layer. |

## Build & run

Requires a recent stable Rust toolchain and a Vulkan runtime (`vulkan-1.dll`,
already present on this machine). No Vulkan **SDK** is needed — the client loads
the loader at runtime.

```sh
# everything
cargo build --workspace
cargo test  --workspace

# the GUI client (reads config/client.toml)
cargo run -p openstar-client

# headless handshake probe (no GPU needed)
cargo run -p openstar-net --example handshake
cargo run -p openstar-net --example handshake -- 192.168.1.11 6600
```

## Configuration

`config/client.toml` controls the server target:

```toml
host = "192.168.1.11"
port = 6600            # PROVISIONAL — set to your server emulator's realm port
protocol_version = 1   # PROVISIONAL
connect_timeout_ms = 5000
```

The GUI also lets you edit host/port before connecting.

## What "successful handshake" means right now

`openstar-net` opens the TCP connection, disables Nagle (matching
`CNetworkDriverIOCompletion::CreateSocket`), sends a `ClientHello`, and expects a
`ServerHello`. Reaching **Connected** proves the transport + framing round-trip.
The exact bytes each side expects still have to be matched against the recovered
protocol (see the "PROVISIONAL" items in `ARCHITECTURE.md`) and against whatever
your server emulator implements.
