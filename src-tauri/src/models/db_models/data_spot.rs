use crate::models::{IsDomestic, BankToBank, db_models::{TransactionType, SpotType, TransactionCompound, TechnFlag, MarginAccount}};
use chrono::{NaiveDate, NaiveTime};
use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};

#[derive(Debug, DbModel)]
#[table = "data_spots"]
pub struct DataSpot {
    #[pk]
    pub id: i64,
    pub value_date: NaiveDate,
    pub partner_id: String,
    pub bought_currency_iso: String,
    pub buy_amount: f64,
    pub sold_currency_iso: String,
    pub sell_amount: f64,
    pub is_domestic: IsDomestic,
    pub bank_to_bank: BankToBank,
    pub ref_num: Option<String>,
    pub transaction_type: TransactionType,
    pub spot_type: SpotType,
    pub transaction_compound: TransactionCompound,
    pub techn_flag: TechnFlag,
    pub margin_account: MarginAccount,
    pub time_stamp: Option<NaiveTime>,
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct DataSpotDto {
    pub id: Option<i64>,
    pub value_date: String,
    pub partner_id: String,
    pub bought_currency_iso: String,
    pub buy_amount: f64,
    pub sold_currency_iso: String,
    pub sell_amount: f64,
    pub is_domestic: String,
    pub bank_to_bank: String,
    pub ref_num: Option<String>,
    pub transaction_type: String,
    pub spot_type: String,
    pub transaction_compound: String,
    pub techn_flag: String,
    pub margin_account: String,
    pub time_stamp: Option<String>,
}

impl From<DataSpot> for DataSpotDto {
    fn from(c: DataSpot) -> Self {
        Self {
            id: Some(c.id),
            value_date: c.value_date.to_string(),
            partner_id: c.partner_id,
            bought_currency_iso: c.bought_currency_iso,
            buy_amount: c.buy_amount,
            sold_currency_iso: c.sold_currency_iso,
            sell_amount: c.sell_amount,
            is_domestic: c.is_domestic.to_string(),
            bank_to_bank: c.bank_to_bank.to_string(),
            ref_num: c.ref_num,
            transaction_type: c.transaction_type.to_string(),
            spot_type: c.spot_type.to_string(),
            transaction_compound: c.transaction_compound.to_string(),
            techn_flag: c.techn_flag.to_string(),
            margin_account: c.margin_account.to_string(),
            time_stamp: c.time_stamp.map(|t| t.format("%H:%M:%S").to_string()),
        }
    }
}

impl TryFrom<DataSpotDto> for DataSpot {
    type Error = String;
    fn try_from(dto: DataSpotDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            value_date: NaiveDate::parse_from_str(
                dto.value_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid value_date: {}", dto.value_date))?,
            partner_id: dto.partner_id,
            bought_currency_iso: dto.bought_currency_iso,
            buy_amount: dto.buy_amount,
            sold_currency_iso: dto.sold_currency_iso,
            sell_amount: dto.sell_amount,
            is_domestic: dto.is_domestic.parse()?,
            bank_to_bank: dto.bank_to_bank.parse()?,
            ref_num: dto.ref_num,
            transaction_type: dto.transaction_type.parse()?,
            spot_type: dto.spot_type.parse()?,
            transaction_compound: dto.transaction_compound.parse()?,
            techn_flag: dto.techn_flag.parse()?,
            margin_account: dto.margin_account.parse()?,
            time_stamp: dto.time_stamp.filter(|s| !s.is_empty())
                .map(|s| chrono::NaiveTime::parse_from_str(&s, "%H:%M:%S")
                    .map_err(|_| format!("invalid time_stamp: {}", s)))
                .transpose()?,
        })
    }
}