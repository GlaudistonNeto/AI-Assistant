use ai_assistant_lib::fragmentation::{fragment_text, FragmentationStrategy};
use std::collections::HashMap;

#[tokio::test]
async fn test_fragmentation_fixed_size_overlap() {
    let text = "The quick brown fox jumps over the lazy dog. A very long sentence to test the chunking logic of the system.";
    let metadata = HashMap::new();
    let chunk_size = 20;
    let overlap = 5;
    
    let strategy = FragmentationStrategy::FixedSize(chunk_size);
    let chunks = fragment_text(text, strategy, overlap, metadata);
    
    assert!(!chunks.is_empty());
    // Check if the first chunk is roughly the expected size
    assert!(chunks[0].text.len() <= chunk_size);
    // Check if there's overlap logic (first chunk end, second chunk start)
    // This is a bit complex to test exactly without precise indices but we check quantity
    assert!(chunks.len() > 1);
}

#[tokio::test]
async fn test_fragmentation_recursive_character() {
    let text = "Hello world, this is a test. New paragraph here.\nNext line.\n";
    let metadata = HashMap::new();
    let separators = vec!["\n".to_string(), ". ".to_string()];
    let chunk_size = 30;
    let min_chunk_size = 5;

    let strategy = FragmentationStrategy::RecursiveCharacter(separators, chunk_size, min_chunk_size);
    let chunks = fragment_text(text, strategy, 0, metadata);
    
    assert!(!chunks.is_empty());
    for chunk in chunks {
        assert!(chunk.text.len() <= chunk_size);
    }
}

#[tokio::test]
async fn test_fragmentation_invalid_size() {
    let text = "Short text";
    let metadata = HashMap::new();
    let chunk_size = 2; // Less than overlap
    let overlap = 5;
    
    let strategy = FragmentationStrategy::FixedSize(chunk_size);
    let chunks = fragment_text(text, strategy, overlap, metadata);
    
    assert!(chunks.is_empty());
}
