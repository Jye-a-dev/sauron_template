use sauron::Node;
use sauron::html::{
    attributes::{class, id, placeholder, r#type, value},
    div,
    events::{InputEvent, on_input},
    input, label, p, text,
};

pub fn ui_text_field<MSG, F>(
    field_id: &str,
    label_text: &str,
    current_value: &str,
    placeholder_text: &str,
    input_type: &str,
    error: Option<&str>,
    on_change: F,
) -> Node<MSG>
where
    MSG: 'static,
    F: FnMut(InputEvent) -> MSG + 'static,
{
    let border_class = if error.is_some() {
        "border-rose-500/70 focus:border-rose-400 focus:ring-rose-500/30"
    } else {
        "border-slate-700 focus:border-indigo-400 focus:ring-indigo-500/30"
    };

    let mut nodes = vec![
        label(
            [
                sauron::html::attributes::r#for(field_id.to_string()),
                class("block text-sm font-medium text-slate-200"),
            ],
            [text(label_text)],
        ),
        input(
            [
                id(field_id.to_string()),
                r#type(input_type.to_string()),
                value(current_value.to_string()),
                placeholder(placeholder_text.to_string()),
                class(format!(
                    "mt-1.5 w-full rounded-lg border bg-slate-950/80 px-3.5 py-2 text-sm text-slate-100 placeholder-slate-500 transition focus:outline-none focus:ring-2 {border_class}"
                )),
                on_input(on_change),
            ],
            [],
        ),
    ];

    if let Some(err_msg) = error {
        nodes.push(p([class("mt-1.5 text-xs text-rose-400")], [text(err_msg)]));
    }

    div([class("space-y-1")], nodes)
}
