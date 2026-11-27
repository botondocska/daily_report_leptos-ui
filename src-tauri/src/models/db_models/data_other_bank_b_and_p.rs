use crate::models::{BankToBank, IsDomestic};
use chrono::NaiveDate;
use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};
use crate::models::db_models::data_inter_bank_b_and_p::{MaturityType, TransactionType};

#[derive(Debug, DbModel)]
#[table = "data_other_bank_b_and_ps"]
pub struct DataOtherBankBAndP {
    #[pk]
    pub id: i64,
    pub bank_to_bank: BankToBank,
    pub value_date: NaiveDate,
    pub partner_id: String,
    pub ref_num: String,
    pub transaction_type: TransactionType,
    pub currency_iso: String,
    pub amount: f64,
    pub maturity_date: NaiveDate,
    pub maturity_type: MaturityType,
    pub is_domestic: IsDomestic,
}

// This is what crosses the Tauri bridge
#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct DataOtherBankBAndPDto {
    pub id: Option<i64>,
    pub bank_to_bank: String,
    pub value_date: String,
    pub partner_id: String,
    pub ref_num: String,
    pub transaction_type: String,
    pub currency_iso: String,
    pub amount: f64,
    pub maturity_date: String,
    pub maturity_type: String, 
    pub is_domestic: String,
}

impl From<DataOtherBankBAndP> for DataOtherBankBAndPDto {
    fn from(d: DataOtherBankBAndP) -> Self {
        Self {
            id: Some(d.id),
            bank_to_bank: d.bank_to_bank.to_string(),
            value_date: d.value_date.to_string(),
            partner_id: d.partner_id,
            ref_num: d.ref_num,
            transaction_type: d.transaction_type.to_string(),
            currency_iso: d.currency_iso,
            amount: d.amount,
            maturity_date: d.maturity_date.to_string(),
            maturity_type: d.maturity_type.to_string(),
            is_domestic: d.is_domestic.to_string(),
        }
    }
}

// From DataOtherBankBAndPDto → DataOtherBankBAndP (for receiving from frontend)
impl TryFrom<DataOtherBankBAndPDto> for DataOtherBankBAndP {
    type Error = String;
    fn try_from(dto: DataOtherBankBAndPDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            bank_to_bank: dto.bank_to_bank.parse()?,
            value_date: NaiveDate::parse_from_str(
                dto.value_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid value_date: {}", dto.value_date))?,
            partner_id: dto.partner_id,
            ref_num: dto.ref_num,
            transaction_type: dto.transaction_type.parse()?,
            currency_iso: dto.currency_iso,
            amount: dto.amount,
            maturity_date: NaiveDate::parse_from_str(
                dto.maturity_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid maturity_date: {}", dto.maturity_date))?,
            maturity_type: dto.maturity_type.parse()?,
            is_domestic: dto.is_domestic.parse()?,
        })
    }
}
