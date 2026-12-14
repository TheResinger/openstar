---
opcode: 0x010E
name: HousingIdentifiers
direction: S2C
client_functions:
  read: FUN_14008e610
  dispatcher: 0x1403f10a3
  handler: FUN_1403cd6d0
  uses: FUN_140731aa0, FUN_1406ad020
status: derived
date: 2026-11-18
---

# 0x010E HousingIdentifiers (S2C)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 64 | u64 | `owned_residence_id` | Local character's owned residence ID (`+0x00` -> `world + 0x7508`, `HousingLib.IsResidenceOwner`) |
| 1 | 64 | u64 | `unknown_8` | Unresolved `u64` (`+0x08` -> `world + 0x7510`; no reader found in client binary) |
| 2 | 32 | u32 | `flags` | Housing privacy/state flags (`+0x10` -> `world + 0x7518`: `0x01` `Private`, `0x02` `NeighborsOnly`, `0x04` `RoommatesOnly`) |

The two identity words are copied to world +0x7508/+0x7510, and the
flags to +0x7518 (`0x1403cd6d4–0x1403cd6ff`). The handler always fires
`HousingBasicsUpdated` and fires `HousingPrivacyUpdated` when bit
0x1 changes.

`HousingLib.IsResidenceOwner()` (`0x140731aa0`) returns whether the
first u64 is nonzero. The housing operation at `0x1404b6d17–0x1404b6d51`
and the property-name path at `0x1405b0270–0x1405b0289` pair it with
the separately initialized realm at world +0x7500 and match both
against the local residence cache. Neither consumer reads the second
u64. A reader of +0x7510 has not been identified.

`Residence:GetResidencePrivacyLevel()` at `0x1406ad020` reads the flags
from world +0x7518. It returns 1 if 0x2 is set, else 2 if 0x4 is set,
else 3 if 0x1 is set, else 0. This is a flag-to-enum conversion;
the [0x00C9](0x00C9-SetResidencePrivacy.md) request sends the numeric
Lua argument directly.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140072623`, `FUN_14008e610`, `FUN_1403cd6d0`) matched the `64 + 64 + 32` bit layout field-for-field. Set `status: derived` because `unknown_8` (`world + 0x7510`) has no reader in the client binary.
