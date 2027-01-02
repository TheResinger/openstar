# Installing

You need:

- Windows, or Linux (a Steam Deck too), on a 64-bit PC;
- a graphics driver with Vulkan 1.3;
- the `Patch` folder of an existing WildStar install;
- the address of a WildStar-compatible server, and an account on it.

## From a release

1. Download the package for your system from the [releases](https://github.com/TheResinger/openstar/releases) and unpack it.
2. Put the `Patch` folder next to the `openstar` program, or name the folder it is in with `data_path` in
   `config/client.toml`.
3. Set the server's address as `host` in the same file ([all its settings](configuration.md)).
4. Start `openstar` from the folder you unpacked: it reads `config/client.toml` from the folder it runs in.

Music needs one more file of the install: `WildStar64.exe`, in a `Client64` folder next to `Patch`.

## From source

You need stable Rust. No Vulkan SDK or shader compiler is needed. On Linux, install the ALSA and udev headers first
(`libasound2-dev` and `libudev-dev` on Debian and Ubuntu).

A Mac with Apple silicon runs it too, but that is not finished and has no release package. Install MoltenVK first, which
gives it Vulkan: `brew install vulkan-loader molten-vk`.

```sh
git clone https://github.com/TheResinger/openstar.git
cd openstar
cargo run --release -p openstar-client
```

It reads `config/client.toml` in the repository.

## First steps in the world

The game's default keys apply, and so do the rebinds you saved on the server. W, A, S and D move, Space jumps and the wheel
zooms. Dragging with the right mouse button turns the character, with the left it looks around. F8 opens the client's log and
F9 the Lua profiler.
