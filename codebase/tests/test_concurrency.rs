// Covers Key Requirement §17: Store<T> is Send + Sync (auto-derived), shareable
// across threads via std::sync::Arc<Store<T>>. Exercised via both compile-time
// trait-assertion helpers and runtime multi-threaded queries.

mod common;
use common::{sample_store, Rec};

use static_index::Store;
use std::sync::Arc;
use std::thread;

#[test]
fn store_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Store<Rec>>();
}

#[test]
fn store_is_sync() {
    fn assert_sync<T: Sync>() {}
    assert_sync::<Store<Rec>>();
}

#[test]
fn store_can_be_wrapped_in_arc_and_cloned() {
    let store = Arc::new(sample_store());
    let cloned = Arc::clone(&store);
    assert_eq!(store.len(), cloned.len());
}

#[test]
fn arc_store_can_be_moved_into_thread() {
    let store = Arc::new(sample_store());
    let handle = thread::spawn(move || {
        store.get_primary("by_id", &3u32).count()
    });
    assert_eq!(handle.join().unwrap(), 1);
}

#[test]
fn many_threads_query_concurrently_without_data_races() {
    // Eight reader threads each perform many queries. If the read path
    // relied on locks or interior mutability without proper synchronization,
    // this test would trip the thread sanitizer or produce incorrect results.
    let store = Arc::new(sample_store());
    let mut handles = Vec::new();
    for t in 0..8 {
        let s = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            let mut total_hits = 0usize;
            for _ in 0..1_000 {
                total_hits += s.get_primary("by_id", &(((t as u32) % 6) + 1)).count();
                total_hits += s.find_by_secondary("by_cat", &"a".to_string()).count();
                total_hits += s.find_in_range::<i32, _>("by_prio", ..).count();
            }
            total_hits
        }));
    }
    let totals: Vec<usize> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    // Each thread does 1000 iterations; each iteration does at least 1 hit
    // from get_primary, 3 hits from find_by_secondary (category "a" has 3
    // records), and 6 hits from the full-range scan → 10 hits per iter.
    for total in &totals {
        assert_eq!(*total, 10 * 1_000);
    }
}
