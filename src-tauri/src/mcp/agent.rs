use std::sync::Arc;
use anyhow::{Context, Result, anyhow};
use serde::{Serialize, Deserialize};
use crate::mcp::types::{McpTool, McpResponse, McpClient};
use crate::mcp::file_tools::FileToolManager;
use crate::config::AppConfig;
use crate::mcp::permissions::PermissionManager;
use crate::metrics;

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

pub struct AgentLoop {
    pub client: Arc<McpClient>,
    pub file_manager: Arc<FileToolManager>,
    pub config: AppConfig,
    pub permission_manager: PermissionManager,
}

impl AgentLoop {
    pub fn new(client: Arc<McpClient>, file_manager: Arc<FileToolManager>, config: AppConfig) -> Self {
        Self {
            client,
            file_manager,
            config,
            permission_manager: PermissionManager::new(),
        }
    }

    pub async fn run(&self, task: AgentTask) -> Result<String> {
        let start_time = std::time::Instant::now();
        println!("Starting agent loop for goal: {}", task.goal);

        // 1. Plan Generation
        let plan_start = std::time::Instant::now();
        let plan = self.generate_plan(&task).await?;
        let plan_duration = plan_start.elapsed().as_secs_f64();
        metrics::record("plan_generation_time", plan_duration, [("goal".to_string(), task.goal.clone())].into_iter().collect());
        println!("Generated plan: {:?}", plan);

        let mut current_step_idx = 0;
        let mut observations = Vec::new();
        let mut total_iterations = 0;
        let max_iterations = 10; // Example limit

        // 2. Plan Execution
        while current_step_idx < plan.steps.len() {
            total_iterations += 1;
            metrics::record("agent_loop_iterations", total_iterations as f64, [("goal".to_string(), task.goal.clone())].into_iter().collect());
            
            if total_iterations > max_iterations {
                return Err(anyhow!("Maximum iterations reached"));
            }

            let step = &plan.steps[current_step_idx];
            println!("Executing step {}: {}", current_step_idx + 1, step.description);

            let tool_start = std::time::Instant::now();
            let result = if let Some(tool_name) = &step.tool_name {
                // Check permissions before execution
                let p_type = self.permission_manager.get_required_permission_type(tool_name);
                if !self.permission_manager.check_permission(tool_name, p_type) {
                    return Err(anyhow!("Permission denied for tool: {}", tool_name));
                }
                
                self.execute_tool(tool_name, step.tool_args.clone()).await
            } else {

                Ok("No tool specified".to_string())
            };

            let tool_duration = tool_start.elapsed().as_secs_f64();
            
            match result {
                Ok(obs) => {
                    metrics::record("tool_execution_success", 1.0, [("tool".to_string(), step.tool_name.clone().unwrap_or_default()).into_iter().collect()]);
                    metrics::record("tool_execution_time", tool_duration, [("tool".to_string(), step.tool_name.clone().unwrap_or_default()).into_iter().collect()]);
                    observations.push(obs.clone());
                    current_step_idx += 1;
                }
                Err(e) => {
                    metrics::record("tool_execution_failure", 1.0, [("tool".to_string(), step.tool_name.clone().unwrap_or_default()).into_iter().collect()]);
                    metrics::record("tool_execution_time", tool_duration, [("tool".to_string(), step.tool_name.clone().unwrap_or_default()).into_iter().collect()]);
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

        let start = std::time::Instant::now();
        let response = self.client.ollama.generate_prompt(&prompt).await?;
        let duration = start.elapsed().as_secs_f64();
        metrics::record("ollama_response_time", duration, [("model".to_string(), "ollama".to_string())].into_iter().collect());
        
        let plan: AgentPlan = serde_json::from_str(&response).map_err(|e| anyhow!("Failed to parse plan from Ollama: {e}"))?;
        Ok(plan)
    }

    async fn execute_tool(&self, tool_name: &str, args: serde_json::Value) -> Result<String> {
        // Logic to route to correct tool (MCP or Native)
        if tool_name == "write_file" {
            let path = args["path"].as_str().unwrap_or_default().to_string();
            let content = args["content"].as_str().unwrap_or_default().to_string();
            
            let path_buf = std::path::PathBuf::from(path);
            self.file_manager.write_file(&path_buf, content.as_bytes())?;
            Ok(format!("Successfully wrote to {}", path))
        } else {
            // Call MCP tool
            let response = self.client.call_tool(tool_name, args).await?;
            Ok(response)
        }
    }

    async fn replan(&self, task: &AgentTask, observations: &[String], current_plan: &AgentPlan) -> Result<AgentPlan> {
        // Mock replan logic
        println!("Re-planning based on observations...");
        Ok(current_plan.clone())
    }
}
