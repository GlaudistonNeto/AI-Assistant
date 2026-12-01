use ai_assistant::db::Database;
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
}
