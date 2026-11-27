use crate::commands::db::get_pool;
use crate::models::db_models::currency::{Currency, CurrencyDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_currencies(state: State<'_, AppState>) -> Result<Vec<CurrencyDto>, String> {
    let pool = get_pool(&state)?;
    Currency::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_currency_isos(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let pool = get_pool(&state)?;
    //get the list of currency ISOs for the dropdown using sqlx query
    let rows = sqlx::query!(
        r#"SELECT iso FROM currency"#
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let isos: Vec<String> = rows.into_iter().map(|r| r.iso).collect();
    Ok(isos)
}
#[tauri::command]
pub async fn get_currency(id: i64, state: State<'_, AppState>) -> Result<CurrencyDto, String> {
    let pool = get_pool(&state)?;
    Currency::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_currency(dto: CurrencyDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    Currency::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_currency(dto: CurrencyDto, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    Currency::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_currency(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    Currency::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_currencies_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let currencies = Currency::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(CurrencyDto::field_names()).map_err(|e| e.to_string())?;

    for currency in currencies {
        let dto = CurrencyDto::from(currency);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.iso,
            dto.description,
            dto.unit.to_string(),
            dto.npj_unit.to_string(),
            dto.mnb_standard,
            dto.download_key,
            dto.download_unit.to_string(),
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn import_currencies_from_csv(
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

    let currencies: Vec<Currency> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n {}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            CurrencyDto::from_mapped_values(map)
                .and_then(|dto| Currency::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n {}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    Currency::insert_many(&pool, currencies).await
}