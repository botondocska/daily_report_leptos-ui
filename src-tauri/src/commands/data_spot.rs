use crate::commands::db::get_pool;
use crate::models::db_models::data_spot::{DataSpot, DataSpotDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_data_spots(state: State<'_, AppState>) -> Result<Vec<DataSpotDto>, String> {
    let pool = get_pool(&state)?;
    DataSpot::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_data_spot_by_id(id: i64, state: State<'_, AppState>) -> Result<DataSpotDto, String> {
    let pool = get_pool(&state)?;
    DataSpot::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_data_spot(dto: DataSpotDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    DataSpot::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_data_spot(dto: DataSpotDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataSpot::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_data_spot(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataSpot::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_data_spots_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let data_spots = DataSpot::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(DataSpotDto::field_names()).map_err(|e| e.to_string())?;

    for data_spot in data_spots {
        let dto = DataSpotDto::from(data_spot);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.value_date,
            dto.partner_id,
            dto.bought_currency_iso,
            dto.buy_amount.to_string(),
            dto.sold_currency_iso,
            dto.sell_amount.to_string(),
            dto.is_domestic,
            dto.bank_to_bank,
            dto.ref_num.unwrap_or_default(),
            dto.transaction_type,
            dto.spot_type,
            dto.transaction_compound,
            dto.techn_flag,
            dto.margin_account,
            dto.time_stamp.unwrap_or_default(),
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_data_spots_from_csv(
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

    let data_spots: Vec<DataSpot> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            DataSpotDto::from_mapped_values(map)
                .and_then(|dto| DataSpot::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    DataSpot::insert_many(&pool, data_spots).await
}