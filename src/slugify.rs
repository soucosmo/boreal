pub fn slugify(s: &str) -> String {
    let s = s.trim();
    if s.is_empty() { return "sem-titulo".into(); }
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() }
            else if c.is_whitespace() || "-_.".contains(c) { '-' }
            else { '-' }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}
