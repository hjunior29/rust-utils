pub fn common_suffix<'a>(first: &'a str, second: &'a str) -> &'a str {
    let first_chars: Vec<char> = first.chars().collect();
    let second_chars: Vec<char> = second.chars().collect();

    let mut first_idx = first_chars.len();
    let mut second_idx = second_chars.len();

    while first_idx > 0 && second_idx > 0 {
        if first_chars[first_idx - 1] != second_chars[second_idx - 1] {
            break;
        }
        first_idx -= 1;
        second_idx -= 1;
    }

    let byte_offset = first_chars
        .iter()
        .take(first_idx)
        .map(|c| c.len_utf8())
        .sum();
    &first[byte_offset..]
}
