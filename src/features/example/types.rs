use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

impl TaskPriority {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }

    #[must_use]
    pub fn from_input(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "high" => Self::High,
            "medium" => Self::Medium,
            _ => Self::Low,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectTask {
    pub id: u64,
    pub title: String,
    pub owner_email: String,
    pub priority: TaskPriority,
    pub completed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskFilter {
    All,
    Active,
    Done,
}

#[derive(Debug, Clone)]
pub struct ExampleState {
    pub tasks: Vec<ProjectTask>,
    pub next_id: u64,
    pub title_input: String,
    pub email_input: String,
    pub priority_input: TaskPriority,
    pub filter: TaskFilter,
    pub field_errors: HashMap<String, String>,
    pub last_api_payload: Option<String>,
    pub status_banner: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ExampleMsg {
    TitleChanged(String),
    EmailChanged(String),
    PriorityChanged(TaskPriority),
    SubmitForm,
    ToggleTask(u64),
    DeleteTask(u64),
    SetFilter(TaskFilter),
    ResetDemo,
}
