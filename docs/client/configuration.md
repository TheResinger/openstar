# Configuration

`config/client.toml` holds the server and the place of the game data:

```toml
host = "localhost"   # the server
port = 23115         # realm server
sts_port = 6600      # STS (login) server
connect_timeout_ms = 5000

# The WildStar "Patch" folder. Unset or empty: a "Patch" folder next to the program.
data_path = "C:/Games/WildStar/Patch"
```

Write Windows paths with forward slashes, or in single quotes (`'D:\WildStar\Patch'`). In double quotes, TOML takes a backslash
as the start of an escape sequence.

The environment variable `OPENSTAR_DATA_PATH` overrides `data_path`.

`plugins` names the [plugins](plugins.md) to load. There are none to begin with.

## A server for one run

```sh
openstar --host game.example --port 23115 --sts-port 6600
```

What you leave out keeps its configured value. Nothing is saved unless you click **Save** in the Server panel.

## Where your settings are

Openstar uses the same user folder as the original client, so settings, addons and their saved data carry over between the two:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\NCSOFT\WildStar` |
| Linux | `$XDG_DATA_HOME/WildStar`, else `~/.local/share/WildStar` |

Set `OPENSTAR_USER_DIR` to use another folder, for instance to try addons without touching your own settings.

The controller has a file of its own there ([the controller](controller.md)). Key bindings are saved to the server. What each
setting of the Options screen does, and which do nothing yet, is in [](../OPTIONS_SETTINGS.md).
