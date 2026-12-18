pub fn is_blank(input: &str) -> bool {
    input.chars().all(|c| c.is_whitespace())
}
