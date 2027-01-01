# STS sign-in in WildStarFinal

This is a partial client-derived specification. Addresses for the STS library use its preferred PE image base, `0x180000000`.

The native account flow uses STS before opening the binary login connection. On successful STS login, the executable takes the user ID from LoginFinish and the game token from RequestGameToken. It parses both as GUIDs for [0x0592](0x0592-LoginRequest.md). The account string in that packet is the original login input.

## Confirmed library evidence

| Item | Client evidence |
|---|---|
| STS text protocol | `StsConnLib64.MT.dll` contains the `STS/1.0` literal at `0x18012b470`, referenced by the framing code at `0x180022748`, `0x180022856`, and `0x180022d69`. The method string `POST` is at `0x18012b5d0`. |
| Auth transaction names | `LoginStart`, `LoginFinish`, and `RequestGameToken` are returned by the name getters at `0x18000fde0`, `0x18000fde8`, and `0x18000fe20`. The separate `ListMyAccounts` getter is at `0x18001069f`. |
| Challenge element | The continuation at `0x18000a350` reads `KeyData` from a response through the getter at slot `+0xe0`. It passes the extracted bytes and length to the crypto object at continuation offset `+0x60`, slot `+0x28`. |
| Outgoing proof element | The branch at `0x18000a4c3` constructs a transaction with `Request` and a `KeyData` buffer returned by the crypto step, then sends it through `0x180001040` at `0x18000a556`. |
| SRP modulus data | The STS initializer reads 32 dwords starting from the end of the table at `0x18012cd30` (loop at `0x18002d120`). The copy at `0x1801a4940` is OpenSSL data and is not the source for this path. |

The DLL also contains OpenSSL's generic TLS SRP and RC4 strings. Those strings alone do not identify the STS-specific formulas or the point where the connection starts using RC4. The STS-specific call trace and the remaining verification work are below.

## RC4 installation branch

The continuation calls the crypto object at slot `+0x28` at `0x18000a41a`, with a completion flag as an output argument. If the call succeeds with the flag clear, the continuation sends another KeyData transaction. If the flag is set, it gets key bytes and length from slot `+0x30` and calls `0x18003a7d0`. That function creates two distinct RC4 objects from the same key bytes and length via `0x1800f73e0` (the constructor references `CptRc4.cpp` at `0x18014eca0`). The continuation passes the resulting wrapper to the object at slot `+0x50` at `0x18000a4ac`, then invokes the success callback. This identifies the installation point and the two separate cipher objects. The first encrypted transaction is described below.

The wrapper's inbound method at `0x18003a8f0` transforms incoming bytes into a buffer before handing that buffer to the next layer's receive method (calls at `0x18003a978` and `0x18003a9bc`). The outbound method at `0x18003aa40` transforms each complete input segment in order into a single buffer and sends the combined result (calls at `0x18003ab46` and `0x18003ab72`). Both methods reuse their respective RC4 object across calls. The wrapper operates on the stream buffers it receives, with no XML or STS header inspection in either transform.

## SRP computation checkpoint

The DLL uses its own 32-bit-limb integer helpers in the STS path. The OpenSSL TLS SRP strings are insufficient to identify this path. The table at `0x18012cdb8` is installed by the client SRP object constructor `0x18002cfb0`. Slot `+0x28` goes to `0x18002de00`, which dispatches the incoming challenge to `0x18002d4e0` in state 0 and the server proof to `0x18002d3b0` in state 2.

| Value or operation | Client evidence |
|---|---|
| Hash | SHA-256. `0x180039a30` initializes the eight SHA-256 IV words and hashes the supplied byte spans in order. The finalizer at `0x180039880` emits the digest in conventional byte order. |
| Integer decoding | `0x1800f48c0` copies the first four input bytes into the least-significant 32-bit limb, then the following words in order. It zero-fills the last partial limb. `0x1800f4650` exposes the limb bytes and reports four times the limb count. Consequently raw integer spans from that accessor are little-endian and word-rounded, with no fixed modulus-width padding at these calls. |
| Challenge blob | At `0x18002d564..0x18002d5e1` the handler consumes two little-endian u32 length prefixes, each followed by that many bytes passed to the integer decoder. It checks that the two spans exhaust the blob. The first integer is the salt candidate. The second is the server public value, checked against zero and the modulus before proceeding. |
| Generator and client public value | `0x18011eb7b` initializes the generator to 2. The routine draws 32 bytes via the callback at `0x18002d627`, imports them as a little-endian integer, then computes the public value with generator 2 at `0x18002d65c`. The same exponentiation helper is at `0x1800f5970`. |
| Scrambling input | `0x18002d671..0x18002d6e4` hashes the client public value span followed by the server public value span. The server span is fetched first, but the pointer array passed to the hash begins with the client span at stack +0x70 and places the server span second at +0x78. After hashing, the handler reverses the order of the eight 4-byte words, preserving the bytes within each word, before importing the result as a little-endian integer via `0x18002d73d`. |
| Password exponent input | `0x18002d753..0x18002d794` hashes the first challenge integer's exported span followed by 32 bytes from the client SRP object at `+0x38`. It imports that digest with the same word-order reversal. The password-string initializer at `0x18002ccd0` sets that value via the credential digest below. |
| Multiplier | The path explicitly multiplies the verifier candidate by a stored integer before subtracting it from the server public value. Follow the global initialized by `0x18002d0f0` and consumed at `0x18002d84e`. The initializer hashes the modulus span followed by the generator span at `0x18002d1eb` and imports the word-reordered result at `0x18002d24f`. |
| Shared secret and session key | The shared-secret candidate comes from the modular calculation at `0x18002d927`. Its raw limb span goes to `0x18002ce20`, which hashes two alternating byte lanes with SHA-256 and interleaves the results into the 64-byte buffer at object offset `+0x98`. The byte handling is detailed below. |
| Outgoing proof | The response at `0x18002d9a9..0x18002dac0` contains the client public value and a 32-byte proof, each prefixed by its own little-endian u32 byte length. The six input spans to the proof hash are assembled at `0x18002d010..0x18002d0d0`. Their mapping, in wire-proof hash order, is detailed below. |
| Server proof | `0x18002d3b0` expects a 32-byte proof with a little-endian u32 length prefix. The expected proof is SHA-256 of the exported client public value, the 32-byte client proof at object `+0x78`, and the 64-byte key at `+0x98`, in that order (`0x18002d433..0x18002d4a2`). |

### Credential hash, shared secret and proofs

Let `H` be SHA-256 over the concatenated byte spans in digest order. Let `L(n)` export a bignum as little-endian 32-bit limbs, using as many limbs as needed. Let `D(d)` reverse the order of the eight four-byte words in digest `d`, keep bytes within each word in place, and import the result as a little-endian integer. This is the conversion at `0x18002d73d`, `0x18002d808`, and `0x18002d24f`.

- Credential input: `0x18002ccd0` uses byte lengths calculated by `0x180014470`, so the terminating zero is excluded. It passes three spans to SHA-256 at `0x18002cd32`: login name bytes, one literal colon byte at `0x18012807c`, and password bytes. The DLL function itself performs no case folding or transcoding. It gives the digest to slot `+0x10`, whose implementation (`0x18002cd70`) copies it into `+0x38` and separately hashes the login name bytes into `+0x18`. The executable lowercases the login name before converting it to UTF-8 on the ordinary LoginStart path (the calls to `FUN_1401b2410` and `FUN_14018f0e0` in `FUN_1400b4500`). The password takes a separate path: `0x1400b46b3` passes the original password string to that same UTF-8 converter at `0x1400b46b6`, and `0x1400b46c5` gives the resulting byte pointer to the LoginStart object at slot `+0x38`. There is no lowercasing on that path. The DLL then passes the stored name and password pointers from transaction offsets `+0x18` and `+0x30` to the credential initializer at `0x18000701d..0x180007035`.
- Using the name and password bytes supplied to that DLL initializer, `x = D(H(L(salt) || H(name || ":" || password)))`. The incoming salt span is imported as an integer and exported through the limb accessor before hashing.
- `A = g^a mod N`, with `g = 2` and `a` imported from 32 random bytes. `u = D(H(L(A) || L(B)))`. `k = D(H(L(N) || L(g)))`, where `L(g) = 02 00 00 00`. At `0x18002d15c` the initializer passes integer 2 to `0x1800f4ce0`, which allocates one limb for this value; `0x18002d175` obtains that four-byte span. The same span supplies the generator hash for M1.
- Shared secret: the sequence at `0x18002d824..0x18002d927` computes `v = g^x mod N`, multiplies by `k` modulo `N`, subtracts from `B` (adding `N` while negative), and raises the result to `(a + u*x) mod N` modulo `N`. The modular exponentiation is `0x1800f5970` (fixed generator-2 entry) or `0x1800f6030` (arbitrary base).
- Session key: `0x18002ce20` starts with `L(S)`. While more than four bytes remain and the first byte is **nonzero**, advance the start by one. For the resulting slice of length `n`, gather the first lane at offsets `n-1, n-3, ...` and the second at `n-2, n-4, ...`, exactly `floor(n/2)` bytes per lane. For odd lengths the lowest-index byte is omitted. Hash each lane separately and interleave the 32-byte digests, first lane in even key offsets and second in odd offsets. The initial nonzero test is intentional in this implementation: `cmp byte [rbx], 0; je 0x18002ce71` exits on **zero**. The nonzero path decrements the length and advances the pointer; `ja 0x18002ce60` repeats only while more than four bytes remain.
- Client proof: `M1 = H((H(L(N)) XOR H(L(g))) || H(name) || L(salt) || L(A) || L(B) || K)`. The group hash XOR is built in `0x18002d254..0x18002d316`. The call at `0x18002d9a9` supplies the separate name digest, salt, A, B and K to the six-span builder at `0x18002d010`. The hash consumes 32, 32, variable, variable, variable, and 64 bytes respectively. No lengths are inserted into the hash. The response writes `u32le(len(L(A))) || L(A) || u32le(32) || M1`.
- Server proof: `M2 = H(L(A) || M1 || K)`, with the same raw A span. The reply prefixes the 32-byte digest with `u32le(32)`.

The exact `L(N)` is the following 128 bytes, in stream order. The initializer loads 32 dwords at descending addresses beginning at `0x18012cdac`, keeping bytes within each word in place (`0x18002d104..0x18002d150`). This yields the same byte sequence as the separate OpenSSL copy, but the STS initializer does not read that copy.

```text
e306ebc02f1dc69f5b437683fe3851fd9aaa6e97f4cbd42fc06c72053cbced68
ec570e6666f529c58518cf7b299b5582495db169adf48eceb6d65461b4d7c75dd
1da89601d5c498ee48bb950e2d8d5e0e0c692d613483b38d381ea9674df74d676
65259c4c31a29e0b3cff7587617260e8c58ffa0af8339cd68db3adb90aafee
```

The [synthetic SRP test vector](_STS-SRP-vector.txt) is reproduced by `python3 tools/sts-srp-vector.py`. This is a spec-derived fixture, with a client/server shared-secret cross-check; it was not captured from the client. An independent Wine harness using the unmodified STS library accepted A-then-B and rejected B-then-A with LoginStart error 3002.

## Text framing and socket lifetime

A client request begins with `POST /<Protocol>/<Command> STS/1.0\r\n`.
A transaction has decimal `s:<seq>`, `p:<reply-to>` and
`l:<byte-length>` headers, followed by an empty CRLF line and the body.
The sequence starts at 1. The `p:` value is the client identity
(`*<local-address> <ProductType> <AppIndex> <Deployment> <Epoch>`);
the server can ignore it and should omit `t:` in replies. The matching
path at `0x180032b50` drops replies with a different `t:` value.
The framing writer is at `0x180022cb0`, and the transaction header
writer is at `0x1800351e0`. Headers and body can arrive in separate TCP reads.

For an ordinary success reply, send `STS/1.0 200 OK\r\n`, then
`s:<seq>R\r\n`, a byte length header, an empty CRLF line, and the XML
body ending in LF. The status parser requires a separator after the numeric
status even if the reason is empty (`0x180024b50`, `0x180024dd0`).
The XML getter at `0x1800248a0` requires the final LF and counts it
in the byte length.

- `/Sts/Connect` is sent when the STS connection is opened, before login.
  Its XML root is `Connect`; the game passes connection type 400. The
  library connection preamble writer is `0x18002f410`. This message has
  no sequence and expects no reply.
- Every 30 seconds the client sends `/Sts/Ping` with `l:0` and no
  sequence (`0x18002f370`, timer `0x18003e8f0`). It expects no reply.
  Before the RC4 switch it is plaintext; after the switch it consumes
  bytes in the same stream as other outgoing messages.

### Requests from the server

The connection stays open after the sign-in, pings included, and the server sends requests of its own on it, framed as
the client's are and under the same RC4 stream as its replies. The library dispatches them at `0x180002c90` by protocol
and command, case aside. One ends the session:

| Request | Client reads |
|---|---|
| `/Presence/UserLogout` (`0x180008460`) | `UserId` and `Reason` (integer), both required, or the message is passed on as unmatched, which only logs it (`FUN_1400b1860`); `GameAccountId`, optional |

The executable's handler `FUN_1400b3bb0` raises platform event 0x18 with `Reason`: 0 kicked, 1 banned, 2 another client
signed in to the account, 3 the credentials changed. It does not compare `UserId` with its own, nor answer. The login
screen (`FUN_140037220`), the character screen (`FUN_140021380`) and the world (`FUN_1403ec5a0`) each end the session and
show the reason on the error screen; see [the login rules](../rules/login-and-realm-select.md), 2.5. The client never
finds out by itself that the account is in use elsewhere: without this request, [0x036A](0x036A-EnterWorldHandoff.md) or
a closed connection it stays in the world `[code]`.

Checked on the unmodified client on 2027-01-01, with the request above sent to it with only an `l:` header and reason 2:
in the world and on the character screen it shows "Another client has tried to log in with this account". In the
world it also closes the game connection; on the character screen it leaves that open. The STS connection stays open in both.
No retail capture of the request exists, and the local test server does not send it when a second client signs in.

The framing behavior was cross-checked against a separate run of
`StsConnLib64.MT.dll` under Wine with a local stub server. It is not a
real-client capture against the server.

## XML transaction payloads

LoginStart, KeyData, LoginFinish, ListMyAccounts, and RequestGameToken all write the literal `Request` root through `0x180029470`; none emits root attributes. The initial connection preamble instead writes `Connect` (`0x18002f410`), also without root attributes.

The five reply consumers all obtain the parsed XML root through the message vtable at `+0x60` (`0x18012b8d8` → `0x1800248a0`), then look up named children. The getter calls `0x18002c900`, which parses the document and wraps its root in `0x18002ba10` without comparing the root name or reading root attributes. Thus none of the five replies requires a literal root name or root attributes; use `Reply` as a convention. Use a newline at the end of the XML body and include it in the body length: the getter at `0x1800248a0` requires the last body byte to be LF before parsing.

| Method | Client writes | Client reads |
|---|---|---|
| LoginStart | `LoginName` and `NetAddress` (`0x180006fb0`); the password remains in the SRP object. | `KeyData` containing the salt and server public value (shared handler `0x18000a350`). |
| KeyData | `KeyData` containing the public value and client proof (`0x18000a350`). | `KeyData` containing the server proof (same handler). The binary element serializer `0x1800296d0` calls `0x180029320` to Base64-encode the element text. |
| LoginFinish | Optional `LongTermSession`, `SecondaryAuthToken`, and `RegisterVerifiedIp` (`0x1800043d0`). | `AuthType` (integer, default 0); on type 0 reads `LocationId`, `UserId`, `UserCenter`, `UserName`, `AccessMask`, `Status` and optional nested `Aliases`, `PcCafe`, and `Licenses` (`0x18000d560`). `UserId` supplies 0x0592 guid_a. |
| ListMyAccounts | `UserId` and `GameCode` (`0x180004950`). | Direct `GameAccount` children, with `Alias`, `Created`, `GameAccountId` (`0x18000cbe0`, `0x1800076f0`). The executable requires exactly one child (`0x1400b36c0`). |
| RequestGameToken | `UserId`, `GameCode`, and `AccountAlias` (`0x180004ac0`). | `Token` text, required (`0x180008060`), parsed as the GUID for 0x0592 guid_b. |

## First encrypted transaction

The server's KeyData reply containing M2 is received before the RC4 objects are installed: the completion branch at `0x18000a41a..0x18000a4b2` verifies M2, then installs the wrapper and calls the LoginStart success callback. The ordinary password-login success path in the executable creates and sends LoginFinish at `0x1400b3017..0x1400b302f`. Thus the first ordinary encrypted request is LoginFinish, with its reply encrypted on the independent receive stream. The wrapper operates on the framed byte stream, including the request/status line and headers; it does not reset between transactions. The independent DLL/stub run confirmed this boundary; a full game client against authd has not been verified here.
