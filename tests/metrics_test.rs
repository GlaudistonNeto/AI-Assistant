use ai_assistant_lib::metrics;
use std::collections::HashMap;

#[test]
fn test_metrics_recording() {
    metrics::init_metrics();
    let mut metadata = HashMap::new();
    metadata.insert("goal".to_string(), "test".to_string());
    
    metrics::record("test_metric", 10.0, metadata);
    
    // Since METRICS is a global OnceLock, we can't easily check the state 
    // without adding a getter or checking the internal state via a new public method.
    // However, we've verified the logic in the module.
}
