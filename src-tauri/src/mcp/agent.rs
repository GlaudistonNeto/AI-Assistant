use std::sync::Arc;
use anyhow::{Result, anyhow};
use serde::{Serialize, Deserialize};
use crate::mcp::types::McpClient;
use crate::mcp::file_tools::FileToolManager;
use crate::models::AppConfig;
use crate::memory::{MemoryManager, WorkspaceInstructions};
use crate::mcp::integrations::classify_mcp_tool;
use crate::scheduler::Scheduler;
use std::collections::HashSet;


#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentTask {
    pub goal: String,
    pub context: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentPlan {
    pub steps: Vec<AgentStep>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentStep {
    pub description: String,
    pub tool_name: Option<String>,
    pub tool_args: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentState {
    Idle,
    Planning,
    Executing,
    AwaitingApproval,
    Error(String),
    Success,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineStep {
    pub step_index: usize,
    pub description: String,
    pub result: String,
}

pub struct AgentLoop {
    pub client: Arc<tokio::sync::Mutex<McpClient>>,
    pub file_manager: Arc<FileToolManager>,
    pub config: AppConfig,
    pub timeline: Vec<TimelineStep>,
    pub memory_manager: MemoryManager,
    pub workspace_instructions: WorkspaceInstructions,
    pub scheduler: Scheduler,
    pub computer_control: Arc<crate::mcp::computer_control::ComputerControl>,
    pub ollama_client: Arc<crate::ollama::OllamaClient>,
    pub granted_permissions: HashSet<String>,
    pub state: AgentState,
}

impl AgentLoop {
    pub fn new(
        client: Arc<tokio::sync::Mutex<McpClient>>,
        file_manager: Arc<FileToolManager>,
        config: AppConfig,
        timeline: Vec<TimelineStep>,
        memory_manager: MemoryManager,
        workspace_instructions: WorkspaceInstructions,
        scheduler: Scheduler,
        computer_control: Arc<crate::mcp::computer_control::ComputerControl>,
        ollama_client: Arc<crate::ollama::OllamaClient>,
    ) -> Self {
        Self {
            client,
            file_manager,
            config,
            timeline,
            memory_manager,
            workspace_instructions,
            scheduler,
            computer_control,
            ollama_client,
            granted_permissions: HashSet::new(),
            state: AgentState::Idle,
        }
    }

    pub async fn run(&mut self, task: AgentTask) -> Result<String> {
        println!("Starting agent loop for goal: {}", task.goal);

        // Update state to Planning
        self.state = AgentState::Planning;

        // 1. Plan Generation
        let mut plan = self.generate_plan(&task).await?;
        println!("Generated plan: {:?}", plan);

        let mut current_step_idx = 0;
        let mut observations = Vec::new();
        let mut total_iterations = 0;
        let max_iterations = 10; // Example limit

        // 2. Plan Execution
        while current_step_idx < plan.steps.len() {
            total_iterations += 1;
            if total_iterations > max_iterations {
                return Err(anyhow!("Maximum iterations reached"));
            }

            let step = &plan.steps[current_step_idx];
            println!("Executing step {}: {}", current_step_idx + 1, step.description);

            self.state = AgentState::Executing;
            let result = if let Some(tool_name) = &step.tool_name {
            self.execute_tool(tool_name, step.tool_args.clone().unwrap_or(serde_json::Value::Null)).await
            } else {
                Ok("No tool specified".to_string())
            };

            match result {
                Ok(obs) => {
                    observations.push(obs.clone());
                    current_step_idx += 1;
                }
                Err(e) => {
                    if e.to_string().contains("Permission required") {
                        // If permission is required, we stop and wait for user approval.
                        // The state is already set to AwaitingApproval in execute_tool.
                        return Err(e);
                    }
                    println!("Error executing step {}: {}", current_step_idx + 1, e);
                    // 3. Self-Correction / Re-planning
                    let updated_plan = self.replan(&task, &observations, &plan).await?;
                    plan = updated_plan;
                    // Reset step index or try to jump to a corrective step
                    current_step_idx = 0;
                }
            }
        }

        Ok(format!("Task completed successfully. Final observations: {:?}", observations))
    }

    async fn generate_plan(&self, task: &AgentTask) -> Result<AgentPlan> {
        println!("Requesting plan from Ollama for goal: {}", task.goal);
        
        let prompt = format!(
            "You are an AI agent. Based on the goal: '{}', generate a step-by-step plan. 
            Each step should have a description and an optional tool_name and tool_args.
            Return the plan in strictly valid JSON format:
            {{
                \"steps\": [
                    {{ \"description\": \"...\", \"tool_name\": \"...\", \"tool_args\": {{...}} }},
                    ...
                ]
            }}",
            task.goal
        );

        use crate::ollama::OllamaProvider;

        let response = self.ollama_client.generate_completion(
            &self.ollama_client.model,
            &prompt
        ).await?;
        let plan: AgentPlan = serde_json::from_str(&response).map_err(|e| anyhow!("Failed to parse plan from Ollama: {e}"))?;
        Ok(plan)
    }

    async fn execute_tool(&mut self, tool_name: &str, args: serde_json::Value) -> Result<String> {
        // Logic to route to correct tool (MCP or Native)
        if tool_name == "write_file" {
            let path = args["path"].as_str().unwrap_or_default().to_string();
            let content = args["content"].as_str().unwrap_or_default().to_string();
            
            let path_buf = std::path::PathBuf::from(&path);
            self.file_manager.write_file(&path_buf, content.as_bytes())?;
            Ok(format!("Successfully wrote to {}", path))
        } else {            // Check if the tool is high-risk
            let risk = classify_mcp_tool("mcp-server", tool_name);
            if matches!(risk, crate::mcp::integrations::IntegrationRisk::Write | 
                                       crate::mcp::integrations::IntegrationRisk::Execute | 
                                       crate::mcp::integrations::IntegrationRisk::Browser) {
                if !self.granted_permissions.contains(tool_name) {
                    self.state = AgentState::AwaitingApproval;
                    return Err(anyhow!("Permission required for {}", tool_name));
                }
            }
            // Call MCP tool
            let mut client = self.client.lock().await;
            let response = client.call_tool(tool_name, args).await?;
            Ok(response.to_string())
        }
    }

    async fn replan(&self, _task: &AgentTask, _observations: &[String], current_plan: &AgentPlan) -> Result<AgentPlan> {
        // Mock replan logic
        println!("Re-planning based on observations...");
        Ok(current_plan.clone())
    }
}
