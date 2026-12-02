use anyhow::{anyhow, Result};
use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;
use async_trait::async_trait;

fn client_for_url(url: &str) -> Result<Ollama> {
    let parsed = url::Url::parse(url)?;
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow!("Ollama URL must include a host"))?;
    let port = parsed.port().unwrap_or(11434);
    Ok(Ollama::new(format!("{}://{}", parsed.scheme(), host), port))
}

#[async_trait]
pub trait OllamaProvider: Send + Sync {
    async fn check_status(&self, url: &str) -> bool;
    async fn generate_embeddings(&self, model: &str, text: &str) -> Result<Vec<f32>>;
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
    async fn check_status(&self, url: &str) -> bool {
        let Ok(client) = client_for_url(url) else {
            return false;
        };
        let request = GenerationRequest::new(self.model.clone(), "hello".to_string());
        match client.generate(request).await {
            Ok(_) => true,
            Err(_) => false,
        }
    }

    async fn generate_embeddings(&self, model: &str, text: &str) -> Result<Vec<f32>> {
        let client = client_for_url(&self.url)?;
        let res = client.generate_embeddings(model.to_string(), text.to_string(), None).await?;
        Ok(res.embeddings.into_iter().map(|x| x as f32).collect())
    }
}

pub struct MockOllamaProvider;

#[async_trait]
impl OllamaProvider for MockOllamaProvider {
    async fn check_status(&self, _url: &str) -> bool {
        true
    }

    async fn generate_embeddings(&self, _model: &str, _text: &str) -> Result<Vec<f32>> {
        Ok(vec![0.1, 0.2, 0.3])
    }
}

pub async fn check_ollama_status(url: &str) -> bool {
    let client = OllamaClient::new(url, "llama3");
    client.check_status(url).await
}

pub async fn generate_embeddings(url: &str, model: &str, text: &str) -> Result<Vec<f32>> {
    let client = OllamaClient::new(url, model);
    client.generate_embeddings(model, text).await
}
