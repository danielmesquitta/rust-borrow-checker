//! Slide 03: the bug that the borrow checker prevents.
//!
//! A push into a full vector needs a larger buffer. The values may move to a
//! new address. A reference to the old buffer would then point to freed
//! memory.
//!
//! This example only compares addresses. It never reads freed memory.

use rust_borrow_checker::push_and_report_move;

fn main() {
    let mut scores = vec![1, 2, 3];
    println!(
        "before the push: {} values, room for {}, buffer at {:p}",
        scores.len(),
        scores.capacity(),
        scores.as_ptr()
    );
    assert_eq!(scores.len(), scores.capacity(), "the buffer must be full");

    let moved = push_and_report_move(&mut scores, 4);
    println!(
        "after the push:  {} values, room for {}, buffer at {:p}",
        scores.len(),
        scores.capacity(),
        scores.as_ptr()
    );
    println!("did this push move the buffer? {moved}");
    assert!(scores.capacity() >= 4);

    // One push may grow the buffer without a move. That is the choice of the
    // allocator, and it is easy when nothing else is next to the buffer. A
    // real program has other data on the heap. So push many more values, to
    // `scores` and to a second vector, and count the moves of `scores`.
    let mut others = vec![0];
    let mut moves = usize::from(moved);
    for score in 5..=1000 {
        others.push(score);
        if push_and_report_move(&mut scores, score) {
            moves += 1;
        }
    }
    println!("after 1000 values, the buffer moved {moves} time(s)");
    assert_eq!(scores.len(), 1000);
    assert_eq!(scores[0], 1);
    assert_eq!(others.len(), 997);
}
