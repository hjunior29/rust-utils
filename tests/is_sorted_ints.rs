#[cfg(test)]
mod tests {
    use rust_utils::is_sorted_ints;
    #[test]
    fn test_is_sorted_ints_empty() {
        assert!(is_sorted_ints(&[]));
    }
    #[test]
    fn test_is_sorted_ints_single() {
        assert!(is_sorted_ints(&[42]));
    }
    #[test]
    fn test_is_sorted_ints_sorted_strictly_increasing() {
        assert!(is_sorted_ints(&[1, 2, 3, 4, 5]));
    }
    #[test]
    fn test_is_sorted_ints_sorted_non_decreasing() {
        assert!(is_sorted_ints(&[1, 2, 2, 3, 4]));
    }
    #[test]
    fn test_is_sorted_ints_unsorted() {
        assert!(!is_sorted_ints(&[1, 3, 2, 4]));
    }
    #[test]
    fn test_is_sorted_ints_strictly_decreasing() {
        assert!(!is_sorted_ints(&[5, 4, 3, 2, 1]));
    }
}
