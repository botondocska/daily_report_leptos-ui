use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use super::toast::ToastHost;
use crate::state::AppState;

const NAV: &[(&str, &str)] = &[
    ("/currencies", "Currencies"),
    ("/rates", "Rates"),
    ("/partners", "Partners"),
    ("/spots", "Spots"),
    ("/forwards", "Forwards"),
    ("/swaps", "Swaps"),
    ("/interbank", "Interbank B&P"),
    ("/otherbank", "Other bank B&P"),
    ("/securities", "Securities"),
    ("/stocks", "Stocks"),
    ("/holidays", "Holidays"),
    ("/reports", "Reports"),
    ("/settings", "Settings"),
];

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    let st = AppState::use_ctx();
    let nav = use_navigate();
    // Redirect when backend says no DB.
    Effect::new(move |_| {
        if st.db_connected.get() == Some(false) {
            nav("/database-setup", Default::default());
        }
    });
    let connected = move || st.db_connected.get() == Some(true);
    let report_date = move || {
        st.settings.get().map(|s| s.report_date).unwrap_or_else(|| "—".into())
    };

    view! {
        <div class="drawer lg:drawer-open min-h-screen">
            <input id="nav-drawer" type="checkbox" class="drawer-toggle" />
            <div class="drawer-content flex flex-col">
                <header class="navbar bg-base-200 border-b border-base-300">
                    <label for="nav-drawer" class="btn btn-ghost lg:hidden" aria-label="Open menu">"☰"</label>
                    <div class="flex-1 px-2 font-semibold">"Daily Report"</div>
                    <div class="px-4 text-sm" aria-label="Report date">
                        "Report date: " <span class="font-mono">{report_date}</span>
                    </div>
                </header>
                <main class="p-4 flex-1">{children()}</main>
            </div>
            <div class="drawer-side">
                <label for="nav-drawer" class="drawer-overlay" aria-label="Close menu"></label>
                <nav class="bg-base-200 w-60 min-h-full p-2" aria-label="Main">
                    <ul class="menu w-full">
                        <li><A href="/">"Home"</A></li>
                        <Show when=connected>
                            {NAV.iter().map(|(href, label)| view! {
                                <li><A href=*href>{*label}</A></li>
                            }).collect_view()}
                        </Show>
                        <li><A href="/database-setup">"Database"</A></li>
                    </ul>
                </nav>
            </div>
        </div>
        <ToastHost />
    }
}
