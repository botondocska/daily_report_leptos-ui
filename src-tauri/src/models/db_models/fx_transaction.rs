use crate::models::{
    BankToBank, IsDomestic, 
    db_models::{ MarginAccount, Otc, SpotType, TechnFlag, TransactionCompound, TransactionType, 
        data_spot::DataSpot,
        data_forward::{DataForward, EventType}, 
        data_swap::{DataSwap, SwsType},
    }
};
use serde::{Deserialize, Serialize};
use chrono::{NaiveDate, NaiveTime};
use daily_report_macros::{Importable};

pub struct FXTransaction
{
    //+spot properties
    pub report_date: Option<NaiveDate>,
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
    //+forward properties
    pub event_type: Option<EventType>,
    pub maturity_type: Option<String>,
    pub option_fee: Option<f64>,
    //+swap properties
    pub maturity_date: Option<NaiveDate>,
    pub sws_type: Option<SwsType>,
    pub otc: Option<Otc>,
    pub buy_sw: Option<f64>,
    pub sell_sw: Option<f64>,
}

impl From<(DataSpot, NaiveDate)> for FXTransaction {
    fn from((dto, report_date): (DataSpot, NaiveDate)) -> Self {
        Self {
            report_date: Some(report_date),
            value_date: dto.value_date,
            partner_id: dto.partner_id,
            bought_currency_iso: dto.bought_currency_iso,
            buy_amount: dto.buy_amount,
            sold_currency_iso: dto.sold_currency_iso,
            sell_amount: dto.sell_amount,
            is_domestic: dto.is_domestic,
            bank_to_bank: dto.bank_to_bank,
            ref_num: dto.ref_num,
            transaction_type: dto.transaction_type,
            spot_type: dto.spot_type,
            transaction_compound: dto.transaction_compound,
            techn_flag: dto.techn_flag,
            margin_account: dto.margin_account,
            time_stamp: dto.time_stamp,

            event_type: None,
            maturity_type: None,
            option_fee: None,
            maturity_date: None,
            sws_type: None,
            otc: None,
            buy_sw: None,
            sell_sw: None,
        }
    }
}

impl From<(DataForward, NaiveDate)> for FXTransaction {
    fn from((dto, report_date): (DataForward, NaiveDate)) -> Self {
        Self {
            report_date: Some(report_date),
            value_date: dto.value_date,
            bought_currency_iso: dto.bought_currency_iso,
            buy_amount: dto.buy_amount,
            sold_currency_iso: dto.sold_currency_iso,
            sell_amount: dto.sell_amount,
            partner_id: dto.partner_id,
            is_domestic: dto.is_domestic,
            bank_to_bank: dto.bank_to_bank,
            ref_num: dto.ref_num,
            transaction_type: dto.transaction_type,
            spot_type: dto.spot_type,
            transaction_compound: dto.transaction_compound,
            techn_flag: dto.techn_flag,
            margin_account: dto.margin_account,
            time_stamp: dto.time_stamp,    

            event_type: Some(dto.event_type),
            otc: Some(dto.otc),
            maturity_type: Some(dto.maturity_type.to_string()),
            option_fee: Some(dto.option_fee),

            maturity_date: None,
            sws_type: None,
            buy_sw: None,
            sell_sw: None
        }
    }
}

impl From<(DataSwap, NaiveDate)> for FXTransaction {
    fn from((dto, report_date): (DataSwap, NaiveDate)) -> Self {
        Self {
            report_date: Some(report_date),
            value_date: dto.value_date,
            partner_id: dto.partner_id,
            bought_currency_iso: dto.bought_currency_iso,
            buy_amount: dto.buy_amount,
            sold_currency_iso: dto.sold_currency_iso,
            sell_amount: dto.sell_amount,
            is_domestic: dto.is_domestic,
            bank_to_bank: dto.bank_to_bank,
            ref_num: dto.ref_num,
            transaction_type: dto.transaction_type,
            spot_type: dto.spot_type,
            transaction_compound: dto.transaction_compound,
            techn_flag: dto.techn_flag,
            margin_account: dto.margin_account,
            time_stamp:  dto.time_stamp,

            maturity_date: Some(dto.maturity_date),
            sws_type: Some(dto.sws_type),
            otc: Some(dto.otc),
            buy_sw: Some(dto.buy_sw),
            sell_sw: Some(dto.sell_sw),
            //swt_type: dto.swt_type.parse()?
            event_type: None,
            maturity_type: Some(dto.swt_type.to_string()),
            option_fee: None,
        }
    }
}


#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct FXTransactionDto
{
    //+spot properties
    pub report_date: String,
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
    //+forward properties
    pub event_type: Option<String>,
    pub maturity_type: Option<String>,
    pub option_fee: Option<f64>,
    //+swap properties
    pub maturity_date: Option<String>,
    pub sws_type: Option<String>,
    pub otc: Option<String>,
    pub buy_sw: Option<f64>,
    pub sell_sw: Option<f64>,
}

impl From<FXTransaction> for FXTransactionDto {
    fn from(c: FXTransaction) -> Self {
        Self {
            report_date: c.report_date.map(|d| d.to_string()).unwrap_or_default(),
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

            event_type: c.event_type.map(|v| v.to_string()),
            maturity_type: c.maturity_type,
            option_fee: c.option_fee,
            maturity_date: c.maturity_date.map(|v| v.to_string()),
            sws_type: c.sws_type.map(|v| v.to_string()),
            otc: c.otc.map(|v| v.to_string()),
            buy_sw: c.buy_sw,
            sell_sw: c.sell_sw,
        }
    }
}