pub fn factorial(n: i32) -> Result<u32, &'static str> {
    if !(0..=12).contains(&n) {
        return Err("Input out of supported range 0 to 12");
    }
    let mut result: u32 = 1;
    for i in 1..=n {
        result = result.checked_mul(i as u32).ok_or("Overflow occurred")?;
    }
    Ok(result)
}
