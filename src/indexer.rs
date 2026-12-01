use anyhow::Result;
use crate::models::{FileMetadata, Fragment};
use crate::db::Database;
use crate::ollama::OllamaProvider;

pub struct Indexer<'db> {
    pub db: &'db Database,
    pub ollama: Box<dyn OllamaProvider>,
}

impl<'db> Indexer<'db> {
    pub fn new(db: &'db Database, ollama: Box<dyn OllamaProvider>) -> Self {
        Self { db, ollama }
    }

    pub async fn index_file(&self, file_meta: &FileMetadata) -> Result<()> {
        // 1. Extract Text
        let content = self.extract_text(&file_meta.path)?;
        
        // 2. Fragment Text
        let chunks = self.fragment_text(&content);

        // 3. Generate Embeddings and Save
        for chunk in chunks {
            let vector = self.ollama.generate_embeddings("http://localhost:11434", "llama3", &chunk).await?;
            
            let fragment = Fragment {
                id: None,
                file_id: file_meta.id.unwrap_or(0), // Assuming ID is set or handled
                content: chunk,
                vector,
                page: None,
                section: None,
                last_modified: file_meta.last_modified.clone(),
            };

            self.db.insert_fragment(&fragment)?;
        }

        Ok(())
    }

    fn extract_text(&self, path: &str) -> Result<String> {
        Ok(std::fs::read_to_string(path)?)
    }

    fn fragment_text(&self, text: &str) -> Vec<String> {
        // Simple chunking logic: split by paragraph or fixed size
        // In a real app, this would be more sophisticated (e.g., recursive character splitting)
        let mut chunks = Vec::new();
        let mut current_chunk = String::new();
        let max_chunk_size = 500;

        for line in text.split_inclusive('\n') {
            if !current_chunk.is_empty() && current_chunk.len() + line.len() > max_chunk_size {
                chunks.push(std::mem::take(&mut current_chunk));
            }
            current_chunk.push_str(line);
        }
        if !current_chunk.is_empty() {
            chunks.push(current_chunk);
        }
        chunks
    }
}
