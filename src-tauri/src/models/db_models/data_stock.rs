use crate::models::{IsDomestic};
use daily_report_macros::{DbModel, DbEnum, Importable};
use serde::{Deserialize, Serialize};
use chrono::NaiveDate;

#[derive(Debug, DbModel)]
#[table = "data_stocks"]
pub struct DataStock {
    #[pk]
    pub id: i64,
    pub value_date: NaiveDate,
    pub amount: f64,
    pub is_domestic: IsDomestic,
    pub currency_iso: String,
    pub stock_title: StockType,
}

#[derive(Debug, DbEnum)]
pub enum StockType
{
    #[db_value ="Fel nem használt alaptőke"]
    DEVTOKE = 0,
    #[db_value ="Egyéb likvid eszközök"]
    ELE = 1,
    #[db_value ="Egyéb likvid források"]
    ELF = 2,
    #[db_value ="Banki loro állomány"]
    LOROB = 3,
    #[db_value ="Egyéb loro állomány"]
    LOROE = 4,
    #[db_value ="Nostro állomány"]
    NOSTRO= 5,
    #[db_value ="Pénztári valutakészlet"]
    PENZTAR= 6,
    #[db_value ="Netto határidős pozíció"]
    HATARIDO = 7,
    #[db_value ="Garanciák pozíciója"]
    GARANCIA = 8,
    #[db_value ="Opciós pozíció"]
    OPCIO= 9,
    #[db_value ="Egyéb jövőbeli pozíció"]
    OTHER = 10,
}
        
#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct DataStockDto {
    pub id: Option<i64>,
    pub value_date: String,
    pub amount: f64,
    pub is_domestic: String,
    pub currency_iso: String,
    pub stock_title: String,
}

impl From<DataStock> for DataStockDto {
    fn from(s: DataStock) -> Self {
        Self {
            id: Some(s.id),
            value_date: s.value_date.to_string(),
            amount: s.amount,
            is_domestic: s.is_domestic.to_string(),
            currency_iso: s.currency_iso,
            stock_title: s.stock_title.to_string(),
        }
    }
}

impl TryFrom<DataStockDto> for DataStock {
    type Error = String;
    fn try_from(dto: DataStockDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            value_date:  NaiveDate::parse_from_str(
                dto.value_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid value_date: {}", dto.value_date))?,
            amount: dto.amount,
            is_domestic: dto.is_domestic.parse()?,
            currency_iso: dto.currency_iso,
            stock_title: dto.stock_title.parse()?,
        })
    }
}
