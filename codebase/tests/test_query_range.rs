// Covers Key Requirement §16: Store::find_in_range — sorted ascending by key,
// ties preserve insertion order, supports every RangeBounds shape, returns
// empty iterator on missing index / wrong kind / wrong type. MUST NOT panic.

mod common;
use common::{sample_store, Rec};

use std::ops::Bound;

// ---------- §16: ascending-by-key + insertion-order tie-breaking ----------

#[test]
fn find_in_range_yields_records_sorted_ascending_by_key() {
    // sample() priorities are: 10, 20, 30, 15, 5, 20.
    // Sorted: 5, 10, 15, 20, 20, 30.
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>("by_prio", ..)
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![5, 10, 15, 20, 20, 30]);
}

#[test]
fn find_in_range_preserves_insertion_order_for_ties() {
    // Priority=20 occurs on record id=2 (inserted 2nd) and id=6 (inserted 6th).
    // Tie-breaking MUST follow insertion order.
    let store = sample_store();
    let ids_at_20: Vec<u32> = store
        .find_in_range::<i32, _>("by_prio", 20..=20)
        .map(|r| r.id)
        .collect();
    assert_eq!(ids_at_20, vec![2, 6]);
}

// ---------- §16: every RangeBounds shape ---------------------------------

#[test]
fn find_in_range_supports_full_range_dotdot() {
    let store = sample_store();
    let n = store.find_in_range::<i32, _>("by_prio", ..).count();
    assert_eq!(n, 6);
}

#[test]
fn find_in_range_supports_range_from_a() {
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>("by_prio", 15..)
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![15, 20, 20, 30]);
}

#[test]
fn find_in_range_supports_range_to_exclusive_b() {
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>("by_prio", ..15)
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![5, 10]);
}

#[test]
fn find_in_range_supports_range_to_inclusive_b() {
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>("by_prio", ..=15)
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![5, 10, 15]);
}

#[test]
fn find_in_range_supports_half_open_a_to_b() {
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>("by_prio", 10..20)
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![10, 15]);
}

#[test]
fn find_in_range_supports_inclusive_a_to_b() {
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>("by_prio", 10..=20)
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![10, 15, 20, 20]);
}

#[test]
fn find_in_range_supports_explicit_bound_pair() {
    // (Bound::Excluded(5), Bound::Included(20)) covers priorities 10, 15, 20, 20.
    let store = sample_store();
    let priorities: Vec<i32> = store
        .find_in_range::<i32, _>(
            "by_prio",
            (Bound::Excluded(5), Bound::Included(20)),
        )
        .map(|r| r.priority)
        .collect();
    assert_eq!(priorities, vec![10, 15, 20, 20]);
}

// ---------- §16: error conditions yield empty iterator -------------------

#[test]
fn find_in_range_missing_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .find_in_range::<i32, _>("no_such_index", ..)
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn find_in_range_against_primary_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.find_in_range::<u32, _>("by_id", ..).collect();
    assert!(hits.is_empty());
}

#[test]
fn find_in_range_against_secondary_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .find_in_range::<String, _>("by_cat", ..)
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn find_in_range_wrong_key_type_yields_empty_iterator() {
    let store = sample_store();
    // by_prio is i32; querying with u64 MUST yield empty.
    let hits: Vec<&Rec> = store.find_in_range::<u64, _>("by_prio", ..).collect();
    assert!(hits.is_empty());
}

#[test]
fn find_in_range_empty_range_yields_empty_iterator() {
    // A valid range with no matches (5 < x < 10) — store has 5 and 10 but
    // nothing strictly between — MUST return empty without panicking.
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .find_in_range::<i32, _>(
            "by_prio",
            (Bound::Excluded(5), Bound::Excluded(10)),
        )
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn find_in_range_does_not_panic_on_any_input_combination() {
    let store = sample_store();
    let _ = store.find_in_range::<i32, _>("by_prio", ..).count();
    let _ = store.find_in_range::<i32, _>("by_prio", i32::MIN..i32::MAX).count();
    let _ = store.find_in_range::<i32, _>("missing", ..).count();
    let _ = store.find_in_range::<i32, _>("by_id", ..).count();
    let _ = store.find_in_range::<String, _>("by_prio", ..).count();
    let _ = store
        .find_in_range::<i32, _>(
            "by_prio",
            (Bound::Excluded(100), Bound::Included(50)),
        )
        .count();
}
