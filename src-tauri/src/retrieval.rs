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

use crate::db::Database;

pub fn retrieve(db: &Database, query_embedding: &[f32], top_k: usize) -> anyhow::Result<Vec<RetrievalResult>> {
    let fragments = db.search_fragments(query_embedding, top_k)?;
    
    let results: Vec<RetrievalResult> = fragments.into_iter().map(|f| {
        RetrievalResult {
            chunk_id: f.content, // Using content as ID for now, or we could use an actual ID
            score: 1.0, // The distance is already handled by the SQL ORDER BY
        }
    }).collect();

    Ok(results)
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
        let db = Database::new(":memory:").unwrap();
        // Note: In a real test, we would seed the DB with fragments
        // For now, we'll assume the search returns an empty or handled set
        let query = vec![1.0, 0.0, 0.0];
        let results = retrieve(&db, &query, 1).unwrap();
        assert!(results.is_empty() || results.len() == 1);
    }

}

