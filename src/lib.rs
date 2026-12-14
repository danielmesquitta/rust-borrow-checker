//! Shared code for the examples in `examples/`.
//!
//! The examples show why Rust rejects a `push` while a reference into the
//! same vector is still in use, and how to fix that code.

/// Adds `score` to `scores` and reports whether the buffer moved.
///
/// A vector keeps its values in one buffer on the heap. When the buffer is
/// full, `push` asks for a larger buffer. The allocator may grow the buffer
/// in place, or it may move every value to a new address.
pub fn push_and_report_move(scores: &mut Vec<i32>, score: i32) -> bool {
    let before = scores.as_ptr();
    scores.push(score);
    scores.as_ptr() != before
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_push_with_free_space_never_moves_the_buffer() {
        let mut scores = Vec::with_capacity(4);
        scores.extend([1, 2, 3]);

        let moved = push_and_report_move(&mut scores, 4);

        assert!(!moved);
        assert_eq!(scores, [1, 2, 3, 4]);
    }

    #[test]
    fn a_push_into_a_full_buffer_gets_a_larger_buffer() {
        let mut scores = vec![1, 2, 3];
        scores.shrink_to_fit();
        let capacity = scores.capacity();
        assert_eq!(scores.len(), capacity, "the buffer must be full");

        push_and_report_move(&mut scores, 4);

        assert!(scores.capacity() > capacity);
        assert_eq!(scores, [1, 2, 3, 4]);
    }
}
