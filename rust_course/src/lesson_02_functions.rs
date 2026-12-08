//! # Lesson 02 — Functions
//!
//! ## Concept
//! Functions are declared with `fn`. Parameters need types; the return type
//! follows `->`. The last expression (no semicolon) is the return value.
//!
//! ```rust
//! fn add(a: i32, b: i32) -> i32 {
//!     a + b          // no semicolon: this is the return value
//! }
//!
//! fn greet(name: &str) -> String {
//!     format!("Hello, {name}!")
//! }
//! ```
//!
//! ## Statements vs expressions
//! - A **statement** performs an action and returns nothing: `let x = 5;`
//! - An **expression** produces a value: `5`, `a + b`, `if x { 1 } else { 2 }`
//! - Adding `;` makes an expression into a statement (value dropped).
//!
//! ## Your turn

// ---------------------------------------------------------------------------
// Exercise 1 — basic function with parameters and return.
// ---------------------------------------------------------------------------
// Goal: return the larger of two integers.
// Hint: `if a > b { a } else { b }` — or use `a.max(b)`.

pub fn exercise_1_max(a: i32, b: i32) -> i32 {
    // TODO: return the larger value.
    0
}

// ---------------------------------------------------------------------------
// Exercise 2 — expression-oriented style.
// ---------------------------------------------------------------------------
// Goal: return the absolute difference between two numbers (`|a - b|`).
// Hint: `let diff = a - b; if diff < 0 { -diff } else { diff }`
//       or `(a - b).abs()`.

pub fn exercise_2_abs_diff(a: i32, b: i32) -> i32 {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 3 — returning early.
// ---------------------------------------------------------------------------
// Goal: return `None` when `age < 0`, otherwise `Some(age * 2)`.
// Hint: `if age < 0 { return None; }` then `Some(age * 2)`.

pub fn exercise_3_double_age(age: i32) -> Option<i32> {
    // TODO
    None
}

// ---------------------------------------------------------------------------
// Exercise 4 — functions taking &str.
// ---------------------------------------------------------------------------
// Goal: return the first word of a sentence (split on spaces).
// Hint: `text.split_whitespace().next().unwrap_or("").to_string()`

pub fn exercise_4_first_word(text: &str) -> String {
    // TODO
    String::new()
}

// ---------------------------------------------------------------------------
// Exercise 5 — function composition.
// ---------------------------------------------------------------------------
// Goal: apply `f` twice to `x`: return `f(f(x))`.
// Hint: functions can be passed as parameters with generic types.

pub fn exercise_5_apply_twice<F>(x: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    // TODO
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max() {
        assert_eq!(exercise_1_max(3, 7), 7);
        assert_eq!(exercise_1_max(9, 2), 9);
    }

    #[test]
    fn test_abs_diff() {
        assert_eq!(exercise_2_abs_diff(3, 10), 7);
        assert_eq!(exercise_2_abs_diff(10, 3), 7);
    }

    #[test]
    fn test_double_age() {
        assert_eq!(exercise_3_double_age(-1), None);
        assert_eq!(exercise_3_double_age(21), Some(42));
    }

    #[test]
    fn test_first_word() {
        assert_eq!(exercise_4_first_word("hello world"), "hello");
        assert_eq!(exercise_4_first_word(""), "");
    }

    #[test]
    fn test_apply_twice() {
        assert_eq!(exercise_5_apply_twice(3, |n| n + 1), 5);
        assert_eq!(exercise_5_apply_twice(3, |n| n * 2), 12);
    }
}