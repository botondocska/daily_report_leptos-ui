use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::components::{layout::Layout, toast::Toasts};
use crate::pages::*;
use crate::state::AppState;

#[component]
pub fn App() -> impl IntoView {
    provide_context(Toasts::new());
    let st = AppState::new();
    provide_context(st);
    st.reload();

    view! {
        <Router>
            <Layout>
                <Routes fallback=|| view! { <Todo title="Not found" /> }>
                    <Route path=path!("/") view=Home />
                    <Route path=path!("/database-setup") view=DatabaseSetup />
                    <Route path=path!("/settings") view=SettingsPage />
                    <Route path=path!("/currencies") view=CurrenciesPage />
                    <Route path=path!("/rates") view=RatesPage />
                    <Route path=path!("/partners") view=PartnersPage />
                    <Route path=path!("/spots") view=SpotsPage />
                    <Route path=path!("/forwards") view=ForwardsPage />
                    <Route path=path!("/swaps") view=SwapsPage />
                    <Route path=path!("/interbank") view=InterBankPage />
                    <Route path=path!("/otherbank") view=OtherBankPage />
                    <Route path=path!("/securities") view=SecuritiesPage />
                    <Route path=path!("/stocks") view=StocksPage />
                    <Route path=path!("/holidays") view=HolidaysPage />
                    <Route path=path!("/reports") view=ReportsPage />
                </Routes>
            </Layout>
        </Router>
    }
}