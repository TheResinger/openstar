# Plugins

A plugin adds to Openstar what an addon cannot. Addons are Lua and change the game's windows; a plugin is a native library.
Openstar comes with none: you download the ones you want.

**A plugin can do anything Openstar can**, which includes reading what you type on the login screen and the files of your user.
Only install plugins from people you trust.

## Install one

1. Put the plugin's folder in a folder named `plugins` next to the program:

   ```text
   openstar.exe
   plugins/
     hello/
       plugin.toml
       hello_plugin.dll
   ```

2. Name that folder in `config/client.toml`, above any line in `[brackets]`:

   ```toml
   plugins = ["hello"]
   ```

3. Start Openstar. The log has a line for each plugin: that it runs, or why it was not loaded.

A plugin that is installed but not named is not loaded. To turn one off, take its name out again.

## When it is not loaded

| The log says | What to do |
|---|---|
| `it is for plugin interface 2, and this client has 1` | The plugin and Openstar are of different ages: update the older one |
| `cannot read …plugin.toml` | The name in `client.toml` is not that of a folder in `plugins`, or the files are one folder too deep |
| `cannot load …` | A file is missing, or the plugin is for another system |

If Openstar crashes with a plugin, try without it before you report the crash.
