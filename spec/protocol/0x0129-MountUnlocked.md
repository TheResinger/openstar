---
opcode: 0x0129
name: MountUnlocked
direction: S2C
client_functions:
  read: FUN_140080d30
  dispatcher: 0x1403f11f7
  handler: FUN_1403a9340
  uses: FUN_1407a0fd0, FUN_140003890, FUN_140766e20
status: verified
date: 2026-11-18
---

# 0x0129 MountUnlocked (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 18 | bits | `spell_id` | Resolved `Spell4.tbl` ID of the unlocked mount |

The handler passes the value to the spell lookup `FUN_1407a0fd0` at
`0x1403a936c` and emits Lua `MountUnlocked` with the same ID at
`0x1403a94c8` (event string at `0x140afb438`). This message carries no
vehicle entity ID or movement settings.

The stock Mount Customization addon registers `MountUnlocked`
with `BuildMountList` (client `MountCustomization.lua`, line 64).
When the window exists, that method calls
`CollectiblesLib.GetMountList()` again (line 133). It keys entries
by `nSpellId` and uses the returned `bIsKnown` to decide which
list they belong to. It does not mark the ID received in the
event as known itself. That distinction matters for a server
implementation: sending the notification alone is not evidence
that the mount has been made available. The handler looks up
the spell, builds a display notification through `FUN_140003890`
at `0x1403a94ab`, and then fires the Lua refresh event.

The native `CollectiblesLib.GetMountList` binding
(`FUN_140766e20`, registration at `0x140b762e0`) supplies that
known status. At `0x14076701b–0x14076708e` it searches the
ability book at world +0xaa8 using the entry's base key, and
reads the first ability record's byte +0x08. Missing or zero
is false. At `0x140767303–0x14076739f` it exposes the resulting
boolean as `bIsKnown`. The string is at `0x140b4e1d8`.

[0x01A0](0x01A0-AbilityBook.md) (or [0x017B](0x017B-AbilityUpdate.md)) populates this ability book.
An implementation should establish the mount's known ability
state before sending the refresh notification. The 18-bit ID
in 0x0129 is the resolved `Spell4` ID, not the `Spell4Base` key used for
the book lookup.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x14007316e`, `FUN_140080d30`, `FUN_1403a9340`) matched the existing specification field-for-field with all fields proven. Promoted `status` from `derived` to `verified`.
