use crate::mcp::McpClient;
use crate::memory::{MemoryManager, MemoryScope, WorkspaceInstructions};
use crate::rag::RagPipeline;
use crate::scheduler::Scheduler;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
    pub pending_action: Option<AgentAction>,
    pub active_tasks: tokio::task::JoinSet<usize>,
    pub plan: Option<AgentPlan>,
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
            pending_action: None,
            active_tasks: tokio::task::JoinSet::new(),
            plan: None,
        }
    }

    pub async fn run_goal(&mut self, goal: &str) -> Result<String> {
        self.current_step = 0;
        self.timeline.clear();
        self.state = AgentState::Planning;
        self.plan = None;
        let mut context = goal.to_string();

        // Inject workspace instructions into the initial context
        for instruction in self.workspace_instructions.get_all() {
            context.push_str(&format!("\nInstruction: {}\n", instruction));
        }

        // 1. Get plan from LLM
        if self.state == AgentState::Planning {
            let memory_keys = self
                .memory_manager
                .list_memories(MemoryScope::Session)
                .await?;
            let mut memory_context = String::new();

            for key in memory_keys.iter().take(MAX_PROMPT_MEMORIES) {
                if let Ok(val) = self
                    .memory_manager
                    .get_memory(MemoryScope::Session, key)
                    .await
                {
                    let entry = format!("Memory [{}]: {}\n", key, val);
                    if memory_context.len() + entry.len() < 4096 {
                        memory_context.push_str(&entry);
                    }
                }
            }

            let _prompt = format!(
                "Goal: {}\n\nContext/Memory:\n{}\n\nInstructions:\n{}\n\nGenerate a structured plan with steps, indicating if they are Sequential or Parallel.",
                goal, memory_context, context
            );

            // In a real implementation, this would be a call to the LLM via the pipeline
            // For now, we'll simulate the structured plan extraction
            self.plan = Some(AgentPlan {
                description: "Plan for goal".to_string(),
                steps: vec![
                    StepEntry {
                        description: "Step 1: Analyze requirements".to_string(),
                        step_type: StepType::Sequential,
                        action: None,
                    },
                    StepEntry {
                        description: "Step 2: Parallel processing".to_string(),
                        step_type: StepType::Parallel,
                        action: None,
                    },
                    StepEntry {
                        description: "Step 3: Finalize results".to_string(),
                        step_type: StepType::Sequential,
                        action: None,
                    },
                ],
            });

            self.state = AgentState::Executing;
        }

        let plan = self
            .plan
            .as_ref()
            .cloned()
            .ok_or_else(|| anyhow!("Plan generation did not produce a plan"))?;

        for step in &plan.steps {
            if self.current_step >= self.max_steps {
                return Err(anyhow!("Max steps reached"));
            }

            match step.step_type {
                StepType::Sequential => {
                    self.state = AgentState::Executing;

                    let timeline_step = TimelineStep {
                        id: self.current_step + 1,
                        description: step.description.clone(),
                        status: StepStatus::Running,
                        action: None,
                        error: None,
                        progress: 50.0,
                    };
                    self.timeline.push(timeline_step.clone());

                    // Simulate execution of a sequential step
                    let result: Result<()> = async { Ok(()) }.await;

                    match result {
                        Ok(_) => {
                            let mut updated_step = self.timeline[self.current_step].clone();
                            updated_step.status = StepStatus::Completed;
                            updated_step.progress = 100.0;
                            self.timeline[self.current_step] = updated_step;

                            let _ = self
                                .memory_manager
                                .save_memory(
                                    MemoryScope::Session,
                                    &format!("step_{}", self.current_step + 1),
                                    &format!("Completed step: {}", step.description),
                                )
                                .await;

                            self.current_step += 1;
                        }
                        Err(e) => {
                            let mut updated_step = self.timeline[self.current_step].clone();
                            updated_step.status = StepStatus::Failed;
                            updated_step.error = Some(e.to_string());
                            self.timeline[self.current_step] = updated_step;

                            self.state = AgentState::Error(e.to_string());
                            return Err(e);
                        }
                    }
                }
                StepType::Parallel => {
                    self.state = AgentState::Executing;
                    let mut join_set = tokio::task::JoinSet::new();

                    // In a real implementation, we would iterate over sub-steps or
                    // define specific actions to run in parallel.
                    // For this implementation, we'll simulate spawning parallel tasks.
                    for i in 0..2 {
                        let step_id = self.current_step + 1 + i;
                        join_set.spawn(async move {
                            // Simulate parallel work
                            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                            step_id
                        });
                    }

                    while let Some(res) = join_set.join_next().await {
                        match res {
                            Ok(step_id) => {
                                let timeline_step = TimelineStep {
                                    id: step_id,
                                    description: format!("Parallel Step {}", step_id),
                                    status: StepStatus::Completed,
                                    action: None,
                                    error: None,
                                    progress: 100.0,
                                };
                                self.timeline.push(timeline_step);

                                let _ = self
                                    .memory_manager
                                    .save_memory(
                                        MemoryScope::Session,
                                        &format!("step_{}", step_id),
                                        &format!("Completed parallel step: {}", step_id),
                                    )
                                    .await;
                            }
                            Err(e) => {
                                self.state = AgentState::Error(e.to_string());
                                return Err(e.into());
                            }
                        }
                    }
                    self.current_step += 1;
                }
            }
        }

        if self.current_step >= self.max_steps {
            self.state = AgentState::Success;
            return Ok("Goal achieved".to_string());
        }

        Ok("Goal achieved".to_string())
    }
}
