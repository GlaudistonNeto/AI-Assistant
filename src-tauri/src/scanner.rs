use std::collections::HashSet;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use anyhow::Result;
use log::{debug, error, warn};
use sha2::{Digest, Sha256};
use tokio::sync::mpsc;
use walkdir::WalkDir;

use crate::db::Database;
use sha2::{Sha256, Digest};
        main

pub struct ProgressUpdate {
    /// Number of files visited so far (not necessarily indexed).
    pub files_processed: usize,
    pub current_path: String,
}

pub struct Scanner {
    pub is_cancelled: Arc<AtomicBool>,
}

impl Default for Scanner {
    fn default() -> Self {
        Self::new()
    }
}

impl Scanner {
    pub fn new() -> Self {
        Self {
            is_cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Streams the file through SHA-256 instead of loading it all into memory.
    pub fn calculate_hash(&self, path: &Path) -> Result<String> {
        let mut file = std::fs::File::open(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        main
        Ok(format!("{:x}", hasher.finalize()))
    }

    /// Stable representation of mtime: whole seconds since the Unix epoch.
    /// (Use as_nanos() instead if same-second edits with identical size matter.)
    fn mtime_string(meta: &std::fs::Metadata) -> String {
        meta.modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs().to_string())
            .unwrap_or_default()
    }

    // NOTE: the walk, hashing and DB calls below are synchronous. If this runs
    // on a shared Tokio runtime, call it from `tokio::task::spawn_blocking`
    // (or a dedicated thread) so it doesn't starve other async tasks.
    pub async fn scan_directory(
        &self,
        db: &Database,
        root: &Path,
        exclusions: &[String],
        max_file_size_mb: u64,
        progress_tx: mpsc::Sender<ProgressUpdate>,
    ) -> Result<Vec<FileMetadata>> {
        let mut results = Vec::new();
        let mut visited_count = 0usize;
        let max_file_size_bytes = max_file_size_mb * 1024 * 1024;
        let mut seen_paths: HashSet<String> = HashSet::new();

        let walker = WalkDir::new(root)
            .into_iter()
            .filter_entry(|e| Self::should_include(e, exclusions));

        let mut seen_paths = std::collections::HashSet::new();

        for entry in walker {
            // Bail out entirely on cancel: a partial scan must not trigger
            // the "removed files" cleanup below.
            if self.is_cancelled.load(Ordering::SeqCst) {
                return Ok(results);
        feat/smart-start
            }

            let e = match entry {
                Ok(e) => e,
                Err(err) => {
                    error!("Error accessing entry: {}", err);
                    continue;
                }
            };

            if !e.file_type().is_file() {
                continue;
            }

            let path = e.path().to_path_buf();
            let path_str = path.to_string_lossy().to_string();

            visited_count += 1;
            // try_send: progress is best-effort and must never block the scan.
            let _ = progress_tx.try_send(ProgressUpdate {
                files_processed: visited_count,
                current_path: path_str.clone(),
            });

            let meta = match e.metadata() {
                Ok(m) => m,
                Err(err) => {
                    if err.io_error().map(|io| io.kind()) == Some(std::io::ErrorKind::PermissionDenied) {
                        warn!("Skipping file {:?} - permission denied", path);
                    } else {
                        warn!("Skipping file {:?} - error: {}", path, err);
                    }
                    continue;
                }
            };

            // Files over the size limit or with unsupported extensions are
            // intentionally NOT added to `seen_paths`, so a previously indexed
            // file that now exceeds the limit is removed from the index.
            if meta.len() > max_file_size_bytes {
                debug!("Skipping file {:?} - size {} exceeds limit", path, meta.len());
                continue;
            }


            }

            let e = match entry {
                Ok(e) => e,
                Err(err) => {
                    error!("Error accessing entry: {}", err);
                    continue;
                }
            };

            if !e.file_type().is_file() {
                continue;
            }

            let path = e.path().to_path_buf();
            let path_str = path.to_string_lossy().to_string();

            visited_count += 1;
            // try_send: progress is best-effort and must never block the scan.
            let _ = progress_tx.try_send(ProgressUpdate {
                files_processed: visited_count,
                current_path: path_str.clone(),
            });

            let meta = match e.metadata() {
                Ok(m) => m,
                Err(err) => {
                    if err.io_error().map(|io| io.kind()) == Some(std::io::ErrorKind::PermissionDenied) {
                        warn!("Skipping file {:?} - permission denied", path);
                    } else {
                        warn!("Skipping file {:?} - error: {}", path, err);
                    }
                    continue;
                }
            };

            // Files over the size limit or with unsupported extensions are
            // intentionally NOT added to `seen_paths`, so a previously indexed
            // file that now exceeds the limit is removed from the index.
            if meta.len() > max_file_size_bytes {
                debug!("Skipping file {:?} - size {} exceeds limit", path, meta.len());
                continue;
            }

        main
            let ext = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if !Self::is_supported_extension(&ext) {
                debug!("Skipping file {:?} - extension .{} not supported", path, ext);
                continue;
            }

            let existing = match db.get_file_by_path(&path_str) {
                Ok(x) => x,
                Err(err) => {
                    // Keep the file in seen_paths so cleanup doesn't delete it
                    // just because the DB read failed.
                    seen_paths.insert(path_str.clone());
                    error!("Failed to read metadata for {:?}: {}", path_str, err);
                    continue;
                }
            };

            let modified = Self::mtime_string(&meta);

            // Fast path: size and mtime unchanged -> skip hashing entirely.
            if let Some(ex) = &existing {
                if ex.last_modified == modified && ex.size == meta.len() {
                    seen_paths.insert(path_str.clone());
                    results.push(ex.clone());
                    continue;
                }
            }

            let hash = match self.calculate_hash(&path) {
                Ok(h) => h,
                Err(err) => {
                    // Don't store a fake/empty hash; keep any existing record.
                    seen_paths.insert(path_str.clone());
                    error!("Failed to calculate hash for {:?}: {}", path, err);
                    continue;
                }
            };

            seen_paths.insert(path_str.clone());

            match existing {
                Some(mut m) => {
        feat/smart-start
                    let content_changed = m.hash != hash;

                    if content_changed {
                        // Content changed: drop stale fragments and re-index.
                        if let Some(id) = m.id {
                            if let Err(err) = db.delete_fragments_by_file_id(id) {
                                error!("Failed to delete fragments for {:?}: {}", path_str, err);
       
                    if m.hash != hash {
                        // Content changed: drop stale fragments and re-index.
                        if let Some(id) = m.id {
                            let _ = db.delete_fragments_by_file_id(id);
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
                                            if existing_meta.hash != hash || existing_meta.last_modified != meta.modified().ok().map(|t| format!("{:?}", t)).unwrap_or_default() {
                                                // File modified
                                                if let Some(id) = existing_meta.id {
                                                    let _ = db.delete_fragments_by_file_id(id);
                                                }
                                                
                                                let mut updated_meta = existing_meta;
                                                updated_meta.hash = hash;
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
                                                hash,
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
        main
                            }
        origin/main
                        }
                        m.status = "pending_indexing".to_string();
                    }
                    m.hash = hash;
                    m.size = meta.len();
                    m.last_modified = modified;

                    match db.insert_or_update_file(&m) {
                        Ok(_) => results.push(m),
                        Err(err) => error!("Failed to update metadata for {:?}: {}", path_str, err),
                    }
                }
                None => {
                    let m = FileMetadata {
                        id: None,
                        path: path_str.clone(),
                        name: path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                        size: meta.len(),
                        extension: ext,
                        permissions: format!("{:?}", meta.permissions()),
                        owner: Self::get_owner(&path),
                        last_modified: modified,
                        hash,
                        status: "pending_indexing".to_string(),
                        is_supported: true,
                    };

                    match db.insert_or_update_file(&m) {
                        Ok(_) => results.push(m),
                        Err(err) => error!("Failed to save metadata for {:?}: {}", path_str, err),
                    }
                }
            }
        }

        feat/smart-start
        // Handle removed files, scoped to this root only. Path::starts_with
        // compares whole path components, so "/a/docs2" is not under "/a/docs".
        // delete_file also removes the file's fragments.
        for meta in db.get_all_files().unwrap_or_default() {
            if Path::new(&meta.path).starts_with(root) && !seen_paths.contains(&meta.path) {
                if let Some(id) = meta.id {
       
        // Handle removed files, scoped to this root only.
        let root_str = root.to_string_lossy().to_string();
        for meta in db.get_all_files().unwrap_or_default() {
            if meta.path.starts_with(&root_str) && !seen_paths.contains(&meta.path) {
                if let Some(id) = meta.id {
                    let _ = db.delete_fragments_by_file_id(id);
                    let _ = db.delete_file(id);
                }
            }
        }

        // Handle removed files, scoped to this root only. Path::starts_with
        // compares whole path components, so "/a/docs2" is not under "/a/docs".
        // delete_file also removes the file's fragments.
        for meta in db.get_all_files().unwrap_or_default() {
            if Path::new(&meta.path).starts_with(root) && !seen_paths.contains(&meta.path) {
                if let Some(id) = meta.id {
        main
                    if let Err(err) = db.delete_file(id) {
                        error!("Failed to remove {:?} from the index: {}", meta.path, err);
                    }
                }
            }
        }

        Ok(results)
    }

    /// Matches exclusions against the entry's own name (exact match), not as a
    /// substring of the full path. The walk root is never excluded.
    fn should_include(entry: &walkdir::DirEntry, exclusions: &[String]) -> bool {
        if entry.depth() == 0 {
            return true;
        }
        let name = entry.file_name().to_string_lossy();
        !exclusions.iter().any(|ex| name == ex.as_str())
    }

    fn is_supported_extension(extension: &str) -> bool {
        matches!(
            extension.to_lowercase().as_str(),
            "pdf" | "docx" | "txt" | "md" | "json" | "csv"
        )
        feat/smart-start

    }
    fn is_supported_extension(extension: String) -> bool {
        match extension.to_lowercase().as_str() {
            "pdf" | "docx" | "txt" | "md" | "json" | "csv" => true,
            _ => false,
        }
        main
    }

    fn get_owner(path: &Path) -> Option<String> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            std::fs::metadata(path).ok().map(|m| m.uid().to_string())
        }

        #[cfg(not(unix))]
        {
            let _ = path;
            None
        }
    }
}
        origin/main

    #[cfg(unix)]
    fn get_owner(path: &Path) -> Option<String> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).ok().map(|m| m.uid().to_string())
    }

        feat/smart-start
       
    #[cfg(not(unix))]
    fn get_owner(_path: &Path) -> Option<String> {
        None
    }
}

        main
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
        fs::create_dir_all(root.join(".github")).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        File::create(root.join("docs/readme.txt")).unwrap();

        let exclusions = vec![".git".to_string(), "node_modules".to_string()];
        let entries: Vec<_> = WalkDir::new(root)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .collect();

        let git_dir = entries.iter().find(|e| e.file_name() == ".git").unwrap();
        let github_dir = entries.iter().find(|e| e.file_name() == ".github").unwrap();
        let readme = entries.iter().find(|e| e.file_name() == "readme.txt").unwrap();
        let walk_root = entries.iter().find(|e| e.depth() == 0).unwrap();
        feat/smart-start


        assert!(!Scanner::should_include(git_dir, &exclusions));
        assert!(Scanner::should_include(github_dir, &exclusions)); // no substring false positive
        assert!(Scanner::should_include(readme, &exclusions));
        assert!(Scanner::should_include(walk_root, &exclusions));
    }
        main

        assert!(!Scanner::should_include(git_dir, &exclusions));
        assert!(Scanner::should_include(github_dir, &exclusions)); // no substring false positive
        assert!(Scanner::should_include(readme, &exclusions));
        assert!(Scanner::should_include(walk_root, &exclusions));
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
        let results = scanner
            .scan_directory(&db, root, &exclusions, 50, tx)
            .await
            .unwrap();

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

    #[tokio::test]
    async fn test_scan_directory_removes_deleted_files() {
        let tmp_dir = TempDir::new().unwrap();
        let root = tmp_dir.path();

        feat/smart-start
        let file1_path = root.join("file1.txt");
        File::create(&file1_path).unwrap();


        // File that will be "deleted"
        let file1_path = root.join("file1.txt");
        File::create(&file1_path).unwrap();

        // File that remains
        main
        let file2_path = root.join("file2.txt");
        File::create(&file2_path).unwrap();

        let db = Database::new(":memory:").unwrap();
        let scanner = Scanner::new();
        let (tx, _rx) = mpsc::channel(100);

        feat/smart-start

        // Initial scan
        main
        let _ = scanner
            .scan_directory(&db, root, &[], 50, tx.clone())
            .await
            .unwrap();

        feat/smart-start
        fs::remove_file(&file1_path).unwrap();


        // Delete file1
        fs::remove_file(&file1_path).unwrap();

        // Scan again
        main
        let results = scanner.scan_directory(&db, root, &[], 50, tx).await.unwrap();

        let all_files = db.get_all_files().unwrap();
        assert!(all_files
            .iter()
            .all(|f| f.path != file1_path.to_string_lossy().to_string()));
        assert!(all_files
            .iter()
            .any(|f| f.path == file2_path.to_string_lossy().to_string()));

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].path, file2_path.to_string_lossy().to_string());
    }

    #[tokio::test]
    async fn test_cancelled_scan_does_not_delete_records() {
        let tmp_dir = TempDir::new().unwrap();
        let root = tmp_dir.path();
        File::create(root.join("file1.txt")).unwrap();

        let db = Database::new(":memory:").unwrap();
        let scanner = Scanner::new();
        let (tx, _rx) = mpsc::channel(100);

        scanner
            .scan_directory(&db, root, &[], 50, tx.clone())
            .await
            .unwrap();
        assert_eq!(db.get_all_files().unwrap().len(), 1);

        scanner.is_cancelled.store(true, Ordering::SeqCst);
        scanner.scan_directory(&db, root, &[], 50, tx).await.unwrap();

        // A cancelled scan must leave existing records untouched.
        assert_eq!(db.get_all_files().unwrap().len(), 1);
    }
}