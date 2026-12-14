use crate::mcp::types::{ComputerAction};
use crate::mcp::types::McpClient;
use crate::ollama::OllamaProvider;
use crate::memory::{MemoryManager, MemoryScope, WorkspaceInstructions};
use crate::rag::RagPipeline;
use crate::scheduler::Scheduler;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::collections::HashSet;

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
    ComputerControlAction {
        action: ComputerAction,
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
    pub computer_control: Arc<crate::mcp::computer_control::ComputerControl>,
    pub current_goal: String,
    pub ollama_client: crate::ollama::OllamaClient,
    pub granted_permissions: HashSet<String>,
}

impl AgentLoop {
    pub fn new(
        pipeline: Arc<RagPipeline>,
        mcp_clients: Vec<McpClient>,
        max_steps: usize,
        memory_manager: MemoryManager,
        workspace_instructions: WorkspaceInstructions,
        scheduler: Scheduler,
        computer_control: Arc<crate::mcp::computer_control::ComputerControl>,
        current_goal: String,
        ollama_client: crate::ollama::OllamaClient,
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
            computer_control,
            ollama_client,
            current_goal,
            granted_permissions: HashSet::new(),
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

            // Call Ollama to generate a plan
            let response = self.ollama_client.generate_completion(
                &self.ollama_client.model,
                &prompt
            ).await?;

            
            let plan: AgentPlan = serde_json::from_str(&response)
                .unwrap_or_else(|_| AgentPlan {
                    description: "Fallback plan".to_string(),
                    steps: vec![StepEntry {
                        description: "step 1".to_string(),
                        step_type: StepType::Sequential,
                        action: None,
                    }],
                });


            // 2. Execute steps
            self.state = AgentState::Executing;
            for step_desc in plan.steps {
                self.current_step += 1;
                
                let step_id = self.current_step;
                let timeline_step = TimelineStep {
                    id: step_id,
                    description: step_desc.description.clone(),
                    status: StepStatus::Running,
                    action: None,
                    error: None,
                    progress: 0.0,
                };

                self.timeline.push(timeline_step.clone());

                let result: Result<Option<String>> = async {
                    match &step_desc.action {
                        Some(AgentAction::ComputerControlAction { action }) => {
                            let tools = crate::mcp::computer_control::ComputerControl::get_tools();
                            let risk_level = tools.iter()
                                .find(|t| t.name == "mouse_move" || t.name == "mouse_click" || t.name == "key_press" || t.name == "get_screenshot" || t.name == "focus_window")
                                .map(|t| t.risk_level.as_str())
                                .unwrap_or("low");

                            if risk_level == "high" {
                                let action_name = match action {
                                    ComputerAction::MouseMove { .. } => "mouse_move",
                                    ComputerAction::MouseClick { .. } => "mouse_click",
                                    ComputerAction::KeyPress { .. } => "key_press",
                                    ComputerAction::GetScreenshot => "get_screenshot",
                                    ComputerAction::FocusWindow { .. } => "focus_window",
                                    _ => "unknown",
                                };

                                if !self.granted_permissions.contains(action_name) {
                                    self.state = AgentState::AwaitingApproval;
                                    return Err(anyhow!("Permission required for {}", action_name));
                                }
                            }

                            let msg = self.computer_control.execute_action(action.clone()).await?;
                            println!("Executed computer action: {}", msg);
                            Ok(None)
                        }
                        Some(AgentAction::CallTool { tool_name, arguments }) => {
                            let mut found = false;
                            for client in &mut self.mcp_clients {
                                if client.server_id == *tool_name {
                                    let _ = client.request(tool_name, arguments.clone()).await?;
                                    found = true;
                                    break;
                                }
                            }
                            if !found {
                                return Err(anyhow!("Tool {} not found", tool_name));
                            }
                            Ok(None)
                        }
                        Some(AgentAction::WaitForUser { message }) => {
                            return Err(anyhow!("Waiting for user: {}", message));
                        }
                        Some(AgentAction::FinalResponse { content }) => {
                            Ok(Some(content.clone()))
                        }
                        None => Ok(None),
                    }
                }.await;

                
                match result {
                    Ok(Some(content)) => return Ok(content),
                    Ok(_) => {
                        let mut updated_step = self.timeline[step_id - 1].clone();
                        updated_step.status = StepStatus::Completed;
                        updated_step.progress = 100.0;
                        self.timeline[step_id - 1] = updated_step;

                        let _ = self.memory_manager.save_memory(
                            MemoryScope::Session, 
                            &format!("step_{}", step_id), 
                            &format!("Completed step: {}", step_desc.description)
                        );
                    }
                    Err(e) => {
                        let mut updated_step = self.timeline[step_id - 1].clone();
                        updated_step.status = StepStatus::Failed;
                        updated_step.error = Some(e.to_string());
                        updated_step.progress = 0.0;
                        self.timeline[step_id - 1] = updated_step;
                        return Err(e);
                    }
                }
            }
            break;
        }

        // 3. Final response
        self.state = AgentState::Success;
        Ok("Goal achieved".to_string())
    }
}
