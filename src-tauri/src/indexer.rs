use crate::fragmentation::{fragment_text, FragmentationStrategy};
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

    pub async fn index_file(&self, file_meta: &FileMetadata) -> anyhow::Result<()> {
        if file_meta.status != "pending_indexing" {
            log::info!("Skipping file {:?} - status is {}", file_meta.path, file_meta.status);
            return Ok(());
        }

        // 1. Extract Text
        let content = self.extract_text(&file_meta.path)?;
        
        // 2. Fragment Text
        let chunks = self.fragment_text(&content);

        // 3. Generate Embeddings and Save
        for chunk in chunks {
            let vector = self.ollama.generate_embeddings("llama3", &chunk).await?;
            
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

        // Update status to indexed
        let mut updated_meta = file_meta.clone();
        updated_meta.status = "indexed".to_string();
        self.db.insert_or_update_file(&updated_meta)?;

        Ok(())
    }

    fn extract_text(&self, path: &str) -> anyhow::Result<String> {
        Ok(std::fs::read_to_string(path)?)
    }

    fn fragment_text(&self, text: &str) -> Vec<String> {
        fragment_text(
            text,
            FragmentationStrategy::RecursiveCharacter(
                vec!["\n\n".to_string(), "\n".to_string(), ". ".to_string(), " ".to_string()],
                500,
                20,
            ),
            20,
            std::collections::HashMap::new(),
        )
        .into_iter()
        .map(|chunk| chunk.text)
        .collect()
    }
}
