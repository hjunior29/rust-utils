pub fn remove_prefix<'a>(s: &'a str, prefix: &str) -> &'a str {
    if let Some(stripped) = s.strip_prefix(prefix) {
        stripped
    } else {
        s
    }
}
