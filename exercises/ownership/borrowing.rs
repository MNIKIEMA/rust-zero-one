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

fn word_count(s: &String) -> usize {
    s.split_whitespace().count()
}

fn longest_word_len(s: &String) -> usize {
    let splitted_words = s.split_whitespace();
    let mut res: usize = 0;
    for word in splitted_words {
        let chars_count = word.chars().count();
        if chars_count > res {
            res = chars_count
        }
    }
    res
}

fn contains_word(text: &String, word: &String) -> bool {
    let splitted_words = text.split_whitespace();
    for w in splitted_words {
        if w.eq(word) {
            return true;
        }
    }
    false
}

fn main() {
    let s = String::from("the quick brown fox jumps over the lazy dog");
    let number_of_word = word_count(&s);
    println!("The number of word is {}", number_of_word);
    let longest_word = longest_word_len(&s);
    println!("The longest word is {}", longest_word);
    let word = String::from("quick");
    let is_contain_word = contains_word(&s, &word);
    println!("Does it contain? {}", is_contain_word);
    println!("The orginal string {}", s);
    // Breaking things: expected `&String`, found `String`
    // word_count(s);
}
