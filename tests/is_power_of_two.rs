use rust_utils::is_power_of_two;
#[test]
fn test_is_power_of_two_normal() {
    assert!(is_power_of_two(1));
    assert!(is_power_of_two(2));
    assert!(is_power_of_two(4));
    assert!(is_power_of_two(8));
    assert!(is_power_of_two(1024));
}
#[test]
fn test_is_power_of_two_invalid_and_boundary() {
    assert!(!is_power_of_two(0));
    assert!(!is_power_of_two(-1));
    assert!(!is_power_of_two(-8));
    assert!(!is_power_of_two(3));
    assert!(!is_power_of_two(5));
    assert!(!is_power_of_two(6));
    assert!(!is_power_of_two(100));
}
