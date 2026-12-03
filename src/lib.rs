pub mod components;
pub mod config;
pub mod features;
pub mod types;

use crate::components::ui::badge::{BadgeTone, ui_badge};
use crate::config::env::AppConfig;
use crate::features::example::components::render_example_feature;
use crate::features::example::services::ExampleService;
use crate::features::example::types::{ExampleMsg, ExampleState};
use sauron::html::{attributes::class, div, footer, h1, header, main, p, text};
use sauron::{Application, Cmd, Node, Program};

#[derive(Debug, Clone)]
pub enum Msg {
    Example(ExampleMsg),
}

pub struct App {
    config: AppConfig,
    example: ExampleState,
}

impl App {
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: AppConfig::from_env(),
            example: ExampleService::initial_state(),
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl Application for App {
    type MSG = Msg;

    fn update(&mut self, msg: Msg) -> Cmd<Msg> {
        match msg {
            Msg::Example(example_msg) => ExampleService::reduce(&mut self.example, example_msg),
        }
        Cmd::none()
    }

    fn view(&self) -> Node<Msg> {
        div(
            [class(
                "min-h-screen bg-slate-950 text-slate-100 selection:bg-indigo-500/30 selection:text-indigo-200",
            )],
            [
                header(
                    [class(
                        "border-b border-slate-800/80 bg-slate-950/80 backdrop-blur",
                    )],
                    [div(
                        [class(
                            "mx-auto flex max-w-6xl flex-col gap-3 px-6 py-6 sm:flex-row sm:items-center sm:justify-between",
                        )],
                        [
                            div(
                                [class("space-y-1")],
                                [
                                    div(
                                        [class("flex flex-wrap items-center gap-2.5")],
                                        [
                                            h1(
                                                [class(
                                                    "text-2xl font-bold tracking-tight text-white",
                                                )],
                                                [text(self.config.app_name)],
                                            ),
                                            ui_badge("Sauron 0.70", BadgeTone::Info),
                                            ui_badge("Rust / Wasm CSR", BadgeTone::Success),
                                        ],
                                    ),
                                    p(
                                        [class("text-sm text-slate-400")],
                                        [text(
                                            "Feature-based Elm Architecture template with Trunk & Tailwind CSS v4",
                                        )],
                                    ),
                                ],
                            ),
                            div(
                                [class("text-xs text-slate-400")],
                                [text(format!("API Base: {}", self.config.api_base_url))],
                            ),
                        ],
                    )],
                ),
                main(
                    [class("mx-auto max-w-6xl px-6 py-8")],
                    [render_example_feature(&self.example).map_msg(Msg::Example)],
                ),
                footer(
                    [class(
                        "border-t border-slate-900 py-6 text-center text-xs text-slate-500",
                    )],
                    [text(format!(
                        "{} • App URL: {}",
                        self.config.app_name, self.config.app_url
                    ))],
                ),
            ],
        )
    }
}

pub fn mount_app() {
    Program::mount_to_body(App::new());
}
