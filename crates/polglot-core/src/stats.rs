/// Count words in the source markdown, excluding code block contents.
pub fn count_words(source: &str) -> usize {
    let mut count = 0usize;
    let mut in_code_block = false;

    for line in source.lines() {
        let trimmed = line.trim();

        // Toggle code fences.
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_block = !in_code_block;
            continue;
        }

        if in_code_block {
            continue;
        }

        count += line.split_whitespace().count();
    }

    count
}

/// Calculate estimated reading time in minutes.
pub fn reading_time(word_count: usize, words_per_minute: usize) -> f64 {
    if words_per_minute == 0 {
        return 0.0;
    }
    word_count as f64 / words_per_minute as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_words_plain_text() {
        let source = "Hello world this is a test\n";
        assert_eq!(count_words(source), 6);
    }

    #[test]
    fn count_words_excludes_code_blocks() {
        let source = "Two words\n```\nthis code should not count at all\n```\nThree more words\n";
        // "Two words" = 2, code block skipped, "Three more words" = 3
        assert_eq!(count_words(source), 5);
    }

    #[test]
    fn count_words_empty() {
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn count_words_with_headings() {
        let source = "# Title\n\nSome text here.\n";
        // "# Title" = 2 tokens (# and Title), "Some text here." = 3
        assert_eq!(count_words(source), 5);
    }

    #[test]
    fn reading_time_calculation() {
        let time = reading_time(400, 200);
        assert!((time - 2.0).abs() < f64::EPSILON);
    }

    #[test]
    fn reading_time_zero_wpm() {
        assert_eq!(reading_time(100, 0), 0.0);
    }

    #[test]
    fn reading_time_zero_words() {
        assert_eq!(reading_time(0, 200), 0.0);
    }

    #[test]
    fn reading_time_fractional() {
        let time = reading_time(100, 200);
        assert!((time - 0.5).abs() < f64::EPSILON);
    }
}
