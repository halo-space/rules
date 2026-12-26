use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use serde::Serialize;

static ALLOCS: AtomicU64 = AtomicU64::new(0);
static DEALLOCS: AtomicU64 = AtomicU64::new(0);
static CURRENT: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Meter;

#[global_allocator]
static METER: Meter = Meter;

// SAFETY: Every operation forwards the original allocation contract to System.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The layout comes from the allocator contract.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            record_alloc(layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The layout comes from the allocator contract.
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            record_alloc(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: The pointer and layout come from the allocator contract.
        unsafe { System.dealloc(pointer, layout) };
        DEALLOCS.fetch_add(1, Ordering::Relaxed);
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: The pointer and layouts come from the allocator contract.
        let next = unsafe { System.realloc(pointer, layout, size) };
        if !next.is_null() {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
            if size >= layout.size() {
                record_alloc(size - layout.size());
            } else {
                CURRENT.fetch_sub(layout.size() - size, Ordering::Relaxed);
            }
        }
        next
    }
}

fn record_alloc(size: usize) {
    let current = CURRENT
        .fetch_add(size, Ordering::Relaxed)
        .saturating_add(size);
    let mut peak = PEAK.load(Ordering::Relaxed);
    while current > peak {
        match PEAK.compare_exchange_weak(peak, current, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(next) => peak = next,
        }
    }
}

pub(super) fn live() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

pub(super) fn reset() {
    ALLOCS.store(0, Ordering::Relaxed);
    DEALLOCS.store(0, Ordering::Relaxed);
    let current = live();
    BASE.store(current, Ordering::Relaxed);
    PEAK.store(current, Ordering::Relaxed);
}

#[derive(Serialize)]
pub(super) struct Alloc {
    pub(super) calls: u64,
    frees: u64,
    pub(super) peak_bytes: usize,
}

pub(super) fn snapshot() -> Alloc {
    Alloc {
        calls: ALLOCS.load(Ordering::Relaxed),
        frees: DEALLOCS.load(Ordering::Relaxed),
        peak_bytes: PEAK
            .load(Ordering::Relaxed)
            .saturating_sub(BASE.load(Ordering::Relaxed)),
    }
}
