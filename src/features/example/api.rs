use crate::features::example::schemas::CreateTaskInput;
use crate::features::example::types::ProjectTask;
use crate::types::api::ApiResponse;

pub fn create_task_mock_api(
    id: u64,
    input: &CreateTaskInput,
) -> Result<(ProjectTask, String), String> {
    let task = ProjectTask {
        id,
        title: input.title.trim().to_string(),
        owner_email: input.owner_email.trim().to_string(),
        priority: input.priority,
        completed: false,
    };

    let envelope = ApiResponse::success(task.clone());
    let serialized = serde_json::to_string_pretty(&envelope)
        .map_err(|err| format!("Failed to serialize API response: {err}"))?;

    let roundtrip: ApiResponse<ProjectTask> = serde_json::from_str(&serialized)
        .map_err(|err| format!("Failed to deserialize API response: {err}"))?;

    let verified_task = roundtrip
        .data
        .ok_or_else(|| "API response did not contain data".to_string())?;

    Ok((verified_task, serialized))
}
