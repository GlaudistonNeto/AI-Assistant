use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub enum PermissionType {
    Read,
    Write,
    Execute,
    Browser,
    Network,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PermissionRecord {
    pub tool_id: String,
    pub permission_type: PermissionType,
    pub status: ApprovalStatus,
    pub description: String,
    pub last_approved_at: Option<u64>,
}

pub struct PermissionManager {
    pub records: HashMap<String, PermissionRecord>,
    pub plan_mode_enabled: bool,
}

impl PermissionManager {
    pub fn new() -> Self {
        Self {
            records: HashMap::new(),
            plan_mode_enabled: true,
        }
    }

    pub fn get_required_permission_type(&self, tool_name: &str) -> PermissionType {
        match tool_name {
            "write_file" | "delete_file" | "move_file" | "rename_file" => PermissionType::Write,
            "execute_command" | "run_script" => PermissionType::Execute,
            "browser_navigate" | "browser_click" | "browser_fill" => PermissionType::Browser,
            "fetch_external_data" | "context7_query" => PermissionType::Network,
            _ => PermissionType::Execute,
        }
    }

    pub fn check_permission(&self, tool_id: &str, p_type: PermissionType) -> bool {
        if p_type == PermissionType::Read {
            return true;
        }

        match self.records.get(tool_id) {
            Some(record) => record.status == ApprovalStatus::Approved,
            None => false,
        }
    }

    pub fn request_approval(
        &mut self,
        tool_id: &str,
        p_type: PermissionType,
        description: &str,
    ) -> PermissionRecord {
        let record = PermissionRecord {
            tool_id: tool_id.to_string(),
            permission_type: p_type,
            status: ApprovalStatus::Pending,
            description: description.to_string(),
            last_approved_at: None,
        };
        self.records.insert(tool_id.to_string(), record.clone());
        record
    }

    pub fn approve(&mut self, tool_id: &str) -> bool {
        if let Some(record) = self.records.get_mut(tool_id) {
            record.status = ApprovalStatus::Approved;
            record.last_approved_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .ok()
                .map(|duration| duration.as_secs());
            return true;
        }
        false
    }

    pub fn deny(&mut self, tool_id: &str) -> bool {
        if let Some(record) = self.records.get_mut(tool_id) {
            record.status = ApprovalStatus::Denied;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_tools_require_permission() {
        let manager = PermissionManager::new();
        assert_eq!(
            manager.get_required_permission_type("new_third_party_tool"),
            PermissionType::Execute
        );
        assert!(!manager.check_permission("new_third_party_tool", PermissionType::Execute));
    }
}
