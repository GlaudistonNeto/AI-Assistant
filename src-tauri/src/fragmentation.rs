pub struct Chunk {
    pub id: String,
    pub text: String,
    pub metadata: std::collections::HashMap<String, String>,
}

pub enum FragmentationStrategy {
    FixedSize(usize),
    RecursiveCharacter(Vec<String>, usize, usize),
}

pub fn fragment_text(
    text: &str,
    strategy: FragmentationStrategy,
    overlap: usize,
    metadata: std::collections::HashMap<String, String>,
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
                    metadata: metadata.clone(),
                });

                if end_pos == text_len {
                    break;
                }
                current_pos += chunk_size - overlap;
            }
            chunks
        }
        FragmentationStrategy::RecursiveCharacter(separators, chunk_size, min_chunk_size) => {
            recursive_character_split(text, &separators, chunk_size, min_chunk_size)
                .into_iter()
                .map(|chunk_text| Chunk {
                    id: uuid::Uuid::new_v4().to_string(),
                    text: chunk_text,
                    metadata: metadata.clone(),
                })
                .collect()
        }
    }
}

fn recursive_character_split(
    text: &str,
    separators: &[String],
    chunk_size: usize,
    min_chunk_size: usize,
) -> Vec<String> {
    if chunk_size == 0 {
        return Vec::new();
    }

    let mut chunks = Vec::new();
    let mut remaining = text;

    while !remaining.is_empty() {
        if remaining.len() <= chunk_size {
            chunks.push(remaining.to_string());
            break;
        }

        // Try separators in priority order. Keep the chosen separator on the
        // preceding chunk so joining the chunks reproduces the input exactly.
        let split_end = separators.iter().find_map(|separator| {
            if separator.is_empty() {
                return None;
            }

            remaining
                .match_indices(separator)
                .find_map(|(position, matched)| {
                    let end = position + matched.len();
                    (position >= min_chunk_size && end <= chunk_size).then_some(end)
                })
        });

        let end = split_end.unwrap_or_else(|| {
            remaining
                .char_indices()
                .map(|(position, character)| position + character.len_utf8())
                .take_while(|end| *end <= chunk_size)
                .last()
                .unwrap_or_else(|| {
                    remaining
                        .chars()
                        .next()
                        .expect("remaining is not empty")
                        .len_utf8()
                })
        });

        chunks.push(remaining[..end].to_string());
        remaining = &remaining[end..];
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fragment_text_recursive_character_priority() {
        let text = "Paragraph one.\n\nParagraph two.\nParagraph three.\nParagraph four.";
        // Priority: \n\n > \n > . > " "
        let strategy = FragmentationStrategy::RecursiveCharacter(
            vec![
                "\n\n".to_string(),
                "\n".to_string(),
                ". ".to_string(),
                " ".to_string(),
            ],
            20,
            5,
        );
        let metadata = std::collections::HashMap::new();
        let chunks = fragment_text(text, strategy, 0, metadata);

        // Preserve paragraph breaks and keep each paragraph in its own chunk.
        assert_eq!(chunks.len(), 4);
        assert_eq!(
            chunks
                .iter()
                .map(|chunk| chunk.text.as_str())
                .collect::<String>(),
            text
        );
    }

    #[test]
    fn test_fragment_text_recursive_character_fallback() {
        let text = "Averylongwordthatislongerthanthanchunksize";
        let strategy = FragmentationStrategy::RecursiveCharacter(vec![" ".to_string()], 10, 2);
        let metadata = std::collections::HashMap::new();
        let chunks = fragment_text(text, strategy, 0, metadata);

        // 42 ASCII bytes with a 10-byte limit produce four full chunks and a tail.
        assert_eq!(chunks.len(), 5);
        assert_eq!(
            chunks
                .iter()
                .map(|chunk| chunk.text.as_str())
                .collect::<String>(),
            text
        );
        for chunk in chunks {
            assert!(chunk.text.len() <= 10);
        }
    }

    #[test]
    fn test_fragment_text_recursive_character_min_size() {
        let text = "A B C D E F G H I J K L M N O P Q R S T U V W X Y Z";
        // Separator is " ", but if it's too close to the start (less than min_chunk_size 5),
        // it should ignore it and look for others or fallback.
        let strategy = FragmentationStrategy::RecursiveCharacter(vec![" ".to_string()], 10, 5);
        let metadata = std::collections::HashMap::new();
        let chunks = fragment_text(text, strategy, 0, metadata);

        // Because "A " is length 2 ( < 5), it will fall back to chunk_size 10.
        assert!(chunks.len() > 1);
        assert_eq!(
            chunks
                .iter()
                .map(|chunk| chunk.text.as_str())
                .collect::<String>(),
            text
        );
        for chunk in chunks {
            assert!(chunk.text.len() <= 10);
        }
    }

    #[test]
    fn test_fragment_text_overlap_fixed_size() {
        let text = "ABCDEFGHIJ KLMNOPQRST";
        let strategy = FragmentationStrategy::FixedSize(10);
        let metadata = std::collections::HashMap::new();
        let chunks = fragment_text(text, strategy, 5, metadata);
        assert_eq!(chunks.len(), 4);
    }
}
