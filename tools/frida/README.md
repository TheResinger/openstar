# Traffic capture (Frida)

Dumps the bytes the real WildStar client puts on the wire and receives, by
hooking `WSASend` and `WSARecv`. The framing, encryption and messages are
already worked out (see [`ARCHITECTURE.md`](../../ARCHITECTURE.md) and
[`spec/`](../../spec/README.md)). Use a capture to check a spec against the
client, or to find out what it sends in a new situation.

Each buffer's dump stops at 96 bytes (`DUMP_BYTES` in `capture_ws.js`); raise it
to see whole messages. The hooks see the bytes as sent: after the handshake the packets are
encrypted, so decoding them takes the session's cipher (`openstar-wire`).

| File | What it does |
|---|---|
| `capture.py` | Attaches to the client (or starts it), loads the hooks and writes the log. |
| `capture_ws.js` | The hooks. Prints each buffer as a hex dump with its peer. |

## 1. Install Frida (one time)

```powershell
pip install --user frida-tools
```

## 2. Capture

Launch the game the way you normally do and get to the **login screen**. Then,
from an **Administrator** PowerShell (attaching to a game process usually needs
it), run this from the repository root:

```powershell
python tools/frida/capture.py --out "$env:TEMP\openstar_capture.txt"
```

Do what you want to capture (log in, enter the world), then press Ctrl+C.

To have Frida start the client itself (catches the earliest bytes, but may
bypass the launcher's server selection), add
`--spawn "D:\WildStar\Client64\WildStar64.exe"`, with the path to your client.

- Without `--out`, the log goes to `openstar_capture.txt` in the current folder.
- Attach once per run of the game: attaching again to the same process can hang.
- All peers are shown. Those at `192.168.1.11`, the default test server, are
  marked `<<< TARGET SERVER`; change the address in `capture_ws.js` for another.

## 3. Keep captures out of the repository

A capture can hold login and session data. Write it outside the repository and
never commit one. Put what it shows into the matching file in `spec/`, and raise
that spec's `status` to `verified` with the evidence named.
