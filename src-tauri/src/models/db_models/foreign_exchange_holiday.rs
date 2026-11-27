use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};

#[derive(Debug, DbModel)]
#[table = "foreign_exchange_holiday"]
pub struct ForeignExchangeHoliday {
    #[pk]
    pub id: i64,
    pub currency_iso: String,
    pub holiday: chrono::NaiveDate,
}

// This is what crosses the Tauri bridge
#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct ForeignExchangeHolidayDto {
    pub id: Option<i64>,
    pub currency_iso: String,
    pub holiday: String,
}

impl From<ForeignExchangeHoliday> for ForeignExchangeHolidayDto {
    fn from(feh: ForeignExchangeHoliday) -> Self {
        Self {
            id: Some(feh.id),
            currency_iso: feh.currency_iso,
            holiday: feh.holiday.format("%Y-%m-%d").to_string(),
        }
    }
}

impl TryFrom<ForeignExchangeHolidayDto> for ForeignExchangeHoliday {
    type Error = String;
    fn try_from(dto: ForeignExchangeHolidayDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            currency_iso: dto.currency_iso,
            holiday: chrono::NaiveDate::parse_from_str(
                dto.holiday.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|e| format!("Invalid holiday date '{}': {}", dto.holiday, e))?,
        })
    }
}