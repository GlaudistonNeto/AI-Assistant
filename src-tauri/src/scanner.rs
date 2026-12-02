use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use walkdir::WalkDir;
use anyhow::Result;
use log::error;
use tokio::sync::mpsc;
use crate::models::FileMetadata;
use crate::db::Database;
use sha2::{Sha256, Digest};

pub struct ProgressUpdate {
    pub files_processed: usize,
    pub current_path: String,
}

pub struct Scanner {
    pub is_cancelled: Arc<AtomicBool>,
}

impl Scanner {
    pub fn new() -> Self {
        Self {
            is_cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn calculate_hash(&self, path: &std::path::Path) -> Result<String> {
        let bytes = std::fs::read(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(format!("{:x}", hasher.finalize()))
    }

    pub async fn scan_directory(
        &self,
        db: &Database,
        root: &std::path::Path,
        exclusions: &[String],
        max_file_size_mb: u64,
        progress_tx: mpsc::Sender<ProgressUpdate>,
    ) -> Result<Vec<FileMetadata>> {
        let mut results = Vec::new();
        let mut processed_count = 0;
        let max_file_size_bytes = max_file_size_mb * 1024 * 1024;

        let walker = WalkDir::new(root)
            .into_iter()
            .filter_entry(|e| Self::should_include(e, exclusions))
            .into_iter();

        let mut seen_paths = std::collections::HashSet::new();

        for entry in walker {
            if self.is_cancelled.load(Ordering::SeqCst) {
                break;
            }

            match entry {
                Ok(e) => {
                    let path = e.path().to_path_buf();
                    if path.is_file() {
                        processed_count += 1;
                        
                        let _ = progress_tx.send(ProgressUpdate {
                            files_processed: processed_count,
                            current_path: path.to_string_lossy().to_string(),
                        }).await;

                        match e.metadata() {
                            Ok(meta) => {
                                if meta.len() <= max_file_size_bytes {
                                    let ext = path.extension().unwrap_or_default().to_string_lossy().to_string();
                                    if Self::is_supported_extension(ext.clone()) {
                                        let hash = match self.calculate_hash(&path) {
                                            Ok(h) => h,
                                            Err(e) => {
                                                error!("Failed to calculate hash for {:?}: {}", path, e);
                                                "".to_string()
                                            }
                                        };

                                        let current_path_str = path.to_string_lossy().to_string();
                                        seen_paths.insert(current_path_str.clone());

                                        let existing_meta = match db.get_file_by_path(&current_path_str) {
                                            Ok(existing_meta) => existing_meta,
                                            Err(err) => {
                                                error!("Failed to read metadata for {:?}: {}", current_path_str, err);
                                                continue;
                                            }
                                        };

                                        if let Some(existing_meta) = existing_meta {
                                            if existing_meta.hash_text_text != hash || existing_meta.last_modified != meta.modified().ok().map(|t| format!("{:?}", t)).unwrap_or_default() {
                                                // File modified
                                                if let Some(id) = existing_meta.id {
                                                    let _ = db.delete_fragments_by_file_id(id);
                                                }
                                                
                                                let mut updated_meta = existing_meta;
                                                updated_meta.hash_text_text = hash;
                                                updated_meta.last_modified = meta.modified().ok().map(|t| format!("{:?}", t)).unwrap_or_default();
                                                updated_meta.status = "pending_indexing".to_string();
                                                
                                                if let Err(err) = db.insert_or_update_file(&updated_meta) {
                                                    error!("Failed to update metadata for {:?}: {}", current_path_str, err);
                                                } else {
                                                    results.push(updated_meta);
                                                }
                                            } else {
                                                // File already indexed and unchanged
                                                results.push(existing_meta);
                                            }
                                        } else {
                                            // File new
                                            let file_meta = FileMetadata {
                                                id: None,
                                                path: current_path_str.clone(),
                                                name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                                size: meta.len(),
                                                extension: ext,
                                                permissions: format!("{:?}", meta.permissions()),
                                                owner: Self::get_owner(&path),
                                                last_modified: meta.modified().ok().map(|t| format!("{:?}", t)).unwrap_or_default(),
                                                hash_text_text: hash,
                                                status: "pending_indexing".to_string(),
                                                is_supported: true,
                                            };

                                            if let Err(err) = db.insert_or_update_file(&file_meta) {
                                                error!("Failed to save metadata for {:?}: {}", current_path_str, err);
                                            } else {
                                                results.push(file_meta);
                                            }
                                        }
                                    } else {
                                        error!("Skipping file {:?} - extension .{} not supported", path, path.extension().unwrap_or_default().to_string_lossy());
                                    }
                                } else {
                                    error!("Skipping file {:?} - size {} exceeds limit", path, meta.len());
                                }
                            }
                            Err(err) => {
                                if err.io_error().map(|io_err| io_err.kind()) == Some(std::io::ErrorKind::PermissionDenied) {
                                    error!("Skipping file {:?} - Permission denied", path);
                                } else {
                                    error!("Skipping file {:?} - Error: {}", path, err);
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Error accessing entry: {}", e);
                }
            }
        }

        // Handle removed files
        let all_files = db.get_all_files().unwrap_or_default();
        for meta in all_files {
            if !seen_paths.contains(&meta.path) {
                if let Some(id) = meta.id {
                    let _ = db.delete_fragments_by_file_id(id);
                    // Optionally delete from DB too, but for now just cleanup fragments
                }
            }
        }

        Ok(results)
    }

    fn should_include(entry: &walkdir::DirEntry, exclusions: &[String]) -> bool {
        let path = entry.path().to_string_lossy();
        let path_str = path.to_string();
        
        for exclusion in exclusions {
            if path_str.contains(exclusion) {
                return false;
            }
        }
        true
    }

    fn is_supported_extension(extension: String) -> bool {
        match extension.to_lowercase().as_str() {
            "pdf" | "docx" | "txt" | "md" | "json" | "csv" => true,
            _ => false,
        }
    }

    fn get_owner(path: &std::path::Path) -> Option<String> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if let Ok(meta) = std::fs::metadata(path) {
                let uid = meta.uid();
                return Some(uid.to_string());
            }
            None
        }

        #[cfg(windows)]
        {
            None
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_scanner_exclusions() {
        let tmp_dir = TempDir::new().unwrap();
        let root = tmp_dir.path();
        fs::create_dir_all(root.join(".git")).unwrap();
        File::create(root.join(".git/config")).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        File::create(root.join("docs/readme.txt")).unwrap();

        let exclusions = vec![".git".to_string(), "node_modules".to_string()];
        let entries: Vec<_> = WalkDir::new(root)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .collect();
        let excluded = entries.iter().find(|entry| entry.file_name() == "config").unwrap();
        let included = entries.iter().find(|entry| entry.file_name() == "readme.txt").unwrap();

        assert!(!Scanner::should_include(excluded, &exclusions));
        assert!(Scanner::should_include(included, &exclusions));
    }


    #[tokio::test]
    async fn test_scan_directory_respects_exclusions() {
        let tmp_dir = TempDir::new().unwrap();
        let root = tmp_dir.path();
        File::create(root.join("file1.txt")).unwrap();
        fs::create_dir(root.join("node_modules")).unwrap();
        File::create(root.join("node_modules").join("ignored.js")).unwrap();
        fs::create_dir(root.join("subdir")).unwrap();
        File::create(root.join("subdir").join("file2.txt")).unwrap();

        let db = Database::new(":memory:").unwrap();
        let scanner = Scanner::new();
        let exclusions = vec!["node_modules".to_string()];
        let (tx, _rx) = mpsc::channel(100);
        let results = scanner.scan_directory(&db, root, &exclusions, 50, tx).await.unwrap();

        assert_eq!(results.len(), 2);
        assert!(!results.iter().any(|file| file.path.contains("node_modules")));
        assert_eq!(db.get_all_files().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn test_scan_directory_size_limit() {
        let tmp_dir = TempDir::new().unwrap();
        let root = tmp_dir.path();
        File::create(root.join("small.txt")).unwrap();

        let mut big_file = File::create(root.join("big.txt")).unwrap();
        big_file.write_all(&vec![0u8; 10 * 1024 * 1024]).unwrap();

        let db = Database::new(":memory:").unwrap();
        let scanner = Scanner::new();
        let (tx, _rx) = mpsc::channel(100);
        let results = scanner.scan_directory(&db, root, &[], 5, tx).await.unwrap();

        assert_eq!(results.len(), 1);
        assert!(results.iter().any(|file| file.path.contains("small.txt")));
        assert!(!results.iter().any(|file| file.path.contains("big.txt")));
    }
}
