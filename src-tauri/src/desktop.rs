use std::fs;
use std::path::Path;
use crate::agent::{AgentLoop, AgentState, TimelineStep};
use crate::config::{add_index_folder as add_folder, load_config_from, save_config_to};
use crate::db::Database;
use crate::memory::{MemoryManager, WorkspaceInstructions};
use crate::metrics::{init_metrics, METRICS};
use crate::models::{AppConfig, SearchResult};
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
    pub computer_control: Arc<crate::mcp::computer_control::ComputerControl>,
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
    let computer_control = Arc::new(crate::mcp::computer_control::ComputerControl::new(app_handle));
    let pipeline = Arc::new(RagPipeline::new(
        config.ollama_url.clone(),
        config.embedding_model.clone(),
        provider,
        database,
    ));
    let agent_loop = AgentLoop::new(
        pipeline,
        Vec::new(),
        config.agent_settings.max_steps,
        MemoryManager::new(app.path().app_data_dir()?),
        WorkspaceInstructions::load_from_files(Vec::new())
            .map_err(|error| format!("Could not load workspace instructions: {error}"))?,
        Scheduler::new(),
        computer_control.clone(),
        "".to_string(),
        OllamaClient::new(&config.ollama_url, &config.embedding_model),
    );
    app.manage(AppState {
        config_path,
        config: RwLock::new(config),
        agent_loop: tokio::sync::Mutex::new(Some(agent_loop)),
        computer_control: computer_control,
    });


    Ok(())
}

fn ensure_app_data_dir(path: &Path) -> std::io::Result<()> {
    fs::create_dir_all(path)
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
    let agent_loop_lock = state.agent_loop.lock().await.map_err(|_| "Failed to lock agent_loop".to_string())?;
    if let Some(agent_loop) = agent_loop_lock.as_ref() {
        Ok(agent_loop.timeline.clone())
    } else {
        Err("Agent loop not initialized".to_string())
    }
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
        // Borrow `folder` so it can still be used when building the result.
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
    content: Vec<u8>,
    state: State<'_, AppState>,
) -> Result<String, String> {

    let file_manager = crate::mcp::file_tools::FileToolManager::new(
        &*state.config.read().map_err(|e| e.to_string())?,
    );

    match file_manager.write_file(&PathBuf::from(path), &content) {
        Ok(_) => Ok("File written successfully".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub(super) fn read_file(path: String, state: State<'_, AppState>) -> Result<String, String> {
    let config = state.config.read().map_err(|e| e.to_string())?;
    let file_manager = crate::mcp::file_tools::FileToolManager::new(&config);

    match file_manager.read_file(&PathBuf::from(path)) {
        Ok(content) => Ok(String::from_utf8_lossy(&content).to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub(super) fn undo_last_operation(state: State<'_, AppState>) -> Result<String, String> {
    let config = state.config.read().map_err(|e| e.to_string())?;
    let file_manager = crate::mcp::file_tools::FileToolManager::new(&config);

    match file_manager.undo() {
        Ok(_) => Ok("Undo successful".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub(super) async fn start_goal(goal: String, state: State<'_, AppState>) -> Result<String, String> {
    let goal = goal.trim();
    if goal.is_empty() {
        return Err("A goal is required.".to_string());
    }
}

#[tauri::command]
pub(super) fn read_file(path: String, state: State<'_, AppState>) -> Result<String, String> {
    let config = state.config.read().map_err(|e| e.to_string())?;
    let file_manager = crate::mcp::file_tools::FileToolManager::new(&config);

    match file_manager.read_file(&PathBuf::from(path)) {
        Ok(content) => Ok(String::from_utf8_lossy(&content).to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub(super) fn undo_last_operation(state: State<'_, AppState>) -> Result<String, String> {
    let config = state.config.read().map_err(|e| e.to_string())?;
    let file_manager = crate::mcp::file_tools::FileToolManager::new(&config);

    match file_manager.undo() {
        Ok(_) => Ok("Undo successful".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub(super) async fn start_goal(goal: String, state: State<'_, AppState>) -> Result<String, String> {
    let goal = goal.trim();
    if goal.is_empty() {
        return Err("A goal is required.".to_string());
    }

    let mut agent_loop_opt = state.agent_loop.lock().await;
    if let Some(ref mut agent_loop) = *agent_loop_opt {
        agent_loop.state = AgentState::Executing;
        agent_loop.current_goal = goal.to_string();
        agent_loop.current_step = 0;
        Ok(format!("Started goal: {}", goal))
    } else {
        Err("AgentLoop not initialized".to_string())
    }
}

#[tauri::command]
pub(super) async fn get_timeline(state: State<'_, AppState>) -> Result<Vec<TimelineStep>, String> {
    let agent_loop_opt = state.agent_loop.lock().await;
    if let Some(ref agent_loop) = *agent_loop_opt {
        Ok(agent_loop.timeline.clone())
    } else {
        Err("AgentLoop not initialized".to_string())
    }
}

#[tauri::command]
pub(super) async fn handle_approval(
    approved: bool,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let mut agent_loop_opt = state.agent_loop.lock().await;
    if let Some(ref mut agent_loop) = *agent_loop_opt {
        if approved {
            agent_loop.state = AgentState::Executing;
            Ok("Approved and continuing".to_string())
        } else {
            agent_loop.state = AgentState::Error("Action rejected by user".to_string());
            Ok("Rejected".to_string())
        }
    } else {
        Err("AgentLoop not initialized".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::ensure_app_data_dir;

    #[test]
    fn creates_missing_app_data_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_data_dir = temp_dir.path().join("nested").join("app-data");

        ensure_app_data_dir(&app_data_dir).unwrap();

        assert!(app_data_dir.is_dir());
    }
}
