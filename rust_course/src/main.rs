//! `cargo run` prints the course map and how to study.
//!
//! The real teaching content lives in `src/lesson_XX_*.rs` — open those files
//! (or run `cargo doc --open`) and read the comments at the top of each one.

fn main() {
    let lessons = [
        ("01", "Basics", "variables, types, mutability, shadowing, constants"),
        ("02", "Functions", "parameters, return values, expressions, closures"),
        ("03", "Control Flow", "if/else, loop, while, for, labeled breaks"),
        ("04", "Ownership", "move, copy, clone, drop — Rust's superpower"),
        ("05", "References & Borrowing", "&T, &mut T, slices, lifetimes basics"),
        ("06", "Structs", "fields, methods, associated functions, tuple structs"),
        ("07", "Enums & match", "data-carrying variants, Option, exhaustive matching"),
        ("08", "Collections", "Vec, HashMap, iterators (filter/map/collect)"),
        ("09", "Error Handling", "Result, ?, custom errors, Option <-> Result"),
        ("10", "Generics & Traits", "bounds, default methods, impl Trait, dyn"),
    ];

    println!("🦀 Rust Basics — AI-Free Course\n");
    println!("{:<4} {:<26} {}", "No.", "Topic", "What you'll learn");
    println!("{}", "-".repeat(78));
    for (no, topic, what) in lessons {
        println!("{no:<4} {topic:<26} {what}");
    }

    println!("\nHow to study");
    println!("  1. Read the doc comment at the top of src/lesson_XX_*.rs");
    println!("  2. Read the working examples, then fill in the TODOs");
    println!("  3. Run `cargo test` — a passing test means the exercise is right");
    println!("  4. Move to the next lesson. Re-run `cargo test` to catch regressions.\n");
    println!("Tip: `cargo doc --open` renders all lessons as browsable docs.");
}