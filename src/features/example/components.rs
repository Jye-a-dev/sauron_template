use crate::components::ui::badge::{BadgeTone, ui_badge};
use crate::components::ui::button::{ButtonVariant, ui_button};
use crate::components::ui::card::ui_card;
use crate::components::ui::input::ui_text_field;
use crate::features::example::services::ExampleService;
use crate::features::example::types::{
    ExampleMsg, ExampleState, ProjectTask, TaskFilter, TaskPriority,
};
use sauron::Node;
use sauron::html::{
    attributes::{checked, class, r#for, selected, r#type, value},
    div,
    events::{on_change, on_checked, on_submit},
    form, input, label, li, option, p, pre, select, span, text, ul,
};

pub fn render_example_feature(state: &ExampleState) -> Node<ExampleMsg> {
    let filtered = ExampleService::filtered_tasks(state);
    let total_count = state.tasks.len();
    let done_count = state.tasks.iter().filter(|t| t.completed).count();

    div(
        [class("grid gap-6 lg:grid-cols-12")],
        [
            div(
                [class("space-y-6 lg:col-span-5")],
                [
                    render_create_form(state),
                    render_payload_preview(state.last_api_payload.as_deref()),
                ],
            ),
            div(
                [class("lg:col-span-7")],
                [ui_card(
                    "Task Pipeline",
                    Some(&format!("{done_count} of {total_count} tasks completed")),
                    vec![render_filter_bar(state.filter), render_task_list(&filtered)],
                )],
            ),
        ],
    )
}

fn render_create_form(state: &ExampleState) -> Node<ExampleMsg> {
    let title_error = state.field_errors.get("title").map(String::as_str);
    let email_error = state.field_errors.get("owner_email").map(String::as_str);

    let mut children = vec![
        ui_text_field(
            "task-title",
            "Task Title",
            &state.title_input,
            "e.g. Audit Wasm bundle size",
            "text",
            title_error,
            |ev| ExampleMsg::TitleChanged(ev.value()),
        ),
        ui_text_field(
            "owner-email",
            "Owner Email",
            &state.email_input,
            "developer@company.com",
            "email",
            email_error,
            |ev| ExampleMsg::EmailChanged(ev.value()),
        ),
        render_priority_select(state.priority_input),
    ];

    if let Some(banner) = state.status_banner.as_deref() {
        let tone_class = if state.field_errors.is_empty() {
            "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
        } else {
            "border-rose-500/30 bg-rose-500/10 text-rose-300"
        };
        children.push(div(
            [class(format!(
                "rounded-lg border px-3.5 py-2.5 text-xs font-medium {tone_class}"
            ))],
            [text(banner)],
        ));
    }

    children.push(div(
        [class("flex flex-wrap items-center gap-3 pt-2")],
        [
            ui_button(
                "Validate & Create Task",
                ButtonVariant::Primary,
                "submit",
                false,
                |_| ExampleMsg::SubmitForm,
            ),
            ui_button(
                "Reset Demo",
                ButtonVariant::Secondary,
                "button",
                false,
                |_| ExampleMsg::ResetDemo,
            ),
        ],
    ));

    let form_node = form(
        [
            class("space-y-4"),
            on_submit(|ev| {
                ev.prevent_default();
                ExampleMsg::SubmitForm
            }),
        ],
        children,
    );

    ui_card(
        "Create Task",
        Some("Validated in Rust via serde + validator"),
        vec![form_node],
    )
}

fn render_priority_select(current: TaskPriority) -> Node<ExampleMsg> {
    let options = [TaskPriority::Low, TaskPriority::Medium, TaskPriority::High]
        .into_iter()
        .map(|priority| {
            let mut attrs = vec![value(priority.as_str())];
            if priority == current {
                attrs.push(selected(true));
            }
            option(attrs, [text(priority.label())])
        })
        .collect::<Vec<_>>();

    div(
        [class("space-y-1")],
        [
            label(
                [
                    r#for("task-priority"),
                    class("block text-sm font-medium text-slate-200"),
                ],
                [text("Priority")],
            ),
            select(
                [
                    sauron::html::attributes::id("task-priority"),
                    class(
                        "mt-1.5 w-full rounded-lg border border-slate-700 bg-slate-950/80 px-3.5 py-2 text-sm text-slate-100 focus:border-indigo-400 focus:outline-none focus:ring-2 focus:ring-indigo-500/30",
                    ),
                    on_change(|ev| {
                        ExampleMsg::PriorityChanged(TaskPriority::from_input(&ev.value()))
                    }),
                ],
                options,
            ),
        ],
    )
}

fn render_payload_preview(payload: Option<&str>) -> Node<ExampleMsg> {
    let content = payload.unwrap_or(
        "// Submit the form to inspect the serialized ApiResponse<ProjectTask> JSON payload.",
    );

    ui_card(
        "Typed API Payload",
        Some("Serialized and verified through serde_json"),
        vec![pre(
            [class(
                "overflow-x-auto rounded-xl border border-slate-800 bg-slate-950 p-4 font-mono text-xs leading-relaxed text-indigo-300",
            )],
            [text(content)],
        )],
    )
}

fn render_filter_bar(active_filter: TaskFilter) -> Node<ExampleMsg> {
    let filters = [
        ("All", TaskFilter::All),
        ("Active", TaskFilter::Active),
        ("Done", TaskFilter::Done),
    ];

    let buttons = filters
        .into_iter()
        .map(|(label, filter)| {
            let variant = if filter == active_filter {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            };
            ui_button(label, variant, "button", false, move |_| {
                ExampleMsg::SetFilter(filter)
            })
        })
        .collect::<Vec<_>>();

    div([class("flex flex-wrap items-center gap-2")], buttons)
}

fn render_task_list(tasks: &[&ProjectTask]) -> Node<ExampleMsg> {
    if tasks.is_empty() {
        return div(
            [class(
                "rounded-xl border border-dashed border-slate-800 bg-slate-950/50 p-8 text-center text-sm text-slate-400",
            )],
            [text("No tasks match the active filter.")],
        );
    }

    let items = tasks
        .iter()
        .map(|task| render_task_item(task))
        .collect::<Vec<_>>();

    ul([class("space-y-3")], items)
}

fn render_task_item(task: &ProjectTask) -> Node<ExampleMsg> {
    let task_id = task.id;
    let badge_tone = match task.priority {
        TaskPriority::High => BadgeTone::Warning,
        TaskPriority::Medium => BadgeTone::Info,
        TaskPriority::Low => BadgeTone::Neutral,
    };

    let title_class = if task.completed {
        "text-sm font-medium text-slate-400 line-through"
    } else {
        "text-sm font-medium text-slate-100"
    };

    let mut checkbox_attrs = vec![
        r#type("checkbox"),
        class(
            "h-4 w-4 rounded border-slate-600 bg-slate-900 text-indigo-500 focus:ring-indigo-500",
        ),
        on_checked(move |_| ExampleMsg::ToggleTask(task_id)),
    ];
    if task.completed {
        checkbox_attrs.push(checked(true));
    }

    li(
        [class(
            "flex flex-col justify-between gap-3 rounded-xl border border-slate-800/90 bg-slate-950/60 p-4 sm:flex-row sm:items-center",
        )],
        [
            div(
                [class("flex items-start gap-3")],
                [
                    input(checkbox_attrs, []),
                    div(
                        [class("space-y-1")],
                        [
                            p([class(title_class)], [text(&task.title)]),
                            div(
                                [class(
                                    "flex flex-wrap items-center gap-2 text-xs text-slate-400",
                                )],
                                [
                                    span([], [text(&task.owner_email)]),
                                    ui_badge(task.priority.label(), badge_tone),
                                    if task.completed {
                                        ui_badge("Completed", BadgeTone::Success)
                                    } else {
                                        ui_badge("In Progress", BadgeTone::Neutral)
                                    },
                                ],
                            ),
                        ],
                    ),
                ],
            ),
            ui_button(
                "Delete",
                ButtonVariant::Danger,
                "button",
                false,
                move |_| ExampleMsg::DeleteTask(task_id),
            ),
        ],
    )
}
