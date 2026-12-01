use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;

pub async fn check_ollama_status(_url: &str) -> bool {
    let client = Ollama::default();
    let request = GenerationRequest::new("llama3".to_string(), "hello".to_string());
    match client.generate(request).await {
        Ok(_) => true,
        Err(_) => false,
    }
}

pub async fn generate_embeddings(_url: &str, model: &str, text: &str) -> anyhow::Result<Vec<f32>> {
    let client = Ollama::default();
    let res = client.generate_embeddings(model.to_string(), text.to_string(), None).await?;
    Ok(res.embeddings.into_iter().map(|x| x as f32).collect())
}

