use crate::commands::db::get_pool;
use crate::models::db_models::{
    data_spot::DataSpot, 
    data_forward::DataForward,
    data_swap::DataSwap,
    fx_transaction::{FXTransaction, FXTransactionDto}
};
use chrono::NaiveDate;
use std::fs::OpenOptions;
use std::io::Write;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_fx_transactions(report_date: String, state: State<'_, AppState>) -> Result<Vec<FXTransactionDto>, String> {
    let pool = get_pool(&state)?;

    let report_date = NaiveDate::parse_from_str(
                &report_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid value_date: {}", report_date))?;

    let spots = DataSpot::get_all(&pool)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|s| FXTransaction::from((s, report_date)));

    let forwards = DataForward::get_all(&pool)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|f| FXTransaction::from((f, report_date)));

    let swaps = DataSwap::get_all(&pool)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|s| FXTransaction::from((s, report_date)));

    let result = spots
        .chain(forwards)
        .chain(swaps)
        .map(FXTransactionDto::from)
        .collect();

    Ok(result)
}

#[tauri::command]
pub async fn export_fx_transactions_to_csv(
    report_date: String,
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let fx_transactions = get_fx_transactions(report_date, state).await?;

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .map_err(|e| e.to_string())?;

    file.write_all(b"\xEF\xBB\xBF").map_err(|e| e.to_string())?;

    let mut writer = csv::Writer::from_writer(file);

    // write header using field names from the macro
    writer.write_record(FXTransactionDto::field_names()).map_err(|e| e.to_string())?;
    for dto in fx_transactions {
        writer.write_record(&[
            dto.report_date,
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

            dto.event_type.unwrap_or_default(),
            dto.maturity_type.unwrap_or_default(),
            dto.option_fee.map_or(String::new(), |v| v.to_string()),
            dto.maturity_date.unwrap_or_default(),
            dto.sws_type.unwrap_or_default(),
            dto.otc.unwrap_or_default(),
            dto.buy_sw.map_or(String::new(), |v| v.to_string()),
            dto.sell_sw.map_or(String::new(), |v| v.to_string()),
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}
