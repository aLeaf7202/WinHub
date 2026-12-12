mod db;

use db::Database;
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
struct AppStatus {
    version: String,
    db_path: String,
    db_ok: bool,
    journal_mode: String,
}

#[tauri::command]
fn get_app_status(db: State<'_, Database>) -> Result<AppStatus, String> {
    let journal_mode = db.journal_mode()?;
    Ok(AppStatus {
        version: env!("CARGO_PKG_VERSION").to_string(),
        db_path: db.path.display().to_string(),
        db_ok: true,
        journal_mode,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let database = Database::init().expect("failed to initialize WinHub SQLite database");

    tauri::Builder::default()
        .manage(database)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_app_status])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
