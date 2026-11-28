use rust_utils::count_lines;
#[test]
fn test_count_lines_empty() {
    assert_eq!(count_lines(""), 0);
}
#[test]
fn test_count_lines_single() {
    assert_eq!(count_lines("hello"), 1);
}
#[test]
fn test_count_lines_multiple() {
    assert_eq!(count_lines("line1\nline2\nline3"), 3);
}
#[test]
fn test_count_lines_trailing() {
    assert_eq!(count_lines("line1\nline2\n"), 2);
}
