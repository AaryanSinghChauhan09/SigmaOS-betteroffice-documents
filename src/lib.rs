#![forbid(unsafe_code)]
//! BetterOffice document editor model and exporters for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DocumentError {
    #[error("empty document title")]
    EmptyTitle,
    #[error("block index {0} out of range")]
    BlockOutOfRange(usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph(String),
    Quote(String),
    BulletList(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub title: String,
    pub blocks: Vec<Block>,
}

impl Document {
    pub fn new(title: impl Into<String>) -> Result<Self, DocumentError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(DocumentError::EmptyTitle);
        }
        Ok(Self {
            title,
            blocks: Vec::new(),
        })
    }

    pub fn push(&mut self, block: Block) {
        self.blocks.push(block);
    }

    pub fn word_count(&self) -> usize {
        self.blocks
            .iter()
            .map(|b| match b {
                Block::Heading { text, .. } | Block::Paragraph(text) | Block::Quote(text) => {
                    text.split_whitespace().count()
                }
                Block::BulletList(items) => {
                    items.iter().map(|i| i.split_whitespace().count()).sum()
                }
            })
            .sum()
    }

    pub fn replace_all(&mut self, needle: &str, replacement: &str) -> usize {
        if needle.is_empty() {
            return 0;
        }
        let mut count = 0;
        for b in &mut self.blocks {
            match b {
                Block::Heading { text, .. } | Block::Paragraph(text) | Block::Quote(text) => {
                    let hits = text.matches(needle).count();
                    if hits > 0 {
                        *text = text.replace(needle, replacement);
                        count += hits;
                    }
                }
                Block::BulletList(items) => {
                    for item in items {
                        let hits = item.matches(needle).count();
                        if hits > 0 {
                            *item = item.replace(needle, replacement);
                            count += hits;
                        }
                    }
                }
            }
        }
        count
    }

    pub fn to_markdown(&self) -> String {
        let mut out = format!("# {}\n\n", self.title);
        for b in &self.blocks {
            match b {
                Block::Heading { level, text } => {
                    let hashes = "#".repeat((*level).clamp(1, 6) as usize);
                    out.push_str(&format!("{hashes} {text}\n\n"));
                }
                Block::Paragraph(text) => out.push_str(&format!("{text}\n\n")),
                Block::Quote(text) => out.push_str(&format!("> {text}\n\n")),
                Block::BulletList(items) => {
                    for item in items {
                        out.push_str(&format!("- {item}\n"));
                    }
                    out.push('\n');
                }
            }
        }
        out
    }

    pub fn to_html(&self) -> String {
        let mut body = String::new();
        for b in &self.blocks {
            match b {
                Block::Heading { level, text } => {
                    let lvl = (*level).clamp(1, 6);
                    body.push_str(&format!("<h{lvl}>{}</h{lvl}>\n", escape_html(text)));
                }
                Block::Paragraph(text) => body.push_str(&format!("<p>{}</p>\n", escape_html(text))),
                Block::Quote(text) => {
                    body.push_str(&format!("<blockquote>{}</blockquote>\n", escape_html(text)));
                }
                Block::BulletList(items) => {
                    body.push_str("<ul>\n");
                    for item in items {
                        body.push_str(&format!("<li>{}</li>\n", escape_html(item)));
                    }
                    body.push_str("</ul>\n");
                }
            }
        }
        format!(
            "<!DOCTYPE html><html><meta charset=\"utf-8\"><title>{}</title><body>{body}</body></html>",
            escape_html(&self.title)
        )
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_word_count_replace_and_export_aaa() {
        // Arrange
        let mut doc = Document::new("Design Spec").unwrap();
        doc.push(Block::Heading {
            level: 2,
            text: "Overview".into(),
        });
        doc.push(Block::Paragraph("Draft offline suite".into()));
        doc.push(Block::BulletList(vec!["Fast".into(), "Offline".into()]));

        // Act
        let replaced = doc.replace_all("Draft", "Final");
        let words = doc.word_count();
        let md = doc.to_markdown();
        let html = doc.to_html();

        // Assert
        assert_eq!(replaced, 1);
        assert_eq!(words, 6);
        assert!(md.contains("## Overview"));
        assert!(html.contains("<p>Final offline suite</p>"));
    }

    #[test]
    fn test_empty_title_rejected_aaa() {
        // Arrange & Act
        let res = Document::new("   ");

        // Assert
        assert_eq!(res.err(), Some(DocumentError::EmptyTitle));
    }
}
