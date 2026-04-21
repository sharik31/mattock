// Covers Key Requirement §15: Store::find_by_secondary — yields all matching
// records in insertion order, empty iterator on miss / wrong kind / wrong
// type / missing index. MUST NOT panic on any input combination.

mod common;
use common::{sample_store, Rec};

#[test]
fn find_by_secondary_yields_all_matches_in_insertion_order() {
    // sample() places category "a" on records 1, 3, 5. Per §15 the iterator
    // MUST yield them in that exact insertion order.
    let store = sample_store();
    let ids: Vec<u32> = store
        .find_by_secondary("by_cat", &"a".to_string())
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, vec![1, 3, 5]);
}

#[test]
fn find_by_secondary_single_match_works() {
    let store = sample_store();
    let ids: Vec<u32> = store
        .find_by_secondary("by_cat", &"c".to_string())
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, vec![4]);
}

#[test]
fn find_by_secondary_miss_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .find_by_secondary("by_cat", &"z".to_string())
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn find_by_secondary_missing_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store
        .find_by_secondary("no_such_index", &"a".to_string())
        .collect();
    assert!(hits.is_empty());
}

#[test]
fn find_by_secondary_against_primary_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.find_by_secondary("by_id", &1u32).collect();
    assert!(hits.is_empty());
}

#[test]
fn find_by_secondary_against_range_index_yields_empty_iterator() {
    let store = sample_store();
    let hits: Vec<&Rec> = store.find_by_secondary("by_prio", &10i32).collect();
    assert!(hits.is_empty());
}

#[test]
fn find_by_secondary_wrong_key_type_yields_empty_iterator() {
    let store = sample_store();
    // by_cat was declared with K = String; querying with i32 MUST yield empty.
    let hits: Vec<&Rec> = store.find_by_secondary("by_cat", &42i32).collect();
    assert!(hits.is_empty());
}

#[test]
fn find_by_secondary_does_not_panic_on_any_input_combination() {
    let store = sample_store();
    let _ = store.find_by_secondary("by_cat", &"a".to_string()).count();
    let _ = store.find_by_secondary("by_cat", &"".to_string()).count();
    let _ = store.find_by_secondary("", &"a".to_string()).count();
    let _ = store.find_by_secondary("missing", &"a".to_string()).count();
    let _ = store.find_by_secondary("by_id", &"a".to_string()).count();
    let _ = store.find_by_secondary("by_cat", &0u32).count();
}
