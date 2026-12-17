use rust_utils::mask_string;

#[test]
fn test_mask_string_normal() {
    let result = mask_string("1234567890", 4).unwrap();
    assert_eq!(result, "******7890");
}

#[test]
fn test_mask_string_unicode() {
    let result = mask_string("🦀rustacean🦀", 3).unwrap();
    assert_eq!(result, "********an🦀");
}

#[test]
fn test_mask_string_empty() {
    let result = mask_string("", 0).unwrap();
    assert_eq!(result, "");
}

#[test]
fn test_mask_string_boundary_zero() {
    let result = mask_string("abcdef", 0).unwrap();
    assert_eq!(result, "******");
}

#[test]
fn test_mask_string_boundary_all() {
    let result = mask_string("abcdef", 10).unwrap();
    assert_eq!(result, "abcdef");
}

#[test]
fn test_mask_string_invalid_negative() {
    let result = mask_string("abcdef", -1);
    assert!(result.is_err());
}
