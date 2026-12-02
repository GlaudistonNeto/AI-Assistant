use ai_assistant_lib::ollama::{OllamaClient, check_ollama_status, OllamaProvider, MockOllamaProvider};

#[tokio::test]
async fn test_ollama_client_initialization() {
    let url = "http://localhost:11434";
    let model = "llama3";
    let client = OllamaClient::new(url, model);
    
    assert_eq!(client.url, url);
    assert_eq!(client.model, model);
}

#[tokio::test]
async fn test_check_ollama_status_fail_on_invalid_url() {
    // Using a port that is likely not in use to test failure
    let url = "http://localhost:12345"; 
    let status = check_ollama_status(url).await;
    assert!(!status, "Should return false for an unreachable Ollama server");
}

#[tokio::test]
async fn test_mock_ollama_provider() {
    let mock = MockOllamaProvider;
    assert!(mock.check_status("http://localhost:11434").await);
    let embeddings = mock.generate_embeddings("llama3", "test text").await.unwrap();
    assert_eq!(embeddings, vec![0.1, 0.2, 0.3]);
}

#[tokio::test]
async fn test_generate_embeddings_error_handling() {
    // Testing behavior when the URL is unreachable
    let url = "http://localhost:9999"; // Non-existent port
    let model = "llama3";
    let text = "test content";
    let result = ai_assistant_lib::ollama::generate_embeddings(url, model, text).await;
    assert!(result.is_err(), "Should return an error for unreachable server");
}

