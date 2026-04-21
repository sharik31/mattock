// Covers Key Requirement §5: composite keys MUST work by returning a tuple
// from the extractor. Exercises composite keys across all three index kinds
// (primary, secondary, range) to verify there is no special-casing — Rust's
// blanket tuple impls of Hash/Eq/Ord carry the work.

mod common;
use common::Rec;

use static_index::StoreBuilder;

// ---------- Composite primary key -----------------------------------------

#[test]
fn composite_primary_key_tuple_hit() {
    // Primary key is (category, id). Two different categories can share id=1.
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_cat_id", |r: &Rec| (r.category.clone(), r.id))
        .build(vec![
            Rec::new(1, "a", 10),
            Rec::new(1, "b", 20),
            Rec::new(2, "a", 30),
        ])
        .expect("composite primary key should build");
    let hits: Vec<&Rec> = store
        .get_primary("by_cat_id", &("a".to_string(), 1u32))
        .collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].priority, 10);
}

#[test]
fn composite_primary_key_detects_duplicate() {
    // Two records with the SAME (category, id) pair MUST trigger
    // DuplicatePrimaryKey.
    let result = StoreBuilder::<Rec>::new()
        .primary_key("by_cat_id", |r: &Rec| (r.category.clone(), r.id))
        .build(vec![Rec::new(1, "a", 10), Rec::new(1, "a", 99)]);
    assert!(result.is_err());
}

// ---------- Composite secondary key ---------------------------------------

#[test]
fn composite_secondary_key_tuple_groups_by_tuple() {
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .secondary_key("by_cat_prio", |r: &Rec| (r.category.clone(), r.priority))
        .build(vec![
            Rec::new(1, "a", 10),
            Rec::new(2, "a", 10), // same (cat, prio)
            Rec::new(3, "b", 10),
            Rec::new(4, "a", 20),
        ])
        .expect("composite secondary key should build");
    let ids: Vec<u32> = store
        .find_by_secondary("by_cat_prio", &("a".to_string(), 10i32))
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, vec![1, 2]);
}

// ---------- Composite range key -------------------------------------------

#[test]
fn composite_range_key_supports_tuple_range() {
    // Range over (category, priority) — all "a" records, across all priorities.
    let store = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .range_index("by_cat_prio", |r: &Rec| (r.category.clone(), r.priority))
        .build(vec![
            Rec::new(1, "a", 10),
            Rec::new(2, "a", 30),
            Rec::new(3, "b", 5),
            Rec::new(4, "a", 20),
        ])
        .expect("composite range key should build");
    let ids: Vec<u32> = store
        .find_in_range::<(String, i32), _>(
            "by_cat_prio",
            ("a".to_string(), i32::MIN)..=("a".to_string(), i32::MAX),
        )
        .map(|r| r.id)
        .collect();
    // Sorted ascending by (cat, prio): ("a",10)→id=1, ("a",20)→id=4, ("a",30)→id=2.
    assert_eq!(ids, vec![1, 4, 2]);
}

// ---------- No special API ------------------------------------------------

#[test]
fn composite_support_uses_standard_declaration_methods() {
    // §5: the crate MUST NOT introduce a dedicated composite-key API.
    // We verify indirectly: a composite key works through the normal
    // primary_key / secondary_key / range_index methods. If a separate API
    // existed, its absence wouldn't be observable through tests; but that
    // these three work as shown above establishes that the standard methods
    // are sufficient — which is the observable half of the requirement.
    let _ = StoreBuilder::<Rec>::new()
        .primary_key("p", |r: &Rec| (r.id, r.priority))
        .secondary_key("s", |r: &Rec| (r.category.clone(), r.priority))
        .range_index("r", |r: &Rec| (r.priority, r.id))
        .build(vec![Rec::new(1, "a", 1)])
        .expect("all three kinds must accept tuple keys via the same API");
}
