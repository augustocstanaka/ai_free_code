//! # Lesson 04 — Ownership
//!
//! ## Concept
//! Every value in Rust has exactly one **owner**. When the owner goes out of
//! scope, the value is **dropped** (freed). Assigning or passing a value
//! *moves* it by default for heap types like `String` and `Vec`.
//!
//! ```rust
//! let a = String::from("hi");
//! let b = a;          // `a` is MOVED into `b`; using `a` now is an error
//! println!("{b}");    // ok
//!
//! let x = 5;          // i32 implements `Copy`
//! let y = x;          // copied, both usable
//! println!("{x} {y}"); // ok
//!
//! let c = b.clone();  // explicit deep copy
//! ```
//!
//! ## Why?
//! Ownership removes the need for a garbage collector: the compiler inserts
//! `drop` calls exactly where needed, and prevents use-after-free at compile
//! time.
//!
//! ## Your turn
//! The TODO functions below take ownership of a `String`. If you need to use
//! the value more than once, clone it — but try to avoid unnecessary clones.

// ---------------------------------------------------------------------------
// Exercise 1 — consume a String and return its length.
// ---------------------------------------------------------------------------
// Goal: return how many bytes `s` has.
// Hint: `s.len()` takes `&self`, so it borrows — no move needed.

pub fn exercise_1_consume_len(s: String) -> usize {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 2 — mutating an owned value.
// ---------------------------------------------------------------------------
// Goal: take a `String`, append " world" to it, return it.
// Hint: declare the parameter as `mut s: String` and use `s.push_str(...)`.

pub fn exercise_2_append_world(mut s: String) -> String {
    // TODO
    s
}

// ---------------------------------------------------------------------------
// Exercise 3 — moving into a Vec.
// ---------------------------------------------------------------------------
// Goal: move each owned String into a vector, then return it.
// Hint: `words.push(w)` moves `w`; you cannot use `w` afterwards.

pub fn exercise_3_collect_words(a: String, b: String) -> Vec<String> {
    let mut words = Vec::new();
    // TODO: push `a` and `b` into `words`.
    words
}

// ---------------------------------------------------------------------------
// Exercise 4 — clone vs move.
// ---------------------------------------------------------------------------
// Goal: return `(original, copy)` where `copy` is a clone of `original`.
// Hint: `let copy = original.clone(); (original, copy)`

pub fn exercise_4_clone(original: String) -> (String, String) {
    // TODO
    (original, String::new())
}

// ---------------------------------------------------------------------------
// Exercise 5 — reasoning about drop order.
// ---------------------------------------------------------------------------
// Goal: build a string by concatenating two owned strings, but be explicit:
// first clone `a` into a `String`, then `push_str(&b)`, then return it.
// (You own both parameters, so this is safe either way.)

pub fn exercise_5_concat(a: String, b: String) -> String {
    // TODO
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consume_len() {
        assert_eq!(exercise_1_consume_len(String::from("hello")), 5);
    }

    #[test]
    fn test_append_world() {
        assert_eq!(
            exercise_2_append_world(String::from("hello")),
            "hello world"
        );
    }

    #[test]
    fn test_collect_words() {
        assert_eq!(
            exercise_3_collect_words(String::from("a"), String::from("b")),
            vec![String::from("a"), String::from("b")]
        );
    }

    #[test]
    fn test_clone() {
        let (orig, copy) = exercise_4_clone(String::from("data"));
        assert_eq!(orig, "data");
        assert_eq!(copy, "data");
    }

    #[test]
    fn test_concat() {
        assert_eq!(
            exercise_5_concat(String::from("foo"), String::from("bar")),
            "foobar"
        );
    }
}