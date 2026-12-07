use anyhow::{anyhow, Result};
use async_trait::async_trait;
use ollama_rs::Ollama;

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
    async fn generate_completion(&self, model: &str, prompt: &str) -> Result<String>;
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
        let request = ollama_rs::generation::completion::request::GenerationRequest::new(
            self.model.clone(),
            "hello".to_string(),
        );
        match client.generate(request).await {
            Ok(_) => true,
            Err(_) => false,
        }
    }

    async fn generate_embeddings(&self, model: &str, text: &str) -> Result<Vec<f32>> {
        log::info!(
            "Generating embeddings for model: {} with text: {}",
            model,
            text
        );
        let client = client_for_url(&self.url)?;
        let res = client
            .generate_embeddings(model.to_string(), text.to_string(), None)
            .await?;
        Ok(res.embeddings.into_iter().map(|x| x as f32).collect())
    }

    async fn generate_completion(&self, model: &str, prompt: &str) -> Result<String> {
        let client = client_for_url(&self.url)?;
        let request = ollama_rs::generation::completion::request::GenerationRequest::new(
            model.to_string(),
            prompt.to_string(),
        );
        let res = client.generate(request).await?;
        Ok(res.response)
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

    async fn generate_completion(&self, _model: &str, _prompt: &str) -> Result<String> {
        Ok("Mock response".to_string())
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
