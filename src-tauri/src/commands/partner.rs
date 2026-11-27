use crate::commands::db::get_pool;
use crate::models::db_models::partner::{Partner, PartnerDto};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_partners(state: State<'_, AppState>) -> Result<Vec<PartnerDto>, String> {
    let pool = get_pool(&state)?;
    Partner::get_all(&pool)
        .await
        .map(|v| v.into_iter().map(Into::into).collect())
}

#[tauri::command]
pub async fn get_partner_ids(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let pool = get_pool(&state)?;
    let rows = sqlx::query!(
        r#"SELECT partner_id FROM partner"#
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let isos: Vec<String> = rows.into_iter().map(|r| r.partner_id).collect();
    Ok(isos)
}

#[tauri::command]
pub async fn get_partner(id: i64, state: State<'_, AppState>) -> Result<PartnerDto, String> {
    let pool = get_pool(&state)?;
    Partner::get_one(&pool, id).await.map(Into::into)
}

#[tauri::command]
pub async fn insert_partner(dto: PartnerDto, state: State<'_, AppState>) -> Result<i64, String> {
    let pool = get_pool(&state)?;
    Partner::try_from(dto)?.insert(&pool).await
}

#[tauri::command]
pub async fn update_partner(dto: PartnerDto , state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    Partner::try_from(dto)?.update(&pool).await
}

#[tauri::command]
pub async fn delete_partner(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pool = get_pool(&state)?;
    Partner::delete(&pool, id).await
}

#[tauri::command]
pub async fn export_partners_to_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let pool = get_pool(&state)?;
    let partners = Partner::get_all(&pool).await?;

    let mut writer = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;

    // write header using field names from the macro
    writer.write_record(PartnerDto::field_names()).map_err(|e| e.to_string())?;

    for partner in partners {
        let dto = PartnerDto::from(partner);
        writer.write_record(&[
            dto.id.unwrap_or_default().to_string(),
            dto.partner_id,
            dto.partner_name,
            dto.bank_to_bank,
            dto.is_domestic,
            dto.giro.to_string(),
            dto.currency_iso,
            dto.swift,
            dto.telephone_number,
            dto.city,
            dto.postal_code,
            dto.address,
            dto.contact
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}


#[tauri::command]
pub async fn import_partners_from_csv(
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

    let partners: Vec<Partner> = reader
        .records()
        .enumerate()
        .map(|(i, record)| {
            let record = record.map_err(|e| format!("{}. Sor:\n{}", i + 1, e))?;

            let map: std::collections::HashMap<String, String> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();

            PartnerDto::from_mapped_values(map)
                .and_then(|dto| Partner::try_from(dto))
                .map_err(|e| format!("{}. Sor:\n{}", i + 1, e))
        })
        .collect::<Result<_, _>>()?;

    Partner::insert_many(&pool, partners).await
}