// commands/report_stock.rs

use crate::commands::db::get_pool;
use crate::models::{IsDomestic, db_models::{
    report_stock::{ReportStock, StockCode, get_del_sign_spot, get_del_sign_inter_bank, 
                   get_del_sign_other_bank, get_del_sign_security},
    data_spot::DataSpot,
    data_swap::DataSwap,
    data_inter_bank_b_and_p::DataInterBankBAndP,
    data_other_bank_b_and_p::DataOtherBankBAndP,
    data_security::DataSecurity,
    data_stock::DataStock,
}};
use crate::AppState;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use tauri::State;

// intermediate flat record, stays in memory only
struct CurrentCf {
    currency_id: String,
    stock_code: StockCode,
    is_domestic: IsDomestic,
    amount: f64,
}

#[tauri::command]
pub async fn get_report_stocks(
    is_domestic: bool,
    state: State<'_, AppState>,
) -> Result<Vec<ReportStock>, String> {
    let pool = get_pool(&state)?;

    let filter = match is_domestic {
        true => IsDomestic::Domestic,
        false => IsDomestic::Foreign,
    };

    // fetch exchange rates: currency_iso -> rate_to_huf
    let rates: HashMap<String, f64> = sqlx::query!("SELECT currency_iso, exchange_rate FROM rate")
        .fetch_all(&pool)
        .await
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|r| (r.currency_iso, r.exchange_rate / 1000.0))
        .collect();

    let to_huf = |currency: &str| -> f64 {
        *rates.get(currency).unwrap_or(&1.0)
    };

    let mut cfs: Vec<CurrentCf> = Vec::new();

    // --- DataSpot ---
    let spots = DataSpot::get_all(&pool).await.map_err(|e| e.to_string())?;
    for s in spots {
        let entry = get_del_sign_spot(&s.transaction_type);
        // bought leg
        cfs.push(CurrentCf {
            currency_id: s.bought_currency_iso.clone(),
            stock_code: entry.stock_code,
            is_domestic: s.is_domestic.clone(),
            amount: s.buy_amount * to_huf(&s.bought_currency_iso) * entry.sign,
        });
        // sold leg (opposite sign)
        cfs.push(CurrentCf {
            currency_id: s.sold_currency_iso.clone(),
            stock_code: StockCode::Spot,
            is_domestic: s.is_domestic.clone(),
            amount: s.sell_amount * to_huf(&s.sold_currency_iso) * -entry.sign,
        });
    }

    // --- DataSwap near leg ---
    let swaps = DataSwap::get_all(&pool).await.map_err(|e| e.to_string())?;
    for s in &swaps {
        let entry = get_del_sign_spot(&s.transaction_type);
        cfs.push(CurrentCf {
            currency_id: s.bought_currency_iso.clone(),
            stock_code: StockCode::Spot,
            is_domestic: s.is_domestic.clone(),
            amount: s.buy_amount * to_huf(&s.bought_currency_iso) * entry.sign,
        });
        cfs.push(CurrentCf {
            currency_id: s.sold_currency_iso.clone(),
            stock_code: StockCode::Spot,
            is_domestic: s.is_domestic.clone(),
            amount: s.sell_amount * to_huf(&s.sold_currency_iso) * -entry.sign,
        });
    }

    // --- DataSwap far leg ---
    for s in &swaps {
        let entry = get_del_sign_spot(&s.transaction_type);
        cfs.push(CurrentCf {
            currency_id: s.bought_currency_iso.clone(),
            stock_code: StockCode::Spot,
            is_domestic: s.is_domestic.clone(),
            amount: s.buy_amount * to_huf(&s.bought_currency_iso) * -entry.sign,
        });
        cfs.push(CurrentCf {
            currency_id: s.sold_currency_iso.clone(),
            stock_code: StockCode::Spot,
            is_domestic: s.is_domestic.clone(),
            amount: s.sell_amount * to_huf(&s.sold_currency_iso) * entry.sign,
        });
    }

    // --- DataInterBankBAndP ---
    let inter_banks = DataInterBankBAndP::get_all(&pool).await.map_err(|e| e.to_string())?;
    for b in inter_banks {
        let entry = get_del_sign_inter_bank(&b.transaction_type, &b.maturity_type);
        cfs.push(CurrentCf {
            currency_id: b.currency_iso.clone(),
            stock_code: entry.stock_code,
            is_domestic: b.is_domestic,
            amount: b.amount * to_huf(&b.currency_iso) * entry.sign,
        });
    }

    // --- DataOtherBankBAndP ---
    let other_banks = DataOtherBankBAndP::get_all(&pool).await.map_err(|e| e.to_string())?;
    for b in other_banks {
        let entry = get_del_sign_other_bank(&b.transaction_type, &b.maturity_type);
        cfs.push(CurrentCf {
            currency_id: b.currency_iso.clone(),
            stock_code: entry.stock_code,
            is_domestic: b.is_domestic,
            amount: b.amount * to_huf(&b.currency_iso) * entry.sign,
        });
    }

    // --- DataSecurity ---
    let securities = DataSecurity::get_all(&pool).await.map_err(|e| e.to_string())?;
    for s in securities {
        let entry = get_del_sign_security(&s.transaction_type, &s.issuer);
        cfs.push(CurrentCf {
            currency_id: s.currency_iso.clone(),
            stock_code: entry.stock_code,
            is_domestic: s.is_domestic,
            amount: s.amount * to_huf(&s.currency_iso) * entry.sign,
        });
    }

    // --- DataStock ---
    let stocks = DataStock::get_all(&pool).await.map_err(|e| e.to_string())?;
    for s in stocks {
        cfs.push(CurrentCf {
            currency_id: s.currency_iso.clone(),
            stock_code: StockCode::from(&s.stock_title),
            is_domestic: s.is_domestic,
            amount: s.amount * to_huf(&s.currency_iso),
        });
    }

    // --- aggregate filtered by is_domestic ---
    let mut map: HashMap<String, ReportStock> = HashMap::new();
    for cf in cfs.into_iter().filter(|cf| cf.is_domestic == filter) {
        let row = map.entry(cf.currency_id.clone())
            .or_insert_with(|| ReportStock::new(cf.currency_id.clone()));
        row.add_to_stock_code(&cf.stock_code, cf.amount);
    }

    let mut result: Vec<ReportStock> = map.into_values().collect();
    result.sort_by(|a, b| a.currency_id.cmp(&b.currency_id));
    eprintln!("result: {:#?}", result);
    Ok(result)
}


#[tauri::command]
pub async fn export_report_stocks_to_csv(
    is_domestic: bool,
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let report_stocks = get_report_stocks(is_domestic, state).await?;

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .map_err(|e| e.to_string())?;

    file.write_all(b"\xEF\xBB\xBF").map_err(|e| e.to_string())?;

    let mut writer = csv::Writer::from_writer(file);

    // write header using field names from the macro
    writer.write_record(ReportStock::field_names()).map_err(|e| e.to_string())?;
    for row in report_stocks {
        writer.write_record(&[
            row.currency_id,
            row.nostro.to_string(),
            row.bkr.to_string(),
            row.bkh.to_string(),
            row.fkr.to_string(),
            row.fkh.to_string(),
            row.epk.to_string(),
            row.ele.to_string(),
            row.penztar.to_string(),
            row.lorob.to_string(),
            row.loroe.to_string(),
            row.bfr.to_string(),
            row.bfh.to_string(),
            row.ffr.to_string(),
            row.ffh.to_string(),
            row.ept.to_string(),
            row.elf.to_string(),
            row.devtoke.to_string(),
        ]).map_err(|e| e.to_string())?;
    }

    writer.flush().map_err(|e| e.to_string())
}
