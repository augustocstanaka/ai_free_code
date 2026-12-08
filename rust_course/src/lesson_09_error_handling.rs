//! # Lesson 09 — Error Handling
//!
//! ## Concept
//! Rust has no exceptions. Recoverable errors use `Result<T, E>`:
//!
//! ```rust
//! fn divide(a: f64, b: f64) -> Result<f64, String> {
//!     if b == 0.0 {
//!         Err(String::from("division by zero"))
//!     } else {
//!         Ok(a / b)
//!     }
//! }
//! ```
//!
//! The `?` operator propagates an error to the caller:
//!
//! ```rust
//! fn parse_and_double(s: &str) -> Result<i32, std::num::ParseIntError> {
//!     let n: i32 = s.parse()?;   // returns early on Err
//!     Ok(n * 2)
//! }
//! ```
//!
//! Use `panic!` (or `unwrap`) only for bugs, never for expected failures.
//!
//! ## Your turn

// ---------------------------------------------------------------------------
// Exercise 1 — Result basics.
// ---------------------------------------------------------------------------
// Goal: divide two f64s; return an error string on division by zero.

#[allow(dead_code)]
pub fn exercise_1_divide(a: f64, b: f64) -> Result<f64, String> {
    // TODO
    Ok(0.0)
}

// ---------------------------------------------------------------------------
// Exercise 2 — the `?` operator.
// ---------------------------------------------------------------------------
// Goal: parse two strings to i32 and add them. Propagate parse errors.
// Hint: `let a: i32 = first.parse()?;`

pub fn exercise_2_add_strings(first: &str, second: &str) -> Result<i32, std::num::ParseIntError> {
    // TODO
    Ok(0)
}

// ---------------------------------------------------------------------------
// Exercise 3 — custom error type.
// ---------------------------------------------------------------------------
// Goal: validate a username:
//   - empty          -> Err(ValidationError::Empty)
//   - longer than 12 -> Err(ValidationError::TooLong)
//   - otherwise      -> Ok(username)

#[derive(Debug, PartialEq)]
pub enum ValidationError {
    Empty,
    TooLong,
}

#[allow(dead_code)]
pub fn exercise_3_validate(username: &str) -> Result<String, ValidationError> {
    // TODO
    Ok(String::new())
}

// ---------------------------------------------------------------------------
// Exercise 4 — Option -> Result with ok_or.
// ---------------------------------------------------------------------------
// Goal: look up a value; convert `Option` to `Result` with `ok_or`.
// Hint: `map.get(key).copied().ok_or("missing key")`

pub fn exercise_4_require(
    map: &std::collections::HashMap<String, i32>,
    key: &str,
) -> Result<i32, &'static str> {
    // TODO
    Err("missing key")
}

// ---------------------------------------------------------------------------
// Exercise 5 — recover from errors with unwrap_or_else.
// ---------------------------------------------------------------------------
// Goal: parse `s`, doubling a successful value, or returning the provided
// fallback on failure.
// Hint: `s.parse::<i32>().map(|n| n * 2).unwrap_or(fallback)`

pub fn exercise_5_parse_or(s: &str, fallback: i32) -> i32 {
    // TODO
    fallback
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_divide() {
        assert_eq!(exercise_1_divide(10.0, 2.0), Ok(5.0));
        assert!(exercise_1_divide(1.0, 0.0).is_err());
    }

    #[test]
    fn test_add_strings() {
        assert_eq!(exercise_2_add_strings("2", "3"), Ok(5));
        assert!(exercise_2_add_strings("2", "x").is_err());
    }

    #[test]
    fn test_validate() {
        assert_eq!(
            exercise_3_validate(""),
            Err(ValidationError::Empty)
        );
        assert_eq!(
            exercise_3_validate("this-name-is-way-too-long"),
            Err(ValidationError::TooLong)
        );
        assert_eq!(
            exercise_3_validate("ana"),
            Ok(String::from("ana"))
        );
    }

    #[test]
    fn test_require() {
        let mut map = HashMap::new();
        map.insert("k".to_string(), 7);
        assert_eq!(exercise_4_require(&map, "k"), Ok(7));
        assert!(exercise_4_require(&map, "missing").is_err());
    }

    #[test]
    fn test_parse_or() {
        assert_eq!(exercise_5_parse_or("21", 0), 42);
        assert_eq!(exercise_5_parse_or("oops", -1), -1);
    }
}