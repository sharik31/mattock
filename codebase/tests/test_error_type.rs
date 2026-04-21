// Covers Key Requirements §18–§19: BuildError has exactly two variants, MUST
// implement Debug + Display + std::error::Error, and Display output strings
// are exact.

mod common;
use common::Rec;

use static_index::{BuildError, StoreBuilder};
use std::error::Error;

#[test]
fn build_error_implements_debug() {
    // Must compile; ensures BuildError: Debug.
    let e = BuildError::DuplicateIndexName("users".into());
    let _: String = format!("{:?}", e);
}

#[test]
fn build_error_implements_display() {
    // Must compile; ensures BuildError: Display.
    let e = BuildError::DuplicateIndexName("users".into());
    let _: String = format!("{}", e);
}

#[test]
fn build_error_implements_std_error_trait() {
    // Coerce &BuildError into &dyn Error. If BuildError did not implement
    // std::error::Error, this would fail to compile.
    let e = BuildError::DuplicateIndexName("x".into());
    let dyn_err: &dyn Error = &e;
    let _: String = dyn_err.to_string();
}

// ---------- §19: exact Display strings ----------------------------------

#[test]
fn display_duplicate_index_name_matches_exactly() {
    let e = BuildError::DuplicateIndexName("users".into());
    assert_eq!(format!("{}", e), "duplicate index name: users");
}

#[test]
fn display_duplicate_primary_key_matches_exactly() {
    let e = BuildError::DuplicatePrimaryKey {
        index: "by_id".into(),
        key_debug: "42".into(),
    };
    assert_eq!(format!("{}", e), "duplicate primary key in index 'by_id': 42");
}

// ---------- §8: key_debug is format!("{:?}", key) -----------------------

#[test]
fn key_debug_uses_debug_formatting_for_integers() {
    let result = StoreBuilder::<Rec>::new()
        .primary_key("by_id", |r: &Rec| r.id)
        .build(vec![Rec::new(7, "a", 1), Rec::new(7, "b", 2)]);
    match result {
        Err(BuildError::DuplicatePrimaryKey { index, key_debug }) => {
            assert_eq!(index, "by_id");
            // Debug of u32(7) is "7"
            assert_eq!(key_debug, "7");
        }
        other => panic!("expected DuplicatePrimaryKey, got {:?}", other.err()),
    }
}

#[test]
fn key_debug_uses_debug_formatting_for_strings() {
    // Debug of String("hello") is "\"hello\"" — with the surrounding quotes.
    let result = StoreBuilder::<Rec>::new()
        .primary_key("by_name", |r: &Rec| format!("name_{}", r.id))
        .build(vec![Rec::new(1, "x", 0), Rec::new(1, "y", 0)]);
    match result {
        Err(BuildError::DuplicatePrimaryKey { index, key_debug }) => {
            assert_eq!(index, "by_name");
            assert_eq!(key_debug, "\"name_1\"");
        }
        other => panic!("expected DuplicatePrimaryKey, got {:?}", other.err()),
    }
}

#[test]
fn key_debug_uses_debug_formatting_for_tuples() {
    // Debug of (String, u32) is "(\"a\", 1)".
    let result = StoreBuilder::<Rec>::new()
        .primary_key("by_cat_id", |r: &Rec| (r.category.clone(), r.id))
        .build(vec![
            Rec::new(1, "a", 10),
            Rec::new(1, "a", 20), // same (category, id) — collision
        ]);
    match result {
        Err(BuildError::DuplicatePrimaryKey { index, key_debug }) => {
            assert_eq!(index, "by_cat_id");
            assert_eq!(key_debug, "(\"a\", 1)");
        }
        other => panic!("expected DuplicatePrimaryKey, got {:?}", other.err()),
    }
}
