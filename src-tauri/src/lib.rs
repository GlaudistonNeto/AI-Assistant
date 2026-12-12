use std::fs;

pub mod agent;
pub mod config;
pub mod db;
pub mod errors;
pub mod extractor;
pub mod fragmentation;
pub mod indexer;
pub mod metrics;
pub mod models;
pub mod ollama;
pub mod progress_handler;
pub mod rag;
pub mod retrieval;
pub mod scanner;
pub mod scheduler;
pub mod memory;

pub fn ensure_app_data_dir(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    if !path.exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}

pub fn ensure_app_data_dir(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    if !path.exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}

pub mod mcp;

#[cfg(feature = "desktop")]
pub mod desktop;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_screenshots::init())
        .setup(desktop::initialize)
        .invoke_handler(tauri::generate_handler![
            desktop::get_index_folders,
            desktop::add_index_folder,
            desktop::remove_index_folder,
            desktop::search_files,
            desktop::write_file,
            desktop::read_file,
            desktop::undo_last_operation,
            desktop::start_goal,
            desktop::get_timeline,
            desktop::handle_approval
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}