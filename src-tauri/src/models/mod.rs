pub mod db_models;
use daily_report_macros::DbEnum;
use std::str::FromStr;

#[derive(Debug, DbEnum)]
pub enum MnbStandard {
    #[db_value = "igen"]
    Yes,
    #[db_value = "nem"]
    No,
}

#[derive(Debug, PartialEq, Eq,Clone, DbEnum)]
pub enum IsDomestic {
    #[db_value = "Belföldi"]
    Domestic,
    #[db_value = "Külföldi"]
    Foreign,
}

#[derive(Debug, DbEnum)]
pub enum BankToBank {
    #[db_value = "Bankközi"]
    BankToBank,
    #[db_value = "Egyéb"]
    Other,
}
