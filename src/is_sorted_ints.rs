pub fn is_sorted_ints(sequence: &[i32]) -> bool {
    if sequence.is_empty() {
        return true;
    }
    for window in sequence.windows(2) {
        if window[0] > window[1] {
            return false;
        }
    }
    true
}
