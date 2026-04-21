// Shared fixtures for the static_index integration test suite.
// Placed under tests/common/mod.rs so Cargo does not build it as its own
// test binary (the subdirectory convention skips compilation as a root test).

#![allow(dead_code)]

use static_index::{Store, StoreBuilder};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rec {
    pub id: u32,
    pub category: String,
    pub priority: i32,
}

impl Rec {
    pub fn new(id: u32, category: &str, priority: i32) -> Self {
        Self { id, category: category.to_string(), priority }
    }
}

/// Sample dataset used across most tests. Insertion order is significant
/// and is referenced by the ordering-contract tests.
pub fn sample() -> Vec<Rec> {
    vec![
        Rec::new(1, "a", 10),
        Rec::new(2, "b", 20),
        Rec::new(3, "a", 30),
        Rec::new(4, "c", 15),
        Rec::new(5, "a", 5),
        Rec::new(6, "b", 20), // tied priority with id=2
    ]
}

/// Build a store with all three index kinds over the sample dataset.
pub fn sample_store() -> Store<Rec> {
    StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .secondary_key("by_cat", |r: &Rec| r.category.clone())
        .range_index("by_prio", |r: &Rec| r.priority)
        .build(sample())
        .expect("sample dataset should build successfully")
}
