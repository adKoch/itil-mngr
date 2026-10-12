//! The TOML parser's message on one line: its own report spans several lines of source excerpt, and even its
//! bare message may (`invalid string` and `expected ...` on two lines).
//! The file readers of `trait add`, `type add` and `pack import` share it; their binary tests cover it.

/// The parser's message with the line of the problem, for an `error:` line that names the file.
pub fn toml_problem(error: &toml::de::Error, text: &str) -> String {
    let message = one_line(error.message());
    match error.span() {
        Some(span) => {
            let line = text[..span.start].matches('\n').count() + 1;
            format!("{message} (line {line})")
        }
        None => message,
    }
}

fn one_line(message: &str) -> String {
    let parts: Vec<&str> = message
        .lines()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    parts.join("; ")
}
