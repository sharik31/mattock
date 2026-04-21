# Title
Static In-Memory Index Crate (Rust)

## Description / Context

Build a Rust crate `static_index` that lets a developer declare indexes over a `Vec<T>` once at startup and serve queries from multiple threads. It replaces `Vec::iter().find(...)` linear scans over read-only reference datasets (users, products, geo codes, audit logs) with a small in-process library — no database in the loop.

The crate provides a builder-style API: the developer declares which indexes they want on record type `T`, feeds in a one-shot iterator of records, and receives a frozen, thread-safe handle `Store<T>`. After `build()` completes, the data structure is strictly read-only. Query APIs return iterators so callers can stop early. Concurrent reads from multiple threads MUST be safe without a mutex or rwlock on the read path.

## Tech Stack

- Language: Rust, edition `2021`, `rust-version = "1.75"`.
- Runtime dependencies: standard library only. `[dependencies]` in `Cargo.toml` MUST be empty.
- Dev dependencies: `[dev-dependencies]` in `Cargo.toml` MUST contain exactly two entries — `rand = "0.8"` and `criterion = "0.5"` — used only by the benchmark binary.
- Test framework: Rust built-in `#[test]`, invoked via `cargo test`.
- Benchmark framework: Criterion with `harness = false`, invoked via `cargo bench`.

## Key Requirements

### Index Declarations

1. Public generic struct `StoreBuilder<T>` with `T: Send + Sync + 'static`. Constructed via `StoreBuilder::<T>::new()` (no arguments), returning an empty builder.
2. The builder exposes exactly three index-declaration methods — `primary_key`, `secondary_key`, `range_index` — each consuming `self` and returning `Self` for chaining.
3. Every declared index carries a string name. If two indexes in the same store share a name, `build()` MUST return `Err(BuildError::DuplicateIndexName(name))`.
4. Method signatures:
   - `fn primary_key<K>(self, name: &str, extractor: fn(&T) -> K) -> Self` with `K: Hash + Eq + Clone + std::fmt::Debug + Send + Sync + 'static` — unique index. `Debug` is required because a primary-key collision produces `BuildError::DuplicatePrimaryKey { key_debug }` via `format!("{:?}", key)` (see §8).
   - `fn secondary_key<K>(self, name: &str, extractor: fn(&T) -> K) -> Self` with `K: Hash + Eq + Clone + Send + Sync + 'static` — non-unique index.
   - `fn range_index<K>(self, name: &str, extractor: fn(&T) -> K) -> Self` with `K: Ord + Clone + Send + Sync + 'static` — ordered index.
5. Composite keys MUST work by returning a tuple from the extractor (Rust's blanket tuple impls of `Hash`/`Eq`/`Ord` cover this). The crate MUST NOT introduce a dedicated composite-key API.

### Build Behavior

6. `fn build<I: IntoIterator<Item = T>>(self, records: I) -> Result<Store<T>, BuildError>` consumes the builder and the record stream, populates every index, and returns a frozen `Store<T>`.
7. Records are stored by value (owned) inside `Store<T>`. Query results return references borrowed from the store.
8. On the first duplicate primary key observed during record consumption, `build()` MUST return `Err(BuildError::DuplicatePrimaryKey { index, key_debug })`, where `index` is the declared index name and `key_debug` is `format!("{:?}", key)` of the second occurrence.
9. Validation order: index-name uniqueness is checked BEFORE any records are consumed; primary-key duplicates are detected during consumption.

### Store Type and Scan APIs

10. Public generic struct `Store<T>` with `T: Send + Sync + 'static`. `Store<T>` MUST implement `Send + Sync` whenever `T: Send + Sync + 'static`, and MUST NOT expose any public mutating method or public field.
11. `fn len(&self) -> usize` — number of records stored.
12. `fn is_empty(&self) -> bool` — `self.len() == 0`.
13. `fn iter(&self) -> impl Iterator<Item = &T> + '_` — yields every record exactly once, in the insertion order received from `build()`. MUST NOT allocate an auxiliary collection.

### Query APIs

All three query methods MUST NOT panic on any input combination.

14. `fn get_primary<'a, K>(&'a self, index: &str, key: &K) -> Box<dyn Iterator<Item = &'a T> + 'a>` with `K: Hash + Eq + 'static`. Yields a single-element iterator containing `&record` on hit. Yields an empty iterator when the key is absent, the index name is not declared, the index is not a primary-key index, or `K` does not match the key type declared at build time. The iterator shape keeps all three query APIs uniform per the seed's "query APIs that return iterators" contract.
15. `fn find_by_secondary<'a, K>(&'a self, index: &str, key: &K) -> Box<dyn Iterator<Item = &'a T> + 'a>` with `K: Hash + Eq + 'static`. Yields every record whose secondary key equals `key`, in insertion order. Returns an empty iterator when the index name is missing, the index is not a secondary-key index, `K` does not match the declared key type, or no record matches.
16. `fn find_in_range<'a, K, R>(&'a self, index: &str, range: R) -> Box<dyn Iterator<Item = &'a T> + 'a>` with `K: Ord + Clone + 'static`, `R: RangeBounds<K>`. Yields every record whose range-index key falls within `range`, sorted ascending by key; ties preserve insertion order. Returns an empty iterator when the index name is missing, the index is not a range index, or `K` does not match the declared key type. MUST accept every `RangeBounds` shape: `..`, `a..`, `..b`, `..=b`, `a..b`, `a..=b`, and explicit `(Bound<K>, Bound<K>)` pairs.

### Concurrency

17. `Store<T>` MUST be sharable across threads via `std::sync::Arc<Store<T>>`, with `Send + Sync` auto-derived from its field types. `Store<T>` MUST NOT hold any `std::sync::Mutex`, `std::sync::RwLock`, `std::cell::RefCell`, or `std::cell::UnsafeCell` field. The read path of every query method MUST NOT call `.lock()`, `.read()`, `.write()`, `.try_lock()`, `.try_read()`, or `.try_write()` on any value.

### Error Type

18. Public enum `BuildError` with exactly two variants:
    - `DuplicateIndexName(String)` — the offending name.
    - `DuplicatePrimaryKey { index: String, key_debug: String }` — where `key_debug` is `format!("{:?}", key)` of the second occurrence.
19. `BuildError` MUST implement `Debug`, `Display`, and `std::error::Error`. `Display` output:
    - `DuplicateIndexName("users")` → `duplicate index name: users`
    - `DuplicatePrimaryKey { index: "by_id".into(), key_debug: "42".into() }` → `duplicate primary key in index 'by_id': 42`

### Benchmarks

20. The crate MUST ship a Criterion benchmark binary at `benches/bench.rs`, declared in `Cargo.toml` as `[[bench]] name = "bench" harness = false`, runnable via `cargo bench`.
21. The benchmark MUST generate a deterministic dataset of exactly 100,000 records using `rand::rngs::StdRng::seed_from_u64(0xC0FFEE)` so results are reproducible across runs.
22. The benchmark MUST define exactly three Criterion benchmark groups named `primary_lookup`, `secondary_lookup`, and `range_query`. Each group MUST include exactly two benchmarks: one using the `static_index` query API and one linear-scan baseline over the same dataset. The baseline in `primary_lookup` MUST use `iter().find(...)`. The baselines in `secondary_lookup` and `range_query` MUST use `iter().filter(...).collect::<Vec<_>>()`. All three groups MUST emit comparable output under `target/criterion/`.
23. The crate MUST ship an example binary at `examples/space.rs`, declared in `Cargo.toml` as `[[example]] name = "space"`, runnable via `cargo run --example space --release`. The example MUST construct a `Store<T>` populated from the same deterministic 100,000-record dataset used by `benches/bench.rs` (generated via `rand::rngs::StdRng::seed_from_u64(0xC0FFEE)`), declare exactly one primary index, one secondary index, and one range index over it, then print to stdout the total record count and an approximate bytes-per-record overhead for each index. The overhead MUST be computed as an order-of-magnitude estimate derived solely from `std::mem::size_of` applied to the stored key type and per-entry positional metadata. Allocator-level, runtime-measured, or probe-based figures are forbidden. The estimation formula MUST be documented in a top-of-file comment.

### Code Standards

24. Code under `src/` outside `#[cfg(test)]` modules MUST NOT contain any `unwrap()`, `expect()`, or `unsafe` block. `benches/bench.rs` and `examples/space.rs` are outside the scope of this rule.
25. `cargo clippy --all-targets -- -D warnings` MUST pass with zero lints.
26. `cargo doc --no-deps` MUST succeed with no warnings. Every public type, method, associated function, and enum variant MUST carry a rustdoc comment. Doc comments on methods and associated functions MUST describe inputs, outputs, and error conditions. Public APIs MUST NOT panic on any input combination, and rustdoc blocks MUST NOT contain a `# Panics` section.

## Expected Interface

### Cargo.toml
- **Path:** `Cargo.toml`
- **Name:** Cargo package manifest
- **Type:** TOML configuration file
- **Input:** N/A
- **Output:** N/A
- **Description:** Declares `[package] name = "static_index"`, `edition = "2021"`, `rust-version = "1.75"`. Declares an explicit `[lib]` section with `name = "static_index"` and `path = "src/lib.rs"`. `[dependencies]` MUST be empty. `[dev-dependencies]` MUST contain exactly two entries: `rand = "0.8"` and `criterion = "0.5"`. Declares `[[bench]] name = "bench" harness = false` and `[[example]] name = "space"`.

### `src/lib.rs` — crate root
- **Path:** `src/lib.rs`
- **Name:** `static_index` crate root module
- **Type:** Rust library crate root
- **Input:** N/A
- **Output:** Public re-exports of `StoreBuilder`, `Store`, and `BuildError` at the crate root.
- **Description:** Tests reach the three public items as `static_index::StoreBuilder`, `static_index::Store`, `static_index::BuildError`.

### `StoreBuilder<T>`
- **Path:** `src/lib.rs`
- **Name:** `StoreBuilder<T>`
- **Type:** public generic struct, trait bound `T: Send + Sync + 'static`. No public fields.
- **Input:** N/A (constructed via `StoreBuilder::<T>::new`)
- **Output:** N/A
- **Description:** Collects index declarations before materialising a `Store<T>`. Tests construct a builder, chain declaration methods, and call `build()`.

### `StoreBuilder::<T>::new`
- **Path:** `src/lib.rs`
- **Name:** `StoreBuilder::<T>::new`
- **Type:** public associated function
- **Input:** none
- **Output:** `StoreBuilder<T>` with zero declared indexes
- **Description:** Returns an empty builder. Tests call it as `StoreBuilder::<Record>::new()`.

### `StoreBuilder::<T>::primary_key`
- **Path:** `src/lib.rs`
- **Name:** `StoreBuilder::<T>::primary_key`
- **Type:** public method, `fn primary_key<K>(self, name: &str, extractor: fn(&T) -> K) -> Self` with `K: Hash + Eq + Clone + std::fmt::Debug + Send + Sync + 'static`
- **Input:** `name: &str` (index name); `extractor: fn(&T) -> K` (non-capturing function pointer extracting the key from a record reference)
- **Output:** `StoreBuilder<T>` (chainable)
- **Description:** Declares a unique primary-key index. Duplicates observed during `build()` cause `build()` to return `Err(BuildError::DuplicatePrimaryKey { .. })`.

### `StoreBuilder::<T>::secondary_key`
- **Path:** `src/lib.rs`
- **Name:** `StoreBuilder::<T>::secondary_key`
- **Type:** public method, `fn secondary_key<K>(self, name: &str, extractor: fn(&T) -> K) -> Self` with `K: Hash + Eq + Clone + Send + Sync + 'static`
- **Input:** `name: &str`; `extractor: fn(&T) -> K`
- **Output:** `StoreBuilder<T>` (chainable)
- **Description:** Declares a non-unique secondary-key index. Duplicates are allowed and preserved. Composite keys are formed naturally by returning a tuple from `extractor`.

### `StoreBuilder::<T>::range_index`
- **Path:** `src/lib.rs`
- **Name:** `StoreBuilder::<T>::range_index`
- **Type:** public method, `fn range_index<K>(self, name: &str, extractor: fn(&T) -> K) -> Self` with `K: Ord + Clone + Send + Sync + 'static`
- **Input:** `name: &str`; `extractor: fn(&T) -> K`
- **Output:** `StoreBuilder<T>` (chainable)
- **Description:** Declares an ordered range index over `K`. Exercised via `Store::find_in_range`.

### `StoreBuilder::<T>::build`
- **Path:** `src/lib.rs`
- **Name:** `StoreBuilder::<T>::build`
- **Type:** public method, `fn build<I: IntoIterator<Item = T>>(self, records: I) -> Result<Store<T>, BuildError>`
- **Input:** `records` (any `IntoIterator` yielding `T`, consumed exactly once)
- **Output:** `Ok(Store<T>)` on success; `Err(BuildError::DuplicateIndexName(name))` when two declared indexes share a name; `Err(BuildError::DuplicatePrimaryKey { index, key_debug })` on the first primary-key collision encountered during record consumption.
- **Description:** Consumes the builder and the record stream, populates every index, returns a frozen `Store<T>`.

### `Store<T>`
- **Path:** `src/lib.rs`
- **Name:** `Store<T>`
- **Type:** public generic struct, trait bound `T: Send + Sync + 'static`. `Send + Sync` auto-derived. No public fields. No public mutating methods.
- **Input:** N/A (constructed only via `StoreBuilder::build`)
- **Output:** N/A
- **Description:** Read-only handle to the indexed dataset. Tests wrap instances in `Arc<Store<T>>` and move them between threads.

### `Store::<T>::len`
- **Path:** `src/lib.rs`
- **Name:** `Store::<T>::len`
- **Type:** public method, `fn len(&self) -> usize`
- **Input:** `&self`
- **Output:** `usize` — number of stored records
- **Description:** Total count of records consumed at build time.

### `Store::<T>::is_empty`
- **Path:** `src/lib.rs`
- **Name:** `Store::<T>::is_empty`
- **Type:** public method, `fn is_empty(&self) -> bool`
- **Input:** `&self`
- **Output:** `bool` — `true` when `self.len() == 0`
- **Description:** Convenience predicate.

### `Store::<T>::iter`
- **Path:** `src/lib.rs`
- **Name:** `Store::<T>::iter`
- **Type:** public method, `fn iter(&self) -> impl Iterator<Item = &T> + '_`
- **Input:** `&self`
- **Output:** Iterator yielding `&T` for every stored record exactly once, in insertion order.
- **Description:** Full scan. MUST NOT allocate an auxiliary collection.

### `Store::<T>::get_primary`
- **Path:** `src/lib.rs`
- **Name:** `Store::<T>::get_primary`
- **Type:** public method, `fn get_primary<'a, K>(&'a self, index: &str, key: &K) -> Box<dyn Iterator<Item = &'a T> + 'a>` with `K: Hash + Eq + 'static`
- **Input:** `index: &str`; `key: &K`
- **Output:** Boxed iterator yielding at most one `&T` — a single-element iterator on hit; empty iterator on miss, missing index, wrong index kind, or key-type mismatch.
- **Description:** Average O(1) primary-key lookup wrapped as a 0-or-1-element iterator so every query API has the same iterator-shaped return contract. MUST NOT panic.

### `Store::<T>::find_by_secondary`
- **Path:** `src/lib.rs`
- **Name:** `Store::<T>::find_by_secondary`
- **Type:** public method, `fn find_by_secondary<'a, K>(&'a self, index: &str, key: &K) -> Box<dyn Iterator<Item = &'a T> + 'a>` with `K: Hash + Eq + 'static`
- **Input:** `index: &str`; `key: &K`
- **Output:** Boxed iterator yielding `&T` for every record whose secondary key equals `key`, in insertion order. Empty iterator on miss, missing index, wrong index kind, or key-type mismatch.
- **Description:** Average O(1) lookup plus O(k) iteration. MUST NOT panic.

### `Store::<T>::find_in_range`
- **Path:** `src/lib.rs`
- **Name:** `Store::<T>::find_in_range`
- **Type:** public method, `fn find_in_range<'a, K, R>(&'a self, index: &str, range: R) -> Box<dyn Iterator<Item = &'a T> + 'a>` with `K: Ord + Clone + 'static`, `R: RangeBounds<K>`
- **Input:** `index: &str`; `range: R` (any `RangeBounds<K>`)
- **Output:** Boxed iterator yielding `&T` for every record whose range-index key falls within `range`, sorted ascending by key; ties preserve insertion order. Empty iterator on missing index, wrong index kind, or key-type mismatch.
- **Description:** O(log n + k) range lookup. Supports every `RangeBounds` shape (`..`, `a..`, `..b`, `..=b`, `a..b`, `a..=b`, and explicit `(Bound<K>, Bound<K>)`). MUST NOT panic.

### `BuildError`
- **Path:** `src/lib.rs`
- **Name:** `BuildError`
- **Type:** public enum
- **Input:** N/A
- **Output:** N/A
- **Description:** Variants `DuplicateIndexName(String)` and `DuplicatePrimaryKey { index: String, key_debug: String }`. Implements `Debug`, `Display`, `std::error::Error`. Exact `Display` strings per Key Requirements §19.

### `benches/bench.rs`
- **Path:** `benches/bench.rs`
- **Name:** `bench` (Criterion benchmark binary)
- **Type:** Criterion benchmark binary with `harness = false`
- **Input:** N/A — the dataset is generated internally: exactly 100,000 records from `rand::rngs::StdRng::seed_from_u64(0xC0FFEE)`.
- **Output:** Criterion output on stdout plus artefacts under `target/criterion/`.
- **Description:** Defines exactly three Criterion benchmark groups (`primary_lookup`, `secondary_lookup`, `range_query`). Each group contains one indexed benchmark using `static_index` query APIs and one linear-scan baseline over the same dataset, as specified in Key Requirements §20–§22. Runnable via `cargo bench`.

### `examples/space.rs`
- **Path:** `examples/space.rs`
- **Name:** `space` (Rust example binary)
- **Type:** Rust example binary
- **Input:** N/A — the dataset is generated internally: exactly 100,000 records from `rand::rngs::StdRng::seed_from_u64(0xC0FFEE)`, matching `benches/bench.rs`.
- **Output:** Prints to stdout the total record count and an approximate bytes-per-record overhead for each of three declared indexes (one primary, one secondary, one range).
- **Description:** Covers the "space" half of the seed's "space and time benchmarks against linear scan" mandate; companion to `benches/bench.rs`. The estimation formula is documented in a top-of-file comment and uses `std::mem::size_of` only (per Key Requirements §23). Runnable via `cargo run --example space --release`.

## Current State

Empty Cargo package skeleton with test files only.
