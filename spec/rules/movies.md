---
title: Movies (Bink 2 videos in windows and on the whole screen)
status: partial
date: 2026-12-24
client_functions:
  - FUN_140001eb0
  - FUN_140001fd0
  - FUN_1400020a0
  - FUN_1400021b0
  - FUN_140002230
  - FUN_140002470
  - FUN_1400024b0
  - FUN_140002680
  - FUN_1400027c0
  - FUN_140002870
  - FUN_140002c90
  - FUN_140002d40
  - FUN_140002e60
  - FUN_140002ed0
  - FUN_140003460
  - FUN_140003500
  - FUN_14001c590
  - FUN_14001c660
  - FUN_14001c730
  - FUN_14001c830
  - FUN_14001c8c0
  - FUN_14001ca90
  - FUN_14001cbc0
  - FUN_14001cd00
  - FUN_14001cf60
  - FUN_140021f40
  - FUN_140021fb0
  - FUN_140051cc0
  - FUN_140052d10
  - FUN_140052e10
  - FUN_1400531c0
  - FUN_140182490
  - FUN_140182f80
  - FUN_140183b40
  - FUN_140183fd0
  - FUN_140508e50
  - FUN_140508f90
  - FUN_1405090d0
  - FUN_1405091b0
  - FUN_140509470
  - FUN_140509d30
client_tables:
  - BinkMovie.tbl
  - BinkMovieSubtitle.tbl
  - GameFormula.tbl
  - LocalizedText.tbl
  - SoundContext.tbl
  - SoundStates.tbl
---

# Movies

The client's videos are Bink 2 files (`.bk2`). It plays them in two places: in a window of the UI (`Apollo.BinkWindow`,
form class `Movie`; the class and path pages of character create) and on the whole screen (the logos and the trailer of
a first start, and the story intro of a new character). Both hold the same player object. Read from the disassembly of
build 16042 (`[code]`), its tables and files (`[table]`, `[file]`), its shaders (`[shader]`) and the stock addons
(`[lua]`, `[xml]`). What the client leaves to the video library (`bink2w64.dll`) was not looked at: where it matters,
the text says so.

## 1. The files `[file]`

Seventeen files under `Art\Cinematics\Zones`, all `KB2i`, 30 frames a second, without alpha:

| files | size | frames | audio tracks (48 kHz stereo) |
|---|---|---|---|
| `CHSelect\CHSelect_class_*.bk2` (6), `CHSelect\CHSelect_Path_*.bk2` (4) | 720x405 | 486 to 632 | none |
| `Launch\NCSoft_logo.bk2`, `Launch\Carbine_logo.bk2` | 1920x1080 | 83, 89 | 0 |
| `Launch\StoryTrailer.bk2` (in the localised archive) | 1920x1080 | 2345 | 0 |
| `Exile_ArcShip\...\Cine_ExileArkShip_StoryIntro.bk2` | 1920x1080 | 1559 | 0, 1, 2 |
| `Dominion_ArcShip\...\Cine_DominionArkShip_StoryIntro.bk2` | 1920x1080 | 1742 | 0, 1, 2 |

`Launch\NCSoft_Carbine_logo.bk2` and `Launch\LaunchTrailer.bk2` are not in the table and nothing names them. The luma of
the files goes from 0 to 255, with black at 0: they are full range, not the 16 to 235 of video.

## 2. The player `[code]`

Its state is at `+0x40`: 2 open, 3 the first frame asked for, 4 a frame is there, 5 failed or closed, 6 over.

- **Opening** (`FUN_140002870`): the library is told the track IDs to decode (`BinkSetSoundTrack`), at least one: a
  player given no list plays track 0, one given an empty list none. The file is opened, each track set to the volume
  (§6), and two threads decode it (one per processor, two at most). A path that is not there gives state 5.
- **Starting**: a movie only starts when it is first drawn (`FUN_140002c90`, `0x140509d50`): that asks for the first frame
  and sets state 3. One in a window that is never shown stays at 2.
- **A frame** (`FUN_140002d40`), called once per frame of the client: nothing while the library says the next one is not
  due (`BinkWait`). Then the decoded frame is waited for, up to a second; while the library says it is late
  (`BinkShouldSkip`) it is dropped and the next one decoded; what is left is copied to the textures (state 4) and the
  next one started. How late is late is the library's. **PROVISIONAL**: Openstar drops a frame when the one after it is
  due.
- **The end** (`FUN_140002e60`): after a frame the client compares the library's next frame number with the number of
  frames. When they are the same a movie that does not loop is over (state 6): **its last frame is never shown**. One
  that loops goes on, the library told in advance (`BinkSetWillLoop`) so that it is seamless.
- **Stopping** (`FUN_140001fd0`): paused, closed, state 6.
- Pausing is the library's (`BinkPause`) and stops the sound and the frames.

## 3. The picture `[code][shader]`

**Where.** `FUN_140509d30` for a window and `FUN_14001cf60` for the screen reckon alike, in the target's pixels, with `w` the
movie's width and `h` its height **less one**:

```
sx = W / w;  sy = H / h;  x = y = 0
if keep the aspect:                       (always on the screen)
    if sx < sy:  y = (H - sx * h) / 2;  sy = sx
    else:        x = (W - sy * w) / 2;  sx = sy
picture = [x, y] .. [x + sx * w, y + sy * (h + 1)]
```

so it is the largest that fits, in the middle, one line taller than reckoned. The texture coordinates run over `w` by `h`,
leaving out the last line.

**Colour.** `Shaders\BinkPS` samples Y (t0), Cr (t1) and Cb (t2), each plane a texture of one channel, the chroma ones half
the size each way, and gives `Y * c4 + Cr * c1 + Cb * c2 + c3`, times `c0`, which is white; alpha is 1, or the fourth
plane's in the variant for movies that have one. `FUN_140002ed0` has two sets of constants and takes the first when bit
0x10 is set in what the library says of the open file (`+0x20`):

| | c4 | c1 (Cr) | c2 (Cb) | c3 |
|---|---|---|---|---|
| bit 0x10: full range BT.601 | 1 | 1.402, -0.71414, 0 | 0, -0.34414, 1.772 | -0.703749, 0.531215, -0.889475 |
| else: video range BT.601 | 1.164124 | 1.595795, -0.813477, 0 | 0, -0.391449, 2.017822 | -0.874069, 0.531782, -1.085911 |

Every file has bit 0x10 set in its header's video flags (`+0x24`) and full-range luma. That this is the bit the client
tests is **PROVISIONAL**: the library puts it there.

**A window's** picture is drawn into a texture of the window's size, clear elsewhere, and that is drawn over the window
through `Shaders\UIOverlayMaskPS` with two more textures, `SetOverlay`'s (clear by default) and `SetMask`'s (black and
opaque by default):

```
a   = movie.a >= 1 ? movie.a : saturate(4 * dot(movie.rgb, (0.2126, 0.7152, 0.0722)))
rgb = lerp(movie.rgb, overlay.rgb, overlay.a)
out = (rgb, a * mask.a) * the window's opacity
```

so nothing is drawn beside a picture that does not fill its window. The texture is drawn anew when a movie's frame changed
while it plays, when the window's size changes, and by the natives that say so (`+0x400`). A movie that is over is not
drawn anew by itself, so the window goes on showing its last picture; drawn anew it is empty, unless it holds the last
frame. **PROVISIONAL**: Openstar does both draws in one, which is the same but for a mask's or an overlay's
half-transparent texels; no stock form has either. The filtering is taken to be linear.

## 4. `Apollo.BinkWindow` `[code][xml][lua]`

Vtable `0x140b6a440`, over a class (`0x140b5e190`, `Apollo.MovieWindow`) no form can name. Form attributes
(`FUN_140182f80`), natives (`0x140c599d0`) and what they start as (`FUN_140182490`):

| attribute | native | field | default |
|---|---|---|---|
| `Movie` | `SetMovie(strPath)` | `+0x408` | none |
| `AudioTrack` | `SetAudioTrack(strTracks)` | `+0x410` | none |
| `MovieWidth` | `SetExpectedMovieWidth(n)` | `+0x418` | 144 |
| `MovieHeight` | `SetExpectedMovieHeight(n)` | `+0x41c` | 96 |
| `Looping` | `SetLooping(b)` | `+0x420` | 0 |
| `HoldLastFrame` | `SetHoldLastFrame(b)` | `+0x424` | 0 |
| `DefaultAudioTrack` | `SetDefaultLanguageAudioTrack(b)` | `+0x428` | 1 |
| `MaintainAspectRatio` | `SetMaintainAspectRatio(b)` | `+0x42c` | 1 |
| `Overlay`, `Mask` | `SetOverlay(strTexture)`, `SetMask(strTexture)` | `+0x448`, `+0x458` | see §3 |

- Both `SetExpectedMovie...` names have one function, which sets the height. The class uses neither size.
- A form's window calls `Play` once its attributes are read, so a movie the form names is opened with it.
- `Play()` (`FUN_1405091b0`) starts `SetMovie`'s movie from the beginning with the tracks, looping and holding as they are
  set then; setting them later is for the next `Play`. The tracks are every whole number in `strTracks`, whatever is between
  them, then the language's (§6) when that is on.
- `Pause()`, `Resume()`. `IsPlaying()` is true in the states 2 to 4: from `Play` until the end, also while paused.
- `Finish()` stops it without an event.
- `MovieFinished(strPath)` fires when it runs out by itself (`FUN_140508e50`), if the window's own shown flag is set and it and
  the windows above it are not faded out, or it is due to be drawn anew, as one that is not being drawn is.
- A window that is hidden after its movie started goes on playing it.

Only `Character.xml` has such windows, one on the class page and one on the path page: looping, in the aspect, silent as
the files have no sound. `Character.lua` calls `SetMovie`, `Play` and `Finish`. Its `HelperStopMovie` runs once the page is
changed, so going from the class page to the path page finishes the path page's movie and leaves the class page's
playing, unseen.

## 5. On the whole screen `[code][table]`

A screen of its own (`FUN_14001c590`, vtable `0x140b552f0`) plays one `BinkMovie.tbl` row (`FUN_14001ca90`), black around the
picture. `flags`:

| bit | meaning |
|---|---|
| 0x01 | the cursor shows (`UI\Cursors\Point.tex`) |
| 0x02 | it cannot be skipped |
| 0x04 | it holds its last frame |
| 0x08 | the space bar skips it, too |
| 0x10 | it pauses while the window is not active |
| 0x20 | it has a track per language (§6); else track 0 is played |
| 0x40 | subtitles whatever `draw.subtitles` says |

| ID | movie | flags |
|---|---|---|
| 1 | `Carbine_logo` | 0x08 |
| 2 | `NCSoft_logo` | 0x08 |
| 3 | `StoryTrailer` | 0x08 |
| 4 | `Cine_ExileArkShip_StoryIntro` | 0x2c |
| 5 | `Cine_DominionArkShip_StoryIntro` | 0x2c |

- **Skipping** (`FUN_14001cbc0`): Escape going down ends it, and the space bar with flag 8, unless flag 2 is set.
- **When it is over**, skipped or could not be opened, the screen calls what it was given to call, on its next frame.
- **Subtitles** (`FUN_14001cd00`): `BinkMovieSubtitle.tbl` rows of the movie, in the table's order, which is by movie and time
  (found by bisection). Time is `frame number * 1000 / frame rate`, whole, the first frame being 1. A row's
  `localizedTextIdDisplayText` shows once the time is more than its `delayMs`, until the next row's; 0 clears it. Movies 3, 4
  and 5 have them (35, 16 and 23 rows). They need `draw.subtitles`, which is off by default.
- They are drawn (`FUN_14001cf60`) white, centred at the bottom of the window less 10 pixels, broken at words, in `Cube Offc
  Cond` of size `30 * scale` rounded, `scale` being the picture's. **PROVISIONAL**: that the size is in pixels, and that the
  font's style (0x10) is the shadow of the UI's fonts.
- **Sound state**: `SoundContext` 158 as it comes up (`FUN_14001c730`) and 159 as it goes (`FUN_14001c660`), of type 3: the
  `SoundStates` rows 305 and 304, both of group 1227356799. The first takes the bus everything plays into down
  96 dB over half a second, the second lets it back ([audio.md](audio.md) §3.5): the music goes on unheard. A movie's own sound
  does not go through it (§6).

**At the start** (`FUN_1400531c0`): with the console variable `app.introVideoPlayedStory` set, the login screen. Without it,
movie 2, then 1, then 3 (`FUN_140052d10`), each when the one before is over, then the login screen; and the variable is set
in the machine's settings, so they play until they were seen, or skipped, once. The Chinese client (`DAT_140c635f0 + 0x1708`
= 1, `FUN_140052e10`) shows pictures instead (`UI\Screens\UI_CRB_AntiAddictionScreen.tex` for 3 s, the trailer under the same
variable, and the Carbine, NCSoft and Giant splash screens for 3.25 s each). Openstar does not have that one.

**The story intro** (`FUN_140021fb0`): when a character was created (0x00DC, result 3) from a `CharacterCreation.tbl` row whose
`characterCreationStartEnum` is neither 3 (Nexus) nor 5 (Level50), and only then: not when it is selected on the list later.
`factionId` 166 (Dominion) gets movie 5, 167 (Exiles) movie 4, any other no movie. The character screen is hidden for good
(`+0x28` = 4), and the world is asked for (0x07DD, `FUN_140021f40` to `FUN_140023400`) once the movie is over or skipped, so the
server hears nothing meanwhile. A movie screen that cannot be set up is left out.

## 6. Sound `[code]`

- **Language track** (`FUN_14001c8c0`, `FUN_1405091b0`), by the `Language.tbl` ID of the client's text file: 2 for German (2), 1
  for French (3), 0 for the rest.
- **Volume**: `sound.volumeMaster` * X * `GameFormula` 1125 `datafloat0` (1; 0.5 without the row), in the library's steps
  of 1/32768 and at most twice the file's level; 0 when the sound engine says it is off (vtable `+0`). X is
  `sound.volumeMovie` on the whole screen, read once as the movie opens, but **`sound.volumeUI`** in a window
  (`FUN_1405090d0`), followed while it plays (`FUN_140508e50`).
- The sound goes to the device by itself, past the sound engine and its buses (`BinkOpenDirectSound`).

## 7. In Openstar

`crates/rules/src/movies.rs` has the rules, `crates/vfs/src/bink.rs` the files (over the `bink2` crate, `NOTICE.md`),
`crates/ui/src/movie.rs` and `crates/lua/src/movie_window.rs` the window class, `crates/client/src/movies.rs` the player,
`cinematic.rs` the whole screen, `ui_movie.rs` the shaders, and `crates/audio/src/stream.rs` the sound, which goes through our
mixer so that the settings that silence it reach it, too. The picture follows the clock and is put right when it is more
than 40 ms from the sound that is heard.

## Open

- What the library does: when a frame counts as late, and how it keeps picture and sound together.
- What a movie's sound does while the client is silenced or in the background: `sound.mute` and `sound.playInBackground`
  silence it here with everything else.
- The Chinese client's start.
