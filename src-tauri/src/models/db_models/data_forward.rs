use crate::models::{BankToBank, IsDomestic};
use crate::models::db_models::{MarginAccount, Otc, SpotType, TechnFlag, TransactionCompound, TransactionType};
use daily_report_macros::{DbEnum, DbModel, Importable};
use serde::{Deserialize, Serialize};
use chrono::{NaiveDate,NaiveTime};

#[derive(Debug, DbModel)]
#[table = "data_forwards"]
pub struct DataForward {
    #[pk]
    pub id: i64,
    pub event_type: EventType,
    pub value_date: NaiveDate,
    pub bought_currency_iso: String,
    pub buy_amount: f64,
    pub sold_currency_iso: String,
    pub sell_amount: f64,
    pub partner_id: String,
    pub is_domestic: IsDomestic,
    pub bank_to_bank: BankToBank,
    pub ref_num: Option<String>,
    pub otc: Otc,
    pub maturity_type: MaturityType,
    pub option_fee: f64,
    pub transaction_type: TransactionType,
    pub spot_type: SpotType,
    pub transaction_compound: TransactionCompound,
    pub techn_flag: TechnFlag,
    pub margin_account: MarginAccount,
    pub time_stamp: Option<NaiveTime>,
}

#[derive(Debug, DbEnum)]
pub enum MaturityType
{
    #[db_value = "H-Hosszú"]
    H,
    #[db_value = "S-Rövid:spot napon túl"]
    S
}
#[derive(Debug, DbEnum)]
pub enum EventType
{
    #[db_value = "OE-Opció eladás/kiírás -kötelezettség"]
    OE,
    #[db_value = "OV-Opció vétel -jog"]
    OV,
    #[db_value = "TM-Termin"]
    TM 
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct DataForwardDto {
    pub id: Option<i64>,
    pub event_type: String,
    pub value_date: String,
    pub bought_currency_iso: String,
    pub buy_amount: f64,
    pub sold_currency_iso: String,
    pub sell_amount: f64,
    pub partner_id: String,
    pub is_domestic: String,
    pub bank_to_bank: String,
    pub ref_num: Option<String>,
    pub otc: String,
    pub maturity_type: String,
    pub option_fee: f64,
    pub transaction_type: String,
    pub spot_type: String,
    pub transaction_compound: String,
    pub techn_flag: String,
    pub margin_account: String,
    pub time_stamp: Option<String>,
}

impl From<DataForward> for DataForwardDto {
    fn from(f: DataForward) -> Self {
        Self {
            id: Some(f.id),
            event_type: f.event_type.to_string(),
            value_date: f.value_date.to_string(),
            bought_currency_iso: f.bought_currency_iso,
            buy_amount: f.buy_amount,
            sold_currency_iso: f.sold_currency_iso,
            sell_amount: f.sell_amount,
            partner_id: f.partner_id,
            is_domestic: f.is_domestic.to_string(),
            bank_to_bank: f.bank_to_bank.to_string(),
            ref_num: f.ref_num,
            otc: f.otc.to_string(),
            maturity_type: f.maturity_type.to_string(),
            option_fee: f.option_fee,
            transaction_type: f.transaction_type.to_string(),
            spot_type: f.spot_type.to_string(),
            transaction_compound: f.transaction_compound.to_string(),
            techn_flag: f.techn_flag.to_string(),
            margin_account: f.margin_account.to_string(),
            time_stamp: f.time_stamp.map(|t| t.format("%H:%M:%S").to_string()),       
        }
    }
}

impl TryFrom<DataForwardDto> for DataForward {
    type Error = String;
    fn try_from(dto: DataForwardDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            event_type: dto.event_type.parse()?,
            value_date: NaiveDate::parse_from_str(
                dto.value_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid value_date: {}", dto.value_date))?,
            bought_currency_iso: dto.bought_currency_iso,
            buy_amount: dto.buy_amount,
            sold_currency_iso: dto.sold_currency_iso,
            sell_amount: dto.sell_amount,
            partner_id: dto.partner_id,
            is_domestic: dto.is_domestic.parse()?,
            bank_to_bank: dto.bank_to_bank.parse()?,
            ref_num: dto.ref_num,
            otc: dto.otc.parse()?,
            maturity_type: dto.maturity_type.parse()?,
            option_fee: dto.option_fee,
            transaction_type: dto.transaction_type.parse()?,
            spot_type: dto.spot_type.parse()?,
            transaction_compound: dto.transaction_compound.parse()?,
            techn_flag: dto.techn_flag.parse()?,
            margin_account: dto.margin_account.parse()?,
            time_stamp: dto.time_stamp
                .filter(|s| !s.is_empty())
                .map(|s| chrono::NaiveTime::parse_from_str(&s, "%H:%M:%S")
                    .map_err(|_| format!("invalid time_stamp: {}", s)))
                .transpose()?,
        })
    }
}