use crate::features::example::api::create_task_mock_api;
use crate::features::example::schemas::{CreateTaskInput, validate_task_input};
use crate::features::example::types::{
    ExampleMsg, ExampleState, ProjectTask, TaskFilter, TaskPriority,
};
use std::collections::HashMap;

pub struct ExampleService;

impl ExampleService {
    #[must_use]
    pub fn initial_state() -> ExampleState {
        let tasks = Self::seed_tasks();
        let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        ExampleState {
            tasks,
            next_id,
            title_input: String::new(),
            email_input: String::new(),
            priority_input: TaskPriority::Medium,
            filter: TaskFilter::All,
            field_errors: HashMap::new(),
            last_api_payload: None,
            status_banner: None,
        }
    }

    #[must_use]
    pub fn seed_tasks() -> Vec<ProjectTask> {
        vec![
            ProjectTask {
                id: 1,
                title: "Verify modern Sauron 0.70 Application trait".to_string(),
                owner_email: "rust-team@example.com".to_string(),
                priority: TaskPriority::High,
                completed: true,
            },
            ProjectTask {
                id: 2,
                title: "Compile Tailwind CSS v4 utility tokens".to_string(),
                owner_email: "frontend@example.com".to_string(),
                priority: TaskPriority::Medium,
                completed: false,
            },
        ]
    }

    pub fn reduce(state: &mut ExampleState, msg: ExampleMsg) {
        match msg {
            ExampleMsg::TitleChanged(value) => {
                state.title_input = value;
                state.field_errors.remove("title");
            }
            ExampleMsg::EmailChanged(value) => {
                state.email_input = value;
                state.field_errors.remove("owner_email");
            }
            ExampleMsg::PriorityChanged(priority) => {
                state.priority_input = priority;
            }
            ExampleMsg::SubmitForm => {
                let input = CreateTaskInput {
                    title: state.title_input.trim().to_string(),
                    owner_email: state.email_input.trim().to_string(),
                    priority: state.priority_input,
                };

                if let Err(errors) = validate_task_input(&input) {
                    state.field_errors = errors;
                    state.status_banner = Some("Please fix validation errors below.".to_string());
                    return;
                }

                match create_task_mock_api(state.next_id, &input) {
                    Ok((task, payload_json)) => {
                        state.tasks.insert(0, task);
                        state.next_id += 1;
                        state.title_input.clear();
                        state.email_input.clear();
                        state.priority_input = TaskPriority::Medium;
                        state.field_errors.clear();
                        state.last_api_payload = Some(payload_json);
                        state.status_banner = Some(
                            "Task validated and added via serde_json API contract.".to_string(),
                        );
                    }
                    Err(err) => {
                        state.status_banner = Some(err);
                    }
                }
            }
            ExampleMsg::ToggleTask(id) => {
                if let Some(task) = state.tasks.iter_mut().find(|t| t.id == id) {
                    task.completed = !task.completed;
                }
            }
            ExampleMsg::DeleteTask(id) => {
                state.tasks.retain(|t| t.id != id);
            }
            ExampleMsg::SetFilter(filter) => {
                state.filter = filter;
            }
            ExampleMsg::ResetDemo => {
                *state = Self::initial_state();
            }
        }
    }

    #[must_use]
    pub fn filtered_tasks(state: &ExampleState) -> Vec<&ProjectTask> {
        state
            .tasks
            .iter()
            .filter(|task| match state.filter {
                TaskFilter::All => true,
                TaskFilter::Active => !task.completed,
                TaskFilter::Done => task.completed,
            })
            .collect()
    }
}
