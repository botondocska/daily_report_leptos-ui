use crate::models::IsDomestic;
use chrono::NaiveDate;
use daily_report_macros::{DbEnum, DbModel, Importable};
use serde::{Deserialize, Serialize};

#[derive(Debug, DbModel)]
#[table = "data_inter_bank_b_and_ps"]
pub struct DataInterBankBAndP {
    #[pk]
    pub id: i64,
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
pub struct DataInterBankBAndPDto {
    pub id: Option<i64>,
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

#[derive(Debug, DbEnum)]
pub enum MaturityType {
    #[db_value = "H-Hosszú"]
    Long,
    #[db_value = "R-Rövid"]
    Short,
}

#[derive(Debug, DbEnum)]
pub enum TransactionType {
    #[db_value = "Felvét"]
    Withdrawal,
    #[db_value = "Felvét törlesztés"]
    WithdrawalRepayment,
    #[db_value = "Kihelyezés"]
    Disbursement,
    #[db_value = "Kihelyezés visszahívás"]
    DisbursementRecall,
}

impl From<DataInterBankBAndP> for DataInterBankBAndPDto {
    fn from(d: DataInterBankBAndP) -> Self {
        Self {
            id: Some(d.id),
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

// From DataInterBankBAndPDto → DataInterBankBAndP (for receiving from frontend)
impl TryFrom<DataInterBankBAndPDto> for DataInterBankBAndP {
    type Error = String;
    fn try_from(dto: DataInterBankBAndPDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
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
