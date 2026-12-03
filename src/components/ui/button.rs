use sauron::Node;
use sauron::html::{
    attributes::{class, disabled, r#type},
    button,
    events::{MouseEvent, on_click},
    text,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn ui_button<MSG, F>(
    label: &str,
    variant: ButtonVariant,
    button_type: &str,
    is_disabled: bool,
    on_press: F,
) -> Node<MSG>
where
    MSG: 'static,
    F: FnMut(MouseEvent) -> MSG + 'static,
{
    let variant_classes = match variant {
        ButtonVariant::Primary => {
            "bg-indigo-600 text-white hover:bg-indigo-500 focus-visible:ring-indigo-400"
        }
        ButtonVariant::Secondary => {
            "border border-slate-700 bg-slate-800 text-slate-100 hover:bg-slate-700 focus-visible:ring-slate-500"
        }
        ButtonVariant::Ghost => {
            "text-slate-300 hover:bg-slate-800/70 hover:text-white focus-visible:ring-slate-500"
        }
        ButtonVariant::Danger => {
            "border border-rose-500/30 bg-rose-500/10 text-rose-300 hover:bg-rose-500/20 focus-visible:ring-rose-400"
        }
    };

    let mut attrs = vec![
        r#type(button_type.to_string()),
        class(format!(
            "inline-flex items-center justify-center gap-2 rounded-lg px-4 py-2 text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:opacity-50 {variant_classes}"
        )),
        on_click(on_press),
    ];
    if is_disabled {
        attrs.push(disabled(true));
    }

    button(attrs, [text(label)])
}
