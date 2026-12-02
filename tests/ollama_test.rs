use ai_assistant_lib::ollama::{OllamaClient, check_ollama_status};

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
