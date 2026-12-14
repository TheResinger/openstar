# WildStarFinal connection cipher

All additions and multiplications in the key schedule wrap at 64 bits. The two constants are `A = 0x718da9074f2deb91` and `M = 0xaa7f8ea9`.

## Seed and rekey

The normal client startup seed is
`(((A + 0x5b88d61139619662) * M + 0x3eaa) * A + 0x64f77f4ab4e81a0)`,
which wraps to `0xd283f5b34a8dc685`. `FUN_14000a490` stores it at client-global offset `+0x1630`. `FUN_140039380` installs it on the login connection before `0x0592`. `FUN_140037f30` and `FUN_1400461e0` install the same startup seed on a new realm connection.

Both realm-hello paths send `0x058F` under the startup seed, then replace the cipher. Iterate all 16 decoded session GUID bytes in client memory order (little-endian GUID fields followed by the eight raw tail bytes):

```text
h = A
for b in guid_bytes:
    h = (h + unsigned(b)) * M
session_seed = (h + startup_seed) * M
```

The token interleaved in the `0x058F` wire representation is excluded. The seed is passed in R8 to `FUN_14002a050`, which replaces the object at connection offset `+0x10`. The factory rejects a zero seed.

## Packet transform

```text
t = A
iv = A
for i = 0..15:
    t = (t + seed) * M
    table[i] = t
    iv = (iv + t) * M

# For each transformed frame independently:
feedback = iv
j = (transformed_length * 0xaa7f8eaa) & 15
for each complete little-endian 64-bit input word x:
    y = x XOR table[j] XOR feedback
    feedback = y if encrypting, otherwise x
    emit y
    j = (j + 1) & 15
for each remaining input byte x at tail offset k:
    emit x XOR byte_le(table[j] XOR feedback, k)
```

The length excludes the first four bytes of the transformed frame. The cipher table and IV are read-only during both operations, so there is no feedback across packets or between directions. `FUN_1400c2d10` encrypts via object slot `+0x10`. `FUN_1400c2de0` decrypts via `+0x20`.

## Frame boundaries

| Case | Clear | Encrypted from byte 4 through end |
|---|---|---|
| C2S ordinary pregame | Outer `0x0244` header and inner size | Inner opcode and payload |
| C2S character creation | Outer `0x0244` header and `0x025C` size | `0x025C` opcode and payload, including the entire `0x025B` frame |
| C2S world | Outer `0x0244` header and `0x038C` size | `0x038C` opcode, 5-bit selector, padding, and entire application frame |
| S2C wrapped pregame or world | Outer `0x0076` or `0x03DC` header and inner size | Inner opcode and payload |

The nested `0x025B` and application frames receive one transform as bytes of their immediate carrier. The client has a bare receive path as well. Bare `0x0003` has its own connection check. The receiver alone does not establish which application messages retail always wrapped.

## Client evidence

- `FUN_14000a490` at `0x14000a6db..0x14000a70f`: startup seed calculation. The write at `0x14000fcd7` is on the failure-diagnostic branch after `FUN_1404d0230`, not the normal startup seed calculation.
- `FUN_140039380` at `0x140039583..0x140039598`, `FUN_140037f30` at `0x1400380c0..0x1400380d5`, and `FUN_1400461e0` at `0x1400462db..0x1400462e9`: load the startup seed into R8.
- `FUN_140038120` and `FUN_140046340`: send `0x058F`, then run the 16-byte derivation and install the replacement.
- `FUN_1400c2eb0`, `FUN_1400c2bd0`, `FUN_1400c2d10`, `FUN_1400c2de0`: schedule, IV, and both transforms.
- `FUN_140023e90`, `FUN_1403f4740`, `FUN_1403f4900`, `FUN_140014f10`: frame boundaries.
- Derived from the binary. Capture verification is pending.
