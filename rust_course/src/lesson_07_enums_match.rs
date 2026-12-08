//! # Lesson 07 — Enums & `match`
//!
//! ## Concept
//! An enum says a value is **one of** several variants, and each variant can
//! carry data. `match` must be exhaustive — the compiler forces you to handle
//! every case, which prevents whole classes of bugs.
//!
//! ```rust
//! enum Coin { Penny, Nickel, Dime, Quarter }
//!
//! fn value(c: Coin) -> u32 {
//!     match c {
//!         Coin::Penny => 1,
//!         Coin::Nickel => 5,
//!         Coin::Dime => 10,
//!         Coin::Quarter => 25,
//!     }
//! }
//! ```
//!
//! Variants can hold data: `Shape::Circle(f64)`, `Shape::Rect { w: f64, h: f64 }`.
//! `Option<T>` is just an enum: `Some(T)` or `None`.
//!
//! ## Your turn

use std::f64::consts::PI;

// ---------------------------------------------------------------------------
// Exercise 1 — match on an enum with data.
// ---------------------------------------------------------------------------
// Goal: compute the area of each shape. `PI` is already imported above.

#[derive(Debug, Clone, Copy)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

#[allow(dead_code)]
pub fn exercise_1_area(shape: Shape) -> f64 {
    // TODO: use `match shape { ... }`
    0.0
}

// ---------------------------------------------------------------------------
// Exercise 2 — Option as an enum + if let.
// ---------------------------------------------------------------------------
// Goal: return the square of `n`, but `None` for negative input.
// Hint: `if let Some(v) = maybe { ... }` is not needed here — just `match`
//       or `Some(n * n)` / `None`.

pub fn exercise_2_square(n: i32) -> Option<i32> {
    // TODO
    None
}

// ---------------------------------------------------------------------------
// Exercise 3 — matching ranges and guards.
// ---------------------------------------------------------------------------
// Goal: classify a score:
//   90..=100 -> "A", 80..=89 -> "B", 70..=79 -> "C", 0..=69 -> "F",
//   anything else -> "invalid".
// Hint: `match score { 90..=100 => ..., s if s > 100 => "invalid", ... }`

pub fn exercise_3_grade(score: i32) -> &'static str {
    // TODO
    "invalid"
}

// ---------------------------------------------------------------------------
// Exercise 4 — extracting from nested Options.
// ---------------------------------------------------------------------------
// Goal: add two optional numbers; return `None` if either is `None`.
// Hint: `match (a, b) { (Some(x), Some(y)) => Some(x + y), _ => None }`

pub fn exercise_4_add_options(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    // TODO
    None
}

// ---------------------------------------------------------------------------
// Exercise 5 — a custom result-like enum.
// ---------------------------------------------------------------------------
// Goal: parse a string into an i32 using `s.parse()`, but wrap it in our own
// enum `ParseResult`.

#[derive(Debug, PartialEq)]
pub enum ParseResult {
    Number(i32),
    NotANumber,
}

#[allow(dead_code)]
pub fn exercise_5_parse(s: &str) -> ParseResult {
    // TODO: `match s.parse::<i32>() { Ok(n) => ..., Err(_) => ... }`
    ParseResult::NotANumber
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_area() {
        let circle = exercise_1_area(Shape::Circle { radius: 1.0 });
        assert!((circle - PI).abs() < 1e-9);

        let rect = exercise_1_area(Shape::Rect { width: 2.0, height: 3.0 });
        assert_eq!(rect, 6.0);

        let tri = exercise_1_area(Shape::Triangle { base: 4.0, height: 5.0 });
        assert_eq!(tri, 10.0);
    }

    #[test]
    fn test_square() {
        assert_eq!(exercise_2_square(3), Some(9));
        assert_eq!(exercise_2_square(-2), None);
    }

    #[test]
    fn test_grade() {
        assert_eq!(exercise_3_grade(95), "A");
        assert_eq!(exercise_3_grade(85), "B");
        assert_eq!(exercise_3_grade(73), "C");
        assert_eq!(exercise_3_grade(12), "F");
        assert_eq!(exercise_3_grade(101), "invalid");
    }

    #[test]
    fn test_add_options() {
        assert_eq!(exercise_4_add_options(Some(2), Some(3)), Some(5));
        assert_eq!(exercise_4_add_options(Some(2), None), None);
    }

    #[test]
    fn test_parse() {
        assert_eq!(exercise_5_parse("42"), ParseResult::Number(42));
        assert_eq!(exercise_5_parse("nope"), ParseResult::NotANumber);
    }
}