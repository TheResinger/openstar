//! The smallest plugin: it tells the log that it started, had its first frame, and stopped.
//! `docs/internals/plugins.md` has how to build and install it.

use openstar_plugin_api::{Host, Plugin, LOG_INFO};
use std::ffi::c_void;

struct Hello {
    host: &'static Host,
    frames: u64,
}

/// # Safety
/// For the client to call, as `openstar_plugin_api::Start` says.
#[no_mangle]
pub unsafe extern "C" fn openstar_plugin_start(host: *const Host, plugin: *mut Plugin) -> i32 {
    let host: &'static Host = &*host;
    host.write(LOG_INFO, "hello");
    (*plugin).data = Box::into_raw(Box::new(Hello { host, frames: 0 })).cast();
    (*plugin).frame = Some(frame);
    (*plugin).stop = Some(stop);
    0
}

unsafe extern "C" fn frame(data: *mut c_void, _seconds: f32) {
    let hello = &mut *data.cast::<Hello>();
    if hello.frames == 0 {
        hello.host.write(LOG_INFO, "the first frame");
    }
    hello.frames += 1;
}

unsafe extern "C" fn stop(data: *mut c_void) {
    let hello = Box::from_raw(data.cast::<Hello>());
    hello.host.write(LOG_INFO, &format!("goodbye after {} frames", hello.frames));
}
