# VR as a plugin

The plan for turning [openstar-vr](https://github.com/Dawiss2/openstar-vr), a fork that plays in a headset, into a
[plugin](plugins.md) players download. **Status: a plan. Of it only the plugin loader is built.** It was made from the fork's
0.2.1-vr.1 (`466b0c8`); the names below are files of that fork.

## The line between the two

Openstar draws, and knows the game. The plugin knows the headset, and what a hand means. So:

- Openstar names no OpenXR, and without a plugin it draws and plays as before.
- The plugin records no drawing commands. What it needs drawn it describes, and Openstar draws it. A change to the renderer then
  does not break it.
- The plugin acts through the calls a key or the mouse would end in, and sends the server nothing itself.

## What goes where

| The fork's | Goes to | Because |
|---|---|---|
| `Lens` in `backdrop.rs`, the views in `renderer.rs`, `scene.rs` and its passes | Openstar | Any second view needs them |
| `eye_pass.rs`: coarser shading at the edges | Openstar | It is part of the scene's pass. The plugin gives the lenses and hidden areas |
| `signs.rs`, `Place` in `crates/ui`: UI that stands in the world | Openstar | It uses the UI's quads and the scene's depth |
| `arms.rs`, `bodies.rs`: the figure's arms, and the units' limbs | Openstar | They work on skinning matrices. The plugin gives where the hands are and how the fingers bend |
| `xr.rs`, `marks.rs`, `steady.rs` | Plugin | OpenXR, its layers, and the controllers' poses |
| `hands.rs`, `swings.rs`, `wheel.rs`, `senses.rs`, `hud.rs` | Plugin | What the controllers mean. They need little or nothing of the client |
| `physical.rs`, `fingers.rs` | Plugin | They need the triangles and limbs near the hands, which Openstar hands over |
| `headset.rs` | Both | The cameras go to Openstar, the seat and the panel's place to the plugin |
| `wearing.rs` | Plugin | Rewritten over the calls below: it now reaches into `App`, `WorldSession` and `Units` |
| `headset_page/`, `crates/lua/src/vr.rs` | Plugin | Its addons and settings, which Openstar loads from the plugin's folder |
| `sham_fight.rs` | Openstar, apart from this | A made-up fight offline is of use without a headset |

## Pull requests to Openstar

Each stands alone and leaves the window's picture as it was: compare captures from before and after.

1. What has nothing to do with VR: the clean exit on Wayland and making the user's folder (`abdbfcf`).
2. `Lens`, and every pass taking its projection from the camera.
3. More than one view in a frame, each into an image of its own, and the UI laid out and drawn at a size other than the
   window's. With a switch that draws two eyes side by side with no headset, so that it can be captured and tested.
4. The UI that stands in the world.
5. The arms that reach for given places.

Coarser shading comes after these, as it only makes them faster.

## What the interface gains

**The headset**, after pull request 3. The plugin offers these functions and Openstar calls them:

| Call | When |
|---|---|
| Make the Vulkan instance, name the graphics card, make the device | At the start, in place of Openstar's own. `XR_KHR_vulkan_enable2` wants it so, and it is why plugins load before the renderer |
| Start, with the device, the queue and the colour format | Once. Gives the images of the eyes and the panel, and their sizes |
| Begin a frame | Before the scene is brought up to now. It waits for the headset, which sets the pace, and gives each eye's place and lens, and the images to draw to |
| End a frame | After the submit |
| Whether the headset is gone | Each frame: Openstar goes on in the window |

All of them come on the main thread, which also does every submit. OpenXR may use the queue in some of them, and a Vulkan queue
is for one thread at a time.

If the plugin cannot reach a headset, Openstar says so in the log and plays in the window.

**The game**, for `wearing.rs`. This is about all it uses now:

- *Ask:* the player's place, facing, weapon and state; the target; which units are near, and whether each is alive and hostile;
  the first unit along a ray; the blows dealt and taken; whether a window covers the world or is under the mouse.
- *Do:* press and release an input action; move, click and scroll the mouse; target a unit, or interact with it; turn; go in and
  out of first person; aim a ground spell along a ray and cast it.
- *Share:* settings as console variables, and events to and from the plugin's own addons.

Structs carry places as metres in the world, and say in which space they are.

## Open

- Whether the plugin has its own repository. It can be built against `openstar-plugin-api` by git revision.
- Logging in and chat need the keyboard.
- Windows is untested with a headset.
- Players must be told that the plugin follows Openstar's versions: while the interface grows, each release needs its own.
