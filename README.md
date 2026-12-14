# Why Rust's borrow checker rejects your code

[![CI](https://github.com/danielmesquitta/rust-borrow-checker/actions/workflows/ci.yml/badge.svg)](https://github.com/danielmesquitta/rust-borrow-checker/actions/workflows/ci.yml)

Runnable examples of the borrow checker error E0502, the bug it prevents, and three ways to fix the code.

## What this shows

You read one value from a `Vec`, push a new value, and Rust refuses to compile. The reason is a real bug. A vector keeps its values in one buffer. When the buffer is full, a push may move every value to a larger buffer. A reference to the old buffer would then point to freed memory.

Rust prevents this with one rule. For one value, at one time, you may have any number of read-only references (`&T`), or one reference that can write (`&mut T`). You may not have both.

A borrow ends at the last use of the reference, not at the end of the block. So the fix is often small.

## Requirements

- Rust 1.85 or newer. I tested with Rust 1.85.1 and Rust 1.100.1.
- `make` is optional. See [Check everything](#check-everything) for the same steps without it.

## Run an example

```sh
git clone https://github.com/danielmesquitta/rust-borrow-checker.git
cd rust-borrow-checker
cargo run --example 03_three_fixes
```

Output:

```text
reorder: first = 1, scores = [1, 2, 3, 4]
copy: first = 1, scores = [1, 2, 3, 4]
index: first = 1, scores = [1, 2, 3, 4]
```

## The examples

Run each example with `cargo run --example <name>`.

| Example | Slide | What it shows |
| --- | --- | --- |
| [`01_push_moves_the_buffer`](examples/01_push_moves_the_buffer.rs) | 03 | A push into a full vector gets a larger buffer, and the buffer can move to a new address. |
| [`02_borrow_ends_at_last_use`](examples/02_borrow_ends_at_last_use.rs) | 06 | After the last use of `first`, the push compiles. |
| [`03_three_fixes`](examples/03_three_fixes.rs) | 07 | Three fixes: reorder the code, copy the value, or keep an index. |

Output of `01_push_moves_the_buffer` on Linux:

```text
before the push: 3 values, room for 3, buffer at 0x5d65b345cd50
after the push:  4 values, room for 6, buffer at 0x5d65b345cd50
did this push move the buffer? false
after 1000 values, the buffer moved 7 time(s)
```

Your addresses and your number of moves will differ. The allocator (the code that manages heap memory) decides whether a buffer grows in place or moves. In this run, the first push grew the buffer in place. Later pushes moved it 7 times. Rust cannot know which case happens, so it rejects every push while a reference is still in use.

This example only compares addresses. It never reads freed memory.

## Intentional errors

The file in `does_not_compile/` contains an error on purpose. Cargo does not build this folder, so the project still compiles.

| File | Slides | Why it fails | Expected error |
| --- | --- | --- | --- |
| [`read_then_push.rs`](does_not_compile/read_then_push.rs) | 01, 02, 05 | It calls `push` while the reference `first` is still in use. | `E0502` |

To see the error:

```sh
rustc --edition 2024 does_not_compile/read_then_push.rs
```

```text
error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
  --> does_not_compile/read_then_push.rs:14:5
   |
12 |     let first = &scores[0];
   |                  ------ immutable borrow occurs here
13 |     // push needs a mutable borrow
14 |     scores.push(4);
   |     ^^^^^^^^^^^^^^ mutable borrow occurs here
15 |     // immutable borrow is still used
16 |     println!("{first}");
   |                ----- immutable borrow later used here
```

The test in [`tests/does_not_compile.rs`](tests/does_not_compile.rs) compiles this file and passes only if the build fails with `E0502`.

## Check everything

```sh
make check
```

The same steps without `make`:

```sh
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --example 01_push_moves_the_buffer
cargo run --example 02_borrow_ends_at_last_use
cargo run --example 03_three_fixes
```

## Sources

- [The Rust Programming Language: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [The Rust Programming Language: Storing Lists of Values with Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [Rust error code E0502](https://doc.rust-lang.org/error_codes/E0502.html)
- [`Vec::push` in the standard library](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.push)

## License

[MIT](LICENSE)
