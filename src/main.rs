mod handlers;
mod models;

use handlers::inspect;
use models::inspect::ActiveApp;

fn main() {
    let app = ActiveApp {
        process_name: inspect::get_active_app_name().unwrap_or("Unknown".to_string()),
    };

    let json = serde_json::to_string(&app).unwrap();
    println!("{}", json);
}
