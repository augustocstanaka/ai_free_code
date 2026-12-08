//! # Lesson 03 — Control Flow
//!
//! ## Concept
//! `if` is an expression. `loop`, `while`, and `for` are the three loops.
//! `for` works with iterators and ranges (`0..5` excludes 5, `0..=5` includes).
//!
//! ```rust
//! let n = 1;
//! let label = if n > 0 { "positive" } else { "non-positive" };
//!
//! for i in 0..3 { println!("{i}"); }
//!
//! let mut count = 0;
//! while count < 3 { count += 1; }
//!
//! let result = loop {
//!     break 42;      // `break` can carry a value out of `loop`
//! };
//! ```
//!
//! ## Your turn

// ---------------------------------------------------------------------------
// Exercise 1 — if/else expression.
// ---------------------------------------------------------------------------
// Goal: return "fizz" if divisible by 3, "buzz" if divisible by 5,
//       "fizzbuzz" if by both, otherwise the number as a string.
// Hint: check divisibility with `n % 3 == 0`.

pub fn exercise_1_fizzbuzz(n: u32) -> String {
    // TODO
    String::new()
}

// ---------------------------------------------------------------------------
// Exercise 2 — for loop over a range.
// ---------------------------------------------------------------------------
// Goal: return the sum of all even numbers from 0 up to (not including) `limit`.
// Hint: `for i in 0..limit { if i % 2 == 0 { total += i; } }`

pub fn exercise_2_sum_evens(limit: u32) -> u32 {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 3 — loop with break value.
// ---------------------------------------------------------------------------
// Goal: find the first power of two strictly greater than `n`.
// Example: n=10 -> 16, n=1 -> 2, n=0 -> 1.
// Hint: start at 1 and `loop { if p > n { break p; } p *= 2; }`.

pub fn exercise_3_next_power_of_two(n: u32) -> u32 {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 4 — while loop.
// ---------------------------------------------------------------------------
// Goal: count how many digits a positive number has (0 has 1 digit).
// Hint: `while n > 0 { n /= 10; count += 1; }`

pub fn exercise_4_digit_count(n: u32) -> u32 {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 5 — nested loops with labeled break.
// ---------------------------------------------------------------------------
// Goal: return the first pair `(i, j)` with `i * j == target`, where
// i and j are both in `1..=10`. Return `None` if no pair exists.
// Hint: `'outer: for i in 1..=10 { for j in 1..=10 { ... break 'outer; } }`

pub fn exercise_5_find_pair(target: u32) -> Option<(u32, u32)> {
    // TODO
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fizzbuzz() {
        assert_eq!(exercise_1_fizzbuzz(3), "fizz");
        assert_eq!(exercise_1_fizzbuzz(5), "buzz");
        assert_eq!(exercise_1_fizzbuzz(15), "fizzbuzz");
        assert_eq!(exercise_1_fizzbuzz(7), "7");
    }

    #[test]
    fn test_sum_evens() {
        assert_eq!(exercise_2_sum_evens(10), 20); // 0+2+4+6+8
        assert_eq!(exercise_2_sum_evens(1), 0);
    }

    #[test]
    fn test_next_power_of_two() {
        assert_eq!(exercise_3_next_power_of_two(0), 1);
        assert_eq!(exercise_3_next_power_of_two(1), 2);
        assert_eq!(exercise_3_next_power_of_two(10), 16);
    }

    #[test]
    fn test_digit_count() {
        assert_eq!(exercise_4_digit_count(0), 1);
        assert_eq!(exercise_4_digit_count(7), 1);
        assert_eq!(exercise_4_digit_count(1234), 4);
    }

    #[test]
    fn test_find_pair() {
        assert_eq!(exercise_5_find_pair(6), Some((1, 6)));
        assert_eq!(exercise_5_find_pair(25), Some((5, 5)));
        assert_eq!(exercise_5_find_pair(101), None);
    }
}