#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kaggx_core::{
    Dataset, Project, ProjectDraft, create_project, list_datasets, list_projects, open_database,
    register_dataset, update_dataset_analysis,
};
use kaggx_pipeline::analyze_dataset;
use sqlx::SqlitePool;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

struct AppState {
    pool: SqlitePool,
}

#[tauri::command]
async fn list_projects_command(state: State<'_, AppState>) -> Result<Vec<Project>, String> {
    list_projects(&state.pool)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn create_project_command(
    state: State<'_, AppState>,
    draft: ProjectDraft,
) -> Result<Project, String> {
    create_project(&state.pool, &draft)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn list_datasets_command(
    state: State<'_, AppState>,
    project_id: i64,
) -> Result<Vec<Dataset>, String> {
    list_datasets(&state.pool, project_id)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn import_dataset_command(
    state: State<'_, AppState>,
    project_id: i64,
    path: String,
) -> Result<Dataset, String> {
    let path = PathBuf::from(path);
    let dataset = register_dataset(&state.pool, project_id, &path)
        .await
        .map_err(|error| error.to_string())?;
    let analysis = analyze_dataset(&path).map_err(|error| error.to_string())?;
    update_dataset_analysis(&state.pool, dataset.id, &analysis)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
async fn choose_dataset_command(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let file = app
        .dialog()
        .file()
        .add_filter("Dados Kaggle", &["csv", "parquet", "json", "jsonl"])
        .blocking_pick_file();
    Ok(file.map(|path| path.to_string()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir().map_err(std::io::Error::other)?;
            let database_path = data_dir.join("kagglex.sqlite");
            let pool = tauri::async_runtime::block_on(open_database(&database_path))
                .map_err(std::io::Error::other)?;
            app.manage(AppState { pool });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_projects_command,
            create_project_command,
            list_datasets_command,
            import_dataset_command,
            choose_dataset_command
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar a aplicação");
}
