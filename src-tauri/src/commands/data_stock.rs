use crate::commands::db::get_pool;
use crate::models::db_models::data_stock::{DataStock, DataStockDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_data_stocks(state: State<'_, AppState>) -> Result<Vec<DataStockDto>, String> {
    let pool = get_pool(&state)?;
    DataStock::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_data_stock_by_id(id: i64, state: State<'_, AppState>) -> Result<DataStockDto, String> {
    let pool = get_pool(&state)?;
    DataStock::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_data_stock(dto: DataStockDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    DataStock::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_data_stock(dto: DataStockDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataStock::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_data_stock(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataStock::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_data_stocks_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let data_stocks = DataStock::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(DataStockDto::field_names()).map_err(|e| e.to_string())?;

    for data_stock in data_stocks {
        let dto = DataStockDto::from(data_stock);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.value_date,
            dto.amount.to_string(),
            dto.is_domestic.to_string(),
            dto.currency_iso,
            dto.stock_title,
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_data_stocks_from_csv(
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

    let data_stocks: Vec<DataStock> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            DataStockDto::from_mapped_values(map)
                .and_then(|dto| DataStock::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    DataStock::insert_many(&pool, data_stocks).await
}