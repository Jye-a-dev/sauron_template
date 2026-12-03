use sauron::Node;
use sauron::html::{attributes::class, span, text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Success,
    Warning,
    Info,
}

pub fn ui_badge<MSG: 'static>(label: &str, tone: BadgeTone) -> Node<MSG> {
    let tone_classes = match tone {
        BadgeTone::Neutral => "border-slate-700 bg-slate-800/80 text-slate-300",
        BadgeTone::Success => "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
        BadgeTone::Warning => "border-amber-500/30 bg-amber-500/10 text-amber-300",
        BadgeTone::Info => "border-indigo-500/30 bg-indigo-500/10 text-indigo-300",
    };

    span(
        [class(format!(
            "inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-medium {tone_classes}"
        ))],
        [text(label)],
    )
}
