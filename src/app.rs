use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::components::{layout::Layout, toast::Toasts};
use crate::pages::Todo;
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
                    <Route path=path!("/") view=|| view! { <Todo title="Home" /> } />
                    <Route path=path!("/database-setup") view=|| view! { <Todo title="Database setup" /> } />
                    <Route path=path!("/settings") view=|| view! { <Todo title="Settings" /> } />
                    <Route path=path!("/currencies") view=|| view! { <Todo title="Currencies" /> } />
                    <Route path=path!("/rates") view=|| view! { <Todo title="Rates" /> } />
                    <Route path=path!("/partners") view=|| view! { <Todo title="Partners" /> } />
                    <Route path=path!("/spots") view=|| view! { <Todo title="Spots" /> } />
                    <Route path=path!("/forwards") view=|| view! { <Todo title="Forwards" /> } />
                    <Route path=path!("/swaps") view=|| view! { <Todo title="Swaps" /> } />
                    <Route path=path!("/interbank") view=|| view! { <Todo title="Interbank B&P" /> } />
                    <Route path=path!("/otherbank") view=|| view! { <Todo title="Other bank B&P" /> } />
                    <Route path=path!("/securities") view=|| view! { <Todo title="Securities" /> } />
                    <Route path=path!("/stocks") view=|| view! { <Todo title="Stocks" /> } />
                    <Route path=path!("/holidays") view=|| view! { <Todo title="Holidays" /> } />
                    <Route path=path!("/reports") view=|| view! { <Todo title="Reports" /> } />
                </Routes>
            </Layout>
        </Router>
    }
}
