use rust_utils::remove_prefix;
#[test]
fn test_remove_prefix_basic() {
    assert_eq!(remove_prefix("unhappy", "un"), "happy");
}
#[test]
fn test_remove_prefix_absent() {
    assert_eq!(remove_prefix("happy", "un"), "happy");
}
#[test]
fn test_remove_prefix_empty_prefix() {
    assert_eq!(remove_prefix("test", ""), "test");
}
#[test]
fn test_remove_prefix_empty_string() {
    assert_eq!(remove_prefix("", "prefix"), "");
}
