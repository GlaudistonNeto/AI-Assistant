use crate::db::Database;
use crate::extractor::{DefaultExtractor, TextExtractor};
use crate::fragmentation::{fragment_text, FragmentationStrategy};
use crate::models::{AppConfig, FileMetadata, Fragment};
use crate::ollama::OllamaProvider;

pub struct Indexer<'db> {
    pub db: &'db Database,
    pub ollama: Box<dyn OllamaProvider>,
    pub extractor: Box<dyn TextExtractor>,
    pub config: AppConfig,
}

impl<'db> Indexer<'db> {
    pub fn new(db: &'db Database, ollama: Box<dyn OllamaProvider>, config: AppConfig) -> Self {
        Self {
            db,
            ollama,
            extractor: Box::new(DefaultExtractor::new()),
            config,
        }
    }

    pub async fn index_file(&self, file_meta: &FileMetadata) -> anyhow::Result<()> {
        if file_meta.status != "pending_indexing" {
            log::info!(
                "Skipping file {:?} - status is {}",
                file_meta.path,
                file_meta.status
            );
            return Ok(());
        }

        log::info!("Indexing file: {:?}", file_meta.path);

        // 1. Extract Text
        let content_data = self
            .extractor
            .extract_text(std::path::Path::new(&file_meta.path))?;

        // 2. Fragment Text
        let chunks = self.fragment_text(&content_data.text);

        // 3. Generate Embeddings and Save
        for chunk in chunks {
            let vector = self
                .ollama
                .generate_embeddings(&self.config.embedding_model, &chunk.text)
                .await?;

            let fragment = Fragment {
                id: None,
                file_id: file_meta.id.expect("File must have an ID before indexing"),
                content: chunk.text,
                vector,
                page: chunk.metadata.get("page").and_then(|v| v.parse().ok()),
                section: chunk.metadata.get("section").cloned(),
                last_modified: file_meta.last_modified.clone(),
            };

            if let Err(e) = self.db.insert_fragment(&fragment) {
                log::error!("Failed to insert fragment for {:?}: {}", file_meta.path, e);
                // Continue with other chunks despite single failure
            }
        }

        // Update status to indexed
        let mut updated_meta = file_meta.clone();
        updated_meta.status = "indexed".to_string();
        self.db.insert_or_update_file(&updated_meta)?;

        log::info!("Successfully indexed: {:?}", file_meta.path);
        Ok(())
    }

    fn fragment_text(&self, text: &str) -> Vec<crate::fragmentation::Chunk> {
        let settings = &self.config.indexing_settings;
        fragment_text(
            text,
            FragmentationStrategy::RecursiveCharacter(
                settings.separators.clone(),
                settings.chunk_size,
                settings.chunk_overlap,
            ),
            settings.chunk_overlap,
            std::collections::HashMap::new(),
        )
    }
}
