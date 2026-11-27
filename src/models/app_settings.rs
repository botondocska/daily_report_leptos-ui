use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub id: i64,
    pub report_date: String,
    pub next_report_date: String,
    pub bank_id: String,
    pub bank_name: String,
    pub base_equity: f64,
    pub max_rate_diff: f64,
    pub max_rate_change_diff: f64,
    pub process_state: String,
}
