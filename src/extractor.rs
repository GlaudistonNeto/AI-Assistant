use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use anyhow::{Context, Result};
use serde_json::Value;

pub trait TextExtractor {
    fn extract_text(&self, path: &Path) -> Result<String>;
}

pub struct DefaultExtractor;

impl DefaultExtractor {
    pub fn new() -> Self {
        Self
    }
}

impl TextExtractor for DefaultExtractor {
    fn extract_text(&self, path: &Path) -> Result<String> {
        let extension = path.extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_lowercase())
            .unwrap_or_default();

        match extension.as_str() {
            "txt" | "md" => self.extract_plain_text(path),
            "json" => self.extract_json_text(path),
            _ => Err(anyhow::anyhow!("Unsupported file format: {}", extension)),
        }
    }
}

impl DefaultExtractor {
    fn extract_plain_text(&self, path: &Path) -> Result<String> {
        let file = File::open(path).with_context(|| format!("Failed to open file: {:?}", path))?;
        let reader = BufReader::new(file);
        let mut content = String::new();
        for line in reader.lines() {
            content.push_str(&line?.as_ref());
            content.push('\n');
        }
        Ok(content)
    }

    fn extract_json_text(&self, path: &Path) -> Result<String> {
        let file = File::open(path).with_context(|| format!("Failed to open file: {:?}", path))?;
        let reader = BufReader::new(file);
        let value: Value = serde_json::from_reader(reader).with_context(|| format!("Failed to parse JSON from: {:?}", path))?;
        
        // For JSON, we'll just return a string representation of the values 
        // or a flattened structure. For now, let's just return the serialized version
        // but we could improve this to extract specific fields.
        Ok(serde_json::to_string(&value).unwrap_or_default())
    }
}
