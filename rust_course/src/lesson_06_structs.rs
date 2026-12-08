//! # Lesson 06 — Structs
//!
//! ## Concept
//! Structs group related data. `impl` blocks add methods (take `&self`) and
//! associated functions (no `self`, called as `Type::new(...)`).
//!
//! ```rust
//! #[derive(Debug, Clone)]
//! struct Point { x: f64, y: f64 }
//!
//! impl Point {
//!     fn new(x: f64, y: f64) -> Self { Self { x, y } }   // field shorthand
//!     fn distance_to(&self, other: &Point) -> f64 {
//!         ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
//!     }
//! }
//! ```
//!
//! `#[derive(Debug)]` gives you `{:?}` printing; `Clone` gives `.clone()`.
//!
//! ## Your turn
//! The structs are declared for you — implement the `TODO` methods.

// ---------------------------------------------------------------------------
// Exercise 1 — a Rectangle type.
// ---------------------------------------------------------------------------
// Goal: finish `area` and `is_square`.

#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    #[allow(dead_code)]
    pub fn area(&self) -> f64 {
        // TODO: return width * height
        0.0
    }

    #[allow(dead_code)]
    pub fn is_square(&self) -> bool {
        // TODO: return true when width == height
        false
    }
}

// ---------------------------------------------------------------------------
// Exercise 2 — methods that mutate.
// ---------------------------------------------------------------------------
// Goal: implement `add` to increase both width and height by `amount`.

#[derive(Debug, Clone)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    #[allow(dead_code)]
    pub fn grow(&mut self, amount: u32) {
        // TODO: add `amount` to both dimensions
    }
}

// ---------------------------------------------------------------------------
// Exercise 3 — tuple structs and the builder pattern.
// ---------------------------------------------------------------------------
// Goal: `Temperature` stores Celsius. Implement `from_fahrenheit` and `celsius`.
// Formula: C = (F - 32) * 5 / 9.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperature(pub f64); // the field is Celsius

impl Temperature {
    #[allow(dead_code)]
    pub fn from_fahrenheit(f: f64) -> Self {
        // TODO
        Temperature(0.0)
    }

    #[allow(dead_code)]
    pub fn celsius(&self) -> f64 {
        // TODO
        self.0
    }
}

// ---------------------------------------------------------------------------
// Exercise 4 — associated functions vs methods.
// ---------------------------------------------------------------------------
// `origin()` (provided) is an associated function — no `self`, call it as
// `Point::origin()`. Your job: implement `translate` as a method taking
// `&mut self`, adding `dx`/`dy` to the point's fields.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    #[allow(dead_code)]
    pub fn origin() -> Self {
        // TODO: return Point { x: 0, y: 0 }
        Point { x: 0, y: 0 }
    }

    #[allow(dead_code)]
    pub fn translate(&mut self, dx: i32, dy: i32) {
        // TODO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rectangle() {
        let r = Rectangle::new(4.0, 4.0);
        assert_eq!(r.area(), 16.0);
        assert!(r.is_square());

        let r = Rectangle::new(2.0, 3.0);
        assert_eq!(r.area(), 6.0);
        assert!(!r.is_square());
    }

    #[test]
    fn test_canvas_grow() {
        let mut c = Canvas::new(10, 20);
        c.grow(5);
        assert_eq!((c.width, c.height), (15, 25));
    }

    #[test]
    fn test_temperature() {
        let t = Temperature::from_fahrenheit(212.0);
        assert_eq!(t.celsius(), 100.0);
        let t = Temperature::from_fahrenheit(32.0);
        assert_eq!(t.celsius(), 0.0);
    }

    #[test]
    fn test_point() {
        let mut p = Point::origin();
        assert_eq!(p, Point { x: 0, y: 0 });
        p.translate(2, -3);
        assert_eq!(p, Point { x: 2, y: -3 });
    }
}