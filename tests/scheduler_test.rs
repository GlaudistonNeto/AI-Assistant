use ai_assistant::scheduler::{Scheduler, TaskStatus};
use uuid::Uuid;

#[test]
fn test_scheduler_basic_operations() {
    let scheduler = Scheduler::new();
    
    // Test submission
    let description = "Test Task".to_string();
    let id = scheduler.submit_task(description.clone());
    
    // Verify initial state
    let task = scheduler.get_task(id).expect("Task should exist");
    assert_eq!(task.description, description);
    assert_eq!(task.status, TaskStatus::Pending);
    assert_eq!(task.progress, 0.0);
    
    // Test update
    scheduler.update_task(id, TaskStatus::Running, 50.0, None);
    let updated_task = scheduler.get_task(id).expect("Task should exist");
    assert_eq!(updated_task.status, TaskStatus::Running);
    assert_eq!(updated_task.progress, 50.0);
    
    // Test completion
    scheduler.update_task(id, TaskStatus::Completed, 100.0, Some("Done".to_string()));
    let final_task = scheduler.get_task(id).expect("Task should exist");
    assert_eq!(final_task.status, TaskStatus::Completed);
    assert_eq!(final_task.progress, 100.0);
    assert_eq!(final_task.result, Some("Done".to_string()));
    
    // Test list
    let tasks = scheduler.list_tasks();
    assert_eq!(tasks.len(), 1);
}
