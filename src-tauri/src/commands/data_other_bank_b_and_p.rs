use crate::commands::db::get_pool;
use crate::models::db_models::data_other_bank_b_and_p::{DataOtherBankBAndP, DataOtherBankBAndPDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_data_other_bank_b_and_ps(state: State<'_, AppState>) -> Result<Vec<DataOtherBankBAndPDto>, String> {
    let pool = get_pool(&state)?;
    DataOtherBankBAndP::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_data_other_bank_b_and_p_by_id(id: i64, state: State<'_, AppState>) -> Result<DataOtherBankBAndPDto, String> {
    let pool = get_pool(&state)?;
    DataOtherBankBAndP::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_data_other_bank_b_and_p(dto: DataOtherBankBAndPDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    DataOtherBankBAndP::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_data_other_bank_b_and_p(dto: DataOtherBankBAndPDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataOtherBankBAndP::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_data_other_bank_b_and_p(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataOtherBankBAndP::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_data_other_bank_b_and_ps_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let deposits = DataOtherBankBAndP::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(DataOtherBankBAndPDto::field_names()).map_err(|e| e.to_string())?;

    for deposit in deposits {
        let dto = DataOtherBankBAndPDto::from(deposit);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.bank_to_bank,
            dto.value_date,
            dto.partner_id,
            dto.ref_num,
            dto.transaction_type,
            dto.currency_iso,
            dto.amount.to_string(),
            dto.maturity_date,
            dto.maturity_type,
            dto.is_domestic,
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}


#[tauri::command]
pub async fn import_data_other_bank_b_and_ps_from_csv(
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

    let deposits: Vec<DataOtherBankBAndP> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            DataOtherBankBAndPDto::from_mapped_values(map)
                .and_then(|dto| DataOtherBankBAndP::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    DataOtherBankBAndP::insert_many(&pool, deposits).await
}