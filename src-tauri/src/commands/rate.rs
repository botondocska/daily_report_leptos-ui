use crate::commands::db::get_pool;
use crate::models::db_models::rate::{Rate, RateDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_rates(state: State<'_, AppState>) -> Result<Vec<RateDto>, String> {
    let pool = get_pool(&state)?;
    Rate::get_all(&pool).await.map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_rate_by_id(id: i64, state: State<'_, AppState>) -> Result<RateDto, String> {
    let pool = get_pool(&state)?;
    Rate::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_rate(dto: RateDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    Rate::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_rate(dto: RateDto , state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    Rate::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_rate(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    Rate::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_rates_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let rates = Rate::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(RateDto::field_names()).map_err(|e| e.to_string())?;

    for rate in rates {
        let dto = RateDto::from(rate);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.currency_iso,
            dto.exchange_rate.to_string(),
            dto.unit.to_string(),
            dto.npj_unit.to_string(),
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}


#[tauri::command]
pub async fn import_rates_from_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<Vec<i64>, String> {
    let pool = get_pool(&state)?;

    let mut reader = csv::Reader::from_path(&path).map_err(|e| e.to_string())?;

    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|h| h.to_string())
        .collect();

    let rates: Vec<Rate> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n{}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            RateDto::from_mapped_values(map)
                .and_then(|dto| Rate::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n{}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    Rate::insert_many(&pool, rates).await
}