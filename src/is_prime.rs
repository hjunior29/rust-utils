pub fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }

    let limit = (n as f64).sqrt() as i64;
    let mut i = 2;
    while i <= limit {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }

    true
}
