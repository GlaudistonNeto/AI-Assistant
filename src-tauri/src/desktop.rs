use std::fs;
use crate::mcp::agent::{AgentLoop, TimelineStep, AgentTask};
use crate::config::{add_index_folder as add_folder, load_config_from, save_config_to};
use crate::db::Database;
use crate::memory::{MemoryManager, WorkspaceInstructions};
use crate::models::{AppConfig, SearchResult, McpServerConfig};
use crate::ollama::OllamaClient;
use crate::rag::RagPipeline;
use crate::scheduler::Scheduler;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tauri::{Manager, State};

pub struct AppState {


    pub config_path: PathBuf,
    pub config: RwLock<AppConfig>,
    pub agent_loop: tokio::sync::Mutex<Option<AgentLoop>>,
    pub discovery_registry: Arc<tokio::sync::RwLock<DiscoveryRegistry>>,
    pub file_manager: Arc<crate::mcp::file_tools::FileToolManager>,
}

pub fn initialize(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app.handle().clone();
    let config_path = app.path().app_data_dir()?.join("config.json");
    let config = load_config_from(&config_path)?;

    let db_path = app.path().app_data_dir()?.join("ai-assistant.db");
    let database = Database::new(db_path.to_string_lossy().as_ref())
        .map_err(|error| format!("Could not initialize agent database: {error}"))?;
    let provider = Arc::new(OllamaClient::new(
        &config.ollama_url,
        &config.embedding_model,
    ));
    let computer_control =
        Arc::new(crate::mcp::computer_control::ComputerControl::new(app_handle));
    let pipeline = Arc::new(RagPipeline::new(
        config.ollama_url.clone(),
        config.embedding_model.clone(),
        provider.clone(),
        database,
    ));

    // Initialize McpClient. For now, we use a default one or one from config.
    let mcp_client = Arc::new(tokio::sync::Mutex::new(crate::mcp::types::McpClient::new(
        "default",
        McpServerConfig::default(),
    )));

    let agent_loop = AgentLoop::new(
        mcp_client.clone(),
        Arc::new(crate::mcp::file_tools::FileToolManager::new(&config)),
        config.clone(),
        Vec::new(),
        MemoryManager::new(app.path().app_data_dir()?),
        WorkspaceInstructions::load_from_files(Vec::new())
            .map_err(|error| format!("Could not load workspace instructions: {error}"))?,
        Scheduler::new(),
        computer_control.clone(),
        provider,
    );

    let discovery_registry = Arc::new(tokio::sync::RwLock::new(DiscoveryRegistry::new(None)));

    app.manage(AppState {
        config_path,
        config: RwLock::new(config.clone()),
        agent_loop: tokio::sync::Mutex::new(Some(agent_loop)),
        discovery_registry,
        file_manager: Arc::new(crate::mcp::file_tools::FileToolManager::new(&config)),
    });


    Ok(())
}

    Ok(())
}

#[tauri::command]
pub async fn get_timeline(state: State<'_, AppState>) -> Result<Vec<TimelineStep>, String> {
    let agent_loop_lock = state
        .agent_loop
        .lock()
        .await;
    if let Some(agent_loop) = agent_loop_lock.as_ref() {

        Ok(agent_loop.timeline.clone())
    } else {
        Err("Agent loop not initialized".to_string())
    }
}

#[tauri::command]
pub fn get_index_folders(state: State<'_, AppState>) -> Result<Vec<String>, String> {




    let config = state
        .config
        .read()
        .map_err(|error| format!("Could not read app configuration: {error}"))?;

#[tauri::command]
pub async fn get_timeline(state: State<'_, AppState>) -> Result<Vec<TimelineStep>, String> {
    let agent_loop_lock = state.agent_loop.lock().await;
    if let Some(agent_loop) = agent_loop_lock.as_ref() {
        Ok(agent_loop.timeline.clone())
    } else {
        Err("Agent loop not initialized".to_string())
    }
}

#[tauri::command]
pub fn get_index_folders(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let config = state
        .config
        .read()
        .map_err(|error| format!("Could not read app configuration: {error}"))?;
    Ok(config
        .index_folders
        .iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
pub fn add_index_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {

    let folder = PathBuf::from(path)
        .canonicalize()
        .map_err(|error| format!("Could not open the selected folder: {error}"))?;
    if !folder.is_dir() {
        return Err("The selected path is not a folder.".to_string());
    }

    let mut config = state
        .config
        .write()
        .map_err(|error| format!("Could not update app configuration: {error}"))?;
    let mut updated_config = config.clone();
    add_folder(&mut updated_config, folder);
    save_config_to(&state.config_path, &updated_config)
        .map_err(|error| format!("Could not save app configuration: {error}"))?;
    *config = updated_config;

    Ok(config
        .index_folders
        .iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
pub fn remove_index_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {



    let mut config = state
        .config
        .write()
        .map_err(|error| format!("Could not update app configuration: {error}"))?;
    let mut updated_config = config.clone();
    updated_config
        .index_folders
        .retain(|folder| folder.to_string_lossy() != path);
    save_config_to(&state.config_path, &updated_config)
        .map_err(|error| format!("Could not save app configuration: {error}"))?;
    *config = updated_config;

    Ok(config
        .index_folders
        .iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
pub async fn search_files(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<SearchResult>, String> {

    let query = query.trim().to_string();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let folders = state
        .config
        .read()
        .map_err(|error| format!("Could not read app configuration: {error}"))?
        .index_folders
        .clone();

    let mut results = Vec::new();
    for folder in folders {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                if name.to_lowercase().contains(&query) {
                    results.push(SearchResult {
                        path: path.to_string_lossy().into_owned(),
                        name: name.to_string(),
                        folder: folder.to_string_lossy().into_owned(),
                        snippet: None,
                        source: "filesystem".to_string(),
                        metadata: None,
                    });
                }
            }
        }
    }
    Ok(results)
}

#[tauri::command]
pub fn write_file(
    path: String,
    content: String,
    state: State<'_, AppState>,
) -> Result<String, String> {

    let file_manager = crate::mcp::file_tools::FileToolManager::new(
        &*state.config.read().map_err(|e| e.to_string())?,
    );

    match file_manager.write_file(std::path::Path::new(&path), content.as_bytes()) {
        Ok(_) => Ok("File written successfully".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn read_file(
    path: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let file_manager = state.file_manager.clone();

    match file_manager.read_file(std::path::Path::new(&path)) {
        Ok(content) => Ok(String::from_utf8_lossy(&content).to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn undo_last_operation(state: State<'_, AppState>) -> Result<String, String> {
    let file_manager = state.file_manager.clone();

    match file_manager.undo() {
        Ok(_) => Ok("Operation undone successfully".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub async fn start_goal(goal: String, state: State<'_, AppState>) -> Result<String, String> {
    let agent_loop_lock = state.agent_loop.lock().await;

    if let Some(agent_loop) = agent_loop_lock.as_ref() {
        let result = agent_loop
            .run(AgentTask {
                goal: goal.clone(),
                context: None,
            })
            .await;

        match result {
            Ok(res) => Ok(res),
            Err(e) => Err(e.to_string()),
        }
    } else {
        Err("Agent loop not initialized".to_string())
    }
}

#[tauri::command]
pub async fn handle_approval(
    action: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let agent_loop_lock = state.agent_loop.lock().await;

    if let Some(_agent_loop) = agent_loop_lock.as_ref() {
        // Simplified implementation — in a real app you'd resume agent execution here.
        Ok(format!("Approval received: {}", action))
    } else {
        Err("Agent loop not initialized".to_string())
    }
}
