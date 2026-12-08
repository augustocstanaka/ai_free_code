# 🦀 Rust Basics — an AI-Free Course

A self-paced, offline Rust course built to be learned **without an AI assistant**.
Every lesson is a commented Rust module plus tests that tell you when you got it right.

## Quick start

```bash
cd rust_course
cargo run          # prints the course map
cargo test         # runs every lesson's tests (they fail until you do the TODOs)
cargo doc --open   # browse all lessons as rendered documentation
```

## How it works

1. Open `src/lesson_XX_*.rs` (start with `lesson_01_basics.rs`).
2. Read the doc comment at the top: concept, syntax, and hints.
3. Read the working example, then replace the `TODO`s with your own code.
4. Run `cargo test` — focus on one lesson at a time.
5. Only move on when that lesson's tests are green.

The tests are the grader. There is no hidden setup and no network required.

## Curriculum

| # | Topic | Concepts |
|---|-------|----------|
| 01 | Basics | variables, inference, mutability, integers/floats/bool/char, constants, shadowing |
| 02 | Functions | typed params, return values, statements vs expressions, function values |
| 03 | Control Flow | `if` expressions, `loop` with `break` values, `while`, `for`/ranges, labeled breaks |
| 04 | Ownership | move vs copy, `clone`, drop, why ownership replaces GC |
| 05 | References & Borrowing | `&T`, `&mut T`, the aliasing rules, slices, lifetimes intro |
| 06 | Structs | fields, methods, associated functions, tuple structs, `derive` |
| 07 | Enums & `match` | data variants, exhaustive matching, `Option`, guards, custom enums |
| 08 | Collections | `Vec`, `HashMap`, `retain`/`sort`/`dedup`, iterator chains |
| 09 | Error Handling | `Result`, `?`, custom error enums, `Option` ↔ `Result`, `unwrap_or` |
| 10 | Generics & Traits | generic functions, trait bounds, default methods, `impl Trait`, `dyn` |

## Suggested schedule

| Day | Lesson | Time |
|-----|--------|------|
| 1 | 01 Basics | ~45 min |
| 2 | 02 Functions + 03 Control Flow | ~1 h |
| 3 | 04 Ownership | ~1 h |
| 4 | 05 References & Borrowing | ~1 h |
| 5 | 06 Structs | ~45 min |
| 6 | 07 Enums & `match` | ~1 h |
| 7 | 08 Collections | ~1 h |
| 8 | 09 Error Handling | ~1 h |
| 9 | 10 Generics & Traits | ~1.5 h |
| 10 | Re-do the tests from memory; build the mini project below | ~2 h |

## Rules for AI-free learning

- **Stuck?** Read the compiler message fully — Rust errors are unusually good.
  Then re-read the lesson hints and the standard library docs.
- **Only use the docs**: <https://doc.rust-lang.org/std/> and
  <https://doc.rust-lang.org/book/>.
- **No copy-paste from the internet.** Type everything so your fingers learn it.
- **Ask the compiler, not an AI.** `cargo check` is your tutor.
- If you fix an exercise by guessing, delete it and rewrite it from scratch once
  more. Understanding beats passing tests.

## Final project (after lesson 10)

Build a tiny CLI word counter in a new crate:

```bash
cargo new wordcount
```

Requirements:

1. Read a file path from `std::env::args()` (error if missing).
2. Read the file with `std::fs::read_to_string` — handle the `Result` with `?`.
3. Count words with a `HashMap<String, u32>`.
4. Print the top 5 words, sorted by count.
5. Pull the counting logic into a function so you can unit-test it.

If you can build this without help, you know enough Rust to be dangerous.
Next stops: `cargo clippy`, the [Rust Book](https://doc.rust-lang.org/book/),
and [Rustlings](https://github.com/rust-lang/rustlings) for more drills.
