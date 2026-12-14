// This file does not compile, and that is intentional.
//
// Expected error: E0502, "cannot borrow `scores` as mutable because it is
// also borrowed as immutable". This is the code of slides 01, 02 and 05.
//
// To fix it, print `first` before the push. See
// `examples/02_borrow_ends_at_last_use.rs` and `examples/03_three_fixes.rs`.

fn main() {
    let mut scores = vec![1, 2, 3];
    // immutable borrow starts
    let first = &scores[0];
    // push needs a mutable borrow
    scores.push(4);
    // immutable borrow is still used
    println!("{first}");
}
