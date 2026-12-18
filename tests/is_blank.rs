#[test]
fn test_is_blank() {
    assert!(rust_utils::is_blank(""));
    assert!(rust_utils::is_blank("   "));
    assert!(rust_utils::is_blank("\t\n\r"));
    assert!(!rust_utils::is_blank("hello"));
    assert!(!rust_utils::is_blank("  hello  "));
}
