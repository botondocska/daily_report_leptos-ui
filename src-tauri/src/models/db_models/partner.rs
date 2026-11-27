use daily_report_macros::{DbModel, Importable};
use serde::{Deserialize, Serialize};
use crate::models::{BankToBank, IsDomestic};

#[derive(Debug, DbModel)]
#[table = "partner"]
pub struct Partner {
    #[pk]
    pub id: i64,
    pub partner_id: String,
    pub partner_name: String,
    pub bank_to_bank: BankToBank,
    pub is_domestic: IsDomestic, 
    pub giro: i64,
    pub currency_iso: String,
    pub swift: String,
    pub telephone_number: String,
    pub city: String,
    pub postal_code: String,
    pub address: String,
    pub contact: String,
}

#[derive(Debug, Serialize, Deserialize, Importable)]
pub struct PartnerDto {
    pub id: Option<i64>,
    pub partner_id: String,
    pub partner_name: String,
    pub bank_to_bank: String,
    pub is_domestic: String,
    pub giro: i64,
    pub currency_iso: String,
    pub swift: String,
    pub telephone_number: String,
    pub city: String,
    pub postal_code: String,
    pub address: String,
    pub contact: String,
}

impl From<Partner> for PartnerDto {
    fn from(p: Partner) -> Self {
        Self {
            id: Some(p.id),
            partner_id: p.partner_id,
            partner_name: p.partner_name,
            bank_to_bank: p.bank_to_bank.to_string(),
            is_domestic: p.is_domestic.to_string(),
            giro: p.giro,
            currency_iso: p.currency_iso,
            swift: p.swift,
            telephone_number: p.telephone_number,
            city: p.city,
            postal_code: p.postal_code,
            address: p.address,
            contact: p.contact,
        }
    }
}

impl TryFrom<PartnerDto> for Partner {
    type Error = String;
    fn try_from(dto: PartnerDto) -> Result<Self, Self::Error> {
        Ok(Self {
            id: dto.id.unwrap_or(0),
            partner_id: dto.partner_id,
            partner_name: dto.partner_name,
            bank_to_bank: dto.bank_to_bank.parse::<BankToBank>()?,
            is_domestic: dto.is_domestic.parse::<IsDomestic>()?,
            giro: dto.giro,
            currency_iso: dto.currency_iso,
            swift: dto.swift,
            telephone_number: dto.telephone_number,
            city: dto.city,
            postal_code: dto.postal_code,
            address: dto.address,
            contact: dto.contact,
        })
    }
}