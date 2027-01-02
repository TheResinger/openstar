# The Lua environment

Addons run in Lua 5.1 with what the original client leaves of it. All addons share one Lua state, so a name that is not
`local` is seen by every other addon.

| Library | |
|---|---|
| `string`, `table`, `math` | As in Lua 5.1 |
| `bit32` | As in Lua 5.2 |
| `os` | Only `clock`, `date`, `difftime` and `time` |
| `debug` | Only `traceback`, `getinfo`, `getlocal` and `gethook`; the original client has all of it |
| `package`, `require` | Lua files and the game's libraries; no native modules |
| `io`, `coroutine` | Not there |

A handler that runs longer than 15 seconds is stopped with an error.

## The game's libraries

Ask for the ones you use at the top of the script, as the stock addons do:

```lua
require "GameLib"
require "Unit"
```

Names follow a pattern that tells the type: `bShown`, `nCount`, `fSeconds`, `strName`, `tData` for a table, `arNames` for a
list, `wndMain` for a window, `eReason` or `CodeEnum...` for an enum.

## An addon's life

| Method | Called |
|---|---|
| `OnLoad` | Once all scripts have run and the addons this one depends on are loaded |
| `OnDependencyError(strDependency, strError)` | When one of them is missing or failed; return true to load without it |
| `OnRestore(eLevel, tData)` | After loading, with what `OnSave` gave |
| `OnSave(eLevel)` | When the interface closes; return a table to keep |
| `OnConfigure` | From the Options screen's button, if the addon registered with `bHasConfigure` |

Dependencies are the fourth argument of `Apollo.RegisterAddon(tAddon, bHasConfigure, strConfigureText, tDependencies)`, and their
names must match in upper and lower case.

After its eleventh error an addon is suspended and its windows are closed.

The details, with their sources in the original client, are in [](../LUA_API.md).
