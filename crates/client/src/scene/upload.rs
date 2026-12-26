//! The scene's texture uploads, batched per frame so the main thread never waits on the GPU for one.
//!
//! [`GpuImage::upload_rgba_mips`](super::GpuImage) records its copy into the batch being recorded and leaves its
//! staging buffer with it. The renderer [`submit`]s the batch just before the frame that may draw the new images,
//! on the same queue: submission order and the copy's barrier (to `FRAGMENT_SHADER` reads) make the frame see
//! them. The batch's staging buffers and command buffer are freed once its fence has signalled, checked at the
//! next submit. Waiting for the frames in flight ([`wait_idle`]) waits for the batch too, so what that wait lets
//! the scene free is no longer being copied either.
//!
//! Staging buffers are kept once their batch has run and reused for later uploads (up to [`POOL_BYTES`]), so an
//! upload rarely allocates host memory or touches fresh pages.
//!
//! An image must not be destroyed between its upload and the next [`submit`]: the scene frees what it draws some frames
//! after it last did, and [`discard`]s what it never drew.

use std::sync::{Arc, Mutex};

use anyhow::Result;
use ash::vk;
use gpu_allocator::vulkan::Allocator;

use super::{destroy_image, free_buffer, host_buffer, GpuBuffer, GpuImage};

/// The most bytes of idle staging buffers kept for reuse.
const POOL_BYTES: usize = 192 << 20;
/// The smallest staging buffer made: smaller uploads share sizes, so their buffers are reused.
const MIN_STAGING: usize = 256 << 10;

/// A staging buffer and its size in bytes.
struct Staging {
    buffer: GpuBuffer,
    capacity: usize,
}

struct Batch {
    pool: vk::CommandPool,
    cb: vk::CommandBuffer,
    staging: Vec<Staging>,
    /// What the batch fills that is not wanted any more ([`discard`]), freed with it.
    unwanted: (Vec<GpuBuffer>, Vec<GpuImage>),
}

struct Submitted {
    fence: vk::Fence,
    batch: Batch,
}

#[derive(Default)]
struct Uploads {
    recording: Option<Batch>,
    submitted: Vec<Submitted>,
    fences: Vec<vk::Fence>,
    /// Idle staging buffers, for reuse.
    idle: Vec<Staging>,
    allocator: Option<Arc<Mutex<Allocator>>>,
}

// One device per run, used from the main thread; the mutex only makes the static sound.
static UPLOADS: Mutex<Uploads> = Mutex::new(Uploads {
    recording: None,
    submitted: Vec::new(),
    fences: Vec::new(),
    idle: Vec::new(),
    allocator: None,
});

/// Copy `levels` one after another into a staging buffer, then record `commands` (given the command buffer and
/// the staging buffer, the levels from offset 0) into the open batch, beginning one from `pool` if none is open.
pub(super) fn record(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    pool: vk::CommandPool,
    levels: &[&[u8]],
    commands: impl FnOnce(vk::CommandBuffer, vk::Buffer),
) -> Result<()> {
    let mut up = UPLOADS.lock().unwrap();
    if up.allocator.is_none() {
        up.allocator = Some(allocator.clone());
    }
    if up.recording.is_none() {
        let cb = unsafe {
            device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0]
        };
        let begin = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        if let Err(e) = unsafe { device.begin_command_buffer(cb, &begin) } {
            unsafe { device.free_command_buffers(pool, &[cb]) };
            return Err(e.into());
        }
        up.recording = Some(Batch { pool, cb, staging: Vec::new(), unwanted: Default::default() });
    }
    let len: usize = levels.iter().map(|l| l.len()).sum();
    // The smallest idle buffer that holds it, or a new one.
    let best = up.idle.iter().enumerate().filter(|(_, s)| s.capacity >= len).min_by_key(|(_, s)| s.capacity);
    let staging = match best.map(|(i, _)| i) {
        Some(i) => up.idle.swap_remove(i),
        None => {
            let capacity = len.next_power_of_two().max(MIN_STAGING);
            let buffer = host_buffer(device, allocator, capacity, vk::BufferUsageFlags::TRANSFER_SRC, "scene.staging")?;
            Staging { buffer, capacity }
        }
    };
    let mapped = staging.buffer.allocation.as_ref().and_then(|a| a.mapped_slice()).expect("host-visible");
    let mut at = mapped.as_ptr() as *mut u8;
    for level in levels {
        // SAFETY: the buffer holds `capacity >= len` mapped bytes, and no batch uses an idle buffer.
        unsafe {
            std::ptr::copy_nonoverlapping(level.as_ptr(), at, level.len());
            at = at.add(level.len());
        }
    }
    let batch = up.recording.as_mut().expect("begun above");
    commands(batch.cb, staging.buffer.buffer);
    batch.staging.push(staging);
    Ok(())
}

/// Free buffers and images that no frame has drawn, once what uploads they are in have run.
pub(super) fn discard(
    device: &ash::Device,
    allocator: &Arc<Mutex<Allocator>>,
    buffers: Vec<GpuBuffer>,
    images: Vec<GpuImage>,
) {
    if buffers.is_empty() && images.is_empty() {
        return;
    }
    let mut up = UPLOADS.lock().unwrap();
    let Uploads { recording, submitted, .. } = &mut *up;
    match recording.as_mut().or(submitted.last_mut().map(|s| &mut s.batch)) {
        Some(batch) => {
            batch.unwanted.0.extend(buffers);
            batch.unwanted.1.extend(images);
        }
        None => free(device, allocator, (buffers, images)),
    }
}

fn free(device: &ash::Device, allocator: &Arc<Mutex<Allocator>>, (buffers, images): (Vec<GpuBuffer>, Vec<GpuImage>)) {
    for mut buffer in buffers {
        free_buffer(device, allocator, &mut buffer);
    }
    for image in images {
        destroy_image(device, allocator, Some(image));
    }
}

/// Submit the open batch, if any, and free the batches that have finished. Call before submitting a frame.
pub(crate) fn submit(device: &ash::Device, queue: vk::Queue) -> Result<()> {
    let mut up = UPLOADS.lock().unwrap();
    reap(device, &mut up, false);
    let Some(batch) = up.recording.take() else { return Ok(()) };
    let fence = match up.fences.pop() {
        Some(f) => f,
        None => unsafe { device.create_fence(&vk::FenceCreateInfo::default(), None)? },
    };
    let cbs = [batch.cb];
    let result = unsafe {
        device
            .end_command_buffer(batch.cb)
            .and_then(|()| device.queue_submit(queue, &[vk::SubmitInfo::default().command_buffers(&cbs)], fence))
    };
    if let Err(e) = result {
        // Not submitted: nothing runs, so it can go now.
        up.fences.push(fence);
        recycle(device, &mut up, batch);
        return Err(e.into());
    }
    up.submitted.push(Submitted { fence, batch });
    Ok(())
}

/// Submit the open batch and wait for every batch to finish.
pub(crate) fn wait_idle(device: &ash::Device, queue: vk::Queue) {
    if let Err(e) = submit(device, queue) {
        log::warn!("scene uploads: submit: {e}");
    }
    let mut up = UPLOADS.lock().unwrap();
    reap(device, &mut up, true);
}

/// Free everything, once the device is idle (before the allocator and the command pool go).
pub(crate) fn shutdown(device: &ash::Device) {
    let mut up = UPLOADS.lock().unwrap();
    let allocator = up.allocator.take();
    let mut batches: Vec<Batch> = up.recording.take().into_iter().collect();
    for s in std::mem::take(&mut up.submitted) {
        unsafe { device.destroy_fence(s.fence, None) };
        batches.push(s.batch);
    }
    let idle = std::mem::take(&mut up.idle);
    batches.push(Batch { pool: vk::CommandPool::null(), cb: vk::CommandBuffer::null(), staging: idle, unwanted: Default::default() });
    for batch in batches {
        if batch.cb != vk::CommandBuffer::null() {
            unsafe { device.free_command_buffers(batch.pool, &[batch.cb]) };
        }
        for s in batch.staging {
            destroy(device, allocator.as_ref(), s);
        }
        if let Some(allocator) = &allocator {
            free(device, allocator, batch.unwanted);
        }
    }
    for f in std::mem::take(&mut up.fences) {
        unsafe { device.destroy_fence(f, None) };
    }
}

/// Free the submitted batches that have finished (`wait`: wait for all of them first).
fn reap(device: &ash::Device, up: &mut Uploads, wait: bool) {
    if up.submitted.is_empty() {
        return;
    }
    if wait {
        let fences: Vec<vk::Fence> = up.submitted.iter().map(|s| s.fence).collect();
        let _ = unsafe { device.wait_for_fences(&fences, true, u64::MAX) };
    }
    let mut done = Vec::new();
    let Uploads { submitted, fences, .. } = &mut *up;
    submitted.retain_mut(|s| {
        if !unsafe { device.get_fence_status(s.fence) }.unwrap_or(false) {
            return true;
        }
        let _ = unsafe { device.reset_fences(&[s.fence]) };
        fences.push(s.fence);
        done.push(Batch {
            pool: s.batch.pool,
            cb: s.batch.cb,
            staging: std::mem::take(&mut s.batch.staging),
            unwanted: std::mem::take(&mut s.batch.unwanted),
        });
        false
    });
    for batch in done {
        recycle(device, up, batch);
    }
}

/// Free a batch that has run (or never will), keeping its staging buffers for reuse up to [`POOL_BYTES`].
fn recycle(device: &ash::Device, up: &mut Uploads, batch: Batch) {
    unsafe { device.free_command_buffers(batch.pool, &[batch.cb]) };
    if let Some(allocator) = &up.allocator {
        free(device, allocator, batch.unwanted);
    }
    let mut kept: usize = up.idle.iter().map(|s| s.capacity).sum();
    for s in batch.staging {
        if kept + s.capacity <= POOL_BYTES {
            kept += s.capacity;
            up.idle.push(s);
        } else {
            destroy(device, up.allocator.as_ref(), s);
        }
    }
}

fn destroy(device: &ash::Device, allocator: Option<&Arc<Mutex<Allocator>>>, s: Staging) {
    unsafe { device.destroy_buffer(s.buffer.buffer, None) };
    if let (Some(a), Some(allocator)) = (s.buffer.allocation, allocator) {
        let _ = allocator.lock().unwrap().free(a);
    }
}
