mod commands;
mod merge_state;

use merge_state::MergeSession;
use std::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(None::<MergeSession>))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::read_kicad_file,
            commands::get_file_type,
            commands::start_merge,
            commands::resolve_conflict,
            commands::save_merge,
            commands::get_merge_summary,
            commands::open_repo,
            commands::list_commits,
            commands::commit_files,
            commands::list_changed_files,
            commands::start_repo_merge,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
