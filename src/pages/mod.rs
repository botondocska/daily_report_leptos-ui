use leptos::prelude::*;
use crate::components::page_header::PageHeader;

pub mod crud;
pub mod db_setup;
pub mod deposits;
pub mod holidays;
pub mod home;
pub mod master;
pub mod positions;
pub mod reports;
pub mod settings;
pub mod trades;

pub use db_setup::DatabaseSetup;
pub use deposits::{InterBankPage, OtherBankPage};
pub use holidays::HolidaysPage;
pub use home::Home;
pub use master::{CurrenciesPage, PartnersPage, RatesPage};
pub use positions::{SecuritiesPage, StocksPage};
pub use reports::ReportsPage;
pub use settings::SettingsPage;
pub use trades::{ForwardsPage, SpotsPage, SwapsPage};

/// Fallback.
#[component]
pub fn Todo(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <PageHeader title=title></PageHeader>
        <p class="opacity-60">"Not found."</p>
    }
}
