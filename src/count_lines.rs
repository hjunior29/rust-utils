pub fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let mut count = 0;
    let bytes = text.as_bytes();
    for &b in bytes {
        if b == b'\n' {
            count += 1;
        }
    }
    if *bytes.last().unwrap() == b'\n' {
    } else {
        count += 1;
    }
    count
}
