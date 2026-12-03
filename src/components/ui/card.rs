use sauron::Node;
use sauron::html::{attributes::class, div, h2, p, section, text};

pub fn ui_card<MSG: 'static>(
    title: &str,
    subtitle: Option<&str>,
    children: Vec<Node<MSG>>,
) -> Node<MSG> {
    let header_children = match subtitle {
        Some(sub) => vec![
            h2(
                [class("text-lg font-semibold text-slate-100")],
                [text(title)],
            ),
            p([class("mt-1 text-sm text-slate-400")], [text(sub)]),
        ],
        None => vec![h2(
            [class("text-lg font-semibold text-slate-100")],
            [text(title)],
        )],
    };

    section(
        [class(
            "rounded-2xl border border-slate-800 bg-slate-900/80 p-6 shadow-xl shadow-slate-950/50 backdrop-blur",
        )],
        [
            div(
                [class("mb-5 border-b border-slate-800/80 pb-4")],
                header_children,
            ),
            div([class("space-y-4")], children),
        ],
    )
}
