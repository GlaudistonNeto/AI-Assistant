pub struct Chunk {
    pub id: String,
    pub text: String,
    pub metadata: std::collections::HashMap<String, String>,
}

pub fn fragment_text(text: &str, chunk_size: usize, overlap: usize) -> Vec<Chunk> {
    if chunk_size <= overlap {
        return Vec::new();
    }
    let mut chunks = Vec::new();
    let mut current_pos = 0;
    let text_len = text.len();

    while current_pos < text_len {
        let end_pos = (current_pos + chunk_size).min(text_len);
        let chunk_text = &text[current_pos..end_pos];
        
        chunks.push(Chunk {
            id: uuid::Uuid::new_v4().to_string(),
            text: chunk_text.to_string(),
            metadata: std::collections::HashMap::new(),
        });

        if end_pos == text_len {
            break;
        }
        current_pos += chunk_size - overlap;
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fragment_text_basic() {
        let text = "Rust é uma linguagem de programação de sistemas focada em segurança e performance.";
        let chunks = fragment_text(text, 20, 5);
        assert!(!chunks.is_empty());
        for chunk in chunks {
            assert!(chunk.text.len() <= 20);
        }
    }

    #[test]
    fn test_fragment_text_overlap() {
        let text = "ABCDEFGHIJ KLMNOPQRST";
        let chunks = fragment_text(text, 10, 5);
        assert_eq!(chunks.len(), 4);
    }

}
