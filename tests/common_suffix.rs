use rust_utils::common_suffix;

#[test]
fn test_common_suffix_basic() {
    assert_eq!(common_suffix("abcdef", "Xyzdef"), "def");
}

#[test]
fn test_common_suffix_no_match() {
    assert_eq!(common_suffix("abc", "xyz"), "");
}

#[test]
fn test_common_suffix_identical() {
    assert_eq!(common_suffix("hello", "hello"), "hello");
}

#[test]
fn test_common_suffix_empty() {
    assert_eq!(common_suffix("", "hello"), "");
    assert_eq!(common_suffix("hello", ""), "");
    assert_eq!(common_suffix("", ""), "");
}

#[test]
fn test_common_suffix_unicode() {
    assert_eq!(common_suffix("café", "laté"), "é");
}
