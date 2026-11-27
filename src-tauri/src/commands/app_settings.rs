use crate::commands::db::get_pool;
use crate::models::db_models::app_settings::{AppSettings, AppSettingsDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_app_settings_by_id(id: i64, state: State<'_, AppState>) -> Result<AppSettingsDto, String> {
    let pool = get_pool(&state)?;
    AppSettings::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_app_settings(dto: AppSettingsDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    AppSettings::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_app_settings(dto: AppSettingsDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let model = AppSettings::try_from(dto)?;
    dbg!(&model);
    model.update(&pool).await
}

#[tauri::command]
pub async fn delete_app_settings(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    AppSettings::delete(&pool, id).await
}