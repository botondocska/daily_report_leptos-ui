use crate::models::{IsDomestic, BankToBank, db_models::{TransactionType, SpotType, TransactionCompound, TechnFlag, MarginAccount, Otc}};
use chrono::{NaiveDate, NaiveTime};
use daily_report_macros::{DbModel, Importable, DbEnum};
use serde::{Deserialize, Serialize};

#[derive(Debug, DbModel)]
#[table = "data_swaps"]
pub struct DataSwap {
    #[pk]
    //spot fields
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
    //swap fields
    pub maturity_date: NaiveDate,
    pub sws_type: SwsType,
    pub otc: Otc,
    pub buy_sw: f64,
    pub sell_sw: f64,
    pub swt_type: SwtType
}

#[derive(Debug, DbEnum)]
pub enum SwsType
{
    #[db_value = "R-spot napon belül"]
    R,
    #[db_value = "S-spot napon túl"]
    S
}
#[derive(Debug, DbEnum)]
pub enum SwtType
{
    #[db_value = "R-spot napon belül"]
    R,
    #[db_value = "S-spot napon túl"]
    S,
    #[db_value = "H-Hosszú"]
    H
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct DataSwapDto {
    //spot fields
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
    //swap fields
    pub maturity_date: String,
    pub sws_type: String,
    pub otc: String,
    pub buy_sw: f64,
    pub sell_sw: f64,
    pub swt_type: String
}

impl From<DataSwap> for DataSwapDto {
    fn from(c: DataSwap) -> Self {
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

            maturity_date: c.maturity_date.to_string(),
            sws_type: c.sws_type.to_string(),
            otc: c.otc.to_string(),
            buy_sw: c.buy_sw,
            sell_sw: c.sell_sw,
            swt_type: c.swt_type.to_string()
        }
    }
}

impl TryFrom<DataSwapDto> for DataSwap {
    type Error = String;
    fn try_from(dto: DataSwapDto) -> Result<Self, Self::Error> {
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
            time_stamp:  dto.time_stamp.filter(|s| !s.is_empty())
                .map(|s| NaiveTime::parse_from_str(&s, "%H:%M:%S")
                    .map_err(|_| format!("invalid time_stamp: {}", s)))
                .transpose()?,

            maturity_date: NaiveDate::parse_from_str(
                dto.maturity_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid maturity_date: {}", dto.maturity_date))?,
            sws_type: dto.sws_type.parse()?,
            otc: dto.otc.parse()?,
            buy_sw: dto.buy_sw,
            sell_sw: dto.sell_sw,
            swt_type: dto.swt_type.parse()?
        })
    }
}
