pub struct Chunk {
    pub id: String,
    pub text: String,
    pub metadata: std::collections::HashMap<String, String>,
}

pub enum FragmentationStrategy {
    FixedSize(usize),
    RecursiveCharacter(Vec<char>, usize, usize),
}

pub fn fragment_text(
    text: &str,
    strategy: FragmentationStrategy,
    overlap: usize,
) -> Vec<Chunk> {
    match strategy {
        FragmentationStrategy::FixedSize(chunk_size) => {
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
        FragmentationStrategy::RecursiveCharacter(separators, chunk_size, min_chunk_size) => {
            let mut chunks = Vec::new();
            let mut current_text = text.to_string();

            while !current_text.is_empty() {
                if current_text.len() <= chunk_size {
                    chunks.push(Chunk {
                        id: uuid::Uuid::new_v4().to_string(),
                        text: current_text.clone(),
                        metadata: std::collections::HashMap::new(),
                    });
                    break;
                }

                let mut split_pos = None;
                for &sep in &separators {
                    if let Some(pos) = current_text.find(sep) {
                        if pos >= min_chunk_size && pos < chunk_size {
                            split_pos = Some(pos);
                            break;
                        }
                    }
                }

                if let Some(pos) = split_pos {
                    let part = current_text[..pos].to_string();
                    chunks.push(Chunk {
                        id: uuid::Uuid::new_v4().to_string(),
                        text: part,
                        metadata: std::collections::HashMap::new(),
                    });
                    current_text = current_text[pos..].to_string();
                } else {
                    let part = current_text[..chunk_size].to_string();
                    chunks.push(Chunk {
                        id: uuid::Uuid::new_v4().to_string(),
                        text: part,
                        metadata: std::collections::HashMap::new(),
                    });
                    current_text = current_text[chunk_size..].to_string();
                }
            }
            chunks
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fragment_text_fixed_size() {
        let text = "Rust é uma linguagem de programação de sistemas focada em segurança e performance.";
        let strategy = FragmentationStrategy::FixedSize(20);
        let chunks = fragment_text(text, strategy, 5);
        assert!(!chunks.is_empty());
        for chunk in chunks {
            assert!(chunk.text.len() <= 20);
        }
    }

    #[test]
    fn test_fragment_text_overlap_fixed_size() {
        let text = "ABCDEFGHIJ KLMNOPQRST";
        let strategy = FragmentationStrategy::FixedSize(10);
        let chunks = fragment_text(text, strategy, 5);
        assert_eq!(chunks.len(), 4);
    }
}
