// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors
//! C2: a switched-off trace allocates nothing per call (R1). Own test binary, because it
//! replaces the global allocator.

// A counting allocator needs `unsafe impl GlobalAlloc`; it only forwards to `System`.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use lohuwika_trace::Trace;

thread_local! {
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same contract as the caller's.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: same contract as the caller's.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same contract as the caller's.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn allocs() -> u64 {
    ALLOCS.with(Cell::get)
}

/// 1000 calls; returns the allocations in this thread during them.
fn thousand_calls(trace: &Trace, args: &serde_json::Value, answer: &str) -> u64 {
    let before = allocs();
    for _ in 0..1000 {
        let mut c = trace.call("test_tool", args);
        c.result(answer);
        c.error("T001", "never recorded");
    }
    allocs() - before
}

#[test]
fn c2_off_trace_allocates_nothing() {
    let args = serde_json::json!({"size": 1024, "path": "a/b"});
    let answer = "x".repeat(1024);
    assert_eq!(thousand_calls(&Trace::off(), &args, &answer), 0);
}

#[test]
fn c2_counter_sees_allocations_of_an_on_trace() {
    // Negative: the allocator counts, so the 0 above means something.
    let dir = std::env::temp_dir().join(format!("lohuwika-trace-{}-alloc", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut o = lohuwika_trace::TraceOptions::new("cli");
    o.home = None;
    let trace = Trace::open(&dir, o).expect("open trace");
    let args = serde_json::json!({"size": 1});
    assert!(thousand_calls(&trace, &args, "x") >= 1000);
    drop(trace);
    let _ = std::fs::remove_dir_all(&dir);
}
