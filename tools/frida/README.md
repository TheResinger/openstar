# Handshake capture (Frida)

Goal: dump the real bytes WildStar puts on the wire so we can recover the exact
`[msg-size][msg-id]` framing (see `../../ARCHITECTURE.md`).

Real client: `D:\WildStar\Client64\WildStar64.exe`
Target server: `192.168.1.11`

## 1. Install Frida (one time)

```powershell
pip install --user frida-tools
```

## 2. Capture (turnkey Python runner — no PATH setup needed)

Launch the game the way you normally do (the `Pserver\WildStarGameLauncher.exe`
launcher, pointed at your running server). Get to the **login screen**. Then,
from an **Administrator** PowerShell (attaching to a game process usually needs
it):

```powershell
cd "C:\Users\Resinger\Desktop\Programming\Openstar\openstar\tools\frida"
python capture.py            # attaches to WildStar64.exe, writes openstar_capture.txt
```

Now log in / enter the world to trigger the realm handshake, then press Ctrl+C.

To have Frida start the client itself (catches the earliest bytes, but may
bypass the launcher's server selection):

```powershell
python capture.py --spawn "D:\WildStar\Client64\WildStar64.exe"
```

The host doesn't matter for the framing — connect to whichever server is up
(`127.0.0.1`, `ws-test.kirmm.in`, or your `192.168.1.11`). Lines whose peer is
`192.168.1.11:*` are flagged `<<< TARGET SERVER`; all peers are shown regardless.

## 3. Send back `openstar_capture.txt`

The first `WSASend` to `192.168.1.11` is the client's opening message — its first
bytes are the header we need. Paste the capture (or its path) back and I'll
decode the field widths and wire them into `openstar-protocol`.
