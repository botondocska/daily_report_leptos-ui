use crate::models::MnbStandard;
use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};

#[derive(Debug, DbModel)]
#[table = "currency"]
pub struct Currency {
    #[pk]
    pub id: i64,
    pub iso: String,
    pub description: String,
    pub unit: f64,
    pub npj_unit: f64,
    pub mnb_standard: MnbStandard,
    pub download_key: String,
    pub download_unit: f64,
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct CurrencyDto {
    pub id: Option<i64>,
    pub iso: String,
    pub description: String,
    pub unit: f64,
    pub npj_unit: f64,
    pub mnb_standard: String,
    pub download_key: String,
    pub download_unit: f64,
}

impl From<Currency> for CurrencyDto {
    fn from(c: Currency) -> Self {
        Self {
            id: Some(c.id),
            iso: c.iso,
            description: c.description,
            unit: c.unit,
            npj_unit: c.npj_unit,
            mnb_standard: c.mnb_standard.to_string(),
            download_key: c.download_key,
            download_unit: c.download_unit,
        }
    }
}

impl TryFrom<CurrencyDto> for Currency {
    type Error = String;
    fn try_from(dto: CurrencyDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            iso: dto.iso,
            description: dto.description,
            unit: dto.unit,
            npj_unit: dto.npj_unit,
            mnb_standard: dto.mnb_standard.parse::<MnbStandard>()?,
            download_key: dto.download_key,
            download_unit: dto.download_unit,
        })
    }
}
