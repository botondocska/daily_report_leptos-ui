use leptos::prelude::*;
use leptos_struct_table::{Selection, SelectionChangeEvent, TableContent};

use crate::components::page_header::PageHeader;
use crate::models::entities::DbPath;
use crate::state::AppState;
use crate::tauri;

#[component]
pub fn DatabaseSetup() -> impl IntoView {
    let st = AppState::use_ctx();
    let folder = RwSignal::new(String::new());
    let paths = RwSignal::new(Vec::<DbPath>::new());
    let sel_idx: RwSignal<Option<usize>> = RwSignal::new(None);
    let sel: RwSignal<Option<(usize, DbPath)>> = RwSignal::new(None);
    let active = RwSignal::new(None::<String>);
    let err = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let migs = RwSignal::new(0usize);

    let set_paths = move |v: Vec<String>| {
        paths.set(v.into_iter().map(|path| DbPath { path }).collect());
        sel_idx.set(None);
        sel.set(None);
    };
    let refresh_paths = move || {
        leptos::task::spawn_local_scoped(async move {
            if let Ok(v) = tauri::call0::<Vec<String>>("get_saved_db_paths").await { set_paths(v); }
        });
    };
    leptos::task::spawn_local_scoped(async move {
        if let Ok(v) = tauri::call0::<Vec<String>>("get_or_init_db_paths").await { set_paths(v); }
        if let Ok(f) = tauri::call0::<String>("get_default_db_folder").await { folder.set(f); }
    });

    let on_sel = move |e: SelectionChangeEvent<DbPath>| {
        if e.selected {
            sel.set(Some((e.row_index, e.row.get_untracked())));
        } else if sel.with_untracked(|s| s.as_ref().map(|x| x.0) == Some(e.row_index)) {
            sel.set(None);
        }
    };

    let browse = move |_| {
        leptos::task::spawn_local_scoped(async move {
            if let Some(p) = tauri::pick_folder().await { folder.set(p); }
        });
    };
    let create = move |_| {
        busy.set(true);
        err.set(None);
        migs.set(0);
        let f = folder.get_untracked();
        leptos::task::spawn_local_scoped(async move {
            match tauri::call::<_, String>("create_database", &serde_json::json!({ "folderPath": f })).await {
                Ok(p) => {
                    active.set(Some(p));
                    st.db_connected.set(Some(true));
                    st.reload();
                }
                Err(e) => err.set(Some(e)),
            }
            refresh_paths();
            busy.set(false);
        });
    };
    let connect = move |_| {
        let Some((_, p)) = sel.get_untracked() else { return };
        busy.set(true);
        err.set(None);
        migs.set(0);
        leptos::task::spawn_local_scoped(async move {
            match tauri::call::<_, usize>("connect_database", &serde_json::json!({ "dbPath": p.path })).await {
                Ok(n) => {
                    migs.set(n);
                    active.set(Some(p.path));
                    st.db_connected.set(Some(true));
                    st.reload();
                }
                Err(e) => err.set(Some(e)),
            }
            refresh_paths();
            busy.set(false);
        });
    };
    let remove = move |_| {
        let Some((_, p)) = sel.get_untracked() else { return };
        leptos::task::spawn_local_scoped(async move {
            match tauri::call_void("remove_db_path", &serde_json::json!({ "dbPath": p.path })).await {
                Ok(()) => refresh_paths(),
                Err(e) => err.set(Some(e)),
            }
        });
    };

    view! {
        <PageHeader title="Adatbázis beállítás"></PageHeader>
        <div class="space-y-4">
            {move || err.get().map(|e| view! { <div class="alert alert-error">{e}</div> })}
            {move || (st.db_connected.get() == Some(true)).then(|| view! {
                <div class="alert alert-success">
                    "Kapcsolódva"{move || active.get().map(|p| format!(": {p}"))}
                </div>
            })}
            {move || (migs.get() > 0).then(|| view! {
                <div class="alert alert-info">
                    {format!("Adatbázis frissítve: {} új migráció alkalmazva.", migs.get())}
                </div>
            })}

            <div class="card bg-base-200 p-4 space-y-2">
                <h2 class="font-semibold">"Létrehozás"</h2>
                <div class="flex flex-wrap gap-2">
                    <input class="input flex-1 min-w-48" placeholder="Mappa elérési útja"
                        prop:value=move || folder.get()
                        on:input=move |e| folder.set(event_target_value(&e)) />
                    <button class="btn" disabled=move || busy.get() on:click=browse>"Tallózás..."</button>
                    <input class="input w-40" value="dailyreport.db" disabled=true />
                    <button class="btn btn-success"
                        disabled=move || busy.get() || folder.get().trim().is_empty()
                        on:click=create>"Létrehozás"</button>
                </div>
                <p class="text-sm opacity-70">
                    "Az adatbázis dailyreport.db néven kerül mentésre a kiválasztott mappába."
                </p>
            </div>

            <div class="card bg-base-200 p-4 space-y-2">
                <div class="flex items-center justify-between">
                    <h2 class="font-semibold">"Korábbi adatbázisok"</h2>
                    <div class="flex gap-2">
                        <button class="btn btn-sm btn-primary"
                            disabled=move || busy.get() || sel.get().is_none()
                            on:click=connect>"Csatlakozás"</button>
                        <button class="btn btn-sm btn-error"
                            disabled=move || busy.get() || sel.get().is_none()
                            on:click=remove>"Elérési út eltávolítása"</button>
                    </div>
                </div>
                {move || {
                    let r = paths.get();
                    if r.is_empty() {
                        view! { <p>"Nincs korábbi adatbázis."</p> }.into_any()
                    } else {
                        view! {
                            <table class="w-full text-sm">
                                <TableContent rows=r scroll_container="html"
                                    selection=Selection::Single(sel_idx) on_selection_change=on_sel />
                            </table>
                        }.into_any()
                    }
                }}
            </div>
            {move || busy.get().then(|| view! { <span class="loading loading-spinner"></span> })}
        </div>
    }
}