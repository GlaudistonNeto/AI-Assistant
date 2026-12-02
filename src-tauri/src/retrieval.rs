pub struct RetrievalResult {
    pub chunk_id: String,
    pub score: f32,
}

pub fn cosine_similarity(vec_a: &[f32], vec_b: &[f32]) -> f32 {
    let dot_product: f32 = vec_a.iter().zip(vec_b.iter()).map(|(a, b)| a * b).sum();
    let norm_a: f32 = vec_a.iter().map(|a| a * a).sum::<f32>().sqrt();
    let norm_b: f32 = vec_b.iter().map(|b| b * b).sum::<f32>().sqrt();
    
    if norm_a == 0.0 || norm_b == 0.0 {
        0.0
    } else {
        dot_product / (norm_a * norm_b)
    }
}

pub fn retrieve(query_embedding: &[f32], chunks: &[(String, Vec<f32>)], top_k: usize) -> Vec<RetrievalResult> {
    let mut results: Vec<RetrievalResult> = chunks.iter()
        .map(|(id, embedding)| {
            RetrievalResult {
                chunk_id: id.clone(),
                score: cosine_similarity(query_embedding, embedding),
            }
        })
        .collect();

    // Sort by score descending
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    
    results.into_iter().take(top_k).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let vec_a = vec![1.0, 2.0, 3.0];
        let vec_b = vec![1.0, 2.0, 3.0];
        assert!((cosine_similarity(&vec_a, &vec_b) - 1.0).abs() < 1e-6);

        let vec_c = vec![-1.0, -2.0, -3.0];
        assert!((cosine_similarity(&vec_a, &vec_c) - (-1.0)).abs() < 1e-6);
    }

    #[test]
    fn test_retrieve() {
        let query = vec![1.0, 0.0, 0.0];
        let chunks = vec![
            ("chunk1".to_string(), vec![1.0, 0.1, 0.0]),
            ("chunk2".to_string(), vec![0.0, 1.0, 0.0]),
        ];
        let results = retrieve(&query, &chunks, 1);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].chunk_id, "chunk1");
    }
}
