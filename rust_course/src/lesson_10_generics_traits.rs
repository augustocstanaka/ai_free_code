//! # Lesson 10 — Generics & Traits
//!
//! ## Concept
//! **Generics** let one function or type work with many types. **Traits**
//! describe shared behavior. Together they give you zero-cost abstraction.
//!
//! ```rust
//! // generic function with a trait bound
//! fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
//!     let mut max = items[0];
//!     for &item in items {
//!         if item > max { max = item; }
//!     }
//!     max
//! }
//!
//! // define a trait
//! trait Area {
//!     fn area(&self) -> f64;
//!     fn describe(&self) -> String {           // default method
//!         format!("area = {}", self.area())
//!     }
//! }
//!
//! // implement it for a type
//! struct Square { side: f64 }
//! impl Area for Square {
//!     fn area(&self) -> f64 { self.side * self.side }
//! }
//! ```
//!
//! Traits can be used as bounds (`impl Area`), and `dyn Area` allows dynamic
//! dispatch. Start with static dispatch (generics); reach for `dyn` when you
//! need heterogeneous collections.
//!
//! ## Your turn

use std::f64::consts::PI;
use std::fmt::Display;

// ---------------------------------------------------------------------------
// Exercise 1 — a generic function.
// ---------------------------------------------------------------------------
// Goal: return the largest value in a non-empty slice.
// Hint: same body as the example above. Assume `items` is non-empty.

pub fn exercise_1_largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    // TODO
    items[0]
}

// ---------------------------------------------------------------------------
// Exercise 2 — a trait with a default method.
// ---------------------------------------------------------------------------
// Goal: implement `Area` for `Circle` and `Square`. `describe` already works.

pub trait Area {
    fn area(&self) -> f64;

    #[allow(dead_code)]
    fn describe(&self) -> String {
        format!("area = {:.2}", self.area())
    }
}

pub struct Circle {
    pub radius: f64,
}

impl Area for Circle {
    fn area(&self) -> f64 {
        // TODO: PI * r^2
        0.0
    }
}

pub struct Square {
    pub side: f64,
}

impl Area for Square {
    fn area(&self) -> f64 {
        // TODO: side^2
        0.0
    }
}

// ---------------------------------------------------------------------------
// Exercise 3 — generic bound with a custom trait.
// ---------------------------------------------------------------------------
// Goal: sum the areas of any two `Area` values.
// Hint: `a.area() + b.area()`.

pub fn exercise_3_total_area<A: Area, B: Area>(a: A, b: B) -> f64 {
    // TODO
    0.0
}

// ---------------------------------------------------------------------------
// Exercise 4 — `impl Trait` in argument position + Display.
// ---------------------------------------------------------------------------
// Goal: label a value: format `"<value>: <area>"` for anything that is both
// `Area` and `Display`. Example: `"hi: 4.00"`.
// Hint: parameter `value: impl Area + Display`, use `format!("{value}: {:.2}", value.area())`.

pub fn exercise_4_label(value: impl Area + Display) -> String {
    // TODO
    String::new()
}

// ---------------------------------------------------------------------------
// Exercise 5 — trait objects (`dyn`) for heterogeneous collections.
// ---------------------------------------------------------------------------
// Goal: total area of a list of boxed `dyn Area`.
// Hint: `shapes.iter().map(|s| s.area()).sum()` — `Box<dyn Area>` derefs.

pub fn exercise_5_total_dyn(shapes: &[Box<dyn Area>]) -> f64 {
    // TODO
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest() {
        assert_eq!(exercise_1_largest(&[3, 9, 2]), 9);
        assert_eq!(exercise_1_largest(&[2.5, 1.0, 3.5]), 3.5);
    }

    #[test]
    fn test_area_impls() {
        let c = Circle { radius: 1.0 };
        assert!((c.area() - PI).abs() < 1e-9);
        let s = Square { side: 3.0 };
        assert_eq!(s.area(), 9.0);
        assert_eq!(s.describe(), "area = 9.00");
    }

    #[test]
    fn test_total_area() {
        let total = exercise_3_total_area(Circle { radius: 1.0 }, Square { side: 2.0 });
        assert!((total - (PI + 4.0)).abs() < 1e-9);
    }

    #[test]
    fn test_label() {
        struct NamedArea;
        impl Area for NamedArea {
            fn area(&self) -> f64 { 4.0 }
        }
        impl Display for NamedArea {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "hi")
            }
        }
        assert_eq!(exercise_4_label(NamedArea), "hi: 4.00");
    }

    #[test]
    fn test_total_dyn() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Circle { radius: 1.0 }),
        ];
        let total = exercise_5_total_dyn(&shapes);
        assert!((total - (4.0 + PI)).abs() < 1e-9);
    }
}