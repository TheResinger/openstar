# Plugins

What a plugin is to the client, how to write one, and what the interface is to become. [](../client/plugins.md) is for players.

**Status: the loader is built, with a log, a call before each frame and one at the end. Nothing else of the client can be
reached yet.** The real client has no plugins, so all of this is ours and none of it belongs in `spec/`.

## How it works

- `crates/plugin-api` is the interface: C structs and functions, no dependencies. Rust has no stable binary interface, so with
  Rust's own types a plugin would have to be built by the same compiler as the client.
- `crates/plugins` reads the manifests and loads the libraries. The windowed client loads them as it starts, before there is a
  window or a Vulkan device. The headless client and the dev tools load none.
- Only plugins named in `config/client.toml` are loaded. The manifest is checked first, as opening a library already runs code
  of its.
- Every call comes on the main thread. Plugins are stopped in the reverse of the order they started in, and a library is never
  unloaded.
- A plugin that cannot be loaded is logged and left out. One that crashes takes the client with it.

## Write one

A plugin is a folder with a `plugin.toml` and a library:

```toml
name = "Hello"
version = "1.0.0"
description = "Says hello in the log."
api = 1                     # openstar_plugin_api::API_VERSION
library = "hello_plugin"    # hello_plugin.dll on Windows, libhello_plugin.so on Linux
```

The library exports `openstar_plugin_start`, which fills in what it wants called. The example in
`crates/plugins/examples/hello` is all of one. To try it:

```sh
cargo build -p openstar-plugins --example hello_plugin
```

Then put `target/debug/examples/hello_plugin.dll` and the example's `plugin.toml` in `target/debug/plugins/hello`, and name `hello`
in `config/client.toml`.

On Windows the libraries a plugin needs may lie in its folder. On Linux it needs a run path of `$ORIGIN` for that.

## The interface's version

`API_VERSION` goes up with every change to the interface, and a plugin for another version is not loaded. While the interface
still grows with the first plugins that is the simplest thing that is safe. Once it has settled, versions that only add to it can
be let in.

The first plugin to need more is VR: [](vr-plugin.md) has what it will add.
