use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: Uuid,
    pub description: String,
    pub status: TaskStatus,
    pub progress: f32,
    pub result: Option<String>,
}

pub struct Scheduler {
    pub tasks: Arc<Mutex<HashMap<Uuid, Task>>>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn submit_task(&self, description: String) -> Uuid {
        let id = Uuid::new_v4();
        let mut tasks = self.tasks.lock().unwrap();
        tasks.insert(
            id,
            Task {
                id,
                description,
                status: TaskStatus::Pending,
                progress: 0.0,
                result: None,
            },
        );
        id
    }

    pub fn update_task(&self, id: Uuid, status: TaskStatus, progress: f32, result: Option<String>) {
        let mut tasks = self.tasks.lock().unwrap();
        if let Some(task) = tasks.get_mut(&id) {
            task.status = status;
            task.progress = progress;
            task.result = result;
        }
    }

    pub fn get_task(&self, id: Uuid) -> Option<Task> {
        let tasks = self.tasks.lock().unwrap();
        tasks.get(&id).cloned()
    }

    pub fn list_tasks(&self) -> Vec<Task> {
        let tasks = self.tasks.lock().unwrap();
        tasks.values().cloned().collect()
    }
}
