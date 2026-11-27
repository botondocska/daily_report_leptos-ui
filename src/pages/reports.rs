use leptos::prelude::*;
use leptos_struct_table::TableContent;

use crate::components::{page_header::PageHeader, toast::Toasts};
use crate::models::entities::{FxTransaction, ReportStock};
use crate::state::{handle_err, AppState};
use crate::tauri;

#[component]
fn StockReport(domestic: bool) -> impl IntoView {
    let st = AppState::use_ctx();
    let toasts = expect_context::<Toasts>();
    let rows = RwSignal::new(Vec::<ReportStock>::new());

    Effect::new(move |_| {
        st.refresh.track();
        leptos::task::spawn_local_scoped(async move {
            match tauri::call::<_, Vec<ReportStock>>("get_report_stocks", &serde_json::json!({ "isDomestic": domestic })).await {
                Ok(v) => rows.set(v),
                Err(e) => handle_err(e),
            }
        });
    });

    let export = move |_| {
        leptos::task::spawn_local_scoped(async move {
            let name = format!("report_stocks_{}.csv", if domestic { "domestic" } else { "foreign" });
            let Some(p) = tauri::pick_save("csv", &name).await else { return };
            match tauri::call_void("export_report_stocks_to_csv",
                &serde_json::json!({ "isDomestic": domestic, "path": p })).await {
                Ok(()) => toasts.success("Exportálva"),
                Err(e) => handle_err(e),
            }
        });
    };

    view! {
        <div class="flex justify-end mb-2">
            <button class="btn btn-sm" on:click=export>"Export CSV"</button>
        </div>
        <div class="overflow-x-auto">
            {move || {
                let r = rows.get();
                view! { <table class="w-full text-sm"><TableContent rows=r scroll_container="html" /></table> }
            }}
        </div>
    }
}

#[component]
fn FxReport() -> impl IntoView {
    let st = AppState::use_ctx();
    let toasts = expect_context::<Toasts>();
    let rows = RwSignal::new(Vec::<FxTransaction>::new());

    Effect::new(move |_| {
        st.refresh.track();
        let Some(date) = st.settings.get().map(|s| s.report_date) else { return };
        leptos::task::spawn_local_scoped(async move {
            match tauri::call::<_, Vec<FxTransaction>>("get_fx_transactions", &serde_json::json!({ "reportDate": date })).await {
                Ok(v) => rows.set(v),
                Err(e) => handle_err(e),
            }
        });
    });

    let export = move |_| {
        let Some(date) = st.settings.get_untracked().map(|s| s.report_date) else { return };
        leptos::task::spawn_local_scoped(async move {
            let Some(p) = tauri::pick_save("csv", "fx_transactions.csv").await else { return };
            match tauri::call_void("export_fx_transactions_to_csv",
                &serde_json::json!({ "reportDate": date, "path": p })).await {
                Ok(()) => toasts.success("Exportálva"),
                Err(e) => handle_err(e),
            }
        });
    };

    view! {
        <div class="flex justify-end mb-2">
            <button class="btn btn-sm" on:click=export>"Export CSV"</button>
        </div>
        <div class="overflow-x-auto">
            {move || {
                let r = rows.get();
                view! { <table class="w-full text-sm"><TableContent rows=r scroll_container="html" /></table> }
            }}
        </div>
    }
}

#[component]
pub fn ReportsPage() -> impl IntoView {
    let tab = RwSignal::new(0u8);
    let tab_btn = move |i: u8, label: &'static str| {
        view! {
            <button role="tab" class="tab" class:tab-active=move || tab.get() == i
                on:click=move |_| tab.set(i)>{label}</button>
        }
    };
    view! {
        <PageHeader title="Riportok"></PageHeader>
        <div role="tablist" class="tabs tabs-border mb-4">
            {tab_btn(0, "FX tranzakciók")}
            {tab_btn(1, "Belföldi állománytábla")}
            {tab_btn(2, "Külföldi állománytábla")}
        </div>
        {move || match tab.get() {
            0 => view! { <FxReport /> }.into_any(),
            1 => view! { <StockReport domestic=true /> }.into_any(),
            _ => view! { <StockReport domestic=false /> }.into_any(),
        }}
    }
}