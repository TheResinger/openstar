//! The reward rotation manager (`DAT_140c65c20`, built at world entry by `FUN_140635840`) and
//! `GameLib.RequestRewardUpdate`.
//!
//! `RequestRewardUpdate(eContentType)` (`FUN_1407091e0`) reads its argument as an integer (`FUN_140056d60`,
//! `luaL_checkinteger`: a number or numeric string, else an error) and, while the manager exists, asks it to send
//! 0x07CC RequestRewardRotationUpdate (`FUN_140636ba0`) for a content type below 7. Each type has a send limit
//! (`+0x150 + type * 0x14`: window start, sends in the window, reset span, most sends, window length), which
//! `FUN_140635840` sets to one send per 1000 ms with the window starting 1000 ms before the manager was built, so the
//! first request is sent: within the window a send counts unless the window is full, when it is dropped; past the
//! reset span a new window starts at the clock with one send.
//!
//! **PROVISIONAL**: the manager is taken to exist whenever a unit store is attached; a negative content type, which
//! the client indexes its limits with unchecked, sends nothing. Not yet: the rotations themselves
//! (`GetRewardRotation`, `GetRewardRotations`) and the messages that fill them.

use mlua::{Lua, Table};
use openstar_wire::RequestRewardRotationUpdate;

use crate::unit::{units, ClientRequest, Units};

/// `RewardRotationContent.contentTypeEnum` values the client sends for (`FUN_140636ba0`: below 7).
pub const CONTENT_TYPES: usize = 7;

/// One content type's send limit (`+0x150 + type * 0x14`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SendLimit {
    /// `+0x00`: when the window began, on the client clock.
    pub start: u32,
    /// `+0x04`: sends in the window.
    pub count: u32,
    /// `+0x08`: past this, a new window starts at the clock.
    pub reset_ms: u32,
    /// `+0x0c`: the most sends in a window.
    pub max: u32,
    /// `+0x10`: the window's length.
    pub window_ms: u32,
}

impl SendLimit {
    /// `FUN_140635840`'s limit for a manager built at `clock`.
    pub fn new(clock: u32) -> SendLimit {
        SendLimit { start: clock.wrapping_sub(1000), count: 0, reset_ms: 1000, max: 1, window_ms: 1000 }
    }

    /// `FUN_140636ba0`'s check: whether a send at `now` is allowed, counting it.
    pub fn allow(&mut self, now: u32) -> bool {
        let elapsed = now.wrapping_sub(self.start);
        if elapsed < self.window_ms {
            if self.count == self.max {
                return false;
            }
            self.count += 1;
        } else if elapsed < self.reset_ms {
            self.start = self.start.wrapping_add(self.window_ms);
        } else {
            self.start = now;
            self.count = 1;
        }
        true
    }
}

impl Units {
    /// `FUN_140636ba0`: queues 0x07CC for `content_type` unless it is out of range or its limit drops it.
    pub fn request_reward_update(&self, content_type: i32) {
        let Some(i) = usize::try_from(content_type).ok().filter(|&i| i < CONTENT_TYPES) else { return };
        let now = self.clock();
        if self.reward_send_limits.borrow_mut()[i].allow(now) {
            self.push_request(ClientRequest::RequestRewardUpdate(RequestRewardRotationUpdate {
                content_type: i as u32,
            }));
        }
    }
}

/// Adds the reward rotation natives to `GameLib`.
pub(crate) fn add_reward_rotation_natives(lua: &Lua, t: &Table) -> mlua::Result<()> {
    // FUN_1407091e0.
    t.set(
        "RequestRewardUpdate",
        lua.create_function(|lua, content_type: f64| {
            if let Some(u) = units(lua) {
                u.request_reward_update(content_type as i64 as i32);
            }
            Ok(())
        })?,
    )?;
    Ok(())
}
