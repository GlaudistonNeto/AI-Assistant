use anyhow::Result;
use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;
use async_trait::async_trait;

#[async_trait]
pub trait OllamaProvider: Send + Sync {
    async fn check_status(&self, url: &str) -> bool;
    async fn generate_embeddings(&self, url: &str, model: &str, text: &str) -> Result<Vec<f32>>;
}

pub struct OllamaClient {
    pub url: String,
    pub model: String,
}

impl OllamaClient {
    pub fn new(url: &str, model: &str) -> Self {
        Self {
            url: url.to_string(),
            model: model.to_string(),
        }
    }
}

#[async_trait]
impl OllamaProvider for OllamaClient {
    async fn check_status(&self, _url: &str) -> bool {
        let client = Ollama::default();
        // This is a simplified check for the purpose of this example
        // In a real app, you'd use the URL provided in the config
        let request = GenerationRequest::new("llama3".to_string(), "hello".to_string());
        match client.generate(request).await {
            Ok(_) => true,
            Err(_) => false,
        }
    }

    async fn generate_embeddings(&self, _url: &str, model: &str, text: &str) -> Result<Vec<f32>> {
        let client = Ollama::default();
        let res = client.generate_embeddings(model.to_string(), text.to_string(), None).await?;
        Ok(res.embeddings.into_iter().map(|x| x as f32).collect())
    }
}


pub async fn check_ollama_status(url: &str) -> bool {
    let client = OllamaClient::new(url, "llama3");
    client.check_status(url).await
}

pub async fn generate_embeddings(url: &str, model: &str, text: &str) -> Result<Vec<f32>> {
    let client = OllamaClient::new(url, model);
    client.generate_embeddings(url, model, text).await
}
