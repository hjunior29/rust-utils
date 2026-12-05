use rust_utils::partition_ints;
#[test]
fn test_partition_ints_basic() {
    let input = vec![1, 2, 3, 4, 5, 6];
    let (evens, odds) = partition_ints(&input);
    assert_eq!(evens, vec![2, 4, 6]);
    assert_eq!(odds, vec![1, 3, 5]);
}
#[test]
fn test_partition_ints_empty() {
    let input: Vec<i32> = vec![];
    let (evens, odds) = partition_ints(&input);
    assert!(evens.is_empty());
    assert!(odds.is_empty());
}
#[test]
fn test_partition_ints_all_same() {
    let input = vec![2, 4, 6];
    let (evens, odds) = partition_ints(&input);
    assert_eq!(evens, vec![2, 4, 6]);
    assert!(odds.is_empty());
}
