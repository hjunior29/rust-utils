#[cfg(test)]
mod tests {
    use rust_utils::factorial;
    #[test]
    fn test_factorial_boundaries() {
        assert_eq!(factorial(0), Ok(1));
        assert_eq!(factorial(1), Ok(1));
        assert_eq!(factorial(12), Ok(479001600));
    }
    #[test]
    fn test_factorial_normal() {
        assert_eq!(factorial(5), Ok(120));
        assert_eq!(factorial(6), Ok(720));
        assert_eq!(factorial(10), Ok(3628800));
    }
    #[test]
    fn test_factorial_invalid() {
        assert!(factorial(-1).is_err());
        assert!(factorial(13).is_err());
        assert!(factorial(100).is_err());
    }
}
