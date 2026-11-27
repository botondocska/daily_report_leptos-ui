use crate::commands::db::get_pool;
use crate::models::db_models::data_security::{DataSecurity, DataSecurityDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_data_securities(state: State<'_, AppState>) -> Result<Vec<DataSecurityDto>, String> {
    let pool = get_pool(&state)?;
    DataSecurity::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_data_security_by_id(id: i64, state: State<'_, AppState>) -> Result<DataSecurityDto, String> {
    let pool = get_pool(&state)?;
    DataSecurity::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_data_security(dto: DataSecurityDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    DataSecurity::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_data_security(dto: DataSecurityDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataSecurity::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_data_security(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    DataSecurity::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_data_securities_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let data_securities = DataSecurity::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(DataSecurityDto::field_names()).map_err(|e| e.to_string())?;

    for data_security in data_securities {
        let dto = DataSecurityDto::from(data_security);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.value_date,
            dto.transaction_type,
            dto.is_domestic,
            dto.currency_iso,
            dto.security_type,
            dto.issuer,
            dto.maturity_type,
            dto.amount.to_string(),
            dto.maturity_date,
            dto.ref_num.unwrap_or_default(),
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_data_securities_from_csv(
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

    let data_securities: Vec<DataSecurity> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            DataSecurityDto::from_mapped_values(map)
                .and_then(|dto| DataSecurity::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    DataSecurity::insert_many(&pool, data_securities).await
}