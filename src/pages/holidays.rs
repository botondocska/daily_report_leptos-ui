use leptos::prelude::*;
use leptos_struct_table::{Selection, SelectionChangeEvent, TableContent};

use crate::components::{field::*, page_header::PageHeader, toast::Toasts};
use crate::models::entities::Holiday;
use crate::state::handle_err;
use crate::tauri;

#[component]
pub fn HolidaysPage() -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let isos = use_list("get_currency_isos");
    let iso = RwSignal::new(String::new());
    let date = RwSignal::new(String::new());
    let rows = RwSignal::new(Vec::<Holiday>::new());
    let sel_idx: RwSignal<Option<usize>> = RwSignal::new(None);
    let sel: RwSignal<Option<(usize, Holiday)>> = RwSignal::new(None);

    let load = move || {
        let i = iso.get_untracked();
        sel_idx.set(None);
        sel.set(None);
        if i.is_empty() {
            rows.set(vec![]);
            return;
        }
        leptos::task::spawn_local_scoped(async move {
            match tauri::call::<_, Vec<Holiday>>("get_holidays_for_currency", &serde_json::json!({ "iso": i })).await {
                Ok(mut v) => {
                    v.sort_by(|a, b| a.holiday.cmp(&b.holiday));
                    rows.set(v);
                }
                Err(e) => handle_err(e),
            }
        });
    };
    Effect::new(move |_| {
        iso.track();
        load();
    });

    let on_sel = move |e: SelectionChangeEvent<Holiday>| {
        if e.selected {
            sel.set(Some((e.row_index, e.row.get_untracked())));
        } else if sel.with_untracked(|s| s.as_ref().map(|x| x.0) == Some(e.row_index)) {
            sel.set(None);
        }
    };

    let add = move |_| {
        let (i, d) = (iso.get_untracked(), date.get_untracked());
        if i.is_empty() || d.is_empty() {
            toasts.error("Válasszon devizát és dátumot");
            return;
        }
        leptos::task::spawn_local_scoped(async move {
            let h = Holiday { id: 0, currency_iso: i, holiday: d.clone() };
            match tauri::call::<_, i64>("insert_foreign_exchange_holiday", &tauri::dto_arg(&h)).await {
                Ok(_) => {
                    toasts.success(format!("{d} hozzáadva"));
                    load();
                }
                Err(e) => handle_err(e),
            }
        });
    };
    let remove = move |_| {
        if let Some((_, h)) = sel.get_untracked() {
            leptos::task::spawn_local_scoped(async move {
                match tauri::call_void("delete_foreign_exchange_holiday", &tauri::id_arg(h.id)).await {
                    Ok(()) => {
                        toasts.success(format!("{} törölve", h.holiday));
                        load();
                    }
                    Err(e) => handle_err(e),
                }
            });
        }
    };

    view! {
        <PageHeader title="Deviza szabadnapok"></PageHeader>
        <div class="grid grid-cols-1 md:grid-cols-3 gap-3 items-end mb-4">
            <SelectField label="Deviza" value=Bind::from_signal(iso) options=isos />
            <label class="flex flex-col gap-1">
                <span class="text-sm">"Dátum"</span>
                <input class="input w-full" type="date"
                    prop:value=move || date.get()
                    on:input=move |e| date.set(event_target_value(&e)) />
            </label>
            <div class="flex gap-2">
                <button class="btn btn-primary" on:click=add>"Hozzáadás"</button>
                <button class="btn btn-error" disabled=move || sel.get().is_none() on:click=remove>"Törlés"</button>
            </div>
        </div>
        {move || {
            let r = rows.get();
            view! {
                <table class="w-full text-sm">
                    <TableContent rows=r scroll_container="html"
                        selection=Selection::Single(sel_idx) on_selection_change=on_sel />
                </table>
            }
        }}
    }
}