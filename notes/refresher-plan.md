# Rust Refresher Plan

Goal: recall enough Rust to build `projects/tfid-rs` and `projects/web-server` without looking up every step.

## How to work

1. Try the exercise from memory first.
2. Read the compiler error before asking for help.
3. Ask for a refresher only on the concept that is blocking you.
4. Write down what you had forgotten in `notes/<topic>/`, using the same folder name as the exercise.

Each exercise goes in `exercises/<topic>/<name>.rs` and needs a `main` function and an `[[example]]` entry in `Cargo.toml`. Run it with `cargo run --example <name>`.

## Topics

### 1. Basics

- [x] `calculator`: functions, parameters, return values
- [x] Extend `calculator`: subtraction, multiplication, division
- [x] `control-flow`: `if`, `loop`, `while`, `for`, ranges
- [x] `structs`: fields, `impl`, methods
- [ ] `enums`: variants with data
- [ ] `pattern-matching`: `match`, `if let`, exhaustiveness

Recall check: why does `x + y` have no semicolon in `add_ops`?

Recall check: rewrite the calculator's operations as an enum and handle them with `match`.

### 2. Ownership

- [ ] `move-semantics`: moves, `Copy`, `Clone`
- [ ] `borrowing`: shared references
- [ ] `mutable-references`: `&mut` and the borrowing rules
- [ ] `slices`: `&str` and `&[T]`
- [ ] `strings`: `String` vs `&str`, formatting

Recall check: why can't you use a `String` after passing it to a function by value, when a `u32` still works?

### 3. Collections

- [ ] `vectors`: `Vec<T>`, iterating, indexing vs `get`
- [ ] `hashmaps`: `HashMap`, the `entry` API
- [ ] `word-count`: count the words in a string

Recall check: what is the difference between `iter()`, `iter_mut()`, and `into_iter()`?

### 4. Error handling

- [ ] `option`: `Option<T>`, handling a missing value
- [ ] `result`: `Result<T, E>`, returning errors
- [ ] `error-propagation`: the `?` operator, custom error types

Recall check: make the calculator's division return an error on a zero divisor instead of panicking.

### 5. Abstractions

- [ ] `traits`: defining and implementing traits
- [ ] `generics`: generic functions, trait bounds
- [ ] `iterators`: `map`, `filter`, `collect`, closures

Recall check: rewrite `word-count` using iterator methods.

### 6. Lifetimes

- [ ] `references`: dangling references, what the borrow checker prevents
- [ ] `lifetime-annotations`: functions and structs that hold references

Recall check: write a function that returns the longer of two `&str` values.

### 7. Modules and tests

- [ ] Split code across modules, `pub`, `use`
- [ ] Unit tests with `#[cfg(test)]`
- [ ] Integration tests in `tests/`

Recall check: why can integration tests only use a crate's public API?

### 9. Threads

Reference: `07_threads` in `100-exercises-to-learn-rust`.

- [ ] `threads`: `thread::spawn`, `join`, `move` closures
- [ ] `static-data`: `'static` and why spawned threads require it
- [ ] `scoped-threads`: `thread::scope`, borrowing local data
- [ ] `channels`: `mpsc`, senders and receivers, bounded channels
- [ ] `interior-mutability`: `Cell`, `RefCell`
- [ ] `locks`: `Arc`, `Mutex`, `RwLock`
- [ ] `sync-traits`: `Send` and `Sync`

Recall check: why does sharing a counter across threads need `Arc<Mutex<T>>` rather than `Rc<RefCell<T>>`?

## Project: `tfid-rs`

Build TF-IDF as a library. It currently holds only the `cargo new` template.

- [ ] Split a document into tokens
- [ ] Compute term frequency
- [ ] Compute inverse document frequency across documents
- [ ] Combine them into TF-IDF scores
- [ ] Handle edge cases: empty documents, unknown terms
- [ ] Add tests for each step
- [ ] Score documents in parallel with threads
- [ ] Run `cargo fmt` and `cargo clippy` and fix what they report

## Project: `web-server`

Build a small web API with `tokio` and `axum` that serves `tfid-rs` scores.

Reference: `08_futures` in `100-exercises-to-learn-rust`.

- [ ] Recall `async fn`, `.await`, and `tokio::spawn` by writing a TCP echo server
- [ ] Return a response from a single `axum` route
- [ ] Add a route that accepts documents as JSON
- [ ] Add a route that returns TF-IDF scores from `tfid-rs`
- [ ] Share the document store across requests
- [ ] Return proper status codes for invalid requests
- [ ] Add tests for each route
- [ ] Run `cargo fmt` and `cargo clippy` and fix what they report

## Optional project: `tfid-py`

Call `tfid-rs` from Python with `PyO3` and `maturin`. Keep the bindings in this crate so `tfid-rs` stays free of Python code.

- [ ] Build a Python module with one `#[pyfunction]` and import it after `maturin develop`
- [ ] Convert between Python and Rust types: `str`, `list`, `dict`
- [ ] Wrap the TF-IDF scorer in a `#[pyclass]` with `#[pymethods]`
- [ ] Turn Rust errors into Python exceptions with `PyErr`
- [ ] Release the GIL during scoring so Python threads can keep running
- [ ] Add `pytest` tests that call the module from Python
- [ ] Compare the speed with a pure Python version

## Optional project: `data-processor`

Build a CLI in `projects/data-processor/` that processes JSONL files.

- [ ] Parse command-line arguments with `clap`
- [ ] Read a file line by line with `BufReader`, without loading it all into memory
- [ ] Parse each line with `serde_json`
- [ ] Add filter and field selection options
- [ ] Write results to stdout or an output file
- [ ] Report malformed lines with their line numbers and keep going
- [ ] Add integration tests in `tests/` that run the CLI
- [ ] Run `cargo fmt` and `cargo clippy` and fix what they report
