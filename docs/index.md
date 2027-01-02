# Openstar

Openstar is a from-scratch reimplementation of the **WildStar** game client, in Rust with a Vulkan renderer. It runs the game's
own interface, addons included, and it can be played with a controller.

It ships no game data. You need the `Patch` folder of a WildStar install, and a WildStar-compatible server to log in to.

- **Playing:** start with [installing the client](client/install.md), then see [the controller](client/controller.md).
- **Writing addons:** start with [your first addon](lua/first-addon.md). Controller settings and button pictures are in
  [`OpenstarControllerLib`](CONTROLLER_ADDON.md), and every other name is in the [reference](lua/reference/index.md).
- **Working on the client:** start with [the architecture](internals/architecture.md). The protocol and the game's rules are
  in [`spec/`](../spec/README.md) in the repository.

Across these pages, **PROVISIONAL** marks a best guess that is not confirmed against the original client.

```{toctree}
:caption: The client
:hidden:

client/install
client/configuration
client/controller
client/addons
client/plugins
client/troubleshooting
```

```{toctree}
:caption: Lua addons
:hidden:

lua/first-addon
lua/environment
lua/events
Controller library <CONTROLLER_ADDON>
lua/reference/index
```

```{toctree}
:caption: Inside Openstar
:hidden:

Architecture <internals/architecture>
internals/contributing
World loading <WORLD_LOADING>
Characters <CHARACTERS>
Key bindings <CONTROLS>
Controller design <CONTROLLER>
Options settings <OPTIONS_SETTINGS>
Archive format <ARCHIVE_FORMAT>
Lua host <LUA_API>
internals/plugins
internals/vr-plugin
internals/roadmaps
internals/documentation
```
