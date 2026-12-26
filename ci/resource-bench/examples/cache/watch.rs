//! Signal the start of plan destruction without pausing the writer.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

static ID: AtomicUsize = AtomicUsize::new(0);

pub(super) fn arm(id: &str) {
    assert!(!id.is_empty());
    assert_eq!(ID.swap(id.as_ptr().addr(), Ordering::Release), 0);
}

pub(super) fn released() -> bool {
    ID.load(Ordering::Acquire) == 0
}

struct Watch;

#[global_allocator]
static ALLOCATOR: Watch = Watch;

// SAFETY: System owns every allocation. The marker only compares addresses.
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Forward the caller's valid layout unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Forward the caller's valid layout unchanged.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: Forward the original pointer, layout and requested size.
        unsafe { System.realloc(ptr, layout, size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ptr.addr() == ID.load(Ordering::Relaxed) {
            ID.store(0, Ordering::Release);
        }
        // SAFETY: Forward the original System allocation and matching layout.
        unsafe { System.dealloc(ptr, layout) };
    }
}
