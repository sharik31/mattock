// Covers Key Requirements §10–§13: Store<T> scan API (len, is_empty, iter),
// including insertion-order preservation and exact-count iteration.

mod common;
use common::{sample, sample_store, Rec};

use static_index::StoreBuilder;

#[test]
fn len_matches_input_size() {
    let store = sample_store();
    assert_eq!(store.len(), sample().len());
}

#[test]
fn is_empty_is_true_for_empty_store() {
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(Vec::<Rec>::new())
        .unwrap();
    assert!(store.is_empty());
    assert_eq!(store.len(), 0);
}

#[test]
fn is_empty_is_false_for_populated_store() {
    let store = sample_store();
    assert!(!store.is_empty());
}

#[test]
fn is_empty_matches_len_zero() {
    // §12: is_empty() MUST equal self.len() == 0.
    let populated = sample_store();
    assert_eq!(populated.is_empty(), populated.len() == 0);

    let empty = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(Vec::<Rec>::new())
        .unwrap();
    assert_eq!(empty.is_empty(), empty.len() == 0);
}

#[test]
fn iter_preserves_insertion_order() {
    // §13: iter() yields every record exactly once, in the order received
    // from build()'s IntoIterator. sample() is [1, 2, 3, 4, 5, 6].
    let store = sample_store();
    let ids: Vec<u32> = store.iter().map(|r| r.id).collect();
    assert_eq!(ids, vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn iter_yields_each_record_exactly_once() {
    let store = sample_store();
    assert_eq!(store.iter().count(), store.len());
}

#[test]
fn iter_on_empty_store_yields_nothing() {
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(Vec::<Rec>::new())
        .unwrap();
    assert_eq!(store.iter().count(), 0);
}
