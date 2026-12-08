//! # Rust Basics — AI-Free Course
//!
//! This is a self-guided course. Each module teaches one topic through:
//!   1. Comments explaining the concept (read top-to-bottom)
//!   2. Working examples you can run and inspect
//!   3. TODO exercises you fill in yourself
//!
//! ## How to use this course
//!
//! ```text
//! cd rust_course
//! cargo test          # runs all tests — they fail until you finish the TODOs
//! cargo doc --open    # opens rendered documentation for every module
//! ```
//!
//! Work through modules in order: 01 → 02 → ... → 10.
//! Each module's tests tell you when you got it right.
//!
//! > The `allow` attributes below keep the unfinished exercise skeleton quiet.
//! > Delete them once you've finished the course to see what is still unused.

#![allow(unused_variables, unused_mut, unused_imports, dead_code)]

pub mod lesson_01_basics;
pub mod lesson_02_functions;
pub mod lesson_03_control_flow;
pub mod lesson_04_ownership;
pub mod lesson_05_references_borrowing;
pub mod lesson_06_structs;
pub mod lesson_07_enums_match;
pub mod lesson_08_collections;
pub mod lesson_09_error_handling;
pub mod lesson_10_generics_traits;

/// Run the whole course as a quick sanity check: `cargo test`
#[cfg(test)]
mod tests {
    #[test]
    fn course_modules_exist() {
        // If this compiles, all 10 modules are wired up.
        assert!(true);
    }
}