use crate::models::db_models::{
    MarginAccount, MaturityType, SpotType, TechnFlag, TransactionCompound, TransactionType, Otc,
};
use crate::models::{self, BankToBank, IsDomestic, MnbStandard};
#[tauri::command]
pub fn get_mnb_standard_values() -> Vec<String> {
    MnbStandard::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_is_domestic_values() -> Vec<String> {
    IsDomestic::values().iter().map(|s| s.to_string()).collect()
}

#[tauri::command]
pub fn get_bank_to_bank_values() -> Vec<String> {
    BankToBank::values().iter().map(|s| s.to_string()).collect()
}

#[tauri::command]
pub fn get_spot_type_values() -> Vec<String> {
    SpotType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_transaction_type_values() -> Vec<String> {
    TransactionType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_transaction_compound_values() -> Vec<String> {
    TransactionCompound::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_techn_flag_values() -> Vec<String> {
    TechnFlag::values().iter().map(|s| s.to_string()).collect()
}

#[tauri::command]
pub fn get_margin_account_values() -> Vec<String> {
    MarginAccount::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_maturity_type_values() -> Vec<String> {
    MaturityType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_otc_values() -> Vec<String> {
    Otc::values().iter().map(|s| s.to_string()).collect()
}

#[tauri::command]
pub fn get_deposit_transaction_type_values() -> Vec<String> {
    models::db_models::data_inter_bank_b_and_p::TransactionType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_deposit_maturity_type_values() -> Vec<String> {
    models::db_models::data_inter_bank_b_and_p::MaturityType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_forward_event_type_values() -> Vec<String> {
    models::db_models::data_forward::EventType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_forward_maturity_type_values() -> Vec<String> {
    models::db_models::data_forward::MaturityType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_security_transaction_type_values() -> Vec<String> {
    models::db_models::data_security::TransactionType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_security_security_type_values() -> Vec<String> {
    models::db_models::data_security::SecurityType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_security_issuer_values() -> Vec<String> {
    models::db_models::data_security::Issuer::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_security_maturity_type_values() -> Vec<String> {
    models::db_models::data_security::MaturityType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_stock_stock_title_values() -> Vec<String> {
    models::db_models::data_stock::StockType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_swap_swt_type_values() -> Vec<String> {
    models::db_models::data_swap::SwtType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
pub fn get_swap_sws_type_values() -> Vec<String> {
    models::db_models::data_swap::SwsType::values()
        .iter()
        .map(|s| s.to_string())
        .collect()
}