use crate::fragmentation::fragment_text;
use crate::ollama::generate_embeddings;
use crate::retrieval::{retrieve, RetrievalResult};

pub struct RagPipeline {
    pub ollama_url: String,
    pub embedding_model: String,
}

impl RagPipeline {
    pub fn new(ollama_url: String, embedding_model: String) -> Self {
        Self {
            ollama_url,
            embedding_model,
        }
    }

    pub async fn run_pipeline(&self, text: &str, top_k: usize) -> anyhow::Result<Vec<RetrievalResult>> {
        // 1. Fragmentar o texto
        let chunks = fragment_text(text, crate::fragmentation::FragmentationStrategy::RecursiveCharacter(vec!["\n\n".to_string(), "\n".to_string(), ". ".to_string(), " ".to_string()], 500, 50), 50);
        
        // 2. Gerar embeddings para os chunks
        let mut chunk_embeddings = Vec::new();
        for chunk in &chunks {
            let embedding = generate_embeddings(&self.ollama_url, &self.embedding_model, &chunk.text).await?;
            chunk_embeddings.push((chunk.id.clone(), embedding));
        }

        // 3. Gerar embedding para a consulta (simulada aqui pelo próprio texto ou uma query)
        // Em um cenário real, a 'query' viria do usuário.
        let query_embedding = generate_embeddings(&self.ollama_url, &self.embedding_model, text).await?;

        // 4. Recuperar os chunks mais relevantes
        let results = retrieve(&query_embedding, &chunk_embeddings, top_k);

        Ok(results)
    }
}
