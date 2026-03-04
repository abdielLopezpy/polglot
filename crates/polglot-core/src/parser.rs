use crate::{Block, Section};

/// Internal parser state.
enum State {
    Normal,
    InCodeBlock {
        fence: String,
        language: Option<String>,
        code: String,
    },
    InParagraph {
        text: String,
    },
    InUnorderedList {
        items: Vec<String>,
    },
    InOrderedList {
        items: Vec<String>,
    },
}

/// Parse markdown source into a list of blocks.
pub fn parse(source: &str) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut state = State::Normal;

    for line in source.lines() {
        state = process_line(line, state, &mut blocks);
    }

    // Flush any remaining state.
    flush_state(state, &mut blocks);

    blocks
}

fn process_line(line: &str, state: State, blocks: &mut Vec<Block>) -> State {
    match state {
        State::InCodeBlock {
            fence,
            language,
            mut code,
        } => {
            let trimmed = line.trim();
            if trimmed.starts_with(fence.as_str()) && trimmed.trim_start_matches(&fence[..1]).is_empty() {
                // Closing fence found.
                blocks.push(Block::CodeBlock {
                    language,
                    code: code.trim_end_matches('\n').to_string(),
                });
                State::Normal
            } else {
                if !code.is_empty() {
                    code.push('\n');
                }
                code.push_str(line);
                State::InCodeBlock {
                    fence,
                    language,
                    code,
                }
            }
        }
        other => {
            // Check for code fence opening.
            if let Some(fence_info) = try_parse_code_fence(line) {
                flush_state(other, blocks);
                return State::InCodeBlock {
                    fence: fence_info.0,
                    language: fence_info.1,
                    code: String::new(),
                };
            }

            // Check for heading.
            if let Some((level, text)) = try_parse_heading(line) {
                flush_state(other, blocks);
                blocks.push(Block::Heading { level, text });
                return State::Normal;
            }

            // Check for horizontal rule.
            if is_horizontal_rule(line) {
                flush_state(other, blocks);
                blocks.push(Block::HorizontalRule);
                return State::Normal;
            }

            // Check for unordered list item.
            if let Some(item_text) = try_parse_unordered_item(line) {
                match other {
                    State::InUnorderedList { mut items } => {
                        items.push(item_text);
                        return State::InUnorderedList { items };
                    }
                    _ => {
                        flush_state(other, blocks);
                        return State::InUnorderedList {
                            items: vec![item_text],
                        };
                    }
                }
            }

            // Check for ordered list item.
            if let Some(item_text) = try_parse_ordered_item(line) {
                match other {
                    State::InOrderedList { mut items } => {
                        items.push(item_text);
                        return State::InOrderedList { items };
                    }
                    _ => {
                        flush_state(other, blocks);
                        return State::InOrderedList {
                            items: vec![item_text],
                        };
                    }
                }
            }

            // Blank line flushes current state.
            if line.trim().is_empty() {
                flush_state(other, blocks);
                return State::Normal;
            }

            // Otherwise, accumulate paragraph text.
            match other {
                State::InParagraph { mut text } => {
                    text.push(' ');
                    text.push_str(line.trim());
                    State::InParagraph { text }
                }
                _ => {
                    flush_state(other, blocks);
                    State::InParagraph {
                        text: line.trim().to_string(),
                    }
                }
            }
        }
    }
}

fn flush_state(state: State, blocks: &mut Vec<Block>) {
    match state {
        State::InParagraph { text } => {
            if !text.is_empty() {
                blocks.push(Block::Paragraph { text });
            }
        }
        State::InUnorderedList { items } => {
            if !items.is_empty() {
                blocks.push(Block::UnorderedList { items });
            }
        }
        State::InOrderedList { items } => {
            if !items.is_empty() {
                blocks.push(Block::OrderedList { items });
            }
        }
        State::InCodeBlock {
            language, code, ..
        } => {
            // Unclosed code block — emit what we have.
            blocks.push(Block::CodeBlock { language, code });
        }
        State::Normal => {}
    }
}

/// Try to parse an ATX heading (e.g. `## Title`). Returns (level, text).
fn try_parse_heading(line: &str) -> Option<(u8, String)> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') {
        return None;
    }

    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }

    let rest = &trimmed[hashes..];
    // After the hashes there must be a space or end of line.
    if !rest.is_empty() && !rest.starts_with(' ') {
        return None;
    }

    let text = rest.trim().trim_end_matches('#').trim().to_string();
    Some((hashes as u8, text))
}

/// Try to parse a code fence opening (``` or ~~~). Returns (fence_str, optional_language).
fn try_parse_code_fence(line: &str) -> Option<(String, Option<String>)> {
    let trimmed = line.trim_start();
    let fence_char = trimmed.chars().next()?;
    if fence_char != '`' && fence_char != '~' {
        return None;
    }

    let fence_len = trimmed.bytes().take_while(|&b| b == fence_char as u8).count();
    if fence_len < 3 {
        return None;
    }

    let fence = trimmed[..fence_len].to_string();
    let info = trimmed[fence_len..].trim();
    let language = if info.is_empty() {
        None
    } else {
        Some(info.split_whitespace().next().unwrap_or("").to_string())
    };

    Some((fence, language))
}

/// Check if a line is a horizontal rule (---, ***, ___).
fn is_horizontal_rule(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }

    let mut chars = trimmed.chars().filter(|c| !c.is_whitespace());
    let first = match chars.next() {
        Some(c) if c == '-' || c == '*' || c == '_' => c,
        _ => return false,
    };

    let count = 1 + chars.filter(|&c| c == first).count();
    // All non-whitespace chars must be the same char, and at least 3.
    let non_ws_count = trimmed.chars().filter(|c| !c.is_whitespace()).count();
    count == non_ws_count && count >= 3
}

/// Try to parse an unordered list item (- item or * item).
fn try_parse_unordered_item(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if (trimmed.starts_with("- ") || trimmed.starts_with("* ")) && trimmed.len() > 2 {
        Some(trimmed[2..].trim().to_string())
    } else {
        None
    }
}

/// Try to parse an ordered list item (1. item, 2. item, etc.).
fn try_parse_ordered_item(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let dot_pos = trimmed.find(". ")?;
    let prefix = &trimmed[..dot_pos];
    if prefix.chars().all(|c| c.is_ascii_digit()) && !prefix.is_empty() {
        Some(trimmed[dot_pos + 2..].trim().to_string())
    } else {
        None
    }
}

/// Extract heading sections with their line ranges (for LSP documentSymbol).
pub fn extract_sections(source: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut byte_offset: usize = 0;

    for (line_num, line) in source.lines().enumerate() {
        if let Some((level, title)) = try_parse_heading(line) {
            // Close the previous section at this line.
            if let Some(prev) = sections.last_mut() {
                prev.offset_end = byte_offset;
                prev.line_end = if line_num > 0 { line_num - 1 } else { 0 };
            }

            sections.push(Section {
                level,
                title,
                offset_start: byte_offset,
                offset_end: 0, // will be filled later
                line_start: line_num,
                line_end: 0, // will be filled later
            });
        }

        // +1 for the newline character.
        byte_offset += line.len() + 1;
    }

    // Close the last section at EOF.
    let total_lines = source.lines().count();
    if let Some(last) = sections.last_mut() {
        last.offset_end = source.len();
        last.line_end = if total_lines > 0 {
            total_lines - 1
        } else {
            0
        };
    }

    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_headings() {
        let source = "# H1\n## H2\n### H3\n#### H4\n##### H5\n###### H6\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 6);
        for (i, block) in blocks.iter().enumerate() {
            match block {
                Block::Heading { level, text } => {
                    assert_eq!(*level, (i + 1) as u8);
                    assert_eq!(text, &format!("H{}", i + 1));
                }
                _ => panic!("Expected Heading, got {:?}", block),
            }
        }
    }

    #[test]
    fn parse_paragraph() {
        let source = "This is a paragraph\nwith two lines.\n\nSecond paragraph.\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 2);
        match &blocks[0] {
            Block::Paragraph { text } => {
                assert_eq!(text, "This is a paragraph with two lines.");
            }
            _ => panic!("Expected Paragraph"),
        }
    }

    #[test]
    fn parse_unordered_list() {
        let source = "- Item one\n- Item two\n- Item three\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::UnorderedList { items } => {
                assert_eq!(items.len(), 3);
                assert_eq!(items[0], "Item one");
                assert_eq!(items[1], "Item two");
                assert_eq!(items[2], "Item three");
            }
            _ => panic!("Expected UnorderedList"),
        }
    }

    #[test]
    fn parse_ordered_list() {
        let source = "1. First\n2. Second\n3. Third\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::OrderedList { items } => {
                assert_eq!(items.len(), 3);
                assert_eq!(items[0], "First");
            }
            _ => panic!("Expected OrderedList"),
        }
    }

    #[test]
    fn parse_code_block() {
        let source = "```rust\nfn main() {}\n```\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::CodeBlock { language, code } => {
                assert_eq!(language.as_deref(), Some("rust"));
                assert_eq!(code, "fn main() {}");
            }
            _ => panic!("Expected CodeBlock"),
        }
    }

    #[test]
    fn parse_code_block_no_language() {
        let source = "```\nhello\nworld\n```\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 1);
        match &blocks[0] {
            Block::CodeBlock { language, code } => {
                assert_eq!(*language, None);
                assert_eq!(code, "hello\nworld");
            }
            _ => panic!("Expected CodeBlock"),
        }
    }

    #[test]
    fn parse_horizontal_rules() {
        let source = "---\n\n***\n\n___\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 3);
        for block in &blocks {
            assert!(matches!(block, Block::HorizontalRule));
        }
    }

    #[test]
    fn heading_not_without_space() {
        // `#tag` should be a paragraph, not a heading.
        let source = "#tag\n";
        let blocks = parse(source);

        assert_eq!(blocks.len(), 1);
        assert!(matches!(&blocks[0], Block::Paragraph { .. }));
    }

    #[test]
    fn extract_sections_basic() {
        let source = "# Title\n\nSome text.\n\n## Section A\n\nMore text.\n\n## Section B\n\nEnd.\n";
        let sections = extract_sections(source);

        assert_eq!(sections.len(), 3);
        assert_eq!(sections[0].level, 1);
        assert_eq!(sections[0].title, "Title");
        assert_eq!(sections[0].line_start, 0);

        assert_eq!(sections[1].level, 2);
        assert_eq!(sections[1].title, "Section A");
        assert_eq!(sections[1].line_start, 4);

        assert_eq!(sections[2].level, 2);
        assert_eq!(sections[2].title, "Section B");
        assert_eq!(sections[2].line_start, 8);
    }

    #[test]
    fn extract_sections_empty() {
        let sections = extract_sections("No headings here.\n");
        assert!(sections.is_empty());
    }

    #[test]
    fn mixed_document() {
        let source = "\
# My Doc

Some intro text.

- Item A
- Item B

## Code Example

```python
print('hello')
```

---

More text at the end.
";
        let blocks = parse(source);

        // Heading, Paragraph, UnorderedList, Heading, CodeBlock, HorizontalRule, Paragraph
        assert_eq!(blocks.len(), 7);
        assert!(matches!(&blocks[0], Block::Heading { level: 1, .. }));
        assert!(matches!(&blocks[1], Block::Paragraph { .. }));
        assert!(matches!(&blocks[2], Block::UnorderedList { .. }));
        assert!(matches!(&blocks[3], Block::Heading { level: 2, .. }));
        assert!(matches!(&blocks[4], Block::CodeBlock { .. }));
        assert!(matches!(&blocks[5], Block::HorizontalRule));
        assert!(matches!(&blocks[6], Block::Paragraph { .. }));
    }
}
