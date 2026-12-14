---
opcode: 0x084D
name: CraftRequest084D
direction: C2S
client_functions:
  write: FUN_140001ba0
  size: FUN_140001b70
  sender: FUN_14051ba60
  uses: FUN_140526610
  send: FUN_1403f4900
status: verified
date: 2026-11-18
---

# 0x084D CraftRequest084D (C2S)

| # | bits | type | name | meaning |
|---|---|---|---|---|
| 0 | 0 | - | (empty) | Empty 0-bit message body (`FUN_140001ba0`) `[code]` |

No payload bits `[code]`. The writer returns success without writing `[code]`.
`FUN_14051ba60` first resolves the active schematic ID at
world `+0x1ad0`; if the lookup fails, it sends nothing `[code]`. Otherwise it
sends `0x084D` via world selector 3 (`FUN_1403f4900`) at `0x14051ba97` and dispatches
the local `CraftingBotched` event `[code]`. The dummy byte passed to the
writer is native storage only `[code]`.

This is distinct from the Lua `Event_CancelCrafting` interaction,
which sends [0x07EA](0x07EA-SetInteraction.md). The stock resume-craft prompt's Abandon button supplies
`GameLib.CodeEnumConfirmButtonType.CraftingAbandon`
(`CraftingResume.lua:93`). The native registration maps that
name to 10 (`0x14070bf92–0x14070bfa2`). The Lua
`SetActionData` binding is `FUN_140526610`; its switch
subtracts one and indexes table `0x140526fec`. Entry 9
at `0x140527010` is RVA `0x526afc`, which constructs
the control action with vtable `0x140b6b140`
(`0x140526afc–0x140526b1a`). Its action entry at
vtable +0x08 is `FUN_14051ba60`, the 0x084D sender.

This closes the UI-to-native action selection: the message is
the Abandon action of the resume-craft prompt `[code][lua]`. The sender
itself does not clear the current schematic; completion or
replacement state must arrive separately, as documented in
[0x0853](0x0853-CraftState0853.md) `[code]`.

## Second-reading verification

Independent binary re-derivation (`FUN_14006c290` at `0x140079b13`, `FUN_140001ba0`, `FUN_140001b70`, `FUN_14051ba60`, `FUN_140526610`) matched the 0-bit body and `CraftingAbandon` sender path field-for-field. Promoted `status` from `partial` to `verified`.
