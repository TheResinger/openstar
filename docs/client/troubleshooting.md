# Troubleshooting

## The client exits at the start

It cannot mount the game data, or `config/client.toml` does not parse. The error names the folder it looked in and where that
setting came from. Check that `data_path` is the `Patch` folder itself, and that its backslashes are in single quotes.

## Logs and crashes

Each run writes a log, and a crash adds a `.crash.txt` file beside it. The ten newest of each are kept:

| System | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\Openstar\logs` |
| Linux | `~/.local/state/openstar/logs` |

Attach both to a [bug report](https://github.com/TheResinger/openstar/issues). Look through them first: they can hold folder
names and character names.

## The controller does nothing

- The window must have the focus.
- `enabled` must be `true` in `Openstar.Controller.toml`.
- Only one controller is used at a time.
- Release 0.2.1 and older have no controller support.

## An addon does not load

- Its folder must hold `toc.xml` directly, not one folder further down.
- `APIVersion` in `toc.xml` must be 16.
- It must be on in the Options screen's addon list, which also shows an addon's errors.

Developer switches, such as screenshots without a server, are in [](../agents/debugging.md).
