//! Shared read-only bytes a grid (and a pack) reads in place: a heap buffer, or a file mapped read-only by the pack
//! crate (the continents' grids are 140-150 MB each; mapped, every process that opens one shares one page-cache copy
//! and only the pages the maps touch are resident).

use std::any::Any;
use std::sync::Arc;

/// Immutable bytes kept alive by their owner; cheap to clone; derefs to `[u8]` (one pointer and a length, no
/// indirection on a read).
#[derive(Clone)]
pub struct Blob {
    ptr: *const u8,
    len: usize,
    _owner: Arc<dyn Any + Send + Sync>,
}

// SAFETY: the bytes are immutable for the owner's lifetime (the constructors' contract) and the owner is Send + Sync.
unsafe impl Send for Blob {}
unsafe impl Sync for Blob {}

impl Blob {
    /// Bytes owned elsewhere.
    ///
    /// # Safety
    /// `ptr..ptr + len` must stay valid and unchanged for as long as `owner` lives (a mapping `owner` unmaps on drop,
    /// an allocation it frees on drop).
    pub unsafe fn from_raw_parts(owner: Arc<dyn Any + Send + Sync>, ptr: *const u8, len: usize) -> Blob {
        Blob { ptr, len, _owner: owner }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl std::ops::Deref for Blob {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        // SAFETY: see the constructors (a heap buffer owned by `_owner`, or a live read-only mapping)
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl From<Arc<[u8]>> for Blob {
    fn from(a: Arc<[u8]>) -> Blob {
        let (ptr, len) = (a.as_ptr(), a.len());
        Blob { ptr, len, _owner: Arc::new(a) }
    }
}

impl From<Vec<u8>> for Blob {
    fn from(v: Vec<u8>) -> Blob {
        let a: Arc<[u8]> = v.into();
        a.into()
    }
}

impl std::fmt::Debug for Blob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Blob({} bytes)", self.len)
    }
}
