use crate::font::{FONT_HEIGHT, get_font_map};
use unicode_width::UnicodeWidthStr;

/// Character spacing (number of spaces)
const CHAR_SPACING: usize = 1;

/// Convert input text to ASCII art font
pub fn text_to_ascii(text: &str) -> Option<Vec<String>> {
    let font_map = get_font_map();
    let mut result: Vec<String> = vec![String::new(); FONT_HEIGHT];

    for c in text.to_uppercase().chars() {
        if let Some(lines) = font_map.get(&c) {
            for (i, line) in lines.iter().enumerate() {
                result[i].push_str(line);
                // Add character spacing
                result[i].push_str(&" ".repeat(CHAR_SPACING));
            }
        } else {
            // Replace unsupported characters with spaces
            for row in &mut result {
                row.push_str("   ");
                row.push_str(&" ".repeat(CHAR_SPACING));
            }
        }
    }

    // Remove trailing spaces
    for row in &mut result {
        *row = row.trim_end().to_string();
    }

    if result[0].is_empty() {
        return None;
    }

    Some(result)
}

/// Generate ASCII art with border
pub fn generate_banner(text: &str, padding: usize) -> String {
    let ascii_lines = match text_to_ascii(text) {
        Some(lines) => lines,
        None => return "Error: Unable to convert text".to_string(),
    };

    // Calculate max display width (using Unicode width)
    let max_width = ascii_lines.iter().map(|s| s.width()).max().unwrap_or(0);

    // Inner width (plus padding on both sides)
    let inner_width = max_width + padding * 2;

    let mut result = Vec::new();

    // Top border
    let top_border = format!("╔{}╗", "═".repeat(inner_width + 2));
    result.push(top_border);

    // Empty lines
    let empty_line = format!("║ {} ║", " ".repeat(inner_width));
    for _ in 0..padding {
        result.push(empty_line.clone());
    }

    // ASCII art lines
    for line in ascii_lines {
        let line_width = line.width();
        let line_with_padding = format!(
            "║ {}{}{} ║",
            " ".repeat(padding),
            line,
            " ".repeat(inner_width - padding - line_width)
        );
        result.push(line_with_padding);
    }

    // Empty lines
    for _ in 0..padding {
        result.push(empty_line.clone());
    }

    // Bottom border
    let bottom_border = format!("╚{}╝", "═".repeat(inner_width + 2));
    result.push(bottom_border);

    result.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_to_ascii() {
        let result = text_to_ascii("AB").unwrap();
        assert_eq!(result.len(), FONT_HEIGHT);
        assert!(!result[0].is_empty());
    }

    #[test]
    fn test_generate_banner() {
        let banner = generate_banner("TEST", 1);
        assert!(banner.contains("╔"));
        assert!(banner.contains("╚"));
        // Check if it contains ASCII art block characters
        assert!(banner.contains("██"));
    }

    #[test]
    fn test_empty_input() {
        let result = text_to_ascii("");
        assert!(result.is_none());
    }

    #[test]
    fn test_lowercase_input() {
        let lower = text_to_ascii("a").unwrap();
        let upper = text_to_ascii("A").unwrap();
        assert_eq!(lower, upper);
    }
}
