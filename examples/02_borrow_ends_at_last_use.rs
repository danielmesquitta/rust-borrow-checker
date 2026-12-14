//! Slide 06: a borrow ends at its last use.
//!
//! The borrow of `first` does not last until the end of the block. After the
//! last use of `first`, the push is allowed.

fn main() {
    let mut scores = vec![1, 2, 3];
    let first = &scores[0];
    println!("{first}");
    scores.push(4); // compiles

    println!("{scores:?}");
    assert_eq!(scores, [1, 2, 3, 4]);
}
