// models/db_models/report_stock.rs
use crate::models::db_models::{
    TransactionType,
    data_stock::StockType,
    data_forward::{MaturityType},
    data_swap::SwsType,
    data_security::{Issuer, TransactionType as SecurityTrnType},
    data_inter_bank_b_and_p::{MaturityType as DepositMatType, TransactionType as DepositTrnType},
};


use serde::{Deserialize, Serialize};
use daily_report_macros::Importable;

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct ReportStock {
    pub currency_id: String,
    pub nostro: f64,
    pub bkr: f64,
    pub bkh: f64,
    pub fkr: f64,
    pub fkh: f64,
    pub epk: f64,
    pub ele: f64,
    pub penztar: f64,
    pub lorob: f64,
    pub loroe: f64,
    pub bfr: f64,
    pub bfh: f64,
    pub ffr: f64,
    pub ffh: f64,
    pub ept: f64,
    pub elf: f64,
    pub devtoke: f64,
}

impl ReportStock {
    pub fn new(currency_id: String) -> Self {
        Self {
            currency_id,
            nostro: 0.0,
            bkr: 0.0,
            bkh: 0.0,
            fkr: 0.0,
            fkh: 0.0,
            epk: 0.0,
            ele: 0.0,
            penztar: 0.0,
            lorob: 0.0,
            loroe: 0.0,
            bfr: 0.0,
            bfh: 0.0,
            ffr: 0.0,
            ffh: 0.0,
            ept: 0.0,
            elf: 0.0,
            devtoke: 0.0,
        }
    }

    pub fn add_to_stock_code(&mut self, stock_code: &StockCode, amount: f64) {
        match stock_code {
            StockCode::Nostro   => self.nostro   += amount,
            StockCode::Bkr      => self.bkr      += amount,
            StockCode::Bkh      => self.bkh      += amount,
            StockCode::Fkr      => self.fkr      += amount,
            StockCode::Fkh      => self.fkh      += amount,
            StockCode::Epk      => self.epk      += amount,
            StockCode::Ele      => self.ele      += amount,
            StockCode::Penztar  => self.penztar  += amount,
            StockCode::Lorob    => self.lorob    += amount,
            StockCode::Loroe    => self.loroe    += amount,
            StockCode::Bfr      => self.bfr      += amount,
            StockCode::Bfh      => self.bfh      += amount,
            StockCode::Ffr      => self.ffr      += amount,
            StockCode::Ffh      => self.ffh      += amount,
            StockCode::Ept      => self.ept      += amount,
            StockCode::Elf      => self.elf      += amount,
            StockCode::Devtoke  => self.devtoke  += amount,
            StockCode::Unknown  => {}
            StockCode::Spot => {}
        }
    }
}

pub enum StockCode {
    Nostro,
    Bkr,
    Bkh,
    Fkr,
    Fkh,
    Epk,
    Ele,
    Penztar,
    Lorob,
    Loroe,
    Bfr,
    Bfh,
    Ffr,
    Ffh,
    Ept,
    Elf,
    Devtoke,
    Spot,
    Unknown,
}
impl From<&StockType> for StockCode {
    fn from(s: &StockType) -> Self {
        match s {
            StockType::DEVTOKE  => StockCode::Devtoke,
            StockType::ELE      => StockCode::Ele,
            StockType::ELF      => StockCode::Elf,
            StockType::LOROB    => StockCode::Lorob,
            StockType::LOROE    => StockCode::Loroe,
            StockType::NOSTRO   => StockCode::Nostro,
            StockType::PENZTAR  => StockCode::Penztar,
            _                   => StockCode::Unknown,
        }
    }
}

// sign + stock code bundled together
pub struct StockEntry {
    pub stock_code: StockCode,
    pub sign: f64,
}

impl StockEntry {
    fn new(stock_code: StockCode, sign: f64) -> Self {
        Self { stock_code, sign }
    }
}

pub fn get_del_sign_spot(transaction_type: &TransactionType) -> StockEntry {
    match transaction_type {
        TransactionType::Original => StockEntry::new(StockCode::Spot, 1.0),
        TransactionType::Modify   => StockEntry::new(StockCode::Spot, 1.0),
        TransactionType::Delete   => StockEntry::new(StockCode::Spot, -1.0),
    }
}

pub fn get_del_sign_inter_bank(
    transaction_type: &DepositTrnType,
    maturity_type: &DepositMatType,
) -> StockEntry {
    match (transaction_type, maturity_type) {
        (DepositTrnType::Withdrawal,        DepositMatType::Short) => StockEntry::new(StockCode::Bfr, 1.0),
        (DepositTrnType::Withdrawal,        DepositMatType::Long)  => StockEntry::new(StockCode::Bfh, 1.0),
        (DepositTrnType::Disbursement,      DepositMatType::Short) => StockEntry::new(StockCode::Bkr, 1.0),
        (DepositTrnType::Disbursement,      DepositMatType::Long)  => StockEntry::new(StockCode::Bkh, 1.0),
        (DepositTrnType::DisbursementRecall,DepositMatType::Short) => StockEntry::new(StockCode::Bkr, -1.0),
        (DepositTrnType::DisbursementRecall,DepositMatType::Long)  => StockEntry::new(StockCode::Bkh, -1.0),
        (DepositTrnType::WithdrawalRepayment,DepositMatType::Short)=> StockEntry::new(StockCode::Bfr, -1.0),
        (DepositTrnType::WithdrawalRepayment,DepositMatType::Long) => StockEntry::new(StockCode::Bfh, -1.0),
    }
}

pub fn get_del_sign_other_bank(
    transaction_type: &DepositTrnType,
    maturity_type: &DepositMatType,
) -> StockEntry {
    match (transaction_type, maturity_type) {
        (DepositTrnType::Withdrawal,         DepositMatType::Short) => StockEntry::new(StockCode::Ffr, 1.0),
        (DepositTrnType::Withdrawal,         DepositMatType::Long)  => StockEntry::new(StockCode::Ffh, 1.0),
        (DepositTrnType::Disbursement,       DepositMatType::Short) => StockEntry::new(StockCode::Fkr, 1.0),
        (DepositTrnType::Disbursement,       DepositMatType::Long)  => StockEntry::new(StockCode::Fkh, 1.0),
        (DepositTrnType::WithdrawalRepayment,DepositMatType::Short) => StockEntry::new(StockCode::Ffr, -1.0),
        (DepositTrnType::WithdrawalRepayment,DepositMatType::Long)  => StockEntry::new(StockCode::Ffh, -1.0),
        (DepositTrnType::DisbursementRecall, DepositMatType::Short) => StockEntry::new(StockCode::Fkr, -1.0),
        (DepositTrnType::DisbursementRecall, DepositMatType::Long)  => StockEntry::new(StockCode::Fkh, -1.0),
    }
}

pub fn get_del_sign_security(
    transaction_type: &SecurityTrnType,
    issuer: &Issuer,
) -> StockEntry {
    match (transaction_type, issuer) {
        (SecurityTrnType::Sale,     Issuer::Foreign) => StockEntry::new(StockCode::Epk, -1.0),
        (SecurityTrnType::Sale,     Issuer::Own)     => StockEntry::new(StockCode::Epk, -1.0),
        (SecurityTrnType::Maturity, Issuer::Foreign) => StockEntry::new(StockCode::Epk, -1.0),
        (SecurityTrnType::Maturity, Issuer::Own)     => StockEntry::new(StockCode::Ept, -1.0),
        (SecurityTrnType::Issuance,    Issuer::Foreign) => StockEntry::new(StockCode::Ept,  1.0), //nem létezik
        (SecurityTrnType::Issuance,    Issuer::Own)     => StockEntry::new(StockCode::Ept,  1.0),
        (SecurityTrnType::Purchase,      Issuer::Foreign) => StockEntry::new(StockCode::Epk,  1.0),
        (SecurityTrnType::Purchase,      Issuer::Own)     => StockEntry::new(StockCode::Epk,  1.0),
    }
}