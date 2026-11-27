use leptos::prelude::*;

use crate::bind;
use crate::components::{field::*, page_header::PageHeader, toast::Toasts};
use crate::models::app_settings::AppSettings;
use crate::state::{handle_err, AppState};
use crate::tauri;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let st = AppState::use_ctx();
    let toasts = expect_context::<Toasts>();
    let draft = RwSignal::new(None::<AppSettings>);
    Effect::new(move |_| draft.set(st.settings.get()));

    view! {
        <PageHeader title="Beállítások"></PageHeader>
        {move || draft.get().map(|s| {
            let d = RwSignal::new(s);
            let save = move |ev: leptos::ev::SubmitEvent| {
                ev.prevent_default();
                let dto = d.get_untracked();
                leptos::task::spawn_local_scoped(async move {
                    match tauri::call_void("update_app_settings", &tauri::dto_arg(&dto)).await {
                        Ok(()) => {
                            toasts.success("Mentve");
                            st.reload();
                        }
                        Err(e) => handle_err(e),
                    }
                });
            };
            view! {
                <form class="space-y-3 max-w-3xl" on:submit=save>
                    <div class=GRID>
                        <DateField label="Jelentés nap" value=bind!(d, report_date) />
                        <DateField label="Következő jelentés nap" value=bind!(d, next_report_date) />
                        <TextField label="Bank azonosító" value=bind!(d, bank_id) required=true />
                        <TextField label="Bank neve" value=bind!(d, bank_name) required=true />
                        <NumField label="Alaptőke" value=bind!(d, base_equity) />
                        <NumField label="Max árfolyam eltérés" value=bind!(d, max_rate_diff) />
                        <NumField label="Max árfolyamváltozás eltérés" value=bind!(d, max_rate_change_diff) />
                        <TextField label="Folyamat állapot" value=bind!(d, process_state) required=true />
                    </div>
                    <button type="submit" class="btn btn-primary">"Mentés"</button>
                </form>
            }
        })}
    }
}