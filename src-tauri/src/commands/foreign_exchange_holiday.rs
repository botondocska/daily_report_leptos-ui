use crate::commands::db::get_pool;
use crate::models::db_models::foreign_exchange_holiday::{
    ForeignExchangeHoliday, ForeignExchangeHolidayDto,
};
use crate::{services, AppState};
use tauri::State;

#[tauri::command]
pub async fn get_foreign_exchange_holidays(
    state: State<'_, AppState>,
) -> Result<Vec<ForeignExchangeHolidayDto>, String> {
    let pool = get_pool(&state)?;
    ForeignExchangeHoliday::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_foreign_exchange_holiday(
    id: i64,
    state: State<'_, AppState>,
) -> Result<ForeignExchangeHolidayDto, String> {
    let pool = get_pool(&state)?;
    ForeignExchangeHoliday::get_one(&pool, id)
        .await
        .map(Into::into)
}

#[tauri::command]
pub async fn insert_foreign_exchange_holiday(
    dto: ForeignExchangeHolidayDto,
    state: State<'_, AppState>,
) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    ForeignExchangeHoliday::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_foreign_exchange_holiday(
    dto: ForeignExchangeHolidayDto,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    ForeignExchangeHoliday::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_foreign_exchange_holiday(
    id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    ForeignExchangeHoliday::delete(&pool, id).await
}

#[tauri::command]
pub async fn get_holidays_for_currency(
    iso: &str,
    state: State<'_, AppState>,
) -> Result<Vec<ForeignExchangeHolidayDto>, String> {
    let pool = get_pool(&state)?;
    services::foreign_exchange_holiday::get_holidays_for_currency(&pool, iso)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}
