#[cfg(test)]
mod tests {
    use rust_utils::is_prime;

    #[test]
    fn test_is_prime_boundary_and_small_numbers() {
        assert!(!is_prime(-5));
        assert!(!is_prime(-1));
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
    }

    #[test]
    fn test_is_prime_various_numbers() {
        assert!(is_prime(5));
        assert!(!is_prime(6));
        assert!(is_prime(7));
        assert!(!is_prime(8));
        assert!(!is_prime(9));
        assert!(!is_prime(10));
        assert!(is_prime(11));
        assert!(!is_prime(15));
        assert!(is_prime(17));
        assert!(!is_prime(25));
        assert!(is_prime(97));
        assert!(!is_prime(100));
    }
}
