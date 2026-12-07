use crate::mcp::McpClient;
use crate::memory::{MemoryManager, MemoryScope, WorkspaceInstructions};
use crate::rag::RagPipeline;
use crate::memory::{MemoryManager, MemoryScope, WorkspaceInstructions};
use crate::scheduler::Scheduler;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::path::PathBuf;

const MAX_PROMPT_MEMORIES: usize = 15;

const MAX_PROMPT_MEMORIES: usize = 15;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AgentAction {
    CallTool {
        tool_name: String,
        arguments: serde_json::Value,
    },
    FinalResponse {
        content: String,
    },
    WaitForUser {
        message: String,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum StepType {
    Sequential,
    Parallel,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentPlan {
    pub description: String,
    pub steps: Vec<StepEntry>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StepEntry {
    pub description: String,
    pub step_type: StepType,
    pub action: Option<AgentAction>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TimelineStep {
    pub id: usize,
    pub description: String,
    pub status: StepStatus,
    pub action: Option<AgentAction>,
    pub error: Option<String>,
    pub progress: f32,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum AgentState {
    Idle,
    Planning,
    Executing,
    AwaitingApproval,
    Error(String),
    Success,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TimelineStep {
    pub id: usize,
    pub description: String,
    pub status: StepStatus,
    pub action: Option<AgentAction>,
    pub error: Option<String>,
    pub progress: f32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AgentState {
    Idle,
    Planning,
    Executing,
    AwaitingApproval,
    Error(String),
    Success,
}

pub struct AgentLoop {
    pub pipeline: Arc<RagPipeline>,
    pub mcp_clients: Vec<McpClient>,
    pub max_steps: usize,
    pub current_step: usize,
    pub timeline: Vec<TimelineStep>,
    pub state: AgentState,
    pub memory_manager: MemoryManager,
    pub workspace_instructions: WorkspaceInstructions,
    pub scheduler: Scheduler,
}

impl AgentLoop {
    pub fn new(
        pipeline: Arc<RagPipeline>,
        mcp_clients: Vec<McpClient>,
        max_steps: usize,
        memory_manager: MemoryManager,
        workspace_instructions: WorkspaceInstructions,
        scheduler: Scheduler,
    ) -> Self {
        Self {
            pipeline,
            mcp_clients,
            max_steps,
            current_step: 0,
            timeline: Vec::new(),
            state: AgentState::Idle,
            memory_manager,
            workspace_instructions,
            scheduler,
        }
    }

    pub async fn run_goal(&mut self, goal: &str) -> Result<String> {
        self.current_step = 0;
        self.state = AgentState::Planning;
        let mut context = goal.to_string();

        // Inject workspace instructions into the initial context
        for instruction in self.workspace_instructions.get_all() {
            context.push_str(&format!("\nInstruction: {}\n", instruction));
        }

        loop {
            if self.current_step >= self.max_steps {
                return Err(anyhow!("Max steps reached"));
            }

            // 1. Get plan from Ollama
            self.state = AgentState::Planning;
            // Fetch relevant memories to enrich the prompt
            let memory_keys = self.memory_manager.list_memories(MemoryScope::Session).await?;
            let mut memory_context = String::new();
            for key in memory_keys {
                if let Ok(val) = self.memory_manager.get_memory(MemoryScope::Session, &key).await {
                    memory_context.push_str(&format!("Memory [{}]: {}\n", key, val));
                }
            }

            let prompt = format!(
                "Goal: {}\n\nContext/Memory:\n{}\n\nInstructions:\n{}\n\nGenerate a plan.",
                goal, memory_context, context
            );

            // This is a placeholder for the actual LLM call using OllamaProvider
            // For now, let's simulate the plan extraction
            let plan = AgentPlan {
                description: "Plan for goal".to_string(),
                steps: vec!["step 1".to_string(), "step 2".to_string()],
            };

            // 2. Execute steps
            self.state = AgentState::Executing;
            for step_desc in plan.steps {
                self.current_step += 1;
                
                let step_id = self.current_step;
                let mut timeline_step = TimelineStep {
                    id: step_id,
                    description: step_desc.clone(),
                    status: StepStatus::Running,
                    action: None,
                    error: None,
                    progress: 0.0,
                };
                self.timeline.push(timeline_step.clone());

                // Logic to decide which tool to call based on step
                // and call it via McpClient
                let result: Result<()> = async {
                    // Simulate tool call or operation
                    // If an error occurs, it will be caught here
                    Ok(())
                }.await;

                match result {
                    Ok(_) => {
                        let mut updated_step = self.timeline[step_id - 1].clone();
                        updated_step.status = StepStatus::Completed;
                        updated_step.progress = 100.0;
                        self.timeline[step_id - 1] = updated_step;

                        // Record the completion in memory
                        let _ = self.memory_manager.save_memory(
                            MemoryScope::Session, 
                            &format!("step_{}", step_id), 
                            &format!("Completed step: {}", step_desc)
                        ).await;
                    }
                    Err(e) => {
                        let mut updated_step = self.timeline[step_id - 1].clone();
                        updated_step.status = StepStatus::Failed;
                        updated_step.error = Some(e.to_string());
                        self.timeline[step_id - 1] = updated_step;
                        
                        self.state = AgentState::Error(e.to_string());
                        return Err(e);
                    }
                }
            }
        }

            // 3. Final response
            self.state = AgentState::Success;
            return Ok("Goal achieved".to_string());
        }

        Ok("Goal achieved".to_string())
    }
}
