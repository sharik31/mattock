// Covers Key Requirements §1–§9: StoreBuilder construction, index declaration,
// chaining, accepted ingestion shapes, duplicate-name detection, duplicate
// primary-key detection, and validation-order guarantee.

mod common;
use common::{sample, Rec};

use static_index::{BuildError, StoreBuilder};

// ---------- §1, §2: construction and chaining ---------------------------

#[test]
fn new_returns_empty_builder() {
    // Should be constructable with no arguments and no observable side effects.
    let _builder: StoreBuilder<Rec> = StoreBuilder::<Rec>::new();
}

#[test]
fn builder_chains_all_three_declaration_methods() {
    // Every method consumes self and returns Self, so chaining must compile
    // and produce a valid builder.
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .secondary_key("by_cat", |r: &Rec| r.category.clone())
        .range_index("by_prio", |r: &Rec| r.priority)
        .build(sample())
        .expect("chained declarations should build");
    assert_eq!(store.len(), 6);
}

// ---------- §3: duplicate index name --------------------------------------

#[test]
fn duplicate_index_name_across_kinds_is_rejected() {
    let result = StoreBuilder::<Rec>::new()
        .primary_key("key", |r: &Rec| r.id)
        .secondary_key("key", |r: &Rec| r.category.clone())
        .build(sample());
    match result {
        Err(BuildError::DuplicateIndexName(name)) => assert_eq!(name, "key"),
        other => panic!("expected DuplicateIndexName, got {:?}", other.err()),
    }
}

#[test]
fn duplicate_index_name_same_kind_is_rejected() {
    let result = StoreBuilder::<Rec>::new()
        .secondary_key("cat", |r: &Rec| r.category.clone())
        .secondary_key("cat", |r: &Rec| r.category.clone())
        .build(sample());
    assert!(matches!(
        result,
        Err(BuildError::DuplicateIndexName(ref n)) if n == "cat"
    ));
}

// ---------- §6: build() accepts any IntoIterator -------------------------

#[test]
fn build_accepts_vec() {
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(sample())
        .expect("Vec<Rec> is an IntoIterator<Item = Rec>");
    assert_eq!(store.len(), 6);
}

#[test]
fn build_accepts_array() {
    let arr = [Rec::new(1, "a", 1), Rec::new(2, "b", 2)];
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(arr)
        .expect("array is an IntoIterator<Item = Rec>");
    assert_eq!(store.len(), 2);
}

#[test]
fn build_accepts_map_iterator() {
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build((0..5u32).map(|i| Rec::new(i, "x", i as i32)))
        .expect("Map<..., Rec> is an IntoIterator<Item = Rec>");
    assert_eq!(store.len(), 5);
}

#[test]
fn build_accepts_empty_input() {
    let empty: Vec<Rec> = vec![];
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(empty)
        .expect("empty input should be accepted");
    assert_eq!(store.len(), 0);
    assert!(store.is_empty());
}

// ---------- §7: records stored by value (owned) --------------------------

#[test]
fn records_are_owned_by_the_store() {
    // Feed the records via an iterator that fully consumes an owned Vec.
    // After build() returns, the original vec is gone; the store must still
    // yield valid &T references — proving it owns the data.
    let store = {
        let input = sample();
        StoreBuilder::<Rec>::new()
            .primary_key("by_id", |r: &Rec| r.id)
            .build(input)
            .expect("build should succeed")
    };
    let hit: Vec<&Rec> = store.get_primary("by_id", &3u32).collect();
    assert_eq!(hit.len(), 1);
    assert_eq!(hit[0].category, "a");
    assert_eq!(hit[0].priority, 30);
}

// ---------- §8: duplicate primary key -----------------------------------

#[test]
fn duplicate_primary_key_returns_duplicate_primary_key_error() {
    let dupes = vec![Rec::new(1, "a", 10), Rec::new(1, "b", 20)];
    let result = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(dupes);
    match result {
        Err(BuildError::DuplicatePrimaryKey { index, key_debug }) => {
            assert_eq!(index, "by_id");
            // key_debug MUST be format!("{:?}", key) of the second occurrence.
            // For u32(1) that is "1".
            assert_eq!(key_debug, "1");
        }
        other => panic!("expected DuplicatePrimaryKey, got {:?}", other.err()),
    }
}

#[test]
fn duplicate_primary_key_reports_first_collision_only() {
    // Two separate duplicate groups: ids 1 and 2 each collide. The first
    // collision encountered during iteration is id=1, so the error MUST
    // report index="by_id", key_debug="1" — not "2".
    let records = vec![
        Rec::new(1, "a", 1),
        Rec::new(2, "b", 2),
        Rec::new(1, "c", 3), // first collision — should be reported
        Rec::new(2, "d", 4), // later collision — ignored
    ];
    let result = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(records);
    match result {
        Err(BuildError::DuplicatePrimaryKey { index, key_debug }) => {
            assert_eq!(index, "by_id");
            assert_eq!(key_debug, "1");
        }
        other => panic!("expected DuplicatePrimaryKey for key=1, got {:?}", other.err()),
    }
}

// ---------- §9: validation order ----------------------------------------

#[test]
fn name_uniqueness_checked_before_records_are_consumed() {
    // The records below contain a duplicate primary key (id=1 twice), which
    // would raise DuplicatePrimaryKey IF records were consumed. But the two
    // indexes share the name "key", so per §9 the name check MUST fire first
    // and the error MUST be DuplicateIndexName, not DuplicatePrimaryKey.
    let records = vec![Rec::new(1, "a", 10), Rec::new(1, "b", 20)];
    let result = StoreBuilder::<Rec>::new()
        .primary_key("key", |r: &Rec| r.id)
        .secondary_key("key", |r: &Rec| r.category.clone())
        .build(records);
    assert!(
        matches!(result, Err(BuildError::DuplicateIndexName(ref n)) if n == "key"),
        "name-uniqueness must be checked before record ingestion; got {:?}",
        result.err()
    );
}
