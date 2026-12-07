use crate::models::SearchResult;
use walkdir::WalkDir;

pub fn search_by_name(folders: &[std::path::PathBuf], query: &str) -> Vec<SearchResult> {
    let mut results = Vec::new();
    for folder in folders {
        for entry in WalkDir::new(folder).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() {
                let file_name = path.file_name().unwrap().to_string_lossy();
                if file_name.to_lowercase().contains(&query.to_lowercase()) {
                    results.push(SearchResult {
                        name: file_name.into_owned(),
                        path: path.to_string_lossy().into_owned(),
                        folder: folder.to_string_lossy().into_owned(),
                        snippet: None,
                        source: "Metadata".to_string(),
                        metadata: None,
                    });
                }
            }
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_search_by_name_basic() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test_file_123.txt");
        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "content").unwrap();

        let folders = vec![dir.path().to_path_buf()];
        let results = search_by_name(&folders, "test_file");

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "test_file_123.txt");
    }

    #[test]
    fn test_search_by_name_case_insensitive() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("TEST_FILE_ABC.txt");
        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "content").unwrap();

        let folders = vec![dir.path().to_path_buf()];
        let results = search_by_name(&folders, "test_file");

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "TEST_FILE_ABC.txt");
    }
}
