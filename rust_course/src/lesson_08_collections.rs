//! # Lesson 08 — Collections
//!
//! ## Concept
//! The standard library ships the collections you'll use most:
//!
//! - `Vec<T>` — growable array
//! - `HashMap<K, V>` — key/value store (`std::collections::HashMap`)
//! - `HashSet<T>` — unique values
//!
//! ```rust
//! use std::collections::HashMap;
//!
//! let mut v = vec![1, 2, 3];
//! v.push(4);
//! v.retain(|&x| x % 2 == 0);     // [2, 4]
//!
//! let mut counts = HashMap::new();
//! *counts.entry("a").or_insert(0) += 1;   // count occurrences
//! ```
//!
//! Iterators chain and are lazy: `.iter().filter(..).map(..).collect()`.
//!
//! ## Your turn

use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Exercise 1 — Vec: filter and double.
// ---------------------------------------------------------------------------
// Goal: return a new Vec where each even number is doubled and odds dropped.
// Example: [1, 2, 3, 4] -> [4, 8]
// Hint: `numbers.iter().filter(|&&n| n % 2 == 0).map(|&n| n * 2).collect()`

pub fn exercise_1_double_evens(numbers: &[i32]) -> Vec<i32> {
    // TODO
    Vec::new()
}

// ---------------------------------------------------------------------------
// Exercise 2 — Vec: in-place operations.
// ---------------------------------------------------------------------------
// Goal: sort the vector ascending, remove duplicates, return it.
// Hint: `values.sort(); values.dedup();`

pub fn exercise_2_sort_dedup(mut values: Vec<i32>) -> Vec<i32> {
    // TODO
    values
}

// ---------------------------------------------------------------------------
// Exercise 3 — HashMap: word frequency.
// ---------------------------------------------------------------------------
// Goal: count how often each word appears (split_whitespace).
// Hint: `*counts.entry(word.to_string()).or_insert(0) += 1;`

pub fn exercise_3_word_count(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    // TODO: fill `counts`
    counts
}

// ---------------------------------------------------------------------------
// Exercise 4 — HashMap: lookup with a default.
// ---------------------------------------------------------------------------
// Goal: return the value for `key`, or 0 if missing.
// Hint: `map.get(key).copied().unwrap_or(0)`

pub fn exercise_4_score(map: &HashMap<String, u32>, key: &str) -> u32 {
    // TODO
    0
}

// ---------------------------------------------------------------------------
// Exercise 5 — iterators with enumerate and collect.
// ---------------------------------------------------------------------------
// Goal: return pairs `(index, value)` for values greater than 10.
// Example: [5, 20, 8, 30] -> [(1, 20), (3, 30)]
// Hint: `items.iter().enumerate().filter(|&(_, &v)| v > 10).map(|(i, &v)| (i, v)).collect()`.
// (The index is a `usize`.)

pub fn exercise_5_index_if_big(items: &[i32]) -> Vec<(usize, i32)> {
    // TODO
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double_evens() {
        assert_eq!(exercise_1_double_evens(&[1, 2, 3, 4]), vec![4, 8]);
        assert_eq!(exercise_1_double_evens(&[]), Vec::<i32>::new());
    }

    #[test]
    fn test_sort_dedup() {
        assert_eq!(
            exercise_2_sort_dedup(vec![3, 1, 3, 2, 1]),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn test_word_count() {
        let counts = exercise_3_word_count("a b a c a");
        assert_eq!(counts.get("a"), Some(&3));
        assert_eq!(counts.get("b"), Some(&1));
        assert_eq!(counts.get("c"), Some(&1));
        assert_eq!(counts.get("d"), None);
    }

    #[test]
    fn test_score() {
        let mut map = HashMap::new();
        map.insert("ana".to_string(), 10);
        assert_eq!(exercise_4_score(&map, "ana"), 10);
        assert_eq!(exercise_4_score(&map, "unknown"), 0);
    }

    #[test]
    fn test_index_if_big() {
        assert_eq!(
            exercise_5_index_if_big(&[5, 20, 8, 30]),
            vec![(1, 20), (3, 30)]
        );
    }
}