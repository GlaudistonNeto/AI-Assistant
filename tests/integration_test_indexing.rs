use ai_assistant::db::Database;
use ai_assistant::ollama::OllamaProvider;
use anyhow::Result;
use async_trait::async_trait;
use ai_assistant::scanner::Scanner;
use std::fs::{File};
use std::io::Write;
use tempfile::tempdir;

#[tokio::test]
async fn test_indexing_integration() {
    // Setup
    let dir = tempdir().unwrap();
    let dir_path = dir.path();

    // Create various files
    let test_files = vec![
        ("supported.txt", "This is a supported file content."),
        ("unsupported.exe", "This should be skipped."),
    ];

    for (name, content) in test_files {
        let file_path = dir_path.join(name);
        let mut file = File::create(file_path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
    }

    // Create an oversized file
    let big_file_path = dir_path.join("oversized.txt");
    let mut big_file = File::create(big_file_path).unwrap();
    let big_content = vec![0u8; 60 * 1024 * 1024]; // 60MB
    big_file.write_all(&big_content).unwrap();

    // Initialize DB (in-memory for testing)
    let db = Database::new(":memory:").expect("Failed to create in-memory DB");

    // Run Scanner
    let scanner = Scanner::new();
    let (progress_tx, _) = tokio::sync::mpsc::channel(100);

    let results = scanner.scan_directory(
        &db,
        dir_path,
        &[],
        50, // 50MB limit
        progress_tx
    ).await.expect("Scan failed");

    // Assertions
    // Supported file should be in results
    assert!(results.iter().any(|f| f.name == "supported.txt"));
    
    // Unsupported file should not be in results
    assert!(!results.iter().any(|f| f.name == "unsupported.exe"));
    
    // Oversized file should not be in results
    assert!(!results.iter().any(|f| f.name == "oversized.txt"));

    // Verify database count
    let all_files = db.get_all_files().expect("Failed to fetch files from DB");
    assert_eq!(all_files.len(), 1); // Only supported.txt should have succeeded

    // --- Indexer Test ---
    use ai_assistant::indexer::Indexer;

    struct MockOllamaClient;
    #[async_trait]
    impl OllamaProvider for MockOllamaClient {
        async fn check_status(&self, _url: &str) -> bool {
            true
        }

        async fn generate_embeddings(&self, _url: &str, _model: &str, _text: &str) -> Result<Vec<f32>> {
            Ok(vec![0.1, 0.2, 0.3])
        }
    }

    let mock_ollama = Box::new(MockOllamaClient);
    let indexer = Indexer::new(&db, mock_ollama);

    // We need to ensure the file in the DB has an ID before indexing
    // Since scan_directory inserts the file, we check if it has an ID
    // Note: The current `scan_directory` puts an ID in the DB, but we need to ensure
    // the struct in memory has it or we use the DB's primary key.
    // Since `scan_directory` returns a copy of the metadata without the ID, 
    // we'll fetch the actual metadata from the DB to get the ID.
    let actual_meta = db.get_all_files().expect("Failed to fetch files from DB")
        .into_iter()
        .find(|f| f.name == "supported.txt")
        .expect("File not found in DB");

    indexer.index_file(&actual_meta).await.expect("Indexing failed");

    let fragments = db.get_fragments_by_file_id(actual_meta.id.unwrap()).expect("Failed to fetch fragments");
    assert!(!fragments.is_empty());
    assert_eq!(fragments[0].content, "This is a supported file content.");
    assert_eq!(fragments[0].vector, vec![0.1, 0.2, 0.3]);
}

#[tokio::test]
async fn test_indexing_integration_multiple_folders() {
    // Setup
    let dir1 = tempdir().unwrap();
    let dir1_path = dir1.path();
    let dir2 = tempdir().unwrap();
    let dir2_path = dir2.path();

    // Create files in dir1
    let file1 = dir1_path.join("file1.txt");
    File::create(&file1).unwrap().write_all(b"Content of file 1").unwrap();

    // Create files in dir2
    let file2 = dir2_path.join("file2.txt");
    File::create(&file2).unwrap().write_all(b"Content of file 2").unwrap();

    // Initialize DB (in-memory for testing)
    let db = Database::new(":memory:").expect("Failed to create in-memory DB");

    // Run Scanner for multiple folders
    let scanner = Scanner::new();
    let (progress_tx, _) = tokio::sync::mpsc::channel(100);

    // This mimics the loop in main.rs
    let folders = vec![dir1_path.to_path_buf(), dir2_path.to_path_buf()];
    
    for folder in &folders {
        scanner.scan_directory(
            &db,
            folder,
            &[],
            50, // 50MB limit
            progress_tx.clone()
        ).await.expect("Scan failed");
    }

    // Assertions
    let all_files = db.get_all_files().expect("Failed to fetch files from DB");
    assert_eq!(all_files.len(), 2);
    
    let names: Vec<String> = all_files.iter().map(|f| f.name.clone()).collect();
    assert!(names.contains(&"file2.txt".to_string()));
}

#[tokio::test]
async fn test_scanner_owner_extraction() {
    let dir = tempdir().unwrap();
    let dir_path = dir.path();
    let file_path = dir_path.join("owner_test.txt");
    File::create(&file_path).unwrap().write_all(b"test content").unwrap();

    let db = Database::new(":memory:").expect("Failed to create in-memory DB");
    let scanner = Scanner::new();
    let (progress_tx, _) = tokio::sync::mpsc::channel(100);

    let results = scanner.scan_directory(&db, dir_path, &[], 50, progress_tx).await.expect("Scan failed");
    
    let meta = results.iter().find(|f| f.name == "owner_test.txt").expect("File not found");
    
    // The test will pass if the owner is correctly captured as Some(uid) on Unix 
    // or None on Windows as per the new requirement.
    if cfg!(unix) {
        assert!(meta.owner.is_some(), "Owner should be Some(uid) on Unix");
    } else {
        assert!(meta.owner.is_none(), "Owner should be None on Windows");
    }
}

