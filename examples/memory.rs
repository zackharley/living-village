// Isolated single-threaded probe. Requested heap bytes exclude allocator overhead.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use village::*;
struct Meter;
#[global_allocator]
static ALLOC: Meter = Meter;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
// SAFETY: forward every pointer and layout unchanged, without allocating inside the hooks.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            LIVE.fetch_add(l.size(), Relaxed);
            COUNT.fetch_add(1, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
fn main() {
    for n in [50, 100, 1000, 10000] {
        let base = LIVE.load(Relaxed);
        let mut w = World::new(7, n);
        let initial = LIVE.load(Relaxed) - base;
        let count = COUNT.load(Relaxed);
        w.advance(if n <= 100 { 180 * DAY } else { 3 * DAY });
        let routine = LIVE.load(Relaxed) - base;
        let allocations = COUNT.load(Relaxed) - count;
        let steps = w.steps;
        w.scenario("witness");
        w.advance(7 * DAY);
        w.check();
        let active = LIVE.load(Relaxed) - base;
        let history = serde_json::to_vec(&w.events).unwrap().len();
        println!(
            "n={n} initial={initial} routine={routine} routine_allocations={allocations} routine_steps={steps} after_case={active} heap_per_person={} event_json={history}",
            active / n
        );
    }
}
