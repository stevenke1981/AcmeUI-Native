//! Process-wide allocation counter used as the global allocator.
//!
//! Every `alloc`, `alloc_zeroed` and `realloc` adds one event and the bytes it
//! requested (a `realloc` counts its full new size). Frees are not counted. The
//! counters are global atomics, so a snapshot taken around one call on the main
//! thread is exact for that call only while no other thread allocates; the
//! runner is single-threaded. Counting adds two relaxed atomic increments per
//! allocation to every timed sample.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

pub struct CountingAlloc;

static EVENTS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);

fn record(bytes: usize) {
    EVENTS.fetch_add(1, Ordering::Relaxed);
    BYTES.fetch_add(bytes as u64, Ordering::Relaxed);
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged; counting touches only atomics and never allocates.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        // SAFETY: forwarded unchanged; the caller upholds `GlobalAlloc::alloc`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        // SAFETY: forwarded unchanged; the caller upholds `GlobalAlloc::alloc_zeroed`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; the caller upholds `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(new_size);
        // SAFETY: forwarded unchanged; the caller upholds `GlobalAlloc::realloc`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// Allocation events and requested bytes, as a running total or a difference.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AllocCount {
    pub events: u64,
    pub bytes: u64,
}

impl AllocCount {
    /// Totals since the process started.
    pub fn now() -> Self {
        Self {
            events: EVENTS.load(Ordering::Relaxed),
            bytes: BYTES.load(Ordering::Relaxed),
        }
    }

    /// What was allocated between `earlier` and `self`.
    pub fn since(self, earlier: Self) -> Self {
        Self {
            events: self.events.saturating_sub(earlier.events),
            bytes: self.bytes.saturating_sub(earlier.bytes),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;

    // Other test threads may allocate at the same time, so these assert lower
    // bounds only: concurrent work can raise a difference but never lower it.
    #[test]
    fn a_heap_allocation_is_counted_with_its_size() {
        let before = AllocCount::now();
        let buffer = black_box(Vec::<u8>::with_capacity(4096));
        let used = AllocCount::now().since(before);
        drop(buffer);
        assert!(used.events >= 1, "{used:?}");
        assert!(used.bytes >= 4096, "{used:?}");
    }

    #[test]
    fn realloc_counts_the_new_size() {
        let mut buffer = black_box(Vec::<u8>::with_capacity(16));
        let before = AllocCount::now();
        buffer.reserve_exact(8192);
        let used = AllocCount::now().since(before);
        black_box(&buffer);
        assert!(used.events >= 1 && used.bytes >= 8192, "{used:?}");
    }
}
