---
topic: login-and-realm-select
title: The login, error and realm-select screens and the moves between the screens before the world
status: derived
date: 2026-12-24
client_functions: [FUN_140036bf0, FUN_1400367f0, FUN_140036cf0, FUN_140037000, FUN_1400370d0, FUN_140037220, FUN_140037b70, FUN_140037db0, FUN_140037f30, FUN_140038120, FUN_1400383a0, FUN_1400384b0, FUN_140038570, FUN_140038870, FUN_140038a90, FUN_140038bd0, FUN_140038c80, FUN_140038e90, FUN_140039060, FUN_140039220, FUN_140039380, FUN_1400395e0, FUN_140039aa0, FUN_140039cb0, FUN_140039d90, FUN_140039dd0, FUN_140039e20, FUN_140039f70, FUN_140039fe0, FUN_14003a030, FUN_14003a380, FUN_14003a400, FUN_14003a620, FUN_140041e90, FUN_140042260, FUN_14002ce60, FUN_14002d4b0, FUN_140033780, FUN_140033be0, FUN_140033c40, FUN_140033d60, FUN_1400481b0, FUN_140015ec0, FUN_140014d30, FUN_140045760, FUN_1400458f0, FUN_140045990, FUN_140045a00, FUN_140045a70, FUN_140045b70, FUN_140045e30, FUN_1400461e0, FUN_140046340, FUN_140046750, FUN_140047e50, FUN_1400b2f20, FUN_1400b3070, FUN_1400b3570, FUN_1403b6a80]
tables: [LocalizedText.tbl, SoundContext.tbl, RealmDataCenter.tbl, GameFormula.tbl]
opcodes: [0x0003, 0x0241, 0x036A, 0x03DB, 0x03E1, 0x058F, 0x0591, 0x0592, 0x0594, 0x063D, 0x0715, 0x0717, 0x0761, 0x0763, 0x07A1, 0x07A4, 0x07DF, 0x07E0]
---

# The login, error and realm-select screens

Read from the executable (pseudocode, and disassembly where a function was not decompiled), the forms
`UI/ClientLoginForms.xml` and `UI/PreGame/*`, and the stock addons `Login`, `Credits` and `RealmSelect`. Texts are
`LocalizedText.tbl` ids with their en-US text.

## 1. Screens

Each screen is an object with a virtual table; the current one takes the window's messages, the connection's and the
platform's events, and draws each frame.

| Screen | Set up by | Virtual table | Strata | Addons |
|---|---|---|---|---|
| Login (`DAT_140c66e30`) | `FUN_1400367f0`, `FUN_140036bf0` | `0x140b55770` | `Top`, `Login` | Login, Credits |
| Realm select (`DAT_140c66e40`) | `FUN_140045580`, `FUN_140045760(connection)` | `0x140b55940` | `Realm`, `DefaultStratum` | RealmSelect |
| Character (`DAT_140c66da8`) | `FUN_140020730`, `FUN_140020bc0(connection)` | `0x140b55380` | see `docs/LUA_API.md` §5 | |
| Error | `FUN_140033780(text, next)` | `0x140b55540`, out of the world `0x140b555d0` | `ErrorScreen`, `DefaultStratum` | none |

Slots: `+0x30` frame, `+0x48` window message (0: taken, the windows do not see it), `+0x50` connection lost, `+0x58`
network message, `+0x60` platform event, `+0x80` register the screen's natives, `+0x88` after the addons loaded
`[code]`. `FUN_14003e380(screen, next)` puts `next` in a screen's place `[code]`.

## 2. The login screen

### 2.1 State (`+0xa8`)

| State | Meaning | Left by |
|---|---|---|
| 0 | the form can be used | signing in |
| 1 | the one-time password's keypad is up | submit, cancel |
| 3 | signing in with the platform | platform event 0xE (token) -> 5; a failure -> 0 |
| 5 | connecting to the login server (`FUN_140039380`) | its 0x0003 -> 6, 0x0592 sent (`FUN_14003a620`) |
| 6 | 0x0592 sent | 0x0591 -> 9; 0x063D -> 0 |
| 7, 8 | as 5 and 6 without the platform (`DAT_140c635f0 + 0x170c == 1`) | |
| 9 | logged in; the account's settings are opened (`FUN_1400114e0`) | 0x03DB -> 10 (`FUN_140037f30`) |
| 10 | connecting to the realm | its 0x0003 -> 11 (`FUN_140038120`): 0x058F, then the character screen |
| 11 | being left | |

Only the login server's hello is checked for the build and the message table (`FUN_140037b70`); a realm's is not
(`FUN_140038120`, `FUN_140046340`) `[code]`.

### 2.2 `LoginWindow` and its settings

`FUN_1400395e0` loads the form `LoginWindow` of `UI/ClientLoginForms.xml` once the addons are loaded `[code]`:

- The check box `Save` shows `login.saveAccount` (bool, off, home layer User), `SaveIP` shows `login.saveIp` (bool, on)
  `[code]`.
- With `login.saveAccount` on, `Account` starts with `login.account` (string, layer User) and the focus is on
  `Password`; otherwise it is empty and has the focus `[code]`.
- `AuthString` is `"<platform server> -- <login server>"`, and every frame that, after "Cannot connect to NCSoft login
  services -- " (0x60FFC) while there is no connection to the platform's server, which the client makes at its start
  (`FUN_140036cf0`) `[code]`. `CapsLockIndicator` is shown while Caps Lock is on `[code]`.
- Under Steam (`DAT_140c63630`) `Account` gives way to `AccountInputDisabled` and `SteamIndicator` `[code]`.

`login.account` is also set to the account at each login that goes through (`FUN_1400114e0`), and `login.realm` (string,
layer Account) to the realm joined (`FUN_140011800`) `[code]`. In the settings files a string is bare, or in quotes with
`\\` escapes when it holds a blank or a quote (`FUN_14019afe0`); a real client's files read
`login.realm="Halon Ring (Sandbox - US East)"` `[data]`.

### 2.3 Its handlers (globals table `0x140c56540`, 23)

Those up to `OnSaveIpCheck` do nothing unless the state is 0, but for `OnLoginEscape`; the `OnOtpAuth*` ones nothing
unless it is 1 `[code]`.

| Handler | Function | What it does |
|---|---|---|
| `OnLoginReturn` | `FUN_140039aa0` | sets `login.saveAccount`, and `login.account` to the name (or to nothing, unsaved); with both boxes filled signs in: state 3, `NetworkStatus("Authenticating")` |
| `OnLoginTab` | `FUN_140039cb0` | focus to `Password` from `Account`, else to `Account` |
| `OnLoginEscape` | `FUN_140039d90` | the Exit button: closes the window |
| `OnLoginOptions` | `FUN_140039dd0` | opens the Options screen, fires `HideCredits` |
| `OnLoginSaveCheck` | `FUN_140039e20` | sets `login.saveAccount`; off, empties `login.account` |
| `OnSaveIpCheck` | `FUN_140039f70` | sets `login.saveIp` |
| `OnEULA` | `FUN_140041e90` | see 2.6 |
| `OnCredits` | `FUN_140041e30` | fires `ShowCredits` |
| `OnOtpAuthInputA` .. `J` | `FUN_140038c80` | adds the key's digit to the code and a `*` to `AuthOutputText`, shows `AuthOutputBackspace` |
| `OnOtpAuthBackspace` | `FUN_140038e90` | takes one of each off; the button goes with the last |
| `OnOtpAuthSubmit` | `FUN_140039fe0` | sends the code; `RememberIPAddress` goes with it; state 3 |
| `OnOtpAuthCancel` | `FUN_14003a030` | back to `LoginForm`, without the password, and without the name unless it is saved; state 0 |
| `OnIpVerifyOkay` | `FUN_14003a380` | sends `VerificationCode`, with `SaveIP`; state 3. No `NetworkStatus` |
| `OnIpVerifyWebsite` | `FUN_14003a400` | opens `RealmDataCenter.ncRedirectUrlTemplate`, `{AUTHNTOKEN}` taken out. No window of the stock form calls it |

Escape is the screen's before its windows' (`FUN_140037000`): in state 0 it closes the game, whatever is open; in any
other it drops the connections and resets the form (2.5), and fires nothing, so that the last `NetworkStatus` stays up
`[code]`.

### 2.4 Two-step verification and a new address

`LoginFinish`'s `AuthType` (`FUN_1400b3070`) `[code]`:

- 5: `FUN_140038870` shows `AuthForm` for `LoginForm`, shuffles the digits of the ten keys (each from the second on
  changes places with a random one up to itself) and fires `NetworkStatus()`; state 1. The code goes out in
  `VerifySecondaryAuth` with type 5, then `LoginFinish` again with `RegisterVerifiedIp`.
- 8: `FUN_140039220` asks for the mail (`IpAuthz` `SendIpAuthCode`, `<Request><Locale>en-US</Locale></Request>`) and
  shows `IpVerifyForm`; state 0. The code goes out with type 8.
- any other but 0: event 0x16 (2.5).

An empty code is refused as a wrong one `[code]`.

### 2.5 Failures

`FUN_1400384b0(text)`: `NetworkStatus()`, `LoginError(strError)` (`"S>b"`), and unless a handler returned true the
**error screen** over this one; the connections go, state 0, and `FUN_140039060` resets the form: no password, focus on
`Password` if there is an account, `LoginForm` for the other two `[code]`. The stock `Login.lua` returns false, so the
error screen always shows `[lua]`.

The platform's events count in states 3 and 4 only, but for 0x18, being kicked, which always does (`FUN_140037220`).
The character screen (`FUN_140021380`) and the world (`FUN_1403ec5a0`) take 0x18 too, with the same texts, and leave for
the error screen; it comes from the server's `/Presence/UserLogout` ([_STS](../protocol/_STS.md)) `[code]`.

| Event | Raised by | Text |
|---|---|---|
| 0x02 | no connection to the platform (`FUN_1400b15b0`) | 0x60FFC Cannot connect to NCSoft login services |
| 0x10, 0x11, 0x25 | STS error 10, 11, 3002; `LoginFinish` 3010, 3310; a code: 3310, 7406, 7407, empty | 0xD7 Invalid account name or password |
| 0x12 | `LoginFinish` 3023, 3746 | 0x8FA6B This account is currently suspended. .. |
| 0x13 | `LoginStart`, `LoginFinish` 3716 | 0x63DAC Another client is currently playing on this account |
| 0x14, 0x15 | error 42 of `LoginStart`, of `LoginFinish` | 0x680FF, 0x68102 NCSoft login service start / finish timeout |
| 0x16 | an unknown `AuthType` | 0x626CB Invalid Authentication Method |
| 0x18 | kicked: 0, banned: 1, logged in elsewhere: 2, credentials changed: 3 | 0x62F72, 0x62F73, 0x62F75, 0x62F76, else 0x2FF05 An unknown error was encountered. |
| 0x22 | `LoginStart` 3320 | 0xB9355 The email address .. has not yet been verified. .. |
| 0x03, 0x0F and the rest | the platform's connection lost (3), any other STS error (0xF) | 0x79128 Unhandled NC Platform Error $1c, with the event's number |
| 0x08, 0x09, 0x0B to 0x0D | steps of the sign-in | none |

The connections' `[code]`:

| When | Text |
|---|---|
| the login server's build, its message table | 0x41CCC Error: Wrong Build Version .., 0x41CCD Error: Message Definitions Mismatch .. |
| 0x063D `code` 0x15 | 0x95D19, `retry_seconds` x 24 as `%-1.1f` hours: the field is in days |
| 0x063D other `code` 0..27 (`FUN_1400a7750`) | 0x5E52A, 0x5E5A0, 0x5E5A5, 0x5E5A7, 0x5E5B1, 0x5E5B2, 0x5E5B3, 0x5E5B7, 0x5E5B8, 0x5E5BB, 0x626BD, 0x680FF, 0x68102, 0x73D22, -, -, 0x799B1, 0x7A35F, 0x7BEC6, 0x30536, 0x8FA6B, -, 0x96AE1, 0x97C10, 0x9955B, 0x9AD51, 0x9B177, 0xA5FB6 (- and above: 0x2FF05), with `detail` |
| a message the login screen does not know | 0x801B2 Login screen failed to handle network message #$1c. |
| a connection not made (`FUN_140014d30`, reasons 3, 4, 6 to 8, 10 to 13) | 0x23086 Network Error: Unable to Connect |
| one that ended (reason 2) | 0x23084 Network Error: Connection Closed |
| reasons 5, 9 and above 14 | 0x23087 Unknown Network Error |

### 2.6 The license, the credits, the messages

- `OnEULA` (also `PreGameLib.OnEULA`) loads `EULAFrame` of `UI/PreGame/EULA/EULA.xml` into the stratum `Top` the first time, gives `EULAText`
  the document `UI/EULA.xml` and scrolls it to the top, shows it in front and fires `HideCredits`. `OnEULAClose`
  (`FUN_140042260`) hides it `[code]`.
- `PreGameLib.GetCredits` (`FUN_14002d4b0`) gives `UI/credits.xml` as a list of `{ strGroupName, arCredits }`, each
  credit `{ strPersonName, strImage, arTitles }`; the titles are the attributes `Title`, `Title2` .. `Title16` up to
  the first it lacks (`FUN_14002ce60`) `[code]`.
- `PreGameLib.InvokeOptions` opens the Options screen and fires `HideCredits` (`FUN_140040d00`) `[code]`.
- `PreGameLib.SetMusic` sets the `SoundContext.tbl` row whose `SoundZoneKit` the screens play from then on
  (`DAT_140c1bd5c`, `FUN_14003dea0`; nothing at 0xB0, its start). The error screen plays row 8 whatever it is
  (`FUN_1400338f0`) `[code]`.
- `GetLastRealmMessages`: [0x0763](../protocol/0x0763-RealmMessages.md).

### 2.7 `NetworkStatus(strStatus)`

`FUN_14003e470`; without an argument it takes the message down. `Login.lua` and `RealmSelect.lua` show it once it has
stood for two seconds `[lua]`.

| Text | When |
|---|---|
| 0x7E101 Authenticating | the name and password, or a one-time password, were sent |
| 0x8B68D Retrieving Account Information | connecting to the login server |
| 0x7E105 Connecting to realm $1n | 0x03DB; another realm was picked |
| 0x8389C Retrieving Characters | the realm's hello |
| 0x7E218 Retrieving realm list | the realm-select screen opened |
| 0x7E102 Handshaking | 0x07A1 |

## 3. The error screen

The form `ErrorMessage` of `UI/PreGame/ErrorScreen/ErrorScreen.xml`, half black (`BGColor` 7F000000), with the text in
`ErrorMessageText`. `FUN_1400481b0` does not replace the screen that failed: it puts this one on top of it in the client's
list of screens (`app + 0x15b0`) with the state (`+0x28`) 2 (`FUN_140048100`, `FUN_140015ec0`) `[code]`. So, whatever
failed:

- The screen below goes on: every screen of the list is ticked (`FUN_140013d00`) and drawn (`FUN_140014070`) each frame
  `[code]`. Filmed on the unmodified client on 2027-01-01, the figure of the character screen and the world still moved
  10 s after their error came up.
- It is seen in grey, its windows too. Each screen is drawn into a texture of its own, and the two are put together by
  technique 2 of `Shaders\ScreenPS.sho`: `below = lerp(below, dot(below, (0.2125, 0.7154, 0.0721)), t)`, then
  `lerp(below, top, top.a * t)` `[code]`. With the form's half black that leaves half the luminance, as measured.
- `t` is the seconds since the screen opened times 4 (`DAT_140c3adb8`), 0 to 1: it comes in over a quarter of a second
  `[code]`.

Any `WM_CHAR` ends it, once (`FUN_140033be0`); clicks do nothing `[code]`. It goes to
the login screen it was made with, else to a new one (`FUN_140033c40`); out of the world with the connection still
there, to the character screen (`FUN_140033d60`) `[code]`.

## 4. The realm-select screen

`FUN_140045760(connection)` sends [0x07A4](../protocol/0x07A4-RealmListRefreshRequest.md) and fires
`NetworkStatus("Retrieving realm list")` `[code]`.

State (`+0xa8`): 0 in use, 1 another realm was picked, 2 connecting to it, 3 being left, 5 failed `[code]`.

- **0x0761** (`FUN_140045e30`): the realms (`+0xc8`, `FUN_1400a7cf0`) and the messages (`+0xd8`) are replaced, then
  `RealmListChanged()`, then `NetworkStatus()` `[code]`. In a demo (`PreGameLib.IsDemo`) the first realm with flag bit 0
  is then picked by itself (`FUN_1400458f0`) `[code]`.
- **0x03E1**: `RealmBroadcast(text, tier)`, which `RealmSelect.lua` does not listen to. **0x0717, 0x0715, 0x0594,
  0x00E7**: nothing `[code]`.
- `GetRealmList` (`FUN_140046790`): `{ nRealmId, nPopulation, strName, strNote, nRealmStatus, nCount, nRealmPVPType,
  bFactionRestricted, strLastPlayed }` for each `[code]`. `RealmSelect.lua` marks the one named `login.realm` `[lua]`.
- `GetRealmMessages` (`FUN_140047480`): the messages of 0x0761 in the client's language, else its first; nothing when
  there are none `[code]`.
- `SetCurrentRealm(nRealmId)` (`FUN_140047600`): the realm `SelectRealm` takes, the list's first until then `[code]`.
- `SelectRealm()` (`FUN_140045b70`), in state 0: the realm already joined (`DAT_140c635f0 + 0x1680`) goes to the
  character screen on the same connection, 0x07E0 (from `FUN_140020bc0`), then
  [0x07DF](../protocol/0x07DF-SelectRealm.md). Another: 0x07DF, state 1, `NetworkStatus("Connecting to realm ..")`. Its
  [0x07A1](../protocol/0x07A1-RealmJoinRedirect.md) opens a second connection (state 2, `FUN_1400461e0`), and that
  one's hello is answered with 0x058F, with 0x07A1's session and the token of 0x03DB, and the character screen
  (`FUN_140046340`). The old connection is dropped only then `[code]`. The stock addon calls it when the ship's warp
  (sequence 1109, 5 s) ends, as `AnimationFinished` tells it `[lua]`.
- `ExitToCharacter()` (`FUN_140047730`): as for the realm already joined `[code]`.
- `ExitToLogin()` (`FUN_1400476a0`): a new login screen; no stock script calls it `[code][lua]`.
- Escape in state 0 fires `RealmBack`, which the addon takes as its Back button (`FUN_140045990`) `[code][lua]`.
- 0x036A ends the session on the error screen (`FUN_1400465c0`), and so does platform event 0x18 (`FUN_140045a00`)
  `[code]`.

Both this screen and the character screen send 0x0241 when 60 s have passed since the last one (`GameFormula` row 0x20D
in ms, when there is one) and the player pressed a key or a button or moved the mouse more than 3 pixels in that time
(`FUN_140047e50`, `FUN_140047fc0`) `[code]`.

## 5. The moves

```
              +------------------------- a key --------------------------+
              v                                                          |
          LOGIN --0x03DB, realm's 0x0003--> CHARACTER --0x00AD--> WORLD  |
              |  ^                           |   ^                 |     |
              |  +---- ExitToLogin ----------+   |                 |     |
              |  ^        ExitToRealmSelect  v   | SelectRealm,    |     |
              |  +---- ExitToLogin ----- REALM SELECT ExitToCharacter    |
              |                              |   0x0594 (to characters)  |
              |                              |   ^-- CHARACTER <---+     |
              +---- failure -----> ERROR <---+--- 0x036A, connection lost, 0x0594 (reason)
```

- The realm-select screen never comes by itself: only `CharacterScreenLib.ExitToRealmSelect` (`FUN_140023d50`, in its
  state 0) opens it, on the character screen's connection `[code]`.
- The character screen is there from the realm's hello on, before 0x0117: a full realm's queue (0x0717, 0x0715) is shown
  on it `[code]`. Its "leave the queue" button is `ExitToLogin` `[lua]`.
- `ExitToLogin` (`FUN_140023e00`) makes a new login screen, whose set-up drops the character's, realm's and account's
  settings, the current realm and the session (`FUN_140036bf0`) `[code]`.
- [0x0594](../protocol/0x0594-LeaveWorld.md) takes the player out of the world to the character screen on the same
  connection, which asks for the characters again, or to the error screen `[code]`. The countdown before it is
  [0x0092](../protocol/0x0092-LogoutUpdate.md)'s.
- A lost connection no screen takes (`FUN_140014d30`; the PreGame ones do not) shows the error screen, then login
  `[code]`.

## 6. Open questions

- `IpAuthz` / `SendIpAuthCode` goes through the platform library as a request to service 30002 (`FUN_1400b19c0`); how the
  STS stream addresses it was not read `[unproven]`.
- `RequestGameToken`'s error is only logged (`FUN_1400b3a50`), which would leave the login waiting `[unproven]`.
- 0x0761's `unknown_0`, and the four 16-bit words and 16 bytes of `RealmEntry`, are read by nothing `[code]`.
- Neither of the two verifications, nor a list of more than one realm, was seen in a capture.

**In Openstar**: `openstar-lua`'s `login`, `realm_select` and `pregame`, and `openstar-net`'s `failure` for the texts of 2.5.
