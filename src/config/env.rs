#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub app_name: &'static str,
    pub app_url: &'static str,
    pub api_base_url: &'static str,
}

impl AppConfig {
    #[must_use]
    pub const fn from_env() -> Self {
        Self {
            app_name: match option_env!("VITE_APP_NAME") {
                Some(v) => v,
                None => "Sauron Template",
            },
            app_url: match option_env!("VITE_APP_URL") {
                Some(v) => v,
                None => "http://localhost:5000",
            },
            api_base_url: match option_env!("VITE_API_BASE_URL") {
                Some(v) => v,
                None => "http://localhost:8000/api",
            },
        }
    }
}
