//! HTML mail loaded from a folder, with the shipped files baked in as a fallback.
//!
//! A file in `/data/templates/email` or `OBSERVER_TEMPLATE_DIR` replaces the
//! built-in template of the same name. Values are escaped; the files stay HTML.

use std::path::{Path, PathBuf};

pub fn render(name: &str, vars: &[(&str, &str)]) -> String {
    let mut body = load(name);
    for (key, value) in vars {
        body = body.replace(&format!("{{{{{key}}}}}"), &escape(value));
    }
    body
}

fn load(name: &str) -> String {
    for dir in candidate_dirs() {
        let path = dir.join(format!("{name}.html"));
        if let Ok(text) = std::fs::read_to_string(&path) {
            if !text.trim().is_empty() {
                return text;
            }
        }
    }
    builtin(name).to_string()
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/data/templates/email")];
    if let Ok(dir) = std::env::var("OBSERVER_TEMPLATE_DIR") {
        if !dir.is_empty() {
            dirs.push(PathBuf::from(dir));
        }
    }
    dirs.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/email"));
    dirs
}

fn builtin(name: &str) -> &'static str {
    match name {
        "down" => include_str!("../../../../templates/email/down.html"),
        "recovery" => include_str!("../../../../templates/email/recovery.html"),
        "ssl" => include_str!("../../../../templates/email/ssl.html"),
        _ => include_str!("../../../../templates/email/test.html"),
    }
}

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_filled_and_escaped() {
        let html = render(
            "ssl",
            &[
                ("title", "SSL"),
                ("name", "A & B"),
                ("url", "https://example.com/<x>"),
                ("days", "12"),
            ],
        );
        assert!(html.contains("A &amp; B"));
        assert!(html.contains("https://example.com/&lt;x&gt;"));
        assert!(html.contains("12"));
        assert!(!html.contains("{{name}}"));
        assert!(html.contains("#FFEEB3"));
    }
}
