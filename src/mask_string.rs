pub fn mask_string(input: &str, n: i32) -> Result<String, &'static str> {
    if n < 0 {
        return Err("Negative N is not allowed");
    }
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len() as i32;
    let mut result = String::new();
    for (i, &c) in chars.iter().enumerate() {
        let from_end = len - i as i32;
        if from_end <= n {
            result.push(c);
        } else {
            result.push('*');
        }
    }
    Ok(result)
}
