use crate::models::TextContent;
use anyhow::{Context, Result};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub trait TextExtractor {
    fn extract_text(&self, path: &Path) -> Result<TextContent>;
}

pub struct DefaultExtractor;

impl DefaultExtractor {
    pub fn new() -> Self {
        Self
    }
}

impl TextExtractor for DefaultExtractor {
    fn extract_text(&self, path: &Path) -> Result<TextContent> {
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        match extension.as_str() {
            "txt" | "md" => self.extract_plain_text(path),
            "json" => self.extract_json_text(path),
            "rs" | "js" | "ts" | "css" | "html" | "toml" | "yaml" | "yml" => {
                self.extract_code_text(path)
            }
            _ => Err(anyhow::anyhow!("Unsupported file format: {}", extension)),
        }
    }
}

impl DefaultExtractor {
    fn extract_plain_text(&self, path: &Path) -> Result<TextContent> {
        let file = File::open(path).with_context(|| format!("Failed to open file: {:?}", path))?;
        let reader = BufReader::new(file);
        let mut content = String::new();
        for line in reader.lines() {
            content.push_str(&line?.as_ref());
            content.push('\n');
        }
        Ok(TextContent {
            text: content,
            metadata: std::collections::HashMap::new(),
        })
    }

    fn extract_code_text(&self, path: &Path) -> Result<TextContent> {
        let file = File::open(path).with_context(|| format!("Failed to open file: {:?}", path))?;
        let reader = BufReader::new(file);
        let mut content = String::new();
        for line in reader.lines() {
            content.push_str(&line?.as_ref());
            content.push('\n');
        }
        Ok(TextContent {
            text: content,
            metadata: std::collections::HashMap::new(),
        })
    }

    fn extract_json_text(&self, path: &Path) -> Result<TextContent> {
        let file = File::open(path).with_context(|| format!("Failed to open file: {:?}", path))?;
        let reader = BufReader::new(file);
        let value: Value = serde_json::from_reader(reader)
            .with_context(|| format!("Failed to parse JSON from: {:?}", path))?;

        let mut flattened = Vec::new();
        self.flatten_json(&value, "".to_string(), &mut flattened);
        Ok(TextContent {
            text: flattened.join("\n"),
            metadata: std::collections::HashMap::new(),
        })
    }

    fn flatten_json(&self, value: &Value, prefix: String, result: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                for (k, v) in map {
                    let new_key = if prefix.is_empty() {
                        k.clone()
                    } else {
                        format!("{}.{}", prefix, k)
                    };
                    self.flatten_json(v, new_key, result);
                }
            }
            Value::Array(arr) => {
                for (i, v) in arr.iter().enumerate() {
                    let new_key = format!("{}[{}]", prefix, i);
                    self.flatten_json(v, new_key, result);
                }
            }
            _ => {
                result.push(format!("{}: {}", prefix, value));
            }
        }
    }
}
