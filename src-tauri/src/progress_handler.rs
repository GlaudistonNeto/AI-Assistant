use crate::scanner::ProgressUpdate;
use tokio::sync::mpsc;

pub async fn handle_progress(mut rx: mpsc::Receiver<ProgressUpdate>) {
    while let Some(update) = rx.recv().await {
        println!(
            "Progress: {} files processed. Current path: {}",
            update.files_processed, update.current_path
        );
        // In a real Tauri app, we would emit an event here:
        // window.emit("progress-update", update).unwrap();
    }
}
