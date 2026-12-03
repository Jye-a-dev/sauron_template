use crate::features::example::types::TaskPriority;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTaskInput {
    #[validate(length(
        min = 3,
        max = 80,
        message = "Task title must be between 3 and 80 characters"
    ))]
    pub title: String,
    #[validate(email(message = "Please enter a valid owner email address"))]
    pub owner_email: String,
    pub priority: TaskPriority,
}

pub fn validate_task_input(input: &CreateTaskInput) -> Result<(), HashMap<String, String>> {
    match input.validate() {
        Ok(()) => Ok(()),
        Err(errors) => {
            let mut field_errors = HashMap::new();
            for (field, field_err_map) in errors.field_errors() {
                if let Some(first_error) = field_err_map.first() {
                    let message = first_error
                        .message
                        .as_ref()
                        .map(|cow| cow.to_string())
                        .unwrap_or_else(|| format!("Invalid value for {field}"));
                    field_errors.insert(field.to_string(), message);
                }
            }
            Err(field_errors)
        }
    }
}
