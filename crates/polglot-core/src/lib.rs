pub mod language;
pub mod parser;
pub mod stats;

use serde::{Deserialize, Serialize};

/// Detected language of the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Spanish,
    English,
    Unknown,
}

/// A single section in the document (corresponds to a heading).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    /// Heading level 1–6.
    pub level: u8,
    /// The heading text without the `#` prefix.
    pub title: String,
    /// 0-based byte offset where the heading line starts.
    pub offset_start: usize,
    /// 0-based byte offset where this section ends (next heading or EOF).
    pub offset_end: usize,
    /// 0-based line number of the heading.
    pub line_start: usize,
    /// 0-based line number of the section end.
    pub line_end: usize,
}

/// A parsed markdown block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    UnorderedList { items: Vec<String> },
    OrderedList { items: Vec<String> },
    CodeBlock { language: Option<String>, code: String },
    HorizontalRule,
}

/// Full analysis result for a markdown document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub language: Language,
    pub title: Option<String>,
    pub sections: Vec<Section>,
    pub blocks: Vec<Block>,
    pub word_count: usize,
    pub reading_time_minutes: f64,
    pub section_count: usize,
}

/// Configuration for analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub words_per_minute: usize,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            words_per_minute: 200,
        }
    }
}

/// Main entry point: parse and analyze a markdown string.
pub fn analyze(source: &str, config: &AnalysisConfig) -> Document {
    let blocks = parser::parse(source);
    let sections = parser::extract_sections(source);
    let word_count = stats::count_words(source);
    let reading_time = stats::reading_time(word_count, config.words_per_minute);
    let language = language::detect(source);
    let title = sections
        .first()
        .filter(|s| s.level == 1)
        .map(|s| s.title.clone());
    let section_count = sections.len();

    Document {
        language,
        title,
        sections,
        blocks,
        word_count,
        reading_time_minutes: reading_time,
        section_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyze_simple_document() {
        let source = "# Hello World\n\nThis is a simple document with some words.\n\n## Section Two\n\nMore text here.\n";
        let doc = analyze(source, &AnalysisConfig::default());

        assert_eq!(doc.title, Some("Hello World".to_string()));
        assert_eq!(doc.section_count, 2);
        assert_eq!(doc.language, Language::English);
        assert!(doc.word_count > 0);
        assert!(doc.reading_time_minutes > 0.0);
    }

    #[test]
    fn analyze_spanish_document() {
        let source = "# Mi Documento\n\nEste es un documento en español con las palabras del idioma para que el detector funcione bien.\n";
        let doc = analyze(source, &AnalysisConfig::default());

        assert_eq!(doc.title, Some("Mi Documento".to_string()));
        assert_eq!(doc.language, Language::Spanish);
    }

    #[test]
    fn analyze_empty_document() {
        let doc = analyze("", &AnalysisConfig::default());

        assert_eq!(doc.title, None);
        assert_eq!(doc.section_count, 0);
        assert_eq!(doc.word_count, 0);
        assert_eq!(doc.reading_time_minutes, 0.0);
        assert_eq!(doc.language, Language::Unknown);
    }
}
