//! Slide 07: three ways to fix the code of slide 01.
//!
//! Each function reads the first score and adds a new score. Each function
//! returns the score that it read.

/// Reorder. Finish reading before you write.
fn reorder(scores: &mut Vec<i32>) -> i32 {
    let first = &scores[0];
    let read = *first; // last use of `first`
    scores.push(4);
    read
}

/// Copy. Store the value, not a reference.
///
/// This works because `i32` is a `Copy` type. For a type that is not `Copy`,
/// such as `String`, call `.clone()` instead.
fn copy(scores: &mut Vec<i32>) -> i32 {
    let first = scores[0];
    scores.push(4);
    first
}

/// Index. Keep the position and read the value later.
fn index(scores: &mut Vec<i32>) -> i32 {
    let first = 0;
    scores.push(4);
    scores[first]
}

/// A fix takes the scores, adds a score, and returns the first score.
type Fix = fn(&mut Vec<i32>) -> i32;

fn main() {
    let fixes: [(&str, Fix); 3] = [("reorder", reorder), ("copy", copy), ("index", index)];

    for (name, fix) in fixes {
        let mut scores = vec![1, 2, 3];
        let first = fix(&mut scores);

        println!("{name}: first = {first}, scores = {scores:?}");
        assert_eq!(first, 1);
        assert_eq!(scores, [1, 2, 3, 4]);
    }
}
