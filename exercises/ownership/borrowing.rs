// Exercise: borrowing (shared references `&T` only; `&mut` comes in `mutable-references`)
//
// Goal: compute stats on a String without taking ownership of it.
//
// 1. In `main`, create a String with a sentence,
//    e.g. "the quick brown fox jumps over the lazy dog".
// 2. Write `fn word_count(text: &String) -> usize`
//    -> returns the number of words.
// 3. Write `fn longest_word_len(text: &String) -> usize`
//    -> returns the length of the longest word.
// 4. Write `fn contains_word(text: &String, word: &String) -> bool`
//    -> returns whether `word` is one of the words in `text`.
// 5. Call all three on the same String, one after another, and print the results.
// 6. At the end, print the original String: it must still be owned by `main`.
//
// Break it on purpose:
// - Change one function to take `String` instead of `&String`, read the compiler
//   error at step 6, then put the `&` back.
// - Create two shared references at once (`let a = &text; let b = &text;`)
//   and print both. It compiles: many `&T` are allowed at the same time.
//
// Note: clippy will suggest `&str` instead of `&String`. Ignore it for now,
// that's the `slices` exercise.
//
// Recall check (answer in a comment below):
// Why can `main` still print the String after three function calls?
//
// Run: cargo run --example borrowing

fn main() {}
