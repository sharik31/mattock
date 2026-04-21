// Covers Key Requirement §14: Store::get_primary — single-element iterator on
// hit, empty iterator on miss / missing index / wrong index kind / key-type
// mismatch. The method MUST NOT panic on any input combination.

mod common;
use common::{sample_store, Rec};

#[test]
fn get_primary_hit_yields_exactly_one_record() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.get_primary("by_id", &3u32).collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, 3);
    assert_eq!(hits[0].category, "a");
    assert_eq!(hits[0].priority, 30);
}

#[test]
fn get_primary_miss_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.get_primary("by_id", &9999u32).collect();
    assert!(hits.is_empty());
}

#[test]
fn get_primary_missing_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.get_primary("no_such_index", &1u32).collect();
    assert!(hits.is_empty());
}

#[test]
fn get_primary_against_secondary_index_yields_empty_iterator() {
    // by_cat is a secondary index; querying it as a primary index MUST yield
    // empty rather than panicking or returning spurious data.
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .get_primary("by_cat", &"a".to_string())
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn get_primary_against_range_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.get_primary("by_prio", &10i32).collect();
    assert!(hits.is_empty());
}

#[test]
fn get_primary_wrong_key_type_yields_empty_iterator() {
    // by_id was declared with K = u32; querying with a String K MUST yield
    // empty rather than panicking.
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .get_primary("by_id", &"not_a_u32".to_string())
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn get_primary_does_not_panic_on_any_input_combination() {
    // §14: "MUST NOT panic". If any of these inputs panicked, this test would
    // fail; collecting all branches into one test asserts the non-panic
    // contract explicitly.
    let store = sample_store();
    let _ = store.get_primary("by_id", &1u32).count();
    let _ = store.get_primary("by_id", &u32::MAX).count();
    let _ = store.get_primary("", &1u32).count();
    let _ = store.get_primary("missing", &1u32).count();
    let _ = store.get_primary("by_id", &0i64).count();
    let _ = store.get_primary("by_cat", &0u32).count();
}
