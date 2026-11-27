use crate::{db, AppState};
use tauri::State;
use tauri::{AppHandle, Manager};
use tauri_plugin_store::StoreExt;

pub fn get_pool(state: &State<'_, AppState>) -> Result<sqlx::SqlitePool, String> {
    let guard = state.pool.read().map_err(|e| e.to_string())?;
    guard
        .as_ref()
        .ok_or("No database connected".to_string())
        .cloned()
}

#[tauri::command]
pub async fn is_database_connected(state: State<'_, AppState>) -> Result<bool, String> {
    let guard = state.pool.read().map_err(|e| e.to_string())?;
    Ok(guard.is_some())
}

#[tauri::command]
pub async fn get_default_db_folder(app: AppHandle) -> Result<String, String> {
    app.path()
        .app_data_dir()
        .map(|dir| {
            let _ = std::fs::create_dir_all(&dir);
            dir.to_string_lossy().to_string()
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_or_init_db_paths(app: AppHandle) -> Vec<String> {
    let store = match app.store("store.json") {
        Ok(s) => s,
        Err(_) => return vec![],
    };

    let paths: Vec<String> = store
        .get("db_paths")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();

    if !paths.is_empty() {
        return paths;
    }

    let default_path = match app.path().app_data_dir() {
        Ok(dir) => {
            let _ = std::fs::create_dir_all(&dir);
            dir.join("dailyreport.db").to_string_lossy().to_string()
        }
        Err(_) => return vec![],
    };

    let defaults = vec![default_path];
    store.set("db_paths", serde_json::to_value(&defaults).unwrap());
    let _ = store.save();
    defaults
}

#[tauri::command]
pub async fn get_saved_db_paths(app: AppHandle) -> Vec<String> {
    let store = match app.store("store.json") {
        Ok(s) => s,
        Err(_) => return vec![],
    };

    store
        .get("db_paths")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn remove_db_path(app: AppHandle, db_path: String) -> Result<(), String> {
    remove_path(&app, &db_path)
}

#[tauri::command]
pub async fn create_database(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    folder_path: String,
) -> Result<String, String> {
    let db_path = std::path::Path::new(&folder_path)
        .join("dailyreport.db")
        .to_string_lossy()
        .to_string();

    let pool = db::create_db(&db_path).await?;

    save_path(&app, &db_path)?;

    let mut w = state.pool.write().map_err(|e| e.to_string())?;
    *w = Some(pool);

    Ok(db_path)
}

#[tauri::command]
pub async fn connect_database(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    db_path: String,
) -> Result<usize, String> {
    let (pool, migrations_applied) = match db::connect_db(&db_path).await {
        Ok(result) => result,
        Err(e) => {
            if !std::path::Path::new(&db_path).exists() {
                remove_path(&app, &db_path)?;
            }
            return Err(e);
        }
    };

    save_path(&app, &db_path)?;

    let mut w = state.pool.write().map_err(|e| e.to_string())?;
    *w = Some(pool);

    let mut path_w = state.connected_path.write().map_err(|e| e.to_string())?;
    *path_w = Some(db_path);

    Ok(migrations_applied)
}

fn save_path(app: &AppHandle, db_path: &str) -> Result<(), String> {
    let store = app.store("store.json").map_err(|e| e.to_string())?;

    let mut paths: Vec<String> = store
        .get("db_paths")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();

    paths.retain(|p| p != db_path);
    paths.insert(0, db_path.to_string());
    paths.truncate(10);

    store.set("db_paths", serde_json::to_value(&paths).unwrap());
    store.save().map_err(|e| e.to_string())
}

fn remove_path(app: &AppHandle, db_path: &str) -> Result<(), String> {
    let store = app.store("store.json").map_err(|e| e.to_string())?;

    let mut paths: Vec<String> = store
        .get("db_paths")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();

    paths.retain(|p| p != db_path);

    store.set("db_paths", serde_json::to_value(&paths).unwrap());
    store.save().map_err(|e| e.to_string())
}
