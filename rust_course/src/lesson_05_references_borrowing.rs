//! # Lesson 05 — References & Borrowing
//!
//! ## Concept
//! A **reference** (`&T`) lets you use a value without taking ownership.
//! A **mutable reference** (`&mut T`) lets you modify it. The rules:
//!
//! 1. At any time you may have **either** one `&mut T` **or** many `&T` — never both.
//! 2. References are always valid (no dangling pointers).
//!
//! ```rust
//! fn length(s: &String) -> usize { s.len() }   // borrow
//! fn shout(s: &mut String) { s.push('!'); }    // mutable borrow
//!
//! let mut msg = String::from("hi");
//! shout(&mut msg);
//! ```
//!
//! ## Slices
//! `&str` is a string slice; `&[T]` is a slice of a vector/array. Slices are
//! references into existing data — cheap and safe.
//!
//! ## Your turn

// ---------------------------------------------------------------------------
// Exercise 1 — borrow instead of moving.
// ---------------------------------------------------------------------------
// Goal: return the number of characters in `s` (use `chars().count()`).
// Hint: take `&str` so callers keep ownership.

pub fn exercise_1_char_count(s: &str) -> usize {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 2 — mutable borrow.
// ---------------------------------------------------------------------------
// Goal: uppercase every word in-place and return the borrowed string.
// Hint: parameter is `&mut String`; `s.make_ascii_uppercase()`.

pub fn exercise_2_uppercase(s: &mut String) {
    // TODO
}

// ---------------------------------------------------------------------------
// Exercise 3 — slices.
// ---------------------------------------------------------------------------
// Goal: return the first `n` elements of `values` as a slice.
// Hint: `&values[..n]` — but guard against `n > values.len()`.

pub fn exercise_3_take<'a>(values: &'a [i32], n: usize) -> &'a [i32] {
    // TODO
    &values[..0]
}

// ---------------------------------------------------------------------------
// Exercise 4 — summing through a slice.
// ---------------------------------------------------------------------------
// Goal: return the sum of all numbers in the slice.
// Hint: `values.iter().sum()`.

pub fn exercise_4_sum(values: &[i32]) -> i32 {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 5 — multiple immutable borrows are fine.
// ---------------------------------------------------------------------------
// Goal: return the longest of two string slices.
// Hint: `if a.len() >= b.len() { a } else { b }` (both have lifetime 'a).

pub fn exercise_5_longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    // TODO
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_count() {
        assert_eq!(exercise_1_char_count("hello"), 5);
        assert_eq!(exercise_1_char_count("🦀rust"), 5);
    }

    #[test]
    fn test_uppercase() {
        let mut s = String::from("hello world");
        exercise_2_uppercase(&mut s);
        assert_eq!(s, "HELLO WORLD");
    }

    #[test]
    fn test_take() {
        let values = vec![1, 2, 3, 4, 5];
        assert_eq!(exercise_3_take(&values, 3), &[1, 2, 3]);
        // Asking for more than exists must not panic:
        assert_eq!(exercise_3_take(&values, 99), &[1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sum() {
        assert_eq!(exercise_4_sum(&[1, 2, 3]), 6);
        assert_eq!(exercise_4_sum(&[]), 0);
    }

    #[test]
    fn test_longest() {
        assert_eq!(exercise_5_longest("abc", "de"), "abc");
        assert_eq!(exercise_5_longest("a", "xyz"), "xyz");
    }
}