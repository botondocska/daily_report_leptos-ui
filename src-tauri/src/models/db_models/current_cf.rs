use crate::models::IsDomestic;
use super::report_stock::StockCode;

pub struct CurrentCf {
    pub currency_id: String,
    pub stock_code: StockCode,
    pub is_domestic: IsDomestic,
    pub amount: f64,
}