#[cfg(test)]
mod tests {
    #[test]
    fn test_gcd_basic() {
        assert_eq!(rust_utils::gcd(54, 24), 6);
        assert_eq!(rust_utils::gcd(24, 54), 6);
    }
    #[test]
    fn test_gcd_zeros() {
        assert_eq!(rust_utils::gcd(0, 0), 0);
        assert_eq!(rust_utils::gcd(0, 5), 5);
        assert_eq!(rust_utils::gcd(7, 0), 7);
    }
    #[test]
    fn test_gcd_primes() {
        assert_eq!(rust_utils::gcd(17, 13), 1);
    }
}
