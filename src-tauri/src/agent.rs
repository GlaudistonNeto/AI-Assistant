use crate::mcp::{McpClient, McpTool};
use crate::ollama::OllamaProvider;
use crate::rag::RagPipeline;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
pub struct AgentPlan {
    pub description: String,
    pub steps: Vec<String>,
}

pub struct AgentLoop {
    pub pipeline: Arc<RagPipeline>,
    pub mcp_clients: Vec<McpClient>,
    pub max_steps: usize,
    pub current_step: usize,
}

impl AgentLoop {
    pub fn new(pipeline: Arc<RagPipeline>, mcp_clients: Vec<McpClient>, max_steps: usize) -> Self {
        Self {
            pipeline,
            mcp_clients,
            max_steps,
            current_step: 0,
        }
    }

    pub async fn run_goal(&mut self, goal: &str) -> Result<String> {
        self.current_step = 0;
        let mut context = goal.to_string();

        loop {
            if self.current_step >= self.max_steps {
                return Err(anyhow!("Max steps reached"));
            }

            // 1. Get plan from Ollama
            // This is a placeholder for the actual LLM call
            let plan = AgentPlan {
                description: "Plan for goal".to_string(),
                steps: vec!["step 1".to_string(), "step 2".to_string()],
            };

            // 2. Execute steps
            for step in plan.steps {
                self.current_step += 1;
                // Logic to decide which tool to call based on step
                // and call it via McpClient
            }

            // 3. Final response
            return Ok("Goal achieved".to_string());
        }
    }
}
