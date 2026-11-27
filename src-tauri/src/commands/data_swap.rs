use crate::commands::db::get_pool;
use crate::models::db_models::data_swap::{DataSwap, DataSwapDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_data_swaps(state: State<'_, AppState>) -> Result<Vec<DataSwapDto>, String> {
    let pool = get_pool(&state)?;
    DataSwap::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_data_swap_by_id(id: i64, state: State<'_, AppState>) -> Result<DataSwapDto, String> {
    let pool = get_pool(&state)?;
    DataSwap::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_data_swap(dto: DataSwapDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    DataSwap::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_data_swap(dto: DataSwapDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataSwap::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_data_swap(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataSwap::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_data_swaps_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let data_swaps = DataSwap::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(DataSwapDto::field_names()).map_err(|e| e.to_string())?;

    for data_swap in data_swaps {
        let dto = DataSwapDto::from(data_swap);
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

            dto.maturity_date,
            dto.sws_type,
            dto.otc,
            dto.buy_sw.to_string(),
            dto.sell_sw.to_string(),
            dto.swt_type
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_data_swaps_from_csv(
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

    let data_swaps: Vec<DataSwap> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            DataSwapDto::from_mapped_values(map)
                .and_then(|dto| DataSwap::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    DataSwap::insert_many(&pool, data_swaps).await
}