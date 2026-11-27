use crate::commands::db::get_pool;
use crate::models::db_models::data_forward::{DataForward, DataForwardDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_data_forwards(state: State<'_, AppState>) -> Result<Vec<DataForwardDto>, String> {
    let pool = get_pool(&state)?;
    DataForward::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_data_forward_by_id(id: i64, state: State<'_, AppState>) -> Result<DataForwardDto, String> {
    let pool = get_pool(&state)?;
    DataForward::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_data_forward(dto: DataForwardDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    DataForward::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_data_forward(dto: DataForwardDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataForward::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_data_forward(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataForward::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_data_forwards_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let forwards = DataForward::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(DataForwardDto::field_names()).map_err(|e| e.to_string())?;

    for forward in forwards {
        let dto = DataForwardDto::from(forward);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.event_type,
            dto.value_date,
            dto.bought_currency_iso,
            dto.buy_amount.to_string(),
            dto.sold_currency_iso,
            dto.sell_amount.to_string(),
            dto.partner_id,
            dto.is_domestic,
            dto.bank_to_bank,
            dto.ref_num.unwrap_or_default(),
            dto.otc,
            dto.maturity_type,
            dto.option_fee.to_string(),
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
pub async fn import_data_forwards_from_csv(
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

    let forwards: Vec<DataForward> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            DataForwardDto::from_mapped_values(map)
                .and_then(|dto| DataForward::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    DataForward::insert_many(&pool, forwards).await
}