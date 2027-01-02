# Installing addons

Openstar runs the game's own interface addons and those written for the original client.

1. Open the `Addons` folder in [your user folder](configuration.md#where-your-settings-are).
2. Unpack the addon there, so that its `toc.xml` is at `Addons/<the addon>/toc.xml`.
3. Enter the world, or type `/reloadui` if you are in it.

If you have the original client on the same computer, its addons are already there.

The Options screen lists the addons and turns them on and off. An addon made for another version of the game than API version 16
is skipped as out of date, unless you tell the Options screen to load it.

Most of what addons call is built, but not all: the [reference](../lua/reference/index.md) says which. An addon that fails
raises the game's own error window, which names the function. To write one, see [](../lua/first-addon.md).
