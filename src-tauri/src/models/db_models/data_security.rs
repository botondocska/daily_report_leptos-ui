use crate::models::{IsDomestic};
use daily_report_macros::{DbModel, DbEnum, Importable};
use serde::{Deserialize, Serialize};
use chrono::NaiveDate;

#[derive(Debug, DbModel)]
#[table = "data_securities"]
pub struct DataSecurity {
    #[pk]
    pub id: i64,
    pub value_date: NaiveDate,
    pub transaction_type: TransactionType,
    pub is_domestic: IsDomestic,
    pub currency_iso: String,
    pub security_type: SecurityType,
    pub issuer: Issuer,
    pub maturity_type: MaturityType,
    pub amount: f64,
    pub maturity_date: NaiveDate,
    pub ref_num: Option<String>,             
}

#[derive(Debug, DbEnum)]
pub enum TransactionType
{
    #[db_value = "Eladás"]
    Sale,
    #[db_value = "Kibocsátás"]
    Issuance,
    #[db_value = "Lejárat"]
    Maturity,
    #[db_value = "Vétel"]
    Purchase,
}

#[derive(Debug, DbEnum)]
pub enum SecurityType
{
    #[db_value = "Egyéb"]
    Other,
    #[db_value = "Kötvény"]
    Bond,
    #[db_value = "Részvény"]
    Stock,
}

#[derive(Debug, DbEnum)]
pub enum Issuer
{
    #[db_value = "Idegen"]
    Foreign,
    #[db_value = "Saját"]
    Own,
}

#[derive(Debug, DbEnum)]
pub enum MaturityType
{
    #[db_value = "H-Hosszú"]
    H,
    #[db_value = "S-Rövid:spot napon túl"]
    S
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct DataSecurityDto {
    pub id: Option<i64>,
    pub value_date: String,
    pub transaction_type: String,
    pub is_domestic: String,
    pub currency_iso: String,
    pub security_type: String,
    pub issuer: String,
    pub maturity_type: String,
    pub amount: f64,
    pub maturity_date: String,
    pub ref_num: Option<String>,
}

impl From<DataSecurity> for DataSecurityDto {
    fn from(s: DataSecurity) -> Self {
        Self {
            id: Some(s.id),
            value_date: s.value_date.to_string(),
            transaction_type: s.transaction_type.to_string(),
            is_domestic: s.is_domestic.to_string(),
            currency_iso: s.currency_iso,
            security_type: s.security_type.to_string(),
            issuer: s.issuer.to_string(),
            maturity_type: s.maturity_type.to_string(),
            amount: s.amount,
            maturity_date: s.maturity_date.to_string(),
            ref_num: s.ref_num
        }
    }
}

impl TryFrom<DataSecurityDto> for DataSecurity {
    type Error = String;
    fn try_from(dto: DataSecurityDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            value_date: NaiveDate::parse_from_str(
                dto.value_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid value_date: {}", dto.value_date))?,
            transaction_type: dto.transaction_type.parse()?,
            is_domestic: dto.is_domestic.parse()?,
            currency_iso: dto.currency_iso,
            security_type: dto.security_type.parse()?,
            issuer: dto.issuer.parse()?,
            maturity_type: dto.maturity_type.parse()?,
            amount: dto.amount,
            maturity_date: NaiveDate::parse_from_str(
                dto.maturity_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid maturity_date: {}", dto.maturity_date))?,
            ref_num: dto.ref_num
        })
    }
}
