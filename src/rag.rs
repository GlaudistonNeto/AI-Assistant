use crate::fragmentation::{fragment_text, FragmentationStrategy};
use crate::ollama::{OllamaProvider, MockOllamaProvider};
use crate::retrieval::{retrieve, RetrievalResult};
use std::collections::HashMap;
use std::sync::Arc;

pub struct RagPipeline {
    pub ollama_url: String,
    pub embedding_model: String,
    pub provider: Arc<dyn OllamaProvider>,
}

impl RagPipeline {
    pub fn new(ollama_url: String, embedding_model: String, provider: Arc<dyn OllamaProvider>) -> Self {
        Self {
            ollama_url,
            embedding_model,
            provider,
        }
    }

    pub async fn run_pipeline(&self, raw_text: &str, metadata: HashMap<String, String>, top_k: usize) -> anyhow::Result<Vec<RetrievalResult>> {
        // 1. Fragmentar o texto
        let chunks = fragment_text(raw_text, FragmentationStrategy::RecursiveCharacter(
            vec!["\n\n".to_string(), "\n".to_string(), ". ".to_string(), " ".to_string()],
            500,
            50
        ), 50, metadata);
        
        // 2. Gerar embeddings para os chunks
        let mut chunk_embeddings = Vec::new();
        for chunk in &chunks {
            let embedding = self.provider.generate_embeddings(&self.embedding_model, &chunk.text).await?;
            chunk_embeddings.push((chunk.id.clone(), embedding));
        }

        // 3. Gerar embedding para a consulta (simulada aqui pelo próprio texto ou uma query)
        // Em um cenário real, a 'query' viria do usuário.
        let query_embedding = self.provider.generate_embeddings(&self.embedding_model, raw_text).await?;

        // 4. Recuperar os chunks mais relevantes
        let results = retrieve(&query_embedding, &chunk_embeddings, top_k);

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_run_pipeline_success() {
        let provider = Arc::new(MockOllamaProvider);
        let pipeline = RagPipeline::new("http://localhost:11434".to_string(), "llama3".to_string(), provider);
        let raw_text = "This is a test text for the RAG pipeline.";
        let mut metadata = HashMap::new();
        metadata.insert("source".to_string(), "test_file.txt".to_string());

        let results = pipeline.run_pipeline(raw_text, metadata, 5).await;
        assert!(results.is_ok());
        assert_eq!(results.unwrap().len(), 1);
    }
}
