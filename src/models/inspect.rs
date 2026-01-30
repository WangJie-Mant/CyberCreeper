use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ActiveApp {
    pub process_name: String,
}
