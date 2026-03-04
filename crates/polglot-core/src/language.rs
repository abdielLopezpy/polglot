use crate::Language;

/// Common Spanish function words / stop words.
const SPANISH_WORDS: &[&str] = &[
    "el", "la", "los", "las", "de", "del", "en", "y", "que", "es", "un", "una", "por", "con",
    "no", "se", "al", "lo", "para", "su", "como", "pero", "este", "esta", "son", "fue", "hay",
    "tiene", "muy", "todo", "ya", "puede", "desde", "donde", "entre", "sin", "sobre", "ser",
    "tambien", "mas", "otro", "hasta", "esto", "cual", "cuando", "asi", "sus", "eso",
];

/// Common English function words / stop words.
const ENGLISH_WORDS: &[&str] = &[
    "the", "of", "and", "to", "in", "is", "it", "that", "was", "for", "on", "are", "with", "as",
    "at", "be", "this", "have", "from", "or", "an", "by", "not", "but", "what", "all", "were",
    "when", "can", "there", "has", "had", "each", "which", "their", "will", "other", "about",
    "out", "many", "then", "them", "these", "so", "some", "its", "into", "also",
];

/// Detect the language of a markdown document by analyzing word frequency.
///
/// Examines the first 200 words (after stripping markdown syntax) and compares
/// against known Spanish and English stop words. Returns `Unknown` if the text
/// is too short or ambiguous.
pub fn detect(source: &str) -> Language {
    let plain = strip_markdown(source);
    let words: Vec<&str> = plain
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(200)
        .collect();

    if words.is_empty() {
        return Language::Unknown;
    }

    let mut spanish_count = 0usize;
    let mut english_count = 0usize;

    for word in &words {
        let lower = word.to_lowercase();
        if SPANISH_WORDS.contains(&lower.as_str()) {
            spanish_count += 1;
        }
        if ENGLISH_WORDS.contains(&lower.as_str()) {
            english_count += 1;
        }
    }

    if spanish_count == 0 && english_count == 0 {
        return Language::Unknown;
    }

    // Require a 20% lead to declare a winner.
    let sp = spanish_count as f64;
    let en = english_count as f64;

    if sp > en * 1.2 {
        Language::Spanish
    } else if en > sp * 1.2 {
        Language::English
    } else {
        Language::Unknown
    }
}

/// Strip markdown syntax to extract plain text words.
fn strip_markdown(source: &str) -> String {
    let mut result = String::with_capacity(source.len());
    let mut in_code_block = false;

    for line in source.lines() {
        let trimmed = line.trim();

        // Toggle code fences.
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_block = !in_code_block;
            continue;
        }

        // Skip code block contents.
        if in_code_block {
            continue;
        }

        // Skip horizontal rules.
        if is_rule(trimmed) {
            continue;
        }

        // Strip heading markers.
        let stripped = if trimmed.starts_with('#') {
            trimmed.trim_start_matches('#').trim()
        } else {
            trimmed
        };

        // Strip list markers.
        let stripped = strip_list_marker(stripped);

        // Remove inline markdown: bold, italic, code, links.
        let cleaned = strip_inline_markup(stripped);

        if !cleaned.is_empty() {
            result.push(' ');
            result.push_str(&cleaned);
        }
    }

    result
}

fn is_rule(line: &str) -> bool {
    if line.len() < 3 {
        return false;
    }
    let chars: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.len() < 3 {
        return false;
    }
    let first = chars[0];
    (first == '-' || first == '*' || first == '_') && chars.iter().all(|&c| c == first)
}

fn strip_list_marker(line: &str) -> &str {
    let trimmed = line.trim_start();
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
        return trimmed[2..].trim();
    }
    if let Some(pos) = trimmed.find(". ") {
        let prefix = &trimmed[..pos];
        if prefix.chars().all(|c| c.is_ascii_digit()) && !prefix.is_empty() {
            return trimmed[pos + 2..].trim();
        }
    }
    trimmed
}

fn strip_inline_markup(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        match chars[i] {
            '`' => {
                // Skip inline code.
                i += 1;
                while i < len && chars[i] != '`' {
                    i += 1;
                }
                if i < len {
                    i += 1; // skip closing backtick
                }
            }
            '[' => {
                // Extract link text from [text](url) or [text][ref].
                i += 1;
                while i < len && chars[i] != ']' {
                    result.push(chars[i]);
                    i += 1;
                }
                if i < len {
                    i += 1; // skip ']'
                }
                // Skip (url) or [ref] part.
                if i < len && (chars[i] == '(' || chars[i] == '[') {
                    let close = if chars[i] == '(' { ')' } else { ']' };
                    i += 1;
                    while i < len && chars[i] != close {
                        i += 1;
                    }
                    if i < len {
                        i += 1;
                    }
                }
            }
            '*' | '_' => {
                // Skip bold/italic markers.
                i += 1;
            }
            _ => {
                result.push(chars[i]);
                i += 1;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_spanish() {
        let text = "Este es un documento en español. La información que se presenta aquí es para los usuarios del sistema. El programa tiene como objetivo facilitar el uso de la herramienta.";
        assert_eq!(detect(text), Language::Spanish);
    }

    #[test]
    fn detect_english() {
        let text = "This is a document in English. The information that is presented here is for the users of the system. The program has the objective to facilitate the use of the tool.";
        assert_eq!(detect(text), Language::English);
    }

    #[test]
    fn detect_empty() {
        assert_eq!(detect(""), Language::Unknown);
    }

    #[test]
    fn detect_code_only() {
        let text = "```rust\nfn main() {\n    println!(\"hello\");\n}\n```\n";
        assert_eq!(detect(text), Language::Unknown);
    }

    #[test]
    fn detect_spanish_markdown() {
        let text = "# Mi Documento\n\nEste es un documento con la información del proyecto. Los datos se encuentran en el sistema para su consulta.\n\n## Sección\n\nEl contenido de esta sección es para los usuarios.\n";
        assert_eq!(detect(text), Language::Spanish);
    }

    #[test]
    fn detect_english_markdown() {
        let text = "# My Document\n\nThis is a document with the information of the project. The data can be found in the system for your review.\n\n## Section\n\nThe content of this section is for the users.\n";
        assert_eq!(detect(text), Language::English);
    }

    #[test]
    fn detect_short_text_unknown() {
        // Very short text with no clear indicators.
        let text = "Hello";
        // "hello" is not in English stop words list, so Unknown
        assert_eq!(detect(text), Language::Unknown);
    }

    #[test]
    fn strip_markdown_removes_code_blocks() {
        let text = "Some text\n```\ncode here\n```\nMore text\n";
        let plain = strip_markdown(text);
        assert!(!plain.contains("code here"));
        assert!(plain.contains("Some text"));
        assert!(plain.contains("More text"));
    }
}
