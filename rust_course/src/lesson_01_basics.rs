//! # Lesson 01 — Variables, Types & Mutability
//!
//! ## Concept
//! In Rust, variables are immutable by default. To change a value you must
//! declare it `mut`. Types are usually inferred, but you can annotate them.
//!
//! ```rust
//! let x = 5;        // immutable, inferred i32
//! let mut y = 5;    // mutable
//! if false { y += 1; }
//! let z: f64 = 2.0; // explicit type
//! ```
//!
//! ## Key ideas
//! - Integers: `i8..i128`, `u8..u128`, `isize`, `usize`
//! - Floats: `f32`, `f64` (defaults to `f64`)
//! - Booleans: `bool` — `true` / `false`
//! - Characters: `char` — a single Unicode scalar, e.g. `'a'`, `'🦀'`
//! - Strings are more complex; see lesson 04.
//!
//! ## Your turn
//! Fill in the TODOs below so the tests pass.

// ---------------------------------------------------------------------------
// Exercise 1 — declare a mutable integer and increment it.
// ---------------------------------------------------------------------------
// Goal: make `counter` start at 0 and end at 3.
// Hint: the type must be `mut`, then add 1 three times (or use `+= 3`).

pub fn exercise_1_counter() -> i32 {
    // TODO: make this variable mutable and end with the value 3.
    let counter = 0;
    counter
}

// ---------------------------------------------------------------------------
// Exercise 2 — mix types with explicit annotation.
// ---------------------------------------------------------------------------
// Goal: return the total cost as an f64.
// Hint: quantity is a u32, unit_price is an f64. Convert with `as f64`.

pub fn exercise_2_total_cost(quantity: u32, unit_price: f64) -> f64 {
    // TODO: multiply quantity (as f64) by unit_price and return it.
    0.0
}

// ---------------------------------------------------------------------------
// Exercise 3 — working with char and bool.
// ---------------------------------------------------------------------------
// Goal: return true when `c` is a vowel (a, e, i, o, u — lowercase only).
// Hint: use a `matches!` macro or a `matches!`-style comparison.
//       Example: matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')

pub fn exercise_3_is_vowel(c: char) -> bool {
    // TODO: implement vowel check.
    false
}

// ---------------------------------------------------------------------------
// Exercise 4 — constants.
// ---------------------------------------------------------------------------
// Goal: define a constant MAX_SCORE = 100 and clamp `score` to it.
// Hint: `const MAX_SCORE: u32 = 100;` then `score.min(MAX_SCORE)`.

pub const MAX_SCORE: u32 = 0; // TODO: set to 100

pub fn exercise_4_clamp_score(score: u32) -> u32 {
    // TODO: return score clamped to MAX_SCORE.
    score
}

// ---------------------------------------------------------------------------
// Exercise 5 — shadowing.
// ---------------------------------------------------------------------------
// Goal: shadow `measurement` from inches (f64) to a formatted string.
// Return, for example, "12.0 inches = 30.48 cm".
// Hint: `let measurement = format!("{measurement} inches = {} cm", measurement * 2.54);`

pub fn exercise_5_shadowing(inches: f64) -> String {
    // TODO: shadow `inches` with a String and return it.
    String::new()
}

// ---------------------------------------------------------------------------
// Tests — run with `cargo test`
// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter() {
        assert_eq!(exercise_1_counter(), 3);
    }

    #[test]
    fn test_total_cost() {
        assert_eq!(exercise_2_total_cost(3, 4.5), 13.5);
    }

    #[test]
    fn test_is_vowel() {
        assert!(exercise_3_is_vowel('a'));
        assert!(exercise_3_is_vowel('u'));
        assert!(!exercise_3_is_vowel('b'));
    }

    #[test]
    fn test_clamp_score() {
        assert_eq!(MAX_SCORE, 100);
        assert_eq!(exercise_4_clamp_score(150), 100);
        assert_eq!(exercise_4_clamp_score(42), 42);
    }

    #[test]
    fn test_shadowing() {
        assert_eq!(exercise_5_shadowing(12.0), "12 inches = 30.48 cm");
    }
}