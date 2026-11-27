use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};
use chrono::NaiveDate;
#[derive(Debug, DbModel)]
#[table = "app_setting"]
pub struct AppSettings {
    #[pk]
    pub id: i64,
    pub report_date: NaiveDate,
    pub next_report_date: NaiveDate,
    pub bank_id: String,
    pub bank_name: String,
    pub base_equity: f64,
    pub max_rate_diff: f64,
    pub max_rate_change_diff: f64,
    pub process_state: String,
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct AppSettingsDto {
    pub id: Option<i64>,
    pub report_date: String,
    pub next_report_date: String,
    pub bank_id: String,
    pub bank_name: String,
    pub base_equity: f64,
    pub max_rate_diff: f64,
    pub max_rate_change_diff: f64,
    pub process_state: String,
}

impl From<AppSettings> for AppSettingsDto {
    fn from(c: AppSettings) -> Self {
        Self {
            id: Some(c.id),
            report_date: c.report_date.to_string(),
            next_report_date: c.next_report_date.to_string(),
            bank_id: c.bank_id,
            bank_name: c.bank_name,
            base_equity: c.base_equity,
            max_rate_diff: c.max_rate_diff,
            max_rate_change_diff: c.max_rate_change_diff,
            process_state: c.process_state,
        }
    }
}

impl TryFrom<AppSettingsDto> for AppSettings {
    type Error = String;
    fn try_from(dto: AppSettingsDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            report_date: NaiveDate::parse_from_str(
                &dto.report_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid report date: {}", dto.report_date))?,
            next_report_date: NaiveDate::parse_from_str(
                &dto.next_report_date.split('T').next().unwrap_or(""),
                "%Y-%m-%d"
            ).map_err(|_| format!("invalid next report date: {}", dto.next_report_date))?,
            bank_id: dto.bank_id,
            bank_name: dto.bank_name,
            base_equity: dto.base_equity,
            max_rate_diff: dto.max_rate_diff,
            max_rate_change_diff: dto.max_rate_change_diff,
            process_state: dto.process_state,
        })
    }
}