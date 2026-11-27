use leptos_struct_table::*;
use serde::{Deserialize, Serialize};

#[derive(TableRow, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[table(impl_vec_data_provider, sortable, classes_provider = "TailwindClassesPreset")]
pub struct Currency {
    #[table(skip)]
    pub id: i64,
    pub iso: String,
    pub description: String,
    pub unit: f64,
    pub npj_unit: f64,
    pub mnb_standard: String,
    pub download_key: String,
    pub download_unit: f64,
}
