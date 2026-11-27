/// Generates CRUD page component. `form`: `|draft| view!{..}.into_any()`.
/// Model needs: TableRow + Default + Clone + Serialize + DeserializeOwned + `id: i64`.
#[macro_export]
macro_rules! crud_page {
    (
        name: $name:ident,
        model: $model:ty,
        title: $title:expr,
        entity: $entity:expr,
        file: $file:expr,
        cmds: ($all:expr, $insert:expr, $update:expr, $delete:expr, $import:expr, $export:expr),
        form: $form:expr $(,)?
    ) => {
        #[leptos::component]
        pub fn $name() -> impl leptos::prelude::IntoView {
            use leptos::prelude::*;
            use leptos_struct_table::{Selection, SelectionChangeEvent, TableContent};
            use $crate::components::{
                confirm::Confirm, modal::Modal, page_header::PageHeader, toast::Toasts,
            };
            use $crate::state::handle_err;
            use $crate::tauri;

            let title: &'static str = $title;
            let entity: &'static str = $entity;
            let form: fn(RwSignal<$model>) -> AnyView = $form;
            let toasts = expect_context::<Toasts>();

            let rows = RwSignal::new(Vec::<$model>::new());
            let sel_idx: RwSignal<Option<usize>> = RwSignal::new(None);
            let sel_row: RwSignal<Option<(usize, $model)>> = RwSignal::new(None);
            let draft = RwSignal::new(<$model>::default());
            let form_open = RwSignal::new(false);
            let del_open = RwSignal::new(false);
            let form_err: RwSignal<Option<String>> = RwSignal::new(None);

            let reload = move || {
                leptos::task::spawn_local_scoped(async move {
                    match tauri::call0::<Vec<$model>>($all).await {
                        Ok(v) => rows.set(v),
                        Err(e) => handle_err(e),
                    }
                    sel_idx.set(None);
                    sel_row.set(None);
                });
            };
            reload();

            let on_sel = move |e: SelectionChangeEvent<$model>| {
                if e.selected {
                    sel_row.set(Some((e.row_index, e.row.get_untracked())));
                } else if sel_row.with_untracked(|s| s.as_ref().map(|x| x.0) == Some(e.row_index)) {
                    sel_row.set(None);
                }
            };

            let on_add = move |_| {
                draft.set(<$model>::default());
                form_err.set(None);
                form_open.set(true);
            };
            let on_edit = move |_| {
                if let Some((_, r)) = sel_row.get_untracked() {
                    draft.set(r);
                    form_err.set(None);
                    form_open.set(true);
                }
            };
            let on_save = move |ev: leptos::ev::SubmitEvent| {
                ev.prevent_default();
                let d = draft.get_untracked();
                let is_new = d.id == 0;
                leptos::task::spawn_local_scoped(async move {
                    let args = tauri::dto_arg(&d);
                    let res = if is_new {
                        tauri::call::<_, i64>($insert, &args).await.map(|_| ())
                    } else {
                        tauri::call_void($update, &args).await
                    };
                    match res {
                        Ok(()) => {
                            form_open.set(false);
                            reload();
                        }
                        Err(e) => form_err.set(Some(e)),
                    }
                });
            };
            let on_delete = Callback::new(move |_: ()| {
                if let Some((_, r)) = sel_row.get_untracked() {
                    leptos::task::spawn_local_scoped(async move {
                        match tauri::call_void($delete, &tauri::id_arg(r.id)).await {
                            Ok(()) => {
                                toasts.success("Törölve");
                                reload();
                            }
                            Err(e) => handle_err(e),
                        }
                    });
                }
            });
            let on_import = move |_| {
                leptos::task::spawn_local_scoped(async move {
                    let Some(p) = tauri::pick_file("csv").await else { return };
                    match tauri::call::<_, Vec<i64>>($import, &serde_json::json!({ "path": p })).await {
                        Ok(ids) => {
                            toasts.success(format!("{} {} importálva", ids.len(), entity));
                            reload();
                        }
                        Err(e) => handle_err(e),
                    }
                });
            };
            let on_export = move |_| {
                leptos::task::spawn_local_scoped(async move {
                    let Some(p) = tauri::pick_save("csv", $file).await else { return };
                    match tauri::call_void($export, &serde_json::json!({ "path": p })).await {
                        Ok(()) => toasts.success("Exportálva"),
                        Err(e) => handle_err(e),
                    }
                });
            };

            view! {
                <PageHeader title=title>
                    <button class="btn btn-sm" on:click=on_export>"Export CSV"</button>
                    <button class="btn btn-sm" on:click=on_import>"Import CSV"</button>
                    <button class="btn btn-sm" disabled=move || sel_row.get().is_none()
                        on:click=on_edit>"Szerkesztés"</button>
                    <button class="btn btn-sm btn-error" disabled=move || sel_row.get().is_none()
                        on:click=move |_| del_open.set(true)>"Törlés"</button>
                    <button class="btn btn-sm btn-primary" on:click=on_add>"Felvétel"</button>
                </PageHeader>

                <div class="overflow-x-auto">
                    {move || {
                        let r = rows.get();
                        view! {
                            <table class="w-full text-sm">
                                <TableContent
                                    rows=r
                                    scroll_container="html"
                                    selection=Selection::Single(sel_idx)
                                    on_selection_change=on_sel
                                />
                            </table>
                        }
                    }}
                </div>

                <Modal open=form_open title=entity>
                    <form class="space-y-3" on:submit=on_save>
                        {move || form_err.get().map(|e| view! { <div class="alert alert-error">{e}</div> })}
                        {move || form(draft)}
                        <div class="flex justify-end gap-2 pt-2">
                            <button type="button" class="btn" on:click=move |_| form_open.set(false)>"Mégse"</button>
                            <button type="submit" class="btn btn-primary">"Mentés"</button>
                        </div>
                    </form>
                </Modal>

                <Confirm open=del_open title="Törlés"
                    message="Biztosan törölni szeretné ezt az adatot?" on_yes=on_delete />
            }
        }
    };
}