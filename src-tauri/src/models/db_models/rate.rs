use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};

#[derive(Debug, DbModel)]
#[table = "rate"]
pub struct Rate {
    #[pk]
    pub id: i64,
    pub currency_iso: String,
    pub exchange_rate: f64,
    pub unit: i64,
    pub npj_unit: i64,
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct RateDto {
    pub id: Option<i64>,
    pub currency_iso: String,
    pub exchange_rate: f64,
    pub unit: i64,
    pub npj_unit: i64,
}

impl From<Rate> for RateDto {
    fn from(r: Rate) -> Self {
        Self {
            id: Some(r.id),
            currency_iso: r.currency_iso,
            exchange_rate: r.exchange_rate,
            unit: r.unit,
            npj_unit: r.npj_unit,
        }
    }
}

impl TryFrom<RateDto> for Rate {
    type Error = String;
    fn try_from(dto: RateDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            currency_iso: dto.currency_iso,
            exchange_rate: dto.exchange_rate,
            unit: dto.unit,
            npj_unit: dto.npj_unit,
        })
    }
}